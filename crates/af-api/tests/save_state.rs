//! What an agent is told of saving (#1045, option 4 of
//! the agent save plan, SG4, in `ARCHITECTURE.md`): whether the case and the review on disk
//! are what the application holds, and when each was last saved, by the
//! shell's clock. The core keeps the flags and the times; `status` gives
//! them once the client may read, and `review_changes` always.

use af_agent::{
    Answer, Request, ReviewChanges, ReviewChangesRequest, ReviewRequest, SaveState, saves,
};
use af_api::agents::{AgentSide, Call, Reply};
use af_api::contract::{
    EditResult, OpenResult, ReviewOpened, ReviewResult, ReviewScope, ReviewWrite, TextField,
    WriteResult,
};
use af_api::{AgentContext, Core};
use af_layout::Style;
use serde_json::{Value, json};

const AT: f64 = 1_764_000_000_000.0;
const CASE: &str = "prechecks.sacm.xmi";

fn bytes() -> Vec<u8> {
    let path = format!(
        "{}/../../testdata/sacm/prechecks.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"))
}

fn opened() -> Core {
    let mut core = Core::without_fonts(Style::default(), "en");
    assert!(
        matches!(core.open(&bytes()), OpenResult::Opened { .. }),
        "setup"
    );
    core
}

fn context() -> AgentContext<'static> {
    AgentContext {
        answerer: "app-1",
        case: CASE,
        client: Some("Claude Code"),
        session: "s1",
        at: AT,
        mode: af_agent::modes::APPLICATION,
    }
}

fn state(core: &Core) -> SaveState {
    core.save_state()
        .unwrap_or_else(|| panic!("a case is open"))
}

fn unsaved(case: bool, review: bool) -> SaveState {
    SaveState {
        case_unsaved: case,
        case_saved_at: None,
        review_unsaved: review,
        review_saved_at: None,
        saved_by: saves::FILE.to_owned(),
    }
}

fn applied(result: &EditResult) {
    assert!(matches!(result, EditResult::Applied { .. }), "{result:?}");
}

/// The case saved as a shell saves it, at `at`.
fn save(core: &mut Core, at: f64) {
    let revision = match core.write() {
        WriteResult::Written { revision, .. } => revision,
        WriteResult::Refused { code } => panic!("not written: {code}"),
    };
    assert!(core.mark_saved(revision, at));
}

/// The review saved as a shell saves it, at `at`: the report's bytes.
fn save_review(core: &mut Core, at: f64) -> String {
    let (review_revision, json) = match core.write_review(CASE, at) {
        ReviewWrite::Written {
            review_revision,
            json,
        } => (review_revision, json),
        ReviewWrite::Refused { code } => panic!("not written: {code}"),
    };
    assert!(core.mark_review_saved(review_revision, at));
    json
}

/// A change to the review only: the user asks for a review of G3 (DL16).
fn ask(core: &mut Core, at: f64) {
    assert!(matches!(
        core.ask_review(ReviewScope::Element, vec!["G3".to_owned()], None, at),
        ReviewResult::Done { .. }
    ));
}

fn changes(core: &mut Core, since: &str) -> ReviewChanges {
    match core.answer(
        Request::ReviewChanges(ReviewChangesRequest {
            since: since.to_owned(),
            wait: None,
        }),
        context(),
    ) {
        Ok(Answer::ReviewChanges(changes)) => changes,
        other => panic!("{other:?}"),
    }
}

fn since(core: &mut Core) -> String {
    match core.answer(Request::Review(ReviewRequest::default()), context()) {
        Ok(Answer::Review(review)) => review.since,
        other => panic!("{other:?}"),
    }
}

#[test]
fn nothing_open_has_no_save_state() {
    let core = Core::without_fonts(Style::default(), "en");
    assert_eq!(core.save_state(), None);
}

