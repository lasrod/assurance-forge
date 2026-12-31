//! Proposals built on others (AU4 of `docs/roadmap/agent-authoring.md`): an
//! agent's proposal `after` another runs on what that one leaves, is
//! accepted with it or after it, is made again after it when the case
//! changes, and is stale when that one is rejected or stale.

use af_agent::{Answer, Request};
use af_api::AgentContext;
use af_api::contract::{
    EditResult, ElementKind, OpenResult, ProposalState, ProposalStatus, ReviewProposal,
    ReviewResult, TextField,
};
use af_api::{Core, RecoveryCopy};
use af_layout::Style;

const AT: f64 = 1_764_000_000_000.0;

fn context() -> AgentContext<'static> {
    AgentContext {
        answerer: "app-1",
        case: "prechecks.sacm.xmi",
        client: Some("Claude Code"),
        session: "s1",
        at: AT,
        mode: af_agent::modes::APPLICATION,
    }
}

fn sample() -> Vec<u8> {
    let path = format!(
        "{}/../../testdata/sacm/prechecks.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"))
}

fn opened() -> Core {
    let mut core = Core::without_fonts(Style::default(), "en");
    assert!(
        matches!(core.open(&sample()), OpenResult::Opened { .. }),
        "setup"
    );
    core
}

fn state(core: &mut Core) -> String {
    match core.answer(Request::CaseOverview, context()) {
        Ok(Answer::Overview(overview)) => overview.of.state,
        other => panic!("{other:?}"),
    }
}

/// A proposal's id and what each of its commands created.
type Filed = (String, Vec<Vec<String>>);
/// A refusal's code and arguments.
type Refused = (String, Vec<String>);

/// An agent's proposal of `commands`, built on `after` if given: its id and
/// what each command created, or the refusal's code and arguments.
fn propose(
    core: &mut Core,
    commands: &serde_json::Value,
    after: Option<&str>,
) -> Result<Filed, Refused> {
    let state = state(core);
    let commands = commands
        .as_array()
        .cloned()
        .unwrap_or_default()
        .into_iter()
        .map(|command| af_agent::ProposedCommand(command.as_object().cloned().unwrap_or_default()))
        .collect();
    match core.answer(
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
    ) {
        Ok(Answer::Proposed(proposed)) => Ok((
            proposed.proposal.unwrap_or_else(|| panic!("filed")),
            proposed.created,
        )),
        Ok(other) => panic!("{other:?}"),
        Err(refusal) => Err((refusal.code, refusal.arguments)),
    }
}

/// A Goal added under `parent` with `text` as its statement: its id.
fn goal_under(core: &mut Core, parent: &str, text: &str) -> (String, String) {
    let add =
        serde_json::json!({ "command": "add", "parent": parent, "kind": "Goal", "package": null });
    let state = state(core);
    let preview = core
        .answer(
            Request::Propose(af_agent::ProposeRequest {
                commands: vec![af_agent::ProposedCommand(
                    add.as_object().cloned().unwrap_or_default(),
                )],
                answers: Vec::new(),
                state,
                preview: Some(true),
                reviewer: None,
                after: None,
                new_pattern: None,
                why: None,
            }),
            context(),
        )
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    let Answer::Proposed(preview) = preview else {
        panic!("preview");
    };
    let made = preview.created[0].clone();
    let mut given = add;
    given["created"] = serde_json::json!(made);
    let goal = made[0].clone();
    let (id, _) = propose(
        core,
        &serde_json::json!([given, { "command": "setText", "element": goal, "field": "Statement",
            "text": text, "language": "en" }]),
        None,
    )
    .unwrap_or_else(|refused| panic!("{refused:?}"));
    (id, goal)
}

/// A Solution under `goal`, built on `after`: the proposal's id and the
/// Solution's.
fn solution_under(core: &mut Core, goal: &str, text: &str, after: &str) -> (String, String) {
    let add = serde_json::json!({ "command": "add", "parent": goal, "kind": "Solution", "package": null });
    let (id, created) = propose(core, &serde_json::json!([add]), Some(after))
        .unwrap_or_else(|refused| panic!("{refused:?}"));
    let solution = created[0][0].clone();
    // Its statement, in a second proposal built on this one.
    let (named, _) = propose(
        core,
        &serde_json::json!([{ "command": "setText", "element": solution, "field": "Statement",
            "text": text, "language": "en" }]),
        Some(&id),
    )
    .unwrap_or_else(|refused| panic!("{refused:?}"));
    (format!("{id} {named}"), solution)
}

fn of(core: &Core, id: &str) -> ReviewProposal {
    core.review()
        .and_then(|review| {
            review
                .proposals
                .into_iter()
                .find(|proposal| proposal.id == id)
        })
        .unwrap_or_else(|| panic!("no {id}"))
}

fn held(core: &Core, id: &str) -> (String, Vec<String>) {
    let proposal = of(core, id);
    assert_eq!(proposal.state, ProposalState::Stale, "{proposal:?}");
    let held = proposal
        .held
        .unwrap_or_else(|| panic!("stale with no reason: {id}"));
    (held.code, held.arguments)
}

fn refused(result: EditResult) -> String {
    match result {
        EditResult::Refused { code } => code,
        other => panic!("not refused: {other:?}"),
    }
}

fn statement(core: &Core, id: &str) -> Option<String> {
    core.element(id).and_then(|element| element.statement)
}

fn strings(list: &[&str]) -> Vec<String> {
    list.iter().map(|each| (*each).to_owned()).collect()
}

#[test]
fn au4_built_on_another_it_names_what_that_one_made_and_is_accepted_after_it() {
    let mut core = opened();
    let (p1, goal) = goal_under(&mut core, "G3", "Braking is commanded only by the driver.");
    // A Solution under the Goal P1 proposes, which the case has not.
    let solution = serde_json::json!([{ "command": "add", "parent": goal, "kind": "Solution", "package": null }]);
    assert_eq!(
        propose(&mut core, &solution, None).map(|(id, _)| id),
        Err((
            "AF-REVIEW-029".to_owned(),
            vec!["1".to_owned(), goal.clone()]
        ))
    );
    let (p2, _) = propose(&mut core, &solution, Some(&p1)).unwrap_or_else(|r| panic!("{r:?}"));
    let built = of(&core, &p2);
    assert_eq!(built.after.as_deref(), Some(p1.as_str()));
    assert_eq!(built.state, ProposalState::Current);
    assert_eq!(of(&core, &p1).chain, vec![p1.clone(), p2.clone()]);
    assert_eq!(of(&core, &p1).built_on_it, vec![p2.clone()]);
    // Not before the one it is built on.
    assert_eq!(
        refused(core.accept_proposal(&p2, None, None, AT)),
        "AF-REVIEW-032"
    );
    // P1 accepted alone: the case is what P2 was made on, and P2 is current,
    // built on none, and accepted in its turn.
    assert!(!matches!(
        core.accept_proposal(&p1, None, None, AT),
        EditResult::Refused { .. }
    ));
    let now = of(&core, &p2);
    assert_eq!((now.state, now.after), (ProposalState::Current, None));
    assert!(!matches!(
        core.accept_proposal(&p2, None, None, AT),
        EditResult::Refused { .. }
    ));
    assert!(core.element(&goal).is_some());
}

#[test]
fn au4_a_chain_is_accepted_as_one_undo_step_each_recorded_accepted() {
    let mut core = opened();
    let (p1, goal) = goal_under(&mut core, "G3", "Braking is commanded only by the driver.");
    let (pair, solution) = solution_under(&mut core, &goal, "Brake pedal test report.", &p1);
    let ids: Vec<String> = std::iter::once(p1.clone())
        .chain(pair.split(' ').map(str::to_owned))
        .collect();
    assert_eq!(of(&core, &p1).chain, ids);
    // A list that is not the chain is refused: P1 and the last without the
    // one between.
    assert_eq!(
        refused(core.accept_chain(&[ids[0].clone(), ids[2].clone()], &[None, None], None, AT)),
        "AF-REVIEW-032"
    );
    assert_eq!(statement(&core, &goal), None);
    assert!(!matches!(
        core.accept_chain(&ids, &[None, None, None], Some("Bo"), AT),
        EditResult::Refused { .. }
    ));
    assert_eq!(
        statement(&core, &goal).as_deref(),
        Some("Braking is commanded only by the driver.")
    );
    assert_eq!(
        statement(&core, &solution).as_deref(),
        Some("Brake pedal test report.")
    );
    let review = core.review().unwrap_or_else(|| panic!("review"));
    for id in &ids {
        let proposal = review
            .proposals
            .iter()
            .find(|proposal| &proposal.id == id)
            .unwrap_or_else(|| panic!("{id}"));
        assert!(
            matches!(&proposal.status, ProposalStatus::Accepted { by: Some(by), .. } if by == "Bo"),
            "{proposal:?}"
        );
    }
    // One undo step takes the whole chain back; the review stays.
    assert!(!matches!(core.undo(), EditResult::Refused { .. }));
    assert!(core.element(&goal).is_none());
    assert!(matches!(
        of(&core, &ids[2]).status,
        ProposalStatus::Accepted { .. }
    ));
}

