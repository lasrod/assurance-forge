//! Challenges in the core (the challenge round, G1;
//! `docs/roadmap/challenge-round.md`): a challenge request (CR3), a
//! challenge filed with its kind of doubt (CR4), a node marked as challenged
//! with nothing found (CR6), a challenge refuted with its reason and
//! recorded in the case as a counter goal, one change Undo takes back, open
//! again while it is undone (CR7), its counter goal's id given to no new
//! node, also once saved and opened again with its report (#1094), and
//! recorded no longer while another node has that id (#1092); the recovery
//! copy's version 13, and a copy and a report of the build before them
//! still read.

use af_api::contract::{
    ChallengeEnding, ChallengeOutcome, Doubt, EditResult, ElementKind, FindingState, FindingStatus,
    OpenResult, PatternBall, PatternUseAsk, PatternValue, RecordResult, RequestKind, ReviewFinding,
    ReviewOpened, ReviewResult, ReviewScope, ReviewWrite, TextField, WriteResult,
};
use af_api::{Core, FoundRecovery, RecoveryCopy};
use af_layout::Style;

const AT: f64 = 1_764_000_000_000.0;

fn testdata(name: &str) -> Vec<u8> {
    let path = format!("{}/../../testdata/sacm/{name}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"))
}

fn fixture(name: &str) -> Vec<u8> {
    let path = format!("{}/tests/fixtures/{name}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"))
}

fn opened_with(bytes: &[u8]) -> Core {
    let mut core = Core::without_fonts(Style::default(), "en");
    assert!(
        matches!(core.open(bytes), OpenResult::Opened { .. }),
        "setup"
    );
    core
}

/// prechecks.sacm.xmi: G1 argued over S1 into G2, G3 and G5; G4 under G2,
/// with Sn1 to Sn6 under it.
fn opened() -> Core {
    opened_with(&testdata("prechecks.sacm.xmi"))
}

fn su1() -> Vec<String> {
    vec!["SU.1".to_owned()]
}

fn done(result: ReviewResult) -> Result<Option<String>, (String, Vec<String>)> {
    match result {
        ReviewResult::Done { finding, .. } => Ok(finding),
        ReviewResult::Refused { code, arguments } => Err((code, arguments)),
    }
}

fn filed(core: &mut Core, node: &str, problem: &str, doubt: Doubt) -> String {
    done(core.file_challenge(
        node,
        &su1(),
        problem,
        Some("Show it."),
        doubt,
        Some("Ana"),
        AT,
    ))
    .ok()
    .flatten()
    .unwrap_or_else(|| panic!("setup: filed on {node}"))
}

fn finding(core: &Core, id: &str) -> ReviewFinding {
    core.review()
        .and_then(|review| review.findings.into_iter().find(|finding| finding.id == id))
        .unwrap_or_else(|| panic!("{id}"))
}

/// The review findings the problem list holds, by their ids.
fn listed(core: &mut Core) -> Vec<String> {
    core.problems()
        .map(|problems| problems.problems)
        .unwrap_or_default()
        .into_iter()
        .filter(|problem| problem.code.starts_with("AF-REVIEW-10"))
        .filter_map(|problem| {
            problem
                .arguments
                .into_iter()
                .find(|argument| argument.name == "finding")
                .map(|argument| format!("{:?}", argument.value))
        })
        .collect()
}

/// The review's revision now.
fn review_now(core: &Core) -> Option<u32> {
    core.review().map(|review| review.revision)
}

fn statement(core: &Core, id: &str) -> Option<String> {
    core.element(id).and_then(|element| element.statement)
}

#[test]
fn cr7_a_challenge_recorded_is_a_counter_goal_undo_takes_back() {
    for node in ["G2", "S1"] {
        let mut core = opened();
        let id = filed(
            &mut core,
            node,
            "A hazard may be missing.",
            Doubt::Undercutting,
        );
        assert_eq!(finding(&core, &id).doubt, Some(Doubt::Undercutting));
        // An open proposal adding a Goal: the counter goal takes the id it
        // was given, so it is made again with another and the review moves.
        assert!(matches!(
            core.start_proposal(None, Some("Ana"), AT),
            EditResult::Shown { .. }
        ));
        assert!(matches!(
            core.add(Some("S1"), ElementKind::Goal, core.revision()),
            EditResult::Applied { .. }
        ));
        assert!(matches!(core.close_proposal(AT), EditResult::Shown { .. }));
        let review_before = review_now(&core);
        let revision = core.revision();
        let recorded = core.record_challenge(&id, None, Some("Bo"), None, AT + 1.0, revision);
        let RecordResult::Recorded {
            counter_goal,
            created,
            revision: after,
            review_revision,
            ..
        } = recorded
        else {
            panic!("{node}: {recorded:?}");
        };
        assert_eq!(after, revision + 1);
        // The review's revision answered is the one it is at after the
        // change, open proposals made again included.
        assert_eq!(review_now(&core), Some(review_revision));
        assert_ne!(review_before, Some(review_revision), "{node}");
        assert!(created.contains(&counter_goal));
        // Its statement is the finding's problem, for the user to edit.
        assert_eq!(
            statement(&core, &counter_goal).as_deref(),
            Some("A hazard may be missing.")
        );
        let shown = finding(&core, &id);
        assert!(matches!(
            &shown.status,
            FindingStatus::Resolved {
                outcome: Some(ChallengeOutcome::Recorded),
                counter_goal: Some(made),
                ..
            } if *made == counter_goal
        ));
        assert_eq!(shown.recorded_gone, None);
        assert!(
            listed(&mut core).is_empty(),
            "{node}: recorded is no problem"
        );
        // Recorded again while the counter goal is there: refused.
        let again = core.record_challenge(&id, None, None, None, AT + 2.0, core.revision());
        assert!(
            matches!(&again, RecordResult::Refused { code, .. } if code == "AF-REVIEW-051"),
            "{again:?}"
        );
        // One undo takes back the counter goal and its statement: the
        // finding is open again, and a problem again, until it is redone.
        assert!(matches!(core.undo(), EditResult::Applied { .. }));
        assert!(core.element(&counter_goal).is_none());
        assert_eq!(finding(&core, &id).recorded_gone, Some(true));
        assert_eq!(listed(&mut core).len(), 1, "{node}");
        assert!(matches!(core.redo(), EditResult::Applied { .. }));
        assert_eq!(finding(&core, &id).recorded_gone, None);
        assert!(listed(&mut core).is_empty());
    }
}

#[test]
fn cr7_what_is_not_recorded_changes_nothing() {
    let mut core = opened();
    let plain = done(core.file_finding("G2", &su1(), "Vague.", None, None, AT))
        .ok()
        .flatten()
        .unwrap_or_else(|| panic!("setup"));
    let revision = core.revision();
    // A finding with no doubt is no challenge to record.
    assert!(matches!(
        core.record_challenge(&plain, None, None, None, AT, revision),
        RecordResult::Refused { code, arguments } if code == "AF-REVIEW-050" && arguments == [plain.clone()]
    ));
    // The menu's revision, as an add's.
    let id = filed(&mut core, "G2", "It may not hold.", Doubt::Rebutting);
    assert!(matches!(
        core.record_challenge(&id, None, None, None, AT, revision + 7),
        RecordResult::Refused { code, .. } if code == "AF-EDIT-009"
    ));
    assert_eq!(core.revision(), revision);
}

/// A Strategy that is the reasoning of two inferences: no one inference to
/// challenge it through (W29, AF-EDIT-004).
const TWO_INFERENCES: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="p"><name content="P"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G1"><name content="G1"/>
      <description xmi:id="d_G1"><content><value lang="en" content="The brake is safe."/></content></description>
    </argumentElement>
    <argumentElement xmi:type="sacm:ArgumentReasoning" xmi:id="S1"><name content="S1"/>
      <description xmi:id="d_S1"><content><value lang="en" content="Argue over each hazard."/></content></description>
    </argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G2"><name content="G2"/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G3"><name content="G3"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="I1" source="G2" target="G1" reasoning="S1"><name content="I1"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="I2" source="G3" target="G1" reasoning="S1"><name content="I2"/></argumentElement>
  </argumentPackage>
</sacm:AssuranceCasePackage>"#;

#[test]
fn cr7_a_challenge_on_a_node_that_cannot_be_challenged_is_not_recorded() {
    let mut core = opened_with(TWO_INFERENCES.as_bytes());
    let id = filed(
        &mut core,
        "S1",
        "The hazards may not all be listed.",
        Doubt::Undercutting,
    );
    let revision = core.revision();
    let refused = core.record_challenge(&id, None, None, None, AT, revision);
    assert_eq!(
        refused,
        RecordResult::Refused {
            code: "AF-REVIEW-047".to_owned(),
            arguments: vec!["AF-EDIT-004".to_owned(), "S1".to_owned()],
        }
    );
    // Nothing changed: the case, and the finding, open.
    assert_eq!(core.revision(), revision);
    assert!(matches!(finding(&core, &id).status, FindingStatus::Open));
}