#[test]
fn the_case_and_the_review_are_each_unsaved_until_saved_and_say_when() {
    let mut core = opened();
    assert_eq!(state(&core), unsaved(false, false), "as opened");

    // An edit: the case is unsaved, the review is not.
    applied(&core.set_text("G3", TextField::Statement, "Detected within 50 ms."));
    assert_eq!(state(&core), unsaved(true, false));
    save(&mut core, AT + 1_000.4);
    assert_eq!(
        state(&core),
        SaveState {
            case_saved_at: Some(1_764_000_001_000),
            ..unsaved(false, false)
        }
    );

    // A change to the review alone: the case stays saved.
    ask(&mut core, AT + 2_000.0);
    assert_eq!(
        state(&core),
        SaveState {
            case_saved_at: Some(1_764_000_001_000),
            ..unsaved(false, true)
        }
    );
    save_review(&mut core, AT + 3_000.0);
    let saved = SaveState {
        case_saved_at: Some(1_764_000_001_000),
        review_saved_at: Some(1_764_000_003_000),
        ..unsaved(false, false)
    };
    assert_eq!(state(&core), saved);

    // Undone past the save: unsaved again, the time of the save kept.
    applied(&core.undo());
    assert_eq!(
        state(&core),
        SaveState {
            case_unsaved: true,
            ..saved.clone()
        }
    );
    // A save the shell reports of a revision no longer current is not one:
    // nothing marked, the last time kept.
    let stale = core.revision() - 1;
    assert!(!core.mark_saved(stale, AT + 9_000.0));
    assert_eq!(state(&core).case_saved_at, Some(1_764_000_001_000));
}

#[test]
fn an_accept_after_a_save_leaves_the_case_and_the_review_unsaved() {
    // The user saved before the last accept landed (SG10).
    let mut core = opened();
    let id = match core.start_proposal(None, None, AT) {
        EditResult::Shown {
            proposal: Some(id), ..
        } => id,
        other => panic!("not started: {other:?}"),
    };
    applied(&core.set_text("G2", TextField::Statement, "The brake is safe."));
    assert!(matches!(core.close_proposal(AT), EditResult::Shown { .. }));
    save(&mut core, AT);
    save_review(&mut core, AT);
    assert!(!state(&core).case_unsaved && !state(&core).review_unsaved);
    let start = since(&mut core);
    applied(&core.accept_proposal(&id, None, None, AT + 1.0));
    let told = changes(&mut core, &start);
    assert_eq!(told.accepted.len(), 1, "{told:?}");
    assert!(told.save_state.case_unsaved, "{told:?}");
    assert!(told.save_state.review_unsaved, "{told:?}");
    assert_eq!(told.save_state.case_saved_at, Some(1_764_000_000_000));
}

#[test]
fn a_report_opened_says_when_it_was_saved() {
    let mut core = opened();
    ask(&mut core, AT);
    let report = save_review(&mut core, AT + 5_000.0);
    let mut again = opened();
    assert!(matches!(
        again.open_review(report.as_bytes(), AT + 60_000.0),
        ReviewOpened::Opened { .. }
    ));
    assert_eq!(
        state(&again),
        SaveState {
            review_saved_at: Some(1_764_000_005_000),
            ..unsaved(false, false)
        }
    );
}

#[test]
fn review_changes_gives_the_save_state_now_and_does_not_count_it_as_a_change() {
    let mut core = opened();
    let start = since(&mut core);
    let none = changes(&mut core, &start);
    assert!(!none.changed);
    assert_eq!(none.save_state, unsaved(false, false));
    applied(&core.set_text("G3", TextField::Name, "Braking"));
    let edited = changes(&mut core, &start);
    assert!(!edited.changed, "{edited:?}");
    assert_eq!(edited.save_state, unsaved(true, false));
    save(&mut core, AT);
    // Asked again with nothing moved, as af-mcp asks while it waits: the
    // save state is as it is now.
    let saved = changes(&mut core, &edited.since);
    assert!(!saved.changed);
    assert_eq!(
        saved.save_state,
        SaveState {
            case_saved_at: Some(1_764_000_000_000),
            ..unsaved(false, false)
        }
    );
}

#[test]
fn a_core_that_saves_by_download_says_so() {
    let mut core = opened();
    core.saves_by_download(true);
    assert_eq!(state(&core).saved_by, saves::DOWNLOAD);
    core.saves_by_download(false);
    assert_eq!(state(&core).saved_by, saves::FILE);
}

