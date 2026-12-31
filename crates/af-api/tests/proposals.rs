//! Proposals through the core (milestone 4, step 2, G2): a proposal shown
//! as the case it leaves, every query answering for it and every edit going
//! into it (PP3); what it adds, changes and removes (PP4); accepted as one
//! undo step, rejected, removed, made again (PP5 to PP7); the case saved,
//! never the proposal, and findings refused while one is open (PP8); and the
//! recovery copy carrying it, version 3 (PP11).

use af_api::contract::{
    AcpKind, EditResult, ElementKind, FindingStatus, OpenResult, ProposalState, ProposalStatus,
    ReviewResult, TextField, WriteResult,
};
use af_api::{Core, FoundRecovery, RecoveryCopy};
use af_layout::Style;

const AT: f64 = 1_764_000_000_000.0;

fn sample() -> Vec<u8> {
    let path = format!(
        "{}/../../testdata/sacm/prechecks.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"))
}

fn opened(bytes: &[u8]) -> Core {
    let mut core = Core::without_fonts(Style::default(), "en");
    assert!(
        matches!(core.open(bytes), OpenResult::Opened { .. }),
        "setup"
    );
    core
}

fn claim_guideline() -> String {
    let catalogue = af_sccg::built_in().unwrap_or_else(|error| panic!("{error:?}"));
    catalogue
        .review_profiles
        .iter()
        .find(|profile| profile.id == "claim_review")
        .map(|profile| profile.review_passes[0].guideline_ids[0].clone())
        .unwrap_or_else(|| panic!("setup: claim_review"))
}

/// Files F1 on G3.
fn file(core: &mut Core) -> ReviewResult {
    core.file_finding("G3", &[claim_guideline()], "Vague.", None, Some("Ana"), AT)
}

fn statement(core: &Core, id: &str) -> Option<String> {
    core.element(id).and_then(|element| element.statement)
}

fn shown(result: EditResult) -> (u32, Option<String>) {
    match result {
        EditResult::Shown { revision, proposal } => (revision, proposal),
        other => panic!("not shown: {other:?}"),
    }
}

fn applied(result: &EditResult) {
    assert!(matches!(result, EditResult::Applied { .. }), "{result:?}");
}

fn code(result: EditResult) -> String {
    match result {
        EditResult::Refused { code } => code,
        other => panic!("not refused: {other:?}"),
    }
}

const CASE_TEXT: &str = "Unintended braking is mitigated.";
const PROPOSED: &str = "Unintended braking is detected within 50 ms.";

/// A core with F1 filed, and P1 answering it, open, setting G3's statement.
fn proposing() -> Core {
    let mut core = opened(&sample());
    assert!(matches!(file(&mut core), ReviewResult::Done { .. }));
    let (_, proposal) = shown(core.start_proposal(Some("F1"), Some("Ana"), AT));
    assert_eq!(proposal.as_deref(), Some("P1"));
    applied(&core.set_text("G3", TextField::Statement, PROPOSED));
    core
}

#[test]
fn pp3_an_open_proposal_is_what_every_query_shows_and_the_case_waits() {
    let mut core = opened(&sample());
    assert_eq!(statement(&core, "G3").as_deref(), Some(CASE_TEXT));
    let before = core.revision();
    let (revision, proposal) = shown(core.start_proposal(None, None, AT));
    assert!(revision > before);
    assert_eq!(proposal.as_deref(), Some("P1"));
    let history = core.history();
    assert_eq!(history.proposal.as_deref(), Some("P1"));
    assert!(!history.can_undo, "nothing in the proposal yet");

    applied(&core.set_text("G3", TextField::Statement, PROPOSED));
    assert_eq!(statement(&core, "G3").as_deref(), Some(PROPOSED));
    let history = core.history();
    assert!(history.can_undo);
    assert!(!history.modified, "the case has no change");
    // Undo takes back the proposal's change, not the case's.
    applied(&core.undo());
    assert_eq!(statement(&core, "G3").as_deref(), Some(CASE_TEXT));
    applied(&core.redo());

    // Closed, the case is shown again, as it was; revisions only go up.
    let at = core.revision();
    let (revision, proposal) = shown(core.close_proposal(AT + 1.0));
    assert!(revision > at);
    assert_eq!(proposal, None);
    assert_eq!(statement(&core, "G3").as_deref(), Some(CASE_TEXT));
    assert_eq!(core.history().proposal, None);
    applied(&core.set_text("G1", TextField::Name, "Top"));
    assert!(core.revision() > revision);

    let review = core.review().unwrap_or_else(|| panic!("a review"));
    assert_eq!(review.proposals.len(), 1);
    let kept = &review.proposals[0];
    assert_eq!(kept.edited_at, Some(AT + 1.0));
    assert_eq!(kept.changes.len(), 1);
    assert_eq!(kept.changes[0].command, "setText");
    assert_eq!(kept.changes[0].field, Some(TextField::Statement));
    assert_eq!(
        kept.changes[0].elements[0].identifier.as_deref(),
        Some("G3")
    );
    // The case changed since, elsewhere: made again on it, current (AU2).
    assert_eq!(kept.state, ProposalState::Current);
    assert_eq!(kept.held, None);
}

