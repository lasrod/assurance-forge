//! The rebase in the background, one proposal a slice (RS6 of
//! `docs/roadmap/responsiveness.md`, P8): after a change of the case every
//! open proposal waits to be made again, and the shell asks for each in
//! turn. What the slices make is what the rebase inside the change made
//! (AU2, AU3, AU4), however the changes and the slices interleave; until a
//! proposal is made again it is shown as last judged, being checked; and
//! what needs it made again makes it first, in the same call: an accept,
//! refused as stale if that holds it so, Make again, an open, and an
//! agent's answer about it.

use af_agent::{Answer, Request};
use af_api::AgentContext;
use af_api::contract::{
    EditResult, ElementKind, OpenResult, ProposalState, ReviewProposal, ReviewResult, TextField,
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

/// The sample opened, its proposals made again inside each change, as a
/// core with no shell to ask makes them, or one a call (`sliced`).
fn opened(sliced: bool) -> Core {
    let mut core = Core::without_fonts(Style::default(), "en");
    core.rebase_in_slices(sliced);
    assert!(
        matches!(core.open(&sample()), OpenResult::Opened { .. }),
        "setup"
    );
    core
}

fn applied(result: &EditResult) {
    assert!(matches!(result, EditResult::Applied { .. }), "{result:?}");
}

fn added(result: EditResult) -> String {
    match result {
        EditResult::Applied {
            element: Some(element),
            ..
        } => element,
        other => panic!("not added: {other:?}"),
    }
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

fn state(core: &mut Core) -> String {
    match core.answer(Request::CaseOverview, context()) {
        Ok(Answer::Overview(overview)) => overview.of.state,
        other => panic!("{other:?}"),
    }
}

/// An agent's proposal of `commands`, built on `after` if given: its id
/// and what each command created.
fn propose(
    core: &mut Core,
    commands: &serde_json::Value,
    after: Option<&str>,
) -> (String, Vec<Vec<String>>) {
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
        Ok(Answer::Proposed(proposed)) => (
            proposed.proposal.unwrap_or_else(|| panic!("filed")),
            proposed.created,
        ),
        other => panic!("{other:?}"),
    }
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

/// Every proposal as the review shows it, but whether it is being checked.
fn proposals(core: &Core) -> serde_json::Value {
    let review = core.review().unwrap_or_else(|| panic!("a review"));
    let mut proposals = serde_json::to_value(&review.proposals).unwrap_or_default();
    for proposal in proposals.as_array_mut().into_iter().flatten() {
        if let Some(fields) = proposal.as_object_mut() {
            fields.remove("checking");
        }
    }
    proposals
}

/// Each open proposal's state as the review shows it.
fn states(core: &Core) -> Vec<(String, ProposalState)> {
    core.review()
        .map(|review| {
            review
                .proposals
                .into_iter()
                .filter(|proposal| proposal.status == af_api::contract::ProposalStatus::Open)
                .map(|proposal| (proposal.id, proposal.state))
                .collect()
        })
        .unwrap_or_default()
}

/// `proposals` with each one's renamed elements in the order of their ids.
fn renamed_sorted(mut proposals: serde_json::Value) -> serde_json::Value {
    for proposal in proposals.as_array_mut().into_iter().flatten() {
        if let Some(serde_json::Value::Array(renamed)) = proposal.get_mut("renamed") {
            renamed.sort_by_key(|pair| pair["was"].as_str().unwrap_or_default().to_owned());
        }
    }
    proposals
}

/// Asks for every slice until none waits: how many were asked.
fn slices(core: &mut Core) -> usize {
    let mut asked = 0;
    loop {
        asked += 1;
        let left = core.rebase_next().map_or(0, |rebasing| rebasing.waiting);
        if left == 0 {
            return asked;
        }
        assert!(asked < 100, "the slices never end");
    }
}

/// The proposals of the scenarios: two Goals under S1, a statement of G3,
/// a removal of G4, and an agent's chain of three, a Goal under G2, a
/// Solution under it and its statement, each built on the one before.
fn proposed(core: &mut Core) -> Vec<String> {
    let mut ids = Vec::new();
    for text in [
        "Braking is commanded only by the driver.",
        "Braking is released within 200 ms.",
    ] {
        ids.push(proposal(core, |core| {
            let goal = added(core.add(Some("S1"), ElementKind::Goal, core.revision()));
            applied(&core.set_text(&goal, TextField::Statement, text));
        }));
    }
    ids.push(proposal(core, |core| {
        applied(&core.set_text("G3", TextField::Statement, "Detected within 50 ms."));
    }));
    ids.push(proposal(core, |core| {
        applied(&core.remove("G4", core.revision()));
    }));
    let add =
        serde_json::json!({ "command": "add", "parent": "G2", "kind": "Goal", "package": null });
    let (goal_proposal, created) = propose(core, &serde_json::json!([add]), None);
    let goal = created[0][0].clone();
    let solution = serde_json::json!([{ "command": "add", "parent": goal, "kind": "Solution", "package": null }]);
    let (solution_proposal, created) = propose(core, &solution, Some(&goal_proposal));
    let named = serde_json::json!([{ "command": "setText", "element": created[0][0], "field": "Statement",
        "text": "The braking tests.", "language": "en" }]);
    let (named_proposal, _) = propose(core, &named, Some(&solution_proposal));
    ids.extend([goal_proposal, solution_proposal, named_proposal]);
    ids
}

/// The changes of the case the scenarios make, one at a time: an accept
/// that gives the second Goal another id, an edit elsewhere, an add under
/// G4 that the removal would now take, an undo and a redo of it, and an
/// edit of G3, which the statement's proposal changes too.
fn change(core: &mut Core, step: usize, first: &str) {
    match step {
        0 => assert!(matches!(
            core.accept_proposal(first, None, None, AT),
            EditResult::Applied { .. }
        )),
        1 => applied(&core.set_text("G1", TextField::Name, "Top")),
        2 => {
            added(core.add(Some("G4"), ElementKind::Solution, core.revision()));
        }
        3 => applied(&core.undo()),
        4 => applied(&core.redo()),
        5 => applied(&core.set_text("G3", TextField::Name, "Braking")),
        _ => unreachable!(),
    }
}

const CHANGES: usize = 6;

#[test]
fn rs6_the_slices_make_each_proposal_as_the_rebase_inside_the_change_made_it() {
    let mut inside = opened(false);
    let mut sliced = opened(true);
    let ids = proposed(&mut inside);
    assert_eq!(proposed(&mut sliced), ids);
    assert_eq!(proposals(&sliced), proposals(&inside));
    for step in 0..CHANGES {
        let judged = states(&sliced);
        change(&mut inside, step, &ids[0]);
        change(&mut sliced, step, &ids[0]);
        // Answered before any is made again: every open proposal waits, and
        // is shown as it was last judged, being checked.
        for (id, state) in states(&sliced) {
            if let Some((_, was)) = judged.iter().find(|(was, _)| *was == id) {
                assert_eq!(&state, was, "step {step}: {id}");
            }
        }
        let open = sliced
            .review()
            .map(|review| {
                review
                    .proposals
                    .iter()
                    .filter(|proposal| proposal.status == af_api::contract::ProposalStatus::Open)
                    .count()
            })
            .unwrap_or_default();
        assert_eq!(sliced.history().rebasing as usize, open, "step {step}");
        assert!(
            sliced.review().is_some_and(|review| review
                .proposals
                .iter()
                .all(|proposal| proposal.checking
                    == (proposal.status == af_api::contract::ProposalStatus::Open))),
            "step {step}"
        );
        // One a slice, and what they are made on made ready in slices of
        // its own: the case's copy, and each change since a case they were
        // made against.
        let asked = slices(&mut sliced);
        assert!((open..=open + 3).contains(&asked), "step {step}: {asked}");
        assert_eq!(sliced.history().rebasing, 0);
        assert_eq!(proposals(&sliced), proposals(&inside), "step {step}");
        // The review's revision went up as the rebase inside moved it.
        assert_eq!(
            sliced.review_revision(),
            inside.review_revision(),
            "step {step}"
        );
    }
    // The scenario holds each kind of outcome: renamed ids, stale by a
    // conflict, stale by a removal that now reaches further, and a chain.
    let second = of(&sliced, &ids[1]);
    assert_eq!(second.state, ProposalState::Current);
    assert!(!second.renamed.is_empty(), "{second:?}");
    for (id, code) in [(&ids[2], "AF-REVIEW-030"), (&ids[3], "AF-REVIEW-031")] {
        let stale = of(&sliced, id);
        assert_eq!(stale.state, ProposalState::Stale, "{stale:?}");
        assert_eq!(stale.held.map(|held| held.code).as_deref(), Some(code));
    }
    assert_eq!(of(&sliced, &ids[4]).chain, ids[4..].to_vec());
}

#[test]
fn rs6_a_change_between_slices_starts_them_again_and_makes_the_same() {
    // Every way of stopping after 0 to 3 slices before the next change.
    for stop in 0..4 {
        let mut inside = opened(false);
        let mut sliced = opened(true);
        let ids = proposed(&mut inside);
        proposed(&mut sliced);
        for step in 0..CHANGES {
            change(&mut inside, step, &ids[0]);
            change(&mut sliced, step, &ids[0]);
            for _ in 0..(stop + step) % 4 {
                sliced.rebase_next();
            }
        }
        slices(&mut sliced);
        // Several changes made again in one run compose a proposal's
        // renamed elements in another order than one run a change: the
        // same pairs (AU2 judges several changes together, as AU6 does).
        assert_eq!(
            renamed_sorted(proposals(&sliced)),
            renamed_sorted(proposals(&inside)),
            "stopping at {stop}"
        );
    }
}

#[test]
fn rs6_one_asked_for_is_made_again_before_the_others_which_then_come_out_as_they_did() {
    let mut inside = opened(false);
    let mut sliced = opened(true);
    let ids = proposed(&mut inside);
    assert_eq!(proposed(&mut sliced), ids);
    for core in [&mut inside, &mut sliced] {
        applied(&core.set_text("G3", TextField::Name, "Braking"));
    }
    let checking = |core: &Core| -> Vec<String> {
        core.review()
            .map(|review| review.proposals)
            .unwrap_or_default()
            .into_iter()
            .filter(|proposal| proposal.checking)
            .map(|proposal| proposal.id)
            .collect()
    };
    let waiting = |made: Option<af_api::contract::Rebasing>| {
        made.map(|made| made.waiting as usize)
            .unwrap_or_else(|| panic!("open"))
    };
    let revision = |core: &Core| core.review().map(|review| review.revision);
    let before = revision(&sliced);
    // One the edit made stale, third in line: judged so at once, alone.
    let left = waiting(sliced.settle_proposal(&ids[2]));
    assert_eq!(of(&sliced, &ids[2]).state, ProposalState::Stale);
    assert_eq!(checking(&sliced), [&ids[..2], &ids[3..]].concat());
    assert_eq!(left, checking(&sliced).len());
    // The first of a chain, with those built on it, and nothing for one
    // that waits no more or is not there.
    assert_eq!(waiting(sliced.settle_proposal(&ids[4])), 3);
    assert_eq!(checking(&sliced), [&ids[..2], &ids[3..4]].concat());
    assert_eq!(waiting(sliced.settle_proposal(&ids[4])), 3);
    assert_eq!(waiting(sliced.settle_proposal("P99")), 3);
    // The review's revision moves once none waits, as it did.
    assert_eq!(revision(&sliced), before);
    // Opened, the rest are made again under it, on the case.
    for core in [&mut inside, &mut sliced] {
        assert!(matches!(
            core.open_proposal(&ids[4]),
            EditResult::Shown { .. }
        ));
    }
    slices(&mut sliced);
    assert_eq!(checking(&sliced), Vec::<String>::new());
    assert_eq!(proposals(&sliced), proposals(&inside));
    assert_ne!(revision(&sliced), before);
    assert!(
        Core::without_fonts(Style::default(), "en")
            .settle_proposal("P1")
            .is_none()
    );
}

#[test]
fn rs6_a_proposal_built_on_another_is_taken_in_with_it() {
    let mut core = opened(true);
    let ids = proposed(&mut core);
    let named = |core: &Core| {
        of(core, &ids[5]).changes[0]
            .elements
            .iter()
            .map(|element| element.identifier.clone())
            .collect::<Vec<_>>()
    };
    let before = named(&core);
    assert!(before.iter().all(Option::is_some), "{before:?}");
    applied(&core.set_text("G1", TextField::Name, "Top"));
    // While they wait, the one built on another still names what that one
    // made, as last judged (AU4).
    assert!(of(&core, &ids[5]).checking);
    assert_eq!(named(&core), before);
    // The first four are made again alone; the chain's first is made, and
    // waits for the two built on it before it is taken in.
    while of(&core, &ids[3]).checking {
        core.rebase_next();
    }
    core.rebase_next();
    let review = core.review().unwrap_or_else(|| panic!("a review"));
    let checking: Vec<&str> = review
        .proposals
        .iter()
        .filter(|proposal| proposal.checking)
        .map(|proposal| proposal.id.as_str())
        .collect();
    assert_eq!(
        checking,
        ids[4..].iter().map(String::as_str).collect::<Vec<_>>()
    );
    // A change now: the chain is made again from the case it was made
    // against, all three on the same.
    applied(&core.set_text("G1", TextField::Name, "Top again"));
    // Seven proposals, the case's copy, and the changes since the two cases
    // they were made against.
    assert_eq!(slices(&mut core), 10);
    for id in &ids[4..] {
        assert_eq!(of(&core, id).state, ProposalState::Current, "{id}");
    }
}

#[test]
fn rs6_accept_makes_its_proposal_again_first_and_refuses_it_stale() {
    let mut core = opened(true);
    let ids = proposed(&mut core);
    applied(&core.set_text("G3", TextField::Name, "Braking"));
    // Still as last judged, being checked: current.
    let waiting = of(&core, &ids[2]);
    assert!(waiting.checking);
    assert_eq!(waiting.state, ProposalState::Current);
    // Accept carries no revision: the proposal is made again first, and
    // that run holds it stale.
    assert_eq!(
        core.accept_proposal(&ids[2], None, None, AT),
        EditResult::Refused {
            code: "AF-REVIEW-013".to_owned()
        }
    );
    let stale = of(&core, &ids[2]);
    assert!(!stale.checking);
    assert_eq!(stale.state, ProposalState::Stale);
    assert_eq!(
        stale.held.map(|held| held.code).as_deref(),
        Some("AF-REVIEW-030")
    );
    // One the change left current is accepted, made again first.
    assert!(of(&core, &ids[0]).checking);
    assert!(matches!(
        core.accept_proposal(&ids[0], None, None, AT),
        EditResult::Applied { .. }
    ));
    // The accept changed the case: the others wait again.
    assert!(of(&core, &ids[1]).checking);
    // A chain's first, accepted with those built on it, made again first.
    let chain = ids[4..].to_vec();
    assert!(of(&core, &chain[0]).checking);
    assert!(matches!(
        core.accept_chain(&chain, &[None, None, None], None, AT),
        EditResult::Applied { .. }
    ));
}

#[test]
fn rs6_make_again_an_open_and_an_agent_make_the_proposal_again_first() {
    let mut core = opened(true);
    let ids = proposed(&mut core);
    applied(&core.set_text("G1", TextField::Name, "Top"));
    // Make again: current once made again, it is left as it is.
    assert!(of(&core, &ids[1]).checking);
    assert!(matches!(
        core.remake_proposal(&ids[1], AT),
        ReviewResult::Done { .. }
    ));
    let made = of(&core, &ids[1]);
    assert!(!made.checking);
    assert_eq!(made.state, ProposalState::Current);
    // An open: of the case as it is.
    assert!(of(&core, &ids[0]).checking);
    assert!(matches!(
        core.open_proposal(&ids[0]),
        EditResult::Shown { .. }
    ));
    assert!(!of(&core, &ids[0]).checking);
    assert!(matches!(core.close_proposal(AT), EditResult::Shown { .. }));
    // An agent's answer about the proposals: each as it is against the case
    // now, those waiting made again first.
    applied(&core.set_text("G3", TextField::Name, "Braking"));
    let answer = core.answer(
        Request::Review(af_agent::ReviewRequest::default()),
        context(),
    );
    let Ok(Answer::Review(review)) = answer else {
        panic!("{answer:?}");
    };
    let told = review
        .proposals
        .iter()
        .find(|proposal| proposal.id == ids[2])
        .unwrap_or_else(|| panic!("{}", ids[2]));
    assert_eq!(told.state, "stale");
    assert_eq!(core.history().rebasing, 0);
    // An agent's proposal built on one waiting: made again first.
    applied(&core.set_text("G1", TextField::Name, "Top again"));
    assert!(of(&core, &ids[6]).checking);
    let more = serde_json::json!([{ "command": "setText", "element": "G2", "field": "Name",
        "text": "Braking tests", "language": "en" }]);
    let (built, _) = propose(&mut core, &more, Some(&ids[6]));
    assert_eq!(of(&core, &built).state, ProposalState::Current);
    assert!(!of(&core, &ids[4]).checking);
}

#[test]
fn rs6_the_report_is_written_once_every_proposal_is_made_again() {
    let mut core = opened(true);
    let ids = proposed(&mut core);
    applied(&core.set_text("G1", TextField::Name, "Top"));
    core.settle_proposals();
    let json = match core.write_review("prechecks.sacm.xmi", AT) {
        af_api::contract::ReviewWrite::Written { json, .. } => json,
        other => panic!("{other:?}"),
    };
    // Read back on the same case, each current proposal is current.
    let mut again = opened(true);
    applied(&again.set_text("G1", TextField::Name, "Top"));
    assert!(matches!(
        again.open_review(json.as_bytes(), AT),
        af_api::contract::ReviewOpened::Opened { stale: 0, .. }
    ));
    assert_eq!(of(&again, &ids[1]).state, ProposalState::Current);
    // The recovery copy keeps those waiting as not current: restored, they
    // are made again by the user (PP11).
    applied(&core.set_text("G1", TextField::Name, "Top again"));
    assert!(matches!(
        core.recovery_copy("prechecks.sacm.xmi", AT),
        RecoveryCopy::Keep { .. }
    ));
}

/// The report the interface's tests of the rebase in the background open
/// (`ui/e2e/fixtures/rebase.review.json`): P1 G3's statement, P2 a Goal
/// under S1, P3 G5's statement and P4 Sn5's, none built on another.
/// Written again with `AF_UPDATE_FIXTURES` set.
#[test]
fn rs6_the_interface_fixture_is_four_proposals_on_their_own() {
    let mut core = opened(false);
    let mut ids = vec![proposal(&mut core, |core| {
        applied(&core.set_text("G3", TextField::Statement, "Detected within 50 ms."));
    })];
    ids.push(proposal(&mut core, |core| {
        let goal = added(core.add(Some("S1"), ElementKind::Goal, core.revision()));
        applied(&core.set_text(
            &goal,
            TextField::Statement,
            "Braking is released within 200 ms.",
        ));
    }));
    for (element, text) in [
        ("G5", "The driver is warned within 1 s."),
        ("Sn5", "Brake test report BT-9."),
    ] {
        ids.push(proposal(&mut core, |core| {
            applied(&core.set_text(element, TextField::Statement, text));
        }));
    }
    assert_eq!(ids, ["P1", "P2", "P3", "P4"]);
    let json = match core.write_review("prechecks.sacm.xmi", AT) {
        af_api::contract::ReviewWrite::Written { json, .. } => json,
        other => panic!("{other:?}"),
    };
    let path = format!(
        "{}/../../ui/e2e/fixtures/rebase.review.json",
        env!("CARGO_MANIFEST_DIR")
    );
    if std::env::var_os("AF_UPDATE_FIXTURES").is_some() {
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
fn rs6_one_built_on_one_edited_since_is_not_offered_while_the_first_waits() {
    let mut core = opened(true);
    let add =
        serde_json::json!([{ "command": "add", "parent": "G2", "kind": "Goal", "package": null }]);
    let (first, created) = propose(&mut core, &add, None);
    let goal = created[0][0].clone();
    let solution = serde_json::json!([{ "command": "add", "parent": goal, "kind": "Solution", "package": null }]);
    let (second, _) = propose(&mut core, &solution, Some(&first));
    // The user rewords the first's Goal in it: the one built on it is
    // stale until made again on it (AU4).
    assert!(matches!(
        core.open_proposal(&first),
        EditResult::Shown { .. }
    ));
    applied(&core.set_text(&goal, TextField::Statement, "Reworded in it."));
    assert!(matches!(core.close_proposal(AT), EditResult::Shown { .. }));
    let judged = states(&core);
    assert_eq!(
        judged,
        [
            (first.clone(), ProposalState::Current),
            (second.clone(), ProposalState::Stale)
        ]
    );
    // A change elsewhere: until the first is made again both are shown as
    // last judged, and its chain does not offer the second.
    applied(&core.set_text("G1", TextField::Name, "Top"));
    assert!(of(&core, &first).checking);
    assert_eq!(states(&core), judged);
    assert!(of(&core, &first).chain.is_empty());
    slices(&mut core);
    assert_eq!(states(&core), judged);
}

#[test]
fn rs6_an_agent_has_them_made_again_on_the_case_not_on_the_proposal_previewed() {
    let mut core = opened(true);
    let ids = proposed(&mut core);
    applied(&core.set_text("G1", TextField::Name, "Top"));
    // The user previews the first: the others still wait.
    assert!(matches!(
        core.open_proposal(&ids[0]),
        EditResult::Shown { .. }
    ));
    assert!(of(&core, &ids[2]).checking);
    // An agent reads the review, and builds on the chain's first: each is
    // made again on the case, not on what the preview shows.
    let answer = core.answer(
        Request::Review(af_agent::ReviewRequest::default()),
        context(),
    );
    assert!(matches!(answer, Ok(Answer::Review(_))), "{answer:?}");
    let named = serde_json::json!([{ "command": "setText", "element": "G5", "field": "Statement",
        "text": "Warned.", "language": "en" }]);
    propose(&mut core, &named, Some(&ids[4]));
    assert!(matches!(core.close_proposal(AT), EditResult::Shown { .. }));
    for id in [&ids[1], &ids[2], &ids[4], &ids[5], &ids[6]] {
        let proposal = of(&core, id);
        assert_eq!(proposal.state, ProposalState::Current, "{proposal:?}");
    }
}

#[test]
fn rs6_make_again_refused_after_making_the_last_one_again_moves_the_problem_list_on() {
    let mut core = opened(true);
    let id = proposal(&mut core, |core| {
        applied(&core.set_text("Sn5", TextField::Statement, "Brake test report BT-9."));
    });
    applied(&core.remove("Sn5", core.revision()));
    let before = core.problems().map(|problems| problems.review_revision);
    assert_eq!(before, core.review_revision());
    // Made again first, it is held stale; Make again then refuses, its
    // element gone, and the problem list carries the review's revision.
    assert!(matches!(
        core.remake_proposal(&id, AT),
        ReviewResult::Refused { .. }
    ));
    assert_ne!(core.review_revision(), before);
    assert_eq!(
        core.problems().map(|problems| problems.review_revision),
        core.review_revision()
    );
}

#[test]
fn rs6_one_held_stale_and_undone_back_waits_current_with_no_reason() {
    let mut core = opened(true);
    let id = proposal(&mut core, |core| {
        applied(&core.remove("G4", core.revision()));
    });
    // An add under G4 the removal now takes too: held stale.
    added(core.add(Some("G4"), ElementKind::Solution, core.revision()));
    slices(&mut core);
    assert_eq!(of(&core, &id).state, ProposalState::Stale);
    // Undone back: current again, its reason kept but not shown.
    applied(&core.undo());
    slices(&mut core);
    let undone = of(&core, &id);
    assert_eq!((undone.state, undone.held), (ProposalState::Current, None));
    // A change elsewhere: while it waits, current with no reason.
    applied(&core.set_text("G1", TextField::Name, "Top"));
    let waiting = of(&core, &id);
    assert!(waiting.checking);
    assert_eq!(
        (waiting.state, waiting.held),
        (ProposalState::Current, None)
    );
    slices(&mut core);
    let made = of(&core, &id);
    assert_eq!((made.state, made.held), (ProposalState::Current, None));
}

/// #1754: a proposal rejected while the one built on it still waits. That
/// one goes on naming what the rejected one made, not an element that another
/// proposal is given the same new id for.
#[test]
fn issue_1754_a_proposal_rejected_before_the_one_built_on_it_is_made_again_keeps_the_two_together()
{
    let mut core = opened(true);
    let add =
        serde_json::json!([{ "command": "add", "parent": "S1", "kind": "Goal", "package": null }]);
    let (first, created) = propose(&mut core, &add, None);
    let goal = created[0][0].clone();
    let reword = serde_json::json!([{ "command": "setText", "element": goal,
        "field": "Statement", "text": "Of the first.", "language": "en" }]);
    let (built_on, _) = propose(&mut core, &reword, Some(&first));
    let adds_other = serde_json::json!([
        { "command": "add", "parent": "S1", "kind": "Goal", "package": null, "as": "g" },
        { "command": "setText", "element": "$g", "field": "Statement", "text": "Of the other.",
            "language": "en" }]);
    let (other, _) = propose(&mut core, &adds_other, None);
    // The user's own Goal takes the id: each proposal is to give another.
    assert_eq!(
        added(core.add(Some("S1"), ElementKind::Goal, core.revision())),
        goal
    );
    applied(&core.set_text(&goal, TextField::Statement, "The user's."));
    // The case's copy, what changed, and the first made again: the one built
    // on it waits still.
    for _ in 0..3 {
        core.rebase_next();
    }
    assert!(of(&core, &built_on).checking, "setup");
    assert!(matches!(
        core.reject_proposal(&first, None, None, AT),
        ReviewResult::Done { .. }
    ));
    slices(&mut core);
    // What the rejected one makes is what the one built on it changes.
    let changes = |core: &Core, id: &str| of(core, id).changes;
    assert_eq!(
        changes(&core, &built_on)[0].elements[0].id,
        changes(&core, &first)[0].created[0]
    );
    // The other accepted, the first opened again: the one built on it writes
    // into the first's Goal, and leaves the other's alone.
    let others = changes(&core, &other)[0].created[0].clone();
    applied(&core.accept_proposal(&other, None, None, AT));
    slices(&mut core);
    assert!(matches!(
        core.reopen_proposal(&first),
        ReviewResult::Done { .. }
    ));
    slices(&mut core);
    assert!(matches!(
        core.remake_proposal(&built_on, AT),
        ReviewResult::Done { .. }
    ));
    applied(&core.accept_chain(&[first.clone(), built_on], &[None, None], None, AT));
    let firsts = changes(&core, &first)[0].created[0].clone();
    let says = |id: &str| {
        let element = core.element(id).unwrap_or_else(|| panic!("no {id}"));
        element.statement
    };
    assert_eq!(says(&firsts).as_deref(), Some("Of the first."));
    assert_eq!(says(&others).as_deref(), Some("Of the other."));
    assert_eq!(says(&goal).as_deref(), Some("The user's."));
}
