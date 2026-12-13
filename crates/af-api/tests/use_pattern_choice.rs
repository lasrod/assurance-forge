//! Use pattern… with a choice, through the contract (pattern templates
//! plan, T9; R37 and W81 of the mapping record): the form asks each choice
//! by its alternatives, where it is; the preview and the use build the
//! alternatives chosen and no diamond, one undo step; a count the label
//! does not allow is refused with AF-EDIT-115. An agent proposes the same
//! use with `choices`, kept in a review report of version 7 and a recovery
//! copy of version 10, which an older version is not read with.

use af_agent::{Answer, ProposeRequest, Request};
use af_api::contract::{
    EditResult, NodeKind, OpenResult, PatternBall, PatternChoice, PatternFormResult,
    PatternPreview, PatternUseAsk, PatternValue, RecoveryCopy, ReviewOpened, ReviewWrite,
};
use af_api::{AgentContext, Core};
use af_layout::{Fonts, Style};

fn testdata(name: &str) -> String {
    let path = format!("{}/../../testdata/sacm/{name}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"))
}

fn fonts() -> Fonts {
    let font = |name: &str| {
        let path = format!("{}/../../testdata/fonts/{name}", env!("CARGO_MANIFEST_DIR"));
        std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"))
    };
    Fonts::new(
        font("IBMPlexSans-Regular.ttf"),
        font("IBMPlexSans-SemiBold.ttf"),
        font("AFTestSansJP-Regular.ttf"),
        font("AFTestSansJP-SemiBold.ttf"),
        font("IBMPlexMono-Regular.ttf"),
    )
    .unwrap_or_else(|error| panic!("setup: {error:?}"))
}

/// A new case with the fonts, open, and the SACM id of its G1.
fn drawn_case() -> (Core, String) {
    let mut core = Core::new(fonts(), Style::default(), "en");
    assert!(
        matches!(
            core.new_case("Brake case", "Main argument"),
            OpenResult::Opened { .. }
        ),
        "setup"
    );
    let goal = core
        .outline()
        .expect("open")
        .rows
        .first()
        .map(|row| row.id.clone())
        .expect("G1");
    (core, goal)
}

fn value(token: &str, value: &str) -> PatternValue {
    PatternValue {
        token: token.to_owned(),
        value: value.to_owned(),
    }
}

fn choose(element: &str, within: &[u32], chosen: &[&str]) -> PatternChoice {
    PatternChoice {
        element: element.to_owned(),
        within: within.to_vec(),
        chosen: chosen.iter().map(|each| (*each).to_owned()).collect(),
    }
}

/// Two hazards: overheating eliminated by design, lock-up mitigated by a
/// safety function shown by testing and field experience.
fn nested_ask(goal: &str) -> PatternUseAsk {
    PatternUseAsk {
        goal: Some(goal.to_owned()),
        values: vec![value("{system}", "the brake")],
        balls: vec![PatternBall::Many {
            element: "G2".to_owned(),
            within: Vec::new(),
            instances: vec![
                vec![value("{hazard}", "overheating")],
                vec![value("{hazard}", "lock-up")],
            ],
        }],
        choices: vec![
            choose("Ch1", &[0], &["G3"]),
            choose("Ch1", &[1], &["G4"]),
            choose("Ch2", &[1], &["G5", "G7"]),
        ],
        take_statement: true,
        instantiate: false,
    }
}