#[test]
fn au4_rejecting_the_one_built_on_leaves_those_after_it_stale_each_naming_its_own() {
    let mut core = opened();
    let (p1, goal) = goal_under(&mut core, "G3", "Braking is commanded only by the driver.");
    let (pair, _) = solution_under(&mut core, &goal, "Brake pedal test report.", &p1);
    let after: Vec<&str> = pair.split(' ').collect();
    assert_eq!(of(&core, &p1).built_on_it, strings(&after));
    assert!(matches!(
        core.reject_proposal(&p1, None, Some("Not this goal."), AT),
        ReviewResult::Done { .. }
    ));
    assert_eq!(
        held(&core, after[0]),
        ("AF-REVIEW-033".to_owned(), strings(&[after[0], &p1]))
    );
    assert_eq!(
        held(&core, after[1]),
        ("AF-REVIEW-033".to_owned(), strings(&[after[1], after[0]]))
    );
    // A stale one is not opened, nor made again while the one it is built
    // on is gone.
    assert_eq!(refused(core.open_proposal(after[0])), "AF-REVIEW-013");
    assert!(matches!(
        core.remake_proposal(after[0], AT),
        ReviewResult::Refused { code, .. } if code == "AF-REVIEW-033"
    ));
}

#[test]
fn au4_a_change_of_the_case_makes_the_one_built_on_again_first_and_gives_its_new_ids() {
    let mut core = opened();
    // The user's Goal under S1, made against the same case as the agent's
    // P2: both give their Goal the same id.
    let p1 = match core.start_proposal(None, None, AT) {
        EditResult::Shown {
            proposal: Some(id), ..
        } => id,
        other => panic!("{other:?}"),
    };
    let users = match core.add(Some("S1"), ElementKind::Goal, core.revision()) {
        EditResult::Applied {
            element: Some(element),
            ..
        } => element,
        other => panic!("{other:?}"),
    };
    assert!(matches!(
        core.set_text(&users, TextField::Statement, "The user's goal."),
        EditResult::Applied { .. }
    ));
    assert!(matches!(core.close_proposal(AT), EditResult::Shown { .. }));
    let (p2, goal) = goal_under(&mut core, "S1", "The agent's goal.");
    assert_eq!(goal, users, "setup: the same id");
    let (pair, solution) = solution_under(&mut core, &goal, "Brake pedal test report.", &p2);
    let after: Vec<&str> = pair.split(' ').collect();
    // The user's accepted: P2 is made again with its Goal another id, and
    // those after it are given it, not checked against what P2 changes.
    assert!(!matches!(
        core.accept_proposal(&p1, None, None, AT),
        EditResult::Refused { .. }
    ));
    let made = of(&core, &p2);
    assert_eq!(made.state, ProposalState::Current, "{made:?}");
    let now = made.changes[0].created[0].clone();
    assert_ne!(now, goal);
    let first = of(&core, after[0]);
    assert_eq!(first.state, ProposalState::Current, "{first:?}");
    assert_eq!(first.changes[0].elements[0].id, now, "{first:?}");
    let second = of(&core, after[1]);
    assert_eq!(second.state, ProposalState::Current, "{second:?}");
    // The Solution keeps its id, as the Goal it is under was the only one
    // renumbered, and the chain is accepted whole on the case as it is.
    let ids = [p2.clone(), after[0].to_owned(), after[1].to_owned()];
    assert!(!matches!(
        core.accept_chain(&ids, &[None, None, None], None, AT),
        EditResult::Refused { .. }
    ));
    let solution_now = second.changes[0].elements[0].id.clone();
    assert_eq!(
        statement(&core, &solution_now).as_deref(),
        Some("Brake pedal test report.")
    );
    let _ = solution;
    assert_eq!(statement(&core, &now).as_deref(), Some("The agent's goal."));
}

#[test]
fn au4_the_one_built_on_held_stale_by_the_case_holds_those_after_it_stale() {
    let mut core = opened();
    // P1 adds a Goal under G3 and rewords G3; the user rewords G3 in the
    // case: P1 meets the change.
    let add =
        serde_json::json!({ "command": "add", "parent": "G3", "kind": "Goal", "package": null });
    let (p1, created) = propose(
        &mut core,
        &serde_json::json!([add, { "command": "setText", "element": "G3", "field": "Statement",
            "text": "Reworded by the agent.", "language": "en" }]),
        None,
    )
    .unwrap_or_else(|r| panic!("{r:?}"));
    let goal = created[0][0].clone();
    let (p2, _) = propose(
        &mut core,
        &serde_json::json!([{ "command": "add", "parent": goal, "kind": "Solution", "package": null }]),
        Some(&p1),
    )
    .unwrap_or_else(|r| panic!("{r:?}"));
    assert!(matches!(
        core.set_text("G3", TextField::Statement, "Reworded by the user."),
        EditResult::Applied { .. }
    ));
    assert_eq!(held(&core, &p1).0, "AF-REVIEW-030");
    assert_eq!(
        held(&core, &p2),
        ("AF-REVIEW-033".to_owned(), strings(&[&p2, &p1]))
    );
    // Undone back, both are current again (PP2).
    assert!(!matches!(core.undo(), EditResult::Refused { .. }));
    assert_eq!(of(&core, &p2).state, ProposalState::Current);
}

#[test]
fn au4_after_the_proposal_the_user_has_open_is_taken_on_it_as_it_is() {
    let mut core = opened();
    let (p1, goal) = goal_under(&mut core, "G3", "Braking is commanded only by the driver.");
    assert!(matches!(core.open_proposal(&p1), EditResult::Shown { .. }));
    // The user rewords P1's Goal before the agent builds on P1 (#974).
    assert!(matches!(
        core.set_text(&goal, TextField::Statement, "Reworded in P1."),
        EditResult::Applied { .. }
    ));
    let solution = serde_json::json!([{ "command": "add", "parent": goal, "kind": "Solution", "package": null }]);
    let (p2, _) = propose(&mut core, &solution, Some(&p1)).unwrap_or_else(|r| panic!("{r:?}"));
    let built = of(&core, &p2);
    assert_eq!(built.after.as_deref(), Some(p1.as_str()));
    assert_eq!(built.state, ProposalState::Current, "{built:?}");
    // Closed with nothing changed since P2 was filed: P2 was made on P1 as
    // it is, and stays current.
    assert!(matches!(core.close_proposal(AT), EditResult::Shown { .. }));
    let built = of(&core, &p2);
    assert_eq!(built.state, ProposalState::Current, "{built:?}");
    assert!(built.held.is_none(), "{built:?}");
    // Opened, a proposal built on another shows that one's changes as its.
    assert!(matches!(core.open_proposal(&p2), EditResult::Shown { .. }));
    let proposing = core.proposing().unwrap_or_else(|| panic!("open"));
    let theirs = proposing.after.unwrap_or_else(|| panic!("built on P1"));
    assert_eq!(theirs.ids, vec![p1.clone()]);
    assert!(theirs.added.contains(&goal), "{theirs:?}");
    assert!(!proposing.added.contains(&goal), "{:?}", proposing.added);
    assert!(!proposing.added.is_empty());
    assert!(matches!(core.close_proposal(AT), EditResult::Shown { .. }));
    // Accepted as a chain, the Solution is under the Goal as reworded.
    assert!(!matches!(
        core.accept_chain(&[p1, p2], &[None, None], None, AT),
        EditResult::Refused { .. }
    ));
    assert_eq!(statement(&core, &goal).as_deref(), Some("Reworded in P1."));
}

#[test]
fn au4_built_on_the_open_one_then_edited_is_held_stale_until_made_again() {
    let mut core = opened();
    let (p1, goal) = goal_under(&mut core, "G3", "Braking is commanded only by the driver.");
    assert!(matches!(core.open_proposal(&p1), EditResult::Shown { .. }));
    let solution = serde_json::json!([{ "command": "add", "parent": goal, "kind": "Solution", "package": null }]);
    let (p2, _) = propose(&mut core, &solution, Some(&p1)).unwrap_or_else(|r| panic!("{r:?}"));
    // The user then rewords P1's Goal in P1, and closes it (#974).
    assert!(matches!(
        core.set_text(&goal, TextField::Statement, "Reworded in P1."),
        EditResult::Applied { .. }
    ));
    assert!(matches!(core.close_proposal(AT), EditResult::Shown { .. }));
    assert_eq!(
        held(&core, &p2),
        ("AF-REVIEW-034".to_owned(), strings(&[&p2, &p1]))
    );
    assert_eq!(
        refused(core.accept_chain(&[p1.clone(), p2.clone()], &[None, None], None, AT)),
        "AF-REVIEW-013"
    );
    // Made again on P1 as it is now, it is current, and the chain is
    // accepted.
    assert!(matches!(
        core.remake_proposal(&p2, AT),
        ReviewResult::Done { .. }
    ));
    assert_eq!(of(&core, &p2).state, ProposalState::Current);
    assert!(!matches!(
        core.accept_chain(&[p1, p2], &[None, None], None, AT),
        EditResult::Refused { .. }
    ));
    assert_eq!(statement(&core, &goal).as_deref(), Some("Reworded in P1."));
}

