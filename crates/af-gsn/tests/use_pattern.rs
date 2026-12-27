//! Use pattern… from a file (pattern templates plan, T4: TP10 to TP14;
//! R35, W80 and W81 of `docs/standards/sacm-gsn-mapping.md`).
//!
//! A use copies the pattern into the case once, as an abstract package
//! below the case's root, and builds its instances under a Goal of the
//! case: each instance concrete, its tokens replaced, numbered after the
//! case's own identifiers, and linked to the copy by `abstractForm` when
//! the pattern's node is uninstantiated. A second use of the same pattern
//! takes the copy that is there. A ball under a solid ball's branch is
//! asked per instance of the outer one (T7): the 99-command pattern used
//! with a list of commands, and a pattern shaped as GSN v3 Figure 2:8-1
//! whose contributions are counted per hazard (§2:8.2.7).

use af_gsn::ElementKind;
use af_gsn::commands::Target;
use af_gsn::commands::{
    AddError, BallAnswer, Challenged, PatternUse, Refusal, add, add_contract_module, add_module,
    new_case, pattern_form, rename_module, set_defeated, unbuilt_line, use_pattern,
};
use af_gsn::pattern::is_pattern;
use af_gsn::view::{
    EdgeKind, MultiplicityKind, NodeKind, View, module_identifier, pattern_view, view,
};
use af_gsn::wellformed::check;
use af_terms::scope::{pattern_package_id, pattern_packages};
use af_terms::text::{languages, own_languages};
use std::collections::HashSet;

use sacm::edit::{
    self, CreateClaim, CreateDescription, CreateTaggedValue, DeleteElement, SetContent, SetName,
};
use sacm::model::{Document, ElementKind as SacmKind, LangString, MultiLangString};
use sacm::xmi::{self, Mode, ReadOptions, WriteOptions};

fn strict(bytes: &[u8]) -> Document {
    match xmi::read(bytes, &ReadOptions::default().with_mode(Mode::Strict)) {
        Ok(output) => {
            assert!(
                output.diagnostics().is_empty(),
                "the strict read reported {:?}",
                output.diagnostics()
            );
            output.document().clone()
        }
        Err(error) => panic!("a strict read refused the file: {error:?}"),
    }
}

fn sample(name: &str) -> Document {
    let path = format!("{}/../../testdata/sacm/{name}", env!("CARGO_MANIFEST_DIR"));
    let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"));
    strict(&bytes)
}

/// Written and read back strictly, with no diagnostic from the read or
/// from libSACM's validation.
fn round_trip(document: &Document) -> Document {
    let written = xmi::write(document, &WriteOptions::default()).expect("written");
    let read = strict(written.as_bytes());
    assert!(
        sacm::validation::validate(&read).is_empty(),
        "{:?}",
        sacm::validation::validate(&read)
    );
    read
}

/// A new case: its top Goal is G1, as the pattern's top is.
fn case() -> (Document, String) {
    let made = new_case("Shell case", "Main argument").expect("made");
    (made.document, made.goal)
}

fn values() -> Vec<(String, String)> {
    vec![("{list}".to_owned(), "the shell's command table".to_owned())]
}

fn commands(names: &[&str]) -> BallAnswer {
    BallAnswer::Many {
        element: "G2".to_owned(),
        within: Vec::new(),
        instances: names
            .iter()
            .map(|name| vec![("{command}".to_owned(), (*name).to_owned())])
            .collect(),
    }
}

fn assumption(included: bool) -> BallAnswer {
    BallAnswer::Optional {
        element: "A1".to_owned(),
        within: Vec::new(),
        included,
    }
}

fn request<'a>(
    pattern: &'a Document,
    goal: Option<&'a str>,
    values: &'a [(String, String)],
    balls: &'a [BallAnswer],
) -> PatternUse<'a> {
    PatternUse {
        pattern,
        goal,
        package: None,
        values,
        balls,
        choices: &[],
        take_statement: true,
        language: "en",
    }
}

fn used(
    document: &mut Document,
    request: &PatternUse<'_>,
) -> Result<af_gsn::commands::Used, AddError> {
    let shown = view(document, "en");
    use_pattern(document, &shown, request, "en")
}

fn refusal(result: Result<af_gsn::commands::Used, AddError>) -> Refusal {
    match result {
        Err(AddError::Refused(refusal)) => refusal,
        Err(other) => panic!("refused by libSACM: {other:?}"),
        Ok(_) => panic!("built"),
    }
}

fn node<'v>(view: &'v View, statement: &str) -> &'v af_gsn::view::Node {
    view.nodes
        .iter()
        .find(|node| node.statement.as_deref() == Some(statement))
        .unwrap_or_else(|| panic!("no node says {statement:?}"))
}

#[test]
fn the_form_asks_the_list_once_and_a_command_per_instance() {
    let pattern = sample("pattern-use.sacm.xmi");
    let form = pattern_form(&pattern, "en").expect("a form");
    assert_eq!(form.identifier, "argument-over-each-command");
    assert_eq!(form.version, "1.1");
    assert_eq!(form.top, "G1");
    let once: Vec<&str> = form.parameters.iter().map(|p| p.token.as_str()).collect();
    assert_eq!(once, ["{list}"]);
    let balls: Vec<(&str, MultiplicityKind, Vec<&str>)> = form
        .balls
        .iter()
        .map(|ball| {
            (
                ball.element.as_str(),
                ball.kind,
                ball.parameters.iter().map(|p| p.token.as_str()).collect(),
            )
        })
        .collect();
    assert_eq!(
        balls,
        [
            ("A1", MultiplicityKind::Optional, vec![]),
            ("G2", MultiplicityKind::Many, vec!["{command}"]),
        ]
    );
    let label = form
        .balls
        .iter()
        .find(|ball| ball.element == "G2")
        .and_then(|ball| ball.label.as_deref());
    assert_eq!(label, Some("one per command (99)"));
}

#[test]
fn a_use_on_g1_of_a_case_copies_the_pattern_and_builds_its_instances() {
    let pattern = sample("pattern-use.sacm.xmi");
    let (mut document, goal) = case();
    let values = values();
    let balls = [assumption(true), commands(&["open_case", "save_case"])];
    let made = used(
        &mut document,
        &request(&pattern, Some(&goal), &values, &balls),
    )
    .expect("built");
    assert!(made.copied);
    assert_eq!(made.top, goal);
    assert_eq!(
        pattern_package_id(&document, &made.copy).as_deref(),
        Some(made.copy.as_str())
    );
    let document = round_trip(&document);
    assert!(!is_pattern(&document));

    let shown = view(&document, "en");
    // G1 takes the pattern's top statement and keeps its identifier.
    let top = shown.nodes.iter().find(|node| node.id == goal).expect("G1");
    assert_eq!(top.identifier, "G1");
    assert_eq!(
        top.statement.as_deref(),
        Some(
            "Every command the desktop shell offers its interface checks its arguments and acts only on the case the user opened."
        )
    );
    // One instance per command, the token replaced, numbered after G1.
    let open = node(
        &shown,
        "open_case checks its arguments and acts only on the open case.",
    );
    let save = node(
        &shown,
        "save_case checks its arguments and acts only on the open case.",
    );
    assert_eq!(open.kind, NodeKind::Goal);
    assert!(!open.uninstantiated && !save.uninstantiated);
    node(&shown, "The commands the shell's command table lists.");
    node(
        &shown,
        "The interface reaches the shell by no other way than its commands.",
    );
    for command in ["open_case", "save_case"] {
        node(&shown, &format!("The threat model's entry for {command}."));
        node(
            &shown,
            &format!("{command} refuses an argument outside what it accepts."),
        );
        node(
            &shown,
            &format!("{command} reads and writes files only in the folder of the opened case."),
        );
        node(
            &shown,
            &format!("Tests of the arguments {command} refuses."),
        );
    }
    // No token, ball or uninstantiated mark is left in the case's view.
    for each in &shown.nodes {
        let text = each.statement.as_deref().unwrap_or_default();
        assert!(!text.contains('{'), "{text}");
        assert!(!each.uninstantiated, "{}", each.id);
    }
    assert!(shown.edges.iter().all(|edge| edge.multiplicity.is_none()));
    // The case's identifiers are its own and each is used once (W10).
    let mut identifiers: Vec<&str> = shown
        .nodes
        .iter()
        .map(|node| node.identifier.as_str())
        .collect();
    let count = identifiers.len();
    identifiers.sort_unstable();
    identifiers.dedup();
    assert_eq!(identifiers.len(), count, "{identifiers:?}");
    // Numbered after the case's G1, though the copy holds a G1 to G4 of
    // its own (TP13).
    let mut goals: Vec<&str> = shown
        .nodes
        .iter()
        .filter(|node| node.kind == NodeKind::Goal)
        .map(|node| node.identifier.as_str())
        .collect();
    goals.sort_unstable();
    assert_eq!(goals, ["G1", "G2", "G3", "G4", "G5", "G6", "G7"]);
    // 1 + A1, S1, C1 + per command C2, G2, G3, G4, Sn1.
    assert_eq!(shown.nodes.len(), 4 + 2 * 5);
    // The strategy holds both command Goals under one inference.
    let support: Vec<_> = shown
        .edges
        .iter()
        .filter(|edge| edge.kind == EdgeKind::SupportedBy && edge.to == open.id)
        .collect();
    assert_eq!(support.len(), 1);

    // Each instance of an uninstantiated node names the copy's element.
    let form = |id: &str| {
        document
            .get(id)
            .and_then(|element| element.abstract_form())
            .map(|form| form.as_str().to_owned())
    };
    let g2_copy = form(&open.id).expect("an abstract form");
    assert_eq!(form(&save.id).as_deref(), Some(g2_copy.as_str()));
    assert_eq!(
        pattern_package_id(&document, &g2_copy).as_deref(),
        Some(made.copy.as_str())
    );
    assert!(
        document
            .get(&g2_copy)
            .is_some_and(|element| element.is_abstract())
    );
    // The top is concrete in the pattern: G1 is not linked.
    assert_eq!(form(&goal), None);

    // The case's architecture is its own module alone.
    let modules =
        af_gsn::architecture::architecture(&document, &shown, None, "en").expect("a view");
    assert_eq!(modules.symbols.len(), 1);
    // The copy is drawn on its own, whole, with its balls.
    let copy = pattern_view(&document, &made.copy, "en").expect("the copy's view");
    assert_eq!(copy.nodes.len(), 9);
    assert_eq!(
        copy.edges
            .iter()
            .filter(|edge| edge.multiplicity.is_some())
            .count(),
        2
    );

    // The case's checks say nothing of the copy's balls or tokens.
    let found = check(&document, &shown);
    assert!(
        found.iter().all(|finding| finding
            .nodes
            .iter()
            .all(|id| pattern_package_id(&document, id).is_none())),
        "{found:?}"
    );
}

#[test]
fn a_second_use_takes_the_copy_that_is_there() {
    let pattern = sample("pattern-use.sacm.xmi");
    let (mut document, goal) = case();
    let values = values();
    let balls = [assumption(false), commands(&["open_case"])];
    let first = used(
        &mut document,
        &request(&pattern, Some(&goal), &values, &balls),
    )
    .expect("built");
    let second = used(&mut document, &request(&pattern, None, &values, &balls)).expect("built");
    assert!(!second.copied);
    assert_eq!(second.copy, first.copy);
    assert_eq!(pattern_packages(&document).len(), 1);
    let document = round_trip(&document);
    let shown = view(&document, "en");
    // A hollow ball not included leaves its branch out.
    assert!(shown.nodes.iter().all(|node| node.statement.as_deref()
        != Some("The interface reaches the shell by no other way than its commands.")));
    // The new top-level Goal is numbered after the first use's.
    let tops: Vec<&str> = shown
        .nodes
        .iter()
        .filter(|node| {
            node.kind == NodeKind::Goal && !shown.edges.iter().any(|edge| edge.to == node.id)
        })
        .map(|node| node.id.as_str())
        .collect();
    assert_eq!(tops.len(), 2, "{tops:?}");
    assert!(tops.contains(&second.top.as_str()));
}

