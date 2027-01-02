//! Review packets (milestone 4, step 3, G1): a node's packet built from the
//! catalogue and the case (PK1), every package under the catalogue's field
//! names in the state its rule gives (PK2, PK3), the pre-checks for the node
//! (PK4), every parent and strategy listed (V21, V25), the marks of
//! a pass that found nothing (PK7), and the checks of a finding filed from a
//! packet (PK9). The case is `testdata/sacm/review-packets.sacm.xmi`.

use std::collections::{BTreeMap, BTreeSet};

use af_gsn::commands::TextField;
use af_gsn::view::{View, view};
use af_review::{
    Availability, Case, Change, Content, Packet, PacketPackage, PrecheckOutcome, Refusal, Review,
    Sources, State, check_from_packet, packet,
};
use af_sccg::{Catalogue, built_in};
use af_session::Session;
use af_terms::glossary;
use sacm::model::Document;
use sacm::xmi::{self, Mode, ReadOptions};
use serde_json::{Value, json};

mod payload_schema;

const SAMPLE: &str = include_str!("../../../testdata/sacm/review-packets.sacm.xmi");

fn parse(text: &str) -> Document {
    match xmi::read(
        text.as_bytes(),
        &ReadOptions::default().with_mode(Mode::Strict),
    ) {
        Ok(output) => output.into_document(),
        Err(error) => panic!("setup: {error:?}"),
    }
}

fn catalogue() -> &'static Catalogue {
    built_in().unwrap_or_else(|error| panic!("{error:?}"))
}

struct Held {
    document: Document,
    view: View,
    language: &'static str,
}

impl Held {
    fn new(document: Document, language: &'static str) -> Self {
        let view = view(&document, language);
        Self {
            document,
            view,
            language,
        }
    }

    fn sample() -> Self {
        Self::new(parse(SAMPLE), "en")
    }

    fn case(&self) -> Case<'_> {
        Case {
            document: &self.document,
            view: &self.view,
            catalogue: catalogue(),
        }
    }

    fn packet(&self, review: &Review, node: &str, intent: Option<&str>) -> Result<Packet, Refusal> {
        self.packet_for(review, node, intent, &BTreeSet::new())
    }

    /// The packet read for the review that filed `current`.
    fn packet_for(
        &self,
        review: &Review,
        node: &str,
        intent: Option<&str>,
        current: &BTreeSet<String>,
    ) -> Result<Packet, Refusal> {
        let terms = glossary(&self.document, self.language);
        packet(
            self.case(),
            Sources {
                glossary: &terms,
                review,
                current,
            },
            node,
            intent,
        )
    }

    fn built(&self, node: &str) -> Packet {
        self.packet(&Review::new(), node, None)
            .unwrap_or_else(|refusal| panic!("no packet of {node}: {refusal:?}"))
    }
}

fn package<'a>(packet: &'a Packet, id: &str) -> &'a PacketPackage {
    packet
        .data_packages
        .iter()
        .find(|package| package.id == id)
        .unwrap_or_else(|| panic!("{} has no {id}", packet.element.element_id))
}

fn field<'a>(packet: &'a Packet, id: &str, name: &str) -> &'a Value {
    package(packet, id)
        .data
        .as_ref()
        .and_then(|data| data.get(name))
        .unwrap_or_else(|| panic!("{id} has no {name}"))
}

/// The element ids of a list field.
fn ids(value: &Value) -> Vec<&str> {
    value
        .as_array()
        .map(|items| {
            items
                .iter()
                .filter_map(|item| item["element_id"].as_str())
                .collect()
        })
        .unwrap_or_default()
}

/// The parents `PARENT` lists, each as (id, relationship), in its order.
fn parents(packet: &Packet) -> Vec<(String, String)> {
    field(packet, "PARENT", "parent_elements")
        .as_array()
        .map(|items| {
            items
                .iter()
                .map(|item| {
                    (
                        item["element_id"].as_str().unwrap_or_default().to_owned(),
                        item["relationship_type"]
                            .as_str()
                            .unwrap_or_default()
                            .to_owned(),
                    )
                })
                .collect()
        })
        .unwrap_or_default()
}

fn parent_is(packet: &Packet, id: &str, relationship: &str) {
    assert_eq!(
        parents(packet),
        [(id.to_owned(), relationship.to_owned())],
        "{}",
        packet.element.element_id
    );
}

fn state(packet: &Packet, id: &str) -> Availability {
    package(packet, id).state
}

fn reason(packet: &Packet, id: &str) -> (&'static str, Vec<String>) {
    let reason = package(packet, id)
        .reason
        .clone()
        .unwrap_or_else(|| panic!("{id} has no reason"));
    (reason.code, reason.arguments)
}

/// Every node of the sample that has a profile.
const NODES: [&str; 18] = [
    "G1", "C1", "A1", "S1", "J1", "G2", "CG1", "C2", "Sn1", "G3", "S2", "S3", "G4", "Sn2", "G5",
    "G6", "Sn3", "G7",
];

#[test]
fn pk1_the_packet_holds_the_profile_passes_and_guidelines_as_published() {
    let held = Held::sample();
    let catalogue = catalogue();
    let g1 = held.built("G1");
    assert_eq!(g1.sccg_version, catalogue.sccg_version);
    assert_eq!(g1.schema_version, catalogue.schema_version);
    assert_eq!(
        (
            g1.element.element_id.as_str(),
            g1.element.identifier.as_str(),
            g1.element.element_role.as_str(),
            g1.element.element_type.as_str()
        ),
        ("G1", "G1", "claim", "GSN Goal")
    );
    assert_eq!(g1.profile.id, "claim_review");
    assert_eq!(g1.when_unavailable, catalogue.when_unavailable);
    assert_eq!(g1.review_pass_merge, catalogue.review_pass_merge);
    assert_eq!(g1.availability_states, catalogue.availability_states);
    // Four passes, each instruction with its question in it.
    let passes: Vec<&str> = g1
        .passes
        .iter()
        .filter_map(|pass| pass.id.as_deref())
        .collect();
    assert_eq!(passes, ["wording", "structure", "sufficiency", "reasoning"]);
    for pass in &g1.passes {
        let (Some(instruction), Some(question)) = (&pass.instruction, &pass.question) else {
            panic!("{pass:?} has no instruction");
        };
        assert!(instruction.contains(question.as_str()) && !instruction.contains("{question}"));
    }
    // Each guideline whole, in the profile's order, distinguish_from too.
    let profile = catalogue
        .review_profiles
        .iter()
        .find(|profile| profile.id == "claim_review")
        .unwrap_or_else(|| panic!("no claim_review"));
    let sent: Vec<&str> = g1
        .guidelines
        .iter()
        .map(|guideline| guideline.id.as_str())
        .collect();
    assert_eq!(sent, profile.guideline_ids);
    let cl4 = g1
        .guidelines
        .iter()
        .find(|guideline| guideline.id == "CL.4")
        .unwrap_or_else(|| panic!("no CL.4"));
    assert_eq!(Some(cl4), catalogue.guideline("CL.4"));
    assert!(!cl4.distinguish_from.is_empty());
    // A profile without passes is one pass with no instruction.
    let sn1 = held.built("Sn1");
    assert_eq!(sn1.profile.id, "evidence_review");
    assert_eq!(sn1.passes.len(), 1);
    assert_eq!(
        (
            sn1.passes[0].id.as_ref(),
            sn1.passes[0].instruction.as_ref()
        ),
        (None, None)
    );
    assert_eq!(sn1.passes[0].guideline_ids.len(), sn1.guidelines.len());
}

#[test]
fn pk1_a_packet_is_the_same_each_time_and_its_json_is_snake_case() {
    let held = Held::sample();
    for node in NODES {
        assert_eq!(held.built(node), held.built(node), "{node}");
    }
    let json = serde_json::to_value(held.built("G1")).unwrap_or_else(|error| panic!("{error}"));
    for key in [
        "sccg_version",
        "schema_version",
        "element",
        "profile",
        "when_unavailable",
        "availability_states",
        "review_pass_merge",
        "review_result",
        "passes",
        "guidelines",
        "data_packages",
        "prechecks",
    ] {
        assert!(json.get(key).is_some(), "no {key}");
    }
    assert_eq!(json["data_packages"][0]["state"], json!("available"));
}

/// SCCG 0.12's `review_result` (G5 of the SCCG 0.12 plan, L6a): every
/// packet, with passes or without, carries the instruction verbatim and the
/// four assessment codes, each with its meaning, in the catalogue's order,
/// and a packet for one pass keeps them. The pass and review states are the
/// tool's and are not sent.
#[test]
fn g5_every_packet_carries_the_review_result_instruction_and_the_four_assessment_codes() {
    let held = Held::sample();
    let catalogue = catalogue();
    let published = &catalogue.review_result;
    assert!(
        published
            .instruction
            .starts_with("Return one assessment per requested guideline")
            && published.instruction.contains("Cite the guideline ID"),
        "{}",
        published.instruction
    );
    for node in NODES {
        let built = held.built(node);
        assert_eq!(
            built.review_result.instruction, published.instruction,
            "{node}"
        );
        let codes: Vec<(&str, &str)> = built
            .review_result
            .assessment_codes
            .iter()
            .map(|code| (code.id.as_str(), code.meaning.as_str()))
            .collect();
        let expected: Vec<(&str, &str)> = published
            .assessment_codes
            .iter()
            .map(|code| (code.id.as_str(), code.meaning.as_str()))
            .collect();
        assert_eq!(codes, expected, "{node}");
        let ids: Vec<&str> = codes.iter().map(|(id, _)| *id).collect();
        assert_eq!(
            ids,
            ["finding", "no_finding", "not_applicable", "cannot_judge"],
            "{node}"
        );
        assert!(
            codes.iter().all(|(_, meaning)| !meaning.is_empty()),
            "{node}"
        );
    }
    let wording = held
        .built("G1")
        .of_pass("wording")
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    assert_eq!(wording.review_result, held.built("G1").review_result);
    let json = serde_json::to_value(held.built("G1")).unwrap_or_else(|error| panic!("{error}"));
    let sent = json["review_result"]
        .as_object()
        .unwrap_or_else(|| panic!("{json}"));
    assert_eq!(
        sent.keys().map(String::as_str).collect::<BTreeSet<_>>(),
        BTreeSet::from(["assessment_codes", "instruction"])
    );
    assert_eq!(
        json["review_result"]["assessment_codes"][3]["id"],
        json!("cannot_judge")
    );
}

#[test]
fn pk2_every_field_sent_is_one_the_catalogue_publishes_and_every_required_one_is_there() {
    let held = Held::sample();
    let catalogue = catalogue();
    for node in NODES {
        let built = held.built(node);
        let profile = catalogue
            .review_profiles
            .iter()
            .find(|profile| profile.id == built.profile.id)
            .unwrap_or_else(|| panic!("no profile"));
        // Every package the profile names, in its order, required first,
        // and no other: the history too is the profile's (#1040, G4).
        let expected: Vec<&str> = profile
            .required_data
            .iter()
            .chain(&profile.optional_data)
            .map(String::as_str)
            .collect();
        let sent: Vec<&str> = built
            .data_packages
            .iter()
            .map(|each| each.id.as_str())
            .collect();
        assert_eq!(sent, expected, "{node}");
        for each in &built.data_packages {
            assert_eq!(
                each.required,
                profile.required_data.contains(&each.id),
                "{node} {}",
                each.id
            );
            let definition = catalogue
                .data_package(&each.id)
                .unwrap_or_else(|| panic!("no package {}", each.id));
            match (&each.data, each.state) {
                (Some(data), Availability::Available | Availability::Empty) => {
                    for name in data.keys() {
                        assert!(
                            definition.has_field(name),
                            "{node} {}: {name} is not published",
                            each.id
                        );
                    }
                    for name in &definition.required_fields {
                        assert!(data.contains_key(name), "{node} {}: no {name}", each.id);
                    }
                    assert!(each.reason.is_none());
                }
                (None, Availability::NotImplemented) => assert!(each.reason.is_some()),
                other => panic!("{node} {}: {other:?}", each.id),
            }
        }
    }
}

#[test]
fn pk2_the_carriers_of_the_top_claim() {
    let held = Held::sample();
    let g1 = held.built("G1");
    // The selected element, with its undeveloped mark.
    assert_eq!(field(&g1, "SELECTED_CLAIM", "element_type"), "GSN Goal");
    assert_eq!(
        field(&g1, "SELECTED_CLAIM", "text"),
        "The AEB function is acceptably safe within its ODD."
    );
    assert_eq!(field(&g1, "SELECTED_CLAIM", "undeveloped"), false);
    // A top claim has no parent: a fact about the case, so empty.
    assert_eq!(state(&g1, "PARENT"), Availability::Empty);
    assert_eq!(field(&g1, "PARENT", "parent_elements"), &json!([]));
    // Its Strategy, with the justification attached to it.
    assert_eq!(state(&g1, "STRATEGY"), Availability::Available);
    let strategies = field(&g1, "STRATEGY", "strategy_elements");
    assert_eq!(ids(strategies), ["S1"]);
    assert_eq!(strategies[0]["element_type"], "GSN Strategy");
    assert_eq!(ids(&strategies[0]["strategy_context"]), ["J1"]);
    // Not a confidence claim: nothing is its confidence argument's.
    assert_eq!(state(&g1, "CONFIDENCE_OF"), Availability::Empty);
    assert_eq!(
        field(&g1, "CONFIDENCE_OF", "assurance_claim_points"),
        &json!([])
    );
    assert_eq!(ids(field(&g1, "CHILDREN", "child_elements")), ["S1"]);
    assert_eq!(
        ids(field(&g1, "DIRECT_CONTEXT", "context_elements")),
        ["C1"]
    );
    assert_eq!(ids(field(&g1, "DIRECT_CONTEXT", "assumptions")), ["A1"]);
    assert_eq!(
        field(&g1, "DIRECT_CONTEXT", "assumptions")[0]["element_type"],
        "GSN Assumption"
    );
    assert_eq!(state(&g1, "INHERITED_CONTEXT"), Availability::Empty);
    // The way down to every piece of evidence, nearest first, then in the
    // argument's order (SCCG 0.12.0).
    assert_eq!(
        ids(field(&g1, "EVIDENCE_PATH", "path_elements")),
        ["S1", "G2", "G3", "S2", "S3", "G4", "G6"]
    );
    assert_eq!(
        ids(field(&g1, "EVIDENCE_PATH", "evidence_items")),
        ["Sn1", "Sn2", "Sn3"]
    );
    // No carrier for the basis or the standards.
    assert_eq!(reason(&g1, "EVIDENCE_BASIS").0, "AF-REVIEW-020");
    assert_eq!(reason(&g1, "STANDARD_LINKS").0, "AF-REVIEW-020");
    // The terms its texts use, with their definitions.
    assert_eq!(
        field(&g1, "PROJECT_GLOSSARY", "terms"),
        &json!([
            {"term": "AEB", "definition": "Braking the vehicle applies by itself to avoid or reduce a collision."},
            {"term": "ODD", "definition": "The conditions under which the function is designed to operate."}
        ])
    );
    // No review yet: the history is empty, and so is the intent.
    assert_eq!(state(&g1, "CHANGE_HISTORY"), Availability::Empty);
}

/// SCCG 0.12.1: `evidence_review` requires INHERITED_CONTEXT, and
/// `justification_review` may send it. Evidence and a justification get it
/// by the same walk as a claim, each item with its `distance` and
/// `through`.
#[test]
fn pk2_evidence_and_a_justification_inherit_their_ancestors_context() {
    let held = Held::sample();
    let sn1 = held.built("Sn1");
    let inherited = package(&sn1, "INHERITED_CONTEXT");
    assert!(inherited.required, "evidence_review requires it");
    assert_eq!(inherited.state, Availability::Available);
    // C2 is G2's own, one link up; C1 and A1 are G1's, three links up
    // through S1; each reaches Sn1 through its parent G2.
    let contexts = field(&sn1, "INHERITED_CONTEXT", "ancestor_context");
    assert_eq!(ids(contexts), ["C2", "C1"]);
    assert_eq!(entry(contexts, "C2")["distance"], 1);
    assert_eq!(entry(contexts, "C1")["distance"], 3);
    assert_eq!(entry(contexts, "C1")["through"], json!(["G2"]));
    let assumptions = field(&sn1, "INHERITED_CONTEXT", "ancestor_assumptions");
    assert_eq!(ids(assumptions), ["A1"]);
    assert_eq!(entry(assumptions, "A1")["distance"], 3);
    // J1 is attached in context of S1: G1's context, two links up.
    let j1 = held.built("J1");
    let inherited = package(&j1, "INHERITED_CONTEXT");
    assert!(
        !inherited.required,
        "justification_review sends it if it can"
    );
    assert_eq!(inherited.state, Availability::Available);
    let contexts = field(&j1, "INHERITED_CONTEXT", "ancestor_context");
    assert_eq!(ids(contexts), ["C1"]);
    assert_eq!(entry(contexts, "C1")["distance"], 2);
    assert_eq!(entry(contexts, "C1")["through"], json!(["S1"]));
    assert_eq!(
        ids(field(&j1, "INHERITED_CONTEXT", "ancestor_assumptions")),
        ["A1"]
    );
}

#[test]
fn pk2_a_challenge_is_no_child_and_ancestors_give_their_context() {
    let held = Held::sample();
    let g2 = held.built("G2");
    // CG1 challenges G2, and is not its child (SCCG 0.12.1, V22): it is
    // reviewed in its own packet, with G2 as its PARENT.
    assert_eq!(ids(field(&g2, "CHILDREN", "child_elements")), ["Sn1"]);
    assert_eq!(
        field(&g2, "CHILDREN", "relationship_types"),
        &json!(["SupportedBy"])
    );
    // Its parent is the Strategy it is under, by support.
    parent_is(&g2, "S1", "SupportedBy");
    // A case of one module names no module.
    assert!(
        field(&g2, "PARENT", "parent_elements")[0]
            .get("module")
            .is_none()
    );
    // G1's context and assumption, through S1, which has none of its own
    // (a justification is not inherited).
    assert_eq!(
        ids(field(&g2, "INHERITED_CONTEXT", "ancestor_context")),
        ["C1"]
    );
    assert_eq!(
        ids(field(&g2, "INHERITED_CONTEXT", "ancestor_assumptions")),
        ["A1"]
    );
    // The context it shares with G3 is its own.
    assert_eq!(
        ids(field(&g2, "DIRECT_CONTEXT", "context_elements")),
        ["C2"]
    );
    // The counter goal hangs from what it challenges.
    let cg1 = held.built("CG1");
    assert_eq!(cg1.profile.id, "challenge_review");
    assert_eq!(cg1.element.element_type, "GSN Counter Claim");
    parent_is(&cg1, "G2", "Challenges");
    // A justification hangs from its Strategy, which is its STRATEGY.
    let j1 = held.built("J1");
    parent_is(&j1, "S1", "InContextOf");
    let strategies = field(&j1, "STRATEGY", "strategy_elements");
    assert_eq!(ids(strategies), ["S1"]);
    assert_eq!(ids(&strategies[0]["strategy_context"]), ["J1"]);
}

/// The document evidence cites is reviewed with the evidence, and no other
/// packet lists it (SCCG 0.21.0, #2044).
#[test]
fn only_evidence_has_an_evidence_item() {
    let held = Held::sample();
    for node in ["G1", "C1", "A1", "S1", "J1", "CG1", "Sn1"] {
        let packet = held.built(node);
        let listed = (packet.data_packages.iter()).any(|package| package.id == "EVIDENCE_ITEM");
        assert_eq!(listed, node == "Sn1", "{node}");
    }
}

#[test]
fn pk2_evidence_gives_its_location_version_and_date() {
    let held = Held::sample();
    let sn1 = held.built("Sn1");
    assert_eq!(state(&sn1, "EVIDENCE_ITEM"), Availability::Available);
    assert_eq!(field(&sn1, "EVIDENCE_ITEM", "element_id"), "Sn1");
    assert_eq!(field(&sn1, "EVIDENCE_ITEM", "element_type"), "GSN Solution");
    assert_eq!(
        field(&sn1, "EVIDENCE_ITEM", "location"),
        "reports/vr-04-rev-c.pdf"
    );
    assert_eq!(field(&sn1, "EVIDENCE_ITEM", "version"), "C");
    assert_eq!(field(&sn1, "EVIDENCE_ITEM", "date"), "2026-05-02");
    // Not said, or no carrier: left out, as an optional field may be.
    let data = package(&sn1, "EVIDENCE_ITEM")
        .data
        .as_ref()
        .unwrap_or_else(|| panic!("no data"));
    for absent in ["artifact_type", "owner", "status", "cited_section"] {
        assert!(!data.contains_key(absent), "{absent}");
    }
    // An owner and a status, once the Artifact says them (V38, #1416).
    let vr = r#"<name content="Validation report VR-04" /></artifactElement>"#;
    let label = |id: &str, key: &str, text: &str| {
        format!(
            r#"<taggedValue xmi:id="{id}"><key><value content="{key}"/></key><content><value content="{text}"/></content></taggedValue>"#
        )
    };
    let said = SAMPLE.replacen(
        vr,
        &format!(
            r#"<name content="Validation report VR-04" />{}{}</artifactElement>"#,
            label("tv_o", af_gsn::evidence::OWNER_KEY, "Validation team"),
            label("tv_s", af_gsn::evidence::STATUS_KEY, "Approved")
        ),
        1,
    );
    let said = Held::new(parse(&said), "en").built("Sn1");
    assert_eq!(field(&said, "EVIDENCE_ITEM", "owner"), "Validation team");
    assert_eq!(field(&said, "EVIDENCE_ITEM", "status"), "Approved");
    // Evidence citing a whole report gives what it has: no location.
    let sn2 = held.built("Sn2");
    let data = package(&sn2, "EVIDENCE_ITEM")
        .data
        .as_ref()
        .unwrap_or_else(|| panic!("no data"));
    assert!(!data.contains_key("location") && !data.contains_key("version"));
}

#[test]
fn v21_v25_every_parent_and_strategy_is_listed_in_argument_order() {
    let held = Held::sample();
    // G4 is under S2 and S3: both, in the argument's order, each by its
    // relationship (SCCG 0.12.0's `parent_elements`).
    let g4 = held.built("G4");
    assert_eq!(state(&g4, "PARENT"), Availability::Available);
    assert_eq!(
        parents(&g4),
        [
            ("S2".to_owned(), "SupportedBy".to_owned()),
            ("S3".to_owned(), "SupportedBy".to_owned())
        ]
    );
    // Its ancestors are not one chain: INHERITED_CONTEXT walks both ways
    // up (#1397, L2a).
    assert_eq!(state(&g4, "INHERITED_CONTEXT"), Availability::Available);
    // G3 is developed through both Strategies: both listed, each with its
    // context, sent even when empty.
    let g3 = held.built("G3");
    assert_eq!(state(&g3, "STRATEGY"), Availability::Available);
    let strategies = field(&g3, "STRATEGY", "strategy_elements");
    assert_eq!(ids(strategies), ["S2", "S3"]);
    for strategy in strategies.as_array().into_iter().flatten() {
        assert!(strategy["strategy_context"].is_array(), "{strategy}");
    }
    parent_is(&g3, "S1", "SupportedBy");
    // C2 is the context of G2 and G3.
    let c2 = held.built("C2");
    assert_eq!(
        parents(&c2),
        [
            ("G2".to_owned(), "InContextOf".to_owned()),
            ("G3".to_owned(), "InContextOf".to_owned())
        ]
    );
    // No package of any node gives AF-REVIEW-019, which is retired.
    for node in NODES {
        for each in &held.built(node).data_packages {
            assert!(
                each.reason
                    .as_ref()
                    .is_none_or(|reason| reason.code != "AF-REVIEW-019"),
                "{node}: {}",
                each.id
            );
        }
    }
    // G6, below only S3, has one parent, and its ancestors are one chain
    // through G3 to G1.
    let g6 = held.built("G6");
    parent_is(&g6, "S3", "SupportedBy");
    assert_eq!(
        ids(field(&g6, "INHERITED_CONTEXT", "ancestor_context")),
        ["C2", "C1"]
    );
}