#[test]
fn pp4_what_the_open_proposal_adds_changes_and_removes() {
    let mut core = proposing();
    let added = match core.add(Some("G3"), ElementKind::Solution, core.revision()) {
        EditResult::Applied {
            element: Some(element),
            ..
        } => element,
        other => panic!("{other:?}"),
    };
    applied(&core.remove("Sn1", core.revision()));
    let proposing = core.proposing().unwrap_or_else(|| panic!("open"));
    assert_eq!(proposing.id, "P1");
    assert_eq!(proposing.answers, ["F1"]);
    assert_eq!(proposing.commands, 3);
    assert!(proposing.added.contains(&added), "{proposing:?}");
    assert!(
        proposing.changed.contains(&"G3".to_owned()),
        "{proposing:?}"
    );
    assert!(!proposing.changed.contains(&added));
    let removed: Vec<_> = proposing
        .removed
        .iter()
        .map(|node| node.identifier.clone().unwrap_or_default())
        .collect();
    assert!(removed.contains(&"Sn1".to_owned()), "{proposing:?}");

    shown(core.close_proposal(AT));
    assert_eq!(core.proposing(), None);
}

#[test]
fn pp5_an_accept_closes_the_proposal_applies_it_as_one_undo_step_and_resolves() {
    let mut core = proposing();
    let result = core.accept_proposal("P1", Some("Proposal P1 accepted"), Some("Bo"), AT);
    applied(&result);
    assert_eq!(core.history().proposal, None);
    assert_eq!(statement(&core, "G3").as_deref(), Some(PROPOSED));
    assert!(core.history().modified);
    let review = core.review().unwrap_or_else(|| panic!("a review"));
    assert!(matches!(
        review.proposals[0].status,
        ProposalStatus::Accepted { .. }
    ));
    assert!(matches!(
        &review.findings[0].status,
        FindingStatus::Resolved { note: Some(note), .. } if note == "Proposal P1 accepted"
    ));
    // Undo takes the change back, as one step; the review stays.
    applied(&core.undo());
    assert_eq!(statement(&core, "G3").as_deref(), Some(CASE_TEXT));
    assert!(!core.history().modified);
    let review = core.review().unwrap_or_else(|| panic!("a review"));
    assert!(matches!(
        review.proposals[0].status,
        ProposalStatus::Accepted { .. }
    ));
}

#[test]
fn pp8_findings_wait_while_a_proposal_is_open_and_save_writes_the_case() {
    let mut core = proposing();
    assert!(matches!(
        file(&mut core),
        ReviewResult::Refused { code, .. } if code == "AF-REVIEW-018"
    ));
    assert_eq!(code(core.start_proposal(None, None, AT)), "AF-REVIEW-016");
    let written = match core.write() {
        WriteResult::Written { xmi, .. } => xmi,
        other => panic!("{other:?}"),
    };
    assert!(written.contains(CASE_TEXT) && !written.contains(PROPOSED));
    // A proposal open is not rejected: it is closed first.
    assert!(matches!(
        core.reject_proposal("P1", None, None, AT),
        ReviewResult::Refused { code, .. } if code == "AF-REVIEW-016"
    ));
    shown(core.close_proposal(AT));
    assert!(matches!(
        core.reject_proposal("P1", Some("Bo"), Some("No."), AT),
        ReviewResult::Done { .. }
    ));
    assert_eq!(code(core.close_proposal(AT)), "AF-REVIEW-016");
}