#[test]
fn a_copy_of_the_same_version_with_other_content_is_refused() {
    let pattern = sample("pattern-use.sacm.xmi");
    let (mut document, goal) = case();
    let values = values();
    let balls = [assumption(true), commands(&["open_case"])];
    let first = used(
        &mut document,
        &request(&pattern, Some(&goal), &values, &balls),
    )
    .expect("built");
    // The copy's G2 says something else.
    let copy_g2 = document
        .elements()
        .find(|element| {
            pattern_package_id(&document, element.id().as_str()).as_deref()
                == Some(first.copy.as_str())
                && element.kind() == SacmKind::Claim
                && element.name().and_then(|name| name.content()) == Some("CommandChecked")
        })
        .and_then(|element| element.descriptions().next())
        .map(|description| description.id().clone())
        .expect("the copy's G2");
    edit::apply(
        &mut document,
        SetContent::new(
            copy_g2,
            MultiLangString::from_iter([LangString::new("{command} is checked.")]),
        ),
    )
    .expect("set");
    let before = document.clone();
    let refused = refusal(used(
        &mut document,
        &request(&pattern, None, &values, &balls),
    ));
    assert_eq!(refused, Refusal::PatternCopyDiffers);
    assert_eq!(refused.code(), "AF-EDIT-096");
    assert_eq!(document, before);
}

#[test]
fn a_case_holding_a_copied_labels_id_keeps_it_and_the_copy_names_its_own() {
    let pattern = sample("pattern-use.sacm.xmi");
    let (mut document, goal) = case();
    let package = af_gsn::view::argument_package_of(&document, &goal).expect("a package");
    edit::apply(
        &mut document,
        CreateClaim::new(package.as_str(), LangString::new("Taken")).with_id("ic_G2_label"),
    )
    .expect("made");
    let values = values();
    let balls = [assumption(true), commands(&["open_case"])];
    let made = used(
        &mut document,
        &request(&pattern, Some(&goal), &values, &balls),
    )
    .expect("built");
    let document = round_trip(&document);
    // The case's element is as it was.
    let own = document.get("ic_G2_label").expect("the case's own");
    assert_eq!(own.kind(), SacmKind::Claim);
    assert_eq!(pattern_package_id(&document, "ic_G2_label"), None);
    // The copy's label tag names the copy's constraint, which says the label.
    let label_tag = document
        .elements()
        .filter(|element| {
            pattern_package_id(&document, element.id().as_str()).as_deref()
                == Some(made.copy.as_str())
        })
        .find(|element| {
            element
                .key()
                .and_then(|key| key.values().first())
                .and_then(|value| value.content())
                == Some("assuranceForge.gsn.multiplicity.label")
        })
        .expect("the copy's label tag");
    let named = label_tag
        .content()
        .and_then(|content| content.values().first())
        .and_then(|value| value.content())
        .expect("a constraint named")
        .to_owned();
    assert_ne!(named, "ic_G2_label");
    let constraint = document.get(&named).expect("the copy's constraint");
    assert_eq!(constraint.kind(), SacmKind::ImplementationConstraint);
    assert_eq!(
        pattern_package_id(&document, &named).as_deref(),
        Some(made.copy.as_str())
    );
    let copy = pattern_view(&document, &made.copy, "en").expect("the copy's view");
    assert!(
        copy.edges
            .iter()
            .filter_map(|edge| edge.multiplicity.as_ref())
            .any(|ball| ball.label.as_deref() == Some("one per command (99)")),
        "{:?}",
        copy.edges
            .iter()
            .filter_map(|edge| edge.multiplicity.as_ref())
            .collect::<Vec<_>>()
    );
}

#[test]
fn a_pattern_with_no_identifier_or_version_is_refused() {
    for tag in ["tv_pattern_identifier", "tv_pattern_version"] {
        let mut pattern = sample("pattern-use.sacm.xmi");
        edit::apply(&mut pattern, DeleteElement::new(tag)).expect("deleted");
        assert_eq!(
            pattern_form(&pattern, "en").err(),
            Some(Refusal::PatternUnnamed)
        );
        let (mut document, goal) = case();
        let before = document.clone();
        let values = values();
        let balls = [assumption(true), commands(&["open_case"])];
        let refused = refusal(used(
            &mut document,
            &request(&pattern, Some(&goal), &values, &balls),
        ));
        assert_eq!(refused, Refusal::PatternUnnamed);
        assert_eq!(refused.code(), "AF-EDIT-095");
        assert_eq!(document, before);
    }
}

/// The 99-command pattern answered as T7 asks it: per command, its threats
/// (C2), whether its files claim is included (G4) and its tests (Sn1).
fn ninety_nine(open_threats: &[&str], save_tests: usize) -> Vec<BallAnswer> {
    let rows = |count: usize| -> Vec<Vec<(String, String)>> { vec![Vec::new(); count] };
    vec![
        BallAnswer::Many {
            element: "G2".to_owned(),
            within: Vec::new(),
            instances: ["open_case", "save_case"]
                .iter()
                .map(|name| vec![("{command}".to_owned(), (*name).to_owned())])
                .collect(),
        },
        BallAnswer::Many {
            element: "C2".to_owned(),
            within: vec![0],
            instances: rows(open_threats.len()),
        },
        BallAnswer::Optional {
            element: "G4".to_owned(),
            within: vec![0],
            included: true,
        },
        BallAnswer::Many {
            element: "Sn1".to_owned(),
            within: vec![0],
            instances: rows(1),
        },
        BallAnswer::Many {
            element: "C2".to_owned(),
            within: vec![1],
            instances: rows(1),
        },
        BallAnswer::Optional {
            element: "G4".to_owned(),
            within: vec![1],
            included: false,
        },
        BallAnswer::Many {
            element: "Sn1".to_owned(),
            within: vec![1],
            instances: rows(save_tests),
        },
    ]
}

/// The nodes `id` reaches by its lines of `kind`.
fn below<'v>(view: &'v View, id: &str, kind: EdgeKind) -> Vec<&'v af_gsn::view::Node> {
    view.edges
        .iter()
        .filter(|edge| edge.from == id && edge.kind == kind)
        .filter_map(|edge| view.nodes.iter().find(|node| node.id == edge.to))
        .collect()
}

/// Each identifier of the case's view is used once (W10, §1:3.5.4).
fn identifiers_unique(view: &View) {
    let mut identifiers: Vec<&str> = view
        .nodes
        .iter()
        .map(|node| node.identifier.as_str())
        .collect();
    let count = identifiers.len();
    identifiers.sort_unstable();
    identifiers.dedup();
    assert_eq!(identifiers.len(), count, "{identifiers:?}");
}

#[test]
fn the_99_command_pattern_asks_its_inner_balls_per_command() {
    let pattern = sample("pattern-file.sacm.xmi");
    let form = pattern_form(&pattern, "en").expect("a form (T7 lifts AF-EDIT-099)");
    assert!(form.parameters.is_empty());
    let balls: Vec<(&str, MultiplicityKind, Vec<&str>, Option<&str>)> = form
        .balls
        .iter()
        .map(|ball| {
            (
                ball.element.as_str(),
                ball.kind,
                ball.parameters.iter().map(|p| p.token.as_str()).collect(),
                ball.within.as_deref(),
            )
        })
        .collect();
    // In the pattern's order from its top (G2, then C2, G3 with Sn1 below
    // it, and G4). {command} is used in G2, C2, G3, G4 and Sn1: a column of
    // G2, the innermost solid ball whose branch holds them all.
    assert_eq!(
        balls,
        [
            ("G2", MultiplicityKind::Many, vec!["{command}"], None),
            ("C2", MultiplicityKind::Many, vec![], Some("G2")),
            ("Sn1", MultiplicityKind::Many, vec![], Some("G2")),
            ("G4", MultiplicityKind::Optional, vec![], Some("G2")),
        ]
    );
}

#[test]
fn the_99_command_pattern_is_used_with_a_list_of_commands() {
    let pattern = sample("pattern-file.sacm.xmi");
    let (mut document, goal) = case();
    let balls = ninety_nine(&["path traversal", "a forged case id"], 3);
    let made = used(&mut document, &request(&pattern, Some(&goal), &[], &balls)).expect("built");
    let document = round_trip(&document);
    let shown = view(&document, "en");
    identifiers_unique(&shown);
    // No token, ball or uninstantiated mark is left in the case's view.
    for each in &shown.nodes {
        let text = each.statement.as_deref().unwrap_or_default();
        assert!(!text.contains('{'), "{text}");
        assert!(!each.uninstantiated, "{}", each.id);
    }
    assert!(shown.edges.iter().all(|edge| edge.multiplicity.is_none()));

    let open = node(
        &shown,
        "open_case checks its arguments and acts only on the open case.",
    );
    let save = node(
        &shown,
        "save_case checks its arguments and acts only on the open case.",
    );
    // Per command, as many threats as its own row asks (§2:8.2.7).
    let threats = |goal: &str| below(&shown, goal, EdgeKind::InContextOf);
    assert_eq!(threats(&open.id).len(), 2);
    assert_eq!(threats(&save.id).len(), 1);
    for threat in threats(&open.id) {
        assert_eq!(
            threat.statement.as_deref(),
            Some("The threat model's entry for open_case.")
        );
    }
    // G4 included for open_case alone; G3 under both.
    let under = |goal: &str| -> Vec<String> {
        below(&shown, goal, EdgeKind::SupportedBy)
            .iter()
            .filter_map(|node| node.statement.clone())
            .collect()
    };
    let mut open_under = under(&open.id);
    open_under.sort();
    assert_eq!(
        open_under,
        [
            "open_case reads and writes files only in the folder of the opened case.",
            "open_case refuses an argument outside what it accepts.",
        ]
    );
    assert_eq!(
        under(&save.id),
        ["save_case refuses an argument outside what it accepts."]
    );
    // Per command, as many tests as its own row asks, under its own G3.
    let tests = |command: &str| {
        let g3 = node(
            &shown,
            &format!("{command} refuses an argument outside what it accepts."),
        );
        below(&shown, &g3.id, EdgeKind::SupportedBy)
            .iter()
            .map(|node| node.statement.clone().unwrap_or_default())
            .collect::<Vec<_>>()
    };
    assert_eq!(
        tests("open_case"),
        ["Tests of the arguments open_case refuses."]
    );
    assert_eq!(tests("save_case").len(), 3);
    assert!(
        tests("save_case")
            .iter()
            .all(|text| text == "Tests of the arguments save_case refuses.")
    );
    // G1, S1, C1; open_case: G2, 2 × C2, G3, G4, Sn1; save_case: G2, C2,
    // G3, 3 × Sn1.
    assert_eq!(shown.nodes.len(), 3 + 6 + 6);

    // Each instance of an inner ball names the copy's element (TP12), the
    // same for every instance of it.
    let forms: HashSet<String> = threats(&open.id)
        .iter()
        .chain(threats(&save.id).iter())
        .filter_map(|threat| document.get(&threat.id)?.abstract_form())
        .map(|form| form.as_str().to_owned())
        .collect();
    assert_eq!(forms.len(), 1, "{forms:?}");
    let form = forms.into_iter().next().unwrap_or_default();
    assert_eq!(
        pattern_package_id(&document, &form).as_deref(),
        Some(made.copy.as_str())
    );
    // The case's checks say nothing of the copy.
    let found = check(&document, &shown);
    assert!(
        found.iter().all(|finding| finding
            .nodes
            .iter()
            .all(|id| pattern_package_id(&document, id).is_none())),
        "{found:?}"
    );
}

