//! Use pattern… with a choice (pattern templates plan, T9; R37 and W81 of
//! `docs/standards/sacm-gsn-mapping.md`).
//!
//! A use answers a choice by the alternatives the instance keeps: exactly
//! `m` for a label "m of n", one at least for any other label (GSN v3 Table
//! 1:3-1, Figure 1:3-1, §1:3.2.3, §2:8.1.7). It builds the chosen
//! alternatives' branches and no diamond: a delivered argument holds no
//! pattern element (§1:3.1.3), and the instantiation data declares where an
//! option is not instantiated (§1:3.5.2, §2:8.2.6). A choice inside a solid
//! ball's branch is answered per instance of it, and one inside an
//! alternative only where that alternative is chosen.

use af_gsn::commands::{
    AcpKind, AddError, BallAnswer, ChoiceAnswer, Line, PatternUse, Refusal, add_acp, new_case,
    pattern_form, use_pattern,
};
use af_gsn::view::{EdgeKind, MultiplicityKind, NodeKind, View, view};
use af_terms::scope::pattern_packages;
use sacm::model::{Document, ElementKind as SacmKind};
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

fn fixture(name: &str) -> String {
    let path = format!("{}/../../testdata/sacm/{name}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"))
}

fn sample(name: &str) -> Document {
    strict(fixture(name).as_bytes())
}

/// The fixture `name` changed by `edit`, which must change it.
fn variant(name: &str, edit: impl Fn(&str) -> String) -> Document {
    let text = fixture(name);
    let changed = edit(&text);
    assert_ne!(changed, text, "setup: the variant changes the fixture");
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

fn case() -> (Document, String) {
    let made = new_case("Case", "Main argument").expect("made");
    (made.document, made.goal)
}

fn choose(element: &str, within: &[usize], chosen: &[&str]) -> ChoiceAnswer {
    ChoiceAnswer {
        element: element.to_owned(),
        within: within.to_vec(),
        chosen: chosen.iter().map(|each| (*each).to_owned()).collect(),
    }
}

fn used(
    document: &mut Document,
    pattern: &Document,
    goal: &str,
    values: &[(String, String)],
    balls: &[BallAnswer],
    choices: &[ChoiceAnswer],
) -> Result<af_gsn::commands::Used, AddError> {
    let shown = view(document, "en");
    use_pattern(
        document,
        &shown,
        &PatternUse {
            pattern,
            goal: Some(goal),
            package: None,
            values,
            balls,
            choices,
            take_statement: true,
            language: "en",
        },
        "en",
    )
}

fn refusal<T>(result: Result<T, AddError>) -> &'static str {
    match result {
        Err(AddError::Refused(refusal)) => refusal.code(),
        Err(other) => panic!("refused by libSACM: {other:?}"),
        Ok(_) => panic!("built"),
    }
}

fn statements(view: &View) -> Vec<&str> {
    view.nodes
        .iter()
        .filter_map(|node| node.statement.as_deref())
        .collect()
}

fn node<'v>(view: &'v View, statement: &str) -> &'v af_gsn::view::Node {
    view.nodes
        .iter()
        .find(|node| node.statement.as_deref() == Some(statement))
        .unwrap_or_else(|| panic!("no node says {statement:?}: {:?}", statements(view)))
}

fn below<'v>(view: &'v View, id: &str) -> Vec<&'v str> {
    let mut found: Vec<&str> = view
        .edges
        .iter()
        .filter(|edge| edge.from == id && edge.kind == EdgeKind::SupportedBy)
        .filter_map(|edge| view.nodes.iter().find(|node| node.id == edge.to))
        .filter_map(|node| node.statement.as_deref())
        .collect();
    found.sort_unstable();
    found
}

/// No diamond in the case: no node drawn as a choice, and no element of
/// the case outside its pattern packages is a reasoning with the choice's
/// role tag.
fn no_choice(document: &Document, view: &View) {
    assert!(
        view.nodes.iter().all(|node| node.kind != NodeKind::Choice),
        "a choice is drawn in the case"
    );
    let packages: Vec<String> = pattern_packages(document)
        .iter()
        .map(|package| package.id().as_str().to_owned())
        .collect();
    let in_package = |element: sacm::model::SacmElement<'_>| {
        packages.iter().any(|package| {
            document.get(package).is_some_and(|package| {
                package
                    .descendants()
                    .any(|(each, _)| each.id() == element.id())
            })
        })
    };
    for element in document.elements() {
        if element.kind() != SacmKind::ArgumentReasoning || in_package(element) {
            continue;
        }
        let role = element.tagged_values().any(|tag| {
            tag.content()
                .and_then(|content| content.values().first())
                .and_then(|value| value.content())
                == Some("Choice")
        });
        assert!(!role, "{} is a choice in the case", element.id().as_str());
    }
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
fn the_form_asks_figure_1_3_1s_choice_by_its_alternatives() {
    let pattern = sample("pattern-choice.sacm.xmi");
    let form = pattern_form(&pattern, "en").expect("a form, no longer AF-EDIT-100");
    assert!(form.balls.is_empty());
    assert!(form.parameters.is_empty());
    let [choice] = form.choices.as_slice() else {
        panic!("one choice: {:?}", form.choices);
    };
    assert_eq!(choice.element, "Ch1");
    assert_eq!(choice.goal, "G1");
    assert_eq!(choice.label.as_deref(), Some("1 of 3"));
    assert_eq!(choice.bound, Some(1));
    assert_eq!(choice.within, None);
    assert_eq!(choice.alternative, None);
    let alternatives: Vec<(&str, &str, Option<&str>)> = choice
        .alternatives
        .iter()
        .map(|each| {
            (
                each.element.as_str(),
                each.identifier.as_str(),
                each.statement.as_deref(),
            )
        })
        .collect();
    assert_eq!(
        alternatives,
        [
            (
                "G2",
                "G2",
                Some("Testing shows the system is acceptably safe.")
            ),
            (
                "G3",
                "G3",
                Some("Analysis shows the system is acceptably safe.")
            ),
            (
                "G4",
                "G4",
                Some("Field experience shows the system is acceptably safe.")
            ),
        ]
    );
}