#[test]
fn pp6_the_open_proposal_removed_is_closed_and_gone() {
    let mut core = proposing();
    let (_, proposal) = shown(core.remove_proposal("P1", AT));
    assert_eq!(proposal, None);
    assert_eq!(statement(&core, "G3").as_deref(), Some(CASE_TEXT));
    let review = core.review().unwrap_or_else(|| panic!("a review"));
    assert!(review.proposals.is_empty());
    assert_eq!(review.open, None);
    // One not open is removed without changing what is shown.
    shown(core.start_proposal(None, None, AT));
    applied(&core.set_text("G3", TextField::Statement, PROPOSED));
    shown(core.close_proposal(AT));
    assert!(matches!(
        core.remove_proposal("P2", AT),
        EditResult::Reviewed { .. }
    ));
}

#[test]
fn pp7_a_stale_proposal_is_made_again_and_then_opens() {
    let mut core = proposing();
    shown(core.close_proposal(AT));
    // G3, which P1 changes, changed in the case: stale (AU2).
    applied(&core.set_text("G3", TextField::Name, "Top"));
    assert_eq!(code(core.open_proposal("P1")), "AF-REVIEW-013");
    assert!(matches!(
        core.remake_proposal("P1", AT),
        ReviewResult::Done { .. }
    ));
    shown(core.open_proposal("P1"));
    assert_eq!(statement(&core, "G3").as_deref(), Some(PROPOSED));
    assert_eq!(
        core.element("G3")
            .and_then(|element| element.name)
            .as_deref(),
        Some("Top"),
        "made on the case as it is"
    );
}

#[test]
fn pp11_the_recovery_copy_carries_proposals_current_as_they_were() {
    let core = proposing();
    // Made while P1 is open: the case's document, with P1 as it stands.
    let copy = match core.recovery_copy("case.sacm.xmi", AT) {
        RecoveryCopy::Keep { copy, .. } => copy,
        other => panic!("{other:?}"),
    };
    let envelope: serde_json::Value =
        serde_json::from_str(&copy).unwrap_or_else(|error| panic!("{error}"));
    // The case is kept, not the proposal: its text is only in P1's command.
    let xmi = envelope["xmi"].as_str().unwrap_or_default();
    assert!(xmi.contains(CASE_TEXT) && !xmi.contains(PROPOSED));
    assert!(envelope["review"]["proposals"][0]["steps"][0]["command"]["text"] == PROPOSED);

    let mut again = opened(&sample());
    assert!(matches!(
        again.read_recovery(copy.as_bytes()),
        FoundRecovery::Found {
            findings: 1,
            proposals: 1,
            marks: 0,
            ..
        }
    ));
    assert!(matches!(
        again.restore(copy.as_bytes()),
        EditResult::Reviewed { .. }
    ));
    let review = again.review().unwrap_or_else(|| panic!("a review"));
    assert_eq!(review.proposals[0].state, ProposalState::Current);
    assert_eq!(review.open, None);
    shown(again.open_proposal("P1"));
    assert_eq!(statement(&again, "G3").as_deref(), Some(PROPOSED));
    // A restore is not made into a proposal.
    assert_eq!(code(again.restore(copy.as_bytes())), "AF-REVIEW-016");
}

#[test]
fn pp4_a_first_statement_on_a_node_the_case_has_is_a_change_not_an_addition() {
    let mut core = opened(&sample());
    // The case has a Goal with no statement yet.
    let goal = match core.add(Some("G3"), ElementKind::Goal, core.revision()) {
        EditResult::Applied {
            element: Some(element),
            ..
        } => element,
        other => panic!("{other:?}"),
    };
    assert_eq!(statement(&core, &goal), None, "setup");
    shown(core.start_proposal(None, None, AT));
    applied(&core.set_text(&goal, TextField::Statement, "Detected."));
    let proposing = core.proposing().unwrap_or_else(|| panic!("open"));
    assert_eq!(proposing.changed, vec![goal.clone()], "{proposing:?}");
    assert!(proposing.added.is_empty(), "{proposing:?}");
}

#[test]
fn pp4_making_a_node_public_or_private_changes_it() {
    // Setting and clearing the mark write only citations in an interface,
    // which no node draws (W67): the node itself is what changed.
    let path = format!(
        "{}/../../testdata/sacm/modular-public.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"));
    for (id, public) in [("SSn1", true), ("BG1", false)] {
        let mut core = opened(&bytes);
        shown(core.start_proposal(None, None, AT));
        applied(&core.set_public(id, public, None, core.revision()));
        let proposing = core.proposing().unwrap_or_else(|| panic!("open"));
        assert_eq!(proposing.changed, vec![id.to_owned()], "{proposing:?}");
        assert!(proposing.added.is_empty(), "{proposing:?}");
        assert!(proposing.removed.is_empty(), "{proposing:?}");
    }
}