#[test]
fn cr3_cr6_cr7_a_challenge_request_its_marks_and_its_endings() {
    let mut core = opened();
    assert_eq!(
        done(core.ask_challenge(
            ReviewScope::Branch,
            vec!["G2".to_owned(), "G4".to_owned()],
            Some("Ana"),
            AT
        )),
        Ok(Some("R1".to_owned()))
    );
    let review = core.review().unwrap_or_else(|| panic!("review"));
    assert_eq!(review.requests[0].kind, Some(RequestKind::Challenge));
    assert_eq!(
        review
            .request_nodes
            .iter()
            .map(|node| node.challenged)
            .collect::<Vec<_>>(),
        [Some(false), Some(false)]
    );
    // G4 marked as challenged with nothing found; G2 challenged.
    assert_eq!(
        done(core.mark_challenged("G4", Some("Ana"), AT + 1.0)),
        Ok(None)
    );
    // A mark on G2, which the challenge filed on it takes away: the answer
    // says so.
    assert_eq!(done(core.mark_challenged("G2", None, AT + 1.0)), Ok(None));
    let filing = core.file_challenge(
        "G2",
        &su1(),
        "Wear is not argued.",
        Some("Show it."),
        Doubt::Rebutting,
        Some("Ana"),
        AT,
    );
    let ReviewResult::Done {
        finding: Some(id),
        unmarked,
        ..
    } = filing
    else {
        panic!("{filing:?}");
    };
    assert_eq!(
        unmarked,
        [af_api::contract::Unmarked {
            node: "G2".to_owned(),
            pass: None,
            challenge: Some(true),
        }]
    );
    let review = core.review().unwrap_or_else(|| panic!("review"));
    assert_eq!(
        review
            .request_nodes
            .iter()
            .map(|node| node.challenged)
            .collect::<Vec<_>>(),
        [Some(true), Some(true)]
    );
    let marks = review.challenged.unwrap_or_default();
    assert_eq!(marks.len(), 1);
    assert_eq!(marks[0].node.id, "G4");
    assert_eq!(marks[0].pass, None);
    // While G2's challenge is open it is not marked; the reason is a code.
    assert!(matches!(
        done(core.mark_challenged("G2", None, AT + 2.0)),
        Err((code, arguments)) if code == "AF-REVIEW-049" && arguments == [id.clone()]
    ));
    // Refuted only with a reason.
    assert!(matches!(
        done(core.resolve_challenge(&id, None, ChallengeEnding::Refuted, Some("Bo"), None, AT + 3.0)),
        Err((code, _)) if code == "AF-REVIEW-046"
    ));
    // Nor resolved as a finding with no doubt is.
    assert!(matches!(
        done(core.resolve_finding(&id, None, Some("Bo"), Some("Done."), AT + 3.0)),
        Err((code, _)) if code == "AF-REVIEW-050"
    ));
    assert!(
        done(core.resolve_challenge(
            &id,
            None,
            ChallengeEnding::Refuted,
            Some("Bo"),
            Some("Wear is tested."),
            AT + 4.0
        ))
        .is_ok()
    );
    assert!(matches!(
        finding(&core, &id).status,
        FindingStatus::Resolved {
            outcome: Some(ChallengeOutcome::Refuted),
            counter_goal: None,
            ..
        }
    ));
    // An edit keeps its kind of doubt.
    assert!(
        done(core.edit_finding(
            &id,
            None,
            &su1(),
            "Wear is not argued at all.",
            None,
            AT + 5.0
        ))
        .is_ok()
    );
    assert_eq!(finding(&core, &id).doubt, Some(Doubt::Rebutting));
    // Evidence has SU.1: marked, and the mark removed.
    assert!(matches!(
        done(core.mark_challenged("Sn1", None, AT + 6.0)),
        Ok(None)
    ));
    assert!(done(core.remove_challenge_mark("Sn1")).is_ok());
}

#[test]
fn cr7_the_recovery_copy_keeps_challenges() {
    let mut core = opened();
    let _ = core.ask_challenge(ReviewScope::Element, vec!["G2".to_owned()], None, AT);
    let id = filed(&mut core, "G2", "It may not hold.", Doubt::Rebutting);
    let _ = core.mark_challenged("G4", None, AT + 1.0);
    let recorded = core.record_challenge(&id, None, None, None, AT + 2.0, core.revision());
    assert!(
        matches!(recorded, RecordResult::Recorded { .. }),
        "{recorded:?}"
    );
    let copy = match core.recovery_copy("prechecks.sacm.xmi", AT + 3.0) {
        RecoveryCopy::Keep { copy, .. } => copy,
        other => panic!("{other:?}"),
    };
    assert!(matches!(
        opened().read_recovery(copy.as_bytes()),
        FoundRecovery::Found {
            findings: 1,
            marks: 1,
            requests: 1,
            ..
        }
    ));
    let mut again = opened();
    assert!(!matches!(
        again.restore(copy.as_bytes()),
        EditResult::Refused { .. }
    ));
    let review = again.review().unwrap_or_else(|| panic!("review"));
    assert_eq!(review.requests[0].kind, Some(RequestKind::Challenge));
    assert_eq!(review.challenged.map(|marks| marks.len()), Some(1));
    assert!(matches!(
        &review.findings[0].status,
        FindingStatus::Resolved {
            outcome: Some(ChallengeOutcome::Recorded),
            ..
        }
    ));
}

#[test]
fn a_copy_and_a_report_of_the_build_before_challenges_still_read() {
    // Written by main at 11334f43, before the challenge round: F1 open on
    // G2, F2 resolved on G3, R1 of G2's branch active.
    let copy = fixture("recovery-v7-before-challenges.json");
    let mut core = opened();
    assert!(matches!(
        core.read_recovery(&copy),
        FoundRecovery::Found {
            findings: 2,
            requests: 1,
            ..
        }
    ));
    assert!(!matches!(core.restore(&copy), EditResult::Refused { .. }));
    let check = |core: &Core| {
        let review = core.review().unwrap_or_else(|| panic!("review"));
        assert_eq!(review.findings.len(), 2);
        assert!(
            review
                .findings
                .iter()
                .all(|finding| finding.doubt.is_none())
        );
        assert!(matches!(
            &review.findings[1].status,
            FindingStatus::Resolved { outcome: None, note: Some(note), .. } if note == "Reworded."
        ));
        assert_eq!(review.requests[0].kind, None);
        assert_eq!(review.request_nodes[0].challenged, None);
        assert_eq!(review.challenged, None);
    };
    check(&core);
    let report = fixture("report-v5-before-challenges.json");
    let mut core = opened();
    assert!(matches!(
        core.open_review(&report, AT),
        ReviewOpened::Opened { .. }
    ));
    check(&core);
}

#[test]
fn cr6_a_node_whose_profile_has_no_su1_is_not_counted_in_a_challenge_request() {
    // review-packets.sacm.xmi: CG1 is a counter goal, whose profile
    // (challenge_review) has no SU.1; G1's (claim_review) and Sn1's
    // (evidence_review) have it, and so, since SCCG 0.12.0, do A1's, J1's
    // and C1's (#1024).
    let mut core = opened_with(&testdata("review-packets.sacm.xmi"));
    let nodes = ["G1", "A1", "J1", "C1", "Sn1", "CG1"]
        .map(str::to_owned)
        .to_vec();
    assert!(done(core.ask_challenge(ReviewScope::Case, nodes, None, AT)).is_ok());
    let review = core.review().unwrap_or_else(|| panic!("review"));
    let challenged: Vec<(&str, Option<&str>, Option<bool>)> = review
        .request_nodes
        .iter()
        .map(|node| (node.id.as_str(), node.profile.as_deref(), node.challenged))
        .collect();
    assert_eq!(
        challenged,
        [
            ("G1", Some("claim_review"), Some(false)),
            ("A1", Some("assumption_review"), Some(false)),
            ("J1", Some("justification_review"), Some(false)),
            ("C1", Some("context_review"), Some(false)),
            ("Sn1", Some("evidence_review"), Some(false)),
            ("CG1", Some("challenge_review"), None),
        ]
    );
}