#[test]
fn the_chosen_alternative_is_built_and_the_others_and_the_diamond_are_not() {
    let pattern = sample("pattern-choice.sacm.xmi");
    let (mut document, goal) = case();
    let made = used(
        &mut document,
        &pattern,
        &goal,
        &[],
        &[],
        &[choose("Ch1", &[], &["G3"])],
    )
    .expect("built");
    let document = round_trip(&document);
    let shown = view(&document, "en");
    no_choice(&document, &shown);
    identifiers_unique(&shown);
    // G1 is supported by the analysis Goal alone, with its evidence below.
    let top = shown.nodes.iter().find(|node| node.id == goal).expect("G1");
    assert_eq!(
        top.statement.as_deref(),
        Some("The system is acceptably safe to operate.")
    );
    assert_eq!(made.top, goal);
    assert_eq!(
        below(&shown, &goal),
        ["Analysis shows the system is acceptably safe."]
    );
    let analysis = node(&shown, "Analysis shows the system is acceptably safe.");
    assert_eq!(analysis.kind, NodeKind::Goal);
    let evidence: Vec<&str> = shown
        .edges
        .iter()
        .filter(|edge| edge.from == analysis.id)
        .filter_map(|edge| shown.nodes.iter().find(|node| node.id == edge.to))
        .filter_map(|node| node.statement.as_deref())
        .collect();
    assert_eq!(evidence, ["Fault tree analysis."]);
    // Nothing of the alternatives left out.
    for left in [
        "Testing shows the system is acceptably safe.",
        "Field experience shows the system is acceptably safe.",
        "Bench tests pass.",
        "Vehicle tests pass.",
        "Simulation tests pass.",
    ] {
        assert!(
            !statements(&shown).contains(&left),
            "{left} was built: {:?}",
            statements(&shown)
        );
    }
    // Three nodes: G1, the analysis Goal, its evidence.
    assert_eq!(shown.nodes.len(), 3, "{:?}", statements(&shown));
}

#[test]
fn an_alternative_chosen_brings_its_whole_branch() {
    let pattern = sample("pattern-choice.sacm.xmi");
    let (mut document, goal) = case();
    used(
        &mut document,
        &pattern,
        &goal,
        &[],
        &[],
        &[choose("Ch1", &[], &["G2"])],
    )
    .expect("built");
    let document = round_trip(&document);
    let shown = view(&document, "en");
    no_choice(&document, &shown);
    identifiers_unique(&shown);
    assert_eq!(
        below(&shown, &goal),
        ["Testing shows the system is acceptably safe."]
    );
    let testing = node(&shown, "Testing shows the system is acceptably safe.");
    assert_eq!(
        below(&shown, &testing.id),
        [
            "Bench tests pass.",
            "Simulation tests pass.",
            "Vehicle tests pass."
        ]
    );
    assert!(!statements(&shown).contains(&"Fault tree analysis."));
}

#[test]
fn an_answer_with_the_wrong_count_is_refused_with_a_code() {
    let pattern = sample("pattern-choice.sacm.xmi");
    let (document, goal) = case();
    let attempt = |choices: &[ChoiceAnswer]| {
        let mut document = document.clone();
        used(&mut document, &pattern, &goal, &[], &[], choices)
    };
    // "1 of 3": exactly one.
    assert_eq!(
        refusal(attempt(&[choose("Ch1", &[], &["G2", "G3"])])),
        "AF-EDIT-115"
    );
    assert_eq!(refusal(attempt(&[choose("Ch1", &[], &[])])), "AF-EDIT-115");
    assert_eq!(
        refusal(attempt(&[choose("Ch1", &[], &["G2", "G3", "G4"])])),
        "AF-EDIT-115"
    );
    // Not those asked: AF-EDIT-101.
    assert_eq!(
        refusal(attempt(&[])),
        "AF-EDIT-101",
        "the choice unanswered"
    );
    assert_eq!(
        refusal(attempt(&[choose("Ch1", &[], &["G5"])])),
        "AF-EDIT-101",
        "a Goal that is no alternative"
    );
    assert_eq!(
        refusal(attempt(&[choose("Ch1", &[], &["G2", "G2"])])),
        "AF-EDIT-101",
        "an alternative chosen twice"
    );
    assert_eq!(
        refusal(attempt(&[
            choose("Ch1", &[], &["G2"]),
            choose("Ch1", &[], &["G3"])
        ])),
        "AF-EDIT-101",
        "the choice answered twice"
    );
    assert_eq!(
        refusal(attempt(&[choose("Ch1", &[0], &["G2"])])),
        "AF-EDIT-101",
        "an instance the pattern does not have"
    );
    assert_eq!(
        refusal(attempt(&[
            choose("Ch1", &[], &["G2"]),
            choose("G1", &[], &["G2"])
        ])),
        "AF-EDIT-101",
        "a choice the pattern does not have"
    );
    attempt(&[choose("Ch1", &[], &["G4"])]).expect("one of three");
}