#[test]
fn pp4_promoting_a_node_public_already_changes_it() {
    // W107: only the outer module's interface changes, and the node keeps
    // its public decorator; it is what changed all the same.
    let path = format!(
        "{}/../../testdata/sacm/nested-modules.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"));
    let mut core = opened(&bytes);
    shown(core.start_proposal(None, None, AT));
    applied(&core.set_public("G1", true, Some("pkg_system"), core.revision()));
    let proposing = core.proposing().unwrap_or_else(|| panic!("open"));
    assert_eq!(proposing.changed, vec!["G1".to_owned()], "{proposing:?}");
}

#[test]
fn pp5_accepting_the_open_proposal_that_changes_nothing_leaves_it_shown() {
    let mut core = opened(&sample());
    shown(core.start_proposal(None, None, AT));
    applied(&core.set_text("G3", TextField::Statement, PROPOSED));
    applied(&core.undo());
    let revision = core.revision();
    assert_eq!(
        code(core.accept_proposal("P1", None, None, AT)),
        "AF-REVIEW-017"
    );
    assert_eq!(
        core.history().proposal.as_deref(),
        Some("P1"),
        "still shown"
    );
    assert_eq!(core.revision(), revision);
}

#[test]
fn pp4_a_line_removed_changes_the_nodes_at_its_ends() {
    let mut core = opened(&sample());
    shown(core.start_proposal(None, None, AT));
    applied(&core.remove_line("I2", "G2", "G4", core.revision()));
    let proposing = core.proposing().unwrap_or_else(|| panic!("open"));
    assert!(
        proposing.changed.contains(&"G2".to_owned()),
        "{proposing:?}"
    );
    assert!(
        proposing.changed.contains(&"G4".to_owned()),
        "{proposing:?}"
    );
    assert!(
        proposing.removed.is_empty(),
        "no node removed: {proposing:?}"
    );
}

#[test]
fn pp11_a_proposal_started_and_unchanged_is_not_kept_and_the_open_ones_edit_is() {
    let mut core = opened(&sample());
    shown(core.start_proposal(None, None, AT));
    assert!(!core.has_findings(), "nothing would be lost");
    assert!(matches!(
        core.recovery_copy("case.sacm.xmi", AT),
        RecoveryCopy::Remove { .. }
    ));
    applied(&core.set_text("G3", TextField::Statement, PROPOSED));
    assert!(core.has_findings());
    // A crash never closes it: the copy says when it was edited.
    let copy = match core.recovery_copy("case.sacm.xmi", AT + 5.0) {
        RecoveryCopy::Keep { copy, .. } => copy,
        other => panic!("{other:?}"),
    };
    let envelope: serde_json::Value =
        serde_json::from_str(&copy).unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(envelope["review"]["proposals"][0]["editedAt"], AT + 5.0);
}

#[test]
fn pp10_an_add_names_its_parent_alone_and_a_top_level_goal_nothing() {
    let mut core = opened(&sample());
    shown(core.start_proposal(None, None, AT));
    let solution = match core.add(Some("G3"), ElementKind::Solution, core.revision()) {
        EditResult::Applied {
            element: Some(element),
            ..
        } => element,
        other => panic!("{other:?}"),
    };
    applied(&core.add(None, ElementKind::Goal, core.revision()));
    let review = core.review().unwrap_or_else(|| panic!("a review"));
    let changes = &review.proposals[0].changes;
    assert_eq!(changes.len(), 2, "{changes:?}");
    assert_eq!(changes[0].command, "add");
    assert_eq!(changes[0].kind, Some(ElementKind::Solution));
    let named: Vec<_> = changes[0]
        .elements
        .iter()
        .map(|element| element.identifier.as_deref())
        .collect();
    assert_eq!(named, vec![Some("G3")]);
    // Not the package the new Goal goes into.
    assert!(changes[1].elements.is_empty(), "{changes:?}");
    // Each says what it created.
    assert!(changes[0].created.contains(&solution), "{changes:?}");
    assert!(!changes[1].created.is_empty(), "{changes:?}");
}

#[test]
fn rt5_a_change_carries_the_words_it_writes_and_an_add_none() {
    let mut core = opened(&sample());
    shown(core.start_proposal(None, None, AT));
    applied(&core.add(Some("G3"), ElementKind::Solution, core.revision()));
    applied(&core.set_text("G3", TextField::Statement, PROPOSED));
    let review = core.review().unwrap_or_else(|| panic!("a review"));
    let changes = &review.proposals[0].changes;
    assert_eq!(changes.len(), 2, "{changes:?}");
    assert!(changes[0].texts.is_empty(), "an add writes no words");
    assert_eq!(changes[1].texts, vec![PROPOSED.to_owned()]);
}

