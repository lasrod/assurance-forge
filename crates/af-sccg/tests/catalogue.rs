//! The built-in catalogue (SG1, SG2): SCCG 0.21.0, read and checked; each
//! check refusing an altered copy; and the role and profile of each kind of
//! node (SG3).

use af_gsn::view::view;
use af_sccg::{CatalogueError, Role, built_in, profile_of, read, role};
use sacm::model::Document;
use sacm::xmi::{self, Mode, ReadOptions};
use serde_json::{Value, json};

const BUILT_IN: &str =
    include_str!("../../../external/safety-case-core-guidelines/dist/sccg.full.json");

fn catalogue() -> &'static af_sccg::Catalogue {
    built_in().unwrap_or_else(|error| panic!("the built-in catalogue is refused: {error:?}"))
}

#[test]
fn sg1_the_built_in_catalogue_is_the_pinned_release() {
    let catalogue = catalogue();
    assert_eq!(
        (
            catalogue.sccg_version.as_str(),
            catalogue.schema_version.as_str()
        ),
        ("0.21.0", "7.0.0")
    );
    assert_eq!(catalogue.guidelines.len(), 46);
    assert_eq!(catalogue.categories.len(), 6);
    assert_eq!(catalogue.review_profiles.len(), 7);
    assert_eq!(catalogue.prechecks.len(), 8);
    let retired: Vec<&str> = catalogue
        .retired_guidelines
        .iter()
        .map(|retired| retired.id.as_str())
        .collect();
    assert_eq!(retired, ["AR.3", "SU.9", "RD.6"]);
    // The claim review is in four passes.
    let claim = catalogue
        .review_profiles
        .iter()
        .find(|profile| profile.id == "claim_review");
    let passes: Vec<&str> = claim
        .map(|profile| {
            profile
                .review_passes
                .iter()
                .map(|pass| pass.id.as_str())
                .collect()
        })
        .unwrap_or_default();
    assert_eq!(passes, ["wording", "structure", "sufficiency", "reasoning"]);
    // The attribution (SG9).
    assert_eq!(catalogue.document.license.id, "CC-BY-4.0");
    assert!(catalogue.document.copyright.contains("Jesper Brännström"));
    // A retired id is not a guideline, and is found as retired.
    assert!(catalogue.guideline("AR.3").is_none());
    assert_eq!(
        catalogue
            .retired("AR.3")
            .map(|retired| retired.replaced_by.clone()),
        Some(vec!["AR.7".to_owned(), "AR.6".to_owned()])
    );
}

/// The built-in file, altered by `change`, as JSON again.
fn altered(change: impl FnOnce(&mut Value)) -> String {
    let mut value: Value =
        serde_json::from_str(BUILT_IN).unwrap_or_else(|error| panic!("setup: {error}"));
    change(&mut value);
    value.to_string()
}

fn profile<'a>(value: &'a mut Value, id: &str) -> &'a mut Value {
    value["review_profiles"]
        .as_array_mut()
        .and_then(|profiles| profiles.iter_mut().find(|profile| profile["id"] == id))
        .unwrap_or_else(|| panic!("setup: no profile {id}"))
}

fn guideline<'a>(value: &'a mut Value, id: &str) -> &'a mut Value {
    value["guidelines"]
        .as_array_mut()
        .and_then(|guidelines| {
            guidelines
                .iter_mut()
                .find(|guideline| guideline["id"] == id)
        })
        .unwrap_or_else(|| panic!("setup: no guideline {id}"))
}