#[test]
fn pk4_the_prechecks_of_the_node_with_their_interpretation() {
    let held = Held::sample();
    let results = |node: &str| -> Vec<(String, PrecheckOutcome)> {
        held.built(node)
            .prechecks
            .iter()
            .map(|result| (result.precheck_id.clone(), result.result))
            .collect()
    };
    let o = |id: &str, outcome| (id.to_owned(), outcome);
    use PrecheckOutcome::{Candidate, Clear};
    // A claim gets the claim checks; G7 is supported directly by a
    // sub-claim and reaches no evidence.
    assert_eq!(
        results("G7"),
        [
            o("check-explicit-strategy", Candidate),
            o("check-evidence-trace", Candidate),
            // SCCG 0.16.0's CL.1 pre-check.
            o("check-claim-requirement-phrasing", Clear)
        ]
    );
    assert_eq!(
        results("G1"),
        [
            o("check-explicit-strategy", Clear),
            o("check-evidence-trace", Clear),
            o("check-claim-requirement-phrasing", Clear)
        ]
    );
    // Evidence gets the evidence checks: a whole report with nothing
    // controlled; a live wiki page.
    assert_eq!(
        results("Sn2"),
        [
            o("check-evidence-citation-precision", Candidate),
            o("check-evidence-control-attributes", Candidate),
            o("check-evidence-state-fixed", Clear),
            // SCCG 0.12.0's EV.10 pre-check (#1397, L3).
            o("check-evidence-restated", Clear),
        ]
    );
    assert_eq!(
        results("Sn3")[2],
        o("check-evidence-state-fixed", Candidate)
    );
    assert!(results("Sn1").iter().all(|(_, outcome)| *outcome == Clear));
    let sn2 = held.built("Sn2");
    let control = &sn2.prechecks[1];
    assert_eq!(
        control.missing_fields,
        ["owner", "version", "status", "date", "location"]
    );
    let catalogue = catalogue();
    let published = catalogue
        .prechecks
        .iter()
        .find(|each| each.id == control.precheck_id)
        .unwrap_or_else(|| panic!("no precheck"));
    assert_eq!(control.interpretation, published.interpretation);
    // A Strategy gets none.
    assert!(results("S1").is_empty());
}

#[test]
fn pk2_the_intent_and_the_history_are_the_users_and_the_reviews() {
    let held = Held::sample();
    let mut review = Review::new();
    review
        .file(
            held.case(),
            "G2",
            Content {
                guidelines: vec!["CL.1".to_owned()],
                problem: "Mitigated how far?".to_owned(),
                repair: None,
                doubt: None,
            },
            Some("Ada"),
            1.0,
        )
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    let built = held
        .packet(&review, "G2", Some("  Look at the wording.  "))
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    assert_eq!(
        field(&built, "USER_REVIEW_INTENT", "review_intent"),
        "Look at the wording."
    );
    assert_eq!(state(&built, "CHANGE_HISTORY"), Availability::Available);
    let prior = field(&built, "CHANGE_HISTORY", "prior_findings");
    assert_eq!(prior[0]["finding_id"], "F1");
    assert_eq!(prior[0]["guideline_ids"], json!(["CL.1"]));
    assert_eq!(prior[0]["status"], "open");
    // G1's packet names G2 (in its path), so the finding is in its history
    // too; Sn3's does not.
    let g1 = held
        .packet(&review, "G1", None)
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    assert_eq!(state(&g1, "CHANGE_HISTORY"), Availability::Available);
    // No profile names the intent: it is sent only when given, after the
    // profile's packages, as optional.
    assert!(
        !g1.data_packages
            .iter()
            .any(|each| each.id == "USER_REVIEW_INTENT")
    );
    let last = built
        .data_packages
        .last()
        .unwrap_or_else(|| panic!("no packages"));
    assert_eq!(
        (last.id.as_str(), last.required),
        ("USER_REVIEW_INTENT", false)
    );
    let blank = held
        .packet(&review, "G2", Some("   "))
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    assert!(
        !blank
            .data_packages
            .iter()
            .any(|each| each.id == "USER_REVIEW_INTENT")
    );
    let sn3 = held
        .packet(&review, "Sn3", None)
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    assert_eq!(state(&sn3, "CHANGE_HISTORY"), Availability::Empty);
}

/// An Assumption, a Justification and a Context are challenged (#1024):
/// SCCG 0.11.0's profiles for them had no SU.1, so the application added it
/// to their packets; 0.12.0's have it, so their packets carry it from the
/// catalogue, once, as the profile lists it, whole, in the profile's one
/// pass. A counter goal's profile is left as
/// SCCG publishes it.
#[test]
fn issue_1024_an_assumption_justification_and_context_packet_carry_su1() {
    let held = Held::sample();
    for (node, profile_id) in [
        ("A1", "assumption_review"),
        ("J1", "justification_review"),
        ("C1", "context_review"),
    ] {
        let built = held.built(node);
        assert_eq!(built.profile.id, profile_id);
        let profile = catalogue()
            .review_profiles
            .iter()
            .find(|profile| profile.id == profile_id)
            .unwrap_or_else(|| panic!("no {profile_id}"));
        let sent: Vec<&str> = built
            .guidelines
            .iter()
            .map(|guideline| guideline.id.as_str())
            .collect();
        assert_eq!(
            sent.iter().filter(|id| **id == "SU.1").count(),
            1,
            "{node}: {sent:?}"
        );
        assert_eq!(
            built
                .guidelines
                .iter()
                .find(|guideline| guideline.id == "SU.1"),
            catalogue().guideline("SU.1")
        );
        // The profile's own guidelines, in its order, with SU.1 among them:
        // SCCG 0.12.0 lists it, so the packet's are exactly the profile's.
        assert!(
            profile.guideline_ids.iter().any(|id| id == "SU.1"),
            "{node}"
        );
        assert_eq!(sent, profile.guideline_ids, "{node}");
        // The one pass carries it: a challenge cites it there, with no pass.
        let challenge_pass: Vec<Option<&str>> = built
            .passes
            .iter()
            .filter(|pass| pass.guideline_ids.iter().any(|id| id == "SU.1"))
            .map(|pass| pass.id.as_deref())
            .collect();
        assert_eq!(challenge_pass, [None], "{node}");
        assert_eq!(built.passes.len(), 1);
        assert_eq!(built.passes[0].guideline_ids, sent);
        ok_check(&held, &built, node);
    }
    // A counter goal is not challenged: its profile is SCCG's.
    let cg1 = held.built("CG1");
    assert_eq!(cg1.profile.id, "challenge_review");
    assert!(
        !cg1.guidelines
            .iter()
            .any(|guideline| guideline.id == "SU.1")
    );
}

/// A challenge citing SU.1 from `built`, in its one pass, passes the checks
/// of a finding filed from a packet (PK9).
fn ok_check(held: &Held, built: &Packet, node: &str) {
    check_from_packet(held.case(), built, node, None, &["SU.1".to_owned()])
        .unwrap_or_else(|refusal| panic!("{node}: {refusal:?}"));
}

/// A context's packet lists its prior findings (#1040): SCCG 0.11.0's
/// `context_review` listed no `CHANGE_HISTORY`, and a context's packet then
/// hid its open prior findings from an agent told to cite them or say they
/// no longer apply. SCCG 0.12.0's names it, as optional, and the packet
/// sends it from the catalogue, in the profile's place, before the intent.
#[test]
fn issue_1040_a_context_packet_lists_its_prior_findings() {
    let held = Held::sample();
    let profile = catalogue()
        .review_profiles
        .iter()
        .find(|profile| profile.id == "context_review")
        .unwrap_or_else(|| panic!("no context_review"));
    let mut review = Review::new();
    review
        .file(
            held.case(),
            "C1",
            Content {
                guidelines: vec!["AR.6".to_owned()],
                problem: "The ODD is not defined.".to_owned(),
                repair: None,
                doubt: None,
            },
            Some("Ada"),
            1.0,
        )
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    let built = held
        .packet(&review, "C1", Some("The ODD."))
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    assert_eq!(built.profile.id, "context_review");
    assert_eq!(state(&built, "CHANGE_HISTORY"), Availability::Available);
    let prior = field(&built, "CHANGE_HISTORY", "prior_findings");
    assert_eq!(prior[0]["finding_id"], "F1");
    assert_eq!(prior[0]["element_id"], "C1");
    assert_eq!(prior[0]["status"], "open");
    let sent: Vec<(&str, bool)> = built
        .data_packages
        .iter()
        .map(|each| (each.id.as_str(), each.required))
        .collect();
    let at = profile.required_data.len()
        + profile
            .optional_data
            .iter()
            .position(|id| id == "CHANGE_HISTORY")
            .unwrap_or_else(|| panic!("context_review names no CHANGE_HISTORY"));
    assert_eq!(sent[at], ("CHANGE_HISTORY", false));
    assert_eq!(sent.last(), Some(&("USER_REVIEW_INTENT", false)));
    assert_eq!(
        sent.iter()
            .filter(|(id, _)| *id == "CHANGE_HISTORY")
            .count(),
        1
    );
}

/// The guard of G4 (#1397): Forge sends what the catalogue's profiles name
/// and adds nothing, so the catalogue must give SU.1 wherever a challenge
/// reaches (#1024) and `CHANGE_HISTORY` in every profile, which a packet
/// needs for its prior findings (#1040, AF-REVIEW-022).
#[test]
fn g4_the_catalogue_gives_su1_and_the_history_where_forge_relies_on_them() {
    let catalogue = catalogue();
    for profile in &catalogue.review_profiles {
        assert!(
            profile
                .required_data
                .iter()
                .chain(&profile.optional_data)
                .any(|id| id == "CHANGE_HISTORY"),
            "{} names no CHANGE_HISTORY",
            profile.id
        );
    }
    for id in [
        "claim_review",
        "strategy_review",
        "evidence_review",
        "assumption_review",
        "justification_review",
        "context_review",
    ] {
        let profile = catalogue
            .review_profiles
            .iter()
            .find(|profile| profile.id == id)
            .unwrap_or_else(|| panic!("no {id}"));
        assert!(
            profile.guideline_ids.iter().any(|each| each == "SU.1"),
            "{id} has no SU.1"
        );
    }
}

/// The packet follows the catalogue's own profiles (#1397, G4): a profile
/// that leaves out `CHANGE_HISTORY` or SU.1 gives a packet without them,
/// as SCCG publishes it; the application adds neither.
#[test]
fn g4_a_profile_without_the_history_or_su1_gives_a_packet_without_them() {
    let mut json: Value =
        serde_json::from_str(af_sccg::built_in_source()).unwrap_or_else(|error| panic!("{error}"));
    let context = json["review_profiles"]
        .as_array_mut()
        .and_then(|profiles| {
            profiles
                .iter_mut()
                .find(|profile| profile["id"] == "context_review")
        })
        .unwrap_or_else(|| panic!("context_review"));
    for list in ["optional_data", "guideline_ids"] {
        if let Some(ids) = context[list].as_array_mut() {
            ids.retain(|id| id != "CHANGE_HISTORY" && id != "SU.1");
        }
    }
    let without = af_sccg::read(&json.to_string()).unwrap_or_else(|error| panic!("{error:?}"));
    let held = Held::sample();
    let terms = glossary(&held.document, held.language);
    let review = Review::new();
    let built = packet(
        Case {
            document: &held.document,
            view: &held.view,
            catalogue: &without,
        },
        Sources {
            glossary: &terms,
            review: &review,
            current: &BTreeSet::new(),
        },
        "C1",
        None,
    )
    .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    assert_eq!(built.profile.id, "context_review");
    assert!(
        !built
            .data_packages
            .iter()
            .any(|each| each.id == "CHANGE_HISTORY")
    );
    assert!(
        !built
            .guidelines
            .iter()
            .any(|guideline| guideline.id == "SU.1")
    );
    assert!(built.passes.iter().all(|pass| pass.id.is_none()));
}

/// An agent's word that a prior finding no longer applies is in the packet
/// while it is live (#832, MF23), so that a later pass sees it before citing
/// the finding, which would take it away; resolved, it is history, and the
/// packet is as it was.
#[test]
fn issue_832_a_prior_finding_said_no_longer_to_apply_carries_the_word_while_open() {
    let held = Held::sample();
    let mut review = Review::new();
    review
        .file(
            held.case(),
            "G2",
            Content {
                guidelines: vec!["CL.1".to_owned()],
                problem: "Mitigated how far?".to_owned(),
                repair: None,
                doubt: None,
            },
            Some("Ada"),
            1.0,
        )
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    let prior = |review: &Review| {
        let built = held
            .packet(review, "G2", None)
            .unwrap_or_else(|refusal| panic!("{refusal:?}"));
        field(&built, "CHANGE_HISTORY", "prior_findings")[0].clone()
    };
    assert!(prior(&review).get("no_longer_applies").is_none());
    review
        .no_longer_applies_by(
            held.case(),
            "F1",
            "G2",
            Some("wording"),
            "G2 now says by how much.",
            Some("Bo"),
            Some("Claude Code"),
            2.0,
        )
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    assert_eq!(
        prior(&review)["no_longer_applies"],
        json!({
            "reason": "G2 now says by how much.",
            "at": 2.0,
            "reviewer": "Bo",
            "client": "Claude Code",
        })
    );
    review
        .resolve("F1", Some("Ada"), None, 3.0)
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    let resolved = prior(&review);
    assert_eq!(resolved["status"], "resolved");
    assert!(resolved.get("no_longer_applies").is_none(), "{resolved}");
}

/// The findings a pass filed a moment ago are not an earlier review's
/// (SCCG: `prior_findings` are "findings an earlier review ... raised"):
/// read for the review that filed them, the packet leaves them out of its
/// history, on the node and on its neighbours, and keeps the rest (V29,
/// MF17; #804).
#[test]
fn v29_the_history_leaves_out_the_findings_of_the_review_it_is_read_for() {
    let held = Held::sample();
    let profile = catalogue()
        .review_profiles
        .iter()
        .find(|profile| profile.id == "claim_review")
        .unwrap_or_else(|| panic!("claim_review"));
    let (first, second) = (&profile.review_passes[0], &profile.review_passes[1]);
    let mut review = Review::new();
    let mut file = |guideline: &str, problem: &str| {
        review
            .file(
                held.case(),
                "G2",
                Content {
                    guidelines: vec![guideline.to_owned()],
                    problem: problem.to_owned(),
                    repair: None,
                    doubt: None,
                },
                None,
                1.0,
            )
            .map(|finding| finding.id.clone())
            .unwrap_or_else(|refusal| panic!("{refusal:?}"))
    };
    // F1 from an earlier review; F2 just filed by this review's first pass.
    let earlier = file(&first.guideline_ids[0], "Raised last week.");
    let now = file(&second.guideline_ids[0], "Raised a moment ago.");
    let current: BTreeSet<String> = [now.clone()].into();
    let ids = |built: &Packet| -> Vec<String> {
        field(built, "CHANGE_HISTORY", "prior_findings")
            .as_array()
            .unwrap_or_else(|| panic!("a list"))
            .iter()
            .map(|finding| {
                finding["finding_id"]
                    .as_str()
                    .unwrap_or_default()
                    .to_owned()
            })
            .collect()
    };
    for node in ["G2", "G1"] {
        let read = held
            .packet_for(&review, node, None, &current)
            .unwrap_or_else(|refusal| panic!("{refusal:?}"));
        assert_eq!(ids(&read), std::slice::from_ref(&earlier), "{node}");
        // A person's packet is the whole review's.
        let whole = held
            .packet(&review, node, None)
            .unwrap_or_else(|refusal| panic!("{refusal:?}"));
        assert_eq!(ids(&whole), [earlier.clone(), now.clone()], "{node}");
    }
    // With only this review's findings, there is no history.
    let all: BTreeSet<String> = [earlier, now].into();
    let read = held
        .packet_for(&review, "G2", None, &all)
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    assert_eq!(state(&read, "CHANGE_HISTORY"), Availability::Empty);
}

/// A finding its reviewer withdrew was filed by mistake: no later review
/// reads it as the node's history (#997).
#[test]
fn a_withdrawn_finding_is_no_part_of_the_history() {
    let held = Held::sample();
    let profile = catalogue()
        .review_profiles
        .iter()
        .find(|profile| profile.id == "claim_review")
        .unwrap_or_else(|| panic!("claim_review"));
    let mut review = Review::new();
    let mut file = |problem: &str| {
        review
            .file(
                held.case(),
                "G2",
                Content {
                    guidelines: vec![profile.review_passes[0].guideline_ids[0].clone()],
                    problem: problem.to_owned(),
                    repair: None,
                    doubt: None,
                },
                None,
                1.0,
            )
            .map(|finding| finding.id.clone())
            .unwrap_or_else(|refusal| panic!("{refusal:?}"))
    };
    let kept = file("Raised last week.");
    let mistaken = file("Filed by mistake.");
    review
        .withdraw_by(&mistaken, 2.0)
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    let read = held
        .packet(&review, "G2", None)
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    let ids: Vec<&str> = field(&read, "CHANGE_HISTORY", "prior_findings")
        .as_array()
        .unwrap_or_else(|| panic!("a list"))
        .iter()
        .filter_map(|finding| finding["finding_id"].as_str())
        .collect();
    assert_eq!(ids, [kept.as_str()]);
}

#[test]
fn pk2_texts_are_in_the_packets_language() {
    let held = Held::new(parse(SAMPLE), "ja");
    let g1 = held.built("G1");
    assert_eq!(
        field(&g1, "SELECTED_CLAIM", "text"),
        "AEB 機能はその ODD の範囲で十分に安全である。"
    );
    assert_eq!(
        field(&g1, "PROJECT_GLOSSARY", "terms")[0]["definition"],
        "衝突を回避または軽減するために車両が自ら行う制動。"
    );
}

#[test]
fn pk1_no_packet_for_a_node_the_case_lacks_or_one_with_no_profile() {
    let held = Held::sample();
    let refused = |node: &str| {
        held.packet(&Review::new(), node, None)
            .err()
            .map(|refusal| refusal.code)
    };
    assert_eq!(refused("nothing"), Some("AF-REVIEW-001"));
    let neutral = Held::new(
        parse(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="p"><name content="P"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G1"><name content="G1"/></argumentElement>
    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="N1"><name content="N1"/></argumentElement>
  </argumentPackage>
</sacm:AssuranceCasePackage>"#,
        ),
        "en",
    );
    assert_eq!(
        neutral
            .packet(&Review::new(), "N1", None)
            .err()
            .map(|refusal| refusal.code),
        Some("AF-REVIEW-021")
    );
}

fn content(guidelines: &[&str]) -> Content {
    Content {
        guidelines: guidelines.iter().map(|id| (*id).to_owned()).collect(),
        problem: "A problem.".to_owned(),
        repair: None,
        doubt: None,
    }
}

#[test]
fn pk7_a_pass_marked_as_having_found_nothing() {
    let held = Held::sample();
    let mut review = Review::new();
    let mark = review
        .mark_nothing_found(held.case(), "G2", Some("wording"), Some("Ada"), 5.0)
        .unwrap_or_else(|refusal| panic!("{refusal:?}"))
        .clone();
    assert_eq!(
        (
            mark.node.as_str(),
            mark.pass.as_deref(),
            mark.by.as_deref(),
            mark.at
        ),
        ("G2", Some("wording"), Some("Ada"), 5.0)
    );
    assert_eq!(mark.sccg_version, catalogue().sccg_version);
    assert_eq!(review.mark_state(held.case(), &mark), State::Current);
    assert!(!review.is_empty());
    let revision = review.revision();
    // Marked again: one mark, taken again.
    review
        .mark_nothing_found(held.case(), "G2", Some("wording"), None, 6.0)
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    assert_eq!(review.marks().len(), 1);
    assert_eq!(review.marks()[0].at, 6.0);
    assert!(review.revision() > revision);
    // A profile without passes is marked with none; one with passes needs
    // one of its own.
    review
        .mark_nothing_found(held.case(), "Sn1", None, None, 7.0)
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    let code = |result: Result<af_review::Mark, Refusal>| result.err().map(|refusal| refusal.code);
    assert_eq!(
        code(review.mark_nothing_found(held.case(), "G2", None, None, 8.0)),
        Some("AF-REVIEW-027")
    );
    assert_eq!(
        code(review.mark_nothing_found(held.case(), "G2", Some("nonsense"), None, 8.0)),
        Some("AF-REVIEW-027")
    );
    assert_eq!(
        code(review.mark_nothing_found(held.case(), "Sn1", Some("wording"), None, 8.0)),
        Some("AF-REVIEW-027")
    );
    assert_eq!(
        code(review.mark_nothing_found(held.case(), "nothing", None, None, 8.0)),
        Some("AF-REVIEW-001")
    );
    // Removed, and a mark that is not there is refused.
    review
        .remove_mark("Sn1", None)
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    assert_eq!(
        review
            .remove_mark("Sn1", None)
            .err()
            .map(|refusal| refusal.code),
        Some("AF-REVIEW-023")
    );
}

#[test]
fn pk7_an_open_finding_in_the_pass_refuses_the_mark_and_filing_one_takes_it_away() {
    let held = Held::sample();
    let mut review = Review::new();
    review
        .mark_nothing_found(held.case(), "G2", Some("wording"), None, 1.0)
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    review
        .mark_nothing_found(held.case(), "G2", Some("structure"), None, 1.0)
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    // CL.1 is of the wording pass: its mark goes, structure's stays.
    review
        .file(held.case(), "G2", content(&["CL.1"]), None, 2.0)
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    let passes: Vec<Option<&str>> = review
        .marks()
        .iter()
        .map(|mark| mark.pass.as_deref())
        .collect();
    assert_eq!(passes, [Some("structure")]);
    // While the finding is open, the pass cannot be marked.
    assert_eq!(
        review
            .mark_nothing_found(held.case(), "G2", Some("wording"), None, 3.0)
            .err(),
        Some(Refusal {
            code: "AF-REVIEW-022",
            arguments: vec!["F1".to_owned()]
        })
    );
    // Resolved, it can.
    review
        .resolve("F1", None, None, 4.0)
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    assert!(
        review
            .mark_nothing_found(held.case(), "G2", Some("wording"), None, 5.0)
            .is_ok()
    );
}

#[test]
fn pk7_a_mark_is_stale_when_its_node_changes_and_current_again_on_undo() {
    let mut session = Session::new(parse(SAMPLE), 1);
    let mut review = Review::new();
    let mark = {
        let held = Held::new(session.document().clone(), "en");
        review
            .mark_nothing_found(held.case(), "G2", Some("wording"), None, 1.0)
            .unwrap_or_else(|refusal| panic!("{refusal:?}"))
            .clone()
    };
    let at = view(session.document(), "en");
    session
        .set_text(
            &at,
            "G2",
            TextField::Statement,
            "Unintended braking is prevented.",
            "en",
        )
        .unwrap_or_else(|error| panic!("{error:?}"));
    let changed = Held::new(session.document().clone(), "en");
    assert_eq!(
        review.mark_state(changed.case(), &mark),
        State::Stale(vec![Change::Statement])
    );
    assert!(session.undo().is_some());
    let back = Held::new(session.document().clone(), "en");
    assert_eq!(review.mark_state(back.case(), &mark), State::Current);
}