#[test]
fn pp10_an_acps_description_is_named_as_the_case_draws_it() {
    let path = format!(
        "{}/../../testdata/sacm/acps.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"));
    let mut core = opened(&bytes);
    let claim = match core.add_acp(
        "E2",
        "G3",
        "Sn2",
        AcpKind::Description,
        "x",
        core.revision(),
    ) {
        EditResult::Applied {
            element: Some(claim),
            ..
        } => claim,
        other => panic!("setup: {other:?}"),
    };
    shown(core.start_proposal(None, None, AT));
    applied(&core.set_text(&claim, TextField::Statement, "Tested."));
    applied(&core.remove_acp("E2", &claim, false, core.revision()));
    shown(core.close_proposal(AT));
    let review = core.review().unwrap_or_else(|| panic!("a review"));
    let changes = &review.proposals[0].changes;
    // Its text set, then the ACP removed: both name ACP5, which the case has.
    assert_eq!(changes[0].elements[0].identifier.as_deref(), Some("ACP5"));
    assert_eq!(changes[1].command, "removeAcp");
    assert_eq!(changes[1].elements[1].identifier.as_deref(), Some("ACP5"));
}

#[test]
fn closing_with_nothing_open_says_nothing_is_open() {
    let mut core = Core::without_fonts(Style::default(), "en");
    assert_eq!(code(core.close_proposal(AT)), "AF-EDIT-007");
}

/// The statuses of the review's proposals, with who made and who decided
/// each, as `id status maker decider`.
fn decided(core: &Core) -> Vec<String> {
    let review = core.review().unwrap_or_else(|| panic!("a review"));
    review
        .proposals
        .iter()
        .map(|proposal| {
            let (status, decider) = match &proposal.status {
                ProposalStatus::Open => ("open", None),
                ProposalStatus::Accepted { by, .. } => ("accepted", by.as_deref()),
                ProposalStatus::Rejected { by, .. } => ("rejected", by.as_deref()),
            };
            format!(
                "{} {status} {} {}",
                proposal.id,
                proposal.by.as_deref().unwrap_or("-"),
                decider.unwrap_or("-")
            )
        })
        .collect()
}

#[test]
fn pp11_a_copy_with_proposals_decided_reads_back_with_who_made_and_who_decided_each() {
    // P1 made by Ana and accepted by Bo; P2 made by Ana and rejected by Cy.
    let mut core = proposing();
    applied(&core.accept_proposal("P1", None, Some("Bo"), AT));
    shown(core.start_proposal(None, Some("Ana"), AT));
    applied(&core.set_text("G1", TextField::Statement, "Changed in P2."));
    shown(core.close_proposal(AT));
    assert!(matches!(
        core.reject_proposal("P2", Some("Cy"), Some("Not now."), AT),
        ReviewResult::Done { .. }
    ));
    let expected = [
        "P1 accepted Ana Bo".to_owned(),
        "P2 rejected Ana Cy".to_owned(),
    ];
    assert_eq!(decided(&core), expected);
    let copy = match core.recovery_copy("case.sacm.xmi", AT) {
        RecoveryCopy::Keep { copy, .. } => copy,
        other => panic!("{other:?}"),
    };
    // Who decided is `decidedBy`, beside the maker's `by`.
    let envelope: serde_json::Value =
        serde_json::from_str(&copy).unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(envelope["review"]["proposals"][0]["by"], "Ana");
    assert_eq!(envelope["review"]["proposals"][0]["decidedBy"], "Bo");
    let restored = |copy: &str| {
        let mut again = opened(&sample());
        assert!(
            matches!(
                again.read_recovery(copy.as_bytes()),
                FoundRecovery::Found { proposals: 2, .. }
            ),
            "{:?}",
            again.read_recovery(copy.as_bytes())
        );
        let result = again.restore(copy.as_bytes());
        assert!(!matches!(result, EditResult::Refused { .. }), "{result:?}");
        decided(&again)
    };
    assert_eq!(restored(&copy), expected);
    // A key given twice is not guessed at.
    for (key, twice) in [
        ("\"name\":", "\"name\":\"other\",\"name\":"),
        ("\"decidedBy\":", "\"decidedBy\":\"other\",\"decidedBy\":"),
    ] {
        let unread = copy.replacen(key, twice, 1);
        assert_ne!(unread, copy, "setup: {key}");
        assert!(
            matches!(
                opened(&sample()).read_recovery(unread.as_bytes()),
                FoundRecovery::Unreadable { code } if code == "AF-RECOVER-002"
            ),
            "{key}"
        );
    }
}