/// #1024: a person's challenge of an Assumption, a Justification and a
/// Context cites SU.1, which the catalogue the interface reads gives their
/// profiles, and is recorded in the case as a counter goal on the node, one
/// change Undo takes back (W29, W31, CR7).
#[test]
fn issue_1024_an_assumption_justification_and_context_challenge_is_recorded_in_the_case() {
    let guidelines = opened()
        .guidelines()
        .unwrap_or_else(|| panic!("guidelines"));
    for profile in [
        "assumption_review",
        "justification_review",
        "context_review",
    ] {
        let found = guidelines
            .profiles
            .iter()
            .find(|each| each.id == profile)
            .unwrap_or_else(|| panic!("{profile}"));
        assert_eq!(
            found
                .guideline_ids
                .iter()
                .filter(|id| *id == "SU.1")
                .count(),
            1,
            "{profile}"
        );
    }
    let su1 = guidelines
        .guidelines
        .iter()
        .find(|guideline| guideline.id == "SU.1")
        .unwrap_or_else(|| panic!("SU.1"));
    for role in ["assumption", "justification", "context"] {
        assert!(su1.roles.iter().any(|each| each == role), "{role}");
    }
    assert!(!su1.roles.iter().any(|each| each == "challenge"));
    for node in ["A1", "J1", "C1"] {
        let mut core = opened_with(&testdata("review-packets.sacm.xmi"));
        let id = filed(&mut core, node, "It may not hold.", Doubt::Rebutting);
        let revision = core.revision();
        let recorded = core.record_challenge(&id, None, Some("Bo"), None, AT + 1.0, revision);
        let RecordResult::Recorded { counter_goal, .. } = recorded else {
            panic!("{node}: {recorded:?}");
        };
        assert_eq!(
            statement(&core, &counter_goal).as_deref(),
            Some("It may not hold.")
        );
        // Read as an agent reads it: the counter goal's line challenges the node.
        let read = core.answer(
            af_agent::Request::Element(af_agent::ElementRequest {
                id: counter_goal.clone(),
            }),
            af_api::AgentContext {
                answerer: "app-1",
                case: "review-packets.sacm.xmi",
                client: Some("Claude Code"),
                session: "s1",
                at: AT,
                mode: af_agent::modes::APPLICATION,
            },
        );
        let Ok(af_agent::Answer::Element(element)) = read else {
            panic!("{node}: {read:?}");
        };
        assert!(
            element
                .below
                .iter()
                .any(|line| line.kind == "challenge" && line.node.id == node),
            "{node}: {element:?}"
        );
        assert!(matches!(
            finding(&core, &id).status,
            FindingStatus::Resolved {
                outcome: Some(ChallengeOutcome::Recorded),
                ..
            }
        ));
        assert!(matches!(core.undo(), EditResult::Applied { .. }));
        assert!(core.element(&counter_goal).is_none());
        assert_eq!(finding(&core, &id).recorded_gone, Some(true), "{node}");
    }
}

#[test]
fn cr8_a_refuted_challenge_recorded_in_the_case_is_one_undo_step() {
    for node in ["G2", "S1"] {
        let mut core = opened();
        let id = filed(
            &mut core,
            node,
            "A hazard may be missing.",
            Doubt::Undercutting,
        );
        let revision = core.revision();
        let recorded = core.record_refutation(
            &id,
            None,
            Some("Bo"),
            Some("  The hazard log lists all four.  "),
            AT + 1.0,
            revision,
        );
        let RecordResult::Recorded {
            counter_goal,
            countered_by: Some(countered_by),
            created,
            revision: after,
            review_revision,
            ..
        } = recorded
        else {
            panic!("{node}: {recorded:?}");
        };
        assert_eq!(after, revision + 1);
        assert_eq!(review_now(&core), Some(review_revision));
        assert!(created.contains(&counter_goal) && created.contains(&countered_by));
        // The doubt, and the reason it does not hold, each a counter goal
        // for the user to edit.
        assert_eq!(
            statement(&core, &counter_goal).as_deref(),
            Some("A hazard may be missing.")
        );
        assert_eq!(
            statement(&core, &countered_by).as_deref(),
            Some("The hazard log lists all four.")
        );
        // The first one's challenge line is drawn defeated: one of the
        // relationships made, from it to what it challenges, G2, or for S1
        // the inference I1 it is the reasoning of (W29).
        let target = if node == "S1" { "I1" } else { node };
        let defeated = |core: &Core| {
            created.iter().any(|relationship| {
                core.defeat_choice(relationship, Some((&counter_goal, target)))
                    .is_some_and(|choice| choice.defeated)
            })
        };
        assert!(defeated(&core), "{node}");
        // The defeat follows a challenge, so it is no problem (DF6,
        // AF-GSN-034); nor is the refuted finding.
        let codes: Vec<String> = core
            .problems()
            .map(|problems| problems.problems)
            .unwrap_or_default()
            .into_iter()
            .map(|problem| problem.code)
            .collect();
        assert!(!codes.iter().any(|code| code == "AF-GSN-034"), "{codes:?}");
        assert!(listed(&mut core).is_empty(), "{node}");
        // The finding is refuted with its note, as given, naming both.
        let refuted = FindingStatus::Resolved {
            at: AT + 1.0,
            by: Some("Bo".to_owned()),
            note: Some("  The hazard log lists all four.  ".to_owned()),
            outcome: Some(ChallengeOutcome::Refuted),
            counter_goal: Some(counter_goal.clone()),
            countered_by: Some(countered_by.clone()),
            confirmed: None,
            together: None,
        };
        assert_eq!(finding(&core, &id).status, refuted);
        // Recorded again while its counter goal is there: refused.
        let again =
            core.record_refutation(&id, None, None, Some("Again."), AT + 2.0, core.revision());
        assert!(
            matches!(&again, RecordResult::Refused { code, .. } if code == "AF-REVIEW-051"),
            "{again:?}"
        );
        // One undo takes back both counter goals and the defeat; the
        // refutation stands, as the person's judgement.
        assert!(matches!(core.undo(), EditResult::Applied { .. }));
        assert!(core.element(&counter_goal).is_none());
        assert!(core.element(&countered_by).is_none());
        let undone = finding(&core, &id);
        assert_eq!(undone.status, refuted);
        assert_eq!(undone.recorded_gone, None);
        assert!(listed(&mut core).is_empty());
        assert!(matches!(core.redo(), EditResult::Applied { .. }));
        assert!(defeated(&core));
    }
}

#[test]
fn cr8_what_is_not_refuted_and_recorded_changes_nothing() {
    let mut core = opened();
    let plain = done(core.file_finding("G2", &su1(), "Vague.", None, None, AT))
        .ok()
        .flatten()
        .unwrap_or_else(|| panic!("setup"));
    let id = filed(&mut core, "G2", "It may not hold.", Doubt::Rebutting);
    let revision = core.revision();
    let review = review_now(&core);
    let refused = |result: RecordResult| match result {
        RecordResult::Refused { code, arguments } => (code, arguments),
        other => panic!("{other:?}"),
    };
    // A refutation needs its reason.
    for note in [None, Some(" ")] {
        assert_eq!(
            refused(core.record_refutation(&id, None, None, note, AT, revision)),
            ("AF-REVIEW-046".to_owned(), vec![id.clone()])
        );
    }
    // A finding with no doubt is no challenge to refute.
    assert_eq!(
        refused(core.record_refutation(&plain, None, None, Some("No."), AT, revision)).0,
        "AF-REVIEW-050"
    );
    // The menu's revision, as an add's.
    assert_eq!(
        refused(core.record_refutation(&id, None, None, Some("No."), AT, revision + 7)).0,
        "AF-EDIT-009"
    );
    assert_eq!(core.revision(), revision);
    assert_eq!(review_now(&core), review);
    assert!(matches!(finding(&core, &id).status, FindingStatus::Open));
    // A node that cannot be challenged: W29's code, and nothing made.
    let mut core = opened_with(TWO_INFERENCES.as_bytes());
    let id = filed(&mut core, "S1", "Not all listed.", Doubt::Undercutting);
    let revision = core.revision();
    assert_eq!(
        refused(core.record_refutation(&id, None, None, Some("They are."), AT, revision)),
        (
            "AF-REVIEW-047".to_owned(),
            vec!["AF-EDIT-004".to_owned(), "S1".to_owned()]
        )
    );
    assert_eq!(core.revision(), revision);
    assert!(matches!(finding(&core, &id).status, FindingStatus::Open));
}

#[test]
fn cr8_the_recovery_copy_keeps_a_refutation_recorded() {
    let mut core = opened();
    let id = filed(&mut core, "G2", "It may not hold.", Doubt::Rebutting);
    let recorded =
        core.record_refutation(&id, None, None, Some("Tested."), AT + 1.0, core.revision());
    assert!(
        matches!(recorded, RecordResult::Recorded { .. }),
        "{recorded:?}"
    );
    let copy = match core.recovery_copy("prechecks.sacm.xmi", AT + 2.0) {
        RecoveryCopy::Keep { copy, .. } => copy,
        other => panic!("{other:?}"),
    };
    let mut again = opened();
    assert!(!matches!(
        again.restore(copy.as_bytes()),
        EditResult::Refused { .. }
    ));
    assert_eq!(finding(&again, &id).status, finding(&core, &id).status);
}

