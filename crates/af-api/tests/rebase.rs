//! The rebase (AU2, AU3 of `docs/roadmap/agent-authoring.md`): after each
//! change of the case outside a proposal, every open proposal is made again
//! on it, current with the ids it now gives, or stale with why.

use af_api::contract::{
    EditResult, ElementKind, OpenResult, ProposalState, ReviewProposal, TextField,
};
use af_api::{Core, RecoveryCopy};
use af_layout::Style;

const AT: f64 = 1_764_000_000_000.0;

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

fn applied(result: &EditResult) {
    assert!(matches!(result, EditResult::Applied { .. }), "{result:?}");
}

/// The element an add made.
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

fn identifier(core: &Core, id: &str) -> Option<String> {
    core.element(id).map(|element| element.identifier)
}

/// Why `proposal` is stale, as its code and arguments.
fn held(proposal: &ReviewProposal) -> (String, Vec<String>) {
    assert_eq!(proposal.state, ProposalState::Stale, "{proposal:?}");
    let held = proposal
        .held
        .clone()
        .unwrap_or_else(|| panic!("stale with no reason: {proposal:?}"));
    (held.code, held.arguments)
}

#[test]
fn au2_a_goal_accepted_under_a_strategy_keeps_another_added_there_current_with_its_ids_now() {
    let mut core = opened();
    // Two proposals, each a Goal under S1 with its statement: made against
    // the same case, they give their Goals the same id and identifier.
    let make = |core: &mut Core, text: &str| {
        let text = text.to_owned();
        proposal(core, move |core| {
            let goal = added(core.add(Some("S1"), ElementKind::Goal, core.revision()));
            applied(&core.set_text(&goal, TextField::Statement, &text));
        })
    };
    let first = make(&mut core, "Braking is commanded only by the driver.");
    let second = make(&mut core, "Braking is released within 200 ms.");
    let was = of(&core, &second).changes[0].created[0].clone();
    assert_eq!(of(&core, &first).changes[0].created[0], was);
    let review_before = core.review().map(|review| review.revision);
    assert!(!matches!(
        core.accept_proposal(&first, None, None, AT),
        EditResult::Refused { .. }
    ));
    // The accept took the id: the second, made again, gives its Goal
    // another, and its statement names it (AU3). The two touch other lines
    // of the one inference S1 draws: no conflict.
    let now = of(&core, &second);
    assert_eq!(now.state, ProposalState::Current, "{now:?}");
    assert_eq!(now.held, None);
    let is = now.changes[0].created[0].clone();
    assert_ne!(is, was);
    assert_eq!(now.changes[1].elements[0].id, is);
    let taken = identifier(&core, &was).unwrap_or_else(|| panic!("the first Goal"));
    // Every element it created is said, its parts too: a later command or
    // proposal may name any of them by the id it was given.
    let renamed = now
        .renamed
        .iter()
        .find(|pair| pair.was == was)
        .unwrap_or_else(|| panic!("{:?}", now.renamed));
    assert_eq!(
        (renamed.was.as_str(), renamed.is.as_str()),
        (was.as_str(), is.as_str())
    );
    assert_eq!(renamed.was_identifier.as_deref(), Some(taken.as_str()));
    assert_ne!(renamed.is_identifier, renamed.was_identifier);
    assert_ne!(core.review().map(|review| review.revision), review_before);
    // Accepted in its turn, the case has both Goals.
    assert!(!matches!(
        core.accept_proposal(&second, None, None, AT),
        EditResult::Refused { .. }
    ));
    assert_eq!(
        core.element(&is)
            .and_then(|element| element.statement)
            .as_deref(),
        Some("Braking is released within 200 ms.")
    );
}