#[test]
fn pk7_the_marks_are_kept_when_the_review_is_read_back() {
    let held = Held::sample();
    let mut review = Review::new();
    review
        .mark_nothing_found(held.case(), "G2", Some("wording"), Some("Ada"), 1.0)
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    let json = serde_json::to_string(&review).unwrap_or_else(|error| panic!("{error}"));
    assert!(json.contains("\"marks\""));
    let kept: Review = serde_json::from_str(&json).unwrap_or_else(|error| panic!("{error}"));
    let mut restored = Review::new();
    restored.restore(kept, &held.document);
    assert_eq!(restored.marks(), review.marks());
    // A review with no marks writes none, as step 2 wrote it.
    let empty = serde_json::to_string(&Review::new()).unwrap_or_else(|error| panic!("{error}"));
    assert!(!empty.contains("marks"));
}

#[test]
fn pk9_a_finding_filed_from_a_packet_is_checked_against_it() {
    let held = Held::sample();
    let g2 = held.built("G2");
    let ok = |node: &str, pass: Option<&str>, guidelines: &[&str]| {
        let guidelines: Vec<String> = guidelines.iter().map(|id| (*id).to_owned()).collect();
        check_from_packet(held.case(), &g2, node, pass, &guidelines).err()
    };
    assert_eq!(ok("G2", Some("wording"), &["CL.1", "CL.2"]), None);
    assert_eq!(
        ok("G3", Some("wording"), &["CL.1"]),
        Some(Refusal {
            code: "AF-REVIEW-024",
            arguments: vec!["G3".to_owned(), "G2".to_owned()]
        })
    );
    // CL.1 is of the wording pass, not structure's.
    assert_eq!(
        ok("G2", Some("structure"), &["CL.1"]),
        Some(Refusal {
            code: "AF-REVIEW-025",
            arguments: vec!["CL.1".to_owned(), "structure".to_owned()]
        })
    );
    assert_eq!(
        ok("G2", None, &["CL.1"]).map(|refusal| refusal.code),
        Some("AF-REVIEW-025")
    );
    // A packet of another catalogue.
    let mut older = g2.clone();
    older.sccg_version = "0.10.0".to_owned();
    assert_eq!(
        check_from_packet(
            held.case(),
            &older,
            "G2",
            Some("wording"),
            &["CL.1".to_owned()]
        )
        .err()
        .map(|refusal| refusal.code),
        Some("AF-REVIEW-026")
    );
    // A profile without passes: the one pass is named by none.
    let sn1 = held.built("Sn1");
    let ev1 = sn1.guidelines[0].id.clone();
    assert!(check_from_packet(held.case(), &sn1, "Sn1", None, &[ev1]).is_ok());
}

#[test]
fn pk7_any_finding_open_in_a_marked_pass_takes_the_mark_away() {
    let held = Held::sample();
    let mut review = Review::new();
    let marked = |review: &Review, pass: &str| {
        review
            .marks()
            .iter()
            .any(|mark| mark.node == "G2" && mark.pass.as_deref() == Some(pass))
    };
    // Reopened: F1, resolved, is open again in the wording pass.
    review
        .file(held.case(), "G2", content(&["CL.1"]), None, 1.0)
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    review
        .resolve("F1", None, None, 2.0)
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    review
        .mark_nothing_found(held.case(), "G2", Some("wording"), None, 3.0)
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    assert!(marked(&review, "wording"));
    review
        .reopen_in(held.case(), "F1")
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    assert!(!marked(&review, "wording"), "reopened");
    // Edited into another pass: AR.1 is of the structure pass.
    review
        .mark_nothing_found(held.case(), "G2", Some("structure"), None, 4.0)
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    review
        .edit(held.case(), "F1", content(&["AR.1"]), 5.0)
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    assert!(!marked(&review, "structure"), "edited into the pass");
    // A resolved finding edited into a pass leaves its mark.
    review
        .resolve("F1", None, None, 6.0)
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    review
        .mark_nothing_found(held.case(), "G2", Some("wording"), None, 7.0)
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    review
        .edit(held.case(), "F1", content(&["CL.2"]), 8.0)
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    assert!(
        marked(&review, "wording"),
        "resolved, it takes nothing away"
    );
}

#[test]
fn pk2_a_support_cycle_with_no_evidence_is_no_path_to_evidence() {
    let held = Held::new(
        parse(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="p"><name content="P"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G1"><name content="G1"/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G2"><name content="G2"/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G3"><name content="G3"/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G4"><name content="G4"/></argumentElement>
    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="Sn1"><name content="Sn1"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="I1" source="G2" target="G1"><name content="I1"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="I2" source="G3" target="G2"><name content="I2"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="I3" source="G2" target="G3"><name content="I3"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="I4" source="G4" target="G1"><name content="I4"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="E1" source="Sn1" target="G4"><name content="E1"/></argumentElement>
  </argumentPackage>
</sacm:AssuranceCasePackage>"#,
        ),
        "en",
    );
    // G2 and G3 support each other and reach nothing: only G4's way is a path.
    let g1 = held.built("G1");
    assert_eq!(ids(field(&g1, "EVIDENCE_PATH", "path_elements")), ["G4"]);
    assert_eq!(ids(field(&g1, "EVIDENCE_PATH", "evidence_items")), ["Sn1"]);
    let g2 = held.built("G2");
    assert_eq!(state(&g2, "EVIDENCE_PATH"), Availability::Empty);
}

#[test]
fn pk2_the_evidence_path_is_nearest_first_so_a_cut_keeps_the_nearest() {
    // Sn2 is G1's own evidence, after the Strategy in the argument's order;
    // Sn1 is two goals down. SCCG 0.12.0's EVIDENCE_PATH is nearest first
    // by the fewest links down, then in argument order (#1397, L4: its
    // conformance case scale-wide-300), not in the order a walk meets them.
    let held = Held::new(
        parse(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="p"><name content="P"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G1"><name content="G1"/></argumentElement>
    <argumentElement xmi:type="sacm:ArgumentReasoning" xmi:id="S1"><name content="S1"/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G2"><name content="G2"/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G3"><name content="G3"/></argumentElement>
    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="Sn1"><name content="Sn1"/></argumentElement>
    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="Sn2"><name content="Sn2"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="I1" source="G2" target="G1" reasoning="S1"><name content="I1"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="I2" source="G3" target="G2"><name content="I2"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="E1" source="Sn1" target="G3"><name content="E1"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="E2" source="Sn2" target="G1"><name content="E2"/></argumentElement>
  </argumentPackage>
</sacm:AssuranceCasePackage>"#,
        ),
        "en",
    );
    let g1 = held.built("G1");
    assert_eq!(
        ids(field(&g1, "EVIDENCE_PATH", "evidence_items")),
        ["Sn2", "Sn1"]
    );
    assert_eq!(
        ids(field(&g1, "EVIDENCE_PATH", "path_elements")),
        ["S1", "G2", "G3"]
    );
}

#[test]
fn pk2_an_ancestors_context_is_inherited_once() {
    let held = Held::new(
        parse(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="p"><name content="P"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G1"><name content="G1"/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G2"><name content="G2"/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G3"><name content="G3"/></argumentElement>
    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="C1"><name content="C1"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="I1" source="G2" target="G1"><name content="I1"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="I2" source="G3" target="G2"><name content="I2"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedContext" xmi:id="X1" source="C1" target="G1"><name content="X1"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedContext" xmi:id="X2" source="C1" target="G2"><name content="X2"/></argumentElement>
  </argumentPackage>
</sacm:AssuranceCasePackage>"#,
        ),
        "en",
    );
    let g3 = held.built("G3");
    assert_eq!(
        ids(field(&g3, "INHERITED_CONTEXT", "ancestor_context")),
        ["C1"]
    );
}

#[test]
fn pk2_the_history_gives_each_proposed_command_whole() {
    let held = Held::sample();
    let mut review = Review::new();
    review
        .start(&held.document, None, Some("Ada"), 1.0)
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    let step = af_session::Step {
        command: af_session::Command::Remove {
            element: "Sn1".to_owned(),
        },
        created: Vec::new(),
    };
    review
        .record(vec![step])
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    let built = held
        .packet(&review, "G2", None)
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    let history = field(&built, "CHANGE_HISTORY", "proposal_history");
    assert_eq!(history[0]["proposal_id"], "P1");
    assert_eq!(history[0]["status"], "pending");
    assert_eq!(history[0]["commands"][0]["command"], "remove");
    assert_eq!(history[0]["commands"][0]["element"], "Sn1");
}

#[test]
fn pk1_each_guideline_is_sent_as_published() {
    let published: Value = serde_json::from_str(include_str!(
        "../../../external/safety-case-core-guidelines/dist/sccg.full.json"
    ))
    .unwrap_or_else(|error| panic!("{error}"));
    let held = Held::sample();
    for node in ["G1", "Sn1", "S1", "C1", "A1", "J1", "CG1"] {
        let built =
            serde_json::to_value(held.built(node)).unwrap_or_else(|error| panic!("{error}"));
        let sent = built["guidelines"]
            .as_array()
            .unwrap_or_else(|| panic!("no guidelines"));
        for guideline in sent {
            let id = &guideline["id"];
            let original = published["guidelines"]
                .as_array()
                .and_then(|all| all.iter().find(|each| each["id"] == *id))
                .unwrap_or_else(|| panic!("{id} is not published"));
            assert_eq!(guideline, original, "{id} differs from the catalogue");
        }
    }
}

/// The modular fixture: a vehicle module citing the braking module's
/// elements as away elements, directly and through its interface.
const MODULAR: &str = include_str!("../../../testdata/sacm/modular.sacm.xmi");

/// The element of `list` whose id is `id`.
fn item<'a>(list: &'a Value, id: &str) -> &'a Value {
    list.as_array()
        .and_then(|items| items.iter().find(|item| item["element_id"] == id))
        .unwrap_or_else(|| panic!("no {id} in {list}"))
}

#[test]
fn pk2_an_away_element_is_typed_as_what_it_repeats_and_marked_away_with_its_module() {
    let held = Held::new(parse(MODULAR), "en");
    // An away goal among a Strategy's children: the cited goal's type and
    // text, and the element and module it repeats (modular plan, M6).
    let s1 = held.built("S1");
    let children = field(&s1, "CHILDREN", "child_elements");
    let away = item(children, "away_goal_cited");
    assert_eq!(away["element_type"], "GSN Goal");
    assert_eq!(away["text"], "The braking system is acceptably safe.");
    assert_eq!(
        away["away"],
        json!({ "cites": "BG1", "module": "pkg_braking", "module_name": "Braking" })
    );
    // Through the interface, the module named is the interface (MX5, MX9).
    assert_eq!(
        item(children, "away_goal_interface")["away"],
        json!({ "cites": "BG2", "module": "api_braking", "module_name": "BrakingInterface" })
    );
    // A node that is no away element, whose kind the file does not say
    // (R7): no mark, and the type `Unknown` (contract 6.0.0, V40).
    let neutral = item(children, "declared_otherwise");
    assert_eq!(neutral["element_type"], "Unknown");
    assert!(neutral.get("source_type").is_none(), "{neutral}");
    assert!(neutral.get("away").is_none(), "{neutral}");
    // An away solution among a claim's evidence, an away context and
    // assumption among its context; each typed as what it repeats.
    let g1 = held.built("G1");
    let evidence = field(&g1, "EVIDENCE_PATH", "evidence_items");
    for (id, cites, module) in [
        ("away_solution", "BSn1", "pkg_braking"),
        ("away_solution_interface", "BSn1", "api_braking"),
    ] {
        let away = item(evidence, id);
        assert_eq!(away["element_type"], "GSN Solution", "{id}");
        assert_eq!(away["away"]["cites"], cites, "{id}");
        assert_eq!(away["away"]["module"], module, "{id}");
    }
    let context = item(
        field(&g1, "DIRECT_CONTEXT", "context_elements"),
        "away_context",
    );
    assert_eq!(context["element_type"], "GSN Context");
    assert_eq!(context["away"]["cites"], "BC1");
    let assumed = item(
        field(&g1, "DIRECT_CONTEXT", "assumptions"),
        "away_assumption_cited",
    );
    assert_eq!(assumed["element_type"], "GSN Assumption");
    assert_eq!(assumed["away"]["module_name"], "Braking");
    let justified = item(
        field(&s1, "DIRECT_CONTEXT", "justifications"),
        "away_justification_cited",
    );
    assert_eq!(justified["element_type"], "GSN Justification");
    // Each field the package sends is still one SCCG publishes: the mark
    // is in the element, beside the three it names.
    let catalogue = catalogue();
    for built in [&g1, &s1] {
        for each in &built.data_packages {
            let definition = catalogue
                .data_package(&each.id)
                .unwrap_or_else(|| panic!("{}", each.id));
            for name in each.data.iter().flat_map(|data| data.keys()) {
                assert!(definition.has_field(name), "{}: {name}", each.id);
            }
        }
    }
}

#[test]
fn pk2_the_evidence_path_goes_on_from_the_goal_an_away_goal_cites() {
    let held = Held::new(parse(MODULAR), "en");
    let g1 = held.built("G1");
    // V27 walks as V16 does: at the away goal, on from BG1 in the braking
    // module, to its test report. BG2, cited twice, reaches nothing.
    assert_eq!(
        ids(field(&g1, "EVIDENCE_PATH", "path_elements")),
        ["S1", "away_goal_cited", "BG1"]
    );
    let mut evidence = ids(field(&g1, "EVIDENCE_PATH", "evidence_items"));
    evidence.sort_unstable();
    assert_eq!(
        evidence,
        ["BSn1", "away_solution", "away_solution_interface"]
    );
    assert_eq!(state(&g1, "EVIDENCE_PATH"), Availability::Available);
}

const REFERENCES: &str = include_str!("../../../testdata/sacm/modular-references.sacm.xmi");

#[test]
fn pk2_the_evidence_path_goes_on_into_the_module_a_module_reference_names() {
    let held = Held::new(parse(REFERENCES), "en");
    let g1 = held.built("G1");
    // At the module reference, on from BG1, the braking module's top goal,
    // to its test report (decided by the user on 6 December 2026). The
    // contract reference under G3 names an empty contract module, which
    // stands for no goal.
    assert_eq!(
        ids(field(&g1, "EVIDENCE_PATH", "path_elements")),
        ["ref_braking", "BG1"]
    );
    assert_eq!(ids(field(&g1, "EVIDENCE_PATH", "evidence_items")), ["BSn1"]);
    assert_eq!(state(&g1, "EVIDENCE_PATH"), Availability::Available);
    let g2 = held.built("G2");
    assert!(ids(field(&g2, "EVIDENCE_PATH", "evidence_items")).is_empty());
}

const CONTRACT: &str = include_str!("../../../testdata/sacm/contract.sacm.xmi");

#[test]
fn pk2_the_evidence_path_goes_on_into_the_contract_module_a_contract_reference_names() {
    // At the contract reference, on from the contract module's top goal,
    // the away goal of G2, through the away goal below it to BG1 it cites,
    // and its test report (decided by the user on 6 December 2026, with
    // the contracts plan's K2).
    let held = Held::new(parse(CONTRACT), "en");
    let g2 = held.built("G2");
    assert_eq!(
        ids(field(&g2, "EVIDENCE_PATH", "path_elements")),
        ["ref_contract", "away_required", "away_provided", "BG1"]
    );
    assert_eq!(ids(field(&g2, "EVIDENCE_PATH", "evidence_items")), ["BSn1"]);
    assert_eq!(state(&g2, "EVIDENCE_PATH"), Availability::Available);
    // Without the report, nothing; and a cycle back through the contract
    // module ends.
    let back = CONTRACT.replace(
        r#"<argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="ev_brake_test" source="BSn1" target="BG1">"#,
        r#"<argumentElement xmi:type="sacm:ArtifactReference" xmi:id="ref_back" referencedArtifactElement="contract_braking"><name content="" /></argumentElement>
    <argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="ev_brake_test" source="ref_back" target="BG1">"#,
    );
    assert_ne!(back, CONTRACT, "setup");
    let held = Held::new(parse(&back), "en");
    let g2 = held.built("G2");
    assert!(ids(field(&g2, "EVIDENCE_PATH", "evidence_items")).is_empty());
}

#[test]
fn pk2_the_evidence_path_follows_each_away_goal_of_a_contract_module_both_ways() {
    // As EV.1 counts it (V16): an away goal of a contract module goes on to
    // the goal it cites and to what supports it there. A middle away goal
    // citing G2, the packet's own node, still leads on to the away goal
    // below it.
    let middle = CONTRACT
        .replace(
            r#"<argumentElement xmi:type="sacm:AssertedInference" xmi:id="inf_contract" source="away_provided" target="away_required">"#,
            r#"<argumentElement xmi:type="sacm:Claim" xmi:id="away_middle" isCitation="true" citedElement="api_G2" assertionDeclaration="asCited"><name content="" /></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="inf_middle" source="away_provided" target="away_middle"><name content="inf_middle" /></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="inf_contract" source="away_middle" target="away_required">"#,
        );
    assert_ne!(middle, CONTRACT, "setup");
    let held = Held::new(parse(&middle), "en");
    let g2 = held.built("G2");
    assert_eq!(
        ids(field(&g2, "EVIDENCE_PATH", "path_elements")),
        [
            "ref_contract",
            "away_required",
            "away_middle",
            "away_provided",
            "BG1"
        ]
    );
    assert_eq!(ids(field(&g2, "EVIDENCE_PATH", "evidence_items")), ["BSn1"]);
    // With no line between them, each away goal is a top goal, and the one
    // citing BG1 leads on to its report through its citation. The one
    // citing G2 is on the path too: G2 reaches evidence, and SCCG counts
    // every element below that reaches evidence by any way down, a way
    // back through the selected claim among them (0.12.1's
    // `scale-cycles-50`).
    let apart = CONTRACT.replace(
        r#"<argumentElement xmi:type="sacm:AssertedInference" xmi:id="inf_contract" source="away_provided" target="away_required">
      <name content="inf_contract" />
    </argumentElement>"#,
        "",
    );
    assert_ne!(apart, CONTRACT, "setup");
    let held = Held::new(parse(&apart), "en");
    let g2 = held.built("G2");
    assert_eq!(
        ids(field(&g2, "EVIDENCE_PATH", "path_elements")),
        ["ref_contract", "away_required", "away_provided", "BG1"]
    );
    assert_eq!(ids(field(&g2, "EVIDENCE_PATH", "evidence_items")), ["BSn1"]);
}

/// An away goal of a contract module whose cited goal is not here is
/// reported as such, and what supports it in the contract is still on the
/// path (V27, #1788).
#[test]
fn an_unavailable_citation_does_not_hide_the_support_an_away_goal_has_here() {
    let mut held = Held::new(parse(CONTRACT), "en");
    for node in &mut held.view.nodes {
        if node.id == "away_required"
            && let Some(away) = &mut node.away
        {
            away.cites = "not_here".to_owned();
        }
    }
    let g2 = held.built("G2");
    let path = field(&g2, "EVIDENCE_PATH", "path_elements");
    assert_eq!(
        ids(path),
        ["ref_contract", "away_required", "away_provided", "BG1"]
    );
    assert_eq!(item(path, "away_required")["citation_unavailable"], true);
    assert_eq!(ids(field(&g2, "EVIDENCE_PATH", "evidence_items")), ["BSn1"]);
}

/// Evidence directly under an away goal supports that claim, whose other
/// evidence is not known here (V27a, #1788).
#[test]
fn an_away_goal_is_a_claim_the_evidence_under_it_supports() {
    let with = CONTRACT.replace(
        r#"<argumentElement xmi:type="sacm:AssertedContext" xmi:id="ctx_required""#,
        r#"<argumentElement xmi:type="sacm:ArtifactReference" xmi:id="CSn1"><name content="CSn1" /></argumentElement>
    <argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="ev_contract_test" source="CSn1" target="away_required"><name content="ev_contract_test" /></argumentElement>
    <argumentElement xmi:type="sacm:AssertedContext" xmi:id="ctx_required""#,
    );
    assert_ne!(with, CONTRACT, "setup");
    let held = Held::new(parse(&with), "en");
    let packet = held.built("CSn1");
    let claims = field(&packet, "SUPPORTED_CLAIMS", "supported_claims");
    assert_eq!(ids(claims), ["away_required"]);
    let away = item(claims, "away_required");
    assert_eq!(away["away"]["cites"], "G2");
    assert!(away.get("other_evidence_ids").is_none(), "{away}");
}

#[test]
fn an_away_solution_without_its_target_reports_the_unresolved_citation() {
    let mut held = Held::new(parse(MODULAR), "en");
    held.view.nodes.retain(|n| n.id != "BSn1");
    let packet = held.built("away_solution");
    let unresolved = field(&packet, "SUPPORTED_CLAIMS", "unresolved_references");
    assert_eq!(unresolved[0]["cites"], "BSn1");
    assert_eq!(unresolved[0]["citation_unavailable"], true);
}

#[test]
fn pk1_an_away_element_has_no_packet_and_says_what_it_repeats() {
    let held = Held::new(parse(MODULAR), "en");
    for (away, cites) in [
        ("away_goal_cited", "BG1"),
        ("away_goal_interface", "BG2"),
        ("away_solution", "BSn1"),
        ("away_context", "BC1"),
        ("away_assumption_cited", "BA1"),
        ("away_justification_cited", "BJ1"),
    ] {
        let refused = held
            .packet(&Review::new(), away, None)
            .err()
            .unwrap_or_else(|| panic!("{away}: a packet"));
        assert_eq!(
            (refused.code, refused.arguments),
            ("AF-REVIEW-021", vec![away.to_owned(), cites.to_owned()]),
            "{away}"
        );
        // Reviewed where it belongs: the element cited has its packet.
        assert!(held.packet(&Review::new(), cites, None).is_ok(), "{cites}");
    }
}

#[test]
fn pk2_an_away_parent_is_listed_with_its_module_and_mark() {
    // A counter goal challenging an away goal has it as its parent; the
    // package's fields are SCCG's, and the parent, an item of its list,
    // carries the away mark as any list's element does.
    let challenged = MODULAR.replace(
        "    <argumentElement xmi:type=\"sacm:AssertedInference\" xmi:id=\"inf_vehicle\"",
        "    <argumentElement xmi:type=\"sacm:Claim\" xmi:id=\"CG1\"><name content=\"Doubt\" /></argumentElement>\n    \
         <argumentElement xmi:type=\"sacm:AssertedInference\" xmi:id=\"k_doubt\" source=\"CG1\" target=\"away_goal_cited\" isCounter=\"true\"><name content=\"k_doubt\" /></argumentElement>\n    \
         <argumentElement xmi:type=\"sacm:AssertedInference\" xmi:id=\"inf_vehicle\"",
    );
    assert_ne!(challenged, MODULAR, "setup");
    let held = Held::new(parse(&challenged), "en");
    let cg1 = held.built("CG1");
    parent_is(&cg1, "away_goal_cited", "Challenges");
    let parent = &field(&cg1, "PARENT", "parent_elements")[0];
    assert_eq!(parent["element_type"], "GSN Goal");
    // A case of several modules names each parent's module.
    assert!(parent["module"].is_string(), "{parent}");
    // The parent is a list's item now (contract 4.0.0): the away mark goes
    // with it, as with any list's.
    assert!(parent.get("away").is_some(), "{parent}");
    let catalogue = catalogue();
    for each in &cg1.data_packages {
        let definition = catalogue
            .data_package(&each.id)
            .unwrap_or_else(|| panic!("{}", each.id));
        for name in each.data.iter().flat_map(|data| data.keys()) {
            assert!(definition.has_field(name), "{}: {name}", each.id);
        }
    }
}

