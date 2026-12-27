//! Instantiate… (pattern templates plan, T10; TP17; W90 of
//! `docs/standards/sacm-gsn-mapping.md`): a pattern drawn inside a case is
//! moved into a pattern package of the case and used there as Use pattern…
//! uses a copy, one batch. The fixture is the security case's 99-command
//! argument drawn as a pattern in a case (`pattern.sacm.xmi`, the pattern
//! plan's #670), instantiated with a list of commands.

use af_gsn::commands::{
    AddError, BallAnswer, Instantiation, Refusal, branch_pattern, instantiate, instantiate_top,
    pattern_form, pattern_removal,
};
use af_gsn::pattern::{PatternTopic, pattern_text};
use af_gsn::view::{EdgeKind, MultiplicityKind, View, pattern_view, view};
use af_gsn::wellformed::check;
use af_terms::scope::{pattern_package_id, pattern_packages};

use sacm::model::{Document, ReferenceEnd};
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

fn text(name: &str) -> String {
    let path = format!("{}/../../testdata/sacm/{name}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"))
}

fn sample(name: &str) -> Document {
    strict(text(name).as_bytes())
}

/// `pattern.sacm.xmi` with `edit` made to its text.
fn variant(edit: impl Fn(&str) -> String) -> Document {
    let changed = edit(&text("pattern.sacm.xmi"));
    strict(changed.as_bytes())
}

/// Written and read back strictly, with no diagnostic from the read or
/// from libSACM's validation, and written again to the same bytes.
fn round_trip(document: &Document) -> Document {
    let written = xmi::write(document, &WriteOptions::default()).expect("written");
    let read = strict(written.as_bytes());
    assert_eq!(
        xmi::write(&read, &WriteOptions::default()).expect("written again"),
        written
    );
    assert!(
        sacm::validation::validate(&read).is_empty(),
        "{:?}",
        sacm::validation::validate(&read)
    );
    read
}

/// The answers for two commands: open_case with `threats` threats, its
/// files claim and one test; save_case with one threat, no files claim and
/// `save_tests` tests.
fn two_commands(threats: usize, save_tests: usize) -> Vec<BallAnswer> {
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
            instances: rows(threats),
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

fn asked<'a>(node: &'a str, balls: &'a [BallAnswer]) -> Instantiation<'a> {
    Instantiation {
        node,
        values: &[],
        balls,
        choices: &[],
        language: "en",
    }
}

fn refusal<T: std::fmt::Debug>(result: Result<T, AddError>) -> &'static str {
    match result {
        Err(AddError::Refused(refusal)) => refusal.code(),
        other => panic!("expected a refusal, got {other:?}"),
    }
}

fn below<'v>(view: &'v View, id: &str, kind: EdgeKind) -> Vec<&'v af_gsn::view::Node> {
    view.edges
        .iter()
        .filter(|edge| edge.from == id && edge.kind == kind)
        .filter_map(|edge| view.nodes.iter().find(|node| node.id == edge.to))
        .collect()
}

#[test]
fn the_goal_offered_is_the_one_above_the_pattern() {
    let document = sample("pattern.sacm.xmi");
    let shown = view(&document, "en");
    // From any node of the branch, or G1 itself: the nearest concrete Goal
    // above every node of pattern notation on the way up.
    for node in ["G1", "S1", "C1", "G2", "C2", "G3", "G4", "Sn1"] {
        assert_eq!(
            instantiate_top(&document, &shown, node).as_deref(),
            Ok("G1"),
            "{node}"
        );
    }
}

#[test]
fn the_branch_is_asked_as_the_99_command_pattern_is() {
    let document = sample("pattern.sacm.xmi");
    let shown = view(&document, "en");
    let (top, pattern) = branch_pattern(&document, &shown, "G2").expect("a pattern");
    assert_eq!(top, "G1");
    // The pattern package as it would be made: named and identified by the
    // Goal's identifier, version 1.
    assert_eq!(
        pattern_text(&pattern, PatternTopic::Identifier, "en").as_deref(),
        Some("G1")
    );
    assert_eq!(
        pattern_text(&pattern, PatternTopic::Version, "en").as_deref(),
        Some("1")
    );
    let form = pattern_form(&pattern, "en").expect("a form");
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
    // The moved elements keep their ids, so the answers name them as the
    // case did.
    assert_eq!(
        balls,
        [
            ("G2", MultiplicityKind::Many, vec!["{command}"], None),
            ("C2", MultiplicityKind::Many, vec![], Some("G2")),
            ("Sn1", MultiplicityKind::Many, vec![], Some("G2")),
            ("G4", MultiplicityKind::Optional, vec![], Some("G2")),
        ]
    );
    // Nothing of the case changed.
    assert_eq!(document, sample("pattern.sacm.xmi"));
}