#[test]
fn the_nested_form_asks_each_choice_where_it_is() {
    let pattern = sample("pattern-choice-nested.sacm.xmi");
    let form = pattern_form(&pattern, "en").expect("a form");
    let once: Vec<&str> = form.parameters.iter().map(|p| p.token.as_str()).collect();
    // {k} is in Ch2's label alone: a choice is not built, so it is not asked.
    assert_eq!(once, ["{system}"]);
    let [ball] = form.balls.as_slice() else {
        panic!("one ball: {:?}", form.balls);
    };
    assert_eq!(ball.element, "G2");
    assert_eq!(ball.kind, MultiplicityKind::Many);
    let columns: Vec<&str> = ball.parameters.iter().map(|p| p.token.as_str()).collect();
    assert_eq!(columns, ["{hazard}"]);
    // Element, bound, label, within and alternative.
    type Asked<'a> = (
        &'a str,
        Option<u32>,
        Option<&'a str>,
        Option<&'a str>,
        Option<&'a str>,
    );
    let choices: Vec<Asked> = form
        .choices
        .iter()
        .map(|choice| {
            (
                choice.element.as_str(),
                choice.bound,
                choice.label.as_deref(),
                choice.within.as_deref(),
                choice.alternative.as_deref(),
            )
        })
        .collect();
    assert_eq!(
        choices,
        [
            ("Ch1", Some(1), Some("1 of 2"), Some("G2"), None),
            // A label that is a parameter says no bound (R37).
            ("Ch2", None, Some("{k} of 3"), Some("Ch1"), Some("G4")),
        ]
    );
}

fn hazards(names: &[&str]) -> BallAnswer {
    BallAnswer::Many {
        element: "G2".to_owned(),
        within: Vec::new(),
        instances: names
            .iter()
            .map(|name| vec![("{hazard}".to_owned(), (*name).to_owned())])
            .collect(),
    }
}

fn system() -> Vec<(String, String)> {
    vec![("{system}".to_owned(), "the brake".to_owned())]
}

#[test]
fn a_choice_under_a_solid_ball_is_answered_per_instance() {
    let pattern = sample("pattern-choice-nested.sacm.xmi");
    let (mut document, goal) = case();
    used(
        &mut document,
        &pattern,
        &goal,
        &system(),
        &[hazards(&["overheating", "lock-up"])],
        &[
            choose("Ch1", &[0], &["G3"]),
            choose("Ch1", &[1], &["G4"]),
            // A parameter label: any number from one, here two of three.
            choose("Ch2", &[1], &["G5", "G7"]),
        ],
    )
    .expect("built");
    let document = round_trip(&document);
    let shown = view(&document, "en");
    no_choice(&document, &shown);
    identifiers_unique(&shown);
    let overheating = node(&shown, "overheating is acceptably managed.");
    let lock_up = node(&shown, "lock-up is acceptably managed.");
    assert_eq!(
        below(&shown, &overheating.id),
        ["overheating is eliminated by design."]
    );
    assert_eq!(
        below(&shown, &lock_up.id),
        ["lock-up is mitigated by a safety function."]
    );
    let function = node(&shown, "lock-up is mitigated by a safety function.");
    assert_eq!(
        below(&shown, &function.id),
        [
            "Field experience shows the safety function for lock-up works.",
            "Testing shows the safety function for lock-up works."
        ]
    );
    let all = statements(&shown);
    for left in [
        "lock-up is eliminated by design.",
        "Design review of lock-up.",
        "overheating is mitigated by a safety function.",
        "Analysis shows the safety function for lock-up works.",
    ] {
        assert!(!all.contains(&left), "{left} was built: {all:?}");
    }
    node(&shown, "Design review of overheating.");
    // The alternatives chosen are still undeveloped, as in the pattern.
    assert!(
        node(
            &shown,
            "Testing shows the safety function for lock-up works."
        )
        .undeveloped
    );
    // No token is left: {k} is in no instance.
    assert!(all.iter().all(|text| !text.contains('{')), "{all:?}");
}

#[test]
fn a_nested_choice_is_asked_only_where_its_alternative_is_chosen() {
    let pattern = sample("pattern-choice-nested.sacm.xmi");
    let (document, goal) = case();
    let attempt = |choices: &[ChoiceAnswer]| {
        let mut document = document.clone();
        used(
            &mut document,
            &pattern,
            &goal,
            &system(),
            &[hazards(&["overheating"])],
            choices,
        )
    };
    // G3 chosen: Ch2 is not asked.
    attempt(&[choose("Ch1", &[0], &["G3"])]).expect("built");
    // G4 chosen: Ch2 is asked, and needs one at least.
    assert_eq!(
        refusal(attempt(&[choose("Ch1", &[0], &["G4"])])),
        "AF-EDIT-101"
    );
    assert_eq!(
        refusal(attempt(&[
            choose("Ch1", &[0], &["G4"]),
            choose("Ch2", &[0], &[])
        ])),
        "AF-EDIT-115"
    );
    attempt(&[
        choose("Ch1", &[0], &["G4"]),
        choose("Ch2", &[0], &["G5", "G6", "G7"]),
    ])
    .expect("all three");
    // Ch1 is asked per hazard: with no `within` it names no instance.
    assert_eq!(
        refusal(attempt(&[choose("Ch1", &[], &["G3"])])),
        "AF-EDIT-101"
    );
}

