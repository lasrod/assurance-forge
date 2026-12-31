//! Proposals (milestone 4, step 2, G1): started, recorded, closed, opened
//! from their commands, accepted as one undo step, rejected, removed and
//! made again, each refusal made to fire and made not to (PP1 to PP8); and
//! current or stale against the case as it is, undo included (PP2), also
//! after a recovery copy (PP11).

use af_gsn::ElementKind;
use af_gsn::commands::{AcpKind, Line, Target, TextField};
use af_gsn::view::view;
use af_review::{
    Case, Content, PROPOSAL_DECIDED, PROPOSAL_EMPTY, PROPOSAL_NOT_MADE, PROPOSAL_OPEN,
    PROPOSAL_STALE, PROPOSAL_UNKNOWN, PROPOSAL_WHY_AGENTS, PROPOSING, ProposalState,
    ProposalStatus, Refusal, Review, Status,
};
use af_sccg::{Catalogue, built_in};
use af_session::Session;
use sacm::model::Document;
use sacm::xmi::{self, Mode, ReadOptions};

const CASE: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="p"><name content="P"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G1">
      <name content="G1"/>
      <description xmi:id="d_G1"><content><value lang="en" content="The brake is safe."/></content></description>
    </argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G2"><name content="G2"/>
      <description xmi:id="d_G2"><content><value lang="en" content="Loss of braking is mitigated."/></content></description>
    </argumentElement>
    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="Sn1"><name content="Sn1"/>
      <description xmi:id="d_Sn1"><content><value lang="en" content="Brake test report."/></content></description>
    </argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="I1" source="G2" target="G1"><name content="I1"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="E1" source="Sn1" target="G2"><name content="E1"/></argumentElement>
  </argumentPackage>
</sacm:AssuranceCasePackage>"#;

fn parse() -> Document {
    match xmi::read(
        CASE.as_bytes(),
        &ReadOptions::default().with_mode(Mode::Strict),
    ) {
        Ok(output) => output.into_document(),
        Err(error) => panic!("setup: {error:?}"),
    }
}

fn catalogue() -> &'static Catalogue {
    built_in().unwrap_or_else(|error| panic!("{error:?}"))
}

fn first_guideline() -> Vec<String> {
    let profile = catalogue()
        .review_profiles
        .iter()
        .find(|each| each.id == "claim_review")
        .unwrap_or_else(|| panic!("claim_review"));
    profile.review_passes[0].guideline_ids[..1].to_vec()
}

fn content() -> Content {
    Content {
        guidelines: first_guideline(),
        problem: "Vague.".to_owned(),
        repair: None,
        doubt: None,
    }
}

/// Files F1 on G2 against `case`.
fn file(review: &mut Review, case: &Document) -> Result<String, Refusal> {
    let view = view(case, "en");
    let case = Case {
        document: case,
        view: &view,
        catalogue: catalogue(),
    };
    review
        .file(case, "G2", content(), Some("Ana"), 1.0)
        .map(|finding| finding.id.clone())
}

fn set_statement(session: &mut Session, element: &str, text: &str) {
    let now = view(session.document(), "en");
    if let Err(error) = session.set_text(&now, element, TextField::Statement, text, "en") {
        panic!("{error}");
    }
}

fn code<T>(result: Result<T, Refusal>) -> &'static str {
    match result {
        Ok(_) => panic!("not refused"),
        Err(refusal) => refusal.code,
    }
}

/// A proposal answering F1 that sets G2's statement to `text`, made and
/// closed on `case`: its id.
fn propose(review: &mut Review, case: &Session, text: &str) -> String {
    let id = review
        .start(case.document(), Some("F1"), Some("Ana"), 2.0)
        .map(|proposal| proposal.id.clone())
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    let mut draft = Session::unbounded(case.document().clone(), case.revision());
    set_statement(&mut draft, "G2", text);
    if let Err(refusal) = review.record(draft.steps()) {
        panic!("{refusal:?}");
    }
    assert_eq!(
        review.close(case.document(), draft.document(), 3.0),
        Ok(true)
    );
    id
}

/// A case with F1 filed on G2.
fn reviewed() -> (Session, Review) {
    let case = Session::new(parse(), 1);
    let mut review = Review::new();
    file(&mut review, case.document()).unwrap_or_else(|refusal| panic!("{refusal:?}"));
    (case, review)
}

#[test]
fn pp1_a_proposal_records_its_commands_its_finding_and_who_made_it() {
    let (case, mut review) = reviewed();
    let id = propose(
        &mut review,
        &case,
        "Loss of braking is detected within 50 ms.",
    );
    assert_eq!(id, "P1");
    let proposal = review
        .proposal(&id)
        .cloned()
        .unwrap_or_else(|| panic!("P1"));
    assert_eq!(proposal.answers, ["F1"]);
    assert_eq!(proposal.by.as_deref(), Some("Ana"));
    assert_eq!(proposal.made_at, 2.0);
    assert_eq!(proposal.edited_at, Some(3.0));
    assert_eq!(proposal.steps.len(), 1);
    assert_eq!(proposal.status, ProposalStatus::Open);
    assert_eq!(review.open_proposal(), None);
    assert_eq!(
        review.proposal_state(&proposal, case.document()),
        ProposalState::Current
    );

    // One that changes nothing is dropped at close; its id is not given again.
    let start = review.start(case.document(), None, None, 4.0).cloned();
    assert_eq!(start.map(|proposal| proposal.id), Ok("P2".to_owned()));
    assert_eq!(
        review.close(case.document(), case.document(), 3.0),
        Ok(false)
    );
    assert_eq!(review.proposals().len(), 1);
    assert_eq!(
        propose(&mut review, &case, "Another."),
        "P3",
        "ids are never reused"
    );

    // Answering a finding the review does not hold.
    assert_eq!(
        code(review.start(case.document(), Some("F9"), None, 5.0)),
        af_review::FINDING_UNKNOWN
    );
    // Closing with none open.
    assert_eq!(
        code(review.close(case.document(), case.document(), 3.0)),
        PROPOSAL_OPEN
    );
}