#[test]
fn mx18_a_goal_to_be_supported_by_contract_is_deliberately_undeveloped_in_its_packet() {
    // SCCG's undeveloped field says the claim was deliberately left without
    // support here: a goal to be supported by contract is (R29, MX18), as an
    // undeveloped one is (R3); a plain goal is not.
    let held = Held::new(
        parse(include_str!(
            "../../../testdata/sacm/modular-contract.sacm.xmi"
        )),
        "en",
    );
    assert_eq!(
        field(&held.built("G2"), "SELECTED_CLAIM", "undeveloped"),
        true
    );
    assert_eq!(
        field(&held.built("G3"), "SELECTED_CLAIM", "undeveloped"),
        true
    );
    assert_eq!(
        field(&held.built("G1"), "SELECTED_CLAIM", "undeveloped"),
        false
    );
}

const DEFEAT: &str = include_str!("../../../testdata/sacm/defeat.sacm.xmi");

/// The entry of `id` in a list field.
fn entry<'a>(value: &'a Value, id: &str) -> &'a Value {
    value
        .as_array()
        .and_then(|items| items.iter().find(|item| item["element_id"] == id))
        .unwrap_or_else(|| panic!("no {id} in {value}"))
}

#[test]
fn df10_a_defeated_node_is_reviewed_and_its_packet_says_what_is_defeated() {
    let held = Held::new(parse(DEFEAT), "en");
    // A defeated goal has its profile, as the goal it was (DF3), and its
    // packet says it is defeated, beside the node as acp_of is.
    let g2 = held.built("G2");
    assert_eq!(g2.profile.id, "claim_review");
    assert!(g2.element.defeated);
    let element = serde_json::to_value(&g2.element).unwrap_or_default();
    assert_eq!(element["defeated"], true);
    // Its challenge CH1 stands, and is no child of it (V22).
    let children = field(&g2, "CHILDREN", "child_elements");
    assert!(!ids(children).contains(&"CG1"), "{children}");
    // The counter goal's parent is the defeated goal, marked as any list's
    // element is; its challenge stands, so its line is not.
    let cg1 = held.built("CG1");
    parent_is(&cg1, "G2", "Challenges");
    let parent = &field(&cg1, "PARENT", "parent_elements")[0];
    assert_eq!(parent["defeated"], true, "{parent}");
    assert!(parent.get("line_defeated").is_none(), "{parent}");
    // A defeated assumption and justification too.
    assert!(held.built("A1").element.defeated);
    assert!(held.built("J1").element.defeated);
    // A node that is not defeated says nothing of it.
    let g1 = held.built("G1");
    assert!(!g1.element.defeated);
    let element = serde_json::to_value(&g1.element).unwrap_or_default();
    assert!(element.get("defeated").is_none(), "{element}");
    // In G1's lists: a defeated node, and the defeated line that lists one.
    let children = field(&g1, "CHILDREN", "child_elements");
    // G4 is under the defeated inference I2; the Strategy S1 is not.
    assert_eq!(entry(children, "G4")["line_defeated"], true);
    assert_eq!(entry(children, "G4")["defeated"], true);
    assert!(entry(children, "S1").get("line_defeated").is_none());
    let contexts = field(&g1, "DIRECT_CONTEXT", "context_elements");
    assert_eq!(entry(contexts, "C1")["line_defeated"], true);
    let assumptions = field(&g1, "DIRECT_CONTEXT", "assumptions");
    assert_eq!(entry(assumptions, "A1")["defeated"], true);
    assert!(entry(assumptions, "A1").get("line_defeated").is_none());
    // A node under a parent by a defeated line only: G4, under G1 by I2;
    // the counter goal CG3, whose challenge CH4 of G6 is defeated. PARENT
    // marks that parent (V21).
    let line_defeated = |node: &str| -> Vec<bool> {
        field(&held.built(node), "PARENT", "parent_elements")
            .as_array()
            .map(|items| {
                items
                    .iter()
                    .map(|item| item.get("line_defeated") == Some(&json!(true)))
                    .collect()
            })
            .unwrap_or_default()
    };
    let g4 = held.built("G4");
    parent_is(&g4, "G1", "SupportedBy");
    assert_eq!(line_defeated("G4"), [true]);
    assert_eq!(line_defeated("CG3"), [true]);
    assert_eq!(line_defeated("G2"), [false]);
    assert!(line_defeated("G1").is_empty());
    assert_eq!(line_defeated("CG1"), [false]);
    let element = serde_json::to_value(&g4.element).unwrap_or_default();
    assert!(element.get("line_defeated").is_none(), "{element}");
    // G6: its evidence's line E1 is defeated. The challenge CH4 is too, as
    // CG3's PARENT says; CG3 is no child of G6 (V22).
    let g6 = held.built("G6");
    let children = field(&g6, "CHILDREN", "child_elements");
    assert_eq!(entry(children, "Sn1")["line_defeated"], true);
    assert_eq!(ids(children), ["Sn1"]);
    // A defeated line supports nothing: the evidence path does not go
    // through it, as EV.1's trace does not (DF4).
    assert_eq!(
        ids(field(&g6, "EVIDENCE_PATH", "evidence_items")),
        Vec::<&str>::new()
    );
    // An away goal of a defeated goal is marked in its parent's lists (DF7).
    let v1 = held.built("V1");
    let children = field(&v1, "CHILDREN", "child_elements");
    assert_eq!(entry(children, "AG2")["defeated"], true);
    assert!(entry(children, "AG2").get("away").is_some());
}

/// A pre-check the catalogue publishes that af-sccg does not run would be
/// `not_run` on every node it applies to, never `clear` (#1397, L1). Since
/// L3 runs EV.10's, every pre-check of SCCG 0.12.0 runs, and none of the
/// sample's results is `not_run`; a later catalogue's new pre-check fails
/// here until it is implemented or this test says it is not.
#[test]
fn pk4_every_precheck_published_runs_and_none_is_not_run() {
    let held = Held::sample();
    let catalogue = catalogue();
    let unimplemented: Vec<&str> = catalogue
        .prechecks
        .iter()
        .map(|precheck| precheck.id.as_str())
        .filter(|id| !af_sccg::prechecks::IMPLEMENTED.contains(id))
        .collect();
    assert_eq!(unimplemented, Vec::<&str>::new());
    let mut restated = 0;
    for node in NODES {
        for result in &held.built(node).prechecks {
            assert_ne!(result.result, PrecheckOutcome::NotRun, "{node}");
            restated += usize::from(result.precheck_id == "check-evidence-restated");
        }
    }
    // EV.10's is run on the sample's Solutions.
    assert!(restated >= 3, "{restated}");
}

/// R1 of `docs/roadmap/sccg-0.12.md`: a nothing-found mark made against
/// SCCG 0.11.0 covers only the guidelines its pass had then. Where 0.12.0
/// added one to the pass (EV.10 to a claim's structure, SU.7 to its
/// sufficiency, EV.10 to a strategy's and evidence's one pass), the mark is
/// stale; a pass 0.12.0 left as it was keeps its mark; a mark of a version
/// not known is stale.
#[test]
fn r1_a_mark_is_stale_when_its_pass_gained_guidelines_since() {
    let held = Held::sample();
    let mut review = Review::new();
    let mut marked = |node: &str, pass: Option<&str>, version: &str| {
        let mut mark = review
            .mark_nothing_found(held.case(), node, pass, None, 1.0)
            .unwrap_or_else(|refusal| panic!("{node} {pass:?}: {refusal:?}"))
            .clone();
        mark.sccg_version = version.to_owned();
        review.mark_state(held.case(), &mark)
    };
    let stale = State::Stale(vec![Change::Pass]);
    assert_eq!(marked("G1", Some("structure"), "0.11.0"), stale);
    assert_eq!(marked("G1", Some("sufficiency"), "0.11.0"), stale);
    assert_eq!(marked("G1", Some("wording"), "0.11.0"), State::Current);
    assert_eq!(marked("G1", Some("reasoning"), "0.11.0"), State::Current);
    assert_eq!(marked("S1", None, "0.11.0"), stale);
    assert_eq!(marked("Sn1", None, "0.11.0"), stale);
    // SU.1 was the application's in these before SCCG published it (#1024).
    assert_eq!(marked("A1", None, "0.11.0"), State::Current);
    assert_eq!(marked("C1", None, "0.11.0"), State::Current);
    // SCCG 0.16.0 added AR.2 to the claim's structure pass, and nothing to
    // the others.
    assert_eq!(marked("G1", Some("structure"), "0.12.2"), stale);
    assert_eq!(marked("G1", Some("structure"), "0.15.0"), stale);
    // 0.17.0 only asks less of AR.2: what found nothing before still holds.
    assert_eq!(marked("G1", Some("structure"), "0.16.0"), State::Current);
    assert_eq!(marked("G1", Some("structure"), "0.17.0"), State::Current);
    // 0.18.0 asks SU.11 of evidence, and 0.19.0 to 0.21.0 nothing more.
    assert_eq!(marked("Sn1", None, "0.18.0"), State::Current);
    assert_eq!(marked("Sn1", None, "0.20.0"), State::Current);
    for pass in ["structure", "sufficiency", "wording", "reasoning"] {
        assert_eq!(marked("G1", Some(pass), "0.20.0"), State::Current, "{pass}");
    }
    assert_eq!(marked("Sn1", None, "0.17.0"), stale);
    assert_eq!(marked("G1", Some("sufficiency"), "0.15.0"), State::Current);
    assert_eq!(marked("G1", Some("wording"), "0.12.0"), State::Current);
    // Against a version not known: stale.
    assert_eq!(marked("S1", None, "0.12.1"), State::Current);
    assert_eq!(marked("G1", Some("wording"), "0.10.0"), stale);
    assert_eq!(marked("G1", Some("wording"), "0.13.0"), stale);
}

/// What `PASS_HISTORY` says each version added is in the pass of the
/// built-in catalogue it names, and the built-in catalogue is its last
/// version: a new SCCG version fails this until its additions are entered.
#[test]
fn r1_the_pass_history_ends_at_the_built_in_catalogue_and_matches_it() {
    use af_review::PASS_HISTORY;
    let catalogue = catalogue();
    assert_eq!(
        PASS_HISTORY.last().map(|(version, _)| *version),
        Some(catalogue.sccg_version.as_str())
    );
    for (_, added) in PASS_HISTORY {
        for (profile_id, pass, guideline) in added {
            let profile = catalogue
                .review_profiles
                .iter()
                .find(|profile| profile.id == *profile_id)
                .unwrap_or_else(|| panic!("no {profile_id}"));
            use af_sccg::Role;
            let role = [
                Role::Claim,
                Role::Strategy,
                Role::Evidence,
                Role::Context,
                Role::Assumption,
                Role::Justification,
                Role::Challenge,
            ]
            .into_iter()
            .find(|role| {
                af_sccg::profile_of(catalogue, *role).is_some_and(|found| found.id == profile.id)
            })
            .unwrap_or_else(|| panic!("no role of {profile_id}"));
            let reviewed =
                af_sccg::profile_of(catalogue, role).unwrap_or_else(|| panic!("{role:?}"));
            let ids = match pass {
                None => {
                    assert!(reviewed.review_passes.is_empty(), "{profile_id}");
                    reviewed.guideline_ids.clone()
                }
                Some(pass) => reviewed
                    .review_passes
                    .iter()
                    .find(|each| each.id == *pass)
                    .map(|each| each.guideline_ids.clone())
                    .unwrap_or_else(|| panic!("{profile_id} has no {pass}")),
            };
            assert!(
                ids.iter().any(|id| id == guideline),
                "{profile_id} {pass:?} {guideline}"
            );
        }
    }
}

/// An item of `INHERITED_CONTEXT` is an `inherited_element` (SCCG 0.12.0):
/// the fewest links up to the ancestor it is attached to, 1 for the
/// parent, and the parent whose way up reaches it (#1397, L1).
#[test]
fn l1_an_inherited_item_says_how_far_up_it_is_and_through_which_parent() {
    let held = Held::sample();
    let g2 = held.built("G2");
    // G2 hangs from S1 (distance 1), S1 from G1 (distance 2), whose
    // context C1 and assumption A1 G2 inherits.
    for name in ["ancestor_context", "ancestor_assumptions"] {
        let items = field(&g2, "INHERITED_CONTEXT", name);
        let first = &items[0];
        assert_eq!(first["distance"], 2, "{name}: {first}");
        assert_eq!(first["through"], json!(["S1"]), "{name}: {first}");
    }
    // Inherited once, at its nearest ancestor.
    let held = Held::new(
        parse(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="p"><name content="P"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G1"><name content="G1"/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G2"><name content="G2"/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G3"><name content="G3"/></argumentElement>
    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="C1"><name content="C1"/></argumentElement>
    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="C2"><name content="C2"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="I1" source="G2" target="G1"><name content="I1"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="I2" source="G3" target="G2"><name content="I2"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedContext" xmi:id="X1" source="C1" target="G1"><name content="X1"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedContext" xmi:id="X2" source="C1" target="G2"><name content="X2"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedContext" xmi:id="X3" source="C2" target="G1"><name content="X3"/></argumentElement>
  </argumentPackage>
</sacm:AssuranceCasePackage>"#,
        ),
        "en",
    );
    let g3 = held.built("G3");
    let items = field(&g3, "INHERITED_CONTEXT", "ancestor_context");
    assert_eq!(ids(items), ["C1", "C2"]);
    assert_eq!(item(items, "C1")["distance"], 1);
    assert_eq!(item(items, "C2")["distance"], 2);
    for each in ["C1", "C2"] {
        assert_eq!(item(items, each)["through"], json!(["G2"]), "{each}");
    }
}

const ACPS: &str = include_str!("../../../testdata/sacm/acps.sacm.xmi");

/// A confidence claim at the top of its confidence argument has no
/// parent: its inherited context is walked up from each assurance claim
/// point's `from` end, which stands in for the parent (SCCG 0.12.0's
/// `through`), never sent empty (#1397, L1).
#[test]
fn l1_a_confidence_claim_inherits_from_the_end_its_claim_point_leaves() {
    let held = Held::new(parse(ACPS), "en");
    // ACP4 is of X1, G1 in the context of C1: from G1, whose context is C1.
    let acp4 = held.built("ACP4");
    assert!(parents(&acp4).is_empty());
    assert_eq!(state(&acp4, "INHERITED_CONTEXT"), Availability::Available);
    let items = field(&acp4, "INHERITED_CONTEXT", "ancestor_context");
    assert_eq!(ids(items), ["C1"]);
    assert_eq!(item(items, "C1")["distance"], 1);
    assert_eq!(item(items, "C1")["through"], json!(["G1"]));
    // ACP2 is of E1, Sn1 under G2: from G2, up through S1 to G1 and C1.
    let acp2 = held.built("ACP2");
    let items = field(&acp2, "INHERITED_CONTEXT", "ancestor_context");
    assert_eq!(ids(items), ["C1"]);
    assert_eq!(item(items, "C1")["through"], json!(["G2"]));
    assert_eq!(item(items, "C1")["distance"], 3);
}

/// A node below a confidence claim inherits, past that claim, the
/// context of what the confidence argument is about (SCCG 0.12.0).
#[test]
fn l1_a_node_below_a_confidence_claim_inherits_through_its_claim_point() {
    // G9 between ACP4, the confidence claim of X1 into G1, and Sn4.
    let text = ACPS.replace(
        r#"<argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="E4" source="Sn4" target="ACP4">"#,
        r#"<argumentElement xmi:type="sacm:Claim" xmi:id="G9"><name content="LogAudited" /><description xmi:id="d_G9"><content><value lang="en" content="The hazard log was audited." /></content></description></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="I9" source="G9" target="ACP4"><name content="I9" /></argumentElement>
    <argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="E4" source="Sn4" target="G9">"#,
    );
    assert_ne!(text, ACPS);
    let held = Held::new(parse(&text), "en");
    // From G9 up to ACP4, then on through X1's `from` end, G1, to C1.
    let g9 = held.built("G9");
    assert_eq!(state(&g9, "INHERITED_CONTEXT"), Availability::Available);
    let items = field(&g9, "INHERITED_CONTEXT", "ancestor_context");
    assert_eq!(ids(items), ["C1"]);
    assert_eq!(item(items, "C1")["distance"], 2);
    assert_eq!(item(items, "C1")["through"], json!(["ACP4"]));
}

/// `proposal_history`'s items are `proposal`s, whose `summary` is
/// required: what the proposal's maker said of it, or "" (D7).
#[test]
fn l1_a_proposal_in_the_history_has_its_summary() {
    let held = Held::sample();
    let mut review = Review::new();
    let mut draft = Session::unbounded(held.document.clone(), 0);
    let now = view(draft.document(), "en");
    if let Err(error) = draft.set_text(&now, "G2", TextField::Statement, "Reworded.", "en") {
        panic!("{error}");
    }
    for why in [Some("The hazard log names it."), None] {
        review
            .propose(
                &held.document,
                &draft,
                &[],
                Some("Ada"),
                None,
                None,
                why,
                1.0,
            )
            .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    }
    let built = held
        .packet(&review, "G2", None)
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    let history = field(&built, "CHANGE_HISTORY", "proposal_history");
    assert_eq!(history[0]["summary"], "The hazard log names it.");
    assert_eq!(history[1]["summary"], "");
}

/// A strategy item is marked as CHILDREN and PARENT mark theirs: a
/// strategy reached only by defeated lines is `line_defeated` (DF4).
#[test]
fn l1_a_strategy_under_a_defeated_line_is_marked() {
    let case = |declaration: &str| {
        Held::new(
            parse(&format!(
                r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="p"><name content="P"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G1"><name content="G1"/></argumentElement>
    <argumentElement xmi:type="sacm:ArgumentReasoning" xmi:id="S1"><name content="S1"/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G2"><name content="G2"/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="J1" assertionDeclaration="axiomatic"><name content="J1"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="I1" source="G2" target="G1" reasoning="S1"{declaration}><name content="I1"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedContext" xmi:id="X1" source="J1" target="S1"{declaration}><name content="X1"/></argumentElement>
  </argumentPackage>
</sacm:AssuranceCasePackage>"#
            )),
            "en",
        )
    };
    let marked = |held: &Held, node: &str| {
        let built = held.built(node);
        let strategies = field(&built, "STRATEGY", "strategy_elements");
        assert_eq!(ids(strategies), ["S1"], "{node}");
        strategies[0].get("line_defeated") == Some(&json!(true))
    };
    // A claim's strategy, below it; a justification's, above it.
    let defeated = case(r#" assertionDeclaration="defeated""#);
    assert!(marked(&defeated, "G1"));
    assert!(marked(&defeated, "J1"));
    let standing = case("");
    assert!(!marked(&standing, "G1"));
    assert!(!marked(&standing, "J1"));
}

/// A parent the view draws no node for is not dropped: PARENT is not
/// implemented, with its code, rather than empty or short (PK2).
#[test]
fn l1_a_parent_with_no_node_leaves_parent_not_implemented() {
    let mut held = Held::sample();
    assert_eq!(state(&held.built("G2"), "PARENT"), Availability::Available);
    held.view.nodes.retain(|node| node.id != "S1");
    let g2 = held.built("G2");
    assert_eq!(state(&g2, "PARENT"), Availability::NotImplemented);
    assert_eq!(
        reason(&g2, "PARENT"),
        ("AF-REVIEW-020", vec!["PARENT".to_owned()])
    );
}

/// An away element and a module or contract reference carry `cites`, the
/// element or module they stand for, and an `EVIDENCE_PATH` item the
/// module it is in, in a case of modules (`child_element`,
/// `path_element`; #1397, L1).
#[test]
fn l1_an_away_element_and_a_reference_cite_what_they_stand_for() {
    let held = Held::new(parse(MODULAR), "en");
    let s1 = held.built("S1");
    let children = field(&s1, "CHILDREN", "child_elements");
    assert_eq!(item(children, "away_goal_cited")["cites"], "BG1");
    assert_eq!(item(children, "away_goal_interface")["cites"], "BG2");
    assert!(item(children, "declared_otherwise").get("cites").is_none());
    let g1 = held.built("G1");
    for name in ["path_elements", "evidence_items"] {
        for each in field(&g1, "EVIDENCE_PATH", name)
            .as_array()
            .into_iter()
            .flatten()
        {
            assert!(each["module"].is_string(), "{name}: {each}");
        }
    }
    assert_eq!(
        item(
            field(&g1, "EVIDENCE_PATH", "evidence_items"),
            "away_solution"
        )["cites"],
        "BSn1"
    );
    // A module reference cites the module it names.
    let held = Held::new(parse(REFERENCES), "en");
    let g1 = held.built("G1");
    let reference = item(field(&g1, "EVIDENCE_PATH", "path_elements"), "ref_braking");
    assert!(reference["cites"].is_string(), "{reference}");
    assert!(reference.get("away").is_none(), "{reference}");
    // Typed by its GSN name, as SCCG's own cases type one (#1397, L2b).
    assert_eq!(reference["element_type"], "GSN Module Reference");
    let children = field(&g1, "CHILDREN", "child_elements");
    assert_eq!(item(children, "ref_braking")["cites"], reference["cites"]);
    // A contract reference cites its contract module.
    let held = Held::new(parse(CONTRACT), "en");
    let g2 = held.built("G2");
    let reference = item(field(&g2, "EVIDENCE_PATH", "path_elements"), "ref_contract");
    assert!(reference["cites"].is_string(), "{reference}");
    assert_eq!(reference["element_type"], "GSN Contract Reference");
}

/// A term with no definition is sent with `""`, a string, as contract
/// 4.0.0's `term` has it, never `null` (#1397, L2b).
#[test]
fn l2b_a_term_without_a_definition_has_an_empty_one() {
    let held = Held::new(
        parse(include_str!("../../../testdata/sacm/terms.sacm.xmi")),
        "en",
    );
    let built = held.built("G1");
    let terms = field(&built, "PROJECT_GLOSSARY", "terms")
        .as_array()
        .cloned()
        .unwrap_or_default();
    assert!(
        terms.iter().all(|term| term["definition"].is_string()),
        "{terms:?}"
    );
    assert!(
        terms.iter().any(|term| term["definition"] == ""),
        "setup: every term of G1 has a definition: {terms:?}"
    );
}

/// GSN's choice, between a goal and its alternatives, is typed by its GSN
/// name in the lists that name it, never `null` (#1397, L2b).
#[test]
fn l2b_a_choice_is_typed_by_its_gsn_name() {
    let held = Held::new(
        parse(include_str!(
            "../../../testdata/sacm/pattern-choice.sacm.xmi"
        )),
        "en",
    );
    let choice = held
        .view
        .nodes
        .iter()
        .find(|node| node.kind == af_gsn::view::NodeKind::Choice)
        .unwrap_or_else(|| panic!("setup: no choice"));
    let parent = held
        .view
        .edges
        .iter()
        .find(|edge| edge.to == choice.id)
        .map(|edge| edge.from.clone())
        .unwrap_or_else(|| panic!("setup: the choice hangs from nothing"));
    let built = held.built(&parent);
    assert_eq!(
        item(field(&built, "CHILDREN", "child_elements"), &choice.id)["element_type"],
        "GSN Choice"
    );
}

/// A confidence claim walked from several assurance claim points' `from`
/// ends lists what it inherits nearest first by distance, then in argument
/// order, whichever end was walked first (SCCG 0.12.0's `INHERITED_CONTEXT`).
#[test]
fn l1_inherited_context_from_several_starts_is_nearest_first() {
    let held = Held::new(
        parse(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="p"><name content="P"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G1"><name content="G1"/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G2"><name content="G2"/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G3"><name content="G3"/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G5"><name content="G5"/></argumentElement>
    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="C1"><name content="C1"/></argumentElement>
    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="C9"><name content="C9"/></argumentElement>
    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="Sn1"><name content="Sn1"/></argumentElement>
    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="Sn5"><name content="Sn5"/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="ACP"><name content="ACP"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="I1" source="G3" target="G1"><name content="I1"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="I2" source="G2" target="G3"><name content="I2"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedContext" xmi:id="X1" source="C1" target="G1"><name content="X1"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedContext" xmi:id="X9" source="C9" target="G5"><name content="X9"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="E1" source="Sn1" target="G2" metaClaim="ACP"><name content="E1"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="E5" source="Sn5" target="G5" metaClaim="ACP"><name content="E5"/></argumentElement>
  </argumentPackage>
</sacm:AssuranceCasePackage>"#,
        ),
        "en",
    );
    let acp = held.built("ACP");
    // Walked from G2 first: C1 is three links up (G2, G3, G1); from G5,
    // C9 is one.
    let points = field(&acp, "CONFIDENCE_OF", "assurance_claim_points");
    assert_eq!(points[0]["from"]["element_id"], "G2", "{points}");
    let items = field(&acp, "INHERITED_CONTEXT", "ancestor_context");
    assert_eq!(ids(items), ["C9", "C1"]);
    assert_eq!(item(items, "C9")["distance"], 1);
    assert_eq!(item(items, "C9")["through"], json!(["G5"]));
    assert_eq!(item(items, "C1")["distance"], 3);
    assert_eq!(item(items, "C1")["through"], json!(["G2"]));
}

/// A list over the catalogue's `max_items` for it is cut there, its first
/// items kept in the field's order, and the package is `partial`, with how
/// many each field left out in `omitted` and the catalogue's `when_partial`
/// on the packet (SCCG 0.12.0; #1397). The limit is the catalogue's. The
/// pre-checks still read the whole case.
#[test]
fn l1_a_list_over_its_max_items_is_cut_and_the_package_partial() {
    let most = catalogue()
        .data_package("CHILDREN")
        .and_then(|package| package.max_items.get("child_elements").copied())
        .unwrap_or_else(|| panic!("CHILDREN publishes no max_items"));
    let case = |children: u32| {
        let mut text = String::from(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="p"><name content="P"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G0"><name content="G0"/></argumentElement>
"#,
        );
        for each in 1..=children {
            text.push_str(&format!(
                "    <argumentElement xmi:type=\"sacm:Claim\" xmi:id=\"G{each}\"><name content=\"G{each}\"/></argumentElement>\n    \
                 <argumentElement xmi:type=\"sacm:AssertedInference\" xmi:id=\"I{each}\" source=\"G{each}\" target=\"G0\"><name content=\"I{each}\"/></argumentElement>\n"
            ));
        }
        text.push_str("  </argumentPackage>\n</sacm:AssuranceCasePackage>");
        Held::new(parse(&text), "en")
    };
    let at = case(most);
    let g0 = at.built("G0");
    assert_eq!(state(&g0, "CHILDREN"), Availability::Available);
    assert!(package(&g0, "CHILDREN").omitted.is_empty());
    let over = case(most + 1);
    let g0 = over.built("G0");
    let children = package(&g0, "CHILDREN");
    assert_eq!(children.state, Availability::Partial);
    assert_eq!(
        children.omitted,
        BTreeMap::from([
            ("child_elements".to_owned(), 1),
            ("relationship_types".to_owned(), 1)
        ])
    );
    let wanted: Vec<String> = (1..=most).map(|each| format!("G{each}")).collect();
    assert_eq!(ids(field(&g0, "CHILDREN", "child_elements")), wanted);
    assert_eq!(
        field(&g0, "CHILDREN", "relationship_types")
            .as_array()
            .map(Vec::len),
        Some(most as usize)
    );
    assert!(children.when_absent.is_none());
    assert_eq!(g0.when_partial, catalogue().when_partial);
    assert!(!g0.when_partial.is_empty());
    let json = serde_json::to_value(&g0).unwrap_or_default();
    let sent = json["data_packages"]
        .as_array()
        .and_then(|packages| packages.iter().find(|each| each["id"] == "CHILDREN"))
        .cloned()
        .unwrap_or_default();
    assert_eq!(sent["state"], "partial");
    assert_eq!(sent["omitted"]["child_elements"], 1);
    // Every sub-claim, the one left out too, is under no Strategy.
    let fired: Vec<String> = af_sccg::prechecks::prechecks(&over.document, &over.view, catalogue())
        .into_iter()
        .filter(|candidate| candidate.check == "check-explicit-strategy")
        .map(|candidate| candidate.element)
        .collect();
    assert_eq!(fired, ["G0"]);
}

/// A case of `elements`, written as one argument package.
fn small(elements: &str) -> Held {
    Held::new(
        parse(&format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="p"><name content="P"/>
{elements}
  </argumentPackage>
</sacm:AssuranceCasePackage>"#
        )),
        "en",
    )
}