/// The Figure 2:8-1 shaped pattern's answers for the fuel control software
/// of the engine system (Table 2:8-1): two hazards, the first with three
/// contributions and its safety requirement, the second with `exhaustion`
/// contributions and none.
fn fuel_control(exhaustion: &[&str]) -> (Vec<(String, String)>, Vec<BallAnswer>) {
    let values = vec![
        ("{system}".to_owned(), "the engine system".to_owned()),
        (
            "{software}".to_owned(),
            "the fuel control software".to_owned(),
        ),
    ];
    let rows = |token: &str, names: &[&str]| -> Vec<Vec<(String, String)>> {
        names
            .iter()
            .map(|name| vec![(token.to_owned(), (*name).to_owned())])
            .collect()
    };
    let balls = vec![
        BallAnswer::Many {
            element: "G3".to_owned(),
            within: Vec::new(),
            instances: rows("{hazard}", &["fuel starvation", "fuel exhaustion"]),
        },
        BallAnswer::Optional {
            element: "C3".to_owned(),
            within: vec![0],
            included: true,
        },
        BallAnswer::Many {
            element: "G4".to_owned(),
            within: vec![0],
            instances: rows(
                "{contribution}",
                &[
                    "Fuel distribution management",
                    "Fuel pump management",
                    "Fuel cut-off valve management",
                ],
            ),
        },
        BallAnswer::Optional {
            element: "C3".to_owned(),
            within: vec![1],
            included: false,
        },
        BallAnswer::Many {
            element: "G4".to_owned(),
            within: vec![1],
            instances: rows("{contribution}", exhaustion),
        },
    ];
    (values, balls)
}

#[test]
fn figure_2_8_1s_contributions_are_counted_per_hazard() {
    let pattern = sample("pattern-hazards.sacm.xmi");
    let form = pattern_form(&pattern, "en").expect("a form");
    let mut once: Vec<&str> = form.parameters.iter().map(|p| p.token.as_str()).collect();
    once.sort_unstable();
    assert_eq!(once, ["{software}", "{system}"]);
    let balls: Vec<(&str, Vec<&str>, Option<&str>)> = form
        .balls
        .iter()
        .map(|ball| {
            (
                ball.element.as_str(),
                ball.parameters.iter().map(|p| p.token.as_str()).collect(),
                ball.within.as_deref(),
            )
        })
        .collect();
    assert_eq!(
        balls,
        [
            ("G3", vec!["{hazard}"], None),
            ("C3", vec![], Some("G3")),
            ("G4", vec!["{contribution}"], Some("G3")),
        ]
    );

    let (mut document, goal) = case();
    let (values, balls) = fuel_control(&["Fuel monitoring management", "Fuel jettison management"]);
    used(
        &mut document,
        &request(&pattern, Some(&goal), &values, &balls),
    )
    .expect("built");
    let document = round_trip(&document);
    let shown = view(&document, "en");
    identifiers_unique(&shown);
    let top = shown.nodes.iter().find(|node| node.id == goal).expect("G1");
    assert_eq!(
        top.statement.as_deref(),
        Some("the fuel control software is acceptably safe to operate within the engine system.")
    );
    // Per hazard: its Strategy, and under it its own contributions, three
    // for starvation and two for exhaustion (§2:8.2.7).
    let contributions = |hazard: &str| -> Vec<String> {
        let goal = node(
            &shown,
            &format!(
                "The contribution of the fuel control software to {hazard} is acceptably managed."
            ),
        );
        let strategies = below(&shown, &goal.id, EdgeKind::SupportedBy);
        assert_eq!(strategies.len(), 1, "{hazard}");
        assert_eq!(strategies[0].kind, NodeKind::Strategy);
        assert_eq!(
            strategies[0].statement.as_deref(),
            Some(
                format!(
                    "Argument over each identified contribution of the fuel control software to {hazard}."
                )
                .as_str()
            )
        );
        below(&shown, &strategies[0].id, EdgeKind::SupportedBy)
            .iter()
            .map(|node| node.statement.clone().unwrap_or_default())
            .collect()
    };
    assert_eq!(
        contributions("fuel starvation"),
        [
            "Fuel distribution management by the fuel control software to fuel starvation is acceptably managed.",
            "Fuel pump management by the fuel control software to fuel starvation is acceptably managed.",
            "Fuel cut-off valve management by the fuel control software to fuel starvation is acceptably managed.",
        ]
    );
    assert_eq!(
        contributions("fuel exhaustion"),
        [
            "Fuel monitoring management by the fuel control software to fuel exhaustion is acceptably managed.",
            "Fuel jettison management by the fuel control software to fuel exhaustion is acceptably managed.",
        ]
    );
    // The hollow ball answered per hazard: the requirement for one alone.
    let requirements: Vec<&str> = shown
        .nodes
        .iter()
        .filter_map(|node| node.statement.as_deref())
        .filter(|text| text.starts_with("The safety requirement"))
        .collect();
    assert_eq!(
        requirements,
        [
            "The safety requirement on the contribution of the fuel control software to fuel starvation."
        ]
    );
    // G1 (the case's), C1, A1, G2, S1; per hazard G3 and S2; C3 once;
    // 3 + 2 contributions.
    assert_eq!(shown.nodes.len(), 5 + 4 + 1 + 5);
    // The contributions stay undeveloped, as the pattern leaves them
    // (§2:8.2.4).
    assert_eq!(
        shown
            .nodes
            .iter()
            .filter(|node| node.kind == NodeKind::Goal && node.undeveloped)
            .count(),
        5
    );
}

#[test]
fn a_hazard_with_no_contribution_listed_has_no_strategy_over_them() {
    let pattern = sample("pattern-hazards.sacm.xmi");
    let (mut document, goal) = case();
    let (values, balls) = fuel_control(&[]);
    used(
        &mut document,
        &request(&pattern, Some(&goal), &values, &balls),
    )
    .expect("built");
    let shown = view(&round_trip(&document), "en");
    let exhaustion = node(
        &shown,
        "The contribution of the fuel control software to fuel exhaustion is acceptably managed.",
    );
    assert!(below(&shown, &exhaustion.id, EdgeKind::SupportedBy).is_empty());
    let starvation = node(
        &shown,
        "The contribution of the fuel control software to fuel starvation is acceptably managed.",
    );
    assert_eq!(
        below(&shown, &starvation.id, EdgeKind::SupportedBy).len(),
        1
    );
    assert_eq!(
        shown
            .nodes
            .iter()
            .filter(|node| node.kind == NodeKind::Strategy)
            .count(),
        2,
        "S1, and S2 for starvation alone"
    );
}

#[test]
fn nested_answers_must_be_exactly_those_asked() {
    let pattern = sample("pattern-file.sacm.xmi");
    let (mut document, goal) = case();
    let before = document.clone();
    let full = ninety_nine(&["path traversal"], 2);
    let mut cases: Vec<Vec<BallAnswer>> = Vec::new();
    // An inner ball answered for one command and not the other.
    cases.push(full.iter().take(6).cloned().collect());
    // An inner ball answered once for all, as T4 asked a ball.
    let mut flat: Vec<BallAnswer> = full.iter().take(4).cloned().collect();
    for answer in &mut flat {
        match answer {
            BallAnswer::Many { within, .. } | BallAnswer::Optional { within, .. } => {
                within.clear();
            }
        }
    }
    cases.push(flat);
    // An answer for a command the list does not have.
    let mut extra = full.clone();
    extra.push(BallAnswer::Many {
        element: "Sn1".to_owned(),
        within: vec![2],
        instances: vec![Vec::new()],
    });
    cases.push(extra);
    // Twice for one command.
    let mut twice = full.clone();
    twice.push(full[3].clone());
    cases.push(twice);
    // A solid ball answered as a hollow one, for one command.
    let mut kind = full.clone();
    kind[3] = BallAnswer::Optional {
        element: "Sn1".to_owned(),
        within: vec![0],
        included: true,
    };
    cases.push(kind);
    for balls in cases {
        assert_eq!(
            refusal(used(
                &mut document,
                &request(&pattern, Some(&goal), &[], &balls)
            )),
            Refusal::PatternAnswers,
            "{balls:?}"
        );
        assert_eq!(document, before);
    }

    // Under a hollow ball left out, nothing is asked: an answer there is
    // refused, and none is needed.
    let pattern = sample("pattern-hazards.sacm.xmi");
    let (values, mut balls) = fuel_control(&["Fuel monitoring management"]);
    balls[3] = BallAnswer::Optional {
        element: "C3".to_owned(),
        within: vec![1],
        included: false,
    };
    used(
        &mut document.clone(),
        &request(&pattern, Some(&goal), &values, &balls),
    )
    .expect("built");
}

#[test]
fn a_use_is_refused_where_it_cannot_be_built() {
    let pattern = sample("pattern-use.sacm.xmi");
    let values = values();
    let balls = [assumption(true), commands(&["open_case"])];

    // A case is not a pattern.
    let (mut document, goal) = case();
    let not_a_pattern = document.clone();
    assert_eq!(
        refusal(used(
            &mut document,
            &request(&not_a_pattern, Some(&goal), &values, &balls)
        ))
        .code(),
        "AF-EDIT-094"
    );

    // On a Goal with support below it.
    let (mut document, goal) = case();
    let shown = view(&document, "en");
    add(
        &mut document,
        &shown,
        Target::Node(&goal),
        ElementKind::Goal,
    )
    .expect("added");
    let before = document.clone();
    assert_eq!(
        refusal(used(
            &mut document,
            &request(&pattern, Some(&goal), &values, &balls)
        ))
        .code(),
        "AF-EDIT-097"
    );
    assert_eq!(document, before);

    // Answers that are not those the form asks.
    let (mut document, goal) = case();
    let blank = vec![("{list}".to_owned(), "  ".to_owned())];
    assert_eq!(
        refusal(used(
            &mut document,
            &request(&pattern, Some(&goal), &blank, &balls)
        ))
        .code(),
        "AF-EDIT-101"
    );
    assert_eq!(
        refusal(used(
            &mut document,
            &request(&pattern, Some(&goal), &values, &balls[1..])
        ))
        .code(),
        "AF-EDIT-101"
    );

    // In a pattern file.
    let mut file = sample("pattern-use.sacm.xmi");
    assert_eq!(
        refusal(used(
            &mut file,
            &request(&pattern, Some("G1"), &values, &balls)
        ))
        .code(),
        "AF-EDIT-102"
    );
}

#[test]
fn a_use_with_no_instance_of_the_solid_ball_leaves_its_strategy_out() {
    let pattern = sample("pattern-use.sacm.xmi");
    let (mut document, goal) = case();
    let values = values();
    let balls = [assumption(false), commands(&[])];
    used(
        &mut document,
        &request(&pattern, Some(&goal), &values, &balls),
    )
    .expect("built");
    let shown = view(&round_trip(&document), "en");
    // Only G1: no Strategy without a Goal below it, nor its context.
    assert_eq!(
        shown.nodes.len(),
        1,
        "{:?}",
        shown.nodes.iter().map(|n| &n.statement).collect::<Vec<_>>()
    );
}