#[test]
fn pp8_while_a_proposal_is_open_nothing_else_in_the_review_changes() {
    let (case, mut review) = reviewed();
    let other = propose(&mut review, &case, "Other.");
    let id = review
        .start(case.document(), None, None, 2.0)
        .map(|proposal| proposal.id.clone())
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    assert_eq!(review.open_proposal(), Some(id.as_str()));
    let doc = case.document();

    assert_eq!(code(file(&mut review, doc)), PROPOSING);
    assert_eq!(code(review.resolve("F1", None, None, 3.0)), PROPOSING);
    let held = view(doc, "en");
    let at = Case {
        document: doc,
        view: &held,
        catalogue: catalogue(),
    };
    assert_eq!(code(review.edit(at, "F1", content(), 3.0)), PROPOSING);
    assert_eq!(code(review.confirm(at, "F1")), PROPOSING);
    assert_eq!(code(review.reopen_in(at, "F1")), PROPOSING);
    assert_eq!(code(review.remove_in(&held, "F1")), PROPOSING);

    assert_eq!(code(review.start(doc, None, None, 3.0)), PROPOSAL_OPEN);
    assert_eq!(code(review.open(&other, doc, 1, "en")), PROPOSAL_OPEN);
    let mut accepting = Session::new(doc.clone(), 1);
    assert_eq!(
        code(review.accept(&other, &mut accepting, "en", None, None, 3.0)),
        PROPOSAL_OPEN
    );
    assert_eq!(code(review.reject(&other, None, None, 3.0)), PROPOSAL_OPEN);
    assert_eq!(code(review.remake(&other, doc, "en", 3.0)), PROPOSAL_OPEN);
    assert_eq!(code(review.remove_proposal(&other, doc)), PROPOSAL_OPEN);

    // Closed, each is made again.
    assert_eq!(review.close(doc, doc, 3.0), Ok(false));
    assert!(file(&mut review, doc).is_ok());
    assert!(review.reject(&other, None, None, 3.0).is_ok());
}

#[test]
fn au5_an_agent_files_against_the_case_while_a_proposal_is_open() {
    let (case, mut review) = reviewed();
    let id = review
        .start(case.document(), None, None, 2.0)
        .map(|proposal| proposal.id.clone())
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    let doc = case.document();
    let held = view(doc, "en");
    let at = Case {
        document: doc,
        view: &held,
        catalogue: catalogue(),
    };
    // The user's own filing waits (PP8).
    assert_eq!(code(file(&mut review, doc)), PROPOSING);
    assert_eq!(
        code(review.mark_nothing_found(at, "G1", Some("wording"), None, 3.0)),
        PROPOSING
    );
    // An agent's is taken, against the case it reads (AU5).
    let filed = review
        .file_by(at, "G2", content(), None, Some("Claude Code"), 3.0)
        .map(|finding| finding.id.clone())
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    assert_eq!(filed, "F2");
    if let Err(refusal) =
        review.mark_nothing_found_by(at, "G1", Some("wording"), None, Some("Claude Code"), 3.0)
    {
        panic!("{refusal:?}");
    }
    let mut draft = Session::unbounded(doc.clone(), case.revision());
    set_statement(&mut draft, "G2", "Proposed while the user looks.");
    let proposed = review
        .propose(doc, &draft, &[], None, Some("Claude Code"), None, None, 3.0)
        .map(|proposal| proposal.id.clone())
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    // The open proposal is not touched, and the agent's is of the case.
    assert_eq!(review.open_proposal(), Some(id.as_str()));
    assert!(
        review
            .proposal(&id)
            .is_some_and(|proposal| proposal.steps.is_empty())
    );
    let made = review
        .proposal(&proposed)
        .unwrap_or_else(|| panic!("no {proposed}"));
    assert_eq!(review.proposal_state(made, doc), ProposalState::Current);
    // Closed unchanged, the one started is dropped and the agent's stays.
    assert_eq!(review.close(doc, doc, 4.0), Ok(false));
    assert!(review.proposal(&proposed).is_some());
}

#[test]
fn pp3_a_proposal_opens_as_its_commands_made_again_on_the_case() {
    let (mut case, mut review) = reviewed();
    let id = propose(&mut review, &case, "Detected within 50 ms.");
    assert_eq!(
        code(review.open("P9", case.document(), 1, "en")),
        PROPOSAL_UNKNOWN
    );

    let opened = review
        .open(&id, case.document(), 7, "en")
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    // Its one command made again from revision 7.
    assert_eq!(opened.revision(), 8);
    assert_eq!(
        opened.steps(),
        review
            .proposal(&id)
            .map(|p| p.steps.clone())
            .unwrap_or_default()
    );
    let statement = view(opened.document(), "en")
        .nodes
        .into_iter()
        .find(|node| node.id == "G2")
        .and_then(|node| node.statement);
    assert_eq!(statement.as_deref(), Some("Detected within 50 ms."));
    assert_eq!(review.open_proposal(), Some(id.as_str()));
    assert_eq!(
        review.close(case.document(), opened.document(), 3.0),
        Ok(true)
    );

    // The case changes: the proposal is stale, and is not opened.
    set_statement(&mut case, "G1", "The brake is safe enough.");
    assert_eq!(
        code(review.open(&id, case.document(), 9, "en")),
        PROPOSAL_STALE
    );
    // Undo makes it current again, and it opens.
    case.undo();
    assert!(review.open(&id, case.document(), 9, "en").is_ok());
}

#[test]
fn pp2_a_proposal_is_stale_while_the_case_is_not_what_it_was_made_against() {
    let (mut case, mut review) = reviewed();
    let id = propose(&mut review, &case, "Detected.");
    let state = |review: &Review, case: &Session| {
        let proposal = review
            .proposal(&id)
            .cloned()
            .unwrap_or_else(|| panic!("P1"));
        review.proposal_state(&proposal, case.document())
    };
    assert_eq!(state(&review, &case), ProposalState::Current);
    set_statement(&mut case, "G1", "Changed.");
    assert_eq!(state(&review, &case), ProposalState::Stale);
    case.undo();
    assert_eq!(state(&review, &case), ProposalState::Current);
    case.redo();
    assert_eq!(state(&review, &case), ProposalState::Stale);
}

