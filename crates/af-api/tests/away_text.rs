//! An away element's own text cleared through the core, as the Problems
//! panel and an agent ask (W95, #742): AF-GSN-015 offers the repair, which
//! is one undo step; the file written reads back strictly with no
//! diagnostic, and the problem is gone.

use af_agent::{Answer, Request};
use af_api::contract::{
    ArgumentValue, EditResult, ElementKind, OpenResult, ProblemRepair, WriteResult,
};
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

/// An agent's proposal of `clearAwayText` on `element`, filed.
fn proposed(core: &mut Core, element: &str) -> Result<Answer, af_agent::Refusal> {
    proposed_with(
        core,
        &[serde_json::json!({ "command": "clearAwayText", "element": element })],
        None,
    )
}

/// An agent's proposal of `commands`, built on the proposal `after`, filed.
fn proposed_with(
    core: &mut Core,
    commands: &[serde_json::Value],
    after: Option<&str>,
) -> Result<Answer, af_agent::Refusal> {
    let state = match core.answer(Request::CaseOverview, context()) {
        Ok(Answer::Overview(overview)) => overview.of.state,
        other => panic!("{other:?}"),
    };
    let commands = commands
        .iter()
        .filter_map(|command| command.as_object().cloned())
        .map(af_agent::ProposedCommand)
        .collect();
    core.answer(
        Request::Propose(af_agent::ProposeRequest {
            commands,
            answers: Vec::new(),
            state,
            preview: Some(false),
            reviewer: None,
            after: after.map(str::to_owned),
            new_pattern: None,
            why: None,
        }),
        context(),
    )
}

/// The id of the proposal `answer` filed.
fn filed(answer: Result<Answer, af_agent::Refusal>) -> String {
    match answer {
        Ok(Answer::Proposed(filed)) => filed.proposal.expect("filed"),
        other => panic!("not filed: {other:?}"),
    }
}

/// A file of `testdata/sacm`.
fn testdata(name: &str) -> String {
    let path = format!("{}/../../testdata/sacm/{name}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"))
}

/// linked-case.sacm.xmi with an own name on `away_SG1`, opened, and
/// linked-steering.sacm.xmi read beside it.
fn linked_case_read() -> Core {
    let case = testdata("linked-case.sacm.xmi").replace(
        "<name content=\"\" />\n      <citedElement href=\"linked-steering.sacm.xmi#SG1\" />",
        "<name content=\"BrakesSafe\" />\n      <citedElement href=\"linked-steering.sacm.xmi#SG1\" />",
    );
    assert!(case.contains("BrakesSafe"), "setup");
    let mut core = Core::without_fonts(Style::default(), "en");
    assert!(
        matches!(core.open(case.as_bytes()), OpenResult::Opened { .. }),
        "setup"
    );
    link_steering(&mut core, &testdata("linked-steering.sacm.xmi"));
    core
}

fn link_steering(core: &mut Core, steering: &str) {
    assert!(matches!(
        core.link_file("linked-steering.sacm.xmi", steering.as_bytes()),
        af_api::contract::LinkResult::Read { .. }
    ));
}

/// linked-steering.sacm.xmi with `id` renamed, so an away element citing
/// it is drawn neutral (AF-VIEW-027).
fn steering_without(id: &str) -> String {
    let steering = testdata("linked-steering.sacm.xmi")
        .replace(&format!("\"{id}\""), "\"renamed\"")
        .replace(&format!("\"{id} "), "\"renamed ")
        .replace(&format!(" {id}\""), " renamed\"");
    assert!(!steering.contains(&format!("\"{id}\"")), "setup");
    steering
}

/// An agent proposes `clearAwayText`; accepted, it is applied as the
/// Problems panel's repair is.
#[test]
fn issue_742_an_agent_proposes_clear_away_text() {
    let mut core = sample();
    let answer = proposed(&mut core, AWAY);
    let Ok(Answer::Proposed(filed)) = answer else {
        panic!("{answer:?}");
    };
    let id = filed.proposal.expect("filed");
    applied(core.accept_proposal(&id, None, None, 1_764_000_000_001.0));
    assert!(!codes(&mut core).iter().any(|code| code == "AF-GSN-015"));
    // Of no away element, it is refused as the proposal is made.
    match proposed(&mut core, "G1") {
        Err(refusal) => assert_eq!(refusal.arguments, ["1", "AF-EDIT-011"]),
        other => panic!("not refused: {other:?}"),
    }
}