/// The copy's identifiers are its own (TP13): a later use is numbered after
/// the case's G1 alone, though the copy holds a G1 to G4.
#[test]
fn a_later_use_is_numbered_counting_nothing_of_the_copy() {
    let pattern = sample("pattern-use.sacm.xmi");
    let (mut document, goal) = case();
    let values = values();
    // A first use with no instance: the copy and G1, nothing below it.
    let none = [assumption(false), commands(&[])];
    used(
        &mut document,
        &request(&pattern, Some(&goal), &values, &none),
    )
    .expect("built");
    let copy = &pattern_packages(&document)[0];
    let held = pattern_view(&document, copy.id().as_str(), "en").expect("the copy");
    assert!(held.nodes.iter().any(|node| node.identifier == "G4"));
    // From the canvas: a new top-level Goal, numbered G2.
    let one = [assumption(false), commands(&["open_case"])];
    let second = used(&mut document, &request(&pattern, None, &values, &one)).expect("built");
    let shown = view(&document, "en");
    let top = shown
        .nodes
        .iter()
        .find(|node| node.id == second.top)
        .expect("the top");
    assert_eq!(top.identifier, "G2");
}

/// #889: a module of the copy is the pattern's (R35), its name its own: it
/// does not count against the case's modules. A new module of the case
/// may take it, and so may the case's own module, which is then identified
/// by it (MX5) while the copy's module keeps it too. Two of the case's own
/// modules are still not named alike.
#[test]
fn a_module_name_in_the_copy_is_free_for_the_case() {
    let pattern = sample("pattern-use.sacm.xmi");
    let (mut document, goal) = case();
    let values = values();
    let none = [assumption(false), commands(&[])];
    used(
        &mut document,
        &request(&pattern, Some(&goal), &values, &none),
    )
    .expect("built");
    let module = |in_copy: bool| {
        document
            .elements()
            .find(|element| {
                element.kind() == SacmKind::ArgumentPackage
                    && pattern_package_id(&document, element.id().as_str()).is_some() == in_copy
            })
            .map(|element| element.id().as_str().to_owned())
            .expect("a module")
    };
    let (own, copied) = (module(false), module(true));
    assert_eq!(
        module_identifier(&document, &copied).as_deref(),
        Some("ShellArgument"),
        "setup: the copy's module"
    );

    let mut added = document.clone();
    add_module(&mut added, None, "ShellArgument").expect("a new module takes the name");
    // A contract module's name is checked first: refused here for its
    // participant, which has no interface, not for the name.
    let mut contract = document.clone();
    assert!(matches!(
        add_contract_module(&mut contract, "ShellArgument", &[&own]),
        Err(AddError::Refused(Refusal::ParticipantWithoutInterface))
    ));

    rename_module(&mut document, &own, "ShellArgument").expect("renamed");
    assert_eq!(
        module_identifier(&document, &own).as_deref(),
        Some("ShellArgument")
    );
    assert_eq!(
        module_identifier(&document, &copied).as_deref(),
        Some("ShellArgument")
    );
    assert!(matches!(
        add_module(&mut document, None, " ShellArgument "),
        Err(AddError::Refused(Refusal::ModuleNameTaken))
    ));
}