#[test]
fn pp5_an_accept_is_one_undo_step_and_resolves_the_finding_it_answers() {
    let (mut case, mut review) = reviewed();
    let id = propose(&mut review, &case, "Detected within 50 ms.");
    let original = case.document().clone();

    // Stale, it is refused; current again, it is accepted.
    set_statement(&mut case, "G1", "Changed.");
    assert_eq!(
        code(review.accept(&id, &mut case, "en", Some("Accepted."), Some("Bo"), 4.0)),
        PROPOSAL_STALE
    );
    case.undo();
    let record = review
        .accept(
            &id,
            &mut case,
            "en",
            Some("Proposal P1 accepted"),
            Some("Bo"),
            4.0,
        )
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    assert_eq!(case.can_undo(), Some(record.revision));
    assert!(*case.document() != original);
    let proposal = review
        .proposal(&id)
        .cloned()
        .unwrap_or_else(|| panic!("P1"));
    assert_eq!(
        proposal.status,
        ProposalStatus::Accepted {
            at: 4.0,
            by: Some("Bo".to_owned()),
            revision: Some(record.revision)
        }
    );
    let resolved = review.finding("F1").map(|finding| finding.status.clone());
    assert_eq!(
        resolved,
        Some(Status::Resolved {
            at: 4.0,
            by: Some("Bo".to_owned()),
            note: Some("Proposal P1 accepted".to_owned()),
            outcome: None,
            together: None,
        })
    );

    // Undo takes back the change and leaves the review.
    let revision = review.revision();
    case.undo();
    assert!(*case.document() == original);
    assert_eq!(review.revision(), revision);
    assert!(matches!(
        review.proposal(&id).map(|p| &p.status),
        Some(ProposalStatus::Accepted { .. })
    ));
    // Accepted, it is not accepted again.
    assert_eq!(
        code(review.accept(&id, &mut case, "en", None, None, 5.0)),
        PROPOSAL_DECIDED
    );
}

#[test]
fn pp5_an_accept_without_resolving_leaves_the_finding_open() {
    let (mut case, mut review) = reviewed();
    let id = propose(&mut review, &case, "Detected.");
    assert!(review.accept(&id, &mut case, "en", None, None, 4.0).is_ok());
    assert_eq!(
        review.finding("F1").map(|finding| finding.status.clone()),
        Some(Status::Open)
    );
}

#[test]
fn pp5_a_proposal_that_changes_nothing_now_is_not_accepted() {
    let (mut case, mut review) = reviewed();
    let id = propose(&mut review, &case, "Detected.");
    // The case makes the same change itself: stale, and made again it
    // changes nothing.
    set_statement(&mut case, "G2", "Detected.");
    assert!(review.remake(&id, case.document(), "en", 5.0).is_ok());
    assert_eq!(
        code(review.accept(&id, &mut case, "en", None, None, 6.0)),
        PROPOSAL_EMPTY
    );
    // Made to pass: a proposal that does change it.
    let other = propose(&mut review, &case, "Detected sooner.");
    assert!(
        review
            .accept(&other, &mut case, "en", None, None, 6.0)
            .is_ok()
    );
}

#[test]
fn pp6_rejected_with_a_note_and_removed_but_an_accepted_one_is_kept() {
    let (mut case, mut review) = reviewed();
    let rejected = propose(&mut review, &case, "Detected.");
    let proposal = review
        .reject(&rejected, Some("Bo"), Some("Out of scope."), 4.0)
        .cloned();
    assert_eq!(
        proposal.map(|p| p.status),
        Ok(ProposalStatus::Rejected {
            at: 4.0,
            by: Some("Bo".to_owned()),
            note: Some("Out of scope.".to_owned())
        })
    );
    let doc = case.document().clone();
    assert_eq!(
        code(review.reject(&rejected, None, None, 5.0)),
        PROPOSAL_DECIDED
    );
    assert_eq!(
        code(review.open(&rejected, &doc, 1, "en")),
        PROPOSAL_DECIDED
    );
    assert_eq!(
        code(review.remake(&rejected, &doc, "en", 5.0)),
        PROPOSAL_DECIDED
    );
    assert!(review.remove_proposal(&rejected, &doc).is_ok());
    assert_eq!(
        code(review.remove_proposal(&rejected, &doc)),
        PROPOSAL_UNKNOWN
    );

    let accepted = propose(&mut review, &case, "Detected sooner.");
    assert!(
        review
            .accept(&accepted, &mut case, "en", None, None, 6.0)
            .is_ok()
    );
    assert_eq!(
        code(review.remove_proposal(&accepted, case.document())),
        PROPOSAL_DECIDED
    );
    assert_eq!(
        code(review.reject(&accepted, None, None, 6.0)),
        PROPOSAL_DECIDED
    );

    // The open proposal removed: closed, and nothing is open.
    let open = review
        .start(case.document(), None, None, 7.0)
        .map(|proposal| proposal.id.clone())
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    assert!(review.remove_proposal(&open, case.document()).is_ok());
    assert_eq!(review.open_proposal(), None);
}

#[test]
fn pp7_made_again_on_the_case_as_it_is_or_refused_naming_the_command() {
    let (mut case, mut review) = reviewed();
    // P1 sets G2's statement; P2 removes Sn1.
    let kept = propose(&mut review, &case, "Detected.");
    let removing = review
        .start(case.document(), None, None, 2.0)
        .map(|proposal| proposal.id.clone())
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    let mut draft = Session::unbounded(case.document().clone(), case.revision());
    let now = view(draft.document(), "en");
    if let Err(error) = draft.remove(&now, "Sn1") {
        panic!("{error}");
    }
    assert!(review.record(draft.steps()).is_ok());
    assert_eq!(
        review.close(case.document(), draft.document(), 3.0),
        Ok(true)
    );

    // Current, made again it is left as it is.
    let revision = review.revision();
    assert!(review.remake(&kept, case.document(), "en", 4.0).is_ok());
    assert_eq!(review.revision(), revision);

    // The case removes Sn1 itself: both are stale.
    let now = view(case.document(), "en");
    if let Err(error) = case.remove(&now, "Sn1") {
        panic!("{error}");
    }
    // P2's command no longer applies: refused, naming it, and unchanged.
    let refusal = review.remake(&removing, case.document(), "en", 5.0).err();
    let arguments = refusal.as_ref().map(|refusal| refusal.arguments.clone());
    assert_eq!(refusal.map(|refusal| refusal.code), Some(PROPOSAL_NOT_MADE));
    let arguments = arguments.unwrap_or_default();
    assert_eq!(arguments[..2], [removing.clone(), "1".to_owned()]);
    assert!(
        arguments.len() == 3,
        "with the command's own code: {arguments:?}"
    );
    let stale = review
        .proposal(&removing)
        .cloned()
        .unwrap_or_else(|| panic!("P2"));
    assert_eq!(
        review.proposal_state(&stale, case.document()),
        ProposalState::Stale
    );

    // P1's still applies: made again, it is current against the case now.
    let made = review.remake(&kept, case.document(), "en", 5.0).cloned();
    assert_eq!(made.as_ref().map(|p| p.edited_at), Ok(Some(5.0)));
    let made = made.unwrap_or_else(|refusal| panic!("{refusal:?}"));
    assert_eq!(
        review.proposal_state(&made, case.document()),
        ProposalState::Current
    );
    assert!(
        review
            .accept(&kept, &mut case, "en", None, None, 6.0)
            .is_ok()
    );
}