#[test]
fn sg2_each_check_refuses_what_it_is_for() {
    // The file as built in is read.
    assert!(read(BUILT_IN).is_ok());
    // Another contract major, or a version that is not x.y.z.
    assert_eq!(
        read(&altered(|value| value["schema_version"] = json!("4.0.0"))),
        Err(CatalogueError::Contract("4.0.0".to_owned()))
    );
    assert_eq!(
        read(&altered(|value| value["schema_version"] = json!("6.2.0"))),
        Err(CatalogueError::Contract("6.2.0".to_owned()))
    );
    // A later minor or patch of major 7 is read.
    assert!(read(&altered(|value| value["schema_version"] = json!("7.2.7"))).is_ok());
    for malformed in ["7", "7.0", "7.x.y", "7.0.0-rc1", "7.0.0.1"] {
        assert_eq!(
            read(&altered(|value| value["schema_version"] = json!(malformed))),
            Err(CatalogueError::Contract(malformed.to_owned()))
        );
    }
    // A type a packet names is missing, given a role, or there twice; a role
    // has no GSN type.
    let types = |change: fn(&mut Vec<Value>)| {
        read(&altered(|value| {
            change(value["element_types"].as_array_mut().expect("setup"));
        }))
    };
    let unknown = Err(CatalogueError::ElementType("Unknown".to_owned()));
    assert_eq!(
        types(|all| all.retain(|each| each["element"] != "Unknown")),
        unknown
    );
    assert_eq!(
        types(|all| {
            for each in all.iter_mut().filter(|each| each["element"] == "Unknown") {
                each["element_role"] = json!("claim");
            }
        }),
        unknown
    );
    assert_eq!(
        types(|all| {
            for each in all.iter_mut().filter(|each| each["element"] == "GSN Goal") {
                each["element_role"] = Value::Null;
            }
        }),
        Err(CatalogueError::ElementType("claim".to_owned()))
    );
    assert_eq!(
        types(|all| all.push(all[0].clone())),
        Err(CatalogueError::Duplicate {
            kind: "element type",
            id: "GSN Goal".to_owned()
        })
    );
    assert!(matches!(
        read(&altered(|value| value["schema_version"] = json!("3"))),
        Err(CatalogueError::Contract(_))
    ));
    // A profile with no selected element, or two.
    assert_eq!(
        read(&altered(
            |value| profile(value, "strategy_review")["required_data"] = json!([])
        )),
        Err(CatalogueError::SelectedElement {
            profile: "strategy_review".to_owned()
        })
    );
    assert_eq!(
        read(&altered(
            |value| profile(value, "claim_review")["required_data"] =
                json!(["SELECTED_CLAIM", "SELECTED_STRATEGY"])
        )),
        Err(CatalogueError::SelectedElement {
            profile: "claim_review".to_owned()
        })
    );
    // Passes that miss a guideline, repeat one, or have no id.
    assert_eq!(
        read(&altered(|value| {
            let first = &mut profile(value, "claim_review")["review_passes"][0]["guideline_ids"];
            first.as_array_mut().map(Vec::pop);
        })),
        Err(CatalogueError::Passes {
            profile: "claim_review".to_owned()
        })
    );
    assert_eq!(
        read(&altered(|value| {
            let repeated =
                profile(value, "claim_review")["review_passes"][1]["guideline_ids"][0].clone();
            if let Some(ids) =
                profile(value, "claim_review")["review_passes"][0]["guideline_ids"].as_array_mut()
            {
                ids.push(repeated);
            }
        })),
        Err(CatalogueError::Passes {
            profile: "claim_review".to_owned()
        })
    );
    assert_eq!(
        read(&altered(
            |value| profile(value, "claim_review")["review_passes"][2]["id"] = json!("")
        )),
        Err(CatalogueError::Passes {
            profile: "claim_review".to_owned()
        })
    );
    // A profile naming a guideline not published.
    assert_eq!(
        read(&altered(|value| {
            if let Some(ids) = profile(value, "context_review")["guideline_ids"].as_array_mut() {
                ids.push(json!("XX.1"));
            }
        })),
        Err(CatalogueError::ProfileGuideline {
            profile: "context_review".to_owned(),
            guideline: "XX.1".to_owned()
        })
    );
    // The pass instruction without its placeholder, with two, or absent.
    assert_eq!(
        read(&altered(
            |value| value["review_pass_instruction"] = json!("Review it.")
        )),
        Err(CatalogueError::PassInstruction)
    );
    assert_eq!(
        read(&altered(
            |value| value["review_pass_instruction"] = json!("{question} {question}")
        )),
        Err(CatalogueError::PassInstruction)
    );
    assert_eq!(
        read(&altered(|value| {
            value
                .as_object_mut()
                .map(|object| object.remove("review_pass_instruction"));
        })),
        Err(CatalogueError::PassInstruction)
    );
    // No list of retired guidelines at all: the contract requires one.
    assert!(matches!(
        read(&altered(|value| {
            value
                .as_object_mut()
                .map(|object| object.remove("retired_guidelines"));
        })),
        Err(CatalogueError::Unreadable(_))
    ));
    // A guideline both retired and published.
    assert_eq!(
        read(&altered(
            |value| value["retired_guidelines"][0]["id"] = json!("CL.1")
        )),
        Err(CatalogueError::RetiredPublished("CL.1".to_owned()))
    );
    // A retirement replaced by, or a distinction from, an unknown guideline.
    assert_eq!(
        read(&altered(
            |value| value["retired_guidelines"][0]["replaced_by"] = json!(["ZZ.9"])
        )),
        Err(CatalogueError::Replacement {
            retired: "AR.3".to_owned(),
            by: "ZZ.9".to_owned()
        })
    );
    assert_eq!(
        read(&altered(
            |value| guideline(value, "CL.1")["distinguish_from"] =
                json!([{"id": "ZZ.8", "note": "-"}])
        )),
        Err(CatalogueError::Distinguish {
            guideline: "CL.1".to_owned(),
            from: "ZZ.8".to_owned()
        })
    );
}