#[test]
fn the_99_command_argument_drawn_in_a_case_is_instantiated_with_a_list_of_commands() {
    let mut document = sample("pattern.sacm.xmi");
    let shown = view(&document, "en");
    let balls = two_commands(2, 3);
    let used = instantiate(&mut document, &shown, &asked("G2", &balls)).expect("instantiated");
    assert_eq!(used.top, "G1");
    let document = round_trip(&document);
    let after = view(&document, "en");

    // One pattern package, the branch moved into it with its ids.
    let packages = pattern_packages(&document);
    assert_eq!(packages.len(), 1);
    let package = packages[0].id().as_str().to_owned();
    assert_eq!(used.copy, package);
    for id in [
        "S1", "C1", "G2", "C2", "G3", "G4", "Sn1", "I1", "X1", "X2", "I2", "E1",
    ] {
        assert_eq!(
            pattern_package_id(&document, id).as_deref(),
            Some(package.as_str()),
            "{id}"
        );
    }
    // G1 stays the case's, not linked: the pattern's top is a concrete copy.
    assert!(pattern_package_id(&document, "G1").is_none());
    let g1 = document.get("G1").expect("G1 stays");
    assert!(g1.references(ReferenceEnd::AbstractForm).is_empty());

    // The case holds no pattern notation (GSN v3 §1:3.1.3).
    for each in &after.nodes {
        let statement = each.statement.as_deref().unwrap_or_default();
        assert!(!statement.contains('{'), "{statement}");
        assert!(!each.uninstantiated, "{}", each.id);
    }
    assert!(after.edges.iter().all(|edge| edge.multiplicity.is_none()));
    let found = check(&document, &after);
    assert!(
        found
            .iter()
            .all(|finding| finding.rule.code() != "AF-GSN-011"),
        "{found:?}"
    );
    // Each identifier once (W10, §1:3.5.4): the moved nodes' are the
    // pattern's own and count for nothing (TP13).
    let mut identifiers: Vec<&str> = after
        .nodes
        .iter()
        .map(|node| node.identifier.as_str())
        .collect();
    let count = identifiers.len();
    identifiers.sort_unstable();
    identifiers.dedup();
    assert_eq!(identifiers.len(), count, "{identifiers:?}");

    // Built where the branch was: G1 over one Strategy over a Goal per
    // command, each with its own threats and tests.
    let strategies = below(&after, "G1", EdgeKind::SupportedBy);
    assert_eq!(strategies.len(), 1);
    assert_eq!(
        strategies[0].statement.as_deref(),
        Some("Argument over each command of the desktop shell.")
    );
    let commands: Vec<String> = below(&after, &strategies[0].id, EdgeKind::SupportedBy)
        .iter()
        .filter_map(|node| node.statement.clone())
        .collect();
    assert_eq!(
        commands,
        [
            "open_case checks its arguments and acts only on the open case.",
            "save_case checks its arguments and acts only on the open case.",
        ]
    );
    // G1, S1, C1; open_case: G2, 2 × C2, G3, G4, Sn1; save_case: G2, C2,
    // G3, 3 × Sn1.
    assert_eq!(after.nodes.len(), 3 + 6 + 6);
    // Every instance of an uninstantiated node names its element in the
    // package (TP12).
    for each in &after.nodes {
        let Some(form) = document.get(&each.id).and_then(|node| node.abstract_form()) else {
            continue;
        };
        assert_eq!(
            pattern_package_id(&document, form.as_str()).as_deref(),
            Some(package.as_str())
        );
    }
}

#[test]
fn the_goals_own_context_stays_with_it() {
    let context = r#"<argumentElement xmi:type="sacm:ArtifactReference" xmi:id="C0"><name content="Shell" /><description xmi:id="d_C0"><content><value lang="en" content="The desktop shell." /></content></description></argumentElement>
    <argumentElement xmi:type="sacm:AssertedContext" xmi:id="X0" source="C0" target="G1"><name content="X0" /></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="I1""#;
    let mut document = variant(|text| {
        text.replacen(
            r#"<argumentElement xmi:type="sacm:AssertedInference" xmi:id="I1""#,
            context,
            1,
        )
    });
    let shown = view(&document, "en");
    let balls = two_commands(1, 1);
    instantiate(&mut document, &shown, &asked("G1", &balls)).expect("instantiated");
    let after = view(&document, "en");
    assert!(pattern_package_id(&document, "C0").is_none());
    assert!(pattern_package_id(&document, "X0").is_none());
    let contexts: Vec<&str> = below(&after, "G1", EdgeKind::InContextOf)
        .iter()
        .map(|node| node.id.as_str())
        .collect();
    assert_eq!(contexts, ["C0"]);
}