#[test]
fn a_ball_on_an_alternatives_line_is_asked_only_where_it_is_chosen() {
    // §2:8.1.6: a ball "just prior to the sink" counts that alternative alone.
    let pattern = variant("pattern-choice.sacm.xmi", |text| {
        text.replace(
            r#"<description xmi:id="d_G2">"#,
            r#"<taggedValue xmi:id="tv_G2_multiplicity"><key><value content="assuranceForge.gsn.multiplicity" /></key><content><value content="many" /></content></taggedValue>
      <description xmi:id="d_G2">"#,
        )
    });
    let form = pattern_form(&pattern, "en").expect("a form");
    let [ball] = form.balls.as_slice() else {
        panic!("one ball: {:?}", form.balls);
    };
    assert_eq!(ball.element, "G2");
    assert_eq!(ball.within.as_deref(), Some("Ch1"));
    assert_eq!(ball.alternative.as_deref(), Some("G2"));
    let many = |rows: usize| BallAnswer::Many {
        element: "G2".to_owned(),
        within: Vec::new(),
        instances: vec![Vec::new(); rows],
    };
    let (document, goal) = case();
    let attempt = |balls: &[BallAnswer], chosen: &str| {
        let mut document = document.clone();
        used(
            &mut document,
            &pattern,
            &goal,
            &[],
            balls,
            &[choose("Ch1", &[], &[chosen])],
        )
        .map(|_| document)
    };
    let built = attempt(&[many(2)], "G2").expect("two instances of G2");
    let shown = view(&built, "en");
    no_choice(&built, &shown);
    identifiers_unique(&shown);
    assert_eq!(
        below(&shown, &goal),
        [
            "Testing shows the system is acceptably safe.",
            "Testing shows the system is acceptably safe."
        ]
    );
    assert_eq!(
        refusal(attempt(&[], "G2")),
        "AF-EDIT-101",
        "the ball is asked"
    );
    attempt(&[], "G3").expect("G2 left out: its ball is not asked");
}

#[test]
fn a_choice_a_use_would_not_build_faithfully_is_refused() {
    // A bound more than the alternatives it has: no answer could satisfy it.
    let four = variant("pattern-choice.sacm.xmi", |text| {
        text.replace(
            r#"<value lang="en" content="1 of 3" />"#,
            r#"<value lang="en" content="4 of 5" />"#,
        )
        .replace(
            r#"<key><value content="upperBound" /></key><content><value content="1" />"#,
            r#"<key><value content="upperBound" /></key><content><value content="4" />"#,
        )
    });
    assert_eq!(
        pattern_form(&four, "en").map(|_| ()),
        Err(Refusal::PatternNotBuilt)
    );
    // Bound tags that disagree with the label (AF-VIEW-025).
    let disagree = variant("pattern-choice.sacm.xmi", |text| {
        text.replace(
            r#"<key><value content="upperBound" /></key><content><value content="1" />"#,
            r#"<key><value content="upperBound" /></key><content><value content="2" />"#,
        )
    });
    assert_eq!(
        pattern_form(&disagree, "en").map(|_| ()),
        Err(Refusal::PatternNotBuilt)
    );
    // Two choices below one Goal: the editor makes one over all its lines.
    let two_choices = variant("pattern-choice.sacm.xmi", |text| {
        text.replace(
            r#"source="G2 G3 G4" target="G1" reasoning="Ch1">"#,
            r#"source="G2 G3" target="G1" reasoning="Ch1"><name content="I1" /></argumentElement>
    <argumentElement xmi:type="sacm:ArgumentReasoning" xmi:id="Ch9">
      <name content="Ch9" />
      <taggedValue xmi:id="tv_Ch9_role"><key><value content="assuranceForge.gsn.role" /></key><content><value content="Choice" /></content></taggedValue>
    </argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="I9" source="G4" target="G1" reasoning="Ch9">"#,
        )
        .replace(
            r#"<value lang="en" content="1 of 3" />"#,
            r#"<value lang="en" content="1 of 2" />"#,
        )
    });
    assert_eq!(
        pattern_form(&two_choices, "en").map(|_| ()),
        Err(Refusal::PatternNotBuilt)
    );
    // "2 of 3" asks exactly two.
    let two = variant("pattern-choice.sacm.xmi", |text| {
        text.replace(
            r#"<value lang="en" content="1 of 3" />"#,
            r#"<value lang="en" content="2 of 3" />"#,
        )
        .replace(
            r#"<key><value content="upperBound" /></key><content><value content="1" />"#,
            r#"<key><value content="upperBound" /></key><content><value content="2" />"#,
        )
    });
    let (document, goal) = case();
    let mut once = document.clone();
    assert_eq!(
        refusal(used(
            &mut once,
            &two,
            &goal,
            &[],
            &[],
            &[choose("Ch1", &[], &["G2"])]
        )),
        "AF-EDIT-115"
    );
    let mut twice = document.clone();
    used(
        &mut twice,
        &two,
        &goal,
        &[],
        &[],
        &[choose("Ch1", &[], &["G2", "G4"])],
    )
    .expect("two of three");
    assert_eq!(
        below(&view(&twice, "en"), &goal),
        [
            "Field experience shows the system is acceptably safe.",
            "Testing shows the system is acceptably safe."
        ]
    );
}