#[test]
fn au4_after_one_built_on_the_proposal_the_user_has_open_is_taken() {
    let mut core = opened();
    let (p1, goal) = goal_under(&mut core, "G3", "Braking is commanded only by the driver.");
    let solution = serde_json::json!([{ "command": "add", "parent": goal, "kind": "Solution", "package": null }]);
    let (p2, _) = propose(&mut core, &solution, Some(&p1)).unwrap_or_else(|r| panic!("{r:?}"));
    assert!(matches!(core.open_proposal(&p1), EditResult::Shown { .. }));
    let more = serde_json::json!([{ "command": "setText", "element": "G1", "field": "Statement",
        "text": "More.", "language": "en" }]);
    let (p3, _) = propose(&mut core, &more, Some(&p2)).unwrap_or_else(|r| panic!("{r:?}"));
    assert_eq!(of(&core, &p3).state, ProposalState::Current);
    // P1 edited: P2 and P3, built on it, are held stale with it (#974).
    assert!(matches!(
        core.set_text(&goal, TextField::Statement, "Reworded in P1."),
        EditResult::Applied { .. }
    ));
    assert!(matches!(core.close_proposal(AT), EditResult::Shown { .. }));
    assert_eq!(
        held(&core, &p3),
        ("AF-REVIEW-034".to_owned(), strings(&[&p3, &p2]))
    );
    // P2 made again: P3 with it.
    assert!(matches!(
        core.remake_proposal(&p2, AT),
        ReviewResult::Done { .. }
    ));
    assert_eq!(of(&core, &p3).state, ProposalState::Current);
}

#[test]
fn au4_a_copy_holds_one_built_on_the_open_one_edited_since_stale() {
    let mut core = opened();
    let (p1, goal) = goal_under(&mut core, "G3", "Braking is commanded only by the driver.");
    assert!(matches!(core.open_proposal(&p1), EditResult::Shown { .. }));
    let solution = serde_json::json!([{ "command": "add", "parent": goal, "kind": "Solution", "package": null }]);
    let (p2, _) = propose(&mut core, &solution, Some(&p1)).unwrap_or_else(|r| panic!("{r:?}"));
    let restored = |core: &Core| {
        let copy = match core.recovery_copy("case.sacm.xmi", AT) {
            RecoveryCopy::Keep { copy, .. } => copy,
            other => panic!("{other:?}"),
        };
        let mut again = opened();
        assert!(!matches!(
            again.restore(copy.as_bytes()),
            EditResult::Refused { .. }
        ));
        again
    };
    // A crash never closes P1: unedited since P2, P2 is current in the copy.
    assert_eq!(of(&restored(&core), &p2).state, ProposalState::Current);
    // Edited since, P2 is held stale in the copy as the close would hold it
    // (#974).
    assert!(matches!(
        core.set_text(&goal, TextField::Statement, "Reworded in P1."),
        EditResult::Applied { .. }
    ));
    assert_eq!(
        held(&restored(&core), &p2),
        ("AF-REVIEW-034".to_owned(), strings(&[&p2, &p1]))
    );
}

#[test]
fn au4_built_on_a_started_proposal_dropped_unchanged_is_built_on_none() {
    let mut core = opened();
    let started = match core.start_proposal(None, None, AT) {
        EditResult::Shown {
            proposal: Some(id), ..
        } => id,
        other => panic!("{other:?}"),
    };
    let more = serde_json::json!([{ "command": "setText", "element": "G1", "field": "Statement",
        "text": "More.", "language": "en" }]);
    let (p2, _) = propose(&mut core, &more, Some(&started)).unwrap_or_else(|r| panic!("{r:?}"));
    // The copy leaves out the started one, which holds no command, and is
    // read back with P2 built on none (#974).
    let copy = match core.recovery_copy("case.sacm.xmi", AT) {
        RecoveryCopy::Keep { copy, .. } => copy,
        other => panic!("{other:?}"),
    };
    let mut again = opened();
    assert!(!matches!(
        again.restore(copy.as_bytes()),
        EditResult::Refused { .. }
    ));
    let restored = of(&again, &p2);
    assert_eq!(
        (restored.state, restored.after),
        (ProposalState::Current, None)
    );
    // Closed unchanged, the started one is dropped: P2 is built on none,
    // and the report reads back.
    assert!(matches!(core.close_proposal(AT), EditResult::Shown { .. }));
    let made = of(&core, &p2);
    assert_eq!((made.state, made.after), (ProposalState::Current, None));
    let json = match core.write_review("case.sacm.xmi", AT) {
        af_api::contract::ReviewWrite::Written { json, .. } => json,
        other => panic!("{other:?}"),
    };
    let mut read = opened();
    assert!(!matches!(
        read.open_review(json.as_bytes(), AT),
        af_api::contract::ReviewOpened::Refused { .. }
    ));
}

#[test]
fn au4_built_while_open_on_one_built_on_it_is_held_when_it_changed_since() {
    let mut core = opened();
    let (p1, goal) = goal_under(&mut core, "G3", "Braking is commanded only by the driver.");
    let solution = serde_json::json!([{ "command": "add", "parent": goal, "kind": "Solution", "package": null }]);
    let (p2, _) = propose(&mut core, &solution, Some(&p1)).unwrap_or_else(|r| panic!("{r:?}"));
    // P3 is built on P2 while P1 is open and reworded; the user then takes
    // the rewording back: P1 is as it was opened, so P2 stands, but P3 was
    // made on P1 reworded (#974).
    assert!(matches!(core.open_proposal(&p1), EditResult::Shown { .. }));
    assert!(matches!(
        core.set_text(&goal, TextField::Statement, "Reworded in P1."),
        EditResult::Applied { .. }
    ));
    let more = serde_json::json!([{ "command": "setText", "element": "G1", "field": "Statement",
        "text": "More.", "language": "en" }]);
    let (p3, _) = propose(&mut core, &more, Some(&p2)).unwrap_or_else(|r| panic!("{r:?}"));
    assert!(!matches!(core.undo(), EditResult::Refused { .. }));
    assert!(matches!(core.close_proposal(AT), EditResult::Shown { .. }));
    assert_eq!(of(&core, &p2).state, ProposalState::Current);
    assert_eq!(
        held(&core, &p3),
        ("AF-REVIEW-034".to_owned(), strings(&[&p3, &p2]))
    );
    assert!(matches!(
        core.remake_proposal(&p3, AT),
        ReviewResult::Done { .. }
    ));
    assert_eq!(of(&core, &p3).state, ProposalState::Current);
}

#[test]
fn au4_a_copy_and_a_report_keep_what_each_is_built_on() {
    let mut core = opened();
    let (p1, goal) = goal_under(&mut core, "G3", "Braking is commanded only by the driver.");
    let solution = serde_json::json!([{ "command": "add", "parent": goal, "kind": "Solution", "package": null }]);
    let (p2, _) = propose(&mut core, &solution, Some(&p1)).unwrap_or_else(|r| panic!("{r:?}"));
    // The recovery copy.
    let copy = match core.recovery_copy("case.sacm.xmi", AT) {
        RecoveryCopy::Keep { copy, .. } => copy,
        other => panic!("{other:?}"),
    };
    let mut again = opened();
    assert!(!matches!(
        again.restore(copy.as_bytes()),
        EditResult::Refused { .. }
    ));
    let restored = of(&again, &p2);
    assert_eq!(restored.after.as_deref(), Some(p1.as_str()));
    assert_eq!(restored.state, ProposalState::Current);
    // The report.
    let json = match core.write_review("case.sacm.xmi", AT) {
        af_api::contract::ReviewWrite::Written { json, .. } => json,
        other => panic!("{other:?}"),
    };
    let mut read = opened();
    assert!(matches!(
        read.open_review(json.as_bytes(), AT),
        af_api::contract::ReviewOpened::Opened { .. }
    ));
    let read_back = of(&read, &p2);
    assert_eq!(read_back.after.as_deref(), Some(p1.as_str()));
    assert_eq!(read_back.state, ProposalState::Current);
}