/// The SACM id an applied change selects: the element it made.
fn made(result: &EditResult) -> String {
    match result {
        EditResult::Applied {
            element: Some(element),
            ..
        } => element.clone(),
        other => panic!("{other:?}"),
    }
}

/// A challenge on G2 recorded in the case (CR7), or with `refuted` refuted
/// and recorded (CR8): the finding's id and the counter goals made.
fn recorded_on_g2(
    core: &mut Core,
    problem: &str,
    refuted: bool,
) -> (String, String, Option<String>) {
    let id = filed(core, "G2", problem, Doubt::Undercutting);
    let revision = core.revision();
    let recorded = if refuted {
        core.record_refutation(&id, None, Some("Bo"), Some("It does."), AT + 1.0, revision)
    } else {
        core.record_challenge(&id, None, Some("Bo"), None, AT + 1.0, revision)
    };
    let RecordResult::Recorded {
        counter_goal,
        countered_by,
        ..
    } = recorded
    else {
        panic!("{recorded:?}");
    };
    (id, counter_goal, countered_by)
}

#[test]
fn cr7_an_undone_counter_goals_id_is_given_to_no_new_node() {
    // Undone, the counter goal's id is free again, and libSACM would give
    // it to the next Claim made: a Goal, or a counter goal drawn by hand
    // (#1092). The review names it, so the core reserves it (#1094).
    let adds: [fn(&mut Core) -> EditResult; 2] = [
        |core| core.add(Some("S1"), ElementKind::Goal, core.revision()),
        |core| core.challenge("G2", None, ElementKind::Goal, core.revision()),
    ];
    for add in adds {
        let mut core = opened();
        let (id, counter_goal, _) = recorded_on_g2(&mut core, "A hazard may be missing.", false);
        assert!(matches!(core.undo(), EditResult::Applied { .. }));
        assert_eq!(finding(&core, &id).recorded_gone, Some(true));
        let added = made(&add(&mut core));
        assert_ne!(added, counter_goal);
        // The finding is recorded still, open again while its counter goal
        // is gone, and a problem.
        assert_eq!(recorded_as(&core, &id), Some(counter_goal.clone()));
        assert_eq!(finding(&core, &id).recorded_gone, Some(true));
        assert_eq!(listed(&mut core).len(), 1);
        // It can be recorded again, with a counter goal of its own.
        let again = core.record_challenge(&id, None, None, None, AT + 3.0, core.revision());
        let RecordResult::Recorded {
            counter_goal: second,
            ..
        } = again
        else {
            panic!("{again:?}");
        };
        assert!(second != counter_goal && second != added, "{second}");
        assert_eq!(recorded_as(&core, &id), Some(second));
    }
}

#[test]
fn cr8_an_undone_refutations_counter_goal_ids_are_given_to_no_new_node() {
    let mut core = opened();
    let (id, counter_goal, countered_by) = recorded_on_g2(&mut core, "It may not hold.", true);
    let countered_by = countered_by.unwrap_or_else(|| panic!("setup"));
    assert!(matches!(core.undo(), EditResult::Applied { .. }));
    // A counter goal on G2 by hand, then a Goal: neither takes either id.
    let challenged = made(&core.challenge("G2", None, ElementKind::Goal, core.revision()));
    let added = made(&core.add(Some("S1"), ElementKind::Goal, core.revision()));
    for new in [&challenged, &added] {
        assert!(*new != counter_goal && *new != countered_by, "{new}");
    }
    // Refuted still, with its note, and recorded in the case.
    let shown = finding(&core, &id);
    assert!(
        matches!(
            &shown.status,
            FindingStatus::Resolved {
                outcome: Some(ChallengeOutcome::Refuted),
                note: Some(note),
                counter_goal: Some(first),
                countered_by: Some(second),
                ..
            } if note == "It does." && *first == counter_goal && *second == countered_by
        ),
        "{:?}",
        shown.status
    );
    assert!(listed(&mut core).is_empty());
}

#[test]
fn cr7_another_challenge_recorded_after_an_undo_has_a_counter_goal_of_its_own() {
    let mut core = opened();
    let (first, counter_goal, _) = recorded_on_g2(&mut core, "A hazard may be missing.", false);
    assert!(matches!(core.undo(), EditResult::Applied { .. }));
    let (second, again, _) = recorded_on_g2(&mut core, "It may not hold.", false);
    assert_ne!(again, counter_goal);
    assert_eq!(recorded_as(&core, &first), Some(counter_goal));
    assert_eq!(finding(&core, &first).recorded_gone, Some(true));
    assert_eq!(recorded_as(&core, &second), Some(again));
    assert_eq!(finding(&core, &second).recorded_gone, None);
}

#[test]
fn cr7_a_counter_goal_removed_or_undone_and_redone_stays_its_record() {
    // Undo and Redo: the same counter goal, recorded again.
    let mut core = opened();
    let (id, counter_goal, _) = recorded_on_g2(&mut core, "A hazard may be missing.", false);
    assert!(matches!(core.undo(), EditResult::Applied { .. }));
    assert!(matches!(core.redo(), EditResult::Applied { .. }));
    assert!(core.element(&counter_goal).is_some());
    assert_eq!(finding(&core, &id).recorded_gone, None);
    // Removed, its id is not given again: the next Claim has another; the
    // removal undone brings the counter goal back, recorded.
    assert!(matches!(
        core.remove(&counter_goal, core.revision()),
        EditResult::Applied { .. }
    ));
    assert_eq!(finding(&core, &id).recorded_gone, Some(true));
    let added = core.add(Some("S1"), ElementKind::Goal, core.revision());
    assert_ne!(made(&added), counter_goal);
    assert_eq!(finding(&core, &id).recorded_gone, Some(true));
    assert!(matches!(core.undo(), EditResult::Applied { .. }));
    assert!(matches!(core.undo(), EditResult::Applied { .. }));
    assert!(core.element(&counter_goal).is_some());
    assert_eq!(finding(&core, &id).recorded_gone, None);
    assert!(matches!(
        finding(&core, &id).status,
        FindingStatus::Resolved {
            outcome: Some(ChallengeOutcome::Recorded),
            ..
        }
    ));
}

#[test]
fn cr7_a_removed_counter_goals_id_is_given_to_no_node_after_a_restore() {
    // A case read again counts its ids afresh: the id of a counter goal
    // removed before is free, and libSACM would give it to the next Claim.
    // The restored review names it, so it is reserved (#1094).
    let mut core = opened();
    let (id, counter_goal, _) = recorded_on_g2(&mut core, "A hazard may be missing.", false);
    assert!(matches!(
        core.remove(&counter_goal, core.revision()),
        EditResult::Applied { .. }
    ));
    let mut again = read_again(&core);
    assert_eq!(finding(&again, &id).recorded_gone, Some(true));
    let added = again.add(Some("S1"), ElementKind::Goal, again.revision());
    assert_ne!(made(&added), counter_goal);
    assert_eq!(recorded_as(&again, &id), Some(counter_goal));
    assert_eq!(finding(&again, &id).recorded_gone, Some(true));
}

/// A copy of `core`'s case and review, restored on prechecks.sacm.xmi
/// opened again: a case read again, whose ids libSACM counts afresh.
fn read_again(core: &Core) -> Core {
    let copy = match core.recovery_copy("prechecks.sacm.xmi", AT + 2.0) {
        RecoveryCopy::Keep { copy, .. } => copy,
        other => panic!("{other:?}"),
    };
    let mut again = opened();
    assert!(!matches!(
        again.restore(copy.as_bytes()),
        EditResult::Refused { .. }
    ));
    again
}

/// `core`'s case and its report, written as File ▸ Save writes them and
/// opened in another core: the case read again, whose ids libSACM counts
/// afresh, and the review with no history of this opening.
fn saved_and_opened(core: &mut Core) -> Core {
    let xmi = match core.write() {
        WriteResult::Written { xmi, .. } => xmi,
        other => panic!("{other:?}"),
    };
    let json = match core.write_review("prechecks.sacm.xmi", AT + 2.0) {
        ReviewWrite::Written { json, .. } => json,
        other => panic!("{other:?}"),
    };
    let mut again = opened_with(xmi.as_bytes());
    let opened = again.open_review(json.as_bytes(), AT + 3.0);
    assert!(
        !matches!(opened, ReviewOpened::Refused { .. }),
        "{opened:?}"
    );
    again
}