#[test]
fn the_form_asks_each_choice_by_its_alternatives_where_it_is() {
    let (core, _) = drawn_case();
    let PatternFormResult::Form { form } = core.pattern_form(&testdata("pattern-choice.sacm.xmi"))
    else {
        panic!("a form: T9 lifts AF-EDIT-100 for a choice");
    };
    let [choice] = form.choices.as_slice() else {
        panic!("{:?}", form.choices);
    };
    assert_eq!(
        (
            choice.element.as_str(),
            choice.goal.as_str(),
            choice.label.as_deref(),
            choice.bound
        ),
        ("Ch1", "G1", Some("1 of 3"), Some(1))
    );
    let alternatives: Vec<&str> = choice
        .alternatives
        .iter()
        .map(|each| each.identifier.as_str())
        .collect();
    assert_eq!(alternatives, ["G2", "G3", "G4"]);

    let PatternFormResult::Form { form } =
        core.pattern_form(&testdata("pattern-choice-nested.sacm.xmi"))
    else {
        panic!("a form");
    };
    // Element, bound, within and alternative.
    type Asked<'a> = (&'a str, Option<u32>, Option<&'a str>, Option<&'a str>);
    let choices: Vec<Asked> = form
        .choices
        .iter()
        .map(|choice| {
            (
                choice.element.as_str(),
                choice.bound,
                choice.within.as_deref(),
                choice.alternative.as_deref(),
            )
        })
        .collect();
    assert_eq!(
        choices,
        [
            ("Ch1", Some(1), Some("G2"), None),
            ("Ch2", None, Some("Ch1"), Some("G4"))
        ]
    );
    assert_eq!(form.balls[0].alternative, None);
}

#[test]
fn a_use_with_choices_is_previewed_and_used_as_one_undo_step() {
    let (mut core, goal) = drawn_case();
    let text = testdata("pattern-choice-nested.sacm.xmi");
    let revision = core.revision();
    let PatternPreview::Preview { diagram, .. } = core.pattern_preview(&text, &nested_ask(&goal))
    else {
        panic!("a preview");
    };
    // G1, S1; overheating: G2, G3, Sn1; lock-up: G2, G4, G5, G7; no choice.
    assert_eq!(diagram.nodes.len(), 9);
    assert!(
        diagram
            .nodes
            .iter()
            .all(|node| node.kind != NodeKind::Choice)
    );
    assert_eq!(core.revision(), revision);
    // A count the label does not allow: refused, the preview as the use.
    let mut two = nested_ask(&goal);
    two.choices[0].chosen = vec!["G3".to_owned(), "G4".to_owned()];
    let refused = "AF-EDIT-115".to_owned();
    assert_eq!(
        core.pattern_preview(&text, &two),
        PatternPreview::Refused {
            code: refused.clone()
        }
    );
    assert_eq!(
        core.use_pattern(&text, &two, revision),
        EditResult::Refused { code: refused }
    );
    // A choice unanswered: the answers are not those asked.
    let mut unanswered = nested_ask(&goal);
    unanswered.choices.pop();
    assert_eq!(
        core.use_pattern(&text, &unanswered, revision),
        EditResult::Refused {
            code: "AF-EDIT-101".to_owned()
        }
    );
    assert!(matches!(
        core.use_pattern(&text, &nested_ask(&goal), revision),
        EditResult::Applied { .. }
    ));
    let drawn = core.diagram().expect("drawn").diagram;
    assert_eq!(drawn.nodes.len(), 9);
    assert!(core.history().can_undo);
    assert!(matches!(core.undo(), EditResult::Applied { .. }));
    assert_eq!(core.outline().expect("open").rows.len(), 1);
}

#[test]
fn an_ask_with_no_choices_reads_as_before_t9() {
    // The interface's ask from before T9 has no `choices`: read as none.
    let ask: PatternUseAsk = serde_json::from_value(serde_json::json!({
        "goal": null, "values": [], "balls": [], "takeStatement": true
    }))
    .expect("read");
    assert!(ask.choices.is_empty());
}

fn context() -> AgentContext<'static> {
    AgentContext {
        answerer: "file-1",
        case: "brake.sacm",
        client: Some("Claude Code"),
        session: "s1",
        at: 1_764_000_000_000.0,
        mode: af_agent::modes::FILE,
    }
}

fn written(core: &Core) -> serde_json::Value {
    let ReviewWrite::Written { json, .. } = core.write_review("brake.sacm", 1_764_000_000_009.0)
    else {
        panic!("not written");
    };
    serde_json::from_str(&json).unwrap_or_else(|error| panic!("{error}"))
}