/// The report the interface's tests open (`ui/e2e/fixtures`): P1 a Goal
/// under G3, P2 a Solution under it built on P1, and P3 the Solution's
/// statement built on P2. Written again with `AF_UPDATE_FIXTURES` set.
#[test]
fn au4_the_interface_fixture_is_a_chain_of_three() {
    let mut core = opened();
    let (p1, goal) = goal_under(&mut core, "G3", "Braking is commanded only by the driver.");
    let (pair, _) = solution_under(&mut core, &goal, "Brake pedal test report.", &p1);
    assert_eq!(pair, "P2 P3");
    let json = match core.write_review("prechecks.sacm.xmi", AT) {
        af_api::contract::ReviewWrite::Written { json, .. } => json,
        other => panic!("{other:?}"),
    };
    let path = format!(
        "{}/../../ui/e2e/fixtures/chain.review.json",
        env!("CARGO_MANIFEST_DIR")
    );
    if std::env::var_os("AF_UPDATE_FIXTURES").is_some() {
        let _ = std::fs::create_dir_all(format!(
            "{}/../../ui/e2e/fixtures",
            env!("CARGO_MANIFEST_DIR")
        ));
        std::fs::write(&path, &json).unwrap_or_else(|error| panic!("{path}: {error}"));
    }
    let held = std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{path}: {error}"));
    assert_eq!(
        held.replace("\r\n", "\n"),
        json,
        "the fixture is the report"
    );
}

#[test]
fn au4_accepted_alone_those_built_on_it_and_on_them_are_current() {
    let mut core = opened();
    let (p1, goal) = goal_under(&mut core, "G3", "Braking is commanded only by the driver.");
    let (pair, _) = solution_under(&mut core, &goal, "Brake pedal test report.", &p1);
    let after: Vec<&str> = pair.split(' ').collect();
    assert!(!matches!(
        core.accept_proposal(&p1, None, None, AT),
        EditResult::Refused { .. }
    ));
    // P2 is built on none now; P3 is still built on P2, and both current.
    let second = of(&core, after[0]);
    assert_eq!((second.state, second.after), (ProposalState::Current, None));
    let third = of(&core, after[1]);
    assert_eq!(third.state, ProposalState::Current, "{third:?}");
    assert_eq!(third.after.as_deref(), Some(after[0]));
    assert_eq!(of(&core, after[0]).chain, strings(&after));
}

#[test]
fn au4_the_one_built_on_edited_holds_those_after_it_stale_until_made_again() {
    let mut core = opened();
    let (p1, goal) = goal_under(&mut core, "G3", "Braking is commanded only by the driver.");
    let (pair, _) = solution_under(&mut core, &goal, "Brake pedal test report.", &p1);
    let after: Vec<&str> = pair.split(' ').collect();
    // The user rewords P1's Goal in P1.
    assert!(matches!(core.open_proposal(&p1), EditResult::Shown { .. }));
    assert!(matches!(
        core.set_text(&goal, TextField::Statement, "Reworded in P1."),
        EditResult::Applied { .. }
    ));
    assert!(matches!(core.close_proposal(AT), EditResult::Shown { .. }));
    assert_eq!(
        held(&core, after[0]),
        ("AF-REVIEW-034".to_owned(), strings(&[after[0], &p1]))
    );
    assert_eq!(
        held(&core, after[1]),
        ("AF-REVIEW-034".to_owned(), strings(&[after[1], after[0]]))
    );
    // Made again on P1 as it is now, each in turn.
    for id in &after {
        assert!(
            matches!(core.remake_proposal(id, AT), ReviewResult::Done { .. }),
            "{id}"
        );
        assert_eq!(of(&core, id).state, ProposalState::Current, "{id}");
    }
}

#[test]
fn au4_a_chain_refused_leaves_the_proposal_open_shown_and_is_offered_only_while_current() {
    let mut core = opened();
    let (p1, goal) = goal_under(&mut core, "G3", "Braking is commanded only by the driver.");
    // P2 also rewords G1, which the user then rewords in the case.
    let (p2, _) = propose(
        &mut core,
        &serde_json::json!([
            { "command": "add", "parent": goal, "kind": "Solution", "package": null },
            { "command": "setText", "element": "G1", "field": "Statement",
              "text": "Reworded by the agent.", "language": "en" }
        ]),
        Some(&p1),
    )
    .unwrap_or_else(|r| panic!("{r:?}"));
    assert!(matches!(
        core.set_text("G1", TextField::Statement, "Reworded by the user."),
        EditResult::Applied { .. }
    ));
    assert_eq!(of(&core, &p1).state, ProposalState::Current);
    assert_eq!(held(&core, &p2).0, "AF-REVIEW-030");
    assert!(of(&core, &p1).chain.is_empty());
    assert!(matches!(core.open_proposal(&p1), EditResult::Shown { .. }));
    assert_eq!(
        refused(core.accept_chain(&[p1.clone(), p2], &[None, None], None, AT)),
        "AF-REVIEW-013"
    );
    assert_eq!(core.proposing().map(|shown| shown.id), Some(p1));
}

#[test]
fn au4_a_report_or_a_copy_built_on_itself_or_a_later_one_is_not_read() {
    let mut core = opened();
    let (p1, goal) = goal_under(&mut core, "G3", "Braking is commanded only by the driver.");
    let solution = serde_json::json!([{ "command": "add", "parent": goal, "kind": "Solution", "package": null }]);
    let (p2, _) = propose(&mut core, &solution, Some(&p1)).unwrap_or_else(|r| panic!("{r:?}"));
    let json = match core.write_review("case.sacm.xmi", AT) {
        af_api::contract::ReviewWrite::Written { json, .. } => json,
        other => panic!("{other:?}"),
    };
    let mut report: serde_json::Value =
        serde_json::from_str(&json).unwrap_or_else(|error| panic!("{error}"));
    for (first, second) in [(p1.clone(), p1.clone()), (p2.clone(), p1.clone())] {
        report["proposals"][0]["after"] = first.clone().into();
        report["proposals"][1]["after"] = second.into();
        let bytes = serde_json::to_vec(&report).unwrap_or_default();
        let mut read = opened();
        assert!(
            matches!(
                read.open_review(&bytes, AT),
                af_api::contract::ReviewOpened::Refused { .. }
            ),
            "{first}"
        );
    }
    let copy = match core.recovery_copy("case.sacm.xmi", AT) {
        RecoveryCopy::Keep { copy, .. } => copy,
        other => panic!("{other:?}"),
    };
    let looped = copy.replacen(
        &format!("\"id\":\"{p1}\""),
        &format!("\"id\":\"{p1}\",\"after\":\"{p2}\""),
        1,
    );
    assert_ne!(looped, copy, "setup");
    let again = opened();
    assert!(matches!(
        again.read_recovery(looped.as_bytes()),
        af_api::FoundRecovery::Unreadable { .. }
    ));
}

#[test]
fn au4_one_stale_on_its_own_keeps_why_when_the_one_it_is_built_on_is_accepted() {
    let mut core = opened();
    let (p1, goal) = goal_under(&mut core, "G3", "Braking is commanded only by the driver.");
    // P2, built on P1, also rewords G1, which the user then rewords: P1
    // is current, P2 meets the change.
    let (p2, _) = propose(
        &mut core,
        &serde_json::json!([
            { "command": "add", "parent": goal, "kind": "Solution", "package": null },
            { "command": "setText", "element": "G1", "field": "Statement",
              "text": "Reworded by the agent.", "language": "en" }
        ]),
        Some(&p1),
    )
    .unwrap_or_else(|r| panic!("{r:?}"));
    assert!(matches!(
        core.set_text("G1", TextField::Statement, "Reworded by the user."),
        EditResult::Applied { .. }
    ));
    assert!(!matches!(
        core.accept_proposal(&p1, None, None, AT),
        EditResult::Refused { .. }
    ));
    // Still stale, with its own reason: not made current over the user's
    // wording.
    assert_eq!(held(&core, &p2).0, "AF-REVIEW-030");
    assert_eq!(
        statement(&core, "G1").as_deref(),
        Some("Reworded by the user.")
    );
    // Made again by the user, it runs on the case P1 left, built on none.
    assert!(matches!(
        core.remake_proposal(&p2, AT),
        ReviewResult::Done { .. }
    ));
    let made = of(&core, &p2);
    assert_eq!((made.state, made.after), (ProposalState::Current, None));
}