/// An away element read through to a linked file (R21, SF3): its own text
/// is AF-GSN-015 once the file is read, repaired from the Problems panel or
/// by an agent's proposal, which is made again with no linked file read.
/// Before the file is read it is drawn neutral, and the proposal is refused.
#[test]
fn issue_742_an_away_element_of_a_linked_file_is_cleared_by_an_agent() {
    let case = testdata("linked-case.sacm.xmi").replace(
        "<name content=\"\" />\n      <citedElement href=\"linked-steering.sacm.xmi#SG1\" />",
        "<name content=\"BrakesSafe\" />\n      <citedElement href=\"linked-steering.sacm.xmi#SG1\" />",
    );
    assert!(case.contains("BrakesSafe"), "setup");
    let mut core = Core::without_fonts(Style::default(), "en");
    assert!(
        matches!(core.open(case.as_bytes()), OpenResult::Opened { .. }),
        "setup"
    );
    match proposed(&mut core, "away_SG1") {
        Err(refusal) => assert_eq!(refusal.arguments, ["1", "AF-EDIT-011"]),
        other => panic!("not refused while unread: {other:?}"),
    }
    link_steering(&mut core, &testdata("linked-steering.sacm.xmi"));
    let offered: Vec<ProblemRepair> = core
        .problems()
        .expect("open")
        .problems
        .into_iter()
        .filter(|problem| problem.code == "AF-GSN-015")
        .flat_map(|problem| problem.repairs)
        .collect();
    assert_eq!(
        offered,
        [ProblemRepair::ClearAwayText {
            element: "away_SG1".to_owned(),
            refusal: None,
        }]
    );
    let answer = proposed(&mut core, "away_SG1");
    let Ok(Answer::Proposed(filed)) = answer else {
        panic!("{answer:?}");
    };
    let id = filed.proposal.expect("filed");
    applied(core.accept_proposal(&id, None, None, 1_764_000_000_001.0));
    assert!(!codes(&mut core).iter().any(|code| code == "AF-GSN-015"));
    assert!(!written(&mut core).contains("BrakesSafe"));
}

/// The code a refused accept or Make again gives.
fn refusal_code(result: &EditResult) -> Option<&str> {
    match result {
        EditResult::Refused { code } => Some(code),
        _ => None,
    }
}

/// A proposal to clear `away_SG1`, filed with the linked file read, whose
/// cited element the linked file no longer holds when it is read again:
/// `away_SG1` is drawn neutral with its own name (AF-VIEW-027). The
/// proposal is stale (SF6); made again, it would clear the name the
/// diagram now shows, so Make again refuses it, and so does its accept,
/// the file keeping the name (#742, review of #1357).
#[test]
fn issue_742_a_clear_is_not_accepted_once_its_away_element_is_drawn_neutral() {
    let mut core = linked_case_read();
    let id = filed(proposed(&mut core, "away_SG1"));
    link_steering(&mut core, &steering_without("SG1"));
    let stale = core.accept_proposal(&id, None, None, 1_764_000_000_001.0);
    assert_eq!(refusal_code(&stale), Some("AF-REVIEW-013"), "{stale:?}");

    let remade = core.remake_proposal(&id, 1_764_000_000_002.0);
    // Accepted after Make again, whatever Make again said: refused, by the
    // accept's own check when Make again let it through.
    let accepted = core.accept_proposal(&id, None, None, 1_764_000_000_003.0);
    assert!(
        matches!(
            refusal_code(&accepted),
            Some("AF-REVIEW-013" | "AF-EDIT-011")
        ),
        "the accept cleared the text the diagram shows: {accepted:?}"
    );
    assert!(written(&mut core).contains("BrakesSafe"));
    // Make again refuses it, so it stays stale.
    match remade {
        af_api::contract::ReviewResult::Refused { code, arguments } => {
            assert_eq!(
                (code.as_str(), arguments),
                (
                    "AF-REVIEW-014",
                    vec![id, "1".to_owned(), "AF-EDIT-011".to_owned()]
                )
            );
        }
        other => panic!("made again: {other:?}"),
    }
}