#[test]
fn every_refusal_leaves_the_document_as_it_was() {
    let balls = two_commands(1, 1);
    // Answers that are not those asked (AF-EDIT-101): the move is taken back
    // with the use.
    let mut document = sample("pattern.sacm.xmi");
    let before = document.clone();
    let shown = view(&document, "en");
    let wrong = &balls[..1];
    assert_eq!(
        refusal(instantiate(&mut document, &shown, &asked("G2", wrong))),
        Refusal::PatternAnswers.code()
    );
    assert_eq!(document, before);

    // In a pattern file (AF-EDIT-102).
    let mut pattern = sample("pattern-file.sacm.xmi");
    let before = pattern.clone();
    let shown = view(&pattern, "en");
    assert_eq!(
        refusal(instantiate(&mut pattern, &shown, &asked("G2", &balls))),
        "AF-EDIT-102"
    );
    assert_eq!(pattern, before);

    // A branch with no pattern notation (AF-EDIT-123).
    let mut plain = sample("sample.sacm.xmi");
    let before = plain.clone();
    let shown = view(&plain, "en");
    let first = shown.nodes[0].id.clone();
    assert_eq!(
        refusal(instantiate(&mut plain, &shown, &asked(&first, &balls))),
        "AF-EDIT-123"
    );
    assert_eq!(plain, before);

    // Nothing concrete above the notation (AF-EDIT-124).
    let mut abstract_top =
        variant(|text| text.replacen(r#"xmi:id="G1">"#, r#"xmi:id="G1" isAbstract="true">"#, 1));
    let before = abstract_top.clone();
    let shown = view(&abstract_top, "en");
    assert_eq!(
        refusal(instantiate(&mut abstract_top, &shown, &asked("G2", &balls))),
        "AF-EDIT-124"
    );
    assert_eq!(abstract_top, before);

    // A second parent of a node of the branch, outside it: asked on G2, the
    // way up forks (AF-EDIT-124); asked on G1, the branch is shared
    // (AF-EDIT-125).
    let shared = r#"<argumentElement xmi:type="sacm:Claim" xmi:id="G9"><name content="Other" /><description xmi:id="d_G9"><content><value lang="en" content="Another claim." /></content></description></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="I9" source="G3" target="G9"><name content="I9" /></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="I1""#;
    let mut twice = variant(|text| {
        text.replacen(
            r#"<argumentElement xmi:type="sacm:AssertedInference" xmi:id="I1""#,
            shared,
            1,
        )
    });
    let before = twice.clone();
    let shown = view(&twice, "en");
    assert_eq!(
        refusal(instantiate(&mut twice, &shown, &asked("Sn1", &balls))),
        "AF-EDIT-124"
    );
    assert_eq!(
        refusal(instantiate(&mut twice, &shown, &asked("G1", &balls))),
        "AF-EDIT-125"
    );
    assert_eq!(twice, before);

    // Something outside the branch that names a relationship of it, a
    // context on I2 drawn from G1's side (AF-EDIT-125).
    let named = r#"<argumentElement xmi:type="sacm:ArtifactReference" xmi:id="C9"><name content="Note" /><description xmi:id="d_C9"><content><value lang="en" content="A note on I2." /></content></description></argumentElement>
    <argumentElement xmi:type="sacm:AssertedContext" xmi:id="X9" source="C9" target="I2"><name content="X9" /></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="I1""#;
    let mut cited = variant(|text| {
        text.replacen(
            r#"<argumentElement xmi:type="sacm:AssertedInference" xmi:id="I1""#,
            named,
            1,
        )
    });
    let before = cited.clone();
    let shown = view(&cited, "en");
    assert_eq!(
        refusal(instantiate(&mut cited, &shown, &asked("G1", &balls))),
        "AF-EDIT-125"
    );
    assert_eq!(cited, before);
}

#[test]
fn nothing_is_left_to_instantiate_after_it() {
    let mut document = sample("pattern.sacm.xmi");
    let shown = view(&document, "en");
    let balls = two_commands(1, 1);
    instantiate(&mut document, &shown, &asked("G2", &balls)).expect("instantiated");
    let after = view(&document, "en");
    assert_eq!(
        refusal(branch_pattern(&document, &after, "G1")),
        "AF-EDIT-123"
    );
    // A moved node is the pattern's now, not drawn in the case.
    assert_eq!(
        refusal(branch_pattern(&document, &after, "G2")),
        "AF-EDIT-011"
    );
    // Nor in the pattern's own view: a pattern package is not edited in the
    // case (AF-EDIT-103).
    let package = pattern_package_id(&document, "G2").expect("moved");
    let inside = pattern_view(&document, package.as_str(), "en").expect("a pattern package");
    let before = document.clone();
    assert_eq!(
        refusal(instantiate(&mut document, &inside, &asked("G2", &balls))),
        "AF-EDIT-103"
    );
    assert_eq!(document, before);
}

#[test]
fn a_second_parent_above_the_goal_is_no_concern_of_the_branch() {
    // G1 supports two Goals; the branch below it is still G1's.
    let parents = r#"<argumentElement xmi:type="sacm:Claim" xmi:id="G7"><name content="P1" /><description xmi:id="d_G7"><content><value lang="en" content="One claim G1 supports." /></content></description></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G8"><name content="P2" /><description xmi:id="d_G8"><content><value lang="en" content="Another claim G1 supports." /></content></description></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="I7" source="G1" target="G7"><name content="I7" /></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="I8" source="G1" target="G8"><name content="I8" /></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="I1""#;
    let mut document = variant(|text| {
        text.replacen(
            r#"<argumentElement xmi:type="sacm:AssertedInference" xmi:id="I1""#,
            parents,
            1,
        )
    });
    let shown = view(&document, "en");
    assert_eq!(
        instantiate_top(&document, &shown, "Sn1"),
        Ok("G1".to_owned())
    );
    let balls = two_commands(1, 1);
    instantiate(&mut document, &shown, &asked("G2", &balls)).expect("instantiated");
    let after = view(&document, "en");
    for parent in ["G7", "G8"] {
        assert!(
            after
                .edges
                .iter()
                .any(|edge| edge.from == parent && edge.to == "G1"),
            "{parent}"
        );
    }
    assert!(pattern_package_id(&document, "G2").is_some());
}

#[test]
fn the_goals_own_context_reached_from_below_is_refused() {
    // C0 is G1's context and S1's: moving it would take it from G1.
    let context = r#"<argumentElement xmi:type="sacm:ArtifactReference" xmi:id="C0"><name content="Shell" /><description xmi:id="d_C0"><content><value lang="en" content="The desktop shell." /></content></description></argumentElement>
    <argumentElement xmi:type="sacm:AssertedContext" xmi:id="X0" source="C0" target="G1"><name content="X0" /></argumentElement>
    <argumentElement xmi:type="sacm:AssertedContext" xmi:id="X5" source="C0" target="S1"><name content="X5" /></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="I1""#;
    let mut document = variant(|text| {
        text.replacen(
            r#"<argumentElement xmi:type="sacm:AssertedInference" xmi:id="I1""#,
            context,
            1,
        )
    });
    let before = document.clone();
    let shown = view(&document, "en");
    let balls = two_commands(1, 1);
    assert_eq!(
        refusal(instantiate(&mut document, &shown, &asked("G1", &balls))),
        "AF-EDIT-125"
    );
    assert_eq!(document, before);
}

#[test]
fn a_branch_top_whose_kept_content_holds_an_id_is_refused_as_a_use_is() {
    // #1161: the branch's top is copied within the case, so content of it
    // that Assurance Forge keeps unread and that holds an `xmi:id` clashes
    // with the original's: refused as a pattern a use does not build
    // (AF-EDIT-100), as the same content on a lower node is, not as a fault
    // (AF-EDIT-010). The case is as it was.
    let text = text("pattern.sacm.xmi").replace(
        r#"<name content="ShellChecksCommands" />"#,
        r#"<name content="ShellChecksCommands" /><trace:link xmlns:trace="urn:example:trace" xmi:id="trace_1" />"#,
    );
    // Read as a case is opened: strictly, the content kept with a diagnostic.
    let mut document = xmi::read(
        text.as_bytes(),
        &ReadOptions::default().with_mode(Mode::Strict),
    )
    .expect("read")
    .into_document();
    assert!(
        document
            .get("G1")
            .is_some_and(sacm::model::SacmElement::has_preserved_content),
        "setup: G1 keeps content with an id"
    );
    let before = document.clone();
    let shown = view(&document, "en");
    let balls = two_commands(2, 3);
    let refused = instantiate(&mut document, &shown, &asked("G2", &balls));
    assert_eq!(refusal(refused), "AF-EDIT-100");
    assert_eq!(document, before);
}

/// G5-Q1, decided (a) on 13 December 2026: a ball on the line into a
/// choice drawn inside a case is instantiated as Use pattern… uses it, for
/// each instance of the ball the alternatives chosen (GSN v3 §2:8.1.6).
#[test]
fn a_ball_before_a_choice_drawn_in_a_case_is_instantiated_per_instance() {
    let text = text("pattern-choice-ball.sacm.xmi")
        .replace(
            r#"xmi:id="pattern_choice_ball" isAbstract="true""#,
            r#"xmi:id="pattern_choice_ball""#,
        )
        .replace(r#"xmi:id="G1" isAbstract="true""#, r#"xmi:id="G1""#)
        .replace(
            "Every hazard of {system} is acceptably managed.",
            "Every hazard of the brake is acceptably managed.",
        )
        .replace("{system} のすべて", "ブレーキのすべて");
    let mut document = strict(text.as_bytes());
    let shown = view(&document, "en");
    assert_eq!(
        instantiate_top(&document, &shown, "Ch1"),
        Ok("G1".to_owned())
    );
    let (_, pattern) = branch_pattern(&document, &shown, "Ch1").expect("a pattern");
    let form = pattern_form(&pattern, "en").expect("a form");
    assert!(form.parameters.is_empty(), "{:?}", form.parameters);
    assert_eq!(form.balls.len(), 1, "{:?}", form.balls);
    assert_eq!(form.balls[0].element, "Ch1");
    assert_eq!(
        form.balls[0].parameters.len(),
        1,
        "{:?}",
        form.balls[0].parameters
    );
    // Named by the Goal above the choice: the pattern's copy of G1.
    assert!(form.balls[0].choice.is_some());
    assert_eq!(form.choices[0].within.as_deref(), Some("Ch1"));
    let balls = [BallAnswer::Many {
        element: "Ch1".to_owned(),
        within: Vec::new(),
        instances: ["overheating", "lock-up"]
            .iter()
            .map(|name| vec![("{hazard}".to_owned(), (*name).to_owned())])
            .collect(),
    }];
    let choices = [
        af_gsn::commands::ChoiceAnswer {
            element: "Ch1".to_owned(),
            within: vec![0],
            chosen: vec!["G3".to_owned()],
        },
        af_gsn::commands::ChoiceAnswer {
            element: "Ch1".to_owned(),
            within: vec![1],
            chosen: vec!["G2".to_owned()],
        },
    ];
    instantiate(
        &mut document,
        &shown,
        &Instantiation {
            node: "Ch1",
            values: &[],
            balls: &balls,
            choices: &choices,
            language: "en",
        },
    )
    .expect("instantiated");
    let document = round_trip(&document);
    let after = view(&document, "en");
    let mut built: Vec<&str> = below(&after, "G1", EdgeKind::SupportedBy)
        .iter()
        .filter_map(|node| node.statement.as_deref())
        .collect();
    built.sort_unstable();
    assert_eq!(
        built,
        [
            "lock-up is eliminated by design.",
            "overheating is mitigated by a safety function."
        ]
    );
    // Nothing of the pattern is left in the case's argument.
    assert!(after.nodes.iter().all(|node| !node.uninstantiated));
    assert!(after.edges.iter().all(|edge| edge.multiplicity.is_none()));
}

/// #1222: Instantiate… builds in every language the branch's texts hold:
/// they are the case's own, and one beyond its two is kept (LG2), where a
/// pattern from a file would bring one the case does not have.
#[test]
fn issue_1222_a_branch_is_instantiated_in_every_language_it_holds() {
    let mut document = variant(|text| {
        text.replacen(
            r#"content="{command} refuses an argument outside what it accepts." />"#,
            r#"content="{command} refuses an argument outside what it accepts." /><value lang="fr" content="{command} refuse" /><value lang="de" content="{command} verweigert" />"#,
            1,
        )
    });
    let before = af_terms::text::own_languages(&document);
    assert!(before.contains(&"fr".to_owned()) && before.contains(&"de".to_owned()));
    let shown = view(&document, "en");
    let balls = two_commands(1, 1);
    instantiate(&mut document, &shown, &asked("G2", &balls)).expect("instantiated");
    let document = round_trip(&document);
    assert_eq!(af_terms::text::own_languages(&document).len(), before.len());
    for text in [
        "open_case refuse",
        "open_case verweigert",
        "save_case refuse",
    ] {
        assert!(
            document.elements().any(|element| {
                pattern_package_id(&document, element.id().as_str()).is_none()
                    && element
                        .content()
                        .is_some_and(|held| held.values().iter().any(|v| v.content() == Some(text)))
            }),
            "{text}"
        );
    }
}

/// `pattern.sacm.xmi`'s pattern with assurance claim points (#962): on I1 a
/// description (ACP1); on X2, in G2's branch, a goal of the module (ACP2)
/// with evidence of its own; on E1, in G2's branch too, a confidence argument
/// in a package of its own (ACP3), whose evidence line carries a description
/// (ACP4).
const POINTS: &str = "pattern-acps.sacm.xmi";

/// The statement of the node, or the point's description, `id`.
fn said(view: &View, id: &str) -> String {
    view.nodes
        .iter()
        .chain(&view.descriptions)
        .find(|node| node.id == id)
        .and_then(|node| node.statement.clone())
        .unwrap_or_else(|| panic!("{id} is not drawn"))
}

/// Each point of `view`: its label, and what its Claim says.
fn points(view: &View) -> Vec<(String, String)> {
    let mut found: Vec<(String, String)> = view
        .acps
        .iter()
        .map(|acp| (acp.label.clone(), said(view, &acp.claim)))
        .collect();
    found.sort();
    found
}

fn pairs(expected: &[(&str, &str)]) -> Vec<(String, String)> {
    let mut expected: Vec<(String, String)> = expected
        .iter()
        .map(|(label, text)| ((*label).to_owned(), (*text).to_owned()))
        .collect();
    expected.sort();
    expected
}

#[test]
fn issue_962_the_points_on_the_branchs_lines_go_with_it_and_into_each_instance() {
    let mut document = sample(POINTS);
    let shown = view(&document, "en");
    assert_eq!(shown.acps.len(), 4, "setup");
    let balls = two_commands(2, 3);
    let used = instantiate(&mut document, &shown, &asked("G2", &balls)).expect("instantiated");
    let document = round_trip(&document);

    // Every element of the confidence arguments is the pattern's, with its id.
    for id in [
        "ACP1", "ACP2", "Sn5", "E5", "argpkg_c", "ACP3", "Sn6", "ACP4", "E6",
    ] {
        assert_eq!(
            pattern_package_id(&document, id).as_deref(),
            Some(used.copy.as_str()),
            "{id}"
        );
    }
    let kept = pattern_view(&document, &used.copy, "en").expect("the pattern");
    assert_eq!(
        points(&kept),
        pairs(&[
            ("ACP1", "The list was made from the code."),
            ("ACP2", "The threat entry of {command} is current."),
            ("ACP3[Confidence ACP3]", "The tests of {command} are sound."),
            ("ACP4", "The auditor of {command} is independent."),
        ])
    );

    // The inference has its one point; each command its own three, numbered
    // as the instances are made, the package named by its Claim's number.
    let after = view(&document, "en");
    assert_eq!(
        points(&after),
        pairs(&[
            ("ACP1[Confidence ACP1]", "The tests of open_case are sound."),
            ("ACP2[Confidence ACP2]", "The tests of save_case are sound."),
            ("ACP3", "The auditor of open_case is independent."),
            ("ACP4", "The auditor of save_case is independent."),
            ("ACP5", "The threat entry of open_case is current."),
            ("ACP6", "The threat entry of save_case is current."),
            ("ACP7", "The list was made from the code."),
        ])
    );
    for acp in &after.acps {
        // On the line of the command it speaks of, and nothing of the
        // pattern's named from the case.
        assert!(pattern_package_id(&document, &acp.claim).is_none());
        let text = said(&after, &acp.claim);
        let line = format!("{} {}", said(&after, &acp.from), said(&after, &acp.to));
        for command in ["open_case", "save_case"] {
            assert_eq!(text.contains(command), {
                line.contains(command) && !text.starts_with("The list")
            });
        }
    }
    // The evidence below a confidence Claim, in its own package beside the
    // case's argument; each instance of an uninstantiated element linked.
    for (label, evidence, form) in [
        (
            "ACP1[Confidence ACP1]",
            "Audit of the tests of open_case.",
            "ACP3",
        ),
        ("ACP5", "Review of the entry of open_case.", "ACP2"),
    ] {
        let acp = after
            .acps
            .iter()
            .find(|acp| acp.label == label)
            .expect(label);
        let below = below(&after, &acp.claim, EdgeKind::SupportedBy);
        assert_eq!(below.len(), 1, "{label}");
        assert_eq!(below[0].statement.as_deref(), Some(evidence));
        let claim = document.get(&acp.claim).expect("the Claim");
        assert!(!claim.is_abstract());
        assert_eq!(
            claim.references(ReferenceEnd::AbstractForm)[0].as_str(),
            form
        );
        let home = claim.parent().expect("a package");
        let solution = document.get(&below[0].id).expect("the Solution");
        assert_eq!(solution.parent().map(|held| held.id()), Some(home.id()));
        if let Some(package) = &acp.package {
            assert_eq!(home.id().as_str(), package);
            assert_eq!(
                home.parent().map(|held| held.id().as_str()),
                Some("case_pattern")
            );
        }
    }
    assert!(after.findings.is_empty(), "{:?}", after.findings);
    assert!(after.unplaced.iter().all(|each| {
        after
            .descriptions
            .iter()
            .any(|described| described.id == each.id)
    }));
}

#[test]
fn issue_962_a_line_with_no_instance_takes_its_point_with_it() {
    let mut document = sample(POINTS);
    let shown = view(&document, "en");
    // save_case has no test: its evidence line is not made.
    let balls = two_commands(1, 0);
    instantiate(&mut document, &shown, &asked("G1", &balls)).expect("instantiated");
    let after = view(&round_trip(&document), "en");
    let texts: Vec<String> = points(&after).into_iter().map(|(_, text)| text).collect();
    assert!(texts.contains(&"The tests of open_case are sound.".to_owned()));
    assert!(texts.contains(&"The threat entry of save_case is current.".to_owned()));
    assert_eq!(texts.len(), 5, "{texts:?}");
    // Nothing of the argument left out is there without its line.
    assert!(!after.nodes.iter().any(|node| {
        node.statement
            .as_deref()
            .is_some_and(|text| text.contains("tests of save_case"))
    }));
    let packages = document
        .elements()
        .filter(|element| {
            element.kind() == sacm::model::ElementKind::ArgumentPackage
                && pattern_package_id(&document, element.id().as_str()).is_none()
        })
        .count();
    assert_eq!(packages, 2);
}

#[test]
fn issue_962_a_confidence_argument_shared_with_the_rest_is_not_moved() {
    let line = |attributes: &str| {
        format!(
            r#"<argumentElement xmi:type="sacm:Claim" xmi:id="G9"><name content="G9" /></argumentElement><argumentElement xmi:type="sacm:ArtifactReference" xmi:id="Sn9"><name content="Sn9" /></argumentElement><argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="E9" source="Sn9" target="G9"{attributes}><name content="E9" /></argumentElement>"#
        )
    };
    let base = text(POINTS);
    let insert = |before: &str, more: &str| {
        let at = base.find(before).expect(before);
        let mut changed = base.clone();
        changed.insert_str(at, more);
        strict(changed.as_bytes())
    };
    let own = base.find(r#"xmi:id="argpkg_c""#).expect("the package");
    let in_own = base[own..].find("<argumentElement").expect("an element") + own;
    let mut other_argument = base.clone();
    other_argument.insert_str(in_own, &line(""));
    for (what, mut document) in [
        // A line outside the branch has the same point.
        (
            "a point",
            insert("<argumentElement", &line(r#" metaClaim="ACP3""#)),
        ),
        // Its package holds an argument of the case's too.
        ("a package", strict(other_argument.as_bytes())),
    ] {
        let before = document.clone();
        let shown = view(&document, "en");
        let balls = two_commands(1, 1);
        assert_eq!(
            refusal(instantiate(&mut document, &shown, &asked("G1", &balls))),
            "AF-EDIT-125",
            "{what}"
        );
        assert_eq!(document, before, "{what}");
    }
}

#[test]
fn issue_962_a_point_two_lines_share_in_one_branch_is_built_once_and_across_a_ball_refused() {
    let base = text(POINTS);
    let share = |line: &str, has: &str, takes: &str| {
        let at = base.find(line).expect(line);
        let has = format!(r#"metaClaim="{has}""#);
        let found = base[at..].find(&has).expect("its point") + at;
        let mut changed = base.clone();
        changed.replace_range(found..found + has.len(), &format!(r#"metaClaim="{takes}""#));
        strict(changed.as_bytes())
    };
    let balls = two_commands(1, 1);
    // X2 names ACP3 too, both in G2's branch; ACP2 is then a Goal no line or
    // point reaches, outside the branch.
    let mut document = share(r#"xmi:id="X2""#, "ACP2", "ACP2 ACP3");
    let shown = view(&document, "en");
    instantiate(&mut document, &shown, &asked("G1", &balls)).expect("instantiated");
    let after = view(&round_trip(&document), "en");
    let sound: Vec<&str> = after
        .acps
        .iter()
        .filter(|acp| said(&after, &acp.claim) == "The tests of open_case are sound.")
        .map(|acp| acp.claim.as_str())
        .collect();
    assert_eq!(sound.len(), 2);
    assert_eq!(sound[0], sound[1]);

    // I1, above the ball, names ACP3: which instance it means is not said.
    let mut document = share(r#"xmi:id="I1""#, "ACP1", "ACP1 ACP3");
    let before = document.clone();
    let shown = view(&document, "en");
    // Said before anything is asked, however many instances are then given.
    let (_, pattern) = branch_pattern(&document, &shown, "G1").expect("a branch");
    assert_eq!(
        pattern_form(&pattern, "en").err().map(Refusal::code),
        Some("AF-EDIT-100")
    );
    assert_eq!(
        refusal(instantiate(&mut document, &shown, &asked("G1", &balls))),
        "AF-EDIT-100"
    );
    assert_eq!(document, before);
}

#[test]
fn issue_962_a_ball_inside_a_confidence_argument_is_asked_per_instance_of_its_line() {
    let ball = r#"<taggedValue xmi:id="tv_Sn6_multiplicity"><key><value content="assuranceForge.gsn.multiplicity" /></key><content><value content="many" /></content></taggedValue></argumentElement>"#;
    let base = text(POINTS);
    let at = base.find(r#"xmi:id="Sn6""#).expect("Sn6");
    let end = base[at..].find("</argumentElement>").expect("its end") + at;
    let mut changed = base.clone();
    changed.replace_range(end..end + "</argumentElement>".len(), ball);
    let mut document = strict(changed.as_bytes());
    let shown = view(&document, "en");
    let (_, pattern) = branch_pattern(&document, &shown, "G1").expect("a pattern");
    let form = pattern_form(&pattern, "en").expect("a form");
    let asked_ball = form
        .balls
        .iter()
        .find(|ball| ball.element == "Sn6")
        .expect("asked");
    assert_eq!(asked_ball.within.as_deref(), Some("G2"));

    let mut balls = two_commands(1, 1);
    for (command, audits) in [(0, 2), (1, 1)] {
        balls.push(BallAnswer::Many {
            element: "Sn6".to_owned(),
            within: vec![command],
            instances: vec![Vec::new(); audits],
        });
    }
    instantiate(&mut document, &shown, &asked("G1", &balls)).expect("instantiated");
    let after = view(&round_trip(&document), "en");
    for (command, audits) in [("open_case", 2), ("save_case", 1)] {
        let claim = after
            .nodes
            .iter()
            .find(|node| {
                node.statement.as_deref() == Some(&format!("The tests of {command} are sound."))
            })
            .expect(command);
        let evidence = below(&after, &claim.id, EdgeKind::SupportedBy);
        assert_eq!(evidence.len(), audits, "{command}");
        assert!(evidence.iter().all(|node| {
            node.statement.as_deref() == Some(&format!("Audit of the tests of {command}."))
        }));
    }
}

#[test]
fn issue_962_notation_in_a_confidence_argument_alone_is_instantiated_from_its_line() {
    // G1, supported by G2, and in the context of C1: a point on one line, its
    // Claim uninstantiated, the only notation there is.
    let case = |on_support: bool| {
        let (support, context) = if on_support {
            (r#" metaClaim="ACP1""#, "")
        } else {
            ("", r#" metaClaim="ACP1""#)
        };
        strict(
            format!(
                r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case"><name content="Case" /><argumentPackage xmi:id="arg"><name content="Main" />
<argumentElement xmi:type="sacm:Claim" xmi:id="G1"><name content="Top" /></argumentElement>
<argumentElement xmi:type="sacm:Claim" xmi:id="G2"><name content="Below" /></argumentElement>
<argumentElement xmi:type="sacm:ArtifactReference" xmi:id="C1"><name content="Context" /></argumentElement>
<argumentElement xmi:type="sacm:Claim" xmi:id="ACP1" isAbstract="true"><name content="{{tool}} is qualified" /></argumentElement>
<argumentElement xmi:type="sacm:AssertedInference" xmi:id="I1" source="G2" target="G1"{support}><name content="I1" /></argumentElement>
<argumentElement xmi:type="sacm:AssertedContext" xmi:id="X1" source="C1" target="G1"{context}><name content="X1" /></argumentElement>
</argumentPackage></sacm:AssuranceCasePackage>"#
            )
            .as_bytes(),
        )
    };
    let mut document = case(true);
    let shown = view(&document, "en");
    for node in ["ACP1", "G1"] {
        assert_eq!(
            instantiate_top(&document, &shown, node).as_deref(),
            Ok("G1"),
            "{node}"
        );
    }
    let values = [("{tool}".to_owned(), "The linker".to_owned())];
    let mut request = asked("ACP1", &[]);
    request.values = &values;
    let used = instantiate(&mut document, &shown, &request).expect("instantiated");
    let after = view(&round_trip(&document), "en");
    let claim = &after.acps[0].claim;
    let made = after.nodes.iter().find(|node| node.id == *claim);
    assert_eq!(
        made.and_then(|node| node.name.as_deref()),
        Some("The linker is qualified")
    );
    // The Claim built is an instance, so the pattern stays while it is there
    // (AF-EDIT-106): it stands for no top.
    assert_eq!(
        pattern_removal(&document, &used.copy),
        Err(Refusal::PatternInUse)
    );

    // The Goal's own context stays with it, and so does the point on its line.
    let document = case(false);
    let shown = view(&document, "en");
    assert_eq!(
        instantiate_top(&document, &shown, "ACP1").map_err(Refusal::code),
        Err("AF-EDIT-123")
    );
    // With notation elsewhere below the Goal, that is not what was asked for.
    let written = xmi::write(&document, &WriteOptions::default()).expect("written");
    let document = strict(
        written
            .replacen(r#"xmi:id="G2">"#, r#"xmi:id="G2" isAbstract="true">"#, 1)
            .as_bytes(),
    );
    let shown = view(&document, "en");
    assert_eq!(
        instantiate_top(&document, &shown, "G2").as_deref(),
        Ok("G1")
    );
    assert_eq!(
        instantiate_top(&document, &shown, "ACP1").map_err(Refusal::code),
        Err("AF-EDIT-124")
    );
}

#[test]
fn w109_a_lines_description_is_built_with_each_instance_its_tokens_replaced() {
    let mut document = sample(POINTS);
    // X2 is in G2's branch, which each command has its own of.
    sacm::edit::apply(
        &mut document,
        sacm::edit::CreateDescription::new(
            sacm::model::ElementId::from("X2"),
            sacm::model::LangString::new("Why {command} has it.").with_lang("en"),
        ),
    )
    .expect("setup");
    let shown = view(&document, "en");
    let balls = two_commands(2, 3);
    let used = instantiate(&mut document, &shown, &asked("G2", &balls)).expect("instantiated");
    let document = round_trip(&document);
    let mut built: Vec<Vec<String>> = document
        .elements()
        .filter(|element| {
            element.target().is_some()
                && pattern_package_id(&document, element.id().as_str()).as_deref()
                    != Some(used.copy.as_str())
        })
        .map(|line| {
            line.descriptions()
                .filter_map(|description| description.content())
                .filter_map(|content| content.values()[0].content().map(str::to_owned))
                .collect::<Vec<_>>()
        })
        .filter(|texts| !texts.is_empty())
        .collect();
    built.sort();
    assert_eq!(
        built,
        [["Why open_case has it."], ["Why save_case has it."],]
    );
}

/// #1770: a line of the branch with a note and tags, a defeat's record and
/// what an import kept among them, is instantiated with them, for each
/// instance.
#[test]
fn issue_1770_a_branch_is_instantiated_with_what_its_lines_hold() {
    use sacm::edit::{CreateNote, CreateTaggedValue, SetAssertionDeclaration};
    use sacm::model::{AssertionDeclaration, LangString};
    let mut document = sample(POINTS);
    let text = LangString::new;
    sacm::edit::batch(&mut document, |tx| {
        tx.apply(CreateNote::new("X2", text("Agreed.")))?;
        tx.apply(CreateTaggedValue::new(
            "X2",
            text("sacm.import.name"),
            text("Context 2"),
        ))?;
        tx.apply(CreateTaggedValue::new(
            "X2",
            text("assuranceForge.gsn.declaration"),
            text("asserted"),
        ))?;
        tx.apply(SetAssertionDeclaration::new(
            "X2",
            AssertionDeclaration::Defeated,
        ))?;
        Ok::<_, sacm::edit::BatchError>(())
    })
    .expect("setup");
    let shown = view(&document, "en");
    let balls = two_commands(2, 3);
    let used = instantiate(&mut document, &shown, &asked("G2", &balls)).expect("instantiated");
    let mut document = round_trip(&document);
    let built: Vec<_> = document
        .elements()
        .filter(|element| {
            element.assertion_declaration() == Some(AssertionDeclaration::Defeated)
                && pattern_package_id(&document, element.id().as_str()).as_deref()
                    != Some(used.copy.as_str())
        })
        .collect();
    assert_eq!(built.len(), 2);
    let first = |text: Option<&sacm::model::MultiLangString>| {
        text.and_then(|text| text.values().first()?.content().map(str::to_owned))
            .unwrap_or_default()
    };
    let mut ids: Vec<String> = Vec::new();
    for line in built {
        assert_eq!(line.kind(), sacm::model::ElementKind::AssertedContext);
        let notes: Vec<_> = line.notes().map(|note| first(note.content())).collect();
        assert_eq!(notes, ["Agreed."]);
        let mut tags: Vec<_> = line
            .tagged_values()
            .map(|tag| (first(tag.key()), first(tag.content())))
            .collect();
        tags.sort();
        assert_eq!(
            tags,
            pairs(&[
                ("assuranceForge.gsn.declaration", "asserted"),
                ("sacm.import.name", "Context 2")
            ])
        );
        ids.push(line.id().as_str().to_owned());
    }
    for id in ids {
        let shown = view(&document, "en");
        let edge = shown
            .edges
            .iter()
            .find(|edge| edge.relationship == id)
            .expect("drawn");
        let line = af_gsn::commands::Challenged::Line {
            relationship: &id,
            from: &edge.from,
            to: &edge.to,
        };
        af_gsn::commands::set_defeated(&mut document, &shown, line, false).expect("cleared");
        assert_eq!(
            document
                .get(&id)
                .and_then(|line| line.assertion_declaration()),
            Some(AssertionDeclaration::Asserted)
        );
    }
}