#[test]
fn pp11_a_copy_keeps_which_proposals_were_current_and_ids_go_on() {
    let (mut case, mut review) = reviewed();
    let before = case.document().clone();
    let stale = propose(&mut review, &case, "Detected.");
    set_statement(&mut case, "G1", "Changed.");
    let current = propose(&mut review, &case, "Detected sooner.");

    let json = serde_json::to_string(&review.kept(case.document(), 9.0))
        .unwrap_or_else(|error| panic!("{error}"));
    let read: Review = serde_json::from_str(&json).unwrap_or_else(|error| panic!("{error}"));
    let mut restored = Review::new();
    restored.restore(read, case.document());
    let state = |review: &Review, id: &str, document: &Document| {
        let proposal = review
            .proposal(id)
            .cloned()
            .unwrap_or_else(|| panic!("{id}"));
        review.proposal_state(&proposal, document)
    };
    assert_eq!(
        state(&restored, &current, case.document()),
        ProposalState::Current
    );
    assert_eq!(
        state(&restored, &stale, case.document()),
        ProposalState::Stale
    );
    // Stale when copied, it stays stale even against the case it was made on.
    assert_eq!(state(&restored, &stale, &before), ProposalState::Stale);
    assert_eq!(restored.open_proposal(), None);
    let next = restored
        .start(case.document(), None, None, 9.0)
        .map(|proposal| proposal.id.clone());
    assert_eq!(next, Ok("P3".to_owned()));
}

#[test]
fn pp8_a_proposal_kept_before_is_kept_at_close_whatever_it_changes_now() {
    let (case, mut review) = reviewed();
    let id = propose(&mut review, &case, "Detected.");
    let revision = review.revision();
    let opened = review
        .open(&id, case.document(), 1, "en")
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    assert!(
        review.revision() > revision,
        "opening changes what may be offered"
    );
    // Every change undone: it changes nothing, and is kept.
    drop(opened);
    assert!(review.record(Vec::new()).is_ok());
    assert_eq!(
        review.close(case.document(), case.document(), 3.0),
        Ok(true)
    );
    let kept = review
        .proposal(&id)
        .cloned()
        .unwrap_or_else(|| panic!("P1"));
    assert!(kept.steps.is_empty());
    assert_eq!(kept.answers, ["F1"]);
}

#[test]
fn pp1_a_proposal_does_not_hold_undo_redo_restore_or_accept() {
    let (case, mut review) = reviewed();
    let id = review
        .start(case.document(), None, None, 2.0)
        .map(|proposal| proposal.id.clone())
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    let mut draft = Session::unbounded(case.document().clone(), case.revision());
    set_statement(&mut draft, "G2", "Detected.");
    let mut steps = draft.steps();
    steps.push(af_session::Step {
        command: af_session::Command::Restore,
        created: Vec::new(),
    });
    let refusal = review.record(steps.clone()).err();
    assert_eq!(
        refusal.map(|refusal| (refusal.code, refusal.arguments)),
        Some((PROPOSAL_NOT_MADE, vec![id, "2".to_owned()]))
    );
    steps.pop();
    assert!(review.record(steps).is_ok());
}

#[test]
fn pp5_an_accept_leaves_a_finding_resolved_already_as_it_was() {
    let (mut case, mut review) = reviewed();
    let id = propose(&mut review, &case, "Detected.");
    assert!(
        review
            .resolve("F1", Some("Ana"), Some("Fixed in rev B."), 3.0)
            .is_ok()
    );
    let was = review.finding("F1").map(|finding| finding.status.clone());
    assert!(
        review
            .accept(
                &id,
                &mut case,
                "en",
                Some("Proposal P1 accepted"),
                Some("Bo"),
                4.0
            )
            .is_ok()
    );
    assert_eq!(
        review.finding("F1").map(|finding| finding.status.clone()),
        was
    );
}

#[test]
fn a_review_without_proposals_is_written_as_step_1_wrote_it() {
    let (_, review) = reviewed();
    let json = serde_json::to_string(&review).unwrap_or_else(|error| panic!("{error}"));
    assert!(!json.contains("proposals"), "{json}");
    assert!(!json.contains("lastProposal"), "{json}");
}

#[test]
fn au8_a_proposal_carries_why_its_maker_gave() {
    let (case, mut review) = reviewed();
    let doc = case.document();
    // An agent gives it with the proposal, and an empty one is none.
    let mut draft = Session::unbounded(doc.clone(), case.revision());
    set_statement(&mut draft, "G2", "Loss of braking is detected.");
    let agents = review
        .propose(
            doc,
            &draft,
            &[],
            None,
            Some("Claude Code"),
            None,
            Some("The hazard log names detection."),
            3.0,
        )
        .map(|proposal| proposal.id.clone())
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    assert_eq!(
        review.proposal(&agents).and_then(|p| p.why.as_deref()),
        Some("The hazard log names detection.")
    );
    let blank = review
        .propose(
            doc,
            &draft,
            &[],
            None,
            Some("Claude Code"),
            None,
            Some("  "),
            3.0,
        )
        .map(|proposal| proposal.id.clone())
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    assert_eq!(review.proposal(&blank).and_then(|p| p.why.clone()), None);
    // An agent's is not changed in the interface.
    assert_eq!(
        code(review.set_why(&agents, Some("Mine now."))),
        PROPOSAL_WHY_AGENTS
    );
    // A person gives theirs in the interface, and empties it.
    let mine = propose(&mut review, &case, "Loss of braking is contained.");
    let before = review.revision();
    if let Err(refusal) = review.set_why(&mine, Some("F1 asks which hazard.")) {
        panic!("{refusal:?}");
    }
    assert!(review.revision() > before);
    assert_eq!(
        review.proposal(&mine).and_then(|p| p.why.as_deref()),
        Some("F1 asks which hazard.")
    );
    // While another is open, it waits (PP8). The open one holds no command
    // yet: closed so it is dropped, so it is given no why to lose with it.
    let open = review
        .start(doc, None, None, 4.0)
        .map(|proposal| proposal.id.clone())
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    assert_eq!(code(review.set_why(&mine, None)), PROPOSAL_OPEN);
    assert_eq!(
        code(review.set_why(&open, Some("Started here."))),
        PROPOSAL_EMPTY
    );
    let mut draft = Session::unbounded(doc.clone(), case.revision());
    set_statement(&mut draft, "G1", "Started here.");
    if let Err(refusal) = review.record(draft.steps()) {
        panic!("{refusal:?}");
    }
    if let Err(refusal) = review.set_why(&open, Some("Started here.")) {
        panic!("{refusal:?}");
    }
    assert_eq!(review.close(doc, draft.document(), 5.0), Ok(true));
    assert_eq!(
        review.proposal(&open).and_then(|p| p.why.as_deref()),
        Some("Started here.")
    );
    if let Err(refusal) = review.set_why(&mine, Some(" ")) {
        panic!("{refusal:?}");
    }
    assert_eq!(review.proposal(&mine).and_then(|p| p.why.clone()), None);
    // A decided one keeps the why it had.
    if let Err(refusal) = review.reject(&mine, None, Some("Not this."), 6.0) {
        panic!("{refusal:?}");
    }
    assert_eq!(code(review.set_why(&mine, Some("Late."))), PROPOSAL_DECIDED);
    assert_eq!(code(review.set_why("P99", None)), PROPOSAL_UNKNOWN);
}