fn sample(name: &str) -> Document {
    let path = format!("{}/../../testdata/sacm/{name}", env!("CARGO_MANIFEST_DIR"));
    let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"));
    match xmi::read(&bytes, &ReadOptions::default().with_mode(Mode::Strict)) {
        Ok(output) => output.into_document(),
        Err(error) => panic!("setup: {error:?}"),
    }
}

/// The role of each node, by id; `af_sccg::roles`, the whole view's at
/// once, says the same.
fn roles(name: &str) -> Vec<(String, Option<Role>)> {
    let document = sample(name);
    let drawn = view(&document, "en");
    let all = af_sccg::roles(&drawn);
    drawn
        .nodes
        .iter()
        .map(|node| {
            let one = role(&drawn, node);
            assert_eq!(
                all.get(node.id.as_str()).copied(),
                one,
                "{name}: {}",
                node.id
            );
            (node.id.clone(), one)
        })
        .collect()
}

fn role_of(found: &[(String, Option<Role>)], id: &str) -> Option<Role> {
    found
        .iter()
        .find(|(each, _)| each == id)
        .unwrap_or_else(|| panic!("no node {id}"))
        .1
}

#[test]
fn sg3_each_kind_of_node_has_its_role_and_profile() {
    let core = roles("sacm_example_core_argument.sacm.xmi");
    assert_eq!(role_of(&core, "cl_top"), Some(Role::Claim));
    assert_eq!(role_of(&core, "ar_1"), Some(Role::Strategy));
    assert_eq!(role_of(&core, "ev_1"), Some(Role::Evidence));
    assert_eq!(role_of(&core, "ctx_1"), Some(Role::Context));
    assert_eq!(role_of(&core, "cl_assumption_1"), Some(Role::Assumption));
    // Undeveloped, it keeps its role.
    assert_eq!(role_of(&core, "cl_sub_2"), Some(Role::Claim));

    let challenges = roles("challenges.sacm.xmi");
    // A counter goal is a challenge; the goal it challenges a claim.
    assert_eq!(role_of(&challenges, "cg_thin"), Some(Role::Challenge));
    assert_eq!(role_of(&challenges, "g_trap"), Some(Role::Claim));
    assert_eq!(role_of(&challenges, "j_hazards"), Some(Role::Justification));

    let catalogue = catalogue();
    let profile = |role: Role| profile_of(catalogue, role).map(|profile| profile.id.as_str());
    assert_eq!(profile(Role::Claim), Some("claim_review"));
    assert_eq!(profile(Role::Strategy), Some("strategy_review"));
    assert_eq!(profile(Role::Evidence), Some("evidence_review"));
    assert_eq!(profile(Role::Context), Some("context_review"));
    assert_eq!(profile(Role::Assumption), Some("assumption_review"));
    assert_eq!(profile(Role::Justification), Some("justification_review"));
    assert_eq!(profile(Role::Challenge), Some("challenge_review"));
}

#[test]
fn sg3_counter_evidence_keeps_evidence_and_a_neutral_node_has_no_role() {
    let evidence = roles("cse.sacm.xmi");
    // CE1 challenges G2: counter evidence, still evidence.
    assert_eq!(role_of(&evidence, "CE1"), Some(Role::Evidence));
    let neutral = roles("evidence.sacm.xmi");
    // X1, a reference nothing reaches, is drawn neutral (AF-VIEW-003).
    assert_eq!(role_of(&neutral, "X1"), None);
}