/// G5-Q1, decided (a) on 13 December 2026: a ball on the line into a
/// choice is the choice's, "for each of n items, choose m of the
/// alternatives" (GSN v3 §2:8.1.6). The form asks the ball, its column the
/// parameter its alternatives use, and the choice inside it, once per
/// instance.
#[test]
fn the_form_asks_a_ball_before_a_choice_then_the_choice_inside_it() {
    let pattern = sample("pattern-choice-ball.sacm.xmi");
    let form = pattern_form(&pattern, "en").expect("a form, no longer AF-EDIT-100");
    let parameters: Vec<&str> = form
        .parameters
        .iter()
        .map(|parameter| parameter.token.as_str())
        .collect();
    assert_eq!(parameters, ["{system}"]);
    let [ball] = form.balls.as_slice() else {
        panic!("one ball: {:?}", form.balls);
    };
    assert_eq!(ball.element, "Ch1");
    assert_eq!(ball.kind, MultiplicityKind::Many);
    assert_eq!(ball.identifier, "");
    assert_eq!(ball.choice.as_deref(), Some("G1"));
    assert_eq!(ball.statement.as_deref(), Some("1 of 2"));
    assert_eq!(ball.label.as_deref(), Some("one per hazard"));
    let columns: Vec<&str> = ball
        .parameters
        .iter()
        .map(|parameter| parameter.token.as_str())
        .collect();
    assert_eq!(columns, ["{hazard}"]);
    assert_eq!(ball.within, None);
    let [choice] = form.choices.as_slice() else {
        panic!("one choice: {:?}", form.choices);
    };
    assert_eq!(choice.element, "Ch1");
    assert_eq!(choice.goal, "G1");
    assert_eq!(choice.bound, Some(1));
    // Inside the ball on its own line, as a ball's within names it.
    assert_eq!(choice.within.as_deref(), Some("Ch1"));
    assert_eq!(choice.alternative, None);
    // A ball on any other line names no choice.
    let other = pattern_form(&sample("pattern-choice-nested.sacm.xmi"), "en").expect("a form");
    assert!(other.balls.iter().all(|ball| ball.choice.is_none()));
}

fn each_hazard(names: &[&str]) -> BallAnswer {
    BallAnswer::Many {
        element: "Ch1".to_owned(),
        within: Vec::new(),
        instances: names
            .iter()
            .map(|name| vec![("{hazard}".to_owned(), (*name).to_owned())])
            .collect(),
    }
}

#[test]
fn for_each_instance_of_a_ball_before_a_choice_its_alternatives_are_chosen() {
    let pattern = sample("pattern-choice-ball.sacm.xmi");
    let (mut document, goal) = case();
    used(
        &mut document,
        &pattern,
        &goal,
        &system(),
        &[each_hazard(&["overheating", "lock-up"])],
        &[choose("Ch1", &[0], &["G2"]), choose("Ch1", &[1], &["G3"])],
    )
    .expect("built");
    let document = round_trip(&document);
    let shown = view(&document, "en");
    no_choice(&document, &shown);
    identifiers_unique(&shown);
    // The Goal supported by the alternative chosen for each hazard, through
    // one inference, with no ball, label or mark on what was built.
    assert_eq!(
        below(&shown, &goal),
        [
            "lock-up is mitigated by a safety function.",
            "overheating is eliminated by design."
        ]
    );
    let into: Vec<&af_gsn::view::Edge> = shown
        .edges
        .iter()
        .filter(|edge| edge.kind == EdgeKind::SupportedBy && edge.from == goal)
        .collect();
    assert_eq!(into.len(), 2);
    assert_eq!(into[0].relationship, into[1].relationship);
    assert!(shown.edges.iter().all(|edge| edge.multiplicity.is_none()));
    let design = node(&shown, "overheating is eliminated by design.");
    assert!(!design.uninstantiated);
    node(&shown, "Design review of overheating.");
    let all = statements(&shown);
    for left in [
        "overheating is mitigated by a safety function.",
        "lock-up is eliminated by design.",
        "Design review of lock-up.",
    ] {
        assert!(!all.contains(&left), "{left} was built: {all:?}");
    }
    assert!(all.iter().all(|text| !text.contains('{')), "{all:?}");

    // Each instance answers the choice once, with the count its label asks.
    let (document, goal) = case();
    for (choices, code) in [
        // The choice answered once, for no instance: it is asked per row.
        (vec![choose("Ch1", &[], &["G2"])], "AF-EDIT-101"),
        // One row left unanswered.
        (vec![choose("Ch1", &[0], &["G2"])], "AF-EDIT-101"),
        // "1 of 2" asks exactly one.
        (
            vec![
                choose("Ch1", &[0], &["G2", "G3"]),
                choose("Ch1", &[1], &["G3"]),
            ],
            "AF-EDIT-115",
        ),
    ] {
        let mut attempt = document.clone();
        assert_eq!(
            refusal(used(
                &mut attempt,
                &pattern,
                &goal,
                &system(),
                &[each_hazard(&["overheating", "lock-up"])],
                &choices,
            )),
            code,
            "{choices:?}"
        );
    }
}