#[test]
fn au2_an_edit_elsewhere_keeps_a_proposal_current_and_the_review_unchanged() {
    let mut core = opened();
    let id = proposal(&mut core, |core| {
        applied(&core.set_text("G3", TextField::Statement, "Detected within 50 ms."));
    });
    let review = core.review().map(|review| review.revision);
    applied(&core.set_text("G1", TextField::Name, "Top"));
    let now = of(&core, &id);
    assert_eq!(now.state, ProposalState::Current);
    assert!(now.renamed.is_empty());
    // Its commands and ids are as they were: nothing to save in the review.
    assert_eq!(core.review().map(|review| review.revision), review);
}

#[test]
fn au2_an_edit_to_a_node_a_proposal_changes_holds_it_stale_naming_the_node() {
    let mut core = opened();
    let id = proposal(&mut core, |core| {
        applied(&core.set_text("G3", TextField::Statement, "Detected within 50 ms."));
    });
    applied(&core.set_text("G3", TextField::Name, "Braking"));
    assert_eq!(
        held(&of(&core, &id)),
        (
            "AF-REVIEW-030".to_owned(),
            vec![id.clone(), "G3".to_owned(), "G3".to_owned()]
        )
    );
    // Undone, the case is the one it was made against: current (PP2).
    applied(&core.undo());
    let now = of(&core, &id);
    assert_eq!((now.state, now.held), (ProposalState::Current, None));
    // Redone, stale again; Make again is the user's (PP7).
    applied(&core.redo());
    assert_eq!(held(&of(&core, &id)).0, "AF-REVIEW-030");
    assert!(matches!(
        core.remake_proposal(&id, AT),
        af_api::contract::ReviewResult::Done { .. }
    ));
    let now = of(&core, &id);
    assert_eq!((now.state, now.held), (ProposalState::Current, None));
}

#[test]
fn au2_removing_the_node_a_proposal_adds_under_holds_it_stale_by_its_command() {
    let mut core = opened();
    let id = proposal(&mut core, |core| {
        added(core.add(Some("G3"), ElementKind::Solution, core.revision()));
    });
    applied(&core.remove("G3", core.revision()));
    let (code, arguments) = held(&of(&core, &id));
    assert_eq!(code, "AF-REVIEW-014");
    assert_eq!(arguments[..2], [id, "1".to_owned()]);
}

#[test]
fn au2_a_removal_that_now_takes_a_node_the_user_added_under_it_is_stale() {
    let mut core = opened();
    let id = proposal(&mut core, |core| {
        applied(&core.remove("G4", core.revision()));
    });
    let added = added(core.add(Some("G4"), ElementKind::Solution, core.revision()));
    let shown = identifier(&core, &added);
    let (code, arguments) = held(&of(&core, &id));
    assert_eq!(code, "AF-REVIEW-031");
    let mut expected = vec![id, "1".to_owned(), added];
    expected.extend(shown);
    assert_eq!(arguments, expected);
}

#[test]
fn au3_the_recovery_copy_keeps_a_proposals_ids_now_and_why_it_is_stale() {
    let mut core = opened();
    let goal = |core: &mut Core| {
        added(core.add(Some("S1"), ElementKind::Goal, core.revision()));
    };
    let second = proposal(&mut core, goal);
    let third = proposal(&mut core, |core| {
        applied(&core.set_text("G3", TextField::Statement, "Detected within 50 ms."));
    });
    // A Goal the user adds under S1 takes the one the proposal gave its
    // own; an edit of G3 holds the other stale. (Not an accept: a copy
    // holding an accepted proposal is not read back, a fault of its own.)
    goal(&mut core);
    applied(&core.set_text("G3", TextField::Name, "Braking"));
    let renamed = of(&core, &second).renamed;
    let why = of(&core, &third).held;
    assert!(renamed.iter().any(|pair| pair.is_identifier.is_some()));
    assert!(why.is_some());
    let copy = match core.recovery_copy("case.sacm.xmi", AT) {
        RecoveryCopy::Keep { copy, .. } => copy,
        other => panic!("{other:?}"),
    };
    let mut again = opened();
    let restored = again.restore(copy.as_bytes());
    assert!(
        !matches!(restored, EditResult::Refused { .. }),
        "{restored:?}"
    );
    assert_eq!(of(&again, &second).renamed, renamed);
    assert_eq!(of(&again, &second).state, ProposalState::Current);
    let restored = of(&again, &third);
    assert_eq!((restored.state, restored.held), (ProposalState::Stale, why));
}