/// SF4: a proposal that cites an element of a linked file, `file#id`, is
/// made again from its record (rebased, or read from a report) without the
/// file read: by that `href` again, into a file the case cites; one into a
/// file it does not cite is refused.
#[test]
fn sf4_a_recorded_citation_of_a_linked_file_is_made_again_by_href() {
    let path = format!(
        "{}/../../testdata/sacm/linked-case.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"));
    let case = xmi::read(&bytes, &ReadOptions::default().with_mode(Mode::Strict))
        .unwrap_or_else(|error| panic!("setup: {error:?}"))
        .into_document();
    let step = |cites: &str| af_session::Step {
        command: af_session::Command::AddAway {
            parent: "G1".to_owned(),
            kind: af_gsn::ElementKind::Goal,
            cites: cites.to_owned(),
            as_context: false,
            module: None,
        },
        created: Vec::new(),
    };
    let (made, _) = Review::made(&case, &[step("linked-steering.sacm.xmi#SG2")], "en")
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    let written = xmi::write(made.document(), &xmi::WriteOptions::default())
        .unwrap_or_else(|error| panic!("{error:?}"));
    assert!(
        written.contains("href=\"linked-steering.sacm.xmi#SG2\""),
        "cited by href again"
    );
    let refusal = Review::made(&case, &[step("elsewhere.sacm.xmi#SG2")], "en").err();
    assert_eq!(
        refusal.map(|refusal| (refusal.code, refusal.arguments)),
        Some((
            af_review::COMMAND_REFUSED,
            vec!["1".to_owned(), "AF-EDIT-065".to_owned()]
        ))
    );
}

/// SF6: made again, a proposal takes the linked files as they are read now,
/// and those built on it, made again with it, keep the ones they were made
/// with: no one has looked at them against the file changed. P1, P2 built
/// on it and P3 on P2: P2 made again makes P3 again on what it leaves.
#[test]
fn sf6_made_again_those_built_on_it_keep_their_linked_files() {
    use af_review::LinkedDigest;
    let case = parse();
    let read = |digest: &str| {
        vec![LinkedDigest {
            document: "steering.sacm".to_owned(),
            digest: digest.to_owned(),
        }]
    };
    let mut review = Review::new();
    review.set_linked(read("sha256:aa"));
    let mut on = Session::unbounded(case.clone(), 0);
    for (index, (element, text)) in [
        ("G1", "The brake is safe enough."),
        ("G2", "Loss of braking is detected."),
        ("Sn1", "Brake test report, issue 2."),
    ]
    .into_iter()
    .enumerate()
    {
        let mut made = Session::unbounded(on.document().clone(), 0);
        set_statement(&mut made, element, text);
        let after = (index > 0).then(|| format!("P{index}"));
        review
            .propose(&case, &made, &[], None, None, after.as_deref(), None, 1.0)
            .unwrap_or_else(|refusal| panic!("{refusal:?}"));
        on = made;
    }
    let state = |review: &Review, id: &str| {
        let proposal = review.proposal(id).unwrap_or_else(|| panic!("{id}"));
        (
            review.proposal_state(proposal, &case),
            review
                .stale_reason(proposal, &case)
                .map(|held| (held.code, held.arguments)),
        )
    };
    let linked_stale = |id: &str| {
        (
            ProposalState::Stale,
            Some((
                "AF-REVIEW-044".to_owned(),
                vec![id.to_owned(), "steering.sacm".to_owned()],
            )),
        )
    };
    assert_eq!(state(&review, "P3").0, ProposalState::Current);

    review.set_linked(read("sha256:bb"));
    assert_eq!(state(&review, "P1"), linked_stale("P1"));
    for id in ["P1", "P2"] {
        review
            .remake(id, &case, "en", 3.0)
            .unwrap_or_else(|refusal| panic!("{id}: {refusal:?}"));
        assert_eq!(state(&review, id), (ProposalState::Current, None), "{id}");
    }
    assert_eq!(state(&review, "P3"), linked_stale("P3"));
}