#[test]
fn au4_made_again_those_built_on_it_are_made_again_with_it() {
    let mut core = opened();
    let (p1, goal) = goal_under(&mut core, "G3", "Braking is commanded only by the driver.");
    let (pair, _) = solution_under(&mut core, &goal, "Brake pedal test report.", &p1);
    let after: Vec<&str> = pair.split(' ').collect();
    assert!(matches!(core.open_proposal(&p1), EditResult::Shown { .. }));
    assert!(matches!(
        core.set_text(&goal, TextField::Statement, "Reworded in P1."),
        EditResult::Applied { .. }
    ));
    assert!(matches!(core.close_proposal(AT), EditResult::Shown { .. }));
    assert_eq!(held(&core, after[1]).0, "AF-REVIEW-034");
    // P2 made again: P3, built on it, with it.
    assert!(matches!(
        core.remake_proposal(after[0], AT),
        ReviewResult::Done { .. }
    ));
    assert_eq!(of(&core, after[1]).state, ProposalState::Current);
}

/// The review of `core` read back from its report and from its recovery
/// copy, each into a newly opened case.
fn read_back(core: &Core) -> (Core, Core) {
    let json = match core.write_review("case.sacm.xmi", AT) {
        af_api::contract::ReviewWrite::Written { json, .. } => json,
        other => panic!("{other:?}"),
    };
    let mut reopened = opened();
    assert!(
        matches!(
            reopened.open_review(json.as_bytes(), AT),
            af_api::contract::ReviewOpened::Opened { .. }
        ),
        "{json}"
    );
    let copy = match core.recovery_copy("case.sacm.xmi", AT) {
        RecoveryCopy::Keep { copy, .. } => copy,
        other => panic!("{other:?}"),
    };
    let mut restored = opened();
    assert!(!matches!(
        restored.restore(copy.as_bytes()),
        EditResult::Refused { .. }
    ));
    (reopened, restored)
}

#[test]
fn au4_removed_those_built_on_it_are_built_on_none_and_the_review_is_saved() {
    let mut core = opened();
    let (p1, goal) = goal_under(&mut core, "G3", "Braking is commanded only by the driver.");
    let solution = serde_json::json!([{ "command": "add", "parent": goal, "kind": "Solution", "package": null }]);
    let (p2, _) = propose(&mut core, &solution, Some(&p1)).unwrap_or_else(|r| panic!("{r:?}"));
    assert!(matches!(
        core.remove_proposal(&p1, AT),
        EditResult::Reviewed { .. }
    ));
    // Built on none, held stale naming the one removed (#988).
    assert_eq!(
        held(&core, &p2),
        ("AF-REVIEW-033".to_owned(), strings(&[&p2, &p1]))
    );
    assert_eq!(of(&core, &p2).after, None);
    // Save Review reads back, and so does the recovery copy.
    let (reopened, restored) = read_back(&core);
    for again in [&reopened, &restored] {
        let read = of(again, &p2);
        assert_eq!((read.state, read.after), (ProposalState::Stale, None));
    }
    assert_eq!(
        held(&restored, &p2),
        ("AF-REVIEW-033".to_owned(), strings(&[&p2, &p1]))
    );
    // Made again on the case, it names a Goal the case has not: refused,
    // and left as it is.
    assert!(matches!(
        core.remake_proposal(&p2, AT),
        ReviewResult::Refused { .. }
    ));
    assert_eq!(of(&core, &p2).state, ProposalState::Stale);
}

#[test]
fn au4_removed_a_chain_on_it_keeps_what_each_is_built_on_but_the_first() {
    let mut core = opened();
    let (p1, _) = goal_under(&mut core, "G3", "Braking is commanded only by the driver.");
    let more = |element: &str| {
        serde_json::json!([{ "command": "setText", "element": element, "field": "Statement",
            "text": "More.", "language": "en" }])
    };
    let (p2, _) = propose(&mut core, &more("G1"), Some(&p1)).unwrap_or_else(|r| panic!("{r:?}"));
    let (p3, _) = propose(&mut core, &more("G2"), Some(&p2)).unwrap_or_else(|r| panic!("{r:?}"));
    assert!(matches!(
        core.remove_proposal(&p1, AT),
        EditResult::Reviewed { .. }
    ));
    let expect = |core: &Core| {
        assert_eq!(of(core, &p2).after, None);
        assert_eq!(of(core, &p3).after.as_deref(), Some(p2.as_str()));
        assert_eq!(of(core, &p2).state, ProposalState::Stale);
        assert_eq!(of(core, &p3).state, ProposalState::Stale);
    };
    expect(&core);
    assert_eq!(
        held(&core, &p3),
        ("AF-REVIEW-033".to_owned(), strings(&[&p3, &p2]))
    );
    let (reopened, restored) = read_back(&core);
    expect(&reopened);
    expect(&restored);
    // Made again, P2 runs on the case, and P3 with it on what P2 leaves.
    assert!(matches!(
        core.remake_proposal(&p2, AT),
        ReviewResult::Done { .. }
    ));
    assert_eq!(of(&core, &p2).state, ProposalState::Current);
    let p3_now = of(&core, &p3);
    assert_eq!(
        (p3_now.state, p3_now.after),
        (ProposalState::Current, Some(p2.clone()))
    );
    let review = core.review().unwrap_or_else(|| panic!("review"));
    assert!(review.proposals.iter().all(|proposal| proposal.id != p1));
}

#[test]
fn au4_rejected_those_built_on_it_still_name_it_and_the_review_is_saved() {
    let mut core = opened();
    let (p1, goal) = goal_under(&mut core, "G3", "Braking is commanded only by the driver.");
    let solution = serde_json::json!([{ "command": "add", "parent": goal, "kind": "Solution", "package": null }]);
    let (p2, _) = propose(&mut core, &solution, Some(&p1)).unwrap_or_else(|r| panic!("{r:?}"));
    assert!(matches!(
        core.reject_proposal(&p1, None, None, AT),
        ReviewResult::Done { .. }
    ));
    // Rejected, P1 is kept, so P2 still names it, and both read back.
    let (reopened, restored) = read_back(&core);
    for again in [&core, &reopened, &restored] {
        let read = of(again, &p2);
        assert_eq!(
            (read.state, read.after),
            (ProposalState::Stale, Some(p1.clone()))
        );
    }
    // Then removed: P2 is built on none (#988), and both read back.
    assert!(matches!(
        core.remove_proposal(&p1, AT),
        EditResult::Reviewed { .. }
    ));
    let (reopened, restored) = read_back(&core);
    for again in [&core, &reopened, &restored] {
        let read = of(again, &p2);
        assert_eq!((read.state, read.after), (ProposalState::Stale, None));
    }
}

/// #1495, found by the property tests: an accept that is refused leaves the
/// proposal open, shown as it was. It was closed first: accepted alone while
/// built on one undecided; in a chain while it held no change, which closing
/// drops; and in a chain once edited, which leaves the one built on it stale.
#[test]
fn an_accept_refused_leaves_the_proposal_open() {
    let text = |element: &str| {
        serde_json::json!([{ "command": "setText", "element": element,
            "field": "Statement", "text": "It holds.", "language": "en" }])
    };
    let open = |core: &Core| core.review().and_then(|review| review.open);
    let refused = |result: &EditResult, code: &str| {
        assert!(
            matches!(result, EditResult::Refused { code: given } if given == code),
            "{result:?}, not {code}"
        );
    };

    let mut core = opened();
    let (p1, _) = propose(&mut core, &text("G4"), None).unwrap_or_else(|r| panic!("{r:?}"));
    let (p2, _) = propose(&mut core, &text("G5"), Some(&p1)).unwrap_or_else(|r| panic!("{r:?}"));
    let _ = core.open_proposal(&p2);
    assert_eq!(open(&core), Some(p2.clone()), "setup");
    refused(&core.accept_proposal(&p2, None, None, AT), "AF-REVIEW-032");
    assert_eq!(open(&core), Some(p2.clone()));

    // P1 edited while P2 is built on it.
    let _ = core.close_proposal(AT);
    let _ = core.open_proposal(&p1);
    let _ = core.set_text("G3", TextField::Statement, "Edited.");
    let chain = [p1.clone(), p2];
    refused(
        &core.accept_chain(&chain, &[None, None], None, AT),
        "AF-REVIEW-013",
    );
    assert_eq!(open(&core), Some(p1));

    // Started, with no change yet, and one built on it.
    let mut core = opened();
    let _ = core.start_proposal(None, None, AT);
    let empty = open(&core).unwrap_or_else(|| panic!("setup"));
    let (built, _) =
        propose(&mut core, &text("G5"), Some(&empty)).unwrap_or_else(|r| panic!("{r:?}"));
    let chain = [empty.clone(), built];
    refused(
        &core.accept_chain(&chain, &[None, None], None, AT),
        "AF-REVIEW-017",
    );
    assert_eq!(open(&core), Some(empty));

    // The second takes back what the first does.
    let mut core = opened();
    let was = statement(&core, "G4").unwrap_or_else(|| panic!("setup"));
    let back = serde_json::json!([{ "command": "setText", "element": "G4",
        "field": "Statement", "text": was, "language": "en" }]);
    let (p1, _) = propose(&mut core, &text("G4"), None).unwrap_or_else(|r| panic!("{r:?}"));
    let (p2, _) = propose(&mut core, &back, Some(&p1)).unwrap_or_else(|r| panic!("{r:?}"));
    let _ = core.open_proposal(&p1);
    refused(
        &core.accept_chain(&[p1.clone(), p2], &[None, None], None, AT),
        "AF-REVIEW-017",
    );
    assert_eq!(open(&core), Some(p1));
}