/// A hollow ball before a choice: optionally, choose m of the
/// alternatives. Left out, the choice is not asked and nothing is built
/// under the Goal; included, the choice is asked once.
#[test]
fn a_hollow_ball_before_a_choice_asks_the_choice_only_where_included() {
    let pattern = variant("pattern-choice-ball.sacm.xmi", |text| {
        text.replace(
            r#"<content><value content="many" /></content>"#,
            r#"<content><value content="optional" /></content>"#,
        )
        .replace(
            r#"      <taggedValue xmi:id="tv_Ch1_label"><key><value content="assuranceForge.gsn.multiplicity.label" /></key><content><value content="ic_Ch1_label" /></content></taggedValue>
"#,
            "",
        )
        .replace(
            r#"      <implementationConstraint xmi:id="ic_Ch1_label">
        <content><value lang="en" content="one per hazard" /><value lang="ja" content="ハザードごとに 1 つ" /></content>
      </implementationConstraint>
"#,
            "",
        )
    });
    let form = pattern_form(&pattern, "en").expect("a form");
    assert_eq!(form.balls.len(), 1);
    assert_eq!(form.balls[0].kind, MultiplicityKind::Optional);
    assert_eq!(form.choices[0].within.as_deref(), Some("Ch1"));
    let hazard = vec![
        ("{system}".to_owned(), "the brake".to_owned()),
        ("{hazard}".to_owned(), "overheating".to_owned()),
    ];
    let left_out = BallAnswer::Optional {
        element: "Ch1".to_owned(),
        within: Vec::new(),
        included: false,
    };
    let (document, goal) = case();
    let mut out = document.clone();
    used(&mut out, &pattern, &goal, &hazard, &[left_out], &[]).expect("built");
    assert!(below(&view(&out, "en"), &goal).is_empty());
    let included = BallAnswer::Optional {
        element: "Ch1".to_owned(),
        within: Vec::new(),
        included: true,
    };
    let mut asked = document.clone();
    assert_eq!(
        refusal(used(
            &mut asked,
            &pattern,
            &goal,
            &hazard,
            std::slice::from_ref(&included),
            &[]
        )),
        "AF-EDIT-101"
    );
    let mut built = document.clone();
    used(
        &mut built,
        &pattern,
        &goal,
        &hazard,
        &[included],
        &[choose("Ch1", &[], &["G3"])],
    )
    .expect("built");
    let built = round_trip(&built);
    assert_eq!(
        below(&view(&built, "en"), &goal),
        ["overheating is mitigated by a safety function."]
    );
}

/// `pattern` with an ACP of `kind` on the first line of `relationship`, as
/// the editor adds one (W34).
fn with_acp(mut pattern: Document, relationship: &str, kind: AcpKind) -> Document {
    let shown = view(&pattern, "en");
    let line = shown
        .edges
        .iter()
        .find(|edge| edge.relationship == relationship)
        .expect("the line")
        .clone();
    let line = Line {
        relationship,
        from: &line.from,
        to: &line.to,
    };
    add_acp(&mut pattern, &shown, line, kind, "Confidence").expect("the ACP");
    pattern
}

#[test]
fn issue_962_a_points_argument_of_each_kind_is_built_with_the_choice_made() {
    for (kind, label) in [
        (AcpKind::Description, "ACP1"),
        (AcpKind::LocalGoal, "ACP1"),
        (AcpKind::Argument, "ACP1[Confidence]"),
    ] {
        // On the line into the choice: on the Goal's inference, whichever
        // alternative it is from.
        let pattern = with_acp(sample("pattern-choice.sacm.xmi"), "I1", kind);
        assert!(
            af_gsn::parameters::check(&pattern, &view(&pattern, "en"))
                .iter()
                .all(|finding| finding.rule != af_gsn::parameters::PatternRule::TopNotOneGoal),
            "{kind:?}: a confidence argument is no top of the pattern's"
        );
        let (mut document, goal) = case();
        used(
            &mut document,
            &pattern,
            &goal,
            &[],
            &[],
            &[choose("Ch1", &[], &["G3"])],
        )
        .expect("built");
        let document = round_trip(&document);
        let shown = view(&document, "en");
        let [acp] = shown.acps.as_slice() else {
            panic!("{kind:?}: {:?}", shown.acps);
        };
        assert_eq!(acp.label, label, "{kind:?}");
        assert_eq!(acp.from, goal);
        assert_eq!(
            acp.to,
            node(&shown, "Analysis shows the system is acceptably safe.").id
        );
        assert!(af_terms::scope::pattern_package_id(&document, &acp.claim).is_none());
        assert_eq!(
            shown.descriptions.len(),
            usize::from(kind == AcpKind::Description)
        );
    }
}