/// A proposal built on another (AU4) is checked on what that one leaves:
/// here an away goal that one adds with its own name, whose cited element
/// the linked file read since no longer holds. Drawn neutral there, with
/// the name shown, it is refused (#742, review of #1357).
#[test]
fn issue_742_a_clear_built_on_another_proposal_is_checked_on_what_that_one_leaves() {
    let mut core = linked_case_read();
    // The other: an away goal with a name of its own. W62 refuses an
    // agent that name (#1366), so the review file gives it: the other's
    // record with a step that sets it, as a file another tool wrote may.
    let answer = proposed_with(
        &mut core,
        &[
            serde_json::json!({ "command": "addAway", "parent": "S1", "kind": "Goal",
                "cites": "linked-steering.sacm.xmi#SG2", "asContext": false }),
        ],
        None,
    );
    let Ok(Answer::Proposed(other)) = answer else {
        panic!("setup: {answer:?}");
    };
    let first = other.proposal.expect("filed");
    let created = other.created[0][0].clone();
    named_in_the_review_file(&mut core, &first, &created, "LaneKept");
    // The file read again without SG2, and the other made again on it.
    link_steering(&mut core, &steering_without("SG2"));
    assert!(matches!(
        core.remake_proposal(&first, 1_764_000_000_001.0),
        af_api::contract::ReviewResult::Done { .. }
    ));
    match proposed_with(
        &mut core,
        &[serde_json::json!({ "command": "clearAwayText", "element": created })],
        Some(&first),
    ) {
        Err(refusal) => assert_eq!(refusal.arguments, ["1", "AF-EDIT-011"]),
        other => panic!("filed on a node drawn neutral: {other:?}"),
    }
}

/// The rebase that follows an edit of the case (RS6) makes a proposal to
/// clear `away_SG1` again from its record, the linked file not read. Once
/// that file no longer holds what it cites, the proposal is stale by the
/// file it was made with (SF6), which the rebase does not change: through
/// an edit of the case it stays stale, and the name stays (#742, second
/// review of #1357).
#[test]
fn issue_742_a_clear_stays_stale_through_an_edit_of_the_case() {
    let mut core = linked_case_read();
    let id = filed(proposed(&mut core, "away_SG1"));
    link_steering(&mut core, &steering_without("SG1"));
    applied(core.set_text("G1", af_api::contract::TextField::Name, "VehicleSafeEdited"));
    core.settle_proposals();
    let accepted = core.accept_proposal(&id, None, None, 1_764_000_000_001.0);
    assert_eq!(
        refusal_code(&accepted),
        Some("AF-REVIEW-013"),
        "{accepted:?}"
    );
    let xmi = written(&mut core);
    assert!(xmi.contains("BrakesSafe") && xmi.contains("VehicleSafeEdited"));
}

/// #1366: W62 refuses an away element's own text. A proposal's steps are
/// made on a view without the linked files, which draws an away element
/// of a linked file neutral (AF-VIEW-020); its text commands are checked
/// against the view with the files read, as the user's own edit is. So an
/// away goal the proposal adds, or one the case holds, is not given a name
/// the diagram never draws.
#[test]
fn issue_1366_an_agent_does_not_set_the_text_of_an_away_element_of_a_linked_file() {
    let mut core = linked_case_read();
    let before = written(&mut core);
    let added = proposed_with(
        &mut core,
        &[
            serde_json::json!({ "command": "addAway", "parent": "S1", "kind": "Goal",
                "cites": "linked-steering.sacm.xmi#SG2", "asContext": false, "as": "z" }),
            serde_json::json!({ "command": "setText", "element": "$z", "field": "Name",
                "text": "LaneKept", "language": "en" }),
        ],
        None,
    );
    match added {
        Err(refusal) => assert_eq!(refusal.arguments, ["2", "AF-EDIT-067"]),
        other => panic!("filed with an away element's own name: {other:?}"),
    }
    for command in [
        serde_json::json!({ "command": "setText", "element": "away_SG2", "field": "Statement",
            "text": "Lanes are kept.", "language": "en" }),
        serde_json::json!({ "command": "setText", "element": "away_SG2", "field": "Identifier",
            "text": "SG2b", "language": "en" }),
    ] {
        match proposed_with(&mut core, std::slice::from_ref(&command), None) {
            Err(refusal) => assert_eq!(refusal.arguments, ["1", "AF-EDIT-067"], "{command}"),
            other => panic!("{command}: filed: {other:?}"),
        }
    }
    // The case's own goal is still written as before.
    filed(proposed_with(
        &mut core,
        &[
            serde_json::json!({ "command": "setText", "element": "G1", "field": "Name",
            "text": "VehicleSafeAgain", "language": "en" }),
        ],
        None,
    ));
    assert_eq!(written(&mut core), before, "nothing made until accepted");
}