#[test]
fn mx20_an_away_element_has_no_role() {
    // MX20: an away element repeats an element of another module, which is
    // reviewed there ("a node drawn from elsewhere is reviewed where it
    // belongs", V14): it has no role, so no profile. The module's own nodes
    // keep theirs, and so does the evidence an away solution cites.
    let modular = roles("modular.sacm.xmi");
    for id in [
        "away_goal_cited",
        "away_goal_asserted",
        "away_goal_interface",
        "away_assumption_cited",
        "away_assumption_assumed",
        "away_justification_cited",
        "away_justification_axiomatic",
        "away_solution",
        "away_solution_interface",
        "away_context",
    ] {
        assert_eq!(role_of(&modular, id), None, "{id}");
    }
    assert_eq!(role_of(&modular, "G1"), Some(Role::Claim));
    assert_eq!(role_of(&modular, "BA1"), Some(Role::Assumption));
    assert_eq!(role_of(&modular, "BSn1"), Some(Role::Evidence));
    assert_eq!(role_of(&modular, "BC1"), Some(Role::Context));
}

#[test]
fn sg2_the_c_plus_plus_loaders_other_refusals() {
    // A version whose parts are not all numbers.
    assert!(matches!(
        read(&altered(|value| value["schema_version"] = json!("4.x.y"))),
        Err(CatalogueError::Contract(_))
    ));
    assert!(matches!(
        read(&altered(
            |value| value["schema_version"] = json!("5.0.0-rc1")
        )),
        Err(CatalogueError::Contract(_))
    ));
    // An id given twice: a guideline, a profile, a data package, a pass.
    assert_eq!(
        read(&altered(
            |value| value["guidelines"][1]["id"] = json!("CL.1")
        )),
        Err(CatalogueError::Duplicate {
            kind: "guideline",
            id: "CL.1".to_owned()
        })
    );
    assert_eq!(
        read(&altered(
            |value| profile(value, "strategy_review")["id"] = json!("claim_review")
        )),
        Err(CatalogueError::Duplicate {
            kind: "profile",
            id: "claim_review".to_owned()
        })
    );
    assert!(matches!(
        read(&altered(|value| {
            let first = value["data_packages"][0]["id"].clone();
            value["data_packages"][1]["id"] = first;
        })),
        Err(CatalogueError::Duplicate {
            kind: "data package",
            ..
        })
    ));
    assert_eq!(
        read(&altered(
            |value| profile(value, "claim_review")["review_passes"][1]["id"] = json!("wording")
        )),
        Err(CatalogueError::Duplicate {
            kind: "pass",
            id: "wording".to_owned()
        })
    );
    // A pass with no guideline, though the others still divide the profile.
    assert_eq!(
        read(&altered(|value| {
            if let Some(passes) = profile(value, "claim_review")["review_passes"].as_array_mut() {
                passes.push(json!({"id": "empty", "display_name": "Empty", "question": "?", "guideline_ids": []}));
            }
        })),
        Err(CatalogueError::Passes {
            profile: "claim_review".to_owned()
        })
    );
    // A profile naming a data package not defined.
    assert_eq!(
        read(&altered(|value| {
            if let Some(ids) = profile(value, "claim_review")["optional_data"].as_array_mut() {
                ids.push(json!("NO_SUCH_PACKAGE"));
            }
        })),
        Err(CatalogueError::DataPackage {
            profile: "claim_review".to_owned(),
            package: "NO_SUCH_PACKAGE".to_owned()
        })
    );
    // A selected-element package that names no role.
    assert!(matches!(
        read(&altered(|value| {
            if let Some(package) = value["data_packages"].as_array_mut().and_then(|packages| {
                packages
                    .iter_mut()
                    .find(|package| package["id"] == "SELECTED_CLAIM")
            }) {
                package["element_role"] = json!(null);
            }
        })),
        Err(CatalogueError::SelectedElement { .. })
    ));
    // A pre-check naming a guideline not published.
    assert_eq!(
        read(&altered(
            |value| value["prechecks"][0]["related_guideline_ids"] = json!(["CL.99"])
        )),
        Err(CatalogueError::PrecheckGuideline {
            precheck: "check-explicit-strategy".to_owned(),
            guideline: "CL.99".to_owned()
        })
    );
    // A pass instruction with another placeholder.
    assert_eq!(
        read(&altered(
            |value| value["review_pass_instruction"] = json!("{question} Cite {guideline_id}.")
        )),
        Err(CatalogueError::PassInstruction)
    );
}