fn recorded_as(core: &Core, id: &str) -> Option<String> {
    match finding(core, id).status {
        FindingStatus::Resolved {
            outcome: Some(ChallengeOutcome::Recorded),
            counter_goal,
            ..
        } => counter_goal,
        _ => None,
    }
}

#[test]
fn cr7_an_undone_counter_goals_id_is_given_to_no_node_saved_and_opened_again() {
    // #1094: recorded, undone, a Goal added and the case saved with its
    // report. Opened later, with no history of the recording, the Goal
    // must not be taken for the counter goal: it has an id of its own.
    let mut core = opened();
    let (id, counter_goal, _) = recorded_on_g2(&mut core, "A hazard may be missing.", false);
    assert!(matches!(core.undo(), EditResult::Applied { .. }));
    let goal = made(&core.add(Some("S1"), ElementKind::Goal, core.revision()));
    assert_ne!(goal, counter_goal);
    let mut again = saved_and_opened(&mut core);
    assert!(again.element(&goal).is_some());
    assert!(again.element(&counter_goal).is_none());
    assert_eq!(recorded_as(&again, &id), Some(counter_goal.clone()));
    assert_eq!(finding(&again, &id).recorded_gone, Some(true));
    assert_eq!(listed(&mut again).len(), 1);
}

/// The case as File ▸ Save writes it.
fn written(core: &mut Core) -> String {
    match core.write() {
        WriteResult::Written { xmi, .. } => xmi,
        other => panic!("{other:?}"),
    }
}

