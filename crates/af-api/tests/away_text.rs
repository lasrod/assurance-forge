//! An away element's own text cleared through the core, as the Problems
//! panel and an agent ask (W95, #742): AF-GSN-015 offers the repair, which
//! is one undo step; the file written reads back strictly with no
//! diagnostic, and the problem is gone.

use af_agent::{Answer, Request};
use af_api::contract::{EditResult, OpenResult, ProblemRepair, WriteResult};
use af_api::{AgentContext, Core};
use af_layout::Style;
use sacm::xmi::{self, Mode, ReadOptions};

const AWAY: &str = "away_solution";

fn sample() -> Core {
    let path = format!(
        "{}/../../testdata/sacm/modular-checks.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"));
    let mut core = Core::without_fonts(Style::default(), "en");
    assert!(
        matches!(core.open(&bytes), OpenResult::Opened { .. }),
        "setup"
    );
    core
}

fn written(core: &mut Core) -> String {
    match core.write() {
        WriteResult::Written { xmi, .. } => xmi,
        other => panic!("{other:?}"),
    }
}

fn applied(result: EditResult) {
    assert!(matches!(result, EditResult::Applied { .. }), "{result:?}");
}

/// The codes of the open case's problems, in order.
fn codes(core: &mut Core) -> Vec<String> {
    core.problems()
        .expect("open")
        .problems
        .into_iter()
        .map(|problem| problem.code)
        .collect()
}

/// The repairs AF-GSN-015 offers at the away solution.
fn offered(core: &mut Core) -> Vec<ProblemRepair> {
    core.problems()
        .expect("open")
        .problems
        .into_iter()
        .find(|problem| {
            problem.code == "AF-GSN-015" && problem.elements.iter().any(|at| at.id == AWAY)
        })
        .map(|problem| problem.repairs)
        .unwrap_or_else(|| panic!("setup: AF-GSN-015 at {AWAY}"))
}

#[test]
fn issue_742_af_gsn_015_is_repaired_in_one_undo_step_and_reads_back_strictly() {
    let mut core = sample();
    let before = written(&mut core);
    let problems_before = codes(&mut core);
    assert_eq!(
        offered(&mut core),
        [ProblemRepair::ClearAwayText {
            element: AWAY.to_owned(),
            refusal: None,
        }]
    );
    let revision = core.revision();
    applied(core.clear_away_text(AWAY, revision));
    assert_eq!(core.revision(), revision + 1, "one revision");

    // AF-GSN-015 gone, the rest as it was.
    let mut expected = problems_before.clone();
    expected.retain(|code| code != "AF-GSN-015");
    assert_eq!(codes(&mut core), expected);
    assert!(problems_before.iter().any(|code| code == "AF-GSN-015"));

    // Written, it reads back strictly with no diagnostic and holds none of
    // the away solution's own text.
    let xmi = written(&mut core);
    let read = xmi::read(
        xmi.as_bytes(),
        &ReadOptions::default().with_mode(Mode::Strict),
    )
    .unwrap_or_else(|error| panic!("a strict read refused it: {error:?}"));
    assert!(read.diagnostics().is_empty(), "{:?}", read.diagnostics());
    assert!(
        !xmi.contains("d_away_solution") && !xmi.contains("Sn9"),
        "{xmi}"
    );
    assert!(!xmi.contains("2025 edition"), "{xmi}");

    // One undo step puts it back, to the byte.
    applied(core.undo());
    assert_eq!(written(&mut core), before);
    assert!(codes(&mut core).iter().any(|code| code == "AF-GSN-015"));
}

#[test]
fn issue_742_a_repair_of_an_earlier_revision_or_of_no_away_element_is_refused() {
    let mut core = sample();
    let revision = core.revision();
    let refused = |result: EditResult, code: &str| match result {
        EditResult::Refused { code: given } => assert_eq!(given, code),
        other => panic!("not refused: {other:?}"),
    };
    refused(core.clear_away_text(AWAY, revision + 1), "AF-EDIT-009");
    refused(core.clear_away_text("G1", revision), "AF-EDIT-011");
    // The away context repeats its context exactly, and has nothing that
    // differs; its own copy is cleared all the same, and nothing drawn
    // changes. Cleared again, nothing changes.
    applied(core.clear_away_text("away_context", revision));
    let revision = core.revision();
    assert!(matches!(
        core.clear_away_text("away_context", revision),
        EditResult::Unchanged
    ));
    assert_eq!(core.revision(), revision);
}

fn context() -> AgentContext<'static> {
    AgentContext {
        answerer: "file-1",
        case: "case.sacm.xmi",
        client: Some("Claude Code"),
        session: "s1",
        at: 1_764_000_000_000.0,
        mode: af_agent::modes::FILE,
    }
}

/// An agent proposes `clearAwayText`; accepted, it is applied as the
/// Problems panel's repair is.
#[test]
fn issue_742_an_agent_proposes_clear_away_text() {
    let mut core = sample();
    let state = match core.answer(Request::CaseOverview, context()) {
        Ok(Answer::Overview(overview)) => overview.of.state,
        other => panic!("{other:?}"),
    };
    let commands = [serde_json::json!({ "command": "clearAwayText", "element": AWAY })]
        .iter()
        .filter_map(|command| command.as_object().cloned())
        .map(af_agent::ProposedCommand)
        .collect();
    let answer = core.answer(
        Request::Propose(af_agent::ProposeRequest {
            commands,
            answers: None,
            state,
            preview: Some(false),
            reviewer: None,
            after: None,
            new_pattern: None,
            why: None,
        }),
        context(),
    );
    let Ok(Answer::Proposed(filed)) = answer else {
        panic!("{answer:?}");
    };
    let id = filed.proposal.expect("filed");
    applied(core.accept_proposal(&id, None, None, 1_764_000_000_001.0));
    assert!(!codes(&mut core).iter().any(|code| code == "AF-GSN-015"));
}