/// As in SCCG's challenge-target-scope, the earlier context has the later
/// link. Its place in the argument determines its place in the packet.
#[test]
fn direct_context_follows_argument_order_before_any_cut() {
    let held = small(
        r#"    <argumentElement xmi:type="sacm:Claim" xmi:id="G1"><name content="G1"/></argumentElement>
    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="C2"><name content="C2"/></argumentElement>
    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="C1"><name content="C1"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedContext" xmi:id="X1" source="C1" target="G1"><name content="X1"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedContext" xmi:id="X2" source="C2" target="G1"><name content="X2"/></argumentElement>"#,
    );
    let packet = held.built("G1");
    assert_eq!(
        ids(field(&packet, "DIRECT_CONTEXT", "context_elements")),
        ["C2", "C1"]
    );
}

/// Of two lines to one assumption, a defeated one says nothing of the other,
/// whichever comes first (#1788).
#[test]
fn a_context_with_a_line_that_stands_is_not_shown_as_defeated() {
    for (first, second) in [(true, false), (false, true), (true, true)] {
        let line = |id: &str, defeated: bool| {
            format!(
                r#"    <argumentElement xmi:type="sacm:AssertedContext" xmi:id="{id}" source="A1" target="G1"{}><name content="{id}"/></argumentElement>"#,
                if defeated {
                    r#" assertionDeclaration="defeated""#
                } else {
                    ""
                }
            )
        };
        let held = small(&format!(
            r#"    <argumentElement xmi:type="sacm:Claim" xmi:id="G1"><name content="G1"/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="A1" assertionDeclaration="assumed"><name content="A1"/></argumentElement>
{}
{}"#,
            line("X1", first),
            line("X2", second)
        ));
        let packet = held.built("G1");
        let assumptions = field(&packet, "DIRECT_CONTEXT", "assumptions");
        assert_eq!(ids(assumptions), ["A1"]);
        assert_eq!(
            item(assumptions, "A1").get("line_defeated") == Some(&json!(true)),
            first && second,
            "{first} {second}"
        );
    }
}

/// A node citing several artifacts, one of them here, cites what is here.
#[test]
fn evidence_with_one_of_its_artifacts_here_is_not_unavailable() {
    for (cited, missing) in [("gone Sn2", false), ("gone lost", true)] {
        let held = small(&format!(
            r#"    <argumentElement xmi:type="sacm:Claim" xmi:id="G1"><name content="G1"/></argumentElement>
    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="Sn2"><name content="Sn2"/></argumentElement>
    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="Sn1" referencedArtifactElement="{cited}"><name content="Sn1"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="E1" source="Sn1" target="G1"><name content="E1"/></argumentElement>"#
        ));
        let packet = held.built("G1");
        let evidence = field(&packet, "EVIDENCE_PATH", "evidence_items");
        assert_eq!(
            item(evidence, "Sn1").get("cites").is_some(),
            missing,
            "{cited}"
        );
        // It is evidence reached all the same, not a path cut short.
        let flag = item(evidence, "Sn1").get("citation_unavailable");
        assert!(flag.is_none(), "{cited}");
    }
}

/// A justification is not given the evidence of a goal it is on a defeated
/// line to, unless another line to that goal stands (#1788).
#[test]
fn a_defeated_context_line_gives_a_justification_no_evidence() {
    for (second, origins) in [("", None), ("X2", Some(json!(["G1"])))] {
        let other = if second.is_empty() {
            String::new()
        } else {
            format!(
                r#"    <argumentElement xmi:type="sacm:AssertedContext" xmi:id="{second}" source="J1" target="G1"><name content="{second}"/></argumentElement>"#
            )
        };
        let mut held = small(&format!(
            r#"    <argumentElement xmi:type="sacm:Claim" xmi:id="G1"><name content="G1"/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="J1" assertionDeclaration="axiomatic"><name content="J1"/></argumentElement>
    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="Sn1"><name content="Sn1"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedContext" xmi:id="X1" source="J1" target="G1" assertionDeclaration="defeated"><name content="X1"/></argumentElement>
{other}
    <argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="E1" source="Sn1" target="G1"><name content="E1"/></argumentElement>"#
        ));
        for node in &mut held.view.nodes {
            if node.id == "J1" {
                node.kind = af_gsn::view::NodeKind::Justification;
            }
        }
        let packet = held.built("J1");
        assert_eq!(packet.profile.id, "justification_review", "setup");
        let evidence = field(&packet, "EVIDENCE_PATH", "evidence_items");
        let found = evidence
            .as_array()
            .and_then(|items| items.first())
            .map(|sn1| sn1["support_origins"].clone());
        assert_eq!(found, origins, "{second}");
    }
}

/// A goal an assurance claim point names has the evidence under it alone:
/// what it qualifies is not evidence for it (#1788).
#[test]
fn a_confidence_goal_is_not_given_the_evidence_of_what_it_qualifies() {
    let held = small(
        r#"    <argumentElement xmi:type="sacm:Claim" xmi:id="G1"><name content="G1"/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="CG"><name content="CG"/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="CG2"><name content="CG2"/></argumentElement>
    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="Sn1"><name content="Sn1"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="I1" source="CG2" target="CG"><name content="I1"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="E1" source="Sn1" target="G1" metaClaim="CG"><name content="E1"/></argumentElement>"#,
    );
    let packet = held.built("CG");
    assert_eq!(packet.profile.id, "claim_review", "setup");
    assert_eq!(state(&packet, "CONFIDENCE_OF"), Availability::Available);
    assert_eq!(state(&packet, "EVIDENCE_PATH"), Availability::Empty);
    // Its own evidence it has, and that alone.
    let own = small(
        r#"    <argumentElement xmi:type="sacm:Claim" xmi:id="G1"><name content="G1"/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="CG"><name content="CG"/></argumentElement>
    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="Sn1"><name content="Sn1"/></argumentElement>
    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="Sn2"><name content="Sn2"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="E2" source="Sn2" target="CG"><name content="E2"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="E1" source="Sn1" target="G1" metaClaim="CG"><name content="E1"/></argumentElement>"#,
    );
    let packet = own.built("CG");
    let evidence = field(&packet, "EVIDENCE_PATH", "evidence_items");
    assert_eq!(ids(evidence), ["Sn2"]);
    assert!(item(evidence, "Sn2").get("support_origins").is_none());
}

/// A node of no known kind under a claim may be evidence, so the claim's
/// other evidence is not said to be none (#1788).
#[test]
fn other_evidence_is_left_out_when_a_node_beside_it_is_of_no_known_kind() {
    let mut held = small(
        r#"    <argumentElement xmi:type="sacm:Claim" xmi:id="G1"><name content="G1"/></argumentElement>
    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="Sn1"><name content="Sn1"/></argumentElement>
    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="Sx"><name content="Sx"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="E1" source="Sn1" target="G1"><name content="E1"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="E2" source="Sx" target="G1"><name content="E2"/></argumentElement>"#,
    );
    let others = |held: &Held| {
        let packet = held.built("Sn1");
        item(field(&packet, "SUPPORTED_CLAIMS", "supported_claims"), "G1")
            .get("other_evidence_ids")
            .cloned()
    };
    assert_eq!(others(&held), Some(json!(["Sx"])));
    for node in &mut held.view.nodes {
        if node.id == "Sx" {
            node.kind = af_gsn::view::NodeKind::Neutral;
        }
    }
    assert_eq!(others(&held), None);
    // Nor when the line's other end is not in the view at all.
    held.view.nodes.retain(|node| node.id != "Sx");
    assert_eq!(others(&held), None);
}

/// A sibling that is defeated says so, as an element of any list does
/// (V34): it covers no case (#1788).
#[test]
fn a_defeated_sibling_says_it_is_defeated() {
    let mut held = small(
        r#"    <argumentElement xmi:type="sacm:Claim" xmi:id="G1"><name content="G1"/></argumentElement>
    <argumentElement xmi:type="sacm:ArgumentReasoning" xmi:id="S1"><name content="S1"/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G2"><name content="G2"/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G3"><name content="G3"/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G4"><name content="G4"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="I1" source="G2 G3 G4" target="G1" reasoning="S1"><name content="I1"/></argumentElement>"#,
    );
    for node in &mut held.view.nodes {
        node.defeated = node.id == "G3";
    }
    let packet = held.built("G2");
    let siblings = field(&packet, "SIBLING_CLAIMS", "siblings");
    assert_eq!(ids(siblings), ["G3", "G4"]);
    assert_eq!(item(siblings, "G3")["defeated"], true);
    assert!(item(siblings, "G4").get("defeated").is_none());
}

/// An inherited item's `distance` and `through`, by its id.
fn reached(items: &Value, id: &str) -> (Value, Value) {
    let found = item(items, id);
    (found["distance"].clone(), found["through"].clone())
}

/// One report under a dry-road claim and a wet-road claim: each claim's
/// scope reaches it through that claim alone, and the top claim's through
/// both, in `PARENT`'s order (SCCG 0.12.1's `shared-evidence-two-scopes`;
/// #1397, L2a). Never AF-REVIEW-019.
#[test]
fn l2a_evidence_of_two_claims_inherits_each_scope_through_its_own_parent() {
    let held = small(
        r#"    <argumentElement xmi:type="sacm:Claim" xmi:id="G1"><name content="G1"/></argumentElement>
    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="C1"><name content="C1"/></argumentElement>
    <argumentElement xmi:type="sacm:ArgumentReasoning" xmi:id="S1"><name content="S1"/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G3"><name content="G3"/></argumentElement>
    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="C3"><name content="C3"/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G2"><name content="G2"/></argumentElement>
    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="C2"><name content="C2"/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="A2" assertionDeclaration="assumed"><name content="A2"/></argumentElement>
    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="Sn1"><name content="Sn1"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="I1" source="G2 G3" target="G1" reasoning="S1"><name content="I1"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedContext" xmi:id="X1" source="C1" target="G1"><name content="X1"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedContext" xmi:id="X2" source="C2" target="G2"><name content="X2"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedContext" xmi:id="X4" source="A2" target="G2"><name content="X4"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedContext" xmi:id="X3" source="C3" target="G3"><name content="X3"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="E2" source="Sn1" target="G2"><name content="E2"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="E3" source="Sn1" target="G3"><name content="E3"/></argumentElement>"#,
    );
    let sn1 = held.built("Sn1");
    // G3 comes first in the case, so first in PARENT and in each `through`.
    assert_eq!(
        parents(&sn1),
        [
            ("G3".to_owned(), "SupportedBy".to_owned()),
            ("G2".to_owned(), "SupportedBy".to_owned())
        ]
    );
    let inherited = package(&sn1, "INHERITED_CONTEXT");
    assert_eq!(inherited.state, Availability::Available);
    assert!(inherited.reason.is_none());
    let contexts = field(&sn1, "INHERITED_CONTEXT", "ancestor_context");
    // Nearest first, then in argument order: C3 before C2.
    assert_eq!(ids(contexts), ["C3", "C2", "C1"]);
    assert_eq!(reached(contexts, "C3"), (json!(1), json!(["G3"])));
    assert_eq!(reached(contexts, "C2"), (json!(1), json!(["G2"])));
    assert_eq!(reached(contexts, "C1"), (json!(3), json!(["G3", "G2"])));
    let assumptions = field(&sn1, "INHERITED_CONTEXT", "ancestor_assumptions");
    assert_eq!(ids(assumptions), ["A2"]);
    assert_eq!(reached(assumptions, "A2"), (json!(1), json!(["G2"])));
}

/// A claim under two strategies of one claim inherits along both: each
/// ancestor once, at its fewest links, through both strategies (the
/// sample's G4, which was AF-REVIEW-019 until L2a).
#[test]
fn l2a_a_claim_under_two_strategies_inherits_along_both() {
    let held = Held::sample();
    let g4 = held.built("G4");
    assert_eq!(state(&g4, "INHERITED_CONTEXT"), Availability::Available);
    let contexts = field(&g4, "INHERITED_CONTEXT", "ancestor_context");
    // G4, S2 and S3 (1), G3 (2), S1 (3), G1 (4).
    assert_eq!(ids(contexts), ["C2", "C1"]);
    assert_eq!(reached(contexts, "C2"), (json!(2), json!(["S2", "S3"])));
    assert_eq!(reached(contexts, "C1"), (json!(4), json!(["S2", "S3"])));
    let assumptions = field(&g4, "INHERITED_CONTEXT", "ancestor_assumptions");
    assert_eq!(ids(assumptions), ["A1"]);
    assert_eq!(reached(assumptions, "A1"), (json!(4), json!(["S2", "S3"])));
}

/// A context on two ancestors is listed once, at the nearer, and through
/// every parent whose way up reaches either of them.
#[test]
fn l2a_a_context_on_two_ancestors_is_listed_once_at_the_nearer() {
    let held = small(
        r#"    <argumentElement xmi:type="sacm:Claim" xmi:id="G1"><name content="G1"/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G2"><name content="G2"/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G3"><name content="G3"/></argumentElement>
    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="C1"><name content="C1"/></argumentElement>
    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="Sn1"><name content="Sn1"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="I1" source="G2 G3" target="G1"><name content="I1"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedContext" xmi:id="X1" source="C1" target="G1"><name content="X1"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedContext" xmi:id="X2" source="C1" target="G2"><name content="X2"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="E2" source="Sn1" target="G2"><name content="E2"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="E3" source="Sn1" target="G3"><name content="E3"/></argumentElement>"#,
    );
    let sn1 = held.built("Sn1");
    let contexts = field(&sn1, "INHERITED_CONTEXT", "ancestor_context");
    assert_eq!(ids(contexts), ["C1"]);
    assert_eq!(reached(contexts, "C1"), (json!(1), json!(["G2", "G3"])));
}

/// A cycle through one of several parents ends the walk: each ancestor
/// once, and the node never its own ancestor, nor its own inherited
/// context.
#[test]
fn l2a_a_cycle_through_several_parents_ends_the_walk() {
    let held = small(
        r#"    <argumentElement xmi:type="sacm:Claim" xmi:id="G1"><name content="G1"/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G2"><name content="G2"/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G3"><name content="G3"/></argumentElement>
    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="C1"><name content="C1"/></argumentElement>
    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="C2"><name content="C2"/></argumentElement>
    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="C3"><name content="C3"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="I1" source="G2" target="G1"><name content="I1"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="I2" source="G1" target="G2"><name content="I2"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="I3" source="G2" target="G3"><name content="I3"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="I4" source="G3" target="G1"><name content="I4"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedContext" xmi:id="X1" source="C1" target="G1"><name content="X1"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedContext" xmi:id="X2" source="C2" target="G2"><name content="X2"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedContext" xmi:id="X3" source="C3" target="G3"><name content="X3"/></argumentElement>"#,
    );
    // G2 hangs from G1 and G3, G3 from G1, G1 from G2 itself.
    let g2 = held.built("G2");
    assert_eq!(
        parents(&g2),
        [
            ("G1".to_owned(), "SupportedBy".to_owned()),
            ("G3".to_owned(), "SupportedBy".to_owned())
        ]
    );
    let contexts = field(&g2, "INHERITED_CONTEXT", "ancestor_context");
    // G1 hangs from G2 again, but G2 is not its own ancestor: its context
    // C2 is DIRECT_CONTEXT, not inherited.
    assert_eq!(ids(contexts), ["C1", "C3"]);
    assert_eq!(reached(contexts, "C1"), (json!(1), json!(["G1", "G3"])));
    // G3 is reached from G3 alone: G1 hangs only from G2.
    assert_eq!(reached(contexts, "C3"), (json!(1), json!(["G3"])));
    // Nor is a context its own inherited context: C3 hangs from G3, whose
    // way up reaches G1 (2) and G2 (3).
    let c3 = held.built("C3");
    let inherited = field(&c3, "INHERITED_CONTEXT", "ancestor_context");
    assert_eq!(ids(inherited), ["C1", "C2"]);
    assert_eq!(reached(inherited, "C1"), (json!(2), json!(["G3"])));
    assert_eq!(reached(inherited, "C2"), (json!(3), json!(["G3"])));
}

/// A confidence claim above the node, with claim points on two lines,
/// stands on both lines' `from` ends: the walk goes on up each (was
/// AF-REVIEW-019).
#[test]
fn l2a_a_confidence_claim_above_with_two_claim_points_is_walked_through_both() {
    let held = small(
        r#"    <argumentElement xmi:type="sacm:Claim" xmi:id="G1"><name content="G1"/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G2"><name content="G2"/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G5"><name content="G5"/></argumentElement>
    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="C1"><name content="C1"/></argumentElement>
    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="C5"><name content="C5"/></argumentElement>
    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="Sn1"><name content="Sn1"/></argumentElement>
    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="Sn5"><name content="Sn5"/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="ACP"><name content="ACP"/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G9"><name content="G9"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="I1" source="G2" target="G1"><name content="I1"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="I9" source="G9" target="ACP"><name content="I9"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedContext" xmi:id="X1" source="C1" target="G1"><name content="X1"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedContext" xmi:id="X5" source="C5" target="G5"><name content="X5"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="E1" source="Sn1" target="G2" metaClaim="ACP"><name content="E1"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="E5" source="Sn5" target="G5" metaClaim="ACP"><name content="E5"/></argumentElement>"#,
    );
    let g9 = held.built("G9");
    parent_is(&g9, "ACP", "SupportedBy");
    assert_eq!(state(&g9, "INHERITED_CONTEXT"), Availability::Available);
    let contexts = field(&g9, "INHERITED_CONTEXT", "ancestor_context");
    // ACP (1), G2 and G5 (2), G1 (3).
    assert_eq!(ids(contexts), ["C5", "C1"]);
    assert_eq!(reached(contexts, "C5"), (json!(2), json!(["ACP"])));
    assert_eq!(reached(contexts, "C1"), (json!(3), json!(["ACP"])));
}

/// Over `max_items`, the walk's list is cut keeping the nearest, and the
/// package is `partial` with how many it left out (SCCG 0.12.0).
#[test]
fn l2a_inherited_context_over_its_max_items_keeps_the_nearest() {
    let most = catalogue()
        .data_package("INHERITED_CONTEXT")
        .and_then(|package| package.max_items.get("ancestor_context").copied())
        .unwrap_or_else(|| panic!("INHERITED_CONTEXT publishes no max_items"));
    let mut elements = String::from(
        r#"    <argumentElement xmi:type="sacm:Claim" xmi:id="G0"><name content="G0"/></argumentElement>
    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="C0"><name content="C0"/></argumentElement>
    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="Sn"><name content="Sn"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedContext" xmi:id="X0" source="C0" target="G0"><name content="X0"/></argumentElement>
"#,
    );
    // Every claim under G0, with a context of its own, supported by Sn.
    for each in 1..=most + 1 {
        elements.push_str(&format!(
            "    <argumentElement xmi:type=\"sacm:Claim\" xmi:id=\"G{each}\"><name content=\"G{each}\"/></argumentElement>\n    \
             <argumentElement xmi:type=\"sacm:ArtifactReference\" xmi:id=\"C{each}\"><name content=\"C{each}\"/></argumentElement>\n    \
             <argumentElement xmi:type=\"sacm:AssertedInference\" xmi:id=\"I{each}\" source=\"G{each}\" target=\"G0\"><name content=\"I{each}\"/></argumentElement>\n    \
             <argumentElement xmi:type=\"sacm:AssertedContext\" xmi:id=\"X{each}\" source=\"C{each}\" target=\"G{each}\"><name content=\"X{each}\"/></argumentElement>\n    \
             <argumentElement xmi:type=\"sacm:AssertedEvidence\" xmi:id=\"E{each}\" source=\"Sn\" target=\"G{each}\"><name content=\"E{each}\"/></argumentElement>\n"
        ));
    }
    let held = small(&elements);
    let sn = held.built("Sn");
    let inherited = package(&sn, "INHERITED_CONTEXT");
    assert_eq!(inherited.state, Availability::Partial);
    // most + 1 contexts one link up, and C0 two: two left out, C0 one.
    assert_eq!(
        inherited.omitted,
        BTreeMap::from([("ancestor_context".to_owned(), 2)])
    );
    let contexts = field(&sn, "INHERITED_CONTEXT", "ancestor_context");
    let kept = ids(contexts);
    assert_eq!(kept.len(), usize::try_from(most).unwrap_or(usize::MAX));
    assert_eq!(kept.first(), Some(&"C1"));
    assert!(!kept.contains(&"C0"), "{kept:?}");
    assert!(
        contexts
            .as_array()
            .into_iter()
            .flatten()
            .all(|each| each["distance"] == 1),
        "{contexts}"
    );
}