/// pattern-use.sacm.xmi with its G3 given the id `id`: a pattern made in
/// the application numbers its Claims as a case does.
fn pattern_holding(id: &str) -> String {
    let path = format!(
        "{}/../../testdata/sacm/pattern-use.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    let pattern = std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("setup: {path}: {error}"))
        .replace(r#"xmi:id="G3""#, &format!(r#"xmi:id="{id}""#))
        .replace(r#"source="G3 G4""#, &format!(r#"source="{id} G4""#))
        .replace(r#"target="G3""#, &format!(r#"target="{id}""#));
    assert!(
        pattern.contains(&format!(r#"xmi:id="{id}""#)) && !pattern.contains(r#""G3""#),
        "setup: the pattern's G3 has the id {id}"
    );
    pattern
}

/// A use of [`pattern_holding`] on a new top-level Goal, for one command.
fn used_on_a_new_goal(core: &mut Core, pattern: &str) {
    let value = |token: &str, value: &str| PatternValue {
        token: token.to_owned(),
        value: value.to_owned(),
    };
    let ask = PatternUseAsk {
        goal: None,
        values: vec![value("{list}", "the shell's command table")],
        balls: vec![
            PatternBall::Optional {
                element: "A1".to_owned(),
                within: Vec::new(),
                included: true,
            },
            PatternBall::Many {
                element: "G2".to_owned(),
                within: Vec::new(),
                instances: vec![vec![value("{command}", "open_case")]],
            },
        ],
        choices: Vec::new(),
        take_statement: true,
        instantiate: false,
    };
    let used = core.use_pattern(pattern, &ask, core.revision());
    assert!(matches!(used, EditResult::Applied { .. }), "{used:?}");
}

#[test]
fn cr7_an_undone_counter_goals_id_is_kept_by_no_element_a_pattern_copies_in() {
    // #1136: recorded and undone, the counter goal's id is free and
    // reserved. The pattern used holds a node of that id, and a copy keeps
    // an id free in the case: the pattern's copy in the case would take it.
    // Saved with its report and opened again, no element has it.
    let mut core = opened();
    let (id, counter_goal, _) = recorded_on_g2(&mut core, "A hazard may be missing.", false);
    assert!(matches!(core.undo(), EditResult::Applied { .. }));
    used_on_a_new_goal(&mut core, &pattern_holding(&counter_goal));
    let attribute = format!(r#"xmi:id="{counter_goal}""#);
    assert!(!written(&mut core).contains(&attribute));
    let mut again = saved_and_opened(&mut core);
    let xmi = written(&mut again);
    assert!(
        !xmi.contains(&attribute),
        "an element has the counter goal's id"
    );
    assert!(xmi.contains("open_case refuses an argument outside what it accepts."));
    assert_eq!(recorded_as(&again, &id), Some(counter_goal));
    assert_eq!(finding(&again, &id).recorded_gone, Some(true));
}

#[test]
fn cr7_a_removed_counter_goals_id_is_kept_by_no_node_a_pattern_builds() {
    // #1136: the pattern is used while the counter goal is there, so its
    // copy gives the pattern's node another id. The counter goal removed,
    // its id is free and reserved; used again, the use takes the copy that
    // is there and copies each node from the pattern, and a copy keeps an id
    // free in the case: the new instance would be the counter goal's id,
    // and the case saved with its report and opened again would read the
    // finding as recorded by it (#1094). It has another id.
    let mut core = opened();
    let (id, counter_goal, _) = recorded_on_g2(&mut core, "A hazard may be missing.", false);
    let pattern = pattern_holding(&counter_goal);
    used_on_a_new_goal(&mut core, &pattern);
    assert!(matches!(
        core.remove(&counter_goal, core.revision()),
        EditResult::Applied { .. }
    ));
    assert_eq!(finding(&core, &id).recorded_gone, Some(true));
    used_on_a_new_goal(&mut core, &pattern);
    let attribute = format!(r#"xmi:id="{counter_goal}""#);
    assert!(!written(&mut core).contains(&attribute));
    assert_eq!(finding(&core, &id).recorded_gone, Some(true));
    let mut again = saved_and_opened(&mut core);
    let xmi = written(&mut again);
    assert!(
        !xmi.contains(&attribute),
        "a node has the counter goal's id"
    );
    assert_eq!(
        xmi.matches("open_case refuses an argument outside what it accepts.")
            .count(),
        2,
        "both uses built their instance"
    );
    assert_eq!(recorded_as(&again, &id), Some(counter_goal));
    assert_eq!(finding(&again, &id).recorded_gone, Some(true));
}

#[test]
fn cr7_a_removed_counter_goals_id_is_given_to_no_node_once_the_report_is_opened() {
    // #1094: a counter goal removed and the case saved: read again, its id
    // is free, and libSACM would give it to the next Claim. The report
    // opened names it, so it is reserved, in every state undo returns to.
    let mut core = opened();
    let (id, counter_goal, _) = recorded_on_g2(&mut core, "A hazard may be missing.", false);
    assert!(matches!(
        core.remove(&counter_goal, core.revision()),
        EditResult::Applied { .. }
    ));
    let mut again = saved_and_opened(&mut core);
    for _ in 0..2 {
        let added = made(&again.add(Some("S1"), ElementKind::Goal, again.revision()));
        assert_ne!(added, counter_goal);
        assert_eq!(recorded_as(&again, &id), Some(counter_goal.clone()));
        assert_eq!(finding(&again, &id).recorded_gone, Some(true));
        assert!(matches!(again.undo(), EditResult::Applied { .. }));
    }
}

#[test]
fn a_finding_on_a_removed_node_is_on_no_node_added_later() {
    // #1536: the node removed and the case saved, read again its id is
    // free; the finding named the next Goal added.
    let mut core = opened();
    let goal = made(&core.add(Some("S1"), ElementKind::Goal, core.revision()));
    let guideline = ["CL.1".to_owned()];
    assert!(matches!(
        core.file_finding(&goal, &guideline, "Vague.", None, Some("Ana"), 1.0),
        ReviewResult::Done { .. }
    ));
    assert!(matches!(
        core.remove(&goal, core.revision()),
        EditResult::Applied { .. }
    ));
    let mut again = saved_and_opened(&mut core);
    let added = made(&again.add(Some("S1"), ElementKind::Goal, again.revision()));
    assert_ne!(added, goal);
    assert_eq!(finding(&again, "F1").state, FindingState::Orphaned);
}

#[test]
fn what_a_rejected_proposal_made_is_no_node_added_later() {
    // #1536: the next Goal added had the id of the one proposed.
    let mut core = opened();
    assert!(matches!(
        core.start_proposal(None, Some("Ana"), 1.0),
        EditResult::Shown { .. }
    ));
    let proposed = made(&core.add(Some("S1"), ElementKind::Goal, core.revision()));
    let _ = core.close_proposal(2.0);
    assert!(matches!(
        core.reject_proposal("P1", Some("Bo"), None, 3.0),
        ReviewResult::Done { .. }
    ));
    let added = made(&core.add(Some("S1"), ElementKind::Goal, core.revision()));
    assert_ne!(added, proposed);
}

#[test]
fn cr7_a_counter_goal_removed_after_a_restore_keeps_its_id_from_a_new_node() {
    // Read again with its counter goal; removed, and a new Goal added: the
    // Goal has another id, and the finding stays recorded. Both undone,
    // the counter goal is back, and recorded.
    let mut core = opened();
    let (id, counter_goal, _) = recorded_on_g2(&mut core, "A hazard may be missing.", false);
    let mut again = read_again(&core);
    assert_eq!(recorded_as(&again, &id), Some(counter_goal.clone()));
    assert!(matches!(
        again.remove(&counter_goal, again.revision()),
        EditResult::Applied { .. }
    ));
    let added = again.add(Some("S1"), ElementKind::Goal, again.revision());
    assert_ne!(made(&added), counter_goal);
    assert_eq!(recorded_as(&again, &id), Some(counter_goal.clone()));
    assert_eq!(finding(&again, &id).recorded_gone, Some(true));
    assert!(matches!(again.undo(), EditResult::Applied { .. }));
    assert_eq!(recorded_as(&again, &id), Some(counter_goal.clone()));
    assert_eq!(finding(&again, &id).recorded_gone, Some(true));
    assert!(matches!(again.undo(), EditResult::Applied { .. }));
    assert_eq!(recorded_as(&again, &id), Some(counter_goal));
    assert_eq!(finding(&again, &id).recorded_gone, None);
}

#[test]
fn cr7_a_node_back_by_undo_that_had_the_counter_goals_id_before_is_no_record() {
    // A case read again holding a Goal claim_1; removed, its id is given to
    // the counter goal recorded. Both undone, the Goal is back: not the
    // counter goal. Both redone, the counter goal is, recorded.
    let mut core = opened();
    let goal = made(&core.add(Some("S1"), ElementKind::Goal, core.revision()));
    let mut again = read_again(&core);
    assert!(matches!(
        again.remove(&goal, again.revision()),
        EditResult::Applied { .. }
    ));
    let (id, counter_goal, _) = recorded_on_g2(&mut again, "A hazard may be missing.", false);
    assert_eq!(counter_goal, goal, "setup: the id is given again");
    assert!(matches!(again.undo(), EditResult::Applied { .. }));
    assert_eq!(finding(&again, &id).recorded_gone, Some(true));
    assert!(matches!(again.undo(), EditResult::Applied { .. }));
    assert!(again.element(&goal).is_some());
    let shown = finding(&again, &id);
    assert_eq!(shown.status, FindingStatus::Open);
    assert!(matches!(again.redo(), EditResult::Applied { .. }));
    assert!(matches!(again.redo(), EditResult::Applied { .. }));
    assert_eq!(recorded_as(&again, &id), Some(counter_goal));
    assert_eq!(finding(&again, &id).recorded_gone, None);
}

#[test]
fn cr7_a_recovery_copy_of_the_case_as_it_is_reserves_its_counter_goals_id() {
    // #1094: recorded and undone, the case is as it was opened, and only
    // the review differs. Its recovery copy, restored on the case opened
    // again, changes no document, so no revision reserves the counter
    // goal's id: the review restored must, or the next Goal takes it.
    let mut core = opened();
    let (id, counter_goal, _) = recorded_on_g2(&mut core, "A hazard may be missing.", false);
    assert!(matches!(core.undo(), EditResult::Applied { .. }));
    let copy = match core.recovery_copy("prechecks.sacm.xmi", AT + 2.0) {
        RecoveryCopy::Keep { copy, .. } => copy,
        other => panic!("{other:?}"),
    };
    let mut again = opened();
    let restored = again.restore(copy.as_bytes());
    assert!(
        matches!(restored, EditResult::Reviewed { .. }),
        "setup: the review alone: {restored:?}"
    );
    let added = made(&again.add(Some("S1"), ElementKind::Goal, again.revision()));
    assert_ne!(added, counter_goal);
    assert_eq!(recorded_as(&again, &id), Some(counter_goal));
    assert_eq!(finding(&again, &id).recorded_gone, Some(true));
}

/// #1753: a challenge fixed by an accept is open again with the proposal
/// that answered it, as a finding is (#1655); one resolved otherwise since
/// is not.
#[test]
fn issue_1753_a_challenge_is_open_again_with_the_proposal_that_answered_it() {
    for resolved_since in [false, true] {
        let mut core = opened();
        let id = filed(&mut core, "G2", "It may not hold.", Doubt::Rebutting);
        assert!(matches!(
            core.start_proposal(Some(&id), None, AT),
            EditResult::Shown { .. }
        ));
        assert!(matches!(
            core.set_text("G2", TextField::Statement, "It holds."),
            EditResult::Applied { .. }
        ));
        assert!(matches!(core.close_proposal(AT), EditResult::Shown { .. }));
        assert!(matches!(
            core.accept_proposal("P1", Some("Proposal P1 accepted"), None, AT + 1.0),
            EditResult::Applied { .. }
        ));
        assert!(matches!(
            finding(&core, &id).status,
            FindingStatus::Resolved {
                outcome: Some(ChallengeOutcome::Fixed),
                ..
            }
        ));
        assert!(matches!(core.undo(), EditResult::Applied { .. }));
        if resolved_since {
            assert!(
                done(core.resolve_challenge(
                    &id,
                    None,
                    ChallengeEnding::Fixed,
                    None,
                    Some("By hand."),
                    AT + 2.0
                ))
                .is_ok()
            );
        }
        assert!(done(core.reopen_proposal("P1")).is_ok());
        assert_eq!(
            matches!(finding(&core, &id).status, FindingStatus::Open),
            !resolved_since
        );
    }
}

/// #1753: opened again while its counter goal is in the case, a recorded
/// challenge would leave it there named by no finding, and recording it once
/// more would add a second. It is refused as resolving it otherwise is.
#[test]
fn issue_1753_a_recorded_challenge_is_not_opened_again_while_its_counter_goal_stands() {
    for refuted in [false, true] {
        let mut core = opened();
        let id = filed(&mut core, "G2", "It may not hold.", Doubt::Rebutting);
        let revision = core.revision();
        let recorded = if refuted {
            core.record_refutation(&id, None, None, Some("It is tested."), AT, revision)
        } else {
            core.record_challenge(&id, None, None, None, AT, revision)
        };
        let RecordResult::Recorded { counter_goal, .. } = recorded else {
            panic!("{recorded:?}");
        };
        let before = finding(&core, &id).status;
        assert_eq!(
            done(core.reopen_finding(&id)),
            Err((
                "AF-REVIEW-051".to_owned(),
                vec![id.clone(), counter_goal.clone()]
            ))
        );
        assert_eq!(finding(&core, &id).status, before);
        // Nor removed: no finding would explain it (#1853).
        assert_eq!(
            done(core.remove_finding(&id)),
            Err((
                "AF-REVIEW-051".to_owned(),
                vec![id.clone(), counter_goal.clone()]
            ))
        );
        assert_eq!(finding(&core, &id).status, before);
        // Its counter goal taken back, there is nothing left behind.
        assert!(matches!(core.undo(), EditResult::Applied { .. }));
        assert!(done(core.reopen_finding(&id)).is_ok());
        assert!(matches!(finding(&core, &id).status, FindingStatus::Open));
    }
}

/// #1753: what is said when a review is opened counts the nodes challenged
/// with nothing found, as the recovery copy's question does.
#[test]
fn issue_1753_a_review_opened_counts_its_marks_of_challenges() {
    let mut core = opened();
    assert!(done(core.mark_challenged("G2", None, AT)).is_ok());
    assert!(done(core.mark_challenged("G4", None, AT)).is_ok());
    let ReviewWrite::Written { json, .. } = core.write_review("prechecks.sacm.xmi", AT) else {
        panic!("not written");
    };
    let mut again = opened();
    assert!(matches!(
        again.set_text("G2", TextField::Statement, "Reworded."),
        EditResult::Applied { .. }
    ));
    let read = again.open_review(json.as_bytes(), AT);
    assert!(
        matches!(
            read,
            ReviewOpened::Opened {
                marks: 2,
                stale: 1,
                orphaned: 0,
                ..
            }
        ),
        "{read:?}"
    );
}

/// How a counter goal comes back that its challenge no longer names.
#[derive(Clone, Copy, Debug)]
enum Back {
    /// Undone, the challenge opened again, and redone.
    Reopened,
    /// Undone, the challenge resolved otherwise, and redone.
    Resolved(ChallengeEnding),
    /// Removed, the challenge opened again, and the removal undone.
    Removed,
}

/// #1753: a counter goal that Undo or Redo brings back is its challenge's
/// still, whatever was decided of the challenge meanwhile: no second is
/// recorded beside it, nor is the challenge opened again, until it is gone.
#[test]
fn issue_1753_a_counter_goal_brought_back_is_its_challenges_still() {
    for refuted in [false, true] {
        for back in [
            Back::Reopened,
            Back::Resolved(ChallengeEnding::Fixed),
            Back::Resolved(ChallengeEnding::Refuted),
            Back::Removed,
        ] {
            let mut core = opened();
            let id = filed(&mut core, "G2", "It may not hold.", Doubt::Rebutting);
            let record = |core: &mut Core| {
                let revision = core.revision();
                if refuted {
                    core.record_refutation(&id, None, None, Some("It is tested."), AT, revision)
                } else {
                    core.record_challenge(&id, None, None, None, AT, revision)
                }
            };
            let applied = |result: EditResult| {
                assert!(matches!(result, EditResult::Applied { .. }), "{result:?}");
            };
            let RecordResult::Recorded {
                counter_goal,
                countered_by,
                ..
            } = record(&mut core)
            else {
                panic!("not recorded");
            };
            if matches!(back, Back::Removed) {
                applied(core.remove(&counter_goal, core.revision()));
                if let Some(countered_by) = &countered_by {
                    assert!(core.element(countered_by).is_none(), "setup");
                }
            } else {
                applied(core.undo());
            }
            if let Back::Resolved(ending) = back {
                let resolved =
                    core.resolve_challenge(&id, None, ending, None, Some("By hand."), AT);
                assert!(done(resolved).is_ok());
            } else {
                assert!(done(core.reopen_finding(&id)).is_ok());
            }
            let decided = finding(&core, &id).status;
            if matches!(back, Back::Removed) {
                applied(core.undo());
            } else {
                applied(core.redo());
            }
            assert!(core.element(&counter_goal).is_some(), "setup");
            // What the person decided since is not written over.
            assert_eq!(finding(&core, &id).status, decided);

            let stands = |goal: &str| {
                (
                    "AF-REVIEW-051".to_owned(),
                    vec![id.clone(), goal.to_owned()],
                )
            };
            let refused = |core: &mut Core| {
                let recorded = match record(core) {
                    RecordResult::Refused { code, arguments } => (code, arguments),
                    other => panic!("{refuted}, {back:?}: {other:?}"),
                };
                assert_eq!(done(core.reopen_finding(&id)), Err(recorded.clone()));
                assert_eq!(done(core.remove_finding(&id)), Err(recorded.clone()));
                recorded
            };
            assert_eq!(refused(&mut core), stands(&counter_goal), "{back:?}");
            // One of a refutation's two gone, the other stands.
            if let Some(countered_by) = &countered_by {
                applied(core.remove(countered_by, core.revision()));
                assert_eq!(refused(&mut core), stands(&counter_goal), "{back:?}");
            }
            // Gone, the way is open again.
            applied(core.remove(&counter_goal, core.revision()));
            assert!(done(core.reopen_finding(&id)).is_ok());
            let again = record(&mut core);
            assert!(matches!(again, RecordResult::Recorded { .. }), "{again:?}");
            // Its counter goal taken back, it can be removed.
            applied(core.undo());
            assert!(done(core.remove_finding(&id)).is_ok());
        }
    }
}

fn applied(result: &EditResult) {
    assert!(matches!(result, EditResult::Applied { .. }), "{result:?}");
}

/// A proposal of a statement for G2 and a new Goal, outdated since the user
/// changed G2: it holds the id its Goal was given, which the case gives
/// again.
fn outdated_with_a_goal(core: &mut Core) -> String {
    assert!(matches!(
        core.start_proposal(None, None, AT),
        EditResult::Shown { .. }
    ));
    applied(&core.set_text("G2", TextField::Statement, "Proposed."));
    let own = made(&core.add(Some("G3"), ElementKind::Goal, core.revision()));
    let _ = core.close_proposal(AT);
    applied(&core.set_text("G2", TextField::Statement, "The user's."));
    own
}

#[test]
fn issue_1817_an_undone_counter_goals_id_is_kept_though_an_outdated_proposal_makes_it() {
    let mut core = opened();
    let own = outdated_with_a_goal(&mut core);
    let (id, counter_goal, _) = recorded_on_g2(&mut core, "A hazard may be missing.", false);
    assert_eq!(counter_goal, own, "setup");
    applied(&core.undo());
    let added = made(&core.add(Some("G3"), ElementKind::Goal, core.revision()));
    assert_ne!(added, counter_goal);
    assert_eq!(recorded_as(&core, &id), Some(counter_goal));
    assert_eq!(finding(&core, &id).recorded_gone, Some(true));
}

#[test]
fn issue_1817_a_goal_with_the_counter_goals_id_never_becomes_it_as_the_history_lets_go() {
    // Recorded in another opening, and its report opened here, where a
    // Strategy's placeholder has the counter goal's id: its first Goal takes
    // it, reserved or not (W3).
    let mut other = opened();
    let (id, counter_goal, _) = recorded_on_g2(&mut other, "A hazard may be missing.", false);
    let ReviewWrite::Written { json, .. } = other.write_review("prechecks.sacm.xmi", AT) else {
        panic!("setup: not written");
    };
    let mut core = opened();
    let strategy = made(&core.add(Some("G3"), ElementKind::Strategy, core.revision()));
    let opened = core.open_review(json.as_bytes(), AT);
    assert!(
        !matches!(opened, ReviewOpened::Refused { .. }),
        "{opened:?}"
    );
    assert_eq!(finding(&core, &id).recorded_gone, Some(true), "setup");
    let EditResult::Applied { element, .. } =
        core.add(Some(&strategy), ElementKind::Goal, core.revision())
    else {
        panic!("setup: not added");
    };
    assert_eq!(element.as_ref(), Some(&counter_goal), "setup");
    assert_eq!(finding(&core, &id).status, FindingStatus::Open);
    // Undo no longer reaches what made that Goal.
    for number in 0..=af_session::HISTORY {
        applied(&core.set_text("G1", TextField::Statement, &format!("Edit {number}.")));
        assert_eq!(finding(&core, &id).status, FindingStatus::Open, "{number}");
    }
    // Nor once a report saved before is opened: that Goal is still the user's.
    let opened = core.open_review(json.as_bytes(), AT);
    assert!(
        !matches!(opened, ReviewOpened::Refused { .. }),
        "{opened:?}"
    );
    assert_eq!(finding(&core, &id).status, FindingStatus::Open);
    // Once it is gone the record is as it was: its counter goal is gone.
    applied(&core.remove(&counter_goal, core.revision()));
    assert_eq!(recorded_as(&core, &id), Some(counter_goal));
    assert_eq!(finding(&core, &id).recorded_gone, Some(true));
    // And no longer once Undo brings that Goal back.
    applied(&core.undo());
    assert_eq!(finding(&core, &id).status, FindingStatus::Open);
}

/// #1817: the counter goal itself stays it, also once the history lets go of
/// the recording and the report saved then is opened.
#[test]
fn issue_1817_a_counter_goal_is_still_it_as_the_history_lets_go_of_the_recording() {
    let mut core = opened();
    let (id, counter_goal, _) = recorded_on_g2(&mut core, "A hazard may be missing.", false);
    for number in 0..=af_session::HISTORY {
        applied(&core.set_text("G1", TextField::Statement, &format!("Edit {number}.")));
    }
    let ReviewWrite::Written { json, .. } = core.write_review("prechecks.sacm.xmi", AT) else {
        panic!("setup: not written");
    };
    for _ in 0..2 {
        assert_eq!(recorded_as(&core, &id), Some(counter_goal.clone()));
        assert_eq!(finding(&core, &id).recorded_gone, None);
        let _ = core.open_review(json.as_bytes(), AT);
    }
}

/// #1817: nor does a goal the file held, whose id the counter goal had while
/// that goal was removed.
#[test]
fn issue_1817_a_goal_of_the_file_never_becomes_it_as_the_history_lets_go() {
    let mut first = opened();
    let own = made(&first.add(Some("G3"), ElementKind::Goal, first.revision()));
    let mut core = saved_and_opened(&mut first);
    applied(&core.remove(&own, core.revision()));
    let (id, counter_goal, _) = recorded_on_g2(&mut core, "A hazard may be missing.", false);
    assert_eq!(counter_goal, own, "setup");
    applied(&core.undo());
    applied(&core.undo());
    for number in 0..=af_session::HISTORY {
        assert_eq!(finding(&core, &id).status, FindingStatus::Open, "{number}");
        applied(&core.set_text("G1", TextField::Statement, &format!("Edit {number}.")));
    }
    assert_eq!(finding(&core, &id).status, FindingStatus::Open);
}

/// #1854: a finding removed once its counter goal was gone comes back with
/// it, by Redo or by the Undo of a removal by hand, as it was removed: the
/// case never holds a counter goal no finding explains.
#[test]
fn issue_1854_a_counter_goal_brought_back_brings_its_removed_finding() {
    for refuted in [false, true] {
        for by_hand in [false, true] {
            let mut core = opened();
            let first = filed(&mut core, "G4", "Not when wet.", Doubt::Rebutting);
            let id = filed(&mut core, "G2", "It may not hold.", Doubt::Rebutting);
            let last = filed(&mut core, "G2", "Nor when cold.", Doubt::Rebutting);
            let revision = core.revision();
            let recorded = if refuted {
                core.record_refutation(&id, None, None, Some("It is tested."), AT, revision)
            } else {
                core.record_challenge(&id, None, None, None, AT, revision)
            };
            let RecordResult::Recorded { counter_goal, .. } = recorded else {
                panic!("{recorded:?}");
            };
            let before = finding(&core, &id);
            if by_hand {
                applied(&core.remove(&counter_goal, core.revision()));
            } else {
                applied(&core.undo());
            }
            assert!(done(core.remove_finding(&id)).is_ok());
            let ids = |core: &Core| -> Vec<String> {
                let Some(review) = core.review() else {
                    panic!("no review");
                };
                review.findings.into_iter().map(|each| each.id).collect()
            };
            assert_eq!(ids(&core), [first.clone(), last.clone()]);
            let at = review_now(&core);
            if by_hand {
                applied(&core.undo());
            } else {
                applied(&core.redo());
            }
            assert!(core.element(&counter_goal).is_some(), "setup");
            assert_eq!(ids(&core), [first, id.clone(), last]);
            assert_eq!(finding(&core, &id), before);
            assert!(review_now(&core) > at, "the review changed");
            assert_eq!(
                done(core.remove_finding(&id)),
                Err(("AF-REVIEW-051".to_owned(), vec![id.clone(), counter_goal]))
            );
        }
    }
}

/// #1854: a finding removed is not brought back by another node.
#[test]
fn issue_1854_a_removed_finding_stays_removed_while_its_counter_goal_is_gone() {
    let mut core = opened();
    let id = filed(&mut core, "G2", "It may not hold.", Doubt::Rebutting);
    let other = filed(&mut core, "G2", "Nor when cold.", Doubt::Rebutting);
    let revision = core.revision();
    let recorded = core.record_challenge(&id, None, None, None, AT, revision);
    assert!(matches!(recorded, RecordResult::Recorded { .. }));
    applied(&core.undo());
    assert!(done(core.remove_finding(&id)).is_ok());
    // Recorded in its place, a counter goal that may be given the same id.
    let revision = core.revision();
    let recorded = core.record_challenge(&other, None, None, None, AT, revision);
    assert!(matches!(recorded, RecordResult::Recorded { .. }));
    let Some(review) = core.review() else {
        panic!("no review");
    };
    assert_eq!(review.findings.len(), 1);
    assert_eq!(review.findings[0].id, other);
}

/// #1854, PK7: a challenge open again as its counter goal goes takes the
/// mark of the pass it is in, which the edit answers; the node's other marks
/// stay, that it was challenged with nothing found (FI14) among them, and
/// Redo gives nothing back.
#[test]
fn issue_1854_a_challenge_open_again_takes_the_mark_of_its_pass() {
    for by_hand in [false, true] {
        let mut core = opened();
        let id = filed(&mut core, "G2", "It may not hold.", Doubt::Rebutting);
        let Some(pass) = finding(&core, &id).pass else {
            panic!("a pass");
        };
        let revision = core.revision();
        let recorded = core.record_challenge(&id, None, None, None, AT, revision);
        let RecordResult::Recorded { counter_goal, .. } = recorded else {
            panic!("{recorded:?}");
        };
        let other = if pass == "wording" {
            "structure"
        } else {
            "wording"
        };
        for each in [pass.as_str(), other] {
            assert!(done(core.mark_nothing_found("G2", Some(each), None, AT + 1.0)).is_ok());
        }
        assert!(done(core.mark_challenged("G2", None, AT + 1.0)).is_ok());
        let marks = |core: &Core| -> Vec<Option<String>> {
            let Some(review) = core.review() else {
                panic!("no review");
            };
            assert_eq!(review.challenged.as_ref().map(Vec::len), Some(1), "FI14");
            review.marks.into_iter().map(|mark| mark.pass).collect()
        };
        assert_eq!(marks(&core).len(), 2);
        let at = review_now(&core);
        let gone = if by_hand {
            core.remove(&counter_goal, core.revision())
        } else {
            core.undo()
        };
        let EditResult::Applied { unmarked, .. } = gone else {
            panic!("{gone:?}");
        };
        assert_eq!(unmarked.len(), 1);
        assert_eq!(
            (unmarked[0].node.as_str(), unmarked[0].pass.as_deref()),
            ("G2", Some(pass.as_str()))
        );
        assert_eq!(marks(&core), [Some(other.to_owned())]);
        assert!(review_now(&core) > at, "the review changed");
        let back = if by_hand { core.undo() } else { core.redo() };
        assert!(
            matches!(&back, EditResult::Applied { unmarked, .. } if unmarked.is_empty()),
            "{back:?}"
        );
        assert_eq!(marks(&core), [Some(other.to_owned())]);
    }
}

/// #1854: a finding opened again before it was removed comes back open, and
/// takes the mark its pass was given meanwhile.
#[test]
fn issue_1854_a_finding_brought_back_open_takes_the_mark_of_its_pass() {
    let mut core = opened();
    let id = filed(&mut core, "G2", "It may not hold.", Doubt::Rebutting);
    let Some(pass) = finding(&core, &id).pass else {
        panic!("a pass");
    };
    let revision = core.revision();
    let recorded = core.record_challenge(&id, None, None, None, AT, revision);
    assert!(matches!(recorded, RecordResult::Recorded { .. }));
    applied(&core.undo());
    assert!(done(core.reopen_finding(&id)).is_ok());
    assert!(done(core.remove_finding(&id)).is_ok());
    assert!(done(core.mark_nothing_found("G2", Some(&pass), None, AT + 1.0)).is_ok());
    let back = core.redo();
    assert!(
        matches!(&back, EditResult::Applied { unmarked, .. } if unmarked.len() == 1),
        "{back:?}"
    );
    assert!(matches!(finding(&core, &id).status, FindingStatus::Open));
}

/// #1854: so does a finding a report of an earlier opening recorded, opened
/// again or resolved otherwise before it was removed.
#[test]
fn issue_1854_a_finding_recorded_in_an_earlier_opening_comes_back_too() {
    for ending in [None, Some(ChallengeEnding::Fixed)] {
        let mut core = opened();
        let id = filed(&mut core, "G2", "It may not hold.", Doubt::Rebutting);
        let revision = core.revision();
        let recorded = core.record_challenge(&id, None, None, None, AT, revision);
        let RecordResult::Recorded { counter_goal, .. } = recorded else {
            panic!("{recorded:?}");
        };
        let mut core = saved_and_opened(&mut core);
        applied(&core.remove(&counter_goal, core.revision()));
        match ending {
            None => assert!(done(core.reopen_finding(&id)).is_ok()),
            Some(ending) => {
                let resolved =
                    core.resolve_challenge(&id, None, ending, None, Some("By hand."), AT + 6.0);
                assert!(done(resolved).is_ok());
            }
        }
        assert!(done(core.remove_finding(&id)).is_ok());
        applied(&core.undo());
        assert!(core.element(&counter_goal).is_some(), "setup");
        assert_eq!(finding(&core, &id).id, id);
    }
}

/// #1854: the challenged element removed with its counter goal keeps its
/// marks, as Undo brings both back.
#[test]
fn issue_1854_an_element_removed_with_its_counter_goal_keeps_its_mark() {
    let mut core = opened();
    let id = filed(&mut core, "Sn1", "The test was dry.", Doubt::Undermining);
    let pass = finding(&core, &id).pass;
    let revision = core.revision();
    let recorded = core.record_challenge(&id, None, None, None, AT, revision);
    let RecordResult::Recorded { counter_goal, .. } = recorded else {
        panic!("{recorded:?}");
    };
    assert!(done(core.mark_nothing_found("Sn1", pass.as_deref(), None, AT + 1.0)).is_ok());
    let removed = core.remove("Sn1", core.revision());
    assert!(
        matches!(&removed, EditResult::Applied { unmarked, .. } if unmarked.is_empty()),
        "{removed:?}"
    );
    assert!(core.element(&counter_goal).is_none(), "setup");
    applied(&core.undo());
    assert_eq!(core.review().map(|review| review.marks.len()), Some(1));
}
