//! Use pattern… from a file (pattern templates plan, T4: TP10 to TP14;
//! R35, W80 and W81 of `docs/standards/sacm-gsn-mapping.md`).
//!
//! A use copies the pattern into the case once, as an abstract package
//! below the case's root, and builds its instances under a Goal of the
//! case: each instance concrete, its tokens replaced, numbered after the
//! case's own identifiers, and linked to the copy by `abstractForm` when
//! the pattern's node is uninstantiated. A second use of the same pattern
//! takes the copy that is there. A ball under a solid ball's branch is
//! refused with AF-EDIT-099 until T7.

use af_gsn::ElementKind;
use af_gsn::commands::Target;
use af_gsn::commands::{
    AddError, BallAnswer, PatternUse, Refusal, add, new_case, pattern_form, use_pattern,
};
use af_gsn::pattern::is_pattern;
use af_gsn::view::{EdgeKind, MultiplicityKind, NodeKind, View, pattern_view, view};
use af_gsn::wellformed::check;
use af_terms::scope::{pattern_package_id, pattern_packages};
use sacm::edit::{self, CreateClaim, DeleteElement, SetContent};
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
        instances: names
            .iter()
            .map(|name| vec![("{command}".to_owned(), (*name).to_owned())])
            .collect(),
    }
}

fn assumption(included: bool) -> BallAnswer {
    BallAnswer::Optional {
        element: "A1".to_owned(),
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
        take_statement: true,
        language: "en",
    }
}

fn used(
    document: &mut Document,
    request: &PatternUse<'_>,
) -> Result<af_gsn::commands::Used, AddError> {
    let shown = view(document, "en");
    use_pattern(document, &shown, request)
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

#[test]
fn the_99_command_pattern_with_balls_under_a_solid_ball_waits_for_t7() {
    let pattern = sample("pattern-file.sacm.xmi");
    assert_eq!(
        pattern_form(&pattern, "en").err(),
        Some(Refusal::BallUnderBall)
    );
    let (mut document, goal) = case();
    let before = document.clone();
    let values: Vec<(String, String)> = Vec::new();
    let refused = refusal(used(
        &mut document,
        &request(&pattern, Some(&goal), &values, &[]),
    ));
    assert_eq!(refused, Refusal::BallUnderBall);
    assert_eq!(refused.code(), "AF-EDIT-099");
    assert_eq!(document, before);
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