fn proposed(core: &mut Core, command: &serde_json::Value) -> Result<Answer, af_agent::Refusal> {
    let Ok(Answer::Overview(overview)) = core.answer(Request::CaseOverview, context()) else {
        panic!("overview");
    };
    core.answer(
        Request::Propose(ProposeRequest {
            commands: vec![af_agent::ProposedCommand(
                command.as_object().cloned().unwrap_or_default(),
            )],
            answers: None,
            state: overview.of.state,
            preview: Some(false),
            reviewer: None,
            after: None,
            new_pattern: None,
            why: None,
        }),
        context(),
    )
}

#[test]
fn an_agent_proposes_a_use_with_choices_kept_in_report_7_and_recovery_10() {
    let (mut core, goal) = drawn_case();
    // A use with no choice: the report as before, version 5.
    let plain = serde_json::json!({
        "command": "usePattern", "pattern": testdata("pattern-use.sacm.xmi"),
        "goal": null, "package": null,
        "values": [{ "token": "{list}", "value": "the shell's command table" }],
        "balls": [
            { "ball": "optional", "element": "A1", "included": false },
            { "ball": "many", "element": "G2", "instances": [[{ "token": "{command}", "value": "open_case" }]] }
        ],
        "takeStatement": true, "language": "en"
    });
    assert!(matches!(
        proposed(&mut core, &plain),
        Ok(Answer::Proposed(_))
    ));
    assert_eq!(written(&core)["version"], 5);
    // The input `propose` takes: `choices`, each with the alternatives kept
    // and `within` as a ball's.
    let command = serde_json::json!({
        "command": "usePattern",
        "pattern": testdata("pattern-choice-nested.sacm.xmi"),
        "goal": goal, "package": null,
        "values": [{ "token": "{system}", "value": "the brake" }],
        "balls": [{ "ball": "many", "element": "G2", "instances": [
            [{ "token": "{hazard}", "value": "overheating" }],
            [{ "token": "{hazard}", "value": "lock-up" }]
        ] }],
        "choices": [
            { "element": "Ch1", "within": [0], "chosen": ["G3"] },
            { "element": "Ch1", "within": [1], "chosen": ["G4"] },
            { "element": "Ch2", "within": [1], "chosen": ["G5", "G7"] }
        ],
        "takeStatement": true, "language": "en"
    });
    // Two of "1 of 2": refused, with the code.
    let mut wrong = command.clone();
    wrong["choices"][0]["chosen"] = serde_json::json!(["G3", "G4"]);
    let refused = proposed(&mut core, &wrong);
    assert!(
        format!("{refused:?}").contains("AF-EDIT-115"),
        "{refused:?}"
    );
    let Ok(Answer::Proposed(filed)) = proposed(&mut core, &command) else {
        panic!("filed");
    };
    let id = filed.proposal.expect("filed");
    assert_eq!(core.outline().expect("open").rows.len(), 1, "not applied");

    // What a build before T9 cannot read: version 7.
    let report = written(&core);
    assert_eq!(report["version"], 7, "{report}");
    let bytes = serde_json::to_vec(&report).unwrap_or_default();
    let mut older = report.clone();
    older["version"] = serde_json::json!(6);
    let older = serde_json::to_vec(&older).unwrap_or_default();
    let RecoveryCopy::Keep { copy, .. } = core.recovery_copy("brake.sacm", 1.0) else {
        panic!("no copy");
    };
    let envelope: serde_json::Value =
        serde_json::from_str(&copy).unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(envelope["version"], 10, "{envelope}");
    // No older version is read with it, whichever else its review would fit.
    for version in 1..10 {
        let mut older_copy = envelope.clone();
        older_copy["version"] = serde_json::json!(version);
        let (mut again, _) = drawn_case();
        assert!(
            !matches!(
                again.restore(older_copy.to_string().as_bytes()),
                EditResult::Applied { .. } | EditResult::Reviewed { .. }
            ),
            "a version {version} copy restored with a use answering a choice"
        );
    }
    let (mut again, _) = drawn_case();
    assert!(matches!(
        again.restore(copy.as_bytes()),
        EditResult::Applied { .. } | EditResult::Reviewed { .. }
    ));
    assert!(
        again
            .review()
            .expect("a review")
            .proposals
            .iter()
            .any(|proposal| proposal.id == id)
    );

    assert!(matches!(
        core.accept_proposal(&id, None, None, 1_764_000_000_001.0),
        EditResult::Applied { .. }
    ));
    // G1, S1; overheating: G2, G3, Sn1; lock-up: G2, G4, G5, G7.
    assert_eq!(core.outline().expect("open").rows.len(), 9);
    // Read back whole against the case it is of; refused as version 6.
    let ReviewOpened::Opened { .. } = core.open_review(&bytes, 2.0) else {
        panic!("not read back");
    };
    assert!(
        !matches!(core.open_review(&older, 3.0), ReviewOpened::Opened { .. }),
        "a version 6 report read with a use answering a choice"
    );
}