/// The review written, with a step that names `element` `name` added to
/// the proposal `id`'s record, and opened again: a text the agent's own
/// proposal may not give an away element (#1366).
fn named_in_the_review_file(core: &mut Core, id: &str, element: &str, name: &str) {
    let af_api::contract::ReviewWrite::Written { json, .. } =
        core.write_review("linked-case.sacm.xmi", 1_764_000_000_000.0)
    else {
        panic!("setup: not written");
    };
    let mut report: serde_json::Value = serde_json::from_str(&json).expect("setup: JSON");
    let commands = report["proposals"]
        .as_array_mut()
        .and_then(|proposals| proposals.iter_mut().find(|proposal| proposal["id"] == id))
        .and_then(|proposal| proposal["commands"].as_array_mut())
        .expect("setup: the proposal's record");
    commands.push(
        serde_json::json!({ "command": "setText", "element": element,
        "field": "Name", "text": name, "language": "en", "created": [] }),
    );
    let opened = core.open_review(report.to_string().as_bytes(), 1_764_000_000_000.0);
    assert!(
        matches!(opened, af_api::contract::ReviewOpened::Opened { .. }),
        "setup: {opened:?}"
    );
}

/// #1366: a proposal filed while the linked file was not read, which drew
/// `away_SG2` neutral (AF-VIEW-020) and so let its name be set, is
/// refused on accept once the file is read: W62 is asked again of the
/// view with the files read, as for `clearAwayText`.
#[test]
fn issue_1366_a_text_filed_before_the_file_was_read_is_refused_on_accept() {
    let mut core = Core::without_fonts(Style::default(), "en");
    let case = testdata("linked-case.sacm.xmi");
    assert!(
        matches!(core.open(case.as_bytes()), OpenResult::Opened { .. }),
        "setup"
    );
    let id = filed(proposed_with(
        &mut core,
        &[
            serde_json::json!({ "command": "setText", "element": "away_SG2", "field": "Name",
            "text": "LaneKept", "language": "en" }),
        ],
        None,
    ));
    link_steering(&mut core, &testdata("linked-steering.sacm.xmi"));
    let before = written(&mut core);
    let accepted = core.accept_proposal(&id, None, None, 1_764_000_000_001.0);
    assert_eq!(refusal_code(&accepted), Some("AF-EDIT-067"), "{accepted:?}");
    let chained = core.accept_chain(
        std::slice::from_ref(&id),
        &[None],
        None,
        1_764_000_000_001.0,
    );
    assert_eq!(refusal_code(&chained), Some("AF-EDIT-067"), "{chained:?}");
    match core.remake_proposal(&id, 1_764_000_000_001.0) {
        af_api::contract::ReviewResult::Refused { arguments, .. } => {
            assert_eq!(arguments, [id.as_str(), "1", "AF-EDIT-067"]);
        }
        other => panic!("made again: {other:?}"),
    }
    assert_eq!(written(&mut core), before, "nothing made");
}

/// #1366: a review file's proposal that adds an away goal of the linked
/// file and names it is refused on accept, the step that names it said.
#[test]
fn issue_1366_a_review_files_text_of_an_away_element_is_refused_on_accept() {
    let mut core = linked_case_read();
    let answer = proposed_with(
        &mut core,
        &[
            serde_json::json!({ "command": "addAway", "parent": "S1", "kind": "Goal",
                "cites": "linked-steering.sacm.xmi#SG2", "asContext": false }),
        ],
        None,
    );
    let Ok(Answer::Proposed(other)) = answer else {
        panic!("setup: {answer:?}");
    };
    let id = other.proposal.expect("filed");
    let created = other.created[0][0].clone();
    named_in_the_review_file(&mut core, &id, &created, "LaneKept");
    let before = written(&mut core);
    let accepted = core.accept_proposal(&id, None, None, 1_764_000_000_001.0);
    assert_eq!(refusal_code(&accepted), Some("AF-EDIT-067"), "{accepted:?}");
    assert_eq!(written(&mut core), before, "nothing made");
}