#[test]
fn issue_962_an_alternative_not_chosen_takes_its_points_with_it() {
    let evidence = view(&sample("pattern-choice.sacm.xmi"), "en")
        .edges
        .iter()
        .find(|edge| edge.from == "G3")
        .expect("G3's evidence")
        .relationship
        .clone();
    let pattern = with_acp(
        sample("pattern-choice.sacm.xmi"),
        &evidence,
        AcpKind::Argument,
    );
    for (chosen, points) in [("G3", 1), ("G4", 0)] {
        let (mut document, goal) = case();
        used(
            &mut document,
            &pattern,
            &goal,
            &[],
            &[],
            &[choose("Ch1", &[], &[chosen])],
        )
        .expect("built");
        let document = round_trip(&document);
        assert_eq!(view(&document, "en").acps.len(), points, "{chosen}");
        let packages = document
            .elements()
            .filter(|element| {
                element.kind() == SacmKind::ArgumentPackage
                    && af_terms::scope::pattern_package_id(&document, element.id().as_str())
                        .is_none()
            })
            .count();
        assert_eq!(packages, 1 + points, "{chosen}: no empty package is left");
    }
}

#[test]
fn issue_962_a_second_uses_confidence_package_has_a_name_of_its_own() {
    let pattern = with_acp(sample("pattern-choice.sacm.xmi"), "I1", AcpKind::Argument);
    let (mut document, goal) = case();
    let answer = [choose("Ch1", &[], &["G4"])];
    used(&mut document, &pattern, &goal, &[], &[], &answer).expect("built");
    let below = node(
        &view(&document, "en"),
        "Field experience shows the system is acceptably safe.",
    )
    .id
    .clone();
    let second = used(&mut document, &pattern, &below, &[], &[], &answer).expect("built again");
    assert!(!second.copied, "the copy with its points is found again");
    let shown = view(&round_trip(&document), "en");
    let mut labels: Vec<&str> = shown.acps.iter().map(|acp| acp.label.as_str()).collect();
    labels.sort_unstable();
    assert_eq!(labels, ["ACP1[Confidence]", "ACP2[Confidence-2]"]);
}

#[test]
fn issue_962_a_confidence_package_that_holds_more_is_not_built() {
    let pattern = with_acp(sample("pattern-choice.sacm.xmi"), "I1", AcpKind::Argument);
    let written = xmi::write(&pattern, &WriteOptions::default()).expect("written");
    let name = r#"<name content="Confidence" />"#;
    assert_eq!(written.matches(name).count(), 1, "setup");
    for (what, more) in [
        (
            "a description a use would drop",
            r#"<description xmi:id="d_more"><content><value lang="en" content="Kept." /></content></description>"#,
        ),
        (
            "a second argument",
            r#"<argumentElement xmi:type="sacm:Claim" xmi:id="G9"><name content="G9" /></argumentElement>"#,
        ),
    ] {
        let pattern = strict(
            written
                .replacen(name, &format!("{name}{more}"), 1)
                .as_bytes(),
        );
        assert_eq!(
            pattern_form(&pattern, "en").err().map(Refusal::code),
            Some(if what == "a second argument" {
                "AF-EDIT-098"
            } else {
                "AF-EDIT-100"
            }),
            "{what}"
        );
    }
}