fn package<'a>(value: &'a mut Value, id: &str) -> &'a mut Value {
    value["data_packages"]
        .as_array_mut()
        .and_then(|packages| packages.iter_mut().find(|package| package["id"] == id))
        .unwrap_or_else(|| panic!("setup: no package {id}"))
}

#[test]
fn pk2_the_packages_are_read_whole_and_checked() {
    let catalogue = catalogue();
    let parent = catalogue
        .data_package("PARENT")
        .unwrap_or_else(|| panic!("no PARENT"));
    assert_eq!(parent.required_fields, ["parent_elements"]);
    assert!(parent.optional_fields.is_empty());
    assert!(parent.has_field("parent_elements") && !parent.has_field("relationship_type"));
    assert_eq!(
        parent
            .field_types
            .get("parent_elements")
            .map(String::as_str),
        Some("list of parent_element")
    );
    assert_eq!(parent.max_items.get("parent_elements"), Some(&20));
    let states: Vec<&str> = catalogue
        .availability_states
        .iter()
        .map(|state| state.id.as_str())
        .collect();
    assert_eq!(
        states,
        [
            "available",
            "not_implemented",
            "empty",
            "withheld",
            "partial"
        ]
    );
    // No profile of 0.12.0 has an exception to `when_unavailable`.
    assert!(
        catalogue
            .review_profiles
            .iter()
            .all(|profile| profile.when_absent.is_empty())
    );

    // A field given twice, or with no meaning.
    assert_eq!(
        read(&altered(|value| {
            package(value, "PARENT")["optional_fields"] = json!(["parent_elements"]);
        })),
        Err(CatalogueError::PackageField {
            package: "PARENT".to_owned(),
            field: "parent_elements".to_owned(),
        })
    );
    assert_eq!(
        read(&altered(|value| {
            if let Some(meanings) = package(value, "PARENT")["field_meanings"].as_object_mut() {
                meanings.remove("parent_elements");
            }
        })),
        Err(CatalogueError::PackageField {
            package: "PARENT".to_owned(),
            field: "parent_elements".to_owned(),
        })
    );
    // A `when_absent` for a package the profile does not require, or naming
    // a guideline not in it; one that is right is read.
    let absent = |id: &str, guideline: &str| {
        altered(|value| {
            profile(value, "evidence_review")["when_absent"] = json!([{
                "id": id,
                "unassessable_guideline_ids": [guideline],
                "statement": "x"
            }]);
        })
    };
    assert!(read(&absent("EVIDENCE_ITEM", "EV.4")).is_ok());
    assert_eq!(
        read(&absent("EVIDENCE_BASIS", "EV.4")),
        Err(CatalogueError::WhenAbsent {
            profile: "evidence_review".to_owned(),
            package: "EVIDENCE_BASIS".to_owned(),
        })
    );
    assert_eq!(
        read(&absent("EVIDENCE_ITEM", "CL.1")),
        Err(CatalogueError::WhenAbsent {
            profile: "evidence_review".to_owned(),
            package: "EVIDENCE_ITEM".to_owned(),
        })
    );
    // A state of the contract missing from the registry.
    assert_eq!(
        read(&altered(|value| {
            if let Some(states) = value["availability_states"].as_array_mut() {
                states.retain(|state| state["id"] != "empty");
            }
        })),
        Err(CatalogueError::AvailabilityState("empty".to_owned()))
    );
}