/// #1366: an id the agent gives the away goal it adds (`created`), named
/// by the step that names it, stands for the goal made, which has another
/// id: the text is refused as it is filed, and, given so in a review file,
/// on accept and on Make again.
#[test]
fn issue_1366_a_text_of_an_away_goal_named_by_the_id_an_agent_gave_it_is_refused() {
    let mut core = linked_case_read();
    let add = serde_json::json!({ "command": "addAway", "parent": "S1", "kind": "Goal",
        "cites": "linked-steering.sacm.xmi#SG2", "asContext": false, "created": ["g_new"] });
    let name = serde_json::json!({ "command": "setText", "element": "g_new", "field": "Name",
        "text": "LaneKept", "language": "en" });
    match proposed_with(&mut core, &[add.clone(), name], None) {
        Err(refusal) => assert_eq!(refusal.arguments, ["2", "AF-EDIT-067"]),
        other => panic!("filed with an away element's own name: {other:?}"),
    }
    // The same in a review file: the add's record gives `g_new`, and the
    // step after it names that.
    let id = filed(proposed_with(&mut core, &[add], None));
    let af_api::contract::ReviewWrite::Written { json, .. } =
        core.write_review("linked-case.sacm.xmi", 1_764_000_000_000.0)
    else {
        panic!("setup: not written");
    };
    let mut report: serde_json::Value = serde_json::from_str(&json).expect("setup: JSON");
    let commands = report["proposals"]
        .as_array_mut()
        .and_then(|proposals| proposals.iter_mut().find(|proposal| proposal["id"] == id))
        .and_then(|proposal| proposal["commands"].as_array_mut())
        .expect("setup: the proposal's record");
    assert_ne!(
        commands[0]["created"],
        serde_json::json!(["g_new"]),
        "setup"
    );
    commands[0]["created"] = serde_json::json!(["g_new"]);
    commands.push(
        serde_json::json!({ "command": "setText", "element": "g_new",
        "field": "Name", "text": "LaneKept", "language": "en", "created": [] }),
    );
    let opened = core.open_review(report.to_string().as_bytes(), 1_764_000_000_000.0);
    assert!(
        matches!(opened, af_api::contract::ReviewOpened::Opened { .. }),
        "setup: {opened:?}"
    );
    let before = written(&mut core);
    let accepted = core.accept_proposal(&id, None, None, 1_764_000_000_001.0);
    assert_eq!(refusal_code(&accepted), Some("AF-EDIT-067"), "{accepted:?}");
    match core.remake_proposal(&id, 1_764_000_000_001.0) {
        af_api::contract::ReviewResult::Refused { arguments, .. } => {
            assert_eq!(arguments, [id.as_str(), "2", "AF-EDIT-067"]);
        }
        other => panic!("made again: {other:?}"),
    }
    assert_eq!(written(&mut core), before, "nothing made");
}

/// The case's state an agent reads now, as `case_overview` gives it.
fn state(core: &mut Core) -> String {
    match core.answer(Request::CaseOverview, context()) {
        Ok(Answer::Overview(overview)) => overview.of.state,
        other => panic!("{other:?}"),
    }
}

/// #1366: an agent proposes from an earlier state, built on another
/// proposal (AU4, AU6). Since then the user added a Goal, which took the
/// id the other's away goal had, and the rebase gave that one another id.
/// The agent names it by the id it had then: made against the case now,
/// that stands for the away goal, whose name is refused, not for the
/// user's Goal.
#[test]
fn issue_1366_a_text_named_from_an_earlier_state_is_checked_as_renamed() {
    let mut core = linked_case_read();
    let then = state(&mut core);
    let answer = proposed_with(
        &mut core,
        &[
            serde_json::json!({ "command": "addAway", "parent": "S1", "kind": "Goal",
                "cites": "linked-steering.sacm.xmi#SG2", "asContext": false }),
        ],
        None,
    );
    let Ok(Answer::Proposed(other)) = answer else {
        panic!("setup: {answer:?}");
    };
    let first = other.proposal.expect("filed");
    let was = other.created[0][0].clone();
    let revision = core.revision();
    applied(core.add(None, ElementKind::Goal, revision));
    core.settle_proposals();
    let written_now = written(&mut core);
    assert!(
        written_now.contains(&format!("xmi:id=\"{was}\"")),
        "setup: the user's Goal took {was}"
    );
    let commands = [
        serde_json::json!({ "command": "setText", "element": was, "field": "Name",
        "text": "LaneKept", "language": "en" }),
    ]
    .iter()
    .filter_map(|command| command.as_object().cloned())
    .map(af_agent::ProposedCommand)
    .collect();
    let answer = core.answer(
        Request::Propose(af_agent::ProposeRequest {
            commands,
            answers: Vec::new(),
            state: then,
            preview: Some(false),
            reviewer: None,
            after: Some(first),
            new_pattern: None,
            why: None,
        }),
        context(),
    );
    match answer {
        Err(refusal) => assert_eq!(refusal.arguments, ["1", "AF-EDIT-067"]),
        other => panic!("filed with an away element's own name: {other:?}"),
    }
}