#[test]
fn a_module_a_proposal_renames_is_named_by_its_module_identifier_before_it() {
    let path = format!(
        "{}/../../testdata/sacm/modular.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"));
    let mut core = opened(&bytes);
    let (_, proposal) = shown(core.start_proposal(None, Some("Ana"), AT));
    assert_eq!(proposal.as_deref(), Some("P1"));
    applied(&core.rename_module("pkg_braking", "Brakes"));
    applied(&core.add_module(Some("pkg_vehicle"), "Steering"));
    let review = core
        .review()
        .unwrap_or_else(|| panic!("a review of the open case"));
    let changes = &review.proposals[0].changes;
    let named = |command: &str| {
        changes
            .iter()
            .find(|change| change.command == command)
            .and_then(|change| change.elements.first())
            .and_then(|element| element.identifier.clone())
    };
    // Shown, the proposal's preview names it Brakes already: the change
    // says the module it renames, as the case has it (MX5).
    assert_eq!(named("renameModule").as_deref(), Some("Braking"));
    // A new module is named beside one, also by its identifier.
    assert_eq!(named("addModule").as_deref(), Some("Vehicle"));
}

#[test]
fn an_away_element_a_proposal_adds_names_its_parent_and_the_element_it_cites() {
    let path = format!(
        "{}/../../testdata/sacm/modular.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"));
    let mut core = opened(&bytes);
    let (_, proposal) = shown(core.start_proposal(None, Some("Ana"), AT));
    assert_eq!(proposal.as_deref(), Some("P1"));
    let revision = core.revision();
    applied(&core.add_away(
        "G1",
        af_api::contract::ElementKind::Assumption,
        "BA1",
        false,
        None,
        revision,
    ));
    let review = core
        .review()
        .unwrap_or_else(|| panic!("a review of the open case"));
    let change = &review.proposals[0].changes[0];
    assert_eq!(change.command, "addAway");
    assert_eq!(change.kind, Some(af_api::contract::ElementKind::Assumption));
    let named: Vec<Option<&str>> = change
        .elements
        .iter()
        .map(|element| element.identifier.as_deref())
        .collect();
    assert_eq!(named, [Some("G1"), Some("BA1")]);
    assert_eq!(change.created.len(), 1 + 1, "the claim and its context");
}

/// A report opened counts its stale proposals and not its current ones
/// (RR6), and the recovery copy keeps which is which (PP11): both now
/// compare each distinct case a proposal was made against once.
#[test]
fn rr6_pp11_a_report_and_a_copy_tell_a_stale_proposal_from_a_current_one() {
    let mut core = opened(&sample());
    shown(core.start_proposal(None, Some("Ana"), AT));
    applied(&core.set_text("G3", TextField::Statement, PROPOSED));
    shown(core.close_proposal(AT));
    shown(core.start_proposal(None, Some("Ana"), AT));
    applied(&core.set_text("G5", TextField::Statement, "Another claim."));
    shown(core.close_proposal(AT));
    // G3, which P1 changes, changed in the case: P1 stale, P2 made again
    // and current (AU2).
    applied(&core.set_text("G3", TextField::Name, "Top"));
    let states = |core: &Core| -> Vec<(String, ProposalState)> {
        core.review()
            .unwrap_or_else(|| panic!("a review"))
            .proposals
            .into_iter()
            .map(|proposal| (proposal.id, proposal.state))
            .collect()
    };
    let expected = vec![
        ("P1".to_owned(), ProposalState::Stale),
        ("P2".to_owned(), ProposalState::Current),
    ];
    assert_eq!(states(&core), expected, "setup");

    let copy = match core.recovery_copy("case.sacm.xmi", AT) {
        RecoveryCopy::Keep { copy, .. } => copy,
        other => panic!("{other:?}"),
    };
    let json = match core.write_review("case.sacm.xmi", AT) {
        af_api::contract::ReviewWrite::Written { json, .. } => json,
        other => panic!("{other:?}"),
    };
    assert!(matches!(
        core.open_review(json.as_bytes(), AT),
        af_api::contract::ReviewOpened::Opened {
            proposals: 2,
            stale: 1,
            ..
        }
    ));
    assert_eq!(states(&core), expected, "the report");

    // Restored on the case it was kept with, so the restore changes the
    // review alone and makes no proposal again.
    let envelope: serde_json::Value =
        serde_json::from_str(&copy).unwrap_or_else(|error| panic!("{error}"));
    let mut again = opened(envelope["xmi"].as_str().unwrap_or_default().as_bytes());
    assert!(matches!(
        again.restore(copy.as_bytes()),
        EditResult::Reviewed { .. }
    ));
    assert_eq!(states(&again), expected, "the copy");
}

