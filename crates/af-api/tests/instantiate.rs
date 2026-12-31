//! Instantiate… through the contract (pattern templates plan, T10; TP17;
//! W90): the form a branch drawn with pattern notation asks, the preview and
//! the use as one command and one undo step, on the 99-command argument
//! drawn in a case (`pattern.sacm.xmi`); and the same use proposed by an
//! agent and accepted as any proposal is.

use af_agent::{Answer, Request};
use af_api::contract::{
    EditResult, InstantiateFormResult, MultiplicityKind, OpenResult, PatternBall, PatternPreview,
    PatternUseAsk, PatternValue,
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

fn opened(core: &mut Core) {
    assert!(
        matches!(
            core.open(testdata("pattern.sacm.xmi").as_bytes()),
            OpenResult::Opened { .. }
        ),
        "setup"
    );
}

fn value(token: &str, value: &str) -> PatternValue {
    PatternValue {
        token: token.to_owned(),
        value: value.to_owned(),
    }
}

/// The answers for `open_case`: one threat, one test, no files claim.
fn balls() -> Vec<PatternBall> {
    vec![
        PatternBall::Many {
            element: "G2".to_owned(),
            within: Vec::new(),
            instances: vec![vec![value("{command}", "open_case")]],
        },
        PatternBall::Many {
            element: "C2".to_owned(),
            within: vec![0],
            instances: vec![Vec::new()],
        },
        PatternBall::Optional {
            element: "G4".to_owned(),
            within: vec![0],
            included: false,
        },
        PatternBall::Many {
            element: "Sn1".to_owned(),
            within: vec![0],
            instances: vec![Vec::new()],
        },
    ]
}

fn ask(goal: &str) -> PatternUseAsk {
    PatternUseAsk {
        goal: Some(goal.to_owned()),
        values: Vec::new(),
        balls: balls(),
        choices: Vec::new(),
        take_statement: false,
        instantiate: true,
    }
}

#[test]
fn the_branch_is_asked_previewed_and_instantiated_as_one_undo_step() {
    let mut core = Core::new(fonts(), Style::default(), "en");
    opened(&mut core);
    let InstantiateFormResult::Form { goal, form } = core.instantiate_form("G2") else {
        panic!("a form");
    };
    assert_eq!(goal, "G1");
    assert_eq!(form.identifier, "G1");
    assert_eq!(form.version, "1");
    let balls: Vec<(&str, MultiplicityKind)> = form
        .balls
        .iter()
        .map(|ball| (ball.element.as_str(), ball.kind))
        .collect();
    assert_eq!(
        balls,
        [
            ("G2", MultiplicityKind::Many),
            ("C2", MultiplicityKind::Many),
            ("Sn1", MultiplicityKind::Many),
            ("G4", MultiplicityKind::Optional),
        ]
    );
    let revision = core.revision();
    let before = core.outline().expect("open").rows.len();

    // The preview: G1's branch as the use would leave it, nothing changed.
    let PatternPreview::Preview { added, changed, .. } = core.pattern_preview("", &ask(&goal))
    else {
        panic!("a preview");
    };
    // S1, C1, and open_case's G2, C2, G3 and Sn1: every one new.
    assert_eq!(added.len(), 6);
    assert!(changed.is_empty());
    assert_eq!(core.revision(), revision);

    // The use: one change, the pattern listed under Patterns.
    let result = core.use_pattern("", &ask(&goal), revision);
    assert!(matches!(result, EditResult::Applied { .. }), "{result:?}");
    assert_eq!(core.revision(), revision + 1);
    assert_eq!(
        core.packages()
            .iter()
            .filter(|package| package.pattern && package.kind == "AssuranceCasePackage")
            .count(),
        1
    );
    let statements: Vec<String> = core
        .outline()
        .expect("open")
        .rows
        .iter()
        .filter_map(|row| row.statement.clone())
        .collect();
    assert!(
        statements
            .iter()
            .any(|text| text == "open_case checks its arguments and acts only on the open case."),
        "{statements:?}"
    );
    assert!(statements.iter().all(|text| !text.contains('{')));

    // One undo takes back the use and the move.
    assert!(matches!(core.undo(), EditResult::Applied { .. }));
    assert_eq!(core.outline().expect("open").rows.len(), before);
    assert!(core.packages().iter().all(|package| !package.pattern));
}

#[test]
fn what_cannot_be_instantiated_is_refused_with_its_code() {
    let mut core = Core::without_fonts(Style::default(), "en");
    assert_eq!(
        core.instantiate_form("G2"),
        InstantiateFormResult::Refused {
            code: "AF-EDIT-007".to_owned(),
            line: None,
        }
    );
    assert!(matches!(
        core.open(testdata("sample.sacm.xmi").as_bytes()),
        OpenResult::Opened { .. }
    ));
    let first = core.outline().expect("open").rows[0].id.clone();
    assert_eq!(
        core.instantiate_form(&first),
        InstantiateFormResult::Refused {
            code: "AF-EDIT-123".to_owned(),
            line: None,
        }
    );
}

fn context() -> AgentContext<'static> {
    AgentContext {
        answerer: "file-1",
        case: "pattern.sacm",
        client: Some("Claude Code"),
        session: "s1",
        at: 1_764_000_000_000.0,
        mode: af_agent::modes::FILE,
    }
}

#[test]
fn an_agent_proposes_instantiate_which_is_accepted_as_any_proposal() {
    let mut core = Core::without_fonts(Style::default(), "en");
    opened(&mut core);
    let Ok(Answer::Overview(overview)) = core.answer(Request::CaseOverview, context()) else {
        panic!("overview");
    };
    let command = serde_json::json!({
        "command": "instantiate",
        "element": "G2",
        "values": [],
        "balls": [
            { "ball": "many", "element": "G2", "instances": [[{ "token": "{command}", "value": "open_case" }]] },
            { "ball": "many", "element": "C2", "within": [0], "instances": [[]] },
            { "ball": "optional", "element": "G4", "within": [0], "included": false },
            { "ball": "many", "element": "Sn1", "within": [0], "instances": [[]] }
        ],
        "language": "en"
    });
    let proposed = core.answer(
        Request::Propose(af_agent::ProposeRequest {
            commands: vec![af_agent::ProposedCommand(
                command.as_object().cloned().unwrap_or_default(),
            )],
            answers: Vec::new(),
            state: overview.of.state,
            preview: Some(false),
            reviewer: None,
            after: None,
            new_pattern: None,
            why: None,
        }),
        context(),
    );
    let Ok(Answer::Proposed(filed)) = proposed else {
        panic!("{proposed:?}");
    };
    let id = filed.proposal.expect("filed");
    // Nothing is applied until the user accepts.
    assert!(core.packages().iter().all(|package| !package.pattern));
    let review = core.review().expect("a review");
    let change = &review.proposals[0].changes[0];
    assert_eq!(change.command, "instantiate");
    assert_eq!(
        change.pattern_instances,
        [vec![value("{command}", "open_case")], vec![], vec![]]
    );
    assert!(matches!(
        core.accept_proposal(&id, None, None, 1_764_000_000_001.0),
        EditResult::Applied { .. }
    ));
    assert_eq!(
        core.packages()
            .iter()
            .filter(|package| package.pattern && package.kind == "AssuranceCasePackage")
            .count(),
        1
    );
}