/// #1366: a review file written before a Strategy's placeholder was given
/// pairs the ids its `add` gave with all it created, the placeholder among
/// them (`ChangeRecord::pairing`). The away goal added under the Strategy
/// takes the placeholder; a step that names it by the id the record gave
/// the placeholder writes the away goal's name, refused on accept and on
/// Make again.
#[test]
fn issue_1366_a_text_named_by_an_older_records_id_is_refused() {
    let mut core = linked_case_read();
    let id = filed(proposed_with(
        &mut core,
        &[
            serde_json::json!({ "command": "setText", "element": "G1", "field": "Name",
            "text": "Renamed", "language": "en" }),
        ],
        None,
    ));
    let af_api::contract::ReviewWrite::Written { json, .. } =
        core.write_review("linked-case.sacm.xmi", 1_764_000_000_000.0)
    else {
        panic!("setup: not written");
    };
    let mut report: serde_json::Value = serde_json::from_str(&json).expect("setup: JSON");
    let commands = report["proposals"]
        .as_array_mut()
        .and_then(|proposals| proposals.iter_mut().find(|proposal| proposal["id"] == id))
        .and_then(|proposal| proposal["commands"].as_array_mut())
        .expect("setup: the proposal's record");
    *commands = vec![
        // All five it creates: the Strategy, its tag, the placeholder, its
        // tag and the inference, as a record made before `given` paired.
        serde_json::json!({ "command": "add", "parent": "G1", "kind": "Strategy",
            "package": null, "created": ["s", "s_tag", "p", "p_tag", "i"] }),
        serde_json::json!({ "command": "addAway", "parent": "s", "kind": "Goal",
            "cites": "linked-steering.sacm.xmi#SG2", "asContext": false, "created": [] }),
        serde_json::json!({ "command": "setText", "element": "p", "field": "Name",
            "text": "LaneKept", "language": "en", "created": [] }),
    ];
    let opened = core.open_review(report.to_string().as_bytes(), 1_764_000_000_000.0);
    assert!(
        matches!(opened, af_api::contract::ReviewOpened::Opened { .. }),
        "setup: {opened:?}"
    );
    let before = written(&mut core);
    let accepted = core.accept_proposal(&id, None, None, 1_764_000_000_001.0);
    assert_eq!(refusal_code(&accepted), Some("AF-EDIT-067"), "{accepted:?}");
    match core.remake_proposal(&id, 1_764_000_000_001.0) {
        af_api::contract::ReviewResult::Refused { arguments, .. } => {
            assert_eq!(arguments, [id.as_str(), "3", "AF-EDIT-067"]);
        }
        other => panic!("made again: {other:?}"),
    }
    assert_eq!(written(&mut core), before, "nothing made");
}