/// #1439: built on a proposal that gives the case its second language, one
/// may write in that language, and is accepted after it; a third language
/// is refused as ever.
#[test]
fn issue_1439_built_on_a_tagging_proposal_it_may_write_in_that_language() {
    let mut core = Core::without_fonts(Style::default(), "en");
    let file = r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Fall"/>
  <argumentPackage xmi:id="p"><name content="P"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G1"><name content="Bremsen"/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G2"><name lang="en" content="Tested"/></argumentElement>
  </argumentPackage>
</sacm:AssuranceCasePackage>"#;
    assert!(
        matches!(core.open(file.as_bytes()), OpenResult::Opened { .. }),
        "setup"
    );
    let write = |language: &str| {
        serde_json::json!([{ "command": "setText", "element": "G2", "field": "Statement",
            "text": "Das Bremsen ist geprüft", "language": language }])
    };
    let (tags, _) = propose(
        &mut core,
        &serde_json::json!([{ "command": "tagUntagged", "language": "de" }]),
        None,
    )
    .unwrap_or_else(|refused| panic!("{refused:?}"));
    assert_eq!(
        propose(&mut core, &write("fr"), Some(&tags)),
        Err((
            "AF-REVIEW-028".to_owned(),
            strings(&["1", "AF-EDIT-127", "fr", "en", "de"])
        ))
    );
    let (writes, _) = propose(&mut core, &write("de"), Some(&tags))
        .unwrap_or_else(|refused| panic!("{refused:?}"));
    assert!(!matches!(
        core.accept_chain(&[tags, writes], &[None, None], None, AT),
        EditResult::Refused { .. }
    ));
    assert_eq!(
        statement(&core, "G2").as_deref(),
        Some("Das Bremsen ist geprüft")
    );
    assert_eq!(
        core.edit_languages().and_then(|two| two.second).as_deref(),
        Some("de")
    );
}

/// A Solution under `goal`, built on `after`, with its statement: the
/// proposal's id.
fn worded_solution(core: &mut Core, goal: &str, text: &str, after: &str) -> String {
    let add = serde_json::json!({ "command": "add", "parent": goal, "kind": "Solution", "package": null, "as": "s" });
    propose(
        core,
        &serde_json::json!([add, { "command": "setText", "element": "$s", "field": "Statement",
            "text": text, "language": "en" }]),
        Some(after),
    )
    .unwrap_or_else(|refused| panic!("{refused:?}"))
    .0
}

/// The statements of the case's Solutions that `texts` holds, sorted.
fn worded(core: &Core, texts: &[&str]) -> Vec<String> {
    let mut found: Vec<String> = core
        .outline()
        .unwrap_or_else(|| panic!("setup: no outline"))
        .rows
        .into_iter()
        .filter_map(|row| statement(core, &row.id))
        .filter(|text| texts.contains(&text.as_str()))
        .collect();
    found.sort();
    found
}

/// #1649: where two are built on one, either is accepted with the one it
/// needs, as one undo step; the other stays, and is accepted after them.
#[test]
fn au4_in_a_fork_one_is_accepted_with_what_it_needs_and_the_other_after() {
    const TEXTS: [&str; 2] = ["Pedal test report.", "Wiring analysis."];
    let mut core = opened();
    let (p1, goal) = goal_under(&mut core, "G3", "Braking is commanded only by the driver.");
    let first = worded_solution(&mut core, &goal, TEXTS[0], &p1);
    let second = worded_solution(&mut core, &goal, TEXTS[1], &p1);
    // Down from P1 no chain is offered: it stops at the fork.
    assert!(of(&core, &p1).chain.is_empty());
    let with = [p1.clone(), second.clone()];
    assert!(!matches!(
        core.accept_chain(&with, &[None, None], None, AT),
        EditResult::Refused { .. }
    ));
    assert_eq!(worded(&core, &TEXTS), strings(&[TEXTS[1]]));
    assert!(matches!(of(&core, &first).status, ProposalStatus::Open));
    // The other is made again beside it, its Solution another one.
    assert!(!matches!(
        core.accept_proposal(&first, None, None, AT),
        EditResult::Refused { .. }
    ));
    assert_eq!(worded(&core, &TEXTS), strings(&TEXTS));
    // Two steps: the first undo leaves what was accepted together.
    assert!(!matches!(core.undo(), EditResult::Refused { .. }));
    assert_eq!(worded(&core, &TEXTS), strings(&[TEXTS[1]]));
    assert!(!matches!(core.undo(), EditResult::Refused { .. }));
    assert!(core.element(&goal).is_none());
}

/// #1649: the other of a fork that changes the same text is held stale, and
/// never writes over what was accepted; two built on one are not a line.
#[test]
fn au4_in_a_fork_the_other_that_changes_the_same_is_stale() {
    let mut core = opened();
    let (p1, goal) = goal_under(&mut core, "G3", "Braking is commanded only by the driver.");
    let word = |core: &mut Core, text: &str| {
        propose(
            core,
            &serde_json::json!([{ "command": "setText", "element": goal, "field": "Statement",
                "text": text, "language": "en" }]),
            Some(&p1),
        )
        .unwrap_or_else(|refused| panic!("{refused:?}"))
        .0
    };
    let first = word(&mut core, "Only the driver brakes.");
    let second = word(&mut core, "The driver alone commands braking.");
    let nones = [None, None, None];
    assert_eq!(
        refused(core.accept_chain(
            &[p1.clone(), first.clone(), second.clone()],
            &nones,
            None,
            AT
        )),
        "AF-REVIEW-032"
    );
    assert!(!matches!(
        core.accept_chain(&[p1.clone(), second], &nones[..2], None, AT),
        EditResult::Refused { .. }
    ));
    assert_eq!(
        refused(core.accept_proposal(&first, None, None, AT)),
        "AF-REVIEW-013"
    );
    assert_eq!(of(&core, &first).state, ProposalState::Stale);
    assert_eq!(
        statement(&core, &goal).as_deref(),
        Some("The driver alone commands braking.")
    );
}

/// #1651: one held stale, built on another, names what that one made also
/// once that one is given other ids: made again, it writes to that one's
/// element and never to the one another proposal made with the old id.
#[test]
fn au4_a_stale_one_names_what_the_one_it_is_built_on_made_after_its_ids_change() {
    for together in [true, false] {
        let mut core = opened();
        let (p1, goal) = goal_under(&mut core, "G3", "Base.");
        let made = |core: &mut Core, text: &str| {
            let add = serde_json::json!({ "command": "add", "parent": goal, "kind": "Goal", "package": null, "as": "g" });
            let (id, created) = propose(
                core,
                &serde_json::json!([add, { "command": "setText", "element": "$g",
                    "field": "Statement", "text": text, "language": "en" }]),
                Some(&p1),
            )
            .unwrap_or_else(|refused| panic!("{refused:?}"));
            (id, created[0][0].clone())
        };
        let (first, taken) = made(&mut core, "The first's.");
        let (second, same) = made(&mut core, "The second's.");
        assert_eq!(taken, same, "setup: both make the same id");
        // On the second: its Goal worded again, and one of its own under it,
        // whose id is the one the second's Goal is to get.
        let under = serde_json::json!({ "command": "add", "parent": same, "kind": "Goal", "package": null, "as": "u" });
        let (third, _) = propose(
            &mut core,
            &serde_json::json!([
                { "command": "setText", "element": same, "field": "Statement",
                  "text": "The second's, reworded.", "language": "en" },
                under,
                { "command": "setText", "element": "$u", "field": "Statement",
                  "text": "Under the second's.", "language": "en" }
            ]),
            Some(&second),
        )
        .unwrap_or_else(|refused| panic!("{refused:?}"));
        // The user edits the second, which holds the third stale.
        assert!(!matches!(
            core.open_proposal(&second),
            EditResult::Refused { .. }
        ));
        assert!(!matches!(
            core.set_text(&same, TextField::Statement, "The second's, edited."),
            EditResult::Refused { .. }
        ));
        core.close_proposal(AT);
        assert_eq!(held(&core, &third).0, "AF-REVIEW-034");
        let accepted = |result: EditResult| {
            assert!(
                !matches!(result, EditResult::Refused { .. }),
                "{result:?}, together: {together}"
            );
        };
        if together {
            accepted(core.accept_chain(&[p1.clone(), first.clone()], &[None, None], None, AT));
        } else {
            accepted(core.accept_proposal(&p1, None, None, AT));
            accepted(core.accept_proposal(&first, None, None, AT));
        }
        assert!(matches!(
            core.remake_proposal(&third, AT),
            ReviewResult::Done { .. }
        ));
        accepted(core.accept_chain(&[second, third], &[None, None], None, AT));
        assert_eq!(statement(&core, &taken).as_deref(), Some("The first's."));
        let texts = [
            "The first's.",
            "The second's, edited.",
            "The second's, reworded.",
            "Under the second's.",
        ];
        assert_eq!(
            worded(&core, &texts),
            strings(&[texts[0], texts[2], texts[3]])
        );
        // And the third's own Goal is under the second's, not the first's.
        let rows = core.outline().unwrap_or_else(|| panic!("no outline")).rows;
        let at = |text: &str| {
            rows.iter()
                .position(|row| statement(&core, &row.id).as_deref() == Some(text))
                .unwrap_or_else(|| panic!("{text}"))
        };
        assert_eq!(at(texts[3]), at(texts[2]) + 1);
        assert_eq!(rows[at(texts[3])].level, rows[at(texts[2])].level + 1);
    }
}