/// #988: a proposal removed with others built on it (AU4). Those built
/// directly on it are built on none, held stale naming it, and made again on
/// the case; one built on them keeps what it is built on. The report and the
/// recovery copy read back, which they did not while one named the removed
/// proposal.
#[test]
fn au4_removed_those_built_on_it_are_built_on_none_and_the_review_reads_back() {
    use af_review::report;
    let case = parse();
    let mut review = Review::new();
    let mut on = Session::unbounded(case.clone(), 0);
    for (index, (element, text)) in [
        ("G1", "The brake is safe enough."),
        ("G2", "Loss of braking is detected."),
        ("Sn1", "Brake test report, issue 2."),
    ]
    .into_iter()
    .enumerate()
    {
        let mut made = Session::unbounded(on.document().clone(), 0);
        set_statement(&mut made, element, text);
        let after = (index > 0).then(|| format!("P{index}"));
        review
            .propose(&case, &made, &[], None, None, after.as_deref(), None, 1.0)
            .unwrap_or_else(|refusal| panic!("{refusal:?}"));
        on = made;
    }
    let state = |review: &Review, id: &str| {
        let proposal = review.proposal(id).unwrap_or_else(|| panic!("{id}"));
        (
            proposal.after.clone(),
            review.proposal_state(proposal, &case),
            review
                .stale_reason(proposal, &case)
                .map(|held| (held.code, held.arguments)),
        )
    };
    let held = |id: &str, on: &str| {
        Some((
            "AF-REVIEW-033".to_owned(),
            vec![id.to_owned(), on.to_owned()],
        ))
    };
    review
        .remove_proposal("P1", &case)
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    assert_eq!(
        state(&review, "P2"),
        (None, ProposalState::Stale, held("P2", "P1"))
    );
    assert_eq!(
        state(&review, "P3"),
        (
            Some("P2".to_owned()),
            ProposalState::Stale,
            held("P3", "P2")
        )
    );
    assert!(review.after_in_order());

    // The report and the recovery copy read back: the copy keeps why, the
    // report what each is built on and that it is stale.
    let view = view(&case, "en");
    let at = Case {
        document: &case,
        view: &view,
        catalogue: catalogue(),
    };
    let bytes = report::write(&review, &case, "brake.sacm.xmi", "1", 10.0);
    let read = report::read(&bytes, at).unwrap_or_else(|refusal| panic!("{refusal:?}"));
    let mut reopened = Review::new();
    reopened.restore(read, &case);
    let mut restored = Review::new();
    restored.restore(review.kept(&case, 10.0), &case);
    for id in ["P2", "P3"] {
        assert_eq!(state(&restored, id), state(&review, id), "{id}");
        let (after, stale, _) = state(&review, id);
        assert_eq!(state(&reopened, id).0, after, "{id}");
        assert_eq!(state(&reopened, id).1, stale, "{id}");
    }

    // Made again, P2 runs on the case, and P3 is made again on it.
    review
        .remake("P2", &case, "en", 3.0)
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    assert_eq!(state(&review, "P2"), (None, ProposalState::Current, None));
    assert_eq!(
        state(&review, "P3"),
        (Some("P2".to_owned()), ProposalState::Current, None)
    );
}

/// P1 adds a Goal under G2, and P2, built on it, words that Goal: the case,
/// the review and the Goal's id.
fn chain() -> (Session, Review, String) {
    let case = Session::new(parse(), 1);
    let mut review = Review::new();
    let mut made = Session::unbounded(case.document().clone(), 0);
    let goal = added(&mut made, "G2");
    let mut after = Session::unbounded(made.document().clone(), 0);
    set_statement(&mut after, &goal, "Loss of pressure is detected.");
    for (made, on) in [(&made, None), (&after, Some("P1"))] {
        review
            .propose(case.document(), made, &[], None, None, on, None, 1.0)
            .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    }
    (case, review, goal)
}

fn added(session: &mut Session, parent: &str) -> String {
    let now = view(session.document(), "en");
    session
        .add(&now, Target::Node(parent), ElementKind::Goal)
        .map(|(added, _)| added.element)
        .unwrap_or_else(|error| panic!("{error}"))
}

/// #1536: what an undecided proposal makes is not named, so that made again
/// it gets the same ids, also when another that made the same is rejected;
/// what one decided made is.
#[test]
fn what_a_proposal_makes_is_named_once_no_undecided_one_makes_it() {
    let (case, mut review, goal) = chain();
    assert_eq!(review.ids_named(), ["G2".to_owned()].into());
    let mut made = Session::unbounded(case.document().clone(), 0);
    assert_eq!(added(&mut made, "G1"), goal, "setup: the same id");
    let other = review
        .propose(case.document(), &made, &[], None, None, None, None, 1.0)
        .map(|proposal| proposal.id.clone())
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    for (id, named) in [(other.as_str(), false), ("P1", true)] {
        review
            .reject(id, None, None, 2.0)
            .unwrap_or_else(|refusal| panic!("{refusal:?}"));
        assert_eq!(review.ids_named().contains(&goal), named, "{id} rejected");
    }
}

/// #988: a proposal removed while the rebase is half done (RS6). One built
/// on it, made again on what it left and waiting to be taken in, stays
/// stale: taken in, it would be current on the case, built on none, though
/// it was made on the removed one.
#[test]
fn au4_removed_mid_rebase_those_built_on_it_stay_stale() {
    let case = parse();
    let mut review = Review::new();
    let mut on = Session::unbounded(case.clone(), 0);
    for (index, (element, text)) in [
        ("G1", "The brake is safe enough."),
        ("G2", "Loss of braking is detected."),
        ("G1", "The brake is safe enough in rain."),
    ]
    .into_iter()
    .enumerate()
    {
        let mut made = Session::unbounded(on.document().clone(), 0);
        set_statement(&mut made, element, text);
        let after = (index > 0).then(|| format!("P{index}"));
        review
            .propose(&case, &made, &[], None, None, after.as_deref(), None, 1.0)
            .unwrap_or_else(|refusal| panic!("{refusal:?}"));
        on = made;
    }
    // The case changes where none of them does: each waits to be made
    // again, P1 and P2 made, P3 not yet, so none is taken in.
    let mut changed = Session::unbounded(case.clone(), 0);
    set_statement(&mut changed, "Sn1", "Brake test report, issue 2.");
    let changed = changed.document().clone();
    review.case_changed(None);
    for _ in 0..4 {
        review.rebase_next(&changed, "en");
    }
    assert!(review.waits("P2") && review.waits("P3"), "setup");
    review
        .remove_proposal("P1", &case)
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    review.settle_all(&changed, "en");
    for (id, on) in [("P2", "P1"), ("P3", "P2")] {
        let proposal = review.proposal(id).unwrap_or_else(|| panic!("{id}"));
        assert_eq!(
            review.proposal_state(proposal, &changed),
            ProposalState::Stale,
            "{id}"
        );
        assert_eq!(
            review
                .stale_reason(proposal, &changed)
                .map(|held| (held.code, held.arguments)),
            Some((
                "AF-REVIEW-033".to_owned(),
                vec![id.to_owned(), on.to_owned()]
            )),
            "{id}"
        );
    }
}