fn send(core: &mut Core, side: &mut AgentSide, tool: &str, arguments: Value) -> Reply {
    side.reply(
        core,
        Some(CASE),
        "app-1",
        Call {
            tool: tool.to_owned(),
            arguments: Some(arguments),
            client: Some("claude-code".to_owned()),
            title: Some("Claude Code".to_owned()),
            session: Some("s1".to_owned()),
            at: AT,
        },
    )
}

fn answered(reply: Reply) -> Value {
    match reply {
        Reply::Answer { answer } => answer,
        Reply::Refused { code, arguments } => panic!("refused: {code} {arguments:?}"),
    }
}

#[test]
fn over_the_link_status_gives_the_save_state_only_once_the_client_may_read() {
    let mut core = opened();
    core.saves_by_download(true);
    let mut side = AgentSide::default();
    applied(&core.set_text("G3", TextField::Statement, "Detected within 50 ms."));
    // Before the grant: neither the case's name nor its save state (DL6).
    let before = answered(send(&mut core, &mut side, "status", json!({})));
    assert_eq!(before["case_open"], true, "{before}");
    assert!(before.get("case").is_none_or(Value::is_null), "{before}");
    assert!(before.get("save_state").is_none(), "{before}");
    let asked = match send(&mut core, &mut side, "case_overview", json!({})) {
        Reply::Refused { code, arguments } => {
            assert_eq!(code, "AF-MCP-004");
            arguments[0].clone()
        }
        Reply::Answer { answer } => panic!("answered: {answer}"),
    };
    side.answer_ask(&asked, af_agent::grants::Answer::Once, false)
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    let after = answered(send(&mut core, &mut side, "status", json!({})));
    assert_eq!(
        after["save_state"],
        json!({ "case_unsaved": true, "review_unsaved": false, "saved_by": "download" }),
        "{after}"
    );
    let since = answered(send(&mut core, &mut side, "review", json!({})))["since"].clone();
    save(&mut core, AT + 7_000.0);
    let told = answered(send(
        &mut core,
        &mut side,
        "review_changes",
        json!({ "since": since }),
    ));
    assert_eq!(
        told["save_state"],
        json!({
            "case_unsaved": false,
            "case_saved_at": 1_764_000_007_000_u64,
            "review_unsaved": false,
            "saved_by": "download"
        }),
        "{told}"
    );
}

#[test]
fn a_new_case_is_unsaved_for_an_agent_until_its_first_save() {
    // It opens saved (NC1), so closing it asks nothing, but no file holds
    // it (NC3): an agent is told to ask for a save.
    let mut core = Core::without_fonts(Style::default(), "en");
    assert!(matches!(
        core.new_case("New assurance case", "Main argument"),
        OpenResult::Opened { .. }
    ));
    assert!(!core.history().modified, "it opens saved");
    assert_eq!(state(&core), unsaved(true, false));
    save(&mut core, AT);
    assert_eq!(
        state(&core),
        SaveState {
            case_saved_at: Some(1_764_000_000_000),
            ..unsaved(false, false)
        }
    );
    // A file opened after it is on disk again.
    assert!(matches!(core.open(&bytes()), OpenResult::Opened { .. }));
    assert_eq!(state(&core), unsaved(false, false));
}

#[test]
fn a_recovery_copy_restored_is_not_the_report_and_has_no_save_time() {
    let mut core = opened();
    ask(&mut core, AT);
    let report = save_review(&mut core, AT + 5_000.0);
    // The review changed after the report, and a copy kept of it.
    ask(&mut core, AT + 6_000.0);
    let copy = match core.recovery_copy(CASE, AT + 7_000.0) {
        af_api::contract::RecoveryCopy::Keep { copy, .. } => copy,
        other => panic!("{other:?}"),
    };
    // Opened again with its report, then the copy restored over it.
    let mut again = opened();
    assert!(matches!(
        again.open_review(report.as_bytes(), AT),
        ReviewOpened::Opened { .. }
    ));
    assert_eq!(state(&again).review_saved_at, Some(1_764_000_005_000));
    let restored = again.restore(copy.as_bytes());
    assert!(
        matches!(
            restored,
            EditResult::Reviewed { .. } | EditResult::Applied { .. }
        ),
        "{restored:?}"
    );
    assert_eq!(state(&again), unsaved(false, true));
}