fn done(result: ReviewResult) {
    assert!(matches!(result, ReviewResult::Done { .. }), "{result:?}");
}

fn made(result: EditResult) {
    assert!(!matches!(result, EditResult::Refused { .. }), "{result:?}");
}

fn not_reopened(result: ReviewResult) -> String {
    match result {
        ReviewResult::Refused { code, .. } => code,
        other => panic!("not refused: {other:?}"),
    }
}

/// #1655: a rejected proposal opened again waits as before, and so do those
/// built on it; the case edited meanwhile, each is made again on it.
#[test]
fn issue_1655_a_rejected_one_is_open_again_with_those_built_on_it() {
    for edited in [false, true] {
        let mut core = opened();
        let (p1, goal) = goal_under(&mut core, "G3", "Braking is commanded only by the driver.");
        let (pair, _) = solution_under(&mut core, &goal, "Brake pedal test report.", &p1);
        let after: Vec<&str> = pair.split(' ').collect();
        assert!(!of(&core, &p1).reopens);
        done(core.reject_proposal(&p1, None, Some("Not this goal."), AT));
        assert!(of(&core, &p1).reopens);
        if edited {
            made(core.set_text("G5", TextField::Statement, "Another text."));
        }
        done(core.reopen_proposal(&p1));
        core.settle_proposals();
        for id in [p1.as_str(), after[0], after[1]] {
            let proposal = of(&core, id);
            assert!(matches!(proposal.status, ProposalStatus::Open));
            assert_eq!(proposal.state, ProposalState::Current, "{proposal:?}");
            assert_eq!(proposal.held, None);
            assert!(!proposal.reopens);
        }
        let chain = [p1.clone(), after[0].to_owned(), after[1].to_owned()];
        made(core.accept_chain(&chain, &[None, None, None], None, AT));
        assert_eq!(
            worded(&core, &["Brake pedal test report."]),
            strings(&["Brake pedal test report."])
        );
    }
}

/// #1655: one built on a rejected one is open again, stale until that one
/// is too.
#[test]
fn issue_1655_one_built_on_a_rejected_one_names_it_until_it_is_open_too() {
    let mut core = opened();
    let (p1, goal) = goal_under(&mut core, "G3", "Braking is commanded only by the driver.");
    let p2 = worded_solution(&mut core, &goal, "Pedal test report.", &p1);
    done(core.reject_proposal(&p2, None, None, AT));
    done(core.reject_proposal(&p1, None, None, AT));
    done(core.reopen_proposal(&p2));
    assert_eq!(
        held(&core, &p2),
        ("AF-REVIEW-033".to_owned(), strings(&[&p2, &p1]))
    );
    done(core.reopen_proposal(&p1));
    assert_eq!(of(&core, &p2).state, ProposalState::Current);
    assert_eq!(of(&core, &p2).held, None);
}

/// #1655: one whose text the case was given another of since is stale, and
/// does not write over it.
#[test]
fn issue_1655_a_rejected_one_the_case_has_met_since_is_stale() {
    let mut core = opened();
    let (p1, _) = propose(
        &mut core,
        &serde_json::json!([{ "command": "setText", "element": "G5", "field": "Statement",
            "text": "The proposal's.", "language": "en" }]),
        None,
    )
    .unwrap_or_else(|refused| panic!("{refused:?}"));
    done(core.reject_proposal(&p1, None, None, AT));
    made(core.set_text("G5", TextField::Statement, "The user's."));
    done(core.reopen_proposal(&p1));
    assert_eq!(held(&core, &p1).0, "AF-REVIEW-030");
    assert_eq!(
        refused(core.accept_proposal(&p1, None, None, AT)),
        "AF-REVIEW-013"
    );
    assert_eq!(statement(&core, "G5").as_deref(), Some("The user's."));
}

/// #1655: those accepted in one step are open again together once it is
/// undone, not before; redo no longer makes the accept again, so nothing is
/// both in the case and proposed.
#[test]
fn issue_1655_those_accepted_together_are_open_again_once_undone() {
    let mut core = opened();
    let (p1, goal) = goal_under(&mut core, "G3", "Braking is commanded only by the driver.");
    let p2 = worded_solution(&mut core, &goal, "Pedal test report.", &p1);
    let both = [p1.clone(), p2.clone()];
    let nones = [None, None];
    made(core.accept_chain(&both, &nones, None, AT));
    made(core.set_text("G5", TextField::Statement, "Edited after."));
    assert!(!of(&core, &p1).reopens);
    assert_eq!(not_reopened(core.reopen_proposal(&p1)), "AF-REVIEW-075");
    made(core.undo());
    assert_eq!(not_reopened(core.reopen_proposal(&p1)), "AF-REVIEW-075");
    made(core.undo());
    assert!(of(&core, &p1).reopens && of(&core, &p2).reopens);
    // Redone, they are in the case again, and stay accepted.
    made(core.redo());
    assert!(!of(&core, &p1).reopens);
    made(core.undo());
    done(core.reopen_proposal(&p2));
    for id in &both {
        assert!(matches!(of(&core, id).status, ProposalStatus::Open));
        assert_eq!(of(&core, id).state, ProposalState::Current);
    }
    assert!(!core.history().can_redo);
    assert!(matches!(core.redo(), EditResult::Refused { .. }));
    made(core.accept_chain(&both, &nones, None, AT));
    assert_eq!(
        worded(&core, &["Pedal test report."]),
        strings(&["Pedal test report."])
    );
}

/// #1655 with #1651: what a rejected one is built on given other ids
/// meanwhile, it names those once open, never the element another proposal
/// made with the old ones.
#[test]
fn issue_1655_a_rejected_one_follows_the_ids_of_what_it_is_built_on() {
    let mut core = opened();
    let (p1, goal) = goal_under(&mut core, "G3", "Base.");
    let under = |core: &mut Core, text: &str| {
        let add = serde_json::json!({ "command": "add", "parent": goal, "kind": "Goal", "package": null, "as": "g" });
        let (id, created) = propose(
            core,
            &serde_json::json!([add, { "command": "setText", "element": "$g",
                "field": "Statement", "text": text, "language": "en" }]),
            Some(&p1),
        )
        .unwrap_or_else(|refused| panic!("{refused:?}"));
        (id, created[0][0].clone())
    };
    let (first, taken) = under(&mut core, "The first's.");
    let (second, same) = under(&mut core, "The second's.");
    assert_eq!(taken, same, "setup: both make the same id");
    let (third, _) = propose(
        &mut core,
        &serde_json::json!([{ "command": "setText", "element": same, "field": "Statement",
            "text": "The second's, reworded.", "language": "en" }]),
        Some(&second),
    )
    .unwrap_or_else(|refused| panic!("{refused:?}"));
    done(core.reject_proposal(&third, None, None, AT));
    made(core.accept_proposal(&p1, None, None, AT));
    made(core.accept_proposal(&first, None, None, AT));
    core.settle_proposals();
    done(core.reopen_proposal(&third));
    done(core.remake_proposal(&third, AT));
    made(core.accept_chain(&[second, third], &[None, None], None, AT));
    let texts = ["The first's.", "The second's.", "The second's, reworded."];
    assert_eq!(worded(&core, &texts), strings(&[texts[0], texts[2]]));
    assert_eq!(statement(&core, &taken).as_deref(), Some(texts[0]));
}