#[test]
fn a_term_is_proposed_by_its_text_alone_or_with_empty_fields() {
    // A full name, a definition and its language may be left out, or given
    // as nothing (#1586).
    let read = |extra: serde_json::Value| {
        let mut command = serde_json::json!({
            "command": "addTerm", "package": null, "newPackageName": "Glossary",
            "text": "SOTIF", "created": ["T1"],
        });
        for (key, value) in extra.as_object().unwrap() {
            command[key] = value.clone();
        }
        let step =
            af_review::report::read_step(command.as_object().unwrap().clone()).expect("it is read");
        serde_json::to_value(&step.command).unwrap()
    };
    let alone = read(serde_json::json!({}));
    assert_eq!(alone["name"], "");
    assert!(alone.get("definition").is_none(), "{alone}");
    assert_eq!(
        read(serde_json::json!({ "name": "", "definition": "", "language": null })),
        alone
    );
    let given = read(serde_json::json!({ "definition": "Safety of it.", "language": "en" }));
    assert_eq!(given["definition"], "Safety of it.");
    assert_eq!(given["language"], "en");
}

#[test]
fn two_proposals_that_name_a_confidence_module_after_the_next_number_are_both_accepted() {
    // Each was made on the case with no ACP, so each has the name of the
    // first; the second, accepted, is named after its own number (#1771).
    let (mut case, mut review) = reviewed();
    let mut made = Vec::new();
    for (relationship, from, to) in [("I1", "G1", "G2"), ("E1", "G2", "Sn1")] {
        let id = review
            .start(case.document(), None, None, 2.0)
            .map(|proposal| proposal.id.clone())
            .unwrap_or_else(|refusal| panic!("{refusal:?}"));
        let mut draft = Session::unbounded(case.document().clone(), case.revision());
        let shown = view(draft.document(), "en");
        let line = Line {
            relationship,
            from,
            to,
        };
        draft
            .add_acp(&shown, line, AcpKind::Argument, "Confidence ACP1")
            .unwrap_or_else(|error| panic!("{id}: {error}"));
        if let Err(refusal) = review.record(draft.steps()) {
            panic!("{refusal:?}");
        }
        assert_eq!(
            review.close(case.document(), draft.document(), 3.0),
            Ok(true)
        );
        made.push(id);
    }
    for (id, at) in made.iter().zip([4.0, 5.0]) {
        // Made again on the case as it is, as it is after each change.
        if let Err(refusal) = review.remake(id, case.document(), "en", at) {
            panic!("{id}: {refusal:?}");
        }
        if let Err(refusal) = review.accept(id, &mut case, "en", None, None, at) {
            panic!("{id}: {refusal:?}");
        }
    }
    let names: Vec<String> = case
        .document()
        .roots()
        .flat_map(|root| root.children())
        .filter_map(|package| Some(package.name()?.content()?.to_owned()))
        .collect();
    assert_eq!(names, ["P", "Confidence ACP1", "Confidence ACP2"]);
}

/// #1853, PK7: a finding its proposal's accept resolved is open again with
/// the proposal, in the pass that carries its guideline now.
#[test]
fn issue_1853_a_proposal_opened_again_takes_the_mark_of_the_pass_its_finding_is_in_now() {
    let (mut case, review) = reviewed();
    let now = review
        .finding("F1")
        .and_then(|finding| finding.pass.clone())
        .unwrap_or_else(|| panic!("a pass"));
    let json = serde_json::to_string(&review).unwrap_or_else(|error| panic!("{error}"));
    let moved = json.replace(&format!("\"pass\":\"{now}\""), "\"pass\":\"elsewhere\"");
    assert_ne!(moved, json, "setup");
    let mut review = Review::new();
    review.restore(
        serde_json::from_str(&moved).unwrap_or_else(|error| panic!("{error}")),
        case.document(),
    );
    let id = propose(&mut review, &case, "Detected within 50 ms.");
    review
        .accept(&id, &mut case, "en", Some("Accepted."), None, 4.0)
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    case.undo();
    let shown = view(case.document(), "en");
    let at = Case {
        document: case.document(),
        view: &shown,
        catalogue: catalogue(),
    };
    review
        .mark_nothing_found(at, "G2", Some(&now), None, 5.0)
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    review
        .reopen_proposal(&id, at, "en", &|_| true)
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    assert_eq!(
        review.finding("F1").map(|finding| finding.status.clone()),
        Some(Status::Open)
    );
    assert!(review.marks().is_empty());
}

/// A case with F1 to F4 filed on G2, and P1, an agent's, answering F1, F2
/// and F3, that rewords it.
fn answering_several() -> (Session, Review, String) {
    let (case, mut review) = reviewed();
    for _ in 0..3 {
        file(&mut review, case.document()).unwrap_or_else(|refusal| panic!("{refusal:?}"));
    }
    let mut draft = Session::unbounded(case.document().clone(), case.revision());
    set_statement(&mut draft, "G2", "Detected.");
    let several = ["F1", "F2", "F1", "F3"].map(str::to_owned);
    let id = review
        .propose(
            case.document(),
            &draft,
            &several,
            None,
            Some("Agent"),
            None,
            None,
            2.0,
        )
        .map(|proposal| proposal.id.clone())
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    (case, review, id)
}

/// Those of `review` that are open.
fn open_findings(review: &Review) -> Vec<&str> {
    review
        .findings()
        .iter()
        .filter(|finding| finding.status == Status::Open)
        .map(|finding| finding.id.as_str())
        .collect()
}