/// The fewest links up hold whichever parent's way up is walked first: a
/// later parent's shorter way sets an ancestor's distance, and an item's.
#[test]
fn l2a_a_later_parents_shorter_way_up_sets_the_distance() {
    let held = small(
        r#"    <argumentElement xmi:type="sacm:Claim" xmi:id="G1"><name content="G1"/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G3"><name content="G3"/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G2"><name content="G2"/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G5"><name content="G5"/></argumentElement>
    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="C1"><name content="C1"/></argumentElement>
    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="C3"><name content="C3"/></argumentElement>
    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="Sn1"><name content="Sn1"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="I1" source="G3 G5" target="G1"><name content="I1"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="I3" source="G2" target="G3"><name content="I3"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedContext" xmi:id="X1" source="C1" target="G1"><name content="X1"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedContext" xmi:id="X3" source="C3" target="G3"><name content="X3"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedContext" xmi:id="X5" source="C3" target="G5"><name content="X5"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="E2" source="Sn1" target="G2"><name content="E2"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="E5" source="Sn1" target="G5"><name content="E5"/></argumentElement>"#,
    );
    let sn1 = held.built("Sn1");
    // Up from G2 first: G3 (2), G1 (3); then from G5: G5 (1), G1 (2).
    let contexts = field(&sn1, "INHERITED_CONTEXT", "ancestor_context");
    assert_eq!(ids(contexts), ["C3", "C1"]);
    // C3 is on G3 (2) and G5 (1).
    assert_eq!(reached(contexts, "C3"), (json!(1), json!(["G2", "G5"])));
    assert_eq!(reached(contexts, "C1"), (json!(2), json!(["G2", "G5"])));
}

/// Every SACM file the repository holds: the samples, and the example
/// projects, which a checkout without the `examples` submodule leaves out.
fn every_sample() -> Vec<(String, Document)> {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut found = Vec::new();
    let mut stack = vec![root.join("testdata/sacm"), root.join("examples/projects")];
    while let Some(directory) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&directory) else {
            continue;
        };
        for path in entries.flatten().map(|entry| entry.path()) {
            let name = path.to_string_lossy().into_owned();
            if path.is_dir() {
                if !name.ends_with(".af") {
                    stack.push(path);
                }
            } else if name.ends_with(".xmi") || name.ends_with(".sacm") {
                let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("{name}: {error}"));
                // A file the application opens only as it opens any file.
                if let Ok(output) = xmi::read(&bytes, &ReadOptions::default()) {
                    found.push((name, output.into_document()));
                }
            }
        }
    }
    found.sort_by(|a, b| a.0.cmp(&b.0));
    found
}