/// #1595: an ACP's description, drawn as no node, is what a proposal that
/// sets its text changes, and what one that removes its ACP removes; the
/// outline lists it with the node its line leaves.
#[test]
fn a_proposal_changes_an_acps_description() {
    let path = format!(
        "{}/../../testdata/sacm/acps.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"));
    let mut core = opened(&bytes);
    let outline = core.outline().unwrap_or_else(|| panic!("open"));
    let described: Vec<(&str, &str, String)> = outline
        .descriptions
        .iter()
        .map(|each| {
            (
                each.id.as_str(),
                each.identifier.as_str(),
                each.from.join(" "),
            )
        })
        .collect();
    assert_eq!(described, [("ACP1", "ACP1", "G1".to_owned())]);
    assert!(outline.rows.iter().all(|row| row.id != "ACP1"));

    // One Claim on lines from two nodes is listed once, with both.
    let xmi = String::from_utf8(bytes).unwrap_or_else(|error| panic!("setup: {error}"));
    let on_e2 = r#"xmi:id="E2" source="Sn2" target="G3""#;
    assert!(xmi.contains(on_e2));
    let shared = xmi.replace(on_e2, &format!(r#"{on_e2} metaClaim="ACP1""#));
    let outline = opened(shared.as_bytes())
        .outline()
        .unwrap_or_else(|| panic!("open"));
    let from: Vec<_> = outline.descriptions.iter().map(|each| &each.from).collect();
    assert_eq!(from, [&["G1", "G3"]]);

    shown(core.start_proposal(None, None, AT));
    applied(&core.set_text("ACP1", TextField::Statement, "HAZOP report 7, revision 2."));
    let proposing = core.proposing().unwrap_or_else(|| panic!("open"));
    assert_eq!(proposing.changed, ["ACP1"]);
    assert!(proposing.added.is_empty() && proposing.removed.is_empty());

    applied(&core.remove_acp("I1", "ACP1", false, core.revision()));
    let proposing = core.proposing().unwrap_or_else(|| panic!("open"));
    let removed: Vec<_> = proposing
        .removed
        .iter()
        .map(|each| (each.id.as_str(), each.identifier.as_deref(), each.kind))
        .collect();
    assert_eq!(removed, [("ACP1", Some("ACP1"), None)]);
}

/// #1655: opened again once its accept is undone, so is the finding the
/// accept resolved; one resolved otherwise since stays resolved.
#[test]
fn issue_1655_the_finding_the_accept_resolved_is_open_again_with_it() {
    for resolved_since in [false, true] {
        let mut core = proposing();
        applied(&core.accept_proposal("P1", Some("Proposal P1 accepted"), Some("Bo"), AT));
        applied(&core.undo());
        if resolved_since {
            assert!(matches!(
                core.resolve_finding("F1", None, Some("Bo"), Some("Not so."), AT + 1.0),
                ReviewResult::Done { .. }
            ));
        }
        assert!(matches!(
            core.reopen_proposal("P1"),
            ReviewResult::Done { .. }
        ));
        let review = core.review().unwrap_or_else(|| panic!("a review"));
        assert_eq!(review.proposals[0].state, ProposalState::Current);
        assert_eq!(
            matches!(
                review.findings[0].status,
                af_api::contract::FindingStatus::Open
            ),
            !resolved_since
        );
        applied(&core.accept_proposal("P1", None, None, AT));
        assert_eq!(statement(&core, "G3").as_deref(), Some(PROPOSED));
    }
}

/// #1949: Undo of an accept opens what it accepted again, in one call, and
/// the finding with it; not once Redo has an edit made after the accept,
/// which opening them again would lose.
#[test]
fn issue_1949_undo_of_an_accept_opens_it_again() {
    let reopened = |result: &EditResult| match result {
        EditResult::Applied { reopened, .. } => reopened.clone(),
        other => panic!("{other:?}"),
    };
    let state = |core: &Core| {
        let review = core.review().unwrap_or_else(|| panic!("a review"));
        (
            matches!(review.proposals[0].status, ProposalStatus::Open),
            matches!(review.findings[0].status, FindingStatus::Open),
        )
    };
    let mut core = proposing();
    applied(&core.accept_proposal("P1", Some("Proposal P1 accepted"), Some("Bo"), AT));
    assert_eq!(state(&core), (false, false));
    // An edit since is what Undo takes back next, and what Redo makes again.
    applied(&core.set_text("G1", TextField::Statement, "Edited since."));
    assert_eq!(reopened(&core.undo_asked(None)), [""; 0]);
    assert_eq!(reopened(&core.undo_asked(None)), [""; 0]);
    assert_eq!(state(&core), (false, false));
    // Both can still be made again.
    applied(&core.redo());
    applied(&core.redo());
    // Straight after the accept.
    let mut core = proposing();
    applied(&core.accept_proposal("P1", Some("Proposal P1 accepted"), Some("Bo"), AT));
    assert_eq!(reopened(&core.undo_asked(None)), ["P1"]);
    assert_eq!(state(&core), (true, true));
}

/// #1949: Undo asked at a revision takes back what was last then, and
/// nothing once the case has moved: not the change before it when it is
/// asked twice, nor an edit made since.
#[test]
fn issue_1949_undo_takes_back_only_what_was_last_when_it_was_asked() {
    let mut core = proposing();
    core.close_proposal(AT);
    applied(&core.set_text("G1", TextField::Statement, "Edited before."));
    applied(&core.accept_proposal("P1", None, Some("Bo"), AT));
    let asked = Some(core.revision());
    applied(&core.undo_asked(asked));
    let once = core.revision();
    assert_eq!(core.undo_asked(asked), EditResult::Unchanged);
    assert_eq!(core.revision(), once);
    assert_eq!(statement(&core, "G1").as_deref(), Some("Edited before."));
    // An edit just after Undo was asked is not what it takes back.
    let asked = Some(core.revision());
    applied(&core.set_text("G1", TextField::Statement, "Edited since."));
    assert_eq!(core.undo_asked(asked), EditResult::Unchanged);
    assert_eq!(statement(&core, "G1").as_deref(), Some("Edited since."));
}

/// #1800: a person's own resolution is theirs, also when it is given the
/// time of the accept that was undone: which one resolved the finding is not
/// told by the time.
#[test]
fn issue_1800_a_persons_resolution_as_the_accept_had_it_is_given_now() {
    let mut core = proposing();
    applied(&core.accept_proposal("P1", Some("Accepted."), Some("Bo"), AT));
    applied(&core.undo());
    let before = core.review().unwrap_or_else(|| panic!("a review")).revision;
    let resolved = |core: &mut Core, at: f64| {
        assert!(matches!(
            core.resolve_finding("F1", None, Some("Bo"), Some("Accepted."), at),
            ReviewResult::Done { .. }
        ));
        let review = core.review().unwrap_or_else(|| panic!("a review"));
        let af_api::contract::FindingStatus::Resolved { at, .. } = review.findings[0].status else {
            panic!("{:?}", review.findings[0].status);
        };
        (at, review.revision)
    };
    let (at, revision) = resolved(&mut core, AT + 100.0);
    assert!((at - (AT + 100.0)).abs() < f64::EPSILON, "{at}");
    assert!(revision > before);
    // Said again, it is no change: the time it was decided stays.
    assert_eq!(resolved(&mut core, AT + 200.0), (at, revision));
}

/// #1800: at the same time too, it is the person's.
#[test]
fn issue_1800_a_persons_resolution_at_the_time_of_the_accept_stays() {
    for note in ["Not so.", "Proposal P1 accepted"] {
        let mut core = proposing();
        applied(&core.accept_proposal("P1", Some("Proposal P1 accepted"), Some("Bo"), AT));
        applied(&core.undo());
        assert!(matches!(
            core.resolve_finding("F1", None, Some("Bo"), Some(note), AT),
            ReviewResult::Done { .. }
        ));
        assert!(matches!(
            core.reopen_proposal("P1"),
            ReviewResult::Done { .. }
        ));
        let review = core.review().unwrap_or_else(|| panic!("a review"));
        assert!(
            matches!(&review.findings[0].status,
                af_api::contract::FindingStatus::Resolved { note: Some(kept), .. } if kept == note),
            "{:?}",
            review.findings[0].status
        );
    }
}
