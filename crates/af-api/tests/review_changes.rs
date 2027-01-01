//! `review_changes` (AU7 of `docs/roadmap/agent-authoring.md`): what the
//! user decided since a place `review` gave, each proposal as it is now, and
//! the place now. The core answers at once; af-mcp waits.

use af_agent::{Answer, Request, ReviewChanges, ReviewChangesRequest, ReviewRequest};
use af_api::contract::{
    EditResult, ElementKind, OpenResult, ReviewOpened, ReviewResult, ReviewWrite, TextField,
};
use af_api::{AgentContext, Core};
use af_layout::Style;

const AT: f64 = 1_764_000_000_000.0;

fn context(answerer: &str) -> AgentContext<'_> {
    AgentContext {
        answerer,
        case: "prechecks.sacm.xmi",
        client: Some("Claude Code"),
        session: "s1",
        at: AT,
        mode: af_agent::modes::FILE,
    }
}

fn opened() -> Core {
    let path = format!(
        "{}/../../testdata/sacm/prechecks.sacm.xmi",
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

/// A proposal made in the interface by `edit`, then closed: its id.
fn proposal(core: &mut Core, edit: impl FnOnce(&mut Core)) -> String {
    let id = match core.start_proposal(None, None, AT) {
        EditResult::Shown {
            proposal: Some(id), ..
        } => id,
        other => panic!("not started: {other:?}"),
    };
    edit(core);
    assert!(
        matches!(core.close_proposal(AT), EditResult::Shown { .. }),
        "closed"
    );
    id
}

fn applied(result: &EditResult) {
    assert!(matches!(result, EditResult::Applied { .. }), "{result:?}");
}

/// The review's place now, as `review` gives it.
fn since(core: &mut Core) -> String {
    match core.answer(Request::Review(ReviewRequest::default()), context("file-1")) {
        Ok(Answer::Review(review)) => review.since,
        other => panic!("{other:?}"),
    }
}

fn changes(core: &mut Core, since: &str) -> ReviewChanges {
    match asked(core, since, "file-1") {
        Ok(Answer::ReviewChanges(changes)) => changes,
        other => panic!("{other:?}"),
    }
}

fn asked(core: &mut Core, since: &str, answerer: &str) -> Result<Answer, af_agent::Refusal> {
    core.answer(
        Request::ReviewChanges(ReviewChangesRequest {
            since: since.to_owned(),
            wait: None,
        }),
        context(answerer),
    )
}

fn ids(proposals: &[af_agent::Proposal]) -> Vec<&str> {
    proposals
        .iter()
        .map(|proposal| proposal.id.as_str())
        .collect()
}

#[test]
fn au7_each_decision_since_is_told_once_with_the_proposal_as_it_is_now() {
    let mut core = opened();
    let goal = proposal(&mut core, |core| {
        let added = core.add(Some("S1"), ElementKind::Goal, core.revision());
        assert!(matches!(added, EditResult::Applied { .. }), "{added:?}");
    });
    let edit = proposal(&mut core, |core| {
        applied(&core.set_text("G3", TextField::Statement, "Detected within 50 ms."));
    });
    let accepted = proposal(&mut core, |core| {
        applied(&core.set_text("G2", TextField::Statement, "The brake is safe."));
    });
    let rejected = proposal(&mut core, |core| {
        applied(&core.set_text("G2", TextField::Name, "Brake"));
    });
    let start = since(&mut core);
    // Nothing since: nothing to tell, and the place is the same.
    let none = changes(&mut core, &start);
    assert!(!none.changed, "{none:?}");
    assert_eq!(none.since, start);
    assert!(none.accepted.is_empty() && none.rejected.is_empty());
    assert!(none.rebased.is_empty() && none.stale.is_empty() && none.resolved.is_empty());

    // The user adds a Goal under S1 and renames G3: the first proposal is
    // made again with another id for its Goal, the second held stale.
    let added = core.add(Some("S1"), ElementKind::Goal, core.revision());
    assert!(matches!(added, EditResult::Applied { .. }), "{added:?}");
    applied(&core.set_text("G3", TextField::Name, "Braking"));
    let moved = changes(&mut core, &start);
    assert!(moved.changed);
    assert_ne!(moved.since, start);
    assert_eq!(ids(&moved.rebased), [goal.as_str()]);
    let rebased = &moved.rebased[0];
    assert_eq!(rebased.state, "current");
    assert!(
        rebased
            .renamed
            .iter()
            .any(|pair| rebased.created.contains(&pair.is) && pair.is != pair.was),
        "its ids now: {rebased:?}"
    );
    assert_eq!(ids(&moved.stale), [edit.as_str()]);
    let reason = moved.stale[0]
        .stale_reason
        .clone()
        .unwrap_or_else(|| panic!("why it is stale"));
    assert_eq!(reason.code, "AF-REVIEW-030");
    // Told once: from the place it gave, nothing more.
    let after = moved.since.clone();
    assert!(!changes(&mut core, &after).changed);
    // From the earlier place, the same again.
    assert_eq!(ids(&changes(&mut core, &start).stale), [edit.as_str()]);
    // Undone back, it is current again (PP2): told, at the next place.
    assert!(!matches!(core.undo(), EditResult::Refused { .. }));
    let undone = changes(&mut core, &after);
    assert!(undone.changed, "{undone:?}");
    assert_eq!(ids(&undone.rebased), [edit.as_str()], "{undone:?}");
    assert!(matches!(
        core.redo(),
        EditResult::Applied { .. } | EditResult::Shown { .. }
    ));
    let redone = changes(&mut core, &undone.since);
    assert_eq!(ids(&redone.stale), [edit.as_str()], "{redone:?}");

    // The user rejects one with a note.
    let catalogue = af_sccg::built_in().unwrap_or_else(|error| panic!("{error:?}"));
    let guideline = catalogue.review_profiles[0].review_passes[0].guideline_ids[0].clone();
    let finding = match core.file_finding("G3", &[guideline], "Vague.", None, Some("Ada"), AT) {
        ReviewResult::Done {
            finding: Some(id), ..
        } => id,
        other => panic!("{other:?}"),
    };
    let between = since(&mut core);
    assert!(matches!(
        core.reject_proposal(&rejected, Some("Bo"), Some("Keep its name."), AT),
        ReviewResult::Done { .. }
    ));
    let first = changes(&mut core, &between);
    assert!(first.changed);
    assert_eq!(ids(&first.rejected), [rejected.as_str()]);
    assert_eq!(first.rejected[0].note.as_deref(), Some("Keep its name."));
    assert_eq!(first.rejected[0].decided_by.as_deref(), Some("Bo"));
    // Then accepts another, which changes the case the rejected one was
    // made on: a decision is told once, though it would no longer run.
    assert!(!matches!(
        core.accept_proposal(&accepted, None, Some("Bo"), AT),
        EditResult::Refused { .. }
    ));
    let second = changes(&mut core, &first.since);
    assert!(second.changed);
    assert_eq!(ids(&second.accepted), [accepted.as_str()]);
    assert_eq!(second.accepted[0].decided_by.as_deref(), Some("Bo"));
    assert!(second.rejected.is_empty(), "{second:?}");
    // From the place before both, both.
    let both = changes(&mut core, &between);
    assert_eq!(
        (ids(&both.accepted), ids(&both.rejected)),
        (vec![accepted.as_str()], vec![rejected.as_str()])
    );
    // The case's state now, as every answer gives it.
    assert_eq!(second.of.state, core_state(&mut core));
    // A finding resolved alone is a change.
    assert!(matches!(
        core.resolve_finding(&finding, None, Some("Ada"), Some("Reworded."), AT),
        ReviewResult::Done { .. }
    ));
    let resolved = changes(&mut core, &second.since);
    assert!(resolved.changed, "{resolved:?}");
    assert_eq!(resolved.resolved.len(), 1, "{resolved:?}");
    assert_eq!(resolved.resolved[0].id, finding);
    assert_eq!(resolved.resolved[0].node, "G3");
    assert_eq!(resolved.resolved[0].by.as_deref(), Some("Ada"));
    assert_eq!(resolved.resolved[0].note.as_deref(), Some("Reworded."));
    assert!(resolved.accepted.is_empty() && resolved.rejected.is_empty());
    // Told once.
    assert!(!changes(&mut core, &resolved.since).changed);
}

fn core_state(core: &mut Core) -> String {
    match core.answer(Request::CaseOverview, context("file-1")) {
        Ok(Answer::Overview(overview)) => overview.of.state,
        other => panic!("{other:?}"),
    }
}

#[test]
fn au7_a_proposal_filed_since_is_told_of_once_decided_and_not_before() {
    let mut core = opened();
    let start = since(&mut core);
    let later = proposal(&mut core, |core| {
        applied(&core.set_text("G3", TextField::Statement, "Detected within 50 ms."));
    });
    // Filed and open: not a decision.
    assert!(!changes(&mut core, &start).changed);
    assert!(matches!(
        core.reject_proposal(&later, None, None, AT),
        ReviewResult::Done { .. }
    ));
    let told = changes(&mut core, &start);
    assert_eq!(ids(&told.rejected), [later.as_str()]);
    assert_eq!(told.rejected[0].note, None);
}

#[test]
fn au7_a_place_of_another_answerer_review_or_none_given_is_refused() {
    let mut core = opened();
    let start = since(&mut core);
    let refused = |answer: Result<Answer, af_agent::Refusal>| match answer {
        Err(refusal) => (refusal.code, refusal.arguments),
        Ok(answer) => panic!("{answer:?}"),
    };
    let cursor = ("AF-MCP-012".to_owned(), vec!["since".to_owned()]);
    // Another answerer: an application started again, or af-mcp on a file.
    assert_eq!(refused(asked(&mut core, &start, "file-2")), cursor);
    for made_up in ["", "file-1", "file-1.1", "file-1.x.0", "file-1.1.99"] {
        assert_eq!(
            refused(asked(&mut core, made_up, "file-1")),
            cursor,
            "{made_up}"
        );
    }
    // What follows a `~` is the application's, not the core's.
    assert!(asked(&mut core, &format!("{start}~3.1"), "file-1").is_ok());
    // Another review opened in its place starts the places anew.
    let ReviewWrite::Written { json, .. } = core.write_review("prechecks.sacm.xmi", AT) else {
        panic!("written");
    };
    assert!(matches!(
        core.open_review(json.as_bytes(), AT),
        ReviewOpened::Opened { .. }
    ));
    assert_eq!(refused(asked(&mut core, &start, "file-1")), cursor);
    let again = since(&mut core);
    assert_ne!(again, start);
    assert!(!changes(&mut core, &again).changed);
}

#[test]
fn au7_a_proposal_the_user_removes_is_told_of_once() {
    let mut core = opened();
    let gone = proposal(&mut core, |core| {
        applied(&core.set_text("G3", TextField::Statement, "Detected within 50 ms."));
    });
    let start = since(&mut core);
    assert!(!matches!(
        core.remove_proposal(&gone, AT),
        EditResult::Refused { .. }
    ));
    let told = changes(&mut core, &start);
    assert!(told.changed, "{told:?}");
    assert_eq!(told.removed, std::slice::from_ref(&gone));
    assert!(!changes(&mut core, &told.since).changed);
}

#[test]
fn au7_with_a_proposal_open_each_ask_is_of_the_case_and_sees_each_decision() {
    // The user looks at one proposal while the agent waits: asked each
    // second, the answer is of the case, and a decision of another is
    // told at the next ask.
    let mut core = opened();
    let other = proposal(&mut core, |core| {
        applied(&core.set_text("G2", TextField::Statement, "The brake is safe."));
    });
    let looked_at = match core.start_proposal(None, None, AT) {
        EditResult::Shown {
            proposal: Some(id), ..
        } => id,
        other => panic!("not started: {other:?}"),
    };
    applied(&core.set_text("G3", TextField::Statement, "Detected within 50 ms."));
    let start = since(&mut core);
    let state = core_state(&mut core);
    for _ in 0..3 {
        let none = changes(&mut core, &start);
        assert!(!none.changed, "{none:?}");
        assert_eq!(none.of.state, state);
    }
    // The open proposal is still the one shown, with its edit.
    assert_eq!(
        core.element("G3").and_then(|element| element.statement),
        Some("Detected within 50 ms.".to_owned())
    );
    // An edit in the open proposal tells nothing of the case.
    applied(&core.set_text("G3", TextField::Name, "Braking"));
    assert!(!changes(&mut core, &start).changed);
    // Closed, and another rejected: told at the next ask.
    assert!(matches!(core.close_proposal(AT), EditResult::Shown { .. }));
    assert!(matches!(
        core.reject_proposal(&other, None, Some("No."), AT),
        ReviewResult::Done { .. }
    ));
    let told = changes(&mut core, &start);
    assert_eq!(ids(&told.rejected), [other.as_str()]);
    assert!(!ids(&told.rebased).contains(&looked_at.as_str()));
}

/// Each proposal as `review` gives it now.
fn reviewed(core: &mut Core) -> Vec<af_agent::Proposal> {
    match core.answer(Request::Review(ReviewRequest::default()), context("file-1")) {
        Ok(Answer::Review(review)) => review.proposals,
        other => panic!("{other:?}"),
    }
}

#[test]
fn issue_973_a_decided_proposal_is_told_as_decided_once_never_as_stale() {
    // The authoring trial: every accepted proposal was read back stale, as
    // the case it was made against is no longer the case once accepted.
    let mut core = opened();
    let first = proposal(&mut core, |core| {
        applied(&core.set_text("G2", TextField::Statement, "The brake is safe."));
    });
    let second = proposal(&mut core, |core| {
        applied(&core.set_text("G3", TextField::Statement, "Detected within 50 ms."));
    });
    let refused = proposal(&mut core, |core| {
        applied(&core.set_text("G2", TextField::Name, "Brake"));
    });
    let start = since(&mut core);
    assert!(!matches!(
        core.accept_proposal(&first, None, Some("Bo"), AT),
        EditResult::Refused { .. }
    ));
    let told = changes(&mut core, &start);
    assert_eq!(ids(&told.accepted), [first.as_str()], "{told:?}");
    assert_eq!(told.accepted[0].state, "decided");
    assert_eq!(told.accepted[0].stale_reason, None);
    assert!(!ids(&told.stale).contains(&first.as_str()), "{told:?}");
    // Told once: another accept moves the case again, and tells only it.
    assert!(!matches!(
        core.accept_proposal(&second, None, Some("Bo"), AT),
        EditResult::Refused { .. }
    ));
    assert!(matches!(
        core.reject_proposal(&refused, Some("Bo"), Some("Keep its name."), AT),
        ReviewResult::Done { .. }
    ));
    let next = changes(&mut core, &told.since);
    assert_eq!(ids(&next.accepted), [second.as_str()], "{next:?}");
    assert_eq!(ids(&next.rejected), [refused.as_str()], "{next:?}");
    assert!(next.stale.is_empty() && next.rebased.is_empty(), "{next:?}");
    assert!(!changes(&mut core, &next.since).changed);
    // `review` says the same of each: decided, with no reason.
    for each in reviewed(&mut core) {
        assert_eq!(
            (each.state.as_str(), each.stale_reason.is_none()),
            ("decided", true),
            "{each:?}"
        );
    }
}