#[test]
fn g1_contract_5_keys_are_read() {
    let catalogue = catalogue();
    assert!(
        catalogue
            .when_partial
            .contains("Pre-checks still run on the whole case")
    );
    assert!(catalogue.value_types.contains("positive integer"));
    let parent = catalogue
        .item_type("parent_element")
        .unwrap_or_else(|| panic!("no parent_element"));
    assert_eq!(parent.extends.as_deref(), Some("element"));
    assert!(parent.fields["relationship_type"].required);
    assert!(!parent.fields["module"].required);
    let strategy = catalogue
        .item_type("strategy_element")
        .unwrap_or_else(|| panic!("no strategy_element"));
    assert_eq!(
        strategy.fields["strategy_context"].field_type,
        "list of element"
    );
    let codes: Vec<&str> = catalogue
        .review_result
        .assessment_codes
        .iter()
        .map(|code| code.id.as_str())
        .collect();
    assert_eq!(
        codes,
        ["finding", "no_finding", "not_applicable", "cannot_judge"]
    );
    let passes: Vec<&str> = catalogue
        .review_result
        .pass_states
        .iter()
        .map(|state| state.id.as_str())
        .collect();
    assert_eq!(passes, ["completed", "failed"]);
    assert_eq!(catalogue.review_result.review_states.len(), 3);
    assert!(!catalogue.review_result.instruction.is_empty());
    // The new package and the profiles that require it.
    let confidence = catalogue
        .data_package("CONFIDENCE_OF")
        .unwrap_or_else(|| panic!("no CONFIDENCE_OF"));
    assert_eq!(confidence.required_fields, ["assurance_claim_points"]);
}

#[test]
fn g1_contract_5_checks_refuse_what_they_are_for() {
    // A `max_items` for a field that is not a list, or not the package's.
    assert_eq!(
        read(&altered(|value| {
            package(value, "SELECTED_CLAIM")["max_items"] = json!({"text": 3});
        })),
        Err(CatalogueError::MaxItems {
            package: "SELECTED_CLAIM".to_owned(),
            field: "text".to_owned(),
        })
    );
    assert_eq!(
        read(&altered(|value| {
            package(value, "PARENT")["max_items"] = json!({"parents": 3});
        })),
        Err(CatalogueError::MaxItems {
            package: "PARENT".to_owned(),
            field: "parents".to_owned(),
        })
    );
    // A field type that is neither a value type nor an item type, alone or
    // in a list; in a package or in an item type.
    assert_eq!(
        read(&altered(|value| {
            package(value, "PARENT")["field_types"]["parent_elements"] =
                json!("list of parent_thing");
        })),
        Err(CatalogueError::FieldType {
            owner: "PARENT".to_owned(),
            field: "parent_elements".to_owned(),
        })
    );
    assert_eq!(
        read(&altered(|value| {
            package(value, "SELECTED_CLAIM")["field_types"]["undeveloped"] = json!("bool");
        })),
        Err(CatalogueError::FieldType {
            owner: "SELECTED_CLAIM".to_owned(),
            field: "undeveloped".to_owned(),
        })
    );
    assert_eq!(
        read(&altered(|value| {
            if let Some(item) = value["item_types"]
                .as_array_mut()
                .and_then(|items| items.iter_mut().find(|item| item["id"] == "term"))
            {
                item["fields"]["term"]["type"] = json!("text");
            }
        })),
        Err(CatalogueError::FieldType {
            owner: "term".to_owned(),
            field: "term".to_owned(),
        })
    );
    assert_eq!(
        read(&altered(|value| {
            if let Some(item) = value["item_types"]
                .as_array_mut()
                .and_then(|items| items.iter_mut().find(|item| item["id"] == "parent_element"))
            {
                item["extends"] = json!("node");
            }
        })),
        Err(CatalogueError::FieldType {
            owner: "parent_element".to_owned(),
            field: "extends".to_owned(),
        })
    );
    // `review_result` without one of the four assessment codes.
    assert_eq!(
        read(&altered(|value| {
            if let Some(codes) = value["review_result"]["assessment_codes"].as_array_mut() {
                codes.retain(|code| code["id"] != "cannot_judge");
            }
        })),
        Err(CatalogueError::AssessmentCode("cannot_judge".to_owned()))
    );
    // The `partial` state missing from the registry.
    assert_eq!(
        read(&altered(|value| {
            if let Some(states) = value["availability_states"].as_array_mut() {
                states.retain(|state| state["id"] != "partial");
            }
        })),
        Err(CatalogueError::AvailabilityState("partial".to_owned()))
    );
    // Contract 4's keys are required.
    for key in ["when_partial", "item_types", "review_result", "value_types"] {
        assert!(
            matches!(
                read(&altered(|value| {
                    value.as_object_mut().map(|object| object.remove(key));
                })),
                Err(CatalogueError::Unreadable(_))
            ),
            "{key}"
        );
    }
}
