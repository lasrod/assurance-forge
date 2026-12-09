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
    AddError, BallAnswer, ChoiceAnswer, PatternUse, Refusal, new_case, pattern_form, use_pattern,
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
    // G5-Q1, undecided: a ball on the line into the choice.
    let ball_into = variant("pattern-choice.sacm.xmi", |text| {
        text.replace(
            r#"<taggedValue xmi:id="tv_Ch1_upper">"#,
            r#"<taggedValue xmi:id="tv_Ch1_multiplicity"><key><value content="assuranceForge.gsn.multiplicity" /></key><content><value content="many" /></content></taggedValue>
      <taggedValue xmi:id="tv_Ch1_upper">"#,
        )
    });
    assert_eq!(
        pattern_form(&ball_into, "en").map(|_| ()),
        Err(Refusal::PatternNotBuilt)
    );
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