/// #1655: what a rejected one is built on edited meanwhile, it is stale
/// once open, to be checked, as an open one is.
#[test]
fn issue_1655_a_rejected_one_is_stale_when_what_it_is_built_on_was_edited() {
    let mut core = opened();
    let (p1, goal) = goal_under(&mut core, "G3", "Base.");
    let p2 = worded_solution(&mut core, &goal, "Pedal test report.", &p1);
    done(core.reject_proposal(&p2, None, None, AT));
    made(core.open_proposal(&p1));
    made(core.set_text(&goal, TextField::Statement, "Base, edited."));
    made(core.close_proposal(AT));
    done(core.reopen_proposal(&p2));
    assert_eq!(held(&core, &p2).0, "AF-REVIEW-034");
    done(core.remake_proposal(&p2, AT));
    assert_eq!(of(&core, &p2).state, ProposalState::Current);
}

/// #1655: read from a report or a copy, a rejected one is opened again; an
/// accepted one is not, as it is not known whether it was undone.
#[test]
fn issue_1655_an_accepted_one_read_back_is_not_opened_again() {
    let mut core = opened();
    let (p1, _) = goal_under(&mut core, "G3", "Accepted.");
    let (p2, _) = goal_under(&mut core, "G5", "Rejected.");
    made(core.accept_proposal(&p1, None, None, AT));
    done(core.reject_proposal(&p2, None, None, AT));
    let (report, copy) = read_back(&core);
    for mut back in [report, copy] {
        assert!(!of(&back, &p1).reopens);
        assert_eq!(not_reopened(back.reopen_proposal(&p1)), "AF-REVIEW-075");
        assert!(of(&back, &p2).reopens);
        done(back.reopen_proposal(&p2));
        assert!(matches!(of(&back, &p2).status, ProposalStatus::Open));
    }
}

/// #1655: what was built on an undone accept is built on it again once it is
/// opened again, given its ids now; also where both were accepted in turn.
#[test]
fn issue_1655_those_built_on_an_undone_accept_are_built_on_it_again() {
    for (second_too, second_first, edited) in [
        (false, false, false),
        (false, false, true),
        (true, false, false),
        (true, true, false),
        (true, false, true),
    ] {
        let mut core = opened();
        let (p1, goal) = goal_under(&mut core, "G3", "Braking is commanded only by the driver.");
        let p2 = worded_solution(&mut core, &goal, "Pedal test report.", &p1);
        made(core.accept_proposal(&p1, None, None, AT));
        if second_too {
            made(core.accept_proposal(&p2, None, None, AT));
            made(core.undo());
        }
        made(core.undo());
        if edited {
            made(core.set_text("G5", TextField::Statement, "Edited since."));
        }
        let order = match (second_too, second_first) {
            (false, _) => vec![&p1],
            (true, false) => vec![&p1, &p2],
            (true, true) => vec![&p2, &p1],
        };
        for id in order {
            done(core.reopen_proposal(id));
        }
        core.settle_proposals();
        // Opened after the one it is built on was made again on the edited
        // case, it waits for Make again, and says so (PP7).
        if second_too && edited {
            let waiting = of(&core, &p2);
            assert_eq!(waiting.state, ProposalState::Stale);
            assert!(waiting.held.is_some(), "{waiting:?}");
            done(core.remake_proposal(&p2, AT));
        }
        for id in [&p1, &p2] {
            let proposal = of(&core, id);
            assert!(matches!(proposal.status, ProposalStatus::Open));
            assert_eq!(
                proposal.state,
                ProposalState::Current,
                "{second_too} {second_first} {edited}: {proposal:?}"
            );
        }
        assert_eq!(of(&core, &p2).after.as_deref(), Some(p1.as_str()));
        made(core.accept_proposal(&p1, None, None, AT));
        core.settle_proposals();
        made(core.accept_proposal(&p2, None, None, AT));
        assert_eq!(
            worded(&core, &["Pedal test report."]),
            strings(&["Pedal test report."])
        );
    }
}

/// #1655: an accept undone is opened again however much was edited since.
#[test]
fn issue_1655_an_undone_accept_is_opened_again_after_many_edits() {
    let mut core = opened();
    let (p1, _) = goal_under(&mut core, "G3", "Braking is commanded only by the driver.");
    made(core.accept_proposal(&p1, None, None, AT));
    made(core.undo());
    for edit in 0..110 {
        made(core.set_text("G5", TextField::Statement, &format!("Edit {edit}.")));
    }
    done(core.reopen_proposal(&p1));
    core.settle_proposals();
    assert_eq!(of(&core, &p1).state, ProposalState::Current);
}

/// #1655: a rejected one whose parent was made again on the case meanwhile
/// says why it is stale.
#[test]
fn issue_1655_a_stale_one_opened_again_says_why() {
    let mut core = opened();
    let (p1, goal) = goal_under(&mut core, "G3", "Base.");
    let p2 = worded_solution(&mut core, &goal, "Pedal test report.", &p1);
    done(core.reject_proposal(&p2, None, None, AT));
    made(core.set_text("G5", TextField::Statement, "Edited."));
    core.settle_proposals();
    done(core.reopen_proposal(&p2));
    held(&core, &p2);
    done(core.remake_proposal(&p2, AT));
    assert_eq!(of(&core, &p2).state, ProposalState::Current);
}

/// #1658: what a removed proposal made is named no more by those built on it: made
/// again, one is refused, and never writes to the element another proposal
/// made with the same id since.
#[test]
fn issue_1658_built_on_one_removed_it_never_names_what_another_made() {
    for rejected in [false, true] {
        let mut core = opened();
        let filed = |core: &mut Core, text: &str| {
            propose(
                core,
                &serde_json::json!([
                    { "command": "add", "parent": "G3", "kind": "Goal", "package": null, "as": "g" },
                    { "command": "setText", "element": "$g", "field": "Statement",
                      "text": text, "language": "en" }]),
                None,
            )
            .unwrap_or_else(|refused| panic!("{refused:?}"))
        };
        let (p1, created) = filed(&mut core, "The first's.");
        let goal = created[0][0].clone();
        let (p2, _) = propose(
            &mut core,
            &serde_json::json!([{ "command": "setText", "element": goal, "field": "Statement",
                "text": "The first's, reworded.", "language": "en" }]),
            Some(&p1),
        )
        .unwrap_or_else(|refused| panic!("{refused:?}"));
        let (p3, other) = filed(&mut core, "Another's.");
        assert_eq!(goal, other[0][0], "setup: both make the same id");
        if rejected {
            done(core.reject_proposal(&p2, None, None, AT));
        }
        made(core.remove_proposal(&p1, AT));
        made(core.accept_proposal(&p3, None, None, AT));
        if rejected {
            done(core.reopen_proposal(&p2));
        }
        assert!(matches!(
            core.remake_proposal(&p2, AT),
            ReviewResult::Refused { .. }
        ));
        assert_eq!(worded(&core, &["Another's."]), strings(&["Another's."]));
    }
}

/// #1817: the id the first of a chain gives its Goal was taken by a counter
/// goal while that one was outdated, and is kept for it once the case is as
/// it was: the chain has other ids then, and is accepted.
#[test]
fn issue_1817_a_chain_whose_id_a_counter_goal_had_meanwhile_is_accepted() {
    for (together, sliced) in [(true, false), (false, false), (true, true), (false, true)] {
        let mut core = opened();
        core.rebase_in_slices(sliced);
        let (p1, created) = propose(
            &mut core,
            &serde_json::json!([
                { "command": "setText", "element": "G2", "field": "Statement", "text": "Proposed.", "language": "en" },
                { "command": "add", "parent": "G3", "kind": "Goal", "package": null },
            ]),
            None,
        )
        .unwrap_or_else(|refused| panic!("{refused:?}"));
        let goal = created[1][0].clone();
        let (p2, _) = propose(
            &mut core,
            &serde_json::json!([{ "command": "add", "parent": goal, "kind": "Solution", "package": null }]),
            Some(&p1),
        )
        .unwrap_or_else(|refused| panic!("{refused:?}"));
        made(core.set_text("G2", TextField::Statement, "The user's."));
        let filed = core.file_challenge(
            "G2",
            &["CL.1".to_owned()],
            "A hazard may be missing.",
            None,
            af_api::contract::Doubt::Rebutting,
            None,
            AT,
        );
        let ReviewResult::Done {
            finding: Some(id), ..
        } = filed
        else {
            panic!("{filed:?}");
        };
        let recorded = core.record_challenge(&id, None, None, None, AT, core.revision());
        assert!(
            matches!(&recorded, af_api::contract::RecordResult::Recorded { counter_goal, .. } if *counter_goal == goal),
            "setup: {recorded:?}"
        );
        made(core.undo());
        made(core.undo());
        for each in [&p1, &p2] {
            assert_eq!(of(&core, each).state, ProposalState::Current, "{each}");
        }
        if together {
            made(core.accept_chain(&[p1, p2], &[None, None], None, AT));
        } else {
            made(core.accept_proposal(&p1, None, None, AT));
            made(core.accept_proposal(&p2, None, None, AT));
        }
        assert!(core.element(&goal).is_none(), "the counter goal's id");
    }
}