/// The pattern with its solid ball on the Strategy S1 instead of G2: an
/// argument per command, each Strategy with its own premises.
fn ball_on_the_strategy() -> Document {
    let path = format!(
        "{}/../../testdata/sacm/pattern-use.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    let text = std::fs::read_to_string(&path).expect("the fixture");
    let tag = |id: &str, key: &str, value: &str| {
        format!(
            r#"<taggedValue xmi:id="{id}"><key><value content="{key}" /></key><content><value content="{value}" /></content></taggedValue>"#
        )
    };
    let moved = text
        .replace(
            &tag(
                "tv_G2_multiplicity",
                "assuranceForge.gsn.multiplicity",
                "many",
            ),
            "",
        )
        .replace(
            &tag(
                "tv_G2_label",
                "assuranceForge.gsn.multiplicity.label",
                "ic_G2_label",
            ),
            "",
        )
        .replace(
            r#"<name content="OverCommands" />"#,
            &format!(
                r#"<name content="OverCommands" />{}"#,
                tag(
                    "tv_S1_multiplicity",
                    "assuranceForge.gsn.multiplicity",
                    "many"
                )
            ),
        );
    assert!(
        !moved.contains("tv_G2_multiplicity") && moved.contains("tv_S1_multiplicity"),
        "setup"
    );
    strict(moved.as_bytes())
}

#[test]
fn a_solid_ball_on_a_strategy_makes_an_inference_per_instance() {
    let pattern = ball_on_the_strategy();
    let form = pattern_form(&pattern, "en").expect("a form");
    let solid = form
        .balls
        .iter()
        .find(|ball| ball.kind == MultiplicityKind::Many)
        .expect("a solid ball");
    assert_eq!(solid.element, "S1");
    let columns: Vec<String> = solid.parameters.iter().map(|p| p.token.clone()).collect();
    let once: Vec<String> = form.parameters.iter().map(|p| p.token.clone()).collect();
    let row = |command: &str| -> Vec<(String, String)> {
        columns
            .iter()
            .map(|token| {
                let value = if token == "{command}" {
                    command
                } else {
                    "the command table"
                };
                (token.clone(), value.to_owned())
            })
            .collect()
    };
    let values: Vec<(String, String)> = once
        .iter()
        .map(|token| (token.clone(), "the command table".to_owned()))
        .collect();
    let balls = [
        assumption(false),
        BallAnswer::Many {
            element: "S1".to_owned(),
            within: Vec::new(),
            instances: vec![row("open_case"), row("save_case")],
        },
    ];
    let (mut document, goal) = case();
    used(
        &mut document,
        &request(&pattern, Some(&goal), &values, &balls),
    )
    .expect("built");
    let shown = view(&round_trip(&document), "en");
    let strategies: Vec<&str> = shown
        .nodes
        .iter()
        .filter(|node| node.kind == NodeKind::Strategy)
        .map(|node| node.id.as_str())
        .collect();
    assert_eq!(strategies.len(), 2);
    for strategy in &strategies {
        // Each Strategy is under G1 and over its own command's Goal.
        assert!(
            shown
                .edges
                .iter()
                .any(|edge| edge.from == goal && edge.to == *strategy)
        );
        let below: Vec<&str> = shown
            .edges
            .iter()
            .filter(|edge| edge.from == *strategy && edge.kind == EdgeKind::SupportedBy)
            .map(|edge| edge.to.as_str())
            .collect();
        assert_eq!(below.len(), 1, "{below:?}");
    }
    let firsts: Vec<&str> = shown
        .edges
        .iter()
        .filter(|edge| {
            strategies.contains(&edge.from.as_str()) && edge.kind == EdgeKind::SupportedBy
        })
        .map(|edge| edge.to.as_str())
        .collect();
    assert_ne!(firsts[0], firsts[1]);
    // Every node but G1 is under another.
    for node in shown.nodes.iter().filter(|node| node.id != goal) {
        assert!(
            shown.edges.iter().any(|edge| edge.to == node.id),
            "{} placed nowhere",
            node.id
        );
    }
}

#[test]
fn a_use_is_refused_where_an_add_under_the_goal_is() {
    let pattern = sample("pattern-use.sacm.xmi");
    let values = values();
    let balls = [assumption(true), commands(&["open_case"])];
    // A Goal to be supported by contract is not decomposed (W70).
    let (mut document, goal) = case();
    let shown = view(&document, "en");
    af_gsn::commands::set_supported_by_contract(&mut document, &shown, &goal, true)
        .expect("marked");
    let before = document.clone();
    assert_eq!(
        refusal(used(
            &mut document,
            &request(&pattern, Some(&goal), &values, &balls)
        )),
        Refusal::ContractGoalSupported
    );
    assert_eq!(document, before);

    // From the canvas, the package shown being the copy's: read only.
    let (mut document, goal) = case();
    let first = used(
        &mut document,
        &request(&pattern, Some(&goal), &values, &balls),
    )
    .expect("built");
    let module = document
        .elements()
        .find(|element| {
            element.kind() == SacmKind::ArgumentPackage
                && pattern_package_id(&document, element.id().as_str()).as_deref()
                    == Some(first.copy.as_str())
        })
        .map(|element| element.id().as_str().to_owned())
        .expect("the copy's module");
    let mut shown_copy = request(&pattern, None, &values, &balls);
    shown_copy.package = Some(&module);
    let before = document.clone();
    assert_eq!(
        refusal(used(&mut document, &shown_copy)).code(),
        "AF-EDIT-103"
    );
    assert_eq!(document, before);
    let shown = view(&document, "en");
    assert!(matches!(
        af_gsn::commands::add_in(
            &mut document,
            &shown,
            Target::Canvas,
            ElementKind::Goal,
            Some(&module)
        ),
        Err(AddError::Refused(Refusal::InPatternPackage))
    ));
}

/// The fixture's text, changed by `edit`, read strictly. `edit` must change
/// it.
fn variant(edit: impl Fn(&str) -> String) -> Document {
    let path = format!(
        "{}/../../testdata/sacm/pattern-use.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    let text = std::fs::read_to_string(&path).expect("the fixture");
    let changed = edit(&text);
    assert_ne!(changed, text, "setup: the variant changes the fixture");
    strict(changed.as_bytes())
}

/// A line of the pattern, added before the argument package closes.
fn with_line(text: &str, line: &str) -> String {
    text.replace(
        "  </argumentPackage>",
        &format!("    {line}\n  </argumentPackage>"),
    )
}

#[test]
fn a_ball_the_view_does_not_draw_is_refused_rather_than_dropped() {
    // AF-VIEW-016: a multiplicity tag whose value is no ball.
    let unknown = variant(|text| {
        text.replace(
            r#"<value content="optional" />"#,
            r#"<value content="sometimes" />"#,
        )
    });
    // AF-VIEW-018: a label tag on an element with no ball.
    let label = variant(|text| {
        text.replace(
            r#"<name content="ArgumentsChecked" />"#,
            r#"<name content="ArgumentsChecked" /><implementationConstraint xmi:id="ic_G3_label"><content><value lang="en" content="one per argument" /></content></implementationConstraint><taggedValue xmi:id="tv_G3_label"><key><value content="assuranceForge.gsn.multiplicity.label" /></key><content><value content="ic_G3_label" /></content></taggedValue>"#,
        )
    });
    for pattern in [unknown, label] {
        assert_eq!(
            pattern_form(&pattern, "en")
                .map(|_| ())
                .map_err(|refusal| refusal.code()),
            Err("AF-EDIT-100")
        );
        let (mut document, goal) = case();
        let before = document.clone();
        let values = values();
        let balls = [commands(&["open_case"])];
        assert_eq!(
            refusal(used(
                &mut document,
                &request(&pattern, Some(&goal), &values, &balls)
            ))
            .code(),
            "AF-EDIT-100"
        );
        assert_eq!(document, before);
    }
}

#[test]
fn a_use_on_a_goal_that_is_already_an_instance_does_not_overwrite_its_link() {
    let pattern = sample("pattern-use.sacm.xmi");
    let (mut document, goal) = case();
    let values = values();
    let balls = [assumption(true), commands(&["open_case"])];
    used(
        &mut document,
        &request(&pattern, Some(&goal), &values, &balls),
    )
    .expect("built");
    // The instance of G4, uninstantiated in the pattern: a Goal with no
    // support below it, linked to the copy's G4.
    let shown = view(&document, "en");
    let instance = node(
        &shown,
        "open_case reads and writes files only in the folder of the opened case.",
    )
    .id
    .clone();
    let link = |document: &Document| {
        document
            .get(&instance)
            .map(|goal| {
                goal.references(sacm::model::ReferenceEnd::AbstractForm)
                    .to_vec()
            })
            .unwrap_or_default()
    };
    let linked = link(&document);
    assert_eq!(linked.len(), 1);

    // A pattern whose top is uninstantiated would link it again: refused.
    let abstract_top = variant(|text| {
        text.replace(r#"xmi:id="G1">"#, r#"xmi:id="G1" isAbstract="true">"#)
            .replace(r#"<value content="1.1" />"#, r#"<value content="1.2" />"#)
    });
    let before = document.clone();
    assert_eq!(
        refusal(used(
            &mut document,
            &request(&abstract_top, Some(&instance), &values, &balls)
        ))
        .code(),
        "AF-EDIT-105"
    );
    assert_eq!(document, before);

    // One whose top is concrete links nothing: the use is made, and the
    // Goal keeps its link.
    used(
        &mut document,
        &request(&pattern, Some(&instance), &values, &balls),
    )
    .expect("built");
    assert_eq!(link(&document), linked);
    round_trip(&document);
}

#[test]
fn no_instance_repeats_a_gid_of_the_pattern_or_of_what_its_nodes_hold() {
    let pattern = variant(|text| {
        text.replace(
            r#"<description xmi:id="d_G2">"#,
            r#"<description xmi:id="d_G2" gid="urn:pattern:d_G2">"#,
        )
        .replace(
            r#"<taggedValue xmi:id="tv_G2_participant">"#,
            r#"<taggedValue xmi:id="tv_G2_participant" gid="urn:pattern:tv_G2_participant">"#,
        )
        .replace(
            r#"xmi:id="G3" isAbstract="true">"#,
            r#"xmi:id="G3" isAbstract="true" gid="urn:pattern:G3">"#,
        )
    });
    let (mut document, goal) = case();
    let values = values();
    let balls = [assumption(true), commands(&["open_case", "save_case"])];
    used(
        &mut document,
        &request(&pattern, Some(&goal), &values, &balls),
    )
    .expect("built");
    let gids: Vec<&str> = document
        .elements()
        .filter_map(|element| element.gid())
        .collect();
    // The copy keeps each, as the pattern has it; no instance has one.
    for gid in ["urn:pattern:d_G2", "urn:pattern:G3"] {
        assert_eq!(gids.iter().filter(|each| **each == gid).count(), 1, "{gid}");
    }
    let mut unique = gids.clone();
    unique.sort_unstable();
    unique.dedup();
    assert_eq!(unique.len(), gids.len(), "{gids:?}");
    round_trip(&document);
}

#[test]
fn a_node_whose_description_holds_an_expression_is_not_built() {
    let pattern = variant(|text| {
        text.replace(
            r#"<value lang="en" content="{command} refuses an argument outside what it accepts." />"#,
            r#"<value xmi:type="sacm:ExpressionLangString" lang="en" content="{command} refuses an argument outside what it accepts." expression="term_command" />"#,
        )
    });
    assert_eq!(
        pattern_form(&pattern, "en")
            .map(|_| ())
            .map_err(|refusal| refusal.code()),
        Err("AF-EDIT-100")
    );
}

#[test]
fn a_node_in_a_balls_branch_with_a_parent_outside_it_is_not_built() {
    // Solid: C2, in G2's branch, is also a context of S1.
    let solid = variant(|text| {
        with_line(
            text,
            r#"<argumentElement xmi:type="sacm:AssertedContext" xmi:id="X3" source="C2" target="S1"><name content="X3" /></argumentElement>"#,
        )
    });
    // Hollow: the hollow ball on S1, whose context C1 is also G1's.
    let hollow = variant(|text| {
        let moved = text.replace(
            r#"<name content="OverCommands" />"#,
            r#"<name content="OverCommands" /><taggedValue xmi:id="tv_S1_multiplicity"><key><value content="assuranceForge.gsn.multiplicity" /></key><content><value content="optional" /></content></taggedValue>"#,
        );
        with_line(
            &moved,
            r#"<argumentElement xmi:type="sacm:AssertedContext" xmi:id="X3" source="C1" target="G1"><name content="X3" /></argumentElement>"#,
        )
    });
    for pattern in [solid, hollow] {
        assert!(
            view(&pattern, "en").findings.is_empty(),
            "setup: the view draws every ball"
        );
        assert_eq!(
            pattern_form(&pattern, "en")
                .map(|_| ())
                .map_err(|refusal| refusal.code()),
            Err("AF-EDIT-100")
        );
    }
}

#[test]
fn a_term_of_the_copy_is_not_added_as_a_context_in_the_case() {
    let pattern = sample("pattern-use.sacm.xmi");
    let (mut document, goal) = case();
    let values = values();
    let balls = [assumption(true), commands(&["open_case"])];
    let made = used(
        &mut document,
        &request(&pattern, Some(&goal), &values, &balls),
    )
    .expect("built");
    let term = document
        .elements()
        .find(|element| {
            element.kind() == SacmKind::Term
                && pattern_package_id(&document, element.id().as_str()).as_deref()
                    == Some(made.copy.as_str())
        })
        .map(|term| term.id().as_str().to_owned())
        .expect("the copy's term");
    let shown = view(&document, "en");
    let before = document.clone();
    assert_eq!(
        refusal_of(af_gsn::commands::add_term_context(
            &mut document,
            &shown,
            &goal,
            &term
        )),
        "AF-EDIT-103"
    );
    assert_eq!(document, before);
}

fn refusal_of<T: std::fmt::Debug>(result: Result<T, AddError>) -> &'static str {
    match result {
        Err(AddError::Refused(refusal)) => refusal.code(),
        other => panic!("not refused: {other:?}"),
    }
}

/// The 99-command pattern with G2's ball hollow, not solid: C2, Sn1 and
/// G4's balls are then inside a hollow ball, which T4 already built.
fn g2_hollow() -> Document {
    let path = format!(
        "{}/../../testdata/sacm/pattern-file.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    let text = std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("setup: {error}"));
    let many = r#"<taggedValue xmi:id="tv_G2_multiplicity"><key><value content="assuranceForge.gsn.multiplicity" /></key><content><value content="many" /></content></taggedValue>"#;
    assert!(text.contains(many), "setup");
    let label = r#"<taggedValue xmi:id="tv_G2_label"><key><value content="assuranceForge.gsn.multiplicity.label" /></key><content><value content="ic_G2_label" /></content></taggedValue>"#;
    assert!(text.contains(label), "setup");
    strict(
        text.replace(many, &many.replace(r#""many""#, r#""optional""#))
            .replace(label, "")
            .as_bytes(),
    )
}

#[test]
fn balls_inside_a_hollow_ball_are_asked_only_where_it_is_included() {
    let pattern = g2_hollow();
    let form = pattern_form(&pattern, "en").expect("a form");
    let within: Vec<(&str, Option<&str>)> = form
        .balls
        .iter()
        .map(|ball| (ball.element.as_str(), ball.within.as_deref()))
        .collect();
    assert_eq!(
        within,
        [
            ("G2", None),
            ("C2", Some("G2")),
            ("Sn1", Some("G2")),
            ("G4", Some("G2"))
        ]
    );
    let values = vec![("{command}".to_owned(), "open_case".to_owned())];
    let g2 = |included: bool| BallAnswer::Optional {
        element: "G2".to_owned(),
        within: Vec::new(),
        included,
    };
    let inner = [
        BallAnswer::Many {
            element: "C2".to_owned(),
            within: Vec::new(),
            instances: vec![Vec::new(); 2],
        },
        BallAnswer::Many {
            element: "Sn1".to_owned(),
            within: Vec::new(),
            instances: vec![Vec::new()],
        },
        BallAnswer::Optional {
            element: "G4".to_owned(),
            within: Vec::new(),
            included: true,
        },
    ];
    let nodes = |balls: &[BallAnswer]| -> Result<usize, Refusal> {
        let (mut document, goal) = case();
        let before = document.clone();
        match used(
            &mut document,
            &request(&pattern, Some(&goal), &values, balls),
        ) {
            Ok(_) => Ok(view(&round_trip(&document), "en").nodes.len()),
            Err(AddError::Refused(refusal)) => {
                assert_eq!(document, before);
                Err(refusal)
            }
            Err(other) => panic!("{other:?}"),
        }
    };
    // Included: the balls inside are asked, and built.
    let mut included = vec![g2(true)];
    included.extend(inner.iter().cloned());
    // G1, S1, C1, G2, 2 × C2, G3, G4, Sn1.
    assert_eq!(nodes(&included), Ok(9));
    assert_eq!(nodes(&[g2(true)]), Err(Refusal::PatternAnswers));
    // Left out: nothing inside is asked, and nothing below G1 is built (S1
    // has no Goal under it).
    assert_eq!(nodes(&[g2(false)]), Ok(1));
    // A use recorded by T4 answered every ball once: taken, and nothing is
    // built from what is left out.
    let mut recorded = vec![g2(false)];
    recorded.extend(inner.iter().cloned());
    assert_eq!(nodes(&recorded), Ok(1));
    // Answered twice there, or not as its ball is, is refused all the same.
    let mut twice = recorded.clone();
    twice.push(inner[0].clone());
    assert_eq!(nodes(&twice), Err(Refusal::PatternAnswers));
    let mut wrong = vec![g2(false)];
    wrong.push(BallAnswer::Optional {
        element: "C2".to_owned(),
        within: Vec::new(),
        included: true,
    });
    assert_eq!(nodes(&wrong), Err(Refusal::PatternAnswers));
}

/// A copy in a case is taken out as the pattern it is (T8; TP15): with the
/// copy's own ids, which a use by the copy names, and the same form.
#[test]
fn a_copy_is_taken_out_as_the_pattern_it_is() {
    let pattern = sample("pattern-use.sacm.xmi");
    let (mut document, goal) = case();
    let values = values();
    let balls = [assumption(false), commands(&["open_case"])];
    let first = used(
        &mut document,
        &request(&pattern, Some(&goal), &values, &balls),
    )
    .expect("built");
    let copy = first.copy.clone();
    let taken = af_gsn::pattern::copy_as_pattern(&document, &copy).expect("taken out");
    assert!(is_pattern(&taken));
    assert_eq!(taken.roots().count(), 1);
    assert_eq!(
        taken
            .roots()
            .next()
            .map(|root| root.id().as_str().to_owned()),
        Some(copy.clone())
    );
    let read = af_gsn::pattern::pattern(&taken, "en").expect("a pattern file");
    assert_eq!(
        read.identifier.as_deref(),
        Some("argument-over-each-command")
    );
    let form = pattern_form(&taken, "en").expect("its form");
    let from_file = pattern_form(&pattern, "en").expect("the file's form");
    assert_eq!(form.parameters, from_file.parameters);
    assert_eq!(form.balls.len(), from_file.balls.len());
    // The case is as it was; a case's own package and an unknown id are no
    // copy.
    assert_eq!(pattern_packages(&document).len(), 1);
    let root = document
        .roots()
        .next()
        .map(|root| root.id().as_str().to_owned());
    assert!(af_gsn::pattern::copy_as_pattern(&document, &root.unwrap_or_default()).is_none());
    assert!(af_gsn::pattern::copy_as_pattern(&document, "no-such-copy").is_none());
}

/// The element of the pattern copy `copy` whose name is `name`.
fn in_copy(document: &Document, copy: &str, name: &str) -> String {
    document
        .elements()
        .filter(|element| {
            pattern_package_id(document, element.id().as_str()).as_deref() == Some(copy)
        })
        .find(|element| element.name().and_then(|name| name.content()) == Some(name))
        .map(|element| element.id().as_str().to_owned())
        .unwrap_or_else(|| panic!("the copy has no {name}"))
}

#[test]
fn a_use_gives_no_copied_element_an_id_the_case_reserves() {
    // #1136: the case reserves the ids a review names (#1094), held by no
    // element now. A copy keeps an id free in the case, so the pattern's
    // copy and an instance would take one; neither does, and what names an
    // element in the copy names its new id.
    let pattern = sample("pattern-use.sacm.xmi");
    let (mut document, goal) = case();
    let reserved = ["G3", "A1", "ic_G2_label"];
    document.reserve_ids(reserved);
    let values = values();
    let balls = [assumption(true), commands(&["open_case", "save_case"])];
    let made = used(
        &mut document,
        &request(&pattern, Some(&goal), &values, &balls),
    )
    .expect("built");
    let document = round_trip(&document);
    for id in reserved {
        assert!(document.get(id).is_none(), "{id} was given");
    }
    // The copy's lines name its G3 by the id it was given.
    let g3 = in_copy(&document, &made.copy, "ArgumentsChecked");
    let i2 = document
        .get(&in_copy(&document, &made.copy, "I2"))
        .expect("I2");
    let sources: Vec<&str> = i2.sources().iter().map(|id| id.as_str()).collect();
    assert!(sources.contains(&g3.as_str()), "{sources:?}");
    let e1 = document
        .get(&in_copy(&document, &made.copy, "E1"))
        .expect("E1");
    assert_eq!(e1.target().map(|id| id.as_str()), Some(g3.as_str()));
    // Its label tag names its constraint by the id that was given.
    let label = document
        .elements()
        .filter(|element| {
            pattern_package_id(&document, element.id().as_str()).as_deref()
                == Some(made.copy.as_str())
        })
        .find_map(|element| {
            (element
                .key()
                .and_then(|key| key.values().first())
                .and_then(|value| value.content())
                == Some("assuranceForge.gsn.multiplicity.label"))
            .then(|| {
                element
                    .content()
                    .and_then(|content| content.values().first())
                    .and_then(|value| value.content())
                    .map(str::to_owned)
            })
            .flatten()
        })
        .expect("the copy's label tag");
    assert_eq!(
        document.get(&label).map(|element| element.kind()),
        Some(SacmKind::ImplementationConstraint)
    );
    // The instances are built as without the reservation.
    let shown = view(&document, "en");
    for command in ["open_case", "save_case"] {
        node(
            &shown,
            &format!("{command} refuses an argument outside what it accepts."),
        );
    }
    node(
        &shown,
        "The interface reaches the shell by no other way than its commands.",
    );
}

#[test]
fn a_use_whose_kept_content_names_a_reserved_id_is_refused() {
    // #1136: content the pattern holds and Assurance Forge does not read is
    // copied as it is. Naming G3, which the case reserves and the copy
    // gives another id, it would name nothing: the use is refused, and the
    // case is as it was. Not reserved, G3 keeps its id and the use is made.
    let path = format!(
        "{}/../../testdata/sacm/pattern-use.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    let text = std::fs::read_to_string(&path).expect("the fixture");
    let text = text.replace(
        r#"<name content="ShellChecksCommands" />"#,
        r#"<name content="ShellChecksCommands" /><trace:link xmlns:trace="urn:example:trace" target="G3" />"#,
    );
    // Read as a pattern file is read for a use: strictly, the content kept
    // with a diagnostic.
    let pattern = xmi::read(
        text.as_bytes(),
        &ReadOptions::default().with_mode(Mode::Strict),
    )
    .expect("read")
    .into_document();
    assert!(
        pattern
            .get("G1")
            .is_some_and(sacm::model::SacmElement::has_preserved_content),
        "setup: G1 keeps content naming G3"
    );
    let values = values();
    let balls = [assumption(true), commands(&["open_case"])];
    let (mut free, goal) = case();
    used(&mut free, &request(&pattern, Some(&goal), &values, &balls)).expect("built");
    assert!(free.get("G3").is_some(), "setup: the copy keeps G3");

    let (mut document, goal) = case();
    document.reserve_ids(["G3"]);
    let before = document.clone();
    let refused = used(
        &mut document,
        &request(&pattern, Some(&goal), &values, &balls),
    );
    assert_eq!(refusal(refused), Refusal::PatternNotBuilt);
    assert_eq!(document, before);
}

#[test]
fn a_pattern_with_an_interface_is_refused() {
    // #1327: an interface, and a citation in it publishing G1, raise no view
    // code, being drawn as the public decorator (R15, R26); a use, which
    // builds no interface (T4), would drop that mark, so it is refused as
    // before, and the case is as it was.
    let path = format!(
        "{}/../../testdata/sacm/pattern-use.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    let text = std::fs::read_to_string(&path).expect("the fixture");
    let text = text.replacen(
        "  </argumentPackage>",
        r#"    <argumentElement xmi:type="sacm:ArgumentPackageInterface" xmi:id="api_pattern" implements="argpkg_pattern"><name content="" /><argumentElement xmi:type="sacm:Claim" xmi:id="api_G1" isCitation="true" citedElement="G1" assertionDeclaration="asCited"><name content="" /></argumentElement></argumentElement>
  </argumentPackage>"#,
        1,
    );
    let pattern = xmi::read(
        text.as_bytes(),
        &ReadOptions::default().with_mode(Mode::Strict),
    )
    .expect("read")
    .into_document();
    let shown = af_gsn::view::view(&pattern, "en");
    assert!(
        shown.unplaced.is_empty()
            && shown
                .nodes
                .iter()
                .any(|node| node.id == "G1" && node.public),
        "setup: G1 public, and nothing unplaced: {:?}",
        shown.unplaced
    );
    let (mut document, goal) = case();
    let before = document.clone();
    let refused = used(
        &mut document,
        &request(
            &pattern,
            Some(&goal),
            &values(),
            &[assumption(true), commands(&["open_case"])],
        ),
    );
    assert_eq!(refusal(refused), Refusal::PatternNotBuilt);
    assert_eq!(document, before);
}

/// A text in each language of `values`, an empty tag for none.
fn text_in(values: &[(&str, &str)]) -> MultiLangString {
    values
        .iter()
        .map(|(lang, text)| match *lang {
            "" => LangString::new(*text),
            lang => LangString::new(*text).with_lang(lang),
        })
        .collect()
}

/// [`case`] with its Goal's statement in each language of `values`.
fn case_in(values: &[(&str, &str)]) -> (Document, String) {
    let (mut document, goal) = case();
    edit::apply(
        &mut document,
        CreateDescription::new(goal.as_str(), text_in(values)),
    )
    .expect("setup");
    (document, goal)
}

/// `pattern` used on the Goal `goal` of `document` for one command, in the
/// interface language `interface`, and what was written read back.
fn used_in(
    document: &mut Document,
    goal: &str,
    pattern: &Document,
    take_statement: bool,
    interface: &str,
) -> (Document, af_gsn::commands::Used) {
    let values = values();
    let balls = [assumption(true), commands(&["open_case"])];
    let request = PatternUse {
        take_statement,
        language: interface,
        ..request(pattern, Some(goal), &values, &balls)
    };
    let shown = view(document, interface);
    let made = use_pattern(document, &shown, &request, interface).expect("built");
    (round_trip(document), made)
}

/// The values of the statement of the case's own node whose name is
/// `name`: the tag, empty for none, and the text.
fn statement(document: &Document, name: &str) -> Vec<(String, String)> {
    let node = document
        .elements()
        .find(|element| {
            element.name().and_then(LangString::content) == Some(name)
                && pattern_package_id(document, element.id().as_str()).is_none()
        })
        .unwrap_or_else(|| panic!("no node {name}"));
    let description = node.descriptions().next().expect("a statement");
    description
        .content()
        .expect("a text")
        .values()
        .iter()
        .map(|value| {
            (
                value.lang().unwrap_or_default().to_owned(),
                value.content().unwrap_or_default().to_owned(),
            )
        })
        .collect()
}

fn pairs(values: &[(&str, &str)]) -> Vec<(String, String)> {
    values
        .iter()
        .map(|(lang, text)| ((*lang).to_owned(), (*text).to_owned()))
        .collect()
}

/// #1222, W81: a use writes the nodes it builds, and the statement the
/// Goal takes, in the case's own two languages alone: English here. The
/// pattern's copy keeps every language, so a later use in a case that has
/// gained Japanese finds it there.
#[test]
fn issue_1222_a_use_in_an_english_case_builds_english_alone() {
    let pattern = sample("pattern-use.sacm.xmi");
    let (mut document, goal) = case_in(&[("en", "The shell is safe")]);
    let (read, made) = used_in(&mut document, &goal, &pattern, true, "en");
    assert_eq!(own_languages(&read), ["en"]);
    assert_eq!(languages(&read), ["en", "ja"]);
    assert_eq!(
        statement(&read, "CommandList"),
        pairs(&[("en", "The commands the shell's command table lists.")])
    );
    assert_eq!(
        statement(&read, "CommandChecked"),
        pairs(&[(
            "en",
            "open_case checks its arguments and acts only on the open case."
        )])
    );
    // The Strategy's, with no token in it, and the Goal's own.
    assert_eq!(
        statement(&read, "OverCommands"),
        pairs(&[("en", "Argument over each command of the desktop shell.")])
    );
    let taken = read.get(&goal).and_then(|goal| goal.descriptions().next());
    let tags: Vec<Option<&str>> = taken
        .and_then(|taken| taken.content())
        .expect("a statement")
        .values()
        .iter()
        .map(LangString::lang)
        .collect();
    assert_eq!(tags, [Some("en")]);
    // The copy is the pattern's, whole: the same use takes it again, and
    // builds Japanese once the case is written in it.
    let copy = af_gsn::pattern::copy_as_pattern(&read, &made.copy).expect("the copy");
    assert_eq!(
        af_gsn::commands::content_key(&copy),
        af_gsn::commands::content_key(&pattern)
    );
    let mut later = read.clone();
    let second = edit::apply(
        &mut later,
        CreateClaim::new(
            read.get(&goal)
                .and_then(|goal| goal.parent())
                .expect("a package")
                .id()
                .as_str(),
            LangString::new("安全").with_lang("ja"),
        ),
    )
    .expect("setup")
    .created_ids()[0]
        .as_str()
        .to_owned();
    let before = own_languages(&later);
    assert_eq!(before, ["en", "ja"], "setup");
    let (_, again) = used_in(&mut later, &second, &copy, true, "en");
    assert!(!again.copied);
    let japanese = later.elements().filter(|element| {
        element.abstract_form().is_some()
            && element
                .descriptions()
                .filter_map(sacm::model::SacmElement::content)
                .any(|text| text.values().iter().any(|value| value.lang() == Some("ja")))
    });
    // A1, C1, G2, C2, G3, G4 and Sn1 of the second use.
    assert_eq!(japanese.count(), 7);
}

/// #1222: a case in English and Japanese gets both, its tokens filled in
/// each; so does an English case in the Japanese interface, whose second
/// language is then Japanese (LG4).
#[test]
fn issue_1222_a_use_builds_the_cases_second_language_too() {
    let pattern = sample("pattern-use.sacm.xmi");
    let both = pairs(&[
        ("en", "The threat model's entry for open_case."),
        ("ja", "open_case の脅威モデルの項目。"),
    ]);
    let (mut document, goal) = case_in(&[("en", "The shell is safe"), ("ja", "シェルは安全")]);
    let (read, _) = used_in(&mut document, &goal, &pattern, false, "en");
    assert_eq!(statement(&read, "ThreatEntry"), both);
    let (mut document, goal) = case_in(&[("en", "The shell is safe")]);
    let (read, _) = used_in(&mut document, &goal, &pattern, false, "ja");
    assert_eq!(statement(&read, "ThreatEntry"), both);
    // A case that has a second language of its own gets no other, whatever
    // the interface's.
    let (mut document, goal) = case_in(&[("en", "The shell is safe"), ("de", "Sicher")]);
    let (read, _) = used_in(&mut document, &goal, &pattern, false, "ja");
    assert_eq!(statement(&read, "ThreatEntry"), both[..1]);
    assert_eq!(own_languages(&read), ["en", "de"]);
}

/// #1222: a case whose one Japanese text is the statement the Goal takes
/// the pattern's in place of was in Japanese before the use, and its nodes
/// are built in English and Japanese.
#[test]
fn issue_1222_the_languages_are_those_before_the_use() {
    let pattern = sample("pattern-use.sacm.xmi");
    let (mut document, goal) = case_in(&[("ja", "シェルは安全")]);
    let (read, _) = used_in(&mut document, &goal, &pattern, true, "en");
    assert_eq!(own_languages(&read), ["en", "ja"]);
    let tags: Vec<String> = statement(&read, "ThreatEntry")
        .into_iter()
        .map(|(tag, _)| tag)
        .collect();
    assert_eq!(tags, ["en", "ja"]);
}

/// #1222: a text of the pattern that holds neither language is built as it
/// is, its tokens replaced, so no text is lost; a value with no language is
/// kept, tagged English as it is read (#1307); a name holds one value (SACM
/// 2.3 §8.6) and is kept in whatever language it is. A tag of another
/// tool's on a node is a text as any other.
#[test]
fn issue_1222_no_text_is_emptied_and_no_untagged_value_is_lost() {
    let built = |change: &dyn Fn(&mut Document)| {
        let mut pattern = sample("pattern-use.sacm.xmi");
        change(&mut pattern);
        let (mut document, goal) = case_in(&[("en", "The shell is safe")]);
        used_in(&mut document, &goal, &round_trip(&pattern), false, "en").0
    };
    let content = |pattern: &mut Document, id: &str, values: &[(&str, &str)]| {
        edit::apply(pattern, SetContent::new(id, text_in(values))).expect("setup");
    };
    let read = built(&|pattern| {
        content(pattern, "d_C2", &[("ja", "{command} の項目")]);
        content(
            pattern,
            "d_G3",
            &[("ja", "{command} 拒否"), ("", "{command} refuses")],
        );
        let more = text_in(&[("ja", "出典"), ("en", "Source")]);
        edit::apply(
            pattern,
            CreateTaggedValue::new("G4", text_in(&[("", "other.tool")]), more),
        )
        .expect("setup");
    });
    assert_eq!(
        statement(&read, "ThreatEntry"),
        pairs(&[("ja", "open_case の項目")])
    );
    assert_eq!(
        statement(&read, "ArgumentsChecked"),
        pairs(&[("en", "open_case refuses")])
    );
    // Japanese is the case's second language by C2's text alone.
    let in_japanese: Vec<&str> = read
        .elements()
        .filter(|element| {
            pattern_package_id(&read, element.id().as_str()).is_none()
                && element
                    .content()
                    .is_some_and(|text| text.values().iter().any(|v| v.lang() == Some("ja")))
        })
        .filter_map(|element| element.parent()?.name()?.content())
        .collect();
    assert_eq!(in_japanese, ["ThreatEntry"]);

    // A name alone, kept, makes its language the case's second.
    let read = built(&|pattern| {
        let name = LangString::new("脅威").with_lang("ja");
        edit::apply(pattern, SetName::new("C2", name)).expect("setup");
    });
    assert_eq!(
        statement(&read, "脅威"),
        pairs(&[("en", "The threat model's entry for open_case.")])
    );
    assert_eq!(own_languages(&read), ["en", "ja"]);
}

/// #1307: a use builds the case's own new text (W81), and a text with no
/// language is read as English: it is built tagged so, and a case made in
/// the editor holds no text with no language after it but its packages'
/// names (AF-LANG-001). The pattern's copy keeps its texts as they are
/// (TP14).
#[test]
fn issue_1307_a_use_builds_its_texts_with_no_language_in_english() {
    let pattern = sample("pattern-use.sacm.xmi");
    let (mut document, goal) = case();
    let before = af_gsn::commands::untagged(&document, None);
    assert_eq!(before.texts, before.package_names, "setup: a new case");
    let values = values();
    let balls = [assumption(true), commands(&["open_case", "save_case"])];
    let made = used(
        &mut document,
        &request(&pattern, Some(&goal), &values, &balls),
    )
    .expect("built");
    let document = round_trip(&document);
    let after = af_gsn::commands::untagged(&document, None);
    assert_eq!(after.texts, after.package_names, "{after:?}");
    // The copy's texts are the pattern's, as it has them.
    let copy = document.get(made.copy.as_str()).expect("the copy");
    let untagged_in_copy = copy
        .name()
        .is_some_and(|name| name.lang().is_none_or(str::is_empty));
    assert!(untagged_in_copy, "the copy's name is kept with no language");

    // A tag of another tool's, a value and no text in a language, is built
    // as it is: only what Set language of untagged texts… would tag is.
    let mut pattern = sample("pattern-use.sacm.xmi");
    edit::apply(
        &mut pattern,
        CreateTaggedValue::new(
            "G4",
            MultiLangString::from(LangString::new("vendor.id")),
            MultiLangString::from(LangString::new("X-12")),
        ),
    )
    .expect("setup");
    let (mut document, goal) = case();
    used(
        &mut document,
        &request(&round_trip(&pattern), Some(&goal), &values, &balls),
    )
    .expect("built");
    let vendor: Vec<Option<String>> = document
        .elements()
        .filter(|element| pattern_package_id(&document, element.id().as_str()).is_none())
        .filter(|element| {
            element
                .key()
                .and_then(|key| key.values().first())
                .and_then(LangString::content)
                == Some("vendor.id")
        })
        .filter_map(|tag| {
            tag.content()?
                .values()
                .first()
                .map(|value| value.lang().map(str::to_owned))
        })
        .collect();
    assert!(!vendor.is_empty(), "setup: the tag is built");
    assert!(vendor.iter().all(Option::is_none), "{vendor:?}");
}

/// `pattern-use.sacm.xmi` with `held` put into its line `line`.
fn with_held(line: &str, held: &str) -> Document {
    let name = format!(r#"<name content="{line}" />"#);
    variant(|text| text.replace(&name, &format!("{name}{held}")))
}

fn described(id: &str, text: &str) -> String {
    format!(
        r#"<description xmi:id="{id}"><content><value lang="en" content="{text}" /></content></description>"#
    )
}

/// The descriptions of the case's own lines, a pattern's copy left out.
fn line_texts(document: &Document) -> Vec<String> {
    document
        .elements()
        .filter(|element| {
            matches!(
                element.kind(),
                SacmKind::AssertedInference | SacmKind::AssertedContext
            ) && pattern_package_id(document, element.id().as_str()).is_none()
        })
        .flat_map(|line| line.descriptions())
        .filter_map(|description| {
            Some(
                description
                    .content()?
                    .values()
                    .first()?
                    .content()?
                    .to_owned(),
            )
        })
        .collect()
}

/// #1770: a token only a line's description uses is asked: once for a line
/// above the ball, per instance for one inside its branch.
#[test]
fn issue_1770_a_token_only_a_lines_description_uses_is_asked() {
    let pattern = with_held("I1", &described("d_I1", "Complete by {basis}."));
    let form = pattern_form(&pattern, "en").expect("a form");
    let tokens = |parameters: &[af_gsn::commands::FormParameter]| -> Vec<String> {
        parameters.iter().map(|each| each.token.clone()).collect()
    };
    assert_eq!(tokens(&form.parameters), ["{list}", "{basis}"]);
    let (mut document, goal) = case();
    let mut given = values();
    given.push(("{basis}".to_owned(), "inspection".to_owned()));
    let balls = [assumption(false), commands(&["open_case", "save_case"])];
    used(
        &mut document,
        &request(&pattern, Some(&goal), &given, &balls),
    )
    .expect("built");
    assert_eq!(line_texts(&document), ["Complete by inspection."]);

    let pattern = with_held("X2", &described("d_X2", "Read on {day}."));
    let form = pattern_form(&pattern, "en").expect("a form");
    assert_eq!(tokens(&form.parameters), ["{list}"]);
    let ball = form.balls.iter().find(|ball| ball.element == "G2");
    assert_eq!(
        ball.map(|ball| tokens(&ball.parameters)),
        Some(vec!["{command}".to_owned(), "{day}".to_owned()])
    );
    // Each instance's line has its own row's value.
    let (mut document, goal) = case();
    let row = |command: &str, day: &str| {
        vec![
            ("{command}".to_owned(), command.to_owned()),
            ("{day}".to_owned(), day.to_owned()),
        ]
    };
    let balls = [
        assumption(false),
        BallAnswer::Many {
            element: "G2".to_owned(),
            within: Vec::new(),
            instances: vec![row("open_case", "Monday"), row("save_case", "Friday")],
        },
    ];
    let given = values();
    used(
        &mut document,
        &request(&pattern, Some(&goal), &given, &balls),
    )
    .expect("built");
    assert_eq!(
        line_texts(&document),
        ["Read on Monday.", "Read on Friday."]
    );
}

/// #1770: a column a ball's nodes use stays one, though a line above the
/// ball names it too; the token left in that line is said (AF-GSN-033).
#[test]
fn issue_1770_a_line_above_a_ball_takes_no_column_from_its_list() {
    let pattern = with_held("I1", &described("d_I1", "As {command} is one of {list}."));
    let form = pattern_form(&pattern, "en").expect("a form");
    assert_eq!(form.parameters.len(), 1);
    let ball = form.balls.iter().find(|ball| ball.element == "G2");
    assert_eq!(
        ball.map(|ball| ball.parameters[0].token.as_str()),
        Some("{command}")
    );
    let (mut document, goal) = case();
    let given = values();
    let balls = [assumption(false), commands(&["open_case", "save_case"])];
    used(
        &mut document,
        &request(&pattern, Some(&goal), &given, &balls),
    )
    .expect("built");
    assert_eq!(
        line_texts(&document),
        ["As {command} is one of the shell's command table."]
    );
    let shown = view(&document, "en");
    let left = af_gsn::parameters::check(&document, &shown);
    let line = document
        .elements()
        .find(|element| {
            element.kind() == SacmKind::AssertedInference
                && element.descriptions().next().is_some()
                && pattern_package_id(&document, element.id().as_str()).is_none()
        })
        .map(|line| line.id().as_str().to_owned())
        .expect("the line built");
    assert_eq!(left.len(), 1, "{left:?}");
    assert_eq!(
        left[0].rule,
        af_gsn::parameters::PatternRule::TokenInInstance
    );
    assert_eq!(left[0].elements, [line]);
    assert_eq!(left[0].argument, Some(("tokens", "{command}".to_owned())));
}

/// The case's own lines made of the pattern's `X2`, by what they go to.
fn context_lines(document: &Document) -> Vec<sacm::model::SacmElement<'_>> {
    document
        .elements()
        .filter(|element| {
            element.kind() == SacmKind::AssertedContext
                && pattern_package_id(document, element.id().as_str()).is_none()
                && element.target().is_some_and(|target| {
                    document.get(target).is_some_and(|goal| {
                        goal.name().and_then(LangString::content) == Some("CommandChecked")
                    })
                })
        })
        .collect()
}

/// #1770: a line is built with the notes and the tags it holds, as a node
/// is, for each instance: a defeat's record among them, so the defeat of a
/// line built is cleared as the pattern's is. A constraint stays with the
/// pattern, as a node's does: SACM has one on an abstract element only.
#[test]
fn issue_1770_a_line_is_built_with_its_notes_and_tags() {
    let held = r#"<implementationConstraint xmi:id="ic_X2"><content><value content="All of them." /></content></implementationConstraint><note xmi:id="n_X2" gid="note-gid"><content><value content="Agreed." /></content></note><taggedValue xmi:id="tv_X2"><key><value content="sacm.import.name" /></key><content><value content="Context 2" /></content></taggedValue><taggedValue xmi:id="tv_X2_declaration"><key><value content="assuranceForge.gsn.declaration" /></key><content><value content="assumed" /></content></taggedValue>"#;
    let pattern = variant(|text| {
        let open = r#"xmi:id="X2" source="C2" target="G2">"#;
        assert!(text.contains(open), "setup");
        text.replace(
            open,
            r#"xmi:id="X2" source="C2" target="G2" isAbstract="true" assertionDeclaration="defeated">"#,
        )
        .replace(
            r#"<name content="X2" />"#,
            &format!(r#"<name content="X2" />{held}"#),
        )
    });
    let (mut document, goal) = case();
    let (values, balls) = (
        values(),
        [assumption(false), commands(&["open_case", "save_case"])],
    );
    used(
        &mut document,
        &request(&pattern, Some(&goal), &values, &balls),
    )
    .expect("built");
    let mut document = round_trip(&document);
    let lines = context_lines(&document);
    assert_eq!(lines.len(), 2);
    let content = |held: sacm::model::SacmElement<'_>| {
        held.content()
            .and_then(|content| content.values().first()?.content().map(str::to_owned))
    };
    for line in &lines {
        let notes: Vec<_> = line
            .notes()
            .map(|note| (content(note), note.gid().is_some()))
            .collect();
        assert_eq!(notes, [(Some("Agreed.".to_owned()), false)]);
        let tags: Vec<_> = line.tagged_values().filter_map(content).collect();
        assert_eq!(tags, ["Context 2", "assumed"]);
        assert_eq!(line.implementation_constraints().count(), 0);
    }
    let ids: Vec<String> = lines
        .iter()
        .map(|line| line.id().as_str().to_owned())
        .collect();
    for id in ids {
        let shown = view(&document, "en");
        let edge = shown
            .edges
            .iter()
            .find(|edge| edge.relationship == id)
            .expect("drawn")
            .clone();
        set_defeated(
            &mut document,
            &shown,
            Challenged::Line {
                relationship: &edge.relationship,
                from: &edge.from,
                to: &edge.to,
            },
            false,
        )
        .expect("cleared");
        assert_eq!(
            document
                .get(&id)
                .and_then(|line| line.assertion_declaration()),
            Some(sacm::model::AssertionDeclaration::Assumed)
        );
    }
}

/// Refused with AF-EDIT-145 for the line `line`, the case as it was.
fn line_refused(pattern: &Document, line: &str) {
    assert_eq!(
        pattern_form(pattern, "en").map(|_| ()),
        Err(Refusal::PatternLine)
    );
    assert_eq!(unbuilt_line(pattern, "en").as_deref(), Some(line));
    let (mut document, goal) = case();
    let before = document.clone();
    let (values, balls) = (values(), [assumption(false), commands(&["open_case"])]);
    let result = used(
        &mut document,
        &request(pattern, Some(&goal), &values, &balls),
    );
    assert_eq!(refusal(result).code(), "AF-EDIT-145");
    assert_eq!(document, before);
}

/// #1770: a line's note, tag or description that names an element of the
/// pattern is refused, the line named: the case's lines would name the
/// pattern's.
#[test]
fn issue_1770_a_line_whose_note_names_an_element_is_refused_and_named() {
    let text = r#"<content><value xmi:type="sacm:ExpressionLangString" expression="term_list" /></content>"#;
    for held in [
        format!(r#"<note xmi:id="n_X2">{text}</note>"#),
        format!(
            r#"<taggedValue xmi:id="tv_X2"><key><value content="tool.source" /></key>{text}</taggedValue>"#
        ),
        format!(r#"<description xmi:id="d_X2">{text}</description>"#),
    ] {
        line_refused(&with_held("X2", &held), "X2");
    }
    assert_eq!(unbuilt_line(&sample("pattern-use.sacm.xmi"), "en"), None);
}

/// #1770: a token of a list that a line outside the ball's branch, and not
/// above the ball, names too is asked once, as two nodes placed so ask it.
#[test]
fn issue_1770_a_line_beside_a_ball_asks_its_token_once() {
    let pattern = with_held("X1", &described("d_X1", "Lists {command}."));
    let form = pattern_form(&pattern, "en").expect("a form");
    let asked: Vec<&str> = form
        .parameters
        .iter()
        .map(|each| each.token.as_str())
        .collect();
    assert_eq!(asked, ["{command}", "{list}"]);
    let ball = form.balls.iter().find(|ball| ball.element == "G2");
    assert_eq!(ball.map(|ball| ball.parameters.len()), Some(0));
    let (mut document, goal) = case();
    let mut given = values();
    given.push(("{command}".to_owned(), "open_case".to_owned()));
    let balls = [
        assumption(false),
        BallAnswer::Many {
            element: "G2".to_owned(),
            within: Vec::new(),
            instances: vec![Vec::new()],
        },
    ];
    used(
        &mut document,
        &request(&pattern, Some(&goal), &given, &balls),
    )
    .expect("built");
    assert_eq!(line_texts(&document), ["Lists open_case."]);
}

/// #1770: a line above a ball whose ends are no instance is refused, as
/// nothing would say the token of the list was left in it; so is one whose
/// token no parameter declares.
#[test]
fn issue_1770_a_token_of_a_list_left_unsaid_above_it_is_refused() {
    let text = described("d_I1", "As {command} is one of {list}.");
    let concrete = variant(|file| {
        let name = r#"<name content="I1" />"#;
        file.replace(name, &format!("{name}{text}"))
            .replace(r#"xmi:id="G2" isAbstract="true""#, r#"xmi:id="G2""#)
    });
    line_refused(&concrete, "I1");
    let mut undeclared = with_held("I1", &text);
    edit::apply(&mut undeclared, DeleteElement::new("term_command")).expect("setup");
    line_refused(&undeclared, "I1");
}

/// #1770: a token only lines use, one inside a ball and one above it, is
/// asked per instance as one a node uses is, in whatever order the file has
/// the lines; the line above keeps it, and it is said.
#[test]
fn issue_1770_a_token_only_lines_use_is_asked_for_each_instance() {
    let term = r#"<terminologyElement xmi:type="sacm:Term" xmi:id="term_day" value="{day}" isAbstract="true"><name content="{day}" /></terminologyElement>"#;
    let inner = described("d_X2", "Read on {day}.");
    let above = described("d_I1", "Reviewed on {day}.");
    let line = r#"    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="I1" source="G2" target="G1" reasoning="S1">
      <name content="I1" />
    </argumentElement>
"#;
    for last in [false, true] {
        let pattern = variant(|text| {
            let text = text.replace("\r\n", "\n");
            assert!(text.contains(line), "setup");
            let text = if last {
                let end = "  </argumentPackage>";
                text.replace(line, "").replace(end, &format!("{line}{end}"))
            } else {
                text
            };
            text.replace(
                "  </terminologyPackage>",
                &format!("{term}</terminologyPackage>"),
            )
            .replace(
                r#"<name content="X2" />"#,
                &format!(r#"<name content="X2" />{inner}"#),
            )
            .replace(
                r#"<name content="I1" />"#,
                &format!(r#"<name content="I1" />{above}"#),
            )
        });
        let row = |command: &str, day: &str| {
            vec![
                ("{command}".to_owned(), command.to_owned()),
                ("{day}".to_owned(), day.to_owned()),
            ]
        };
        let balls = [
            assumption(false),
            BallAnswer::Many {
                element: "G2".to_owned(),
                within: Vec::new(),
                instances: vec![row("open_case", "Monday"), row("save_case", "Friday")],
            },
        ];
        let (mut document, goal) = case();
        let given = values();
        used(
            &mut document,
            &request(&pattern, Some(&goal), &given, &balls),
        )
        .expect("built");
        let mut texts = line_texts(&document);
        texts.sort();
        assert_eq!(
            texts,
            ["Read on Friday.", "Read on Monday.", "Reviewed on {day}."]
        );
        let left = af_gsn::parameters::check(&document, &view(&document, "en"));
        assert_eq!(left.len(), 1, "{left:?}");
        assert_eq!(left[0].argument, Some(("tokens", "{day}".to_owned())));
    }
}

/// #1770: one premise that is an instance whatever is answered is enough
/// for the token left to be said; one that may be left out is not.
#[test]
fn issue_1770_a_premise_always_built_says_the_token_left() {
    let text = described("d_I1", "As {command} is one of {list}.");
    let premise = |more: &str| {
        format!(
            r#"<argumentElement xmi:type="sacm:Claim" xmi:id="G9"{more}</argumentElement>
    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="C1""#
        )
    };
    let pattern = |more: &str| {
        variant(|file| {
            file.replace(
                r#"source="G2" target="G1" reasoning="S1""#,
                r#"source="G2 G9" target="G1" reasoning="S1""#,
            )
            .replace(
                r#"<name content="I1" />"#,
                &format!(r#"<name content="I1" />{text}"#),
            )
            .replace(
                r#"<argumentElement xmi:type="sacm:ArtifactReference" xmi:id="C1""#,
                &premise(more),
            )
        })
    };
    assert!(pattern_form(&pattern(r#">"#), "en").is_ok());
    let optional = pattern(
        r#" isAbstract="true"><taggedValue xmi:id="tv_G9"><key><value content="assuranceForge.gsn.multiplicity" /></key><content><value content="optional" /></content></taggedValue>"#,
    );
    assert!(pattern_form(&optional, "en").is_ok(), "G2 is always built");
    // Only the premise that may be left out is an instance.
    let written = xmi::write(&optional, &WriteOptions::default()).expect("written");
    let g2 = written.find(r#"xmi:id="G2""#).expect("setup");
    let end = g2 + written[g2..].find('>').expect("setup");
    let concrete = format!(
        "{}{}{}",
        &written[..g2],
        written[g2..end].replace(r#" isAbstract="true""#, ""),
        &written[end..]
    );
    assert_ne!(concrete, written, "setup");
    line_refused(&strict(concrete.as_bytes()), "I1");
}

/// #1770: two patterns that differ only in their tree, in what the
/// expression of a name names, or in the element outside the file an
/// expression names, are two.
#[test]
fn issue_1770_a_copy_is_compared_with_its_tree_and_its_expressions() {
    let glossary = |held: &str| {
        variant(|text| {
            text.replace(
                "  </terminologyPackage>",
                &format!("    {held}\n  </terminologyPackage>"),
            )
        })
    };
    let nested = |inside: &str, after: &str| {
        glossary(&format!(
            r#"<terminologyElement xmi:type="sacm:TerminologyPackage" xmi:id="tp_more"><name content="More" />{inside}</terminologyElement>{after}"#
        ))
    };
    let term = r#"<terminologyElement xmi:type="sacm:Term" xmi:id="term_ODD" value="ODD"><name content="ODD" /></terminologyElement>"#;
    let named = |name: LangString| {
        let mut pattern = nested(term, "");
        edit::apply(&mut pattern, SetName::new("term_ODD", name)).expect("setup");
        pattern
    };
    let outside = |uri: &str| {
        let href = sacm::model::Href::new(uri).expect("setup");
        named(LangString::default().with_expression_href(href))
    };
    let pairs = [
        (nested(term, ""), nested("", term)),
        (
            named(LangString::default().with_expression("term_list")),
            named(LangString::default().with_expression("term_command")),
        ),
        (outside("terms.sacm#a"), outside("terms.sacm#b")),
    ];
    for (at, (one, other)) in pairs.iter().enumerate() {
        let key = af_gsn::commands::content_key;
        assert_ne!(key(one), key(other), "pair {at}");
        let (mut document, goal) = case();
        let (values, balls) = (values(), [assumption(false), commands(&["open_case"])]);
        used(&mut document, &request(one, Some(&goal), &values, &balls)).expect("built");
        // The same pattern again takes the copy; the other is refused.
        let again = used(&mut document, &request(one, None, &values, &balls)).expect("built");
        assert!(!again.copied, "pair {at}");
        assert_eq!(
            refusal(used(&mut document, &request(other, None, &values, &balls))),
            Refusal::PatternCopyDiffers,
            "pair {at}"
        );
    }
}