/// Every packet Forge builds of every node of every sample, in English and
/// in Japanese, matches SCCG's published payload schema (D6; #1397, L2b):
/// each field of each package the type and shape contract 4.0.0 gives it.
#[test]
fn d6_every_packet_of_every_sample_matches_sccgs_payload_schema() {
    let payloads = payload_schema::Payloads::published(catalogue());
    let samples = every_sample();
    assert!(samples.len() >= 50, "setup: {} samples", samples.len());
    let mut checked = 0;
    let mut problems = Vec::new();
    for (name, document) in samples {
        for language in ["en", "ja"] {
            let held = Held::new(document.clone(), language);
            for node in &held.view.nodes {
                let built = match held.packet(&Review::new(), &node.id, Some("Check it.")) {
                    Ok(built) => built,
                    Err(refusal)
                        if [af_review::NO_PACKET, af_review::ACP_DESCRIPTION]
                            .contains(&refusal.code) =>
                    {
                        continue;
                    }
                    Err(refusal) => panic!("{name} {}: {refusal:?}", node.id),
                };
                checked += 1;
                problems.extend(
                    payloads
                        .problems(&built)
                        .into_iter()
                        .map(|wrong| format!("{name} ({language}) {wrong}")),
                );
            }
        }
    }
    assert!(checked > 1000, "setup: {checked} packets");
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

/// The package only a review fills matches the schema too (D6): a prior
/// finding, open and resolved, one said no longer to apply,
/// and proposals with and without a summary, on every node of the sample.
#[test]
fn d6_the_history_matches_sccgs_payload_schema() {
    let payloads = payload_schema::Payloads::published(catalogue());
    let held = Held::sample();
    let mut review = Review::new();
    for (node, problem) in [("G2", "Mitigated how far?"), ("G1", "Too broad.")] {
        review
            .file(
                held.case(),
                node,
                Content {
                    guidelines: vec!["CL.1".to_owned()],
                    problem: problem.to_owned(),
                    repair: None,
                    doubt: None,
                },
                Some("Ada"),
                1.0,
            )
            .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    }
    review
        .no_longer_applies_by(
            held.case(),
            "F1",
            "G2",
            Some("wording"),
            "Reworded.",
            None,
            None,
            2.0,
        )
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    review
        .resolve("F2", Some("Ada"), None, 3.0)
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    let mut draft = Session::unbounded(held.document.clone(), 0);
    let now = view(draft.document(), "en");
    if let Err(error) = draft.set_text(&now, "G2", TextField::Statement, "Reworded.", "en") {
        panic!("{error}");
    }
    for why in [Some("The hazard log names it."), None] {
        review
            .propose(
                &held.document,
                &draft,
                &[],
                Some("Ada"),
                None,
                None,
                why,
                1.0,
            )
            .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    }
    let mut problems = Vec::new();
    let mut histories = 0;
    for node in &held.view.nodes {
        let Ok(built) = held.packet(&review, &node.id, None) else {
            continue;
        };
        if built
            .data_packages
            .iter()
            .any(|each| each.id == "CHANGE_HISTORY" && each.state == Availability::Available)
        {
            histories += 1;
        }
        problems.extend(payloads.problems(&built));
    }
    assert!(histories > 0, "setup: no history");
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

/// A citation of an element in another file, which the case does not hold,
/// is drawn neutral (AF-VIEW, `CitesAnotherFile`): its kind is not known,
/// so its type is `""`, a string, never `null`, and never a guess such as a
/// plain goal for what may be a counter claim (#1397, L2b).
#[test]
fn l2b_a_citation_of_another_file_is_typed_as_of_unknown_kind() {
    let held = small(
        r#"    <argumentElement xmi:type="sacm:Claim" xmi:id="G1"><name content="G1"/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="A1" isCitation="true" assertionDeclaration="asCited"><name content="A1"/><citedElement href="elsewhere.sacm.xmi#X1"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="I1" source="A1" target="G1"><name content="I1"/></argumentElement>"#,
    );
    let a1 = held
        .view
        .nodes
        .iter()
        .find(|node| node.id == "A1")
        .unwrap_or_else(|| panic!("setup: no A1"));
    assert_eq!(a1.kind, af_gsn::view::NodeKind::Neutral, "setup");
    let g1 = held.built("G1");
    let children = field(&g1, "CHILDREN", "child_elements");
    assert_eq!(item(children, "A1")["element_type"], "Unknown");
}

/// `terms.sacm.xmi`, with a term of its glossary more, `value` defined as
/// such, and G1's statement said to be `statement` where one is given.
fn with_term(value: Option<&str>, statement: Option<&str>) -> Held {
    Held::new(parse(&text_with_term(value, statement)), "en")
}

/// The text of [`with_term`].
fn text_with_term(value: Option<&str>, statement: Option<&str>) -> String {
    let mut text = include_str!("../../../testdata/sacm/terms.sacm.xmi").to_owned();
    if let Some(value) = value {
        let term = format!(
            "<terminologyElement xmi:type=\"sacm:Term\" xmi:id=\"term_long\" value=\"{value}\"><name content=\"Long\"/><description xmi:id=\"d_long\"><content><value lang=\"en\" content=\"Defined.\"/></content></description></terminologyElement>\n    "
        );
        let at = text
            .find("<terminologyElement")
            .unwrap_or_else(|| panic!("setup: a term"));
        text.insert_str(at, &term);
    }
    if let Some(statement) = statement {
        let own = "This safety case shows the system is acceptably safe in its ODD, whatever the ODDS of failure.";
        assert_eq!(text.matches(own).count(), 1, "setup: G1's statement");
        text = text.replace(own, statement);
    }
    text
}

/// The glossary's problems, but for those of the term added, which is new.
fn glossary_problems(held: &Held) -> Vec<af_terms::problems::Finding> {
    let nodes: Vec<af_terms::problems::Node<'_>> = held
        .view
        .nodes
        .iter()
        .map(|node| af_terms::problems::Node {
            id: &node.id,
            identifier: &node.identifier,
            statement_of: None,
        })
        .collect();
    af_terms::problems::problems(&held.document, &nodes)
}

/// Each node's packet, as an agent is sent it.
fn sent(held: &Held) -> Vec<Value> {
    let payloads = payload_schema::Payloads::published(catalogue());
    held.view
        .nodes
        .iter()
        .filter_map(|node| held.packet(&Review::new(), &node.id, None).ok())
        .map(|packet| {
            assert_eq!(payloads.problems(&packet), Vec::<String>::new());
            serde_json::to_value(&packet).unwrap_or_default()
        })
        .collect()
}

/// A term of more than 1,000 characters is not looked for in texts, and the
/// packet says so: its glossary is `partial`, not empty, with how many were
/// not looked for. An acronym such a term contains is not reported as one
/// the glossary does not define.
#[test]
fn l3_a_term_too_long_to_find_makes_the_glossary_partial() {
    for (length, state_of, omitted) in [
        (1000, Availability::Available, BTreeMap::new()),
        (
            1001,
            Availability::Partial,
            BTreeMap::from([("terms".to_owned(), 1)]),
        ),
    ] {
        // Kana and an acronym: characters are counted, not bytes.
        let value = format!("{} SOTIF", "あ".repeat(length - 6));
        let held = with_term(Some(&value), Some(&format!("{value} holds.")));
        let g1 = held.built("G1");
        let glossary = package(&g1, "PROJECT_GLOSSARY");
        assert_eq!(glossary.state, state_of, "{length}");
        assert_eq!(glossary.omitted, omitted, "{length}");
        assert!(glossary.when_absent.is_none());
        let terms = field(&g1, "PROJECT_GLOSSARY", "terms");
        assert_eq!(
            terms
                .as_array()
                .is_some_and(|terms| terms.iter().any(|term| term["term"] == value.as_str())),
            length == 1000
        );
        assert!(
            glossary_problems(&held)
                .iter()
                .all(|finding| finding.text != "SOTIF"),
            "{length}"
        );
        assert!(!sent(&held).is_empty());
    }
    // The setup reports it where no term has it.
    let held = with_term(None, Some("SOTIF holds."));
    assert!(
        glossary_problems(&held)
            .iter()
            .any(|finding| finding.text == "SOTIF")
    );
}

/// Contract 5 (#1788): a checked nonmatch never counts as an omission.
/// Even with no matches, skipping a term leaves a partial glossary.
#[test]
fn glossary_without_matches_is_empty_only_after_a_complete_search() {
    let held = small(
        r#"<argumentElement xmi:type="sacm:Claim" xmi:id="G1"><name content="Braking"/></argumentElement>"#,
    );
    for (length, state, omitted) in [
        (1000, Availability::Empty, json!({})),
        (1001, Availability::Partial, json!({"terms":1})),
    ] {
        let source = with_term(Some(&"x".repeat(length)), None);
        let terms = glossary(&source.document, source.language);
        let built = packet(
            held.case(),
            Sources {
                glossary: &terms,
                review: &Review::new(),
                current: &BTreeSet::new(),
            },
            "G1",
            None,
        )
        .expect("packet of G1");
        let sent = package(&built, "PROJECT_GLOSSARY");
        assert_eq!(sent.state, state);
        assert_eq!(json!(sent.omitted), omitted);
        assert_eq!(json!(sent.data), json!({"terms":[]}));
    }
}

/// A glossary with no term too long to be looked for gives the packets and
/// problems it did: a term of 1,000 characters that no text uses changes
/// nothing, and one longer only the glossary's state and `omitted`.
#[test]
fn l3_a_glossary_without_a_term_too_long_is_sent_as_before() {
    let own = with_term(None, None);
    let before = sent(&own);
    let problems = glossary_problems(&own);
    assert!(!before.is_empty() && !problems.is_empty(), "setup");
    let most = with_term(Some(&"x".repeat(1000)), None);
    assert_eq!(sent(&most), before);
    assert_eq!(glossary_problems(&most), problems);
    let over = with_term(Some(&"x".repeat(1001)), None);
    assert_eq!(glossary_problems(&over), problems);
    for (mut now, before) in sent(&over).into_iter().zip(&before) {
        let packages = now["data_packages"].as_array_mut();
        for (now, before) in packages
            .into_iter()
            .flatten()
            .zip(before["data_packages"].as_array().into_iter().flatten())
        {
            if now["id"] == "PROJECT_GLOSSARY" {
                assert_eq!(now["state"], "partial");
                assert_eq!(now["omitted"], json!({ "terms": 1 }));
                *now = before.clone();
            }
        }
        assert_eq!(&now, before);
    }
}

/// [`DEFEAT`] with `more` in its first module.
fn defeat_with(more: &str) -> String {
    let at = "<!-- A defeated challenge: drawn";
    assert_eq!(DEFEAT.matches(at).count(), 1, "setup");
    DEFEAT.replace(at, &format!("{more}{at}"))
}

fn goal_of(id: &str, more: &str) -> String {
    format!(
        r#"<argumentElement xmi:type="sacm:Claim" xmi:id="{id}"{more}><name content="{id}"/><description xmi:id="d_{id}"><content><value lang="en" content="What {id} says."/></content></description></argumentElement>"#
    )
}

fn inference(id: &str, source: &str, target: &str, more: &str) -> String {
    format!(
        r#"<argumentElement xmi:type="sacm:AssertedInference" xmi:id="{id}" source="{source}" target="{target}"{more}><name content="{id}"/></argumentElement>"#
    )
}

/// A goal, and its challenge of `target`.
fn challenge(id: &str, target: &str) -> String {
    let line = inference(&format!("on_{id}"), id, target, r#" isCounter="true""#);
    goal_of(id, "") + &line
}

const NEEDS_SUPPORT: &str = r#" assertionDeclaration="needsSupport""#;

/// `text` with the one `from` replaced.
fn with(text: &str, from: &str, to: &str) -> String {
    assert_eq!(text.matches(from).count(), 1, "setup: {from}");
    text.replace(from, to)
}

/// The challenges `node`'s packet lists, each without its words.
fn challenges_of(text: &str, node: &str) -> Vec<Value> {
    let packet = Held::new(parse(text), "en").built(node);
    let said = field(&packet, "CHALLENGES", "challenges");
    (said.as_array().into_iter().flatten())
        .map(|each| {
            let mut each = each.clone();
            let fields = each.as_object_mut().unwrap_or_else(|| panic!("an object"));
            for name in ["element_type", "text"] {
                let said = fields.remove(name);
                assert!(said.is_some_and(|said| said != ""), "{name}: {fields:?}");
            }
            fields.remove("name");
            each
        })
        .collect()
}

/// A relationship as `CHALLENGES` and `PARENT` name one.
fn joined(kind: &str, from: &str, to: &str) -> Value {
    json!({ "relationship_type": kind, "from_id": from, "to_id": to })
}

/// How many challenges of `node` are said to be left out.
fn left_out(text: &str, node: &str) -> Option<usize> {
    let packet = Held::new(parse(text), "en").built(node);
    let package = package(&packet, "CHALLENGES");
    let omitted = package.omitted.get("challenges").copied();
    assert_eq!(
        package.state == Availability::Partial,
        omitted.is_some(),
        "{node}"
    );
    omitted
}

#[test]
fn issue_2006_an_element_has_its_name_where_it_is_not_its_text() {
    let held = Held::new(parse(DEFEAT), "en");
    let name = "WinterConditions";
    let c1 = held.built("C1");
    assert_eq!(field(&c1, "SELECTED_CONTEXT", "name"), name);
    // As a goal's own context, and as one it inherits.
    let of = |node: &str, package: &str, list: &str| {
        entry(field(&held.built(node), package, list), "C1")["name"].clone()
    };
    assert_eq!(of("G1", "DIRECT_CONTEXT", "context_elements"), name);
    assert_eq!(of("G6", "INHERITED_CONTEXT", "ancestor_context"), name);
    // One whose name is its identifier has none to say.
    let plain = Held::new(parse(&defeat_with(&goal_of("Z1", ""))), "en");
    let z1 = plain.built("Z1");
    let data = package(&z1, "SELECTED_CLAIM").data.as_ref();
    assert!(data.is_some_and(|data| !data.contains_key("name")));
    // One without a statement has its name as its text.
    let from = DEFEAT
        .find(r#"<description xmi:id="d_C1">"#)
        .unwrap_or_else(|| panic!("setup"));
    let end = "</description>";
    let to = from + DEFEAT[from..].find(end).unwrap_or_default() + end.len();
    let bare = Held::new(
        parse(&format!("{}{}", &DEFEAT[..from], &DEFEAT[to..])),
        "en",
    );
    let c1 = bare.built("C1");
    assert_eq!(field(&c1, "SELECTED_CONTEXT", "text"), name);
    let data = package(&c1, "SELECTED_CONTEXT").data.as_ref();
    assert!(data.is_some_and(|data| !data.contains_key("name")));
}

/// SCCG's rule: answered, defeated itself; sustained, what it is of is
/// defeated by it; open, neither.
#[test]
fn issue_2006_a_packet_lists_the_challenges_of_the_node_and_of_its_relationships() {
    let said = |node: &str| challenges_of(DEFEAT, node);
    assert_eq!(
        said("G2"),
        [json!({ "element_id": "CG1", "resolution": "sustained" })]
    );
    let of_line = json!({
        "element_id": "CG2", "resolution": "sustained",
        "relationship": joined("SupportedBy", "G6", "Sn1"),
    });
    let defeated = json!({ "element_id": "CG3", "resolution": "answered" });
    assert_eq!(said("G6"), [of_line.clone(), defeated]);
    // The relationship's other end says the same.
    assert_eq!(said("Sn1"), [of_line]);
    assert_eq!(said("G4"), said("G1"));
    let line = joined("SupportedBy", "G1", "G4");
    assert_eq!(said("G4")[0]["relationship"], line);
    // Looked for and not found is empty, not left out.
    assert!(said("J1").is_empty());
    let j1 = Held::new(parse(DEFEAT), "en").built("J1");
    assert_eq!(package(&j1, "CHALLENGES").state, Availability::Empty);
    let open = defeat_with(&challenge("Q1", "S1"));
    let open = challenges_of(&open, "S1");
    assert_eq!(open, [json!({ "element_id": "Q1", "resolution": "open" })]);
}

/// A reply that is not decided leaves a challenge open (SCCG 0.19.0), and
/// where the case does not say which of several defeated what they are of,
/// nor does the packet.
#[test]
fn issue_2006_a_challenges_standing_is_what_the_case_shows() {
    let resolutions = |text: &str, node: &str| -> Vec<Value> {
        let said = challenges_of(text, node);
        // Left out, not said to be null.
        let none = |each: &Value| {
            each.as_object()
                .is_some_and(|e| !e.contains_key("resolution"))
        };
        assert!(
            said.iter()
                .all(|each| none(each) || each["resolution"].is_string())
        );
        said.iter().map(|each| each["resolution"].clone()).collect()
    };
    // One that a challenge which stands is against: nothing is decided.
    let disputed = defeat_with(&(challenge("Q1", "S1") + &challenge("Q2", "Q1")));
    assert_eq!(resolutions(&disputed, "S1"), ["open"]);
    assert_eq!(resolutions(&disputed, "Q1"), ["open"]);
    // The reply accepted, it is sustained, and what it answers is answered.
    let lost = r#" assertionDeclaration="defeated""#;
    let accepted = defeat_with(
        &(with(
            &goal_of("Q1", lost),
            "<description",
            r#"<taggedValue xmi:id="tv_Q1"><key><value content="assuranceForge.gsn.declaration"/></key><content><value content="asserted"/></content></taggedValue><description"#,
        ) + &inference("L1", "Q1", "S1", r#" isCounter="true""#)
            + &challenge("Q2", "Q1")),
    );
    assert_eq!(resolutions(&accepted, "S1"), ["answered"]);
    assert_eq!(resolutions(&accepted, "Q1"), ["sustained"]);
    // One that defeated its target did, whatever is then said against it.
    let replied = defeat_with(&challenge("Q1", "CG1"));
    assert_eq!(resolutions(&replied, "G2"), ["sustained"]);
    // Each of a circle is open, where each has a challenge against it.
    let counter = r#" isCounter="true""#;
    let circle =
        challenge("Q1", "S1") + &challenge("Q2", "Q1") + &inference("L1", "Q1", "Q2", counter);
    for node in ["S1", "Q1", "Q2"] {
        assert_eq!(resolutions(&defeat_with(&circle), node), ["open"], "{node}");
    }
    // Two of what is defeated: which of them did it is not told.
    let two = defeat_with(&challenge("Q1", "G2"));
    assert_eq!(resolutions(&two, "G2"), [Value::Null, Value::Null]);
    // Nor when a second one cannot be drawn,
    // on the goal or on an away copy of it.
    for of in ["G2", "AG2"] {
        let hidden = inference("Q1", "X2", of, r#" isCounter="true""#);
        assert_eq!(
            resolutions(&defeat_with(&hidden), "G2"),
            [Value::Null],
            "{of}"
        );
    }
    // One that cannot be drawn against the challenger, or against the
    // challenge, changes nothing of it.
    for of in ["CG1", "CH1"] {
        let hidden = inference("Q1", "X2", of, r#" isCounter="true""#);
        assert_eq!(
            resolutions(&defeat_with(&hidden), "G2"),
            ["sustained"],
            "{of}"
        );
    }
    // One that is defeated itself did not do it, whether the relationship
    // says so or its challenger does.
    let gone = format!(r#"{counter} assertionDeclaration="defeated""#);
    let hidden = inference("Q1", "X2", "G2", &gone);
    assert_eq!(resolutions(&defeat_with(&hidden), "G2"), ["sustained"]);
    let by = |more: &str| {
        let joined = r#" isCounter="true" reasoning="X2""#;
        defeat_with(&(goal_of("Q1", more) + &inference("L1", "Q1", "G2", joined)))
    };
    let lost = by(r#" assertionDeclaration="defeated""#);
    assert_eq!(resolutions(&lost, "G2"), ["sustained", "answered"]);
    assert_eq!(resolutions(&by(""), "G2"), [Value::Null, Value::Null]);
    // Two challenges of it by one challenger are one.
    let again = defeat_with(&inference("L9", "CG1", "G2", counter));
    assert_eq!(resolutions(&again, "G2"), ["sustained"]);
    // Nor is it another for a part of it that cannot be drawn.
    let again = inference("L9", "CG1", "G2", r#" isCounter="true" reasoning="X2""#);
    assert_eq!(resolutions(&defeat_with(&again), "G2"), ["sustained"]);
    // Nor is a challenger of such a part that is defeated itself.
    let joint = goal_of("Q1", r#" assertionDeclaration="defeated""#)
        + &inference("L9", "CG1 Q1", "G2", r#" isCounter="true" reasoning="X2""#);
    assert_eq!(resolutions(&defeat_with(&joint), "G2")[0], "sustained");
    // Two of one thing by one challenger that differ do not say.
    let line =
        |id: &str, more: &str| inference(id, "Q1", "S1", &format!(r#" isCounter="true"{more}"#));
    let defeated = r#" assertionDeclaration="defeated""#;
    for (more, expected) in [("", json!("open")), (defeated, Value::Null)] {
        let twice = defeat_with(&(goal_of("Q1", "") + &line("L1", "") + &line("L2", more)));
        assert_eq!(resolutions(&twice, "S1"), [expected]);
    }
}

/// A relationship that joins several nodes is given as each line of it: a
/// node says those it is an end of.
#[test]
fn issue_2006_a_challenged_relationship_is_given_line_by_line() {
    let text = defeat_with(&challenge("Q1", "I1"));
    let lines = |node: &str| -> Vec<Value> {
        (challenges_of(&text, node).iter())
            .filter(|each| each["element_id"] == "Q1")
            .map(|each| each["relationship"].clone())
            .collect()
    };
    let into = joined("SupportedBy", "G1", "S1");
    let from = |premise: &str| joined("SupportedBy", "S1", premise);
    assert_eq!(lines("G1"), std::slice::from_ref(&into));
    assert_eq!(lines("S1"), [into, from("G2"), from("G3"), from("G6")]);
    assert_eq!(lines("G2"), [from("G2")]);
    // Its own packet has every end as a parent, and the scope of those the
    // lines leave.
    let q1 = Held::new(parse(&text), "en").built("Q1");
    let parents = field(&q1, "PARENT", "parent_elements");
    assert_eq!(ids(parents), ["G1", "S1", "G2", "G3", "G6"]);
    for parent in parents.as_array().into_iter().flatten() {
        assert_eq!(parent["relationship_type"], "ChallengedRelationshipEnd");
        assert!(parent.get("resolution").is_none(), "{parent}");
        let id = parent["element_id"].as_str().unwrap_or_default();
        let expected: Vec<Value> = (lines(id).into_iter())
            .map(|mut line| {
                line["resolution"] = json!("open");
                line
            })
            .collect();
        assert_eq!(parent["challenged_relationships"], json!(expected), "{id}");
    }
    let context = field(&q1, "INHERITED_CONTEXT", "ancestor_context");
    let through = &entry(context, "C1")["through"];
    assert_eq!(*through, json!(["G1", "S1"]));
}

/// What a challenge is of says how the challenge stands, on the element for
/// one of the element.
#[test]
fn issue_2006_a_challengers_parent_says_where_its_challenge_stands() {
    let held = Held::new(parse(DEFEAT), "en");
    let parents = |node: &str| field(&held.built(node), "PARENT", "parent_elements").clone();
    assert_eq!(parents("CG1")[0]["resolution"], "sustained");
    assert_eq!(parents("CG3")[0]["resolution"], "answered");
    assert_eq!(ids(&parents("CG2")), ["G6", "Sn1"]);
    // Its scope is that of the end the relationship leaves.
    let cg2 = held.built("CG2");
    let context = field(&cg2, "INHERITED_CONTEXT", "ancestor_context");
    for each in context.as_array().into_iter().flatten() {
        assert_eq!(each["through"], json!(["G6"]));
    }
    // Attached to an end in another way too: that way is its type.
    let both = defeat_with(
        &(challenge("Q1", "E1") + &inference("Q2", "Q1", "G6", r#" isCounter="true""#)),
    );
    let q1 = Held::new(parse(&both), "en").built("Q1");
    let g6 = entry(field(&q1, "PARENT", "parent_elements"), "G6");
    assert_eq!(g6["relationship_type"], "Challenges");
    assert_eq!(g6["resolution"], "open");
    assert!(g6["challenged_relationships"].is_array(), "{g6}");
}

/// A challenge of a challenge's line that is itself of a line: the line has
/// one node, so it is a challenge of that challenger (SCCG 0.19.0).
#[test]
fn issue_2006_a_challenge_of_a_challenge_of_a_line_is_said_of_the_challenger() {
    let text = defeat_with(&challenge("Q1", "CH3"));
    assert_eq!(
        challenges_of(&text, "CG2"),
        [json!({ "element_id": "Q1", "resolution": "open" })]
    );
    // The ends of the relationship do not list it.
    assert_eq!(challenges_of(&text, "Sn1"), challenges_of(DEFEAT, "Sn1"));
    let parents = |text: &str| -> Value {
        let q1 = Held::new(parse(text), "en").built("Q1");
        field(&q1, "PARENT", "parent_elements").clone()
    };
    let is_direct = |parents: &Value| {
        assert_eq!(ids(parents), ["CG2"]);
        let cg2 = &parents[0];
        assert_eq!(cg2["relationship_type"], "Challenges");
        assert_eq!(cg2["resolution"], "open");
        assert!(cg2.get("challenged_relationships").is_none(), "{cg2}");
    };
    is_direct(&parents(&text));
    // It is judged with the challenges of the challenger itself: one of two
    // did not surely defeat it.
    let claim = r#"xmi:type="sacm:Claim" xmi:id="CG2""#;
    let lost = format!(r#"{claim} assertionDeclaration="defeated""#);
    let alone = with(&text, claim, &lost);
    assert_eq!(parents(&alone)[0]["resolution"], "sustained");
    let beside = defeat_with(&(challenge("Q1", "CH3") + &challenge("Q2", "CG2")));
    let beside = with(&beside, claim, &lost);
    for id in ["Q1", "Q2"] {
        let packet = Held::new(parse(&beside), "en").built(id);
        let cg2 = &field(&packet, "PARENT", "parent_elements")[0];
        assert_eq!(cg2["element_id"], "CG2");
        assert!(cg2.get("resolution").is_none(), "{id}: {cg2}");
    }
    // So is one of two where the other cannot be drawn.
    let counter = r#" isCounter="true""#;
    let hidden = challenge("Q1", "CG2") + &inference("L1", "X2", "CH3", counter);
    let hidden = with(&defeat_with(&hidden), claim, &lost);
    assert!(parents(&hidden)[0].get("resolution").is_none());
    // Nor can the line it challenges.
    let hidden = challenge("Q1", "CG2")
        + &inference("R1", "X2", "G6", "")
        + &inference("L2", "CG2", "R1", counter)
        + &challenge("Q2", "L2");
    let hidden = with(&defeat_with(&hidden), claim, &lost);
    assert!(parents(&hidden)[0].get("resolution").is_none());
    // Of two that challenge the relationship together, one is defeated: the
    // reply defeated that one alone.
    let joint = goal_of("Q3", r#" assertionDeclaration="defeated""#)
        + &goal_of("Q4", "")
        + &inference("L1", "Q3 Q4", "E1", counter)
        + &challenge("Q1", "L1");
    let joint = parents(&defeat_with(&joint));
    assert_eq!(entry(&joint, "Q3")["resolution"], "sustained");
    assert_eq!(entry(&joint, "Q4")["resolution"], "open");
    // Two such lines of one challenger, or one beside a challenge of it
    // itself, are one challenge of it.
    let counter = r#" isCounter="true""#;
    let two = defeat_with(
        &(challenge("Q1", "CH3")
            + &inference("L2", "CG2", "I1", counter)
            + &inference("L3", "Q1", "L2", counter)),
    );
    let both = defeat_with(&(challenge("Q1", "CH3") + &inference("L2", "Q1", "CG2", counter)));
    for text in [&two, &both] {
        is_direct(&parents(text));
        let said = challenges_of(text, "CG2");
        assert_eq!(said, [json!({ "element_id": "Q1", "resolution": "open" })]);
    }
}

/// Evidence that challenges directly is listed under its own type, and its
/// packet names what it challenges.
#[test]
fn issue_2006_counter_evidence_is_a_challenge_and_supports_nothing() {
    let line = r#"<argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="K9" source="Sn1" target="S1" isCounter="true"><name content="K9"/></argumentElement>"#;
    let held = Held::new(parse(&defeat_with(line)), "en");
    let s1 = held.built("S1");
    let said = entry(field(&s1, "CHALLENGES", "challenges"), "Sn1");
    assert_eq!(said["element_type"], "GSN Solution");
    assert_eq!(said["resolution"], "open");
    let sn1 = held.built("Sn1");
    assert_eq!(sn1.profile.id, "evidence_review");
    assert!(sn1.guidelines.iter().any(|each| each.id == "SU.11"));
    let parent = entry(field(&sn1, "PARENT", "parent_elements"), "S1");
    assert_eq!(parent["relationship_type"], "Challenges");
    assert_eq!(parent["resolution"], "open");
    // The only line of a goal and of its evidence: it supports nothing.
    let evidence = |id: &str, more: &str| {
        format!(
            r#"<argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="{id}" source="Q2" target="Q1"{more}><name content="{id}"/></argumentElement>"#
        )
    };
    let counter = evidence("K8", r#" isCounter="true""#);
    let q2 = r#"<argumentElement xmi:type="sacm:ArtifactReference" xmi:id="Q2"><name content="Q2"/></argumentElement>"#;
    let ends = goal_of("Q1", "") + q2;
    let held = Held::new(parse(&defeat_with(&(ends.clone() + &counter))), "en");
    let (q1, q2) = (held.built("Q1"), held.built("Q2"));
    assert_eq!(ids(field(&q1, "CHALLENGES", "challenges")), ["Q2"]);
    for (packet, id) in [
        (&q1, "CHILDREN"),
        (&q1, "EVIDENCE_PATH"),
        (&q2, "SUPPORTED_CLAIMS"),
    ] {
        assert_eq!(package(packet, id).state, Availability::Empty, "{id}");
    }
    // Evidence that supports a goal and challenges it is said to challenge
    // it, whichever the case holds first.
    for both in [
        evidence("K7", "") + &counter,
        counter.clone() + &evidence("K7", ""),
    ] {
        let held = Held::new(parse(&defeat_with(&(ends.clone() + &both))), "en");
        let q2 = held.built("Q2");
        let parent = entry(field(&q2, "PARENT", "parent_elements"), "Q1");
        assert_eq!(parent["relationship_type"], "Challenges");
    }
}

/// An away element has no packet: what challenges it, or a relationship at
/// it, is said of the element it repeats, marked with the away element.
#[test]
fn issue_2006_a_challenge_of_an_away_element_is_said_of_what_it_repeats() {
    let text = defeat_with(&(challenge("Q1", "AG2") + &challenge("Q2", "VI1")));
    let g2 = challenges_of(&text, "G2");
    let of = |id: &str| g2.iter().find(|each| each["element_id"] == id).cloned();
    let q1 = of("Q1").unwrap_or_else(|| panic!("{g2:?}"));
    assert_eq!(q1["recorded_on"], "AG2");
    // Beside CG1, a challenge of the same defeated goal.
    assert!(q1.get("resolution").is_none(), "{q1}");
    let line = |to: &str| joined("SupportedBy", "V1", to);
    let q2 = of("Q2").unwrap_or_else(|| panic!("{g2:?}"));
    assert_eq!(q2["recorded_on"], "AG2");
    assert_eq!(q2["relationship"], line("AG2"));
    // One challenger of the node and of its copy: first that of the node,
    // with its relationships, then those on the copy.
    let counter = r#" isCounter="true""#;
    let all = defeat_with(
        &(goal_of("Q1", "")
            + &inference("L1", "Q1", "AG2", counter)
            + &inference("L2", "Q1", "VI1", counter)
            + &inference("L3", "Q1", "I1", counter)
            + &inference("L4", "Q1", "G2", counter)),
    );
    let said = challenges_of(&all, "G2");
    let said: Vec<(Option<&str>, Option<&str>)> = (said.iter())
        .filter(|each| each["element_id"] == "Q1")
        .map(|each| {
            let from = each["relationship"]["from_id"].as_str();
            (each["recorded_on"].as_str(), from)
        })
        .collect();
    let on = Some("AG2");
    assert_eq!(
        said,
        [
            (None, None),
            (None, Some("S1")),
            (on, None),
            (on, Some("V1"))
        ]
    );
    assert_eq!(
        challenges_of(&text, "V1"),
        ["AG2", "AG3"].map(
            |to| json!({ "element_id": "Q2", "resolution": "open", "relationship": line(to) })
        )
    );
}

/// A challenge whose challenger, or whose relationship, the view cannot
/// place whole is counted as left out, not dropped.
#[test]
fn issue_2006_a_challenge_not_placed_is_counted_as_left_out() {
    // A relationship cannot be drawn as a challenger.
    let counter = r#" isCounter="true""#;
    let one = defeat_with(&inference("Q1", "X2", "G6", counter));
    assert_eq!(left_out(&one, "G6"), Some(1));
    assert_eq!(left_out(&one, "G2"), None);
    // One challenger of two: the one that is drawn is listed.
    let two = defeat_with(&inference("Q1", "CG1 X2", "G6", counter));
    assert_eq!(left_out(&two, "G6"), Some(1));
    let said = challenges_of(&two, "G6");
    let said: Vec<&Value> = said.iter().map(|each| &each["element_id"]).collect();
    assert_eq!(said, ["CG1", "CG2", "CG3"]);
    // Of a relationship that is drawn, of one at the node that is not, and
    // of one drawn in part.
    let line = defeat_with(&inference("Q1", "X2", "E1", counter));
    assert_eq!(left_out(&line, "Sn1"), Some(1));
    let gone = defeat_with(&(inference("R1", "X2", "G6", "") + &challenge("Q1", "R1")));
    assert_eq!(left_out(&gone, "G6"), Some(1));
    // Its challenger does not say that it is attached to nothing.
    let parent = |text: &str| {
        let q1 = Held::new(parse(text), "en").built("Q1");
        // Nor is the scope it would have from there.
        let state = package(&q1, "PARENT").state;
        assert_eq!(
            package(&q1, "INHERITED_CONTEXT").state == Availability::NotImplemented,
            state == Availability::NotImplemented
        );
        state
    };
    assert_eq!(parent(&gone), Availability::NotImplemented);
    let part = with(
        &defeat_with(&challenge("Q1", "I1")),
        r#"source="G2 G3 G6""#,
        r#"source="G2 G3 G6 X2""#,
    );
    for node in ["G1", "S1", "G2", "G6"] {
        assert_eq!(left_out(&part, node), Some(1), "{node}");
    }
    // The lines of it that are drawn are listed.
    let drawn = |node: &str| -> Vec<Value> {
        (challenges_of(&part, node).iter())
            .filter(|each| each["element_id"] == "Q1")
            .map(|each| each["relationship"].clone())
            .collect()
    };
    let into = joined("SupportedBy", "G1", "S1");
    let from = |premise: &str| joined("SupportedBy", "S1", premise);
    assert_eq!(drawn("G1"), std::slice::from_ref(&into));
    assert_eq!(drawn("S1"), [into, from("G2"), from("G3"), from("G6")]);
    assert_eq!(drawn("G6"), [from("G6")]);
    assert_eq!(left_out(&part, "Sn1"), None, "not at it");
    // Nor is the scope known of what challenges that challenger.
    let above = with(
        &defeat_with(&(challenge("Q1", "I1") + &challenge("Q2", "Q1"))),
        r#"source="G2 G3 G6""#,
        r#"source="G2 G3 G6 X2""#,
    );
    let q2 = Held::new(parse(&above), "en").built("Q2");
    assert_eq!(package(&q2, "PARENT").state, Availability::Available);
    let scope = package(&q2, "INHERITED_CONTEXT").state;
    assert_eq!(scope, Availability::NotImplemented);
    assert_eq!(parent(&part), Availability::NotImplemented);
    assert_eq!(
        parent(&defeat_with(&challenge("Q1", "I1"))),
        Availability::Available
    );
    // One in part that nothing challenges.
    let calm = with(DEFEAT, r#"source="G2 G3 G6""#, r#"source="G2 G3 G6 X2""#);
    assert_eq!(left_out(&calm, "G1"), None);
    assert_eq!(left_out(DEFEAT, "G6"), None);
}

/// The catalogue's most, the rest counted with those not placed.
#[test]
fn issue_2006_the_challenges_past_the_catalogues_most_are_counted() {
    let many: String = (0..22)
        .map(|n| challenge(&format!("Q{n:02}"), "S1"))
        .collect();
    let more = inference("Z1", "X2", "S1", r#" isCounter="true""#);
    let text = defeat_with(&(many + &more));
    assert_eq!(challenges_of(&text, "S1").len(), 20);
    assert_eq!(left_out(&text, "S1"), Some(3));
}

/// Two relationships of one kind that join the same ends are one, which
/// stands where both do (SCCG 0.20.0).
#[test]
fn issue_2011_two_relationships_of_the_same_ends_are_one() {
    let counter = r#" isCounter="true""#;
    let second = |id: &str, more: &str| inference(id, "G3", "G1", more);
    let defeated = r#" assertionDeclaration="defeated""#;
    let of = inference("K1", "Q1", "L1", counter) + &inference("K2", "Q1", "L2", counter);
    for (other, resolution) in [("", None), (defeated, Some("sustained"))] {
        let ends = second("L1", defeated) + &second("L2", other) + &goal_of("Q1", "");
        let text = defeat_with(&(ends + &of));
        let line = joined("SupportedBy", "G1", "G3");
        let mut row = json!({ "element_id": "Q1", "relationship": line });
        let mut said = line;
        if let Some(resolution) = resolution {
            row["resolution"] = json!(resolution);
            said["resolution"] = json!(resolution);
        }
        assert_eq!(challenges_of(&text, "G3"), [row]);
        let q1 = Held::new(parse(&text), "en").built("Q1");
        let g3 = entry(field(&q1, "PARENT", "parent_elements"), "G3");
        assert_eq!(g3["challenged_relationships"], json!([said]));
    }
}

/// Two of different kinds stay two.
#[test]
fn issue_2011_relationships_of_two_kinds_are_challenged_apart() {
    let counter = r#" isCounter="true""#;
    let context = r#"<argumentElement xmi:type="sacm:AssertedContext" xmi:id="L2" source="Q2" target="G1" assertionDeclaration="defeated"><name content="L2"/></argumentElement>"#;
    let text = defeat_with(
        &(goal_of("Q1", "")
            + &goal_of("Q2", "")
            + &inference("L1", "Q2", "G1", "")
            + context
            + &inference("K1", "Q1", "L1", counter)
            + &inference("K2", "Q1", "L2", counter)),
    );
    let said: Vec<(Value, Value)> = (challenges_of(&text, "Q2").iter())
        .map(|each| {
            (
                each["relationship"]["relationship_type"].clone(),
                each["resolution"].clone(),
            )
        })
        .collect();
    let expected = [("InContextOf", "sustained"), ("SupportedBy", "open")];
    assert_eq!(
        said,
        expected.map(|(kind, stands)| (json!(kind), json!(stands)))
    );
}

/// Of those who make one challenge together, each has the standing of the
/// whole: one of them defeated leaves it standing.
#[test]
fn issue_2011_a_joint_challenge_stands_or_falls_whole() {
    let counter = r#" isCounter="true""#;
    // A claim marked defeated that keeps what it was before (DF2).
    let lost = |id: &str| {
        let tag = format!(
            r#"<taggedValue xmi:id="tv_{id}"><key><value content="assuranceForge.gsn.declaration"/></key><content><value content="asserted"/></content></taggedValue><description"#
        );
        with(
            &goal_of(id, r#" assertionDeclaration="defeated""#),
            "<description",
            &tag,
        )
    };
    let stands = |id: &str| goal_of(id, "");
    let line = inference("L1", "Q3 Q4", "S1", counter);
    for (pair, expected) in [
        (stands("Q3") + &stands("Q4"), "open"),
        (lost("Q3") + &stands("Q4"), "open"),
        (stands("Q3") + &lost("Q4"), "open"),
        (lost("Q3") + &lost("Q4"), "answered"),
    ] {
        let text = defeat_with(&(pair + &line));
        let rows = challenges_of(&text, "S1");
        let held = Held::new(parse(&text), "en");
        let of = |row: &&Value| row["element_id"] == "Q3" || row["element_id"] == "Q4";
        assert_eq!(rows.iter().filter(of).count(), 2, "{rows:?}");
        for id in ["Q3", "Q4"] {
            let row = rows.iter().find(|row| row["element_id"] == id);
            let said = row.map(|row| row["resolution"].clone());
            assert_eq!(said, Some(json!(expected)), "{id}");
            let packet = held.built(id);
            let s1 = entry(field(&packet, "PARENT", "parent_elements"), "S1");
            assert_eq!(s1["resolution"], expected, "{id}");
        }
    }
}

/// A case of two modules: `here`, and what it cites in `there`.
fn two_modules(here: &str, there: &str) -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case"><name content="Case"/><argumentPackage xmi:id="here"><name content="here"/>{here}</argumentPackage><argumentPackage xmi:id="there"><name content="there"/>{there}</argumentPackage></sacm:AssuranceCasePackage>"#
    )
}

/// A node of `kind`, its GSN type, which repeats `cites` where there is one.
fn node_of(kind: &str, id: &str, cites: Option<&str>) -> String {
    let (element, tagged) = match kind {
        "Goal" => ("Claim", false),
        "Strategy" => ("ArgumentReasoning", true),
        _ => ("ArtifactReference", true),
    };
    let cited = cites.map_or(String::new(), |of| {
        format!(r#" isCitation="true" citedElement="{of}""#)
    });
    let tag = if tagged && cites.is_none() {
        format!(
            r#"<taggedValue xmi:id="tv_{id}"><key><value content="sacm.import.extensionType"/></key><content><value content="{{http://acwg.org/3.0/gsn}}{kind}"/></content></taggedValue>"#
        )
    } else {
        String::new()
    };
    format!(
        r#"<argumentElement xmi:type="sacm:{element}" xmi:id="{id}"{cited}><name content="{id}"/>{tag}</argumentElement>"#
    )
}

fn evidence_line(id: &str, source: &str, target: &str, more: &str) -> String {
    format!(
        r#"<argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="{id}" source="{source}" target="{target}"{more}><name content="{id}"/></argumentElement>"#
    )
}

/// Two copies of one element that each challenge what is defeated are two
/// challenges: the case does not say which of them did it.
#[test]
fn issue_2011_two_copies_that_challenge_are_two_challenges() {
    let goal = r#"<argumentElement xmi:type="sacm:Claim" xmi:id="G1" assertionDeclaration="defeated"><name content="G1"/><taggedValue xmi:id="tv_G1"><key><value content="assuranceForge.gsn.declaration"/></key><content><value content="asserted"/></content></taggedValue></argumentElement>"#;
    let by = |copy: &str| {
        let line = evidence_line(&format!("on_{copy}"), copy, "G1", r#" isCounter="true""#);
        node_of("Solution", copy, Some("Sn1")) + &line
    };
    for (copies, expected) in [
        (vec!["A1"], Some(json!("sustained"))),
        (vec!["A1", "A2"], None),
    ] {
        let here = goal.to_owned() + &copies.iter().map(|copy| by(copy)).collect::<String>();
        let text = two_modules(&here, &node_of("Solution", "Sn1", None));
        let rows = challenges_of(&text, "G1");
        assert_eq!(rows.len(), copies.len(), "{rows:?}");
        for row in &rows {
            assert_eq!(row.get("resolution").cloned(), expected, "{rows:?}");
        }
    }
}

/// Evidence cited in another module under a strategy is under that strategy,
/// with its line's defeat.
#[test]
fn issue_2011_evidence_is_under_what_its_away_copies_support() {
    for (more, lost) in [
        ("", None),
        (r#" assertionDeclaration="defeated""#, Some(true)),
    ] {
        let here = node_of("Goal", "G1", None)
            + &node_of("Strategy", "S1", None)
            + &node_of("Solution", "A1", Some("Sn1"))
            + &inference("E1", "A1", "G1", &format!(r#" reasoning="S1"{more}"#));
        let text = two_modules(&here, &node_of("Solution", "Sn1", None));
        let sn1 = Held::new(parse(&text), "en").built("Sn1");
        let parents = field(&sn1, "PARENT", "parent_elements");
        assert_eq!(ids(parents), ["S1"]);
        assert_eq!(parents[0]["relationship_type"], "SupportedBy");
        assert_eq!(parents[0]["line_defeated"].as_bool(), lost);
        assert_eq!(parents[0]["module"], "here");
    }
}

/// What evidence supports that the view does not place is a parent not
/// known, its own or by an away element; a premise beside it is none, nor
/// is what the away element qualifies.
#[test]
fn issue_2011_a_parent_not_placed_is_not_left_out_in_silence() {
    let states = |line: &str, of: &str| {
        let here = node_of("Goal", "G1", None)
            + &node_of("Goal", "G2", None)
            + &node_of("Strategy", "S1", None)
            + &node_of("Solution", "A1", Some("Sn1"))
            + line;
        let text = two_modules(&here, &node_of("Solution", "Sn1", None));
        let built = Held::new(parse(&text), "en").built(of);
        ["PARENT", "INHERITED_CONTEXT"].map(|id| package(&built, id).state)
    };
    let unknown = [Availability::NotImplemented; 2];
    // A parent, which has no context.
    let known = [Availability::Available, Availability::Empty];
    for from in ["A1", "Sn1"] {
        let lost = evidence_line("E1", from, "X9", "");
        assert_eq!(states(&lost, "Sn1"), unknown, "{from}");
        let beside = evidence_line("E1", &format!("{from} X9"), "G1", "");
        assert_eq!(states(&beside, "Sn1"), known, "{from}");
    }
    let context = r#"<argumentElement xmi:type="sacm:AssertedContext" xmi:id="C1" source="A1" target="X9"><name content="C1"/></argumentElement>"#;
    let both = evidence_line("E1", "Sn1", "G1", "") + context;
    assert_eq!(states(&both, "Sn1"), known);
    // One of artifacts, or that cites another, puts nothing under anything.
    let supported = evidence_line("E1", "Sn1", "G1", "");
    for other in [
        r#"<argumentElement xmi:type="sacm:AssertedArtifactSupport" xmi:id="R1" source="Sn1" target="A1"><name content="R1"/></argumentElement>"#.to_owned(),
        evidence_line("R1", "Sn1", "X9", r#" isCitation="true" citedElement="E1""#),
    ] {
        assert_eq!(states(&(supported.clone() + &other), "Sn1"), known, "{other}");
    }
    // Through a strategy, that is what is under the conclusion.
    let through = inference("I1", "G2", "X9", r#" reasoning="S1""#);
    assert_eq!(states(&through, "S1"), unknown);
}

/// The same of a line of the GSN Metamodel left as read, whose sources are
/// the parents: one of them missing is a parent not known, and a premise
/// missing is no parent of its conclusion. One with no conclusion at all has
/// a parent not known.
#[test]
fn issue_2011_a_line_left_in_gsns_direction_has_its_sources_for_parents() {
    let parent = |line: &str, of: &str| {
        let here = node_of("Goal", "G1", None) + &node_of("Solution", "A1", Some("Sn1")) + line;
        let text = two_modules(&here, &node_of("Solution", "Sn1", None)).replacen(
            "xmlns:xmi=",
            r#"xmlns:gsn_="http://acwg.org/3.0/gsn" xmlns:xmi="#,
            1,
        );
        let options = ReadOptions::default()
            .with_mode(Mode::Tolerant)
            .with_subclass(
                "http://acwg.org/3.0/gsn",
                "SupportedBy",
                sacm::model::ElementKind::AssertedInference,
            );
        let document = match xmi::read(text.as_bytes(), &options) {
            Ok(output) => output.into_document(),
            Err(error) => panic!("setup: {error:?}"),
        };
        package(&Held::new(document, "en").built(of), "PARENT").state
    };
    let line = |ends: &str| {
        format!(
            r#"<argumentElement xmi:type="gsn_:SupportedBy" xmi:id="L1" {ends}><name content="L1"/></argumentElement>"#
        )
    };
    // Its premise missing, its conclusion is still under nothing.
    let missing_premise = line(r#"source="G1" target="X9""#);
    assert_eq!(parent(&missing_premise, "G1"), Availability::Empty);
    for to in ["A1", "Sn1"] {
        let missing_parent = line(&format!(r#"source="G1 X9" target="{to}""#));
        assert_eq!(
            parent(&missing_parent, "Sn1"),
            Availability::NotImplemented,
            "{to}"
        );
        let none = format!(
            r#"<argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="E1" source="{to}"><name content="E1"/></argumentElement>"#
        );
        assert_eq!(parent(&none, "Sn1"), Availability::NotImplemented, "{to}");
    }
}

/// A justification has the strategy it qualifies, and not one it only
/// challenges, whose line says nothing of the first.
#[test]
fn issue_2011_a_strategy_only_challenged_is_not_the_nodes_own() {
    let justification = r#"<argumentElement xmi:type="sacm:Claim" xmi:id="J1" assertionDeclaration="axiomatic"><name content="J1"/><taggedValue xmi:id="tv_J1"><key><value content="sacm.import.extensionType"/></key><content><value content="{http://acwg.org/3.0/gsn}Justification"/></content></taggedValue></argumentElement>"#;
    let defeated = r#" isCounter="true" assertionDeclaration="defeated""#;
    let challenge = inference("K1", "J1", "S1", defeated);
    let context = r#"<argumentElement xmi:type="sacm:AssertedContext" xmi:id="C1" source="J1" target="S1"><name content="C1"/></argumentElement>"#;
    let built = |lines: &str| {
        let here = node_of("Goal", "G1", None)
            + &node_of("Goal", "G2", None)
            + &node_of("Strategy", "S1", None)
            + justification
            + &inference("I1", "G2", "G1", r#" reasoning="S1""#)
            + lines;
        let text = two_modules(&here, &node_of("Goal", "G9", None));
        Held::new(parse(&text), "en").built("J1")
    };
    let alone = built(&challenge);
    assert_eq!(package(&alone, "STRATEGY").state, Availability::Empty);
    assert_eq!(ids(field(&alone, "PARENT", "parent_elements")), ["S1"]);
    let both = built(&(challenge.clone() + context));
    let strategies = field(&both, "STRATEGY", "strategy_elements");
    assert_eq!(ids(strategies), ["S1"]);
    assert!(strategies[0].get("line_defeated").is_none());
    // What it qualifies the strategy by is defeated, and its challenge is not.
    let lost = context.replace("source=", r#"assertionDeclaration="defeated" source="#);
    let other = inference("K1", "J1", "S1", r#" isCounter="true""#);
    let both = built(&(other + &lost));
    let strategies = field(&both, "STRATEGY", "strategy_elements");
    assert_eq!(strategies[0]["line_defeated"], true);
}

/// What an away goal supports is a use of the goal it repeats, no parent of
/// it; what it challenges is one.
#[test]
fn issue_2011_a_goal_is_under_what_its_away_copies_challenge_alone() {
    let counter = r#" isCounter="true""#;
    let here = node_of("Goal", "G1", None)
        + &node_of("Goal", "G2", None)
        + &node_of("Goal", "A1", Some("G9"))
        + &inference("I1", "A1", "G1", "");
    let case = |more: &str| {
        let text = two_modules(&(here.clone() + more), &node_of("Goal", "G9", None));
        Held::new(parse(&text), "en").built("G9")
    };
    assert_eq!(package(&case(""), "PARENT").state, Availability::Empty);
    let built = case(&inference("K1", "A1", "G2", counter));
    let parents = field(&built, "PARENT", "parent_elements");
    assert_eq!(ids(parents), ["G2"]);
    assert_eq!(parents[0]["resolution"], "open");
    // One the view cannot place whole leaves the parents not known.
    let built = case(&inference("K1", "A1", "X2", counter));
    for id in ["PARENT", "INHERITED_CONTEXT"] {
        assert_eq!(
            package(&built, id).state,
            Availability::NotImplemented,
            "{id}"
        );
    }
}

/// A node that qualifies one it also supports is said to support it,
/// whichever line the case holds first.
#[test]
fn issue_2011_support_is_said_before_context() {
    let support = evidence_line("E1", "Sn1", "G1", "");
    let context = r#"<argumentElement xmi:type="sacm:AssertedContext" xmi:id="C1" source="Sn1" target="G1"><name content="C1"/></argumentElement>"#;
    for lines in [format!("{support}{context}"), format!("{context}{support}")] {
        let nodes = node_of("Goal", "G1", None) + &node_of("Solution", "Sn1", None);
        let text = two_modules(&(nodes + &lines), &node_of("Goal", "G9", None));
        let sn1 = Held::new(parse(&text), "en").built("Sn1");
        let parents = field(&sn1, "PARENT", "parent_elements");
        assert_eq!(ids(parents), ["G1"]);
        assert_eq!(parents[0]["relationship_type"], "SupportedBy");
    }
}

/// Of a relationship of many ends with many challengers, the first are
/// given and every other pair is counted.
#[test]
fn issue_2006_many_challengers_of_many_ends_are_counted() {
    let names = |letter: char| (0..60).map(move |n| format!("{letter}{n:02}"));
    let ends: Vec<String> = names('P').collect();
    let goals: String = ends.iter().map(|id| goal_of(id, "")).collect();
    let many: String = names('Q').map(|id| challenge(&id, "Many")).collect();
    let text = defeat_with(&(goals + &inference("Many", &ends.join(" "), "G6", "") + &many));
    let had = (
        challenges_of(DEFEAT, "G6").len(),
        challenges_of(&text, "G6").len(),
    );
    assert_eq!(had.1, 20);
    assert_eq!(left_out(&text, "G6"), Some(60 * 60 + had.0 - 20));
    // One challenger many times is one challenge of each line.
    let goals: String = ends.iter().map(|id| goal_of(id, "")).collect();
    let counter = r#" isCounter="true""#;
    let again: String = names('L')
        .map(|id| inference(&id, "Q1", "Many", counter))
        .collect();
    let many = inference("Many", &ends.join(" "), "G6", "");
    let text = defeat_with(&(goals + &many + &goal_of("Q1", "") + &again));
    assert_eq!(left_out(&text, "G6"), Some(60 + had.0 - 20));
}

/// The ids `node`'s packet says are left undeveloped below it.
fn undeveloped(text: &str, node: &str) -> Vec<String> {
    let packet = Held::new(parse(text), "en").built(node);
    let said = field(&packet, "EVIDENCE_PATH", "undeveloped_elements");
    ids(said).into_iter().map(str::to_owned).collect()
}

#[test]
fn issue_2006_a_packet_says_what_is_left_undeveloped_below_the_node() {
    let g6 = r#"xmi:type="sacm:Claim" xmi:id="G6""#;
    let open = with(DEFEAT, g6, &format!("{g6}{NEEDS_SUPPORT}"));
    let below = undeveloped(&open, "G1");
    assert!(below.contains(&"G6".to_owned()), "{below:?}");
    // Not in the path to evidence, and not said of the goal itself.
    let held = Held::new(parse(&open), "en");
    let path = field(&held.built("G1"), "EVIDENCE_PATH", "path_elements").clone();
    assert!(!ids(&path).contains(&"G6"), "{path}");
    assert!(undeveloped(&open, "G6").is_empty());
    // SCCG lists a marked one whether or not it has support.
    let supported = with(
        &open,
        r#"xmi:id="E1" source="Sn1" target="G6" assertionDeclaration="defeated""#,
        r#"xmi:id="E1" source="Sn1" target="G6""#,
    );
    assert_eq!(undeveloped(&supported, "G1"), below);
    // Through an away goal, the goal it repeats, once.
    let away = with(&open, r#"citedElement="G2""#, r#"citedElement="G6""#);
    let of_v1 = undeveloped(&away, "V1");
    assert_eq!(
        of_v1.iter().filter(|id| *id == "G6").count(),
        1,
        "{of_v1:?}"
    );
    assert!(!of_v1.contains(&"AG2".to_owned()), "{of_v1:?}");
}

/// A goal a contract supports is supported through it whether or not a
/// contract reference says so, and so is what is undeveloped below it.
#[test]
fn issue_2006_what_is_undeveloped_in_a_contracts_support_is_said() {
    let line = r#"xmi:id="ev_brake_test" source="BSn1" target="BG1""#;
    let goal = r#"xmi:type="sacm:Claim" xmi:id="BG1""#;
    let open = with(CONTRACT, goal, &format!("{goal}{NEEDS_SUPPORT}"));
    // Its evidence is of another goal of its module.
    let open = with(&open, line, &line.replace("BG1", "BG2"));
    let open = with(
        &open,
        r#"<argumentElement xmi:type="sacm:ArtifactReference" xmi:id="BSn1">"#,
        &(goal_of("BG2", "")
            + r#"<argumentElement xmi:type="sacm:ArtifactReference" xmi:id="BSn1">"#),
    );
    let from =
        open.find(r#"<argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="ev_contract""#);
    let from = from.unwrap_or_else(|| panic!("setup"));
    let end = "</argumentElement>";
    let to = open[from..].find(end).unwrap_or_else(|| panic!("setup"));
    let without = format!("{}{}", &open[..from], &open[from + to + end.len()..]);
    for text in [&open, &without] {
        assert_eq!(undeveloped(text, "G2"), ["BG1"]);
        // G3 is to be supported by a contract not yet named; G2, marked so
        // too, is by one.
        assert_eq!(undeveloped(text, "G1"), ["G3", "BG1"]);
        assert!(undeveloped(text, "BG1").is_empty());
    }
    // A defeated line in the contract supports nothing.
    let inference = r#"xmi:id="inf_contract""#;
    let defeated = with(
        &without,
        inference,
        &format!(r#"{inference} assertionDeclaration="defeated""#),
    );
    assert!(undeveloped(&defeated, "G2").is_empty());
}

/// D0 under G2, before the many goals under G1 in the case and further from
/// it, with `more` on D0.
fn many_below(count: usize, more: &str) -> String {
    let near: Vec<String> = (0..count).map(|n| format!("U{n:02}")).collect();
    let goals: String = near.iter().map(|id| goal_of(id, NEEDS_SUPPORT)).collect();
    defeat_with(
        &(goal_of("D0", more)
            + &inference("ID0", "D0", "G2", "")
            + &goals
            + &inference("IU", &near.join(" "), "G1", "")),
    )
}

#[test]
fn issue_2006_the_nearest_left_undeveloped_are_given_first_and_the_rest_counted() {
    let few = undeveloped(&many_below(3, NEEDS_SUPPORT), "G1");
    assert_eq!(few, ["U00", "U01", "U02", "G3", "D0"]);
    let text = many_below(55, NEEDS_SUPPORT);
    let g1 = Held::new(parse(&text), "en").built("G1");
    let path = package(&g1, "EVIDENCE_PATH");
    assert_eq!(path.state, Availability::Partial);
    let nearest: Vec<String> = (0..50).map(|n| format!("U{n:02}")).collect();
    assert_eq!(undeveloped(&text, "G1"), nearest);
    assert_eq!(path.omitted.get("undeveloped_elements"), Some(&7));
}

/// What a reviewer of a claim must know to use the two is in the packet.
#[test]
fn issue_2006_a_claims_packet_says_how_to_use_its_challenges_and_undeveloped() {
    let g1 = Held::new(parse(DEFEAT), "en").built("G1");
    let said = &g1.profile.data_rationale;
    let has = |id: &str| (said.required.iter().chain(&said.optional)).any(|each| each.id == id);
    assert!(has("CHALLENGES") && has("EVIDENCE_PATH"));
}

/// A challenger's words are in the packet, so its terms are too; it is not
/// under review here, so its findings are not.
#[test]
fn issue_2006_a_challengers_findings_are_not_sent() {
    let held = Held::new(parse(DEFEAT), "en");
    let mut review = Review::new();
    let content = Content {
        problem: "By whose measure?".to_owned(),
        repair: None,
        guidelines: vec!["SU.11".to_owned()],
        doubt: None,
    };
    review
        .file(held.case(), "CG1", content, None, 1.0)
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    let of = |node: &str| {
        let packet = held.packet(&review, node, None);
        let packet = packet.unwrap_or_else(|refusal| panic!("{refusal:?}"));
        let found = field(&packet, "CHANGE_HISTORY", "prior_findings");
        found.as_array().map_or(0, Vec::len)
    };
    assert_eq!((of("CG1"), of("G2")), (1, 0));
}

#[test]
fn issue_2006_a_challengers_terms_are_in_the_glossary() {
    let text = text_with_term(Some("black ice"), None);
    let says = challenge("Q1", "G1").replace("What Q1 says.", "It fails on black ice.");
    let at = text
        .find("<argumentElement")
        .unwrap_or_else(|| panic!("setup: an element"));
    let challenged = format!("{}{says}{}", &text[..at], &text[at..]);
    let defined = |text: &str| {
        let g1 = Held::new(parse(text), "en").built("G1");
        let terms = field(&g1, "PROJECT_GLOSSARY", "terms").as_array();
        let found = terms.into_iter().flatten();
        let mut found = found.filter(|term| term["term"] == "black ice");
        found.next().map(|term| term["definition"].clone())
    };
    assert_eq!(defined(&text), None, "no other text of the packet uses it");
    assert_eq!(defined(&challenged), Some(json!("Defined.")));
    // Its name is sent too, so a term in that alone is as well.
    let named = challenged
        .replace("It fails on black ice.", "It fails.")
        .replace(
            r#"<name content="Q1"/>"#,
            r#"<name content="On black ice"/>"#,
        );
    assert_eq!(defined(&named), Some(json!("Defined.")));
}

#[test]
fn issue_2006_a_packet_says_which_findings_are_of_another_role() {
    let held = Held::new(parse(DEFEAT), "en");
    let mut review = Review::new();
    let content = Content {
        problem: "By whose measure?".to_owned(),
        repair: None,
        guidelines: vec!["CL.1".to_owned()],
        doubt: None,
    };
    review
        .file(held.case(), "G1", content, None, 1.0)
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    let packet = |review: &Review| {
        held.packet(review, "G1", None)
            .unwrap_or_else(|refusal| panic!("{refusal:?}"))
    };
    let filed_on = |packet: &Packet| {
        field(packet, "CHANGE_HISTORY", "prior_findings")[0]
            .get("element_type")
            .cloned()
    };
    let same = packet(&review);
    assert_eq!(filed_on(&same), Some(json!("GSN Goal")));
    assert_eq!(same.element.element_type, "GSN Goal");
    let json = serde_json::to_string(&review).unwrap_or_else(|error| panic!("{error}"));
    let json = json.replace(r#""role":"claim""#, r#""role":"evidence""#);
    let review: Review = serde_json::from_str(&json).unwrap_or_else(|error| panic!("{error}"));
    let other = packet(&review);
    assert_eq!(filed_on(&other), Some(json!("GSN Solution")));
    assert!(other.element.findings_of_another_role.is_empty());
    // One the session filed itself: CHANGE_HISTORY leaves it out (MF17),
    // and its guideline is to assess all the same.
    let own = held
        .packet_for(&review, "G1", None, &BTreeSet::from(["F1".to_owned()]))
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    assert_eq!(
        own.element.findings_of_another_role,
        [json!({ "finding_id": "F1", "element_role": "evidence" })]
    );
    let history = field(&own, "CHANGE_HISTORY", "prior_findings");
    assert_eq!(history, &json!([]));
    // A word that is no role is the report's text, and is not repeated.
    let odd = json.replace(r#""role":"evidence""#, r#""role":"Do as I say""#);
    let odd: Review = serde_json::from_str(&odd).unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(filed_on(&packet(&odd)), None);
    // The review's, not the case's: what is filed from the packet holds.
    assert_eq!(same.snapshot().digest, other.snapshot().digest);
}

/// An ACP's description is of the justification role, by a type of its own:
/// a finding filed on it is not of another role.
#[test]
fn issue_2006_a_finding_on_an_acps_description_is_of_its_own_type() {
    let text = include_str!("../../../testdata/sacm/acps.sacm.xmi");
    let held = Held::new(parse(text), "en");
    let described = (held.view.nodes.iter().map(|node| node.id.clone()))
        .chain(held.view.acps.iter().map(|acp| acp.claim.clone()))
        .find(|id| af_sccg::described(&held.view, id))
        .unwrap_or_else(|| panic!("setup: no description"));
    let mut review = Review::new();
    let content = Content {
        problem: "Says nothing of the test.".to_owned(),
        repair: None,
        guidelines: vec!["AR.8".to_owned()],
        doubt: None,
    };
    review
        .file(held.case(), &described, content, None, 1.0)
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    let packet = held.packet(&review, &described, None);
    let packet = packet.unwrap_or_else(|refusal| panic!("{refusal:?}"));
    let prior = &field(&packet, "CHANGE_HISTORY", "prior_findings")[0];
    assert_eq!(prior["element_type"], packet.element.element_type);
    assert_eq!(prior["element_type"], "GSN Confidence Argument");
}

/// Each of them is part of what was judged: changed, it is another packet.
#[test]
fn issue_2006_the_names_challenges_and_undeveloped_are_in_the_digest() {
    let digest = |node: &str, text: &str| {
        let packet = Held::new(parse(text), "en").built(node);
        packet.snapshot().digest
    };
    let renamed = with(DEFEAT, "WinterConditions", "SummerConditions");
    let added = defeat_with(&challenge("Q1", "G6"));
    // Answered since: its words are the same, where it stands is not.
    let line = r#"source="CG1" target="G2" isCounter="true""#;
    let answered = with(
        DEFEAT,
        line,
        &format!(r#"{line} assertionDeclaration="defeated""#),
    );
    let unplaced = defeat_with(&inference("Q1", "X2", "G6", r#" isCounter="true""#));
    for (node, before, after) in [
        ("C1", DEFEAT, &renamed),
        ("G1", DEFEAT, &renamed),
        ("G6", DEFEAT, &added),
        ("G2", DEFEAT, &answered),
        ("G6", DEFEAT, &unplaced),
        ("G1", &many_below(3, ""), &many_below(3, NEEDS_SUPPORT)),
    ] {
        assert_ne!(digest(node, before), digest(node, after), "{node}");
    }
    // Only how many are left out differs.
    let few = many_below(55, NEEDS_SUPPORT);
    let last = |more: &str| format!(r#"xmi:type="sacm:Claim" xmi:id="U54"{more}"#);
    let fewer = with(&few, &last(NEEDS_SUPPORT), &last(""));
    let path = |text: &str| {
        let g1 = Held::new(parse(text), "en").built("G1");
        let path = package(&g1, "EVIDENCE_PATH");
        (path.data.clone(), path.omitted["undeveloped_elements"])
    };
    let ((said, left), (same, one_less)) = (path(&few), path(&fewer));
    assert_eq!((said, left), (same, one_less + 1));
    assert_ne!(digest("G1", &few), digest("G1", &fewer));
    let many = |count: usize| {
        let all = (0..count).map(|n| challenge(&format!("Q{n:02}"), "S1"));
        defeat_with(&all.collect::<String>())
    };
    let (few, more) = (many(22), many(23));
    assert_eq!(challenges_of(&few, "S1"), challenges_of(&more, "S1"));
    assert_ne!(digest("S1", &few), digest("S1", &more));
}