/// G5-Q1 (decided 13 December 2026, option a): a ball on the line into a
/// choice, through the contract. The form names the ball by the Goal above
/// the choice (`choice`), the choice inside it; the preview and the use
/// build, for each instance, the alternative chosen, one undo step; an agent
/// proposes the same use.
#[test]
fn a_ball_before_a_choice_is_asked_previewed_used_and_proposed() {
    let (mut core, goal) = drawn_case();
    let text = testdata("pattern-choice-ball.sacm.xmi");
    let PatternFormResult::Form { form } = core.pattern_form(&text) else {
        panic!("a form: G5-Q1 lifts AF-EDIT-100 for a ball before a choice");
    };
    let [ball] = form.balls.as_slice() else {
        panic!("{:?}", form.balls);
    };
    assert_eq!(
        (
            ball.element.as_str(),
            ball.identifier.as_str(),
            ball.choice.as_deref(),
            ball.label.as_deref()
        ),
        ("Ch1", "", Some("G1"), Some("one per hazard"))
    );
    assert_eq!(form.choices[0].within.as_deref(), Some("Ch1"));
    let ask = PatternUseAsk {
        goal: Some(goal.clone()),
        values: vec![value("{system}", "the brake")],
        balls: vec![PatternBall::Many {
            element: "Ch1".to_owned(),
            within: Vec::new(),
            instances: vec![
                vec![value("{hazard}", "overheating")],
                vec![value("{hazard}", "lock-up")],
            ],
        }],
        choices: vec![choose("Ch1", &[0], &["G2"]), choose("Ch1", &[1], &["G3"])],
        take_statement: true,
        instantiate: false,
    };
    let revision = core.revision();
    let PatternPreview::Preview { diagram, .. } = core.pattern_preview(&text, &ask) else {
        panic!("a preview");
    };
    // G1; overheating: G2 and Sn1; lock-up: G3; no choice.
    assert_eq!(diagram.nodes.len(), 4);
    assert!(
        diagram
            .nodes
            .iter()
            .all(|node| node.kind != NodeKind::Choice)
    );
    assert_eq!(core.revision(), revision);
    assert!(matches!(
        core.use_pattern(&text, &ask, revision),
        EditResult::Applied { .. }
    ));
    assert_eq!(core.diagram().expect("drawn").diagram.nodes.len(), 4);
    assert!(matches!(core.undo(), EditResult::Applied { .. }));
    assert_eq!(core.outline().expect("open").rows.len(), 1);

    // An agent's `propose` takes the same use.
    let command = serde_json::json!({
        "command": "usePattern", "pattern": text,
        "goal": goal, "package": null,
        "values": [{ "token": "{system}", "value": "the brake" }],
        "balls": [{ "ball": "many", "element": "Ch1", "instances": [
            [{ "token": "{hazard}", "value": "overheating" }],
            [{ "token": "{hazard}", "value": "lock-up" }]
        ] }],
        "choices": [
            { "element": "Ch1", "within": [0], "chosen": ["G2"] },
            { "element": "Ch1", "within": [1], "chosen": ["G3"] }
        ],
        "takeStatement": true, "language": "en"
    });
    let Ok(Answer::Proposed(filed)) = proposed(&mut core, &command) else {
        panic!("filed");
    };
    assert!(filed.proposal.is_some());
}