/// #1827: a review file written before the goal of an ACP's own module was
/// marked so. Its `addAcp` gave no id for the mark, and a later step names
/// the goal by the one it gave: the two still pair, and the proposal is
/// neither stale nor refused.
#[test]
fn issue_1827_an_older_records_acp_pairs_with_its_goal() {
    let mut core = linked_case_read();
    let line = serde_json::json!({ "command": "addAcp", "relationship": "inf_vehicle",
        "from": "G1", "to": "S1", "kind": "Argument", "packageName": "Confidence ACP1" });
    let id = filed(proposed_with(&mut core, &[line], None));
    let review = |core: &mut Core| -> serde_json::Value {
        let af_api::contract::ReviewWrite::Written { json, .. } =
            core.write_review("linked-case.sacm.xmi", 1_764_000_000_000.0)
        else {
            panic!("setup: not written");
        };
        serde_json::from_str(&json).expect("setup: JSON")
    };
    let commands = |report: &mut serde_json::Value| -> Vec<serde_json::Value> {
        report["proposals"]
            .as_array()
            .and_then(|proposals| proposals.iter().find(|proposal| proposal["id"] == id))
            .and_then(|proposal| proposal["commands"].as_array().cloned())
            .expect("setup: the proposal's record")
    };
    let mut report = review(&mut core);
    let mut steps = commands(&mut report);
    // The package, the goal and its undeveloped mark.
    assert_eq!(
        steps[0]["created"].as_array().map(Vec::len),
        Some(3),
        "as an older one gave: {steps:?}"
    );
    steps[0]["created"] = serde_json::json!(["pkg", "goal", "mark"]);
    steps.push(
        serde_json::json!({ "command": "setText", "element": "goal", "field": "Statement",
        "text": "The inference holds.", "language": "en", "created": [] }),
    );
    if let Some(proposal) = report["proposals"]
        .as_array_mut()
        .and_then(|proposals| proposals.iter_mut().find(|proposal| proposal["id"] == id))
    {
        proposal["commands"] = steps.into();
    }
    let opened = core.open_review(report.to_string().as_bytes(), 1_764_000_000_000.0);
    assert!(
        matches!(opened, af_api::contract::ReviewOpened::Opened { .. }),
        "setup: {opened:?}"
    );
    applied(core.accept_proposal(&id, None, None, 1_764_000_000_001.0));
    assert!(written(&mut core).contains("The inference holds."));
}

/// #1366: Make again asks W62 of the case, not of another proposal open
/// in its place. P, open, removes `away_SG2`; Q, filed before the linked
/// file was read, names it. On the case `away_SG2` is drawn away, so Q's
/// name is refused there; on what P leaves there is no `away_SG2` at all.
#[test]
fn issue_1366_make_again_asks_w62_of_the_case_while_another_proposal_is_open() {
    let mut core = Core::without_fonts(Style::default(), "en");
    let case = testdata("linked-case.sacm.xmi");
    assert!(
        matches!(core.open(case.as_bytes()), OpenResult::Opened { .. }),
        "setup"
    );
    let named = filed(proposed_with(
        &mut core,
        &[
            serde_json::json!({ "command": "setText", "element": "away_SG2", "field": "Name",
            "text": "LaneKept", "language": "en" }),
        ],
        None,
    ));
    link_steering(&mut core, &testdata("linked-steering.sacm.xmi"));
    let removing = filed(proposed_with(
        &mut core,
        &[serde_json::json!({ "command": "remove", "element": "away_SG2" })],
        None,
    ));
    let shown = core.open_proposal(&removing);
    assert!(
        matches!(shown, EditResult::Shown { .. }),
        "setup: {shown:?}"
    );
    match core.remake_proposal(&named, 1_764_000_000_001.0) {
        af_api::contract::ReviewResult::Refused { arguments, .. } => {
            assert_eq!(arguments, [named.as_str(), "1", "AF-EDIT-067"]);
        }
        other => panic!("made again on the proposal open: {other:?}"),
    }
}

/// What a linked file's interface does not publish is said with the file: a
/// module of the open case may have the same name (AF-GSN-016, SF4).
#[test]
fn af_gsn_016_names_the_linked_file_its_module_is_in() {
    let mut core = linked_case_read();
    let named: Vec<Vec<(String, ArgumentValue)>> = core
        .problems()
        .expect("open")
        .problems
        .into_iter()
        .filter(|problem| problem.code == "AF-GSN-016")
        .map(|problem| {
            problem
                .arguments
                .into_iter()
                .map(|argument| (argument.name, argument.value))
                .collect()
        })
        .collect();
    let text = |value: &str| ArgumentValue::Text(value.to_owned());
    let expected = vec![
        ("module".to_owned(), text("Steering")),
        ("file".to_owned(), text("linked-steering.sacm.xmi")),
    ];
    assert_eq!(named, vec![expected; 4]);
}