#[test]
fn au3_an_agent_reads_a_proposals_ids_now_and_why_another_is_stale() {
    let mut core = opened();
    let goal = proposal(&mut core, |core| {
        added(core.add(Some("S1"), ElementKind::Goal, core.revision()));
    });
    let edit = proposal(&mut core, |core| {
        applied(&core.set_text("G3", TextField::Statement, "Detected within 50 ms."));
    });
    added(core.add(Some("S1"), ElementKind::Goal, core.revision()));
    applied(&core.set_text("G3", TextField::Name, "Braking"));
    let context = af_api::AgentContext {
        answerer: "file-1",
        case: "prechecks.sacm.xmi",
        client: Some("Claude Code"),
        session: "s1",
        at: AT,
        mode: af_agent::modes::FILE,
    };
    let Ok(af_agent::Answer::Review(review)) = core.answer(
        af_agent::Request::Review(af_agent::ReviewRequest::default()),
        context,
    ) else {
        panic!("not a review");
    };
    let read = |id: &str| {
        review
            .proposals
            .iter()
            .find(|proposal| proposal.id == id)
            .cloned()
            .unwrap_or_else(|| panic!("no {id}"))
    };
    let made = read(&goal);
    assert_eq!(made.state, "current");
    let renamed = made
        .renamed
        .iter()
        .find(|pair| pair.is_identifier.is_some())
        .unwrap_or_else(|| panic!("{:?}", made.renamed));
    // Its created ids are the ones it gives now.
    assert!(made.created.contains(&renamed.is));
    assert!(!made.created.contains(&renamed.was));
    assert_eq!(made.stale_reason, None);
    let stale = read(&edit);
    assert_eq!(stale.state, "stale");
    let reason = stale.stale_reason.unwrap_or_else(|| panic!("no reason"));
    assert_eq!(reason.code, "AF-REVIEW-030");
    // By its id alone: an identifier is the case's text (MF10).
    assert_eq!(reason.arguments, [edit, "G3".to_owned()]);
}

/// Accepts `id`.
fn accept(core: &mut Core, id: &str) {
    let accepted = core.accept_proposal(id, None, None, AT);
    assert!(
        !matches!(accepted, EditResult::Refused { .. }),
        "{accepted:?}"
    );
}

/// The nodes `proposal` renamed, by their identifiers then and now.
fn renumbered(proposal: &ReviewProposal) -> Vec<(String, String)> {
    proposal
        .renamed
        .iter()
        .filter_map(|pair| Some((pair.was_identifier.clone()?, pair.is_identifier.clone()?)))
        .collect()
}

#[test]
fn au3_two_goals_renumbered_at_once_are_each_said() {
    let mut core = opened();
    let first = proposal(&mut core, |core| {
        added(core.add(Some("S1"), ElementKind::Goal, core.revision()));
    });
    let both = proposal(&mut core, |core| {
        added(core.add(Some("S1"), ElementKind::Goal, core.revision()));
        added(core.add(Some("S1"), ElementKind::Goal, core.revision()));
    });
    accept(&mut core, &first);
    let now = of(&core, &both);
    assert_eq!(now.state, ProposalState::Current, "{now:?}");
    // Each of its Goals moved up one: two pairs, not one Goal renamed twice.
    assert_eq!(
        renumbered(&now),
        [
            ("G6".to_owned(), "G7".to_owned()),
            ("G7".to_owned(), "G8".to_owned())
        ]
    );
}