#[test]
fn issue_1929_an_accept_resolves_each_finding_answered_but_those_left_open() {
    let (mut case, mut review, id) = answering_several();
    // Each once, in the order given.
    let proposal = review.proposal(&id).unwrap_or_else(|| panic!("{id}"));
    assert_eq!(proposal.answers, ["F1", "F2", "F3"]);
    // One the review has not is refused by its name, with nothing filed.
    let unknown = ["F1", "F9"].map(str::to_owned);
    let refused = review
        .propose_pattern("<a/>", &unknown, None, None, None, 2.0)
        .err();
    assert_eq!(
        refused.map(|refusal| (refusal.code, refusal.arguments)),
        Some((af_review::FINDING_UNKNOWN, vec!["F9".to_owned()]))
    );
    assert_eq!(review.proposals().len(), 1);

    // F3 the user resolved themselves, before.
    review
        .resolve("F3", Some("Bo"), Some("Checked by hand."), 3.0)
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    let own = review.finding("F3").cloned();
    // An agent said that F1 no longer applies.
    let shown = view(case.document(), "en");
    let at = Case {
        document: case.document(),
        view: &shown,
        catalogue: catalogue(),
    };
    let pass = review
        .finding("F1")
        .and_then(|finding| finding.pass.clone());
    review
        .no_longer_applies_by(
            at,
            "F1",
            "G2",
            pass.as_deref(),
            "G2 is reworded.",
            None,
            Some("Agent"),
            3.0,
        )
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    let said = review.finding("F1").cloned();

    let note = Some("Proposal P1 accepted".to_owned());
    review
        .accept_chain(
            std::slice::from_ref(&id),
            &mut case,
            "en",
            std::slice::from_ref(&note),
            &["F2".to_owned()],
            Some("Ana"),
            4.0,
        )
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    // F4, which it does not answer, is untouched.
    assert_eq!(open_findings(&review), ["F2", "F4"]);
    assert_eq!(
        review.finding("F1").map(|finding| &finding.status),
        Some(&Status::Resolved {
            at: 4.0,
            by: Some("Ana".to_owned()),
            note: note.clone(),
            outcome: None,
            together: None,
        })
    );
    assert_eq!(review.finding("F3"), own.as_ref());

    // The accept taken back puts back what it resolved, with the agent's
    // word, and leaves what the user resolved.
    case.undo();
    let shown = view(case.document(), "en");
    let at = Case {
        document: case.document(),
        view: &shown,
        catalogue: catalogue(),
    };
    review
        .reopen_proposal(&id, at, "en", &|_| true)
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    assert_eq!(open_findings(&review), ["F1", "F2", "F4"]);
    assert_eq!(review.finding("F1"), said.as_ref());
    assert_eq!(review.finding("F3"), own.as_ref());
}

/// Taken back, an accept's finding said again to no longer apply, or edited,
/// since the accept keeps that, and is open.
#[test]
fn issue_1949_a_finding_changed_since_the_accept_keeps_the_change() {
    let (mut case, mut review, id) = answering_several();
    let note = [Some("Accepted.".to_owned())];
    let all = std::slice::from_ref(&id);
    review
        .accept_chain(all, &mut case, "en", &note, &[], None, 4.0)
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    case.undo();
    let shown = view(case.document(), "en");
    let at = Case {
        document: case.document(),
        view: &shown,
        catalogue: catalogue(),
    };
    let reworded = Content {
        problem: "Vague still.".to_owned(),
        ..content()
    };
    review
        .edit(at, "F1", reworded, 5.0)
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    review
        .reopen_proposal(&id, at, "en", &|_| true)
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    let first = review.finding("F1").unwrap_or_else(|| panic!("F1"));
    assert_eq!(first.problem, "Vague still.");
    assert_eq!(first.status, Status::Open);
}

#[test]
fn issue_1929_a_pattern_accepted_leaves_open_what_the_user_does() {
    let (case, mut review, _) = answering_several();
    let answers = ["F3", "F4"].map(str::to_owned);
    let id = review
        .propose_pattern("<a/>", &answers, None, None, None, 2.0)
        .map(|proposal| proposal.id.clone())
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    review
        .accept_pattern(
            &id,
            case.document(),
            "en",
            Some("Accepted."),
            &["F3".to_owned()],
            None,
            3.0,
        )
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    assert_eq!(open_findings(&review), ["F1", "F2", "F3"]);
    // It changed nothing in the case, so it can be opened again (#1949),
    // and what it resolved with it.
    let shown = view(case.document(), "en");
    let at = Case {
        document: case.document(),
        view: &shown,
        catalogue: catalogue(),
    };
    review
        .reopen_proposal(&id, at, "en", &|_| false)
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    assert_eq!(open_findings(&review), ["F1", "F2", "F3", "F4"]);
    assert_eq!(
        review.proposal(&id).map(|proposal| &proposal.status),
        Some(&ProposalStatus::Open)
    );
}

/// A pattern resolves what a proposal of commands does (#1929): a challenge
/// recorded whose counter goal is gone from the case is open again, and one
/// whose counter goal is there is not.
#[test]
fn issue_1929_a_pattern_resolves_a_challenge_whose_counter_goal_is_gone() {
    let (case, mut review, _) = answering_several();
    let shown = view(case.document(), "en");
    let at = Case {
        document: case.document(),
        view: &shown,
        catalogue: catalogue(),
    };
    for _ in 0..2 {
        review
            .file(
                at,
                "G2",
                Content {
                    guidelines: vec!["SU.1".to_owned()],
                    doubt: Some(af_review::Doubt::Rebutting),
                    ..content()
                },
                None,
                1.0,
            )
            .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    }
    for (id, counter_goal) in [("F5", "gone"), ("F6", "G1")] {
        review
            .recorded(&shown, id, counter_goal, None, None, 1.5)
            .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    }
    let recorded = review.finding("F6").cloned();
    let gone = review.finding("F5").cloned();
    let answers = ["F5", "F6"].map(str::to_owned);
    let id = review
        .propose_pattern("<a/>", &answers, None, None, None, 2.0)
        .map(|proposal| proposal.id.clone())
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    let note = Some("Accepted.");
    review
        .accept_pattern(&id, case.document(), "en", note, &[], None, 3.0)
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    assert_eq!(
        review.finding("F5").map(|finding| &finding.status),
        Some(&Status::Resolved {
            at: 3.0,
            by: None,
            note: note.map(str::to_owned),
            outcome: Some(af_review::Outcome::FIXED),
            together: None,
        })
    );
    assert_eq!(review.finding("F6"), recorded.as_ref());
    // Taken back, it is as it was: recorded, not only open.
    review
        .reopen_proposal(&id, at, "en", &|_| false)
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    assert_eq!(review.finding("F5"), gone.as_ref());
}

#[test]
fn issue_1929_a_copy_of_a_proposal_that_answers_one_reads_as_it_did() {
    let (_, review, id) = answering_several();
    let proposal = review.proposal(&id).unwrap_or_else(|| panic!("{id}"));
    let mut kept = serde_json::to_value(proposal).unwrap_or_default();
    let read = |kept: &serde_json::Value| {
        serde_json::from_value::<af_review::Proposal>(kept.clone())
            .map(|proposal| proposal.answers)
            .unwrap_or_else(|error| panic!("{error}"))
    };
    assert_eq!(read(&kept), ["F1", "F2", "F3"]);
    kept["answers"] = "F2".into();
    assert_eq!(read(&kept), ["F2"]);
    kept["answers"] = serde_json::Value::Null;
    assert!(read(&kept).is_empty());
}