/// #1770: a choice is not built, so an uninstantiated one says nothing of a
/// token of a list left in the line it is on: refused, the case as it was.
#[test]
fn issue_1770_a_token_left_on_a_choices_line_is_refused() {
    let pattern = variant("pattern-choice.sacm.xmi", |text| {
        let mut text = text.to_owned();
        for (from, to) in [
            (
                r#"  <argumentPackage xmi:id="argpkg_choice">"#,
                r#"  <terminologyPackage xmi:id="tp"><name content="Parameters" /><terminologyElement xmi:type="sacm:Term" xmi:id="term_hazard" value="{hazard}" isAbstract="true"><name content="{hazard}" /></terminologyElement></terminologyPackage>
  <argumentPackage xmi:id="argpkg_choice">"#,
            ),
            (r#"xmi:id="Ch1">"#, r#"xmi:id="Ch1" isAbstract="true">"#),
            (r#"xmi:id="G5">"#, r#"xmi:id="G5" isAbstract="true">"#),
            ("Bench tests pass.", "Bench tests show {hazard} is handled."),
            (
                r#"<name content="I1" />"#,
                r#"<name content="I1" /><description xmi:id="d_I1"><content><value lang="en" content="Coverage of {hazard}." /></content></description>"#,
            ),
        ] {
            assert_eq!(text.matches(from).count(), 1, "setup: {from}");
            text = text.replace(from, to);
        }
        let end = text.find("Bench tests show").expect("setup");
        let close =
            end + text[end..].find("</description>").expect("setup") + "</description>".len();
        text.insert_str(close, r#"<taggedValue xmi:id="tv_G5_ball"><key><value content="assuranceForge.gsn.multiplicity" /></key><content><value content="many" /></content></taggedValue>"#);
        text
    });
    assert_eq!(
        pattern_form(&pattern, "en").map(|_| ()),
        Err(Refusal::PatternLine)
    );
    let (mut document, goal) = case();
    let before = document.clone();
    let row = |hazard: &str| vec![("{hazard}".to_owned(), hazard.to_owned())];
    let balls = [BallAnswer::Many {
        element: "G5".to_owned(),
        within: Vec::new(),
        instances: vec![row("fire"), row("flood")],
    }];
    let choices = [choose("Ch1", &[], &["G2"])];
    assert_eq!(
        refusal(used(&mut document, &pattern, &goal, &[], &balls, &choices)),
        "AF-EDIT-145"
    );
    assert_eq!(document, before);
}

/// #1770, item 3: an alternative chosen and then left out by the ball on its
/// own line is not built, so it does not count towards "m of n".
#[test]
fn issue_1770_an_alternative_left_out_does_not_count() {
    let ball = |kind: &str, bound: &str| {
        variant("pattern-choice.sacm.xmi", |text| {
            text.replace(
                r#"<description xmi:id="d_G2">"#,
                &format!(
                    r#"<taggedValue xmi:id="tv_G2_multiplicity"><key><value content="assuranceForge.gsn.multiplicity" /></key><content><value content="{kind}" /></content></taggedValue>
      <description xmi:id="d_G2">"#
                ),
            )
            .replace(r#"content="1 of 3""#, &format!(r#"content="{bound} of 3""#))
            .replace(
                r#"<key><value content="upperBound" /></key><content><value content="1" />"#,
                &format!(
                    r#"<key><value content="upperBound" /></key><content><value content="{bound}" />"#
                ),
            )
        })
    };
    let hollow = |included: bool| BallAnswer::Optional {
        element: "G2".to_owned(),
        within: Vec::new(),
        included,
    };
    let (document, goal) = case();
    let attempt = |pattern: &Document, balls: &[BallAnswer], chosen: &[&str]| {
        let mut document = document.clone();
        used(
            &mut document,
            pattern,
            &goal,
            &[],
            balls,
            &[choose("Ch1", &[], chosen)],
        )
        .map(|_| {
            let shown = view(&document, "en");
            let mut built: Vec<String> = below(&shown, &goal)
                .into_iter()
                .map(str::to_owned)
                .collect();
            built.sort();
            built
        })
    };
    let [testing, analysis, field] = [
        "Testing shows the system is acceptably safe.",
        "Analysis shows the system is acceptably safe.",
        "Field experience shows the system is acceptably safe.",
    ];
    let one = ball("optional", "1");
    let two = ball("optional", "2");
    // Short of the count because of it.
    assert_eq!(
        refusal(attempt(&one, &[hollow(false)], &["G2"])),
        "AF-EDIT-115"
    );
    assert_eq!(
        refusal(attempt(&two, &[hollow(false)], &["G2", "G3"])),
        "AF-EDIT-115"
    );
    assert_eq!(
        attempt(&two, &[hollow(true)], &["G2", "G3"]).expect("built"),
        [analysis, testing]
    );
    // As many as the count without it.
    assert_eq!(
        attempt(&two, &[hollow(false)], &["G2", "G3", "G4"]).expect("built"),
        [analysis, field]
    );
    // A list with no instance builds none either; one with two is one
    // alternative.
    let many = ball("many", "1");
    let rows = |rows: usize| BallAnswer::Many {
        element: "G2".to_owned(),
        within: Vec::new(),
        instances: vec![Vec::new(); rows],
    };
    assert_eq!(refusal(attempt(&many, &[rows(0)], &["G2"])), "AF-EDIT-115");
    assert_eq!(
        attempt(&many, &[rows(2)], &["G2"]).expect("built"),
        [testing, testing]
    );
}

/// #1770, item 3, for a choice asked once per instance of a solid ball: each
/// instance's own answer says which of its alternatives are left out.
#[test]
fn issue_1770_an_alternative_left_out_is_counted_per_instance() {
    let pattern = variant("pattern-choice-nested.sacm.xmi", |text| {
        let from = r#"<description xmi:id="d_G3">"#;
        assert_eq!(text.matches(from).count(), 1, "setup");
        text.replace(
            from,
            &format!(
                r#"<taggedValue xmi:id="tv_G3_ball"><key><value content="assuranceForge.gsn.multiplicity" /></key><content><value content="optional" /></content></taggedValue>{from}"#
            ),
        )
    });
    let (document, goal) = case();
    let attempt = |first: bool, second: bool| {
        let hollow = |row: usize, included: bool| BallAnswer::Optional {
            element: "G3".to_owned(),
            within: vec![row],
            included,
        };
        let mut document = document.clone();
        used(
            &mut document,
            &pattern,
            &goal,
            &system(),
            &[
                hazards(&["overheating", "lock-up"]),
                hollow(0, first),
                hollow(1, second),
            ],
            &[
                choose("Ch1", &[0], &["G3", "G4"]),
                choose("Ch2", &[0], &["G5"]),
                choose("Ch1", &[1], &["G3"]),
            ],
        )
        .map(|_| document)
    };
    let built = attempt(false, true).expect("one of two for each");
    let shown = view(&built, "en");
    let of = |hazard: &str| {
        let goal = node(&shown, &format!("{hazard} is acceptably managed."));
        below(&shown, &goal.id)
    };
    assert_eq!(
        of("overheating"),
        ["overheating is mitigated by a safety function."]
    );
    assert_eq!(of("lock-up"), ["lock-up is eliminated by design."]);
    for (first, second) in [(true, true), (false, false), (true, false)] {
        assert_eq!(refusal(attempt(first, second)), "AF-EDIT-115");
    }
}