#[test]
fn au3_an_identifier_the_user_changes_in_the_proposal_is_the_one_said() {
    let mut core = opened();
    let goal = |core: &mut Core| {
        added(core.add(Some("S1"), ElementKind::Goal, core.revision()));
    };
    let first = proposal(&mut core, goal);
    let second = proposal(&mut core, goal);
    accept(&mut core, &first);
    let renamed = of(&core, &second).renamed;
    let is = renamed
        .iter()
        .find(|pair| pair.is_identifier.is_some())
        .map(|pair| pair.is.clone())
        .unwrap_or_else(|| panic!("{renamed:?}"));
    assert!(matches!(
        core.open_proposal(&second),
        EditResult::Shown { .. }
    ));
    applied(&core.set_text(&is, TextField::Identifier, "G99"));
    assert!(matches!(core.close_proposal(AT), EditResult::Shown { .. }));
    assert_eq!(
        renumbered(&of(&core, &second)),
        [("G6".to_owned(), "G99".to_owned())]
    );
}

#[test]
fn au2_a_second_parent_the_proposal_gives_stays_current_when_its_line_gets_another_id() {
    let mut core = opened();
    // Sn1 given G3 as a second parent: a relationship the proposal makes.
    let id = proposal(&mut core, |core| {
        applied(&core.connect_node("Sn1", "G3", None, core.revision()));
    });
    // A Solution added elsewhere takes the relationship's id.
    added(core.add(Some("G5"), ElementKind::Solution, core.revision()));
    let now = of(&core, &id);
    assert_eq!((now.state, now.held), (ProposalState::Current, None));
}

#[test]
fn au2_a_proposal_that_moves_a_goal_away_and_back_stays_current_when_a_goal_is_added_beside_it() {
    let mut core = opened();
    let id = proposal(&mut core, |core| {
        applied(&core.move_node("G3", Some("G4"), core.revision()));
        applied(&core.move_node("G3", Some("S1"), core.revision()));
        applied(&core.set_text("G3", TextField::Statement, "Detected within 50 ms."));
    });
    added(core.add(Some("S1"), ElementKind::Goal, core.revision()));
    let now = of(&core, &id);
    assert_eq!((now.state, now.held), (ProposalState::Current, None));
}

/// The pattern fixture (R24, R33), opened.
fn pattern_opened() -> Core {
    let path = format!(
        "{}/../../testdata/sacm/pattern-file.sacm.xmi",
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

#[test]
fn au2_a_pattern_renamed_or_its_intent_set_after_a_proposal_that_sets_it_holds_that_one_stale() {
    use af_api::contract::PatternTopic;
    let mut core = pattern_opened();
    let name = proposal(&mut core, |core| {
        applied(&core.set_pattern_text(PatternTopic::Name, "Argument over each shell command"));
    });
    let intent = proposal(&mut core, |core| {
        applied(&core.set_pattern_text(PatternTopic::Intent, "One branch per command."));
    });
    let motivation = proposal(&mut core, |core| {
        applied(&core.set_pattern_text(PatternTopic::Motivation, "Too many to argue one by one."));
    });
    // The user renames the pattern: the root package's name (W77), which
    // touches no node, is what the first proposal sets.
    applied(&core.set_pattern_text(PatternTopic::Name, "Commands, each argued"));
    assert_eq!(
        held(&of(&core, &name)),
        (
            "AF-REVIEW-030".to_owned(),
            vec![name.clone(), "pattern_commands".to_owned()]
        )
    );
    assert_eq!(of(&core, &intent).state, ProposalState::Current);
    assert_eq!(of(&core, &motivation).state, ProposalState::Current);
    // The intent set by the user: the second, and only the second, too.
    applied(&core.set_pattern_text(PatternTopic::Intent, "A branch for each command."));
    assert_eq!(held(&of(&core, &intent)).0, "AF-REVIEW-030");
    assert_eq!(of(&core, &motivation).state, ProposalState::Current);
}
