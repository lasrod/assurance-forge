//! Challenges (the challenge round, G1; `docs/roadmap/challenge-round.md`):
//! a request's kind (CR3), a finding's kind of doubt and the agent's check
//! of it (CR4), the mark of a node challenged with nothing found and when a
//! challenge request's node is checked (CR6), and the three ways a challenge
//! ends, a recorded one open again while its counter goal is not in the
//! case (CR7), and recorded no longer once a new node takes its id (#1092).

use af_gsn::commands::Challenged;
use af_gsn::view::{View, view};
use af_review::challenge::Ending;
use af_review::{
    CHALLENGE_OPEN, Case, Change, Content, DOUBT_NEEDED, Doubt, MARK_UNKNOWN,
    NO_CHALLENGE_GUIDELINE, OUTCOME_NOT_OF_FINDING, Origin, Outcome, RECORDED_ALREADY,
    REFUTED_WITHOUT_NOTE, Refutation, RequestKind, RequestScope, Review, State, Status,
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
    <argumentElement xmi:type="sacm:ArgumentReasoning" xmi:id="S1"><name content="S1"/>
      <description xmi:id="d_S1"><content><value lang="en" content="Argue over each hazard."/></content></description>
    </argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G2"><name content="G2"/>
      <description xmi:id="d_G2"><content><value lang="en" content="Loss of braking is mitigated."/></content></description>
    </argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="A1" assertionDeclaration="assumed"><name content="A1"/>
      <description xmi:id="d_A1"><content><value lang="en" content="The road is dry."/></content></description>
    </argumentElement>
    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="Sn1"><name content="Sn1"/>
      <description xmi:id="d_Sn1"><content><value lang="en" content="Brake test report."/></content></description>
    </argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="I1" source="G2" target="G1" reasoning="S1"><name content="I1"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedContext" xmi:id="X1" source="A1" target="G1"><name content="X1"/></argumentElement>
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

fn case<'a>(document: &'a Document, view: &'a View) -> Case<'a> {
    Case {
        document,
        view,
        catalogue: catalogue(),
    }
}

/// SU.1, which the claim, strategy and evidence profiles have.
fn su1() -> Vec<String> {
    vec!["SU.1".to_owned()]
}

fn challenge(problem: &str, doubt: Option<Doubt>) -> Content {
    Content {
        guidelines: su1(),
        problem: problem.to_owned(),
        repair: Some("Show it.".to_owned()),
        doubt,
    }
}

fn code<T: std::fmt::Debug>(result: Result<T, af_review::Refusal>) -> (&'static str, Vec<String>) {
    match result {
        Ok(done) => panic!("not refused: {done:?}"),
        Err(refusal) => (refusal.code, refusal.arguments),
    }
}

fn ok<T>(result: Result<T, af_review::Refusal>) -> T {
    result.unwrap_or_else(|refusal| panic!("{refusal:?}"))
}

#[test]
fn cr4_a_finding_says_its_kind_of_doubt_and_keeps_it() {
    let document = parse();
    let shown = view(&document, "en");
    let mut review = Review::new();
    let filed = ok(review.file(
        case(&document, &shown),
        "G1",
        challenge("The brake may fade.", Some(Doubt::Rebutting)),
        Some("Ana"),
        1.0,
    ));
    assert_eq!(filed.doubt, Some(Doubt::Rebutting));
    // Edited, its kind of doubt is what the edit says, while it is open.
    ok(review.edit(
        case(&document, &shown),
        "F1",
        challenge("The brake may fade.", Some(Doubt::Undercutting)),
        2.0,
    ));
    assert_eq!(
        review.finding("F1").and_then(|finding| finding.doubt),
        Some(Doubt::Undercutting)
    );
    // A finding with none is as FI1 has it.
    ok(review.file(
        case(&document, &shown),
        "G2",
        challenge("Vague.", None),
        None,
        3.0,
    ));
    assert_eq!(review.finding("F2").and_then(|finding| finding.doubt), None);
    // Once resolved, a challenge is not made a plain finding, nor the other
    // way round: the way it ended would not fit.
    ok(review.resolve_challenge(&shown, "F1", Ending::Fixed, None, None, 4.0));
    assert_eq!(
        code(review.edit(
            case(&document, &shown),
            "F1",
            challenge("The brake may fade.", None),
            5.0
        )),
        (OUTCOME_NOT_OF_FINDING, vec!["F1".to_owned()])
    );
    ok(review.resolve("F2", None, None, 5.0));
    assert_eq!(
        code(review.edit(
            case(&document, &shown),
            "F2",
            challenge("Vague.", Some(Doubt::Undermining)),
            6.0
        ))
        .0,
        OUTCOME_NOT_OF_FINDING
    );
}

#[test]
fn cr4_an_agent_says_the_kind_of_doubt_under_a_challenge_request() {
    let document = parse();
    let shown = view(&document, "en");
    let mut review = Review::new();
    let at = case(&document, &shown);
    ok(review.ask_for(
        at,
        RequestKind::Challenge,
        RequestScope::Element,
        vec!["G1".to_owned()],
        None,
        1.0,
    ));
    // An agent's finding on a node of it, with no kind of doubt: refused.
    assert_eq!(
        code(review.file_by(
            at,
            "G1",
            challenge("Vague.", None),
            None,
            Some("Claude Code"),
            2.0
        )),
        (DOUBT_NEEDED, vec!["R1".to_owned()])
    );
    assert!(review.findings().is_empty());
    // With one, taken; a person's is taken either way; and an agent's on a
    // node the request does not name is not this check's.
    ok(review.file_by(
        at,
        "G1",
        challenge("The brake may fade.", Some(Doubt::Rebutting)),
        None,
        Some("Claude Code"),
        3.0,
    ));
    ok(review.file(at, "G1", challenge("Vague.", None), None, 4.0));
    ok(review.file_by(
        at,
        "G2",
        challenge("Vague.", None),
        None,
        Some("Claude Code"),
        5.0,
    ));
    // Under a review request, an agent's finding needs none.
    ok(review.ask(at, RequestScope::Element, vec!["G1".to_owned()], None, 6.0));
    ok(review.file_by(
        at,
        "G1",
        challenge("Vague.", None),
        None,
        Some("Claude Code"),
        7.0,
    ));
    assert_eq!(review.findings().len(), 4);
}

#[test]
fn cr3_a_request_is_of_a_review_or_a_challenge_one_active_at_a_time() {
    let document = parse();
    let shown = view(&document, "en");
    let mut review = Review::new();
    let at = case(&document, &shown);
    ok(review.ask(at, RequestScope::Element, vec!["G1".to_owned()], None, 1.0));
    assert_eq!(review.requests()[0].kind, RequestKind::Review);
    ok(review.ask_for(
        at,
        RequestKind::Challenge,
        RequestScope::Branch,
        vec!["G1".to_owned(), "S1".to_owned()],
        None,
        2.0,
    ));
    assert_eq!(
        review.active_request().map(|request| request.kind),
        Some(RequestKind::Challenge)
    );
    assert_eq!(review.requests().len(), 2);
    // A request kept before CR3 has no kind, and is a review's.
    let kept: af_review::Request = serde_json::from_str(
        r#"{"id":"R1","scope":"element","nodes":["G1"],"by":null,"at":1.0,"status":{"status":"active"}}"#,
    )
    .unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(kept.kind, RequestKind::Review);
    let written = serde_json::to_value(&review.requests()[0]).unwrap_or_default();
    assert!(written.get("kind").is_none(), "{written}");
}

#[test]
fn cr6_a_node_challenged_with_nothing_found_is_marked_so() {
    let mut session = Session::new(parse(), 1);
    let shown = view(session.document(), "en");
    let mut review = Review::new();
    let at = case(session.document(), &shown);
    // Claims, strategies and evidence have SU.1; so, since SCCG 0.12.0,
    // does an assumption's profile (#1024).
    for node in ["G1", "S1", "Sn1", "A1"] {
        ok(review.mark_challenged(at, node, Some("Ana"), 1.0));
    }
    assert_eq!(review.challenge_marks().len(), 4);
    assert_eq!(review.challenge_marks()[0].pass, None);
    ok(review.remove_challenge_mark("A1"));
    // Beside the pass marks, not among them.
    assert!(review.marks().is_empty());
    // A challenge filed on a node takes its mark away; while it is open the
    // node is not marked again.
    ok(review.file(
        at,
        "G1",
        challenge("The brake may fade.", Some(Doubt::Rebutting)),
        None,
        2.0,
    ));
    assert!(
        review
            .challenge_marks()
            .iter()
            .all(|mark| mark.node != "G1")
    );
    assert_eq!(
        code(review.mark_challenged(at, "G1", None, 3.0)),
        (CHALLENGE_OPEN, vec!["F1".to_owned()])
    );
    // A finding with no doubt is no challenge: it leaves the mark.
    ok(review.file(at, "S1", challenge("Vague.", None), None, 3.0));
    assert!(
        review
            .challenge_marks()
            .iter()
            .any(|mark| mark.node == "S1")
    );
    // Resolved, the node is marked again.
    ok(review.resolve_challenge(&shown, "F1", Ending::Fixed, None, None, 4.0));
    ok(review.mark_challenged(at, "G1", None, 5.0));
    // Removed by the reviewer; one not there is no mark.
    ok(review.remove_challenge_mark("Sn1"));
    assert_eq!(
        code(review.remove_challenge_mark("Sn1")),
        (MARK_UNKNOWN, vec!["Sn1".to_owned(), "challenge".to_owned()])
    );
    // Stale as a mark goes: the node's statement changed.
    let mark = review
        .challenge_marks()
        .iter()
        .find(|mark| mark.node == "G2")
        .cloned();
    assert!(mark.is_none(), "setup");
    ok(review.mark_challenged(at, "G2", None, 6.0));
    let now = view(session.document(), "en");
    if let Err(error) = session.set_text(
        &now,
        "G2",
        af_gsn::commands::TextField::Statement,
        "Loss of braking is prevented.",
        "en",
    ) {
        panic!("{error}");
    }
    let changed = view(session.document(), "en");
    let at = case(session.document(), &changed);
    let state = |review: &Review, node: &str| {
        review
            .challenge_marks()
            .iter()
            .find(|mark| mark.node == node)
            .map(|mark| review.challenge_mark_state(at, mark))
    };
    assert_eq!(
        state(&review, "G2"),
        Some(State::Stale(vec![Change::Statement]))
    );
    assert_eq!(state(&review, "G1"), Some(State::Current));
}

#[test]
fn cr6_a_challenge_requests_node_is_checked_by_a_mark_or_a_challenge_since() {
    let document = parse();
    let shown = view(&document, "en");
    let mut review = Review::new();
    let at = case(&document, &shown);
    // A mark made before the request does not check it.
    ok(review.mark_challenged(at, "Sn1", None, 1.0));
    ok(review.ask_for(
        at,
        RequestKind::Challenge,
        RequestScope::Case,
        vec![
            "G1".to_owned(),
            "S1".to_owned(),
            "G2".to_owned(),
            "Sn1".to_owned(),
        ],
        None,
        2.0,
    ));
    ok(review.mark_challenged(at, "G1", None, 3.0));
    ok(review.file(
        at,
        "S1",
        challenge(
            "The hazards may not all be listed.",
            Some(Doubt::Undercutting),
        ),
        None,
        4.0,
    ));
    // A finding with no doubt is no challenge.
    ok(review.file(at, "G2", challenge("Vague.", None), None, 5.0));
    let request = review
        .active_request()
        .cloned()
        .unwrap_or_else(|| panic!("R1"));
    let checked: Vec<bool> = request
        .nodes
        .iter()
        .map(|node| review.challenge_checked(&request, node))
        .collect();
    assert_eq!(checked, [true, true, false, false]);
    // A review request's nodes are checked by their passes, not this.
    ok(review.ask(at, RequestScope::Element, vec!["G1".to_owned()], None, 6.0));
    ok(review.mark_challenged(at, "G1", None, 7.0));
    let asked = review
        .active_request()
        .cloned()
        .unwrap_or_else(|| panic!("R2"));
    assert!(!review.challenge_checked(&asked, "G1"));
}

#[test]
fn cr7_a_challenge_ends_fixed_or_refuted_with_a_reason() {
    let document = parse();
    let shown = view(&document, "en");
    let mut review = Review::new();
    let at = case(&document, &shown);
    ok(review.file(
        at,
        "G1",
        challenge("The brake may fade.", Some(Doubt::Rebutting)),
        None,
        1.0,
    ));
    ok(review.file(at, "G2", challenge("Vague.", None), None, 2.0));
    // A challenge is not resolved as a plain finding is: it asks which way.
    assert_eq!(
        code(review.resolve("F1", Some("Bo"), Some("Done."), 3.0)),
        (OUTCOME_NOT_OF_FINDING, vec!["F1".to_owned()])
    );
    // Nor a plain finding as a challenge.
    assert_eq!(
        code(review.resolve_challenge(&shown, "F2", Ending::Fixed, None, None, 3.0)).0,
        OUTCOME_NOT_OF_FINDING
    );
    // A refutation without a reason is a doubt set aside, not eliminated.
    for note in [None, Some("  ")] {
        assert_eq!(
            code(review.resolve_challenge(&shown, "F1", Ending::Refuted, Some("Bo"), note, 3.0)),
            (REFUTED_WITHOUT_NOTE, vec!["F1".to_owned()])
        );
    }
    assert_eq!(
        review.finding("F1").map(|f| f.status.clone()),
        Some(Status::Open)
    );
    ok(review.resolve_challenge(
        &shown,
        "F1",
        Ending::Refuted,
        Some("Bo"),
        Some("Fade is tested at 300 °C."),
        4.0,
    ));
    assert_eq!(
        review.finding("F1").map(|finding| finding.status.clone()),
        Some(Status::Resolved {
            at: 4.0,
            by: Some("Bo".to_owned()),
            note: Some("Fade is tested at 300 °C.".to_owned()),
            outcome: Some(Outcome::REFUTED),
            together: None,
        })
    );
    // Fixed needs no note.
    ok(review.reopen_in(at, "F1"));
    ok(review.resolve_challenge(&shown, "F1", Ending::Fixed, None, None, 5.0));
    assert!(matches!(
        review.finding("F1").map(|finding| &finding.status),
        Some(Status::Resolved {
            outcome: Some(Outcome::FIXED),
            ..
        })
    ));
}

#[test]
fn cr7_a_proposal_that_answers_a_challenge_resolves_it_as_fixed() {
    let mut session = Session::new(parse(), 1);
    let mut review = Review::new();
    {
        let shown = view(session.document(), "en");
        let at = case(session.document(), &shown);
        ok(review.file(
            at,
            "G1",
            challenge("The brake may fade.", Some(Doubt::Rebutting)),
            None,
            1.0,
        ));
        ok(review.file(at, "G2", challenge("Vague.", None), None, 1.5));
    }
    for (finding, text, at) in [
        ("F1", "The brake is safe when hot.", 2.0),
        ("F2", "No loss.", 4.0),
    ] {
        let id = ok(review.start(session.document(), Some(finding), None, at))
            .id
            .clone();
        let mut copy = Session::unbounded(session.document().clone(), session.revision());
        let now = view(copy.document(), "en");
        let node = if finding == "F1" { "G1" } else { "G2" };
        if let Err(error) = copy.set_text(
            &now,
            node,
            af_gsn::commands::TextField::Statement,
            text,
            "en",
        ) {
            panic!("{error}");
        }
        ok(review.record(copy.steps()));
        ok(review.close(session.document(), copy.document(), at));
        ok(review.accept(&id, &mut session, "en", Some("Accepted."), None, at + 1.0));
    }
    let outcome = |id: &str| match review.finding(id).map(|finding| &finding.status) {
        Some(Status::Resolved { outcome, .. }) => outcome.clone(),
        other => panic!("{other:?}"),
    };
    assert_eq!(outcome("F1"), Some(Outcome::FIXED));
    // A finding with no doubt is resolved as before.
    assert_eq!(outcome("F2"), None);
}

#[test]
fn cr7_a_recorded_challenge_is_open_again_while_its_counter_goal_is_gone() {
    let mut session = Session::new(parse(), 1);
    let mut review = Review::new();
    let before = view(session.document(), "en");
    ok(review.file(
        case(session.document(), &before),
        "S1",
        challenge(
            "The hazards may not all be listed.",
            Some(Doubt::Undercutting),
        ),
        None,
        1.0,
    ));
    ok(review.file(
        case(session.document(), &before),
        "G2",
        challenge("Vague.", None),
        None,
        1.5,
    ));
    // A finding with no doubt is not recorded.
    assert_eq!(
        code(review.recordable(&before, "F2")).0,
        OUTCOME_NOT_OF_FINDING
    );
    ok(review.recordable(&before, "F1"));
    let (added, record) = session
        .challenge_stated(
            &before,
            Challenged::Node("S1"),
            "The hazards may not all be listed.",
            "en",
        )
        .unwrap_or_else(|error| panic!("{error}"));
    ok(review.recorded(&before, "F1", &added.element, Some("Ana"), None, 2.0));
    assert!(record.created.contains(&added.element));
    let recorded = view(session.document(), "en");
    let finding = review
        .finding("F1")
        .cloned()
        .unwrap_or_else(|| panic!("F1"));
    assert_eq!(
        finding.status,
        Status::Resolved {
            at: 2.0,
            by: Some("Ana".to_owned()),
            note: None,
            outcome: Some(Outcome::Recorded {
                counter_goal: added.element.clone(),
            }),
            together: None,
        }
    );
    assert!(!finding.recorded_gone(&recorded));
    assert!(!finding.is_open_in(&recorded));
    // Recorded again while its counter goal is there: refused.
    assert_eq!(
        code(review.recordable(&recorded, "F1")),
        (
            RECORDED_ALREADY,
            vec!["F1".to_owned(), added.element.clone()]
        )
    );
    // Nor resolved another way while it is there, which would leave the
    // counter goal named by no finding.
    assert_eq!(
        code(review.resolve_challenge(&recorded, "F1", Ending::Refuted, None, Some("No."), 2.5)).0,
        RECORDED_ALREADY
    );
    // Undone, the counter goal is gone: the finding is open again, worked
    // out from the case; redone, it is recorded again.
    assert!(session.undo().is_some());
    let undone = view(session.document(), "en");
    assert!(finding.recorded_gone(&undone));
    assert!(finding.is_open_in(&undone));
    // And may be recorded again.
    ok(review.recordable(&undone, "F1"));
    assert!(session.redo().is_some());
    let redone = view(session.document(), "en");
    assert!(!finding.is_open_in(&redone));
    // A finding resolved otherwise, or open, is no recorded one gone.
    let plain = review
        .finding("F2")
        .cloned()
        .unwrap_or_else(|| panic!("F2"));
    assert!(!plain.recorded_gone(&undone));
    assert!(plain.is_open_in(&undone));
}

#[test]
fn cr8_a_refuted_challenge_recorded_in_the_case_stays_refuted() {
    let mut session = Session::new(parse(), 1);
    let mut review = Review::new();
    let before = view(session.document(), "en");
    ok(review.file(
        case(session.document(), &before),
        "G1",
        challenge("The brake may fade.", Some(Doubt::Rebutting)),
        None,
        1.0,
    ));
    ok(review.file(
        case(session.document(), &before),
        "G2",
        challenge("Vague.", None),
        None,
        1.5,
    ));
    // A refutation needs its reason, recorded or not; a finding with no
    // doubt is no challenge to refute.
    for note in [None, Some(" ")] {
        assert_eq!(
            code(review.refutable(&before, "F1", note)),
            (REFUTED_WITHOUT_NOTE, vec!["F1".to_owned()])
        );
    }
    assert_eq!(
        code(review.refutable(&before, "F2", Some("No."))).0,
        OUTCOME_NOT_OF_FINDING
    );
    ok(review.refutable(&before, "F1", Some("Fade is tested at 300 °C.")));
    let (made, _) = session
        .challenge_refuted(
            &before,
            Challenged::Node("G1"),
            "The brake may fade.",
            "Fade is tested at 300 °C.",
            "en",
        )
        .unwrap_or_else(|error| panic!("{error}"));
    let refutation = Refutation {
        counter_goal: made.counter_goal.clone(),
        countered_by: made.countered_by.clone(),
    };
    ok(review.refuted_recorded(
        &before,
        "F1",
        refutation.clone(),
        Some("Ana"),
        Some("Fade is tested at 300 °C."),
        2.0,
    ));
    let finding = review
        .finding("F1")
        .cloned()
        .unwrap_or_else(|| panic!("F1"));
    let refuted = Status::Resolved {
        at: 2.0,
        by: Some("Ana".to_owned()),
        note: Some("Fade is tested at 300 °C.".to_owned()),
        outcome: Some(Outcome::Refuted {
            recorded: Some(refutation),
        }),
        together: None,
    };
    assert_eq!(finding.status, refuted);
    let recorded = view(session.document(), "en");
    assert!(!finding.is_open_in(&recorded));
    // Recorded again, or resolved another way, while its counter goal is
    // there: refused, as a recorded one is (CR7).
    assert_eq!(
        code(review.refutable(&recorded, "F1", Some("Again."))),
        (
            RECORDED_ALREADY,
            vec!["F1".to_owned(), made.counter_goal.clone()]
        )
    );
    assert_eq!(
        code(review.resolve_challenge(&recorded, "F1", Ending::Fixed, None, None, 2.5)).0,
        RECORDED_ALREADY
    );
    // Its first counter goal deleted and the second still there: refused,
    // naming the second, which would stay named by no finding.
    let mut half = recorded.clone();
    half.nodes.retain(|node| node.id != made.counter_goal);
    assert_eq!(
        code(review.refutable(&half, "F1", Some("Again."))),
        (
            RECORDED_ALREADY,
            vec!["F1".to_owned(), made.countered_by.clone()]
        )
    );
    // Undone, the counter goals are gone, and the refutation stands: it is
    // a judgement kept in the review, not worked out from the case.
    assert!(session.undo().is_some());
    let undone = view(session.document(), "en");
    assert!(!finding.recorded_gone(&undone));
    assert!(!finding.is_open_in(&undone));
    // And it may be recorded again.
    ok(review.refutable(&undone, "F1", Some("Fade is tested at 300 °C.")));
}

#[test]
fn cr7_a_proposal_that_answers_a_challenge_open_again_resolves_it_as_fixed() {
    let mut session = Session::new(parse(), 1);
    let mut review = Review::new();
    let before = view(session.document(), "en");
    ok(review.file(
        case(session.document(), &before),
        "G1",
        challenge("The brake may fade.", Some(Doubt::Rebutting)),
        None,
        1.0,
    ));
    let (added, _) = session
        .challenge_stated(&before, Challenged::Node("G1"), "The brake may fade.", "en")
        .unwrap_or_else(|error| panic!("{error}"));
    ok(review.recorded(&before, "F1", &added.element, None, None, 2.0));
    // Undone: the counter goal is gone and the challenge open again.
    assert!(session.undo().is_some());
    let id = ok(review.start(session.document(), Some("F1"), None, 3.0))
        .id
        .clone();
    let mut copy = Session::unbounded(session.document().clone(), session.revision());
    let now = view(copy.document(), "en");
    if let Err(error) = copy.set_text(
        &now,
        "G1",
        af_gsn::commands::TextField::Statement,
        "The brake is safe when hot.",
        "en",
    ) {
        panic!("{error}");
    }
    ok(review.record(copy.steps()));
    ok(review.close(session.document(), copy.document(), 3.0));
    ok(review.accept(&id, &mut session, "en", Some("Accepted."), None, 4.0));
    match review.finding("F1").map(|finding| &finding.status) {
        Some(Status::Resolved { outcome, at, .. }) => {
            assert_eq!((outcome.clone(), *at), (Some(Outcome::FIXED), 4.0));
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn cr7_a_node_not_the_counter_goal_with_its_id_records_it_no_longer() {
    // An agent's word said before it was recorded is history; one said
    // while it was open again is live while it is open (#1092).
    for (said, kept) in [(1.5, false), (3.0, true)] {
        let mut session = Session::new(parse(), 1);
        let mut review = Review::new();
        let before = view(session.document(), "en");
        ok(review.file(
            case(session.document(), &before),
            "G2",
            challenge("It may not hold.", Some(Doubt::Rebutting)),
            None,
            1.0,
        ));
        if said < 2.0 {
            ok(review.no_longer_applies_by(
                case(session.document(), &before),
                "F1",
                "G2",
                Some("sufficiency"),
                "Gone.",
                None,
                None,
                said,
            ));
        }
        let (added, record) = session
            .challenge_stated(&before, Challenged::Node("G2"), "It may not hold.", "en")
            .unwrap_or_else(|error| panic!("{error}"));
        let counter_goal = added.element;
        review.recording("F1", [counter_goal.as_str()], record.revision);
        ok(review.recorded(&before, "F1", &counter_goal, None, None, 2.0));
        let recorded = review
            .finding("F1")
            .cloned()
            .unwrap_or_else(|| panic!("F1"));
        let there = view(session.document(), "en");
        assert!(session.undo().is_some());
        let undone = view(session.document(), "en");
        if said > 2.0 {
            ok(review.no_longer_applies_by(
                case(session.document(), &undone),
                "F1",
                "G2",
                Some("sufficiency"),
                "Gone.",
                None,
                None,
                said,
            ));
        }
        let with_word = review
            .finding("F1")
            .cloned()
            .unwrap_or_else(|| panic!("F1"));
        let revision = review.revision();
        let made = |revision: u32| {
            move |_: &str| Origin::Made {
                revision,
                restored: false,
            }
        };
        // Made by the recording, or gone: nothing changes.
        assert!(!review.retake(case(session.document(), &there), made(record.revision)));
        assert!(!review.retake(case(session.document(), &undone), made(record.revision + 5)));
        assert_eq!(review.revision(), revision);
        // Made by another change, or in the file before it was recorded:
        // open.
        for origin in [made(record.revision + 5), made(record.revision + 6)] {
            assert!(review.retake(case(session.document(), &there), origin));
            let finding = review.finding("F1").unwrap_or_else(|| panic!("F1"));
            assert_eq!(finding.status, Status::Open);
            assert_eq!(finding.no_longer_applies.is_some(), kept, "said at {said}");
            // Gone again: recorded, with the word it had.
            assert!(review.retake(case(session.document(), &undone), origin));
            assert_eq!(review.finding("F1"), Some(&with_word));
        }
        assert!(review.retake(case(session.document(), &there), |_: &str| Origin::File));
        assert_eq!(
            review.finding("F1").map(|finding| &finding.status),
            Some(&Status::Open)
        );
        // Resolved by a person since: not given back.
        ok(review.resolve_challenge(&there, "F1", Ending::Refuted, None, Some("No."), 4.0));
        let resolved = review
            .finding("F1")
            .cloned()
            .unwrap_or_else(|| panic!("F1"));
        assert!(!review.retake(case(session.document(), &undone), made(record.revision)));
        assert_eq!(review.finding("F1"), Some(&resolved));
        assert_ne!(resolved.status, recorded.status, "setup");
    }
}

#[test]
fn cr7_cr8_the_review_names_each_counter_goal_it_records_taken_or_not() {
    // The ids the core reserves so that no new node is given one (#1094):
    // a challenge recorded, both counter goals of a refutation recorded,
    // and a finding taken by a node with its id still names its own.
    let mut session = Session::new(parse(), 1);
    let mut review = Review::new();
    let before = view(session.document(), "en");
    for (node, problem) in [("G1", "The brake may fade."), ("G2", "It may not hold.")] {
        ok(review.file(
            case(session.document(), &before),
            node,
            challenge(problem, Some(Doubt::Rebutting)),
            None,
            1.0,
        ));
    }
    let nodes = review.ids_named();
    let (added, record) = session
        .challenge_stated(&before, Challenged::Node("G2"), "It may not hold.", "en")
        .unwrap_or_else(|error| panic!("{error}"));
    let counter_goal = added.element;
    review.recording("F2", [counter_goal.as_str()], record.revision);
    ok(review.recorded(&before, "F2", &counter_goal, None, None, 2.0));
    let shown = view(session.document(), "en");
    let (made, _) = session
        .challenge_refuted(
            &shown,
            Challenged::Node("G1"),
            "The brake may fade.",
            "Fade is tested.",
            "en",
        )
        .unwrap_or_else(|error| panic!("{error}"));
    let refutation = Refutation {
        counter_goal: made.counter_goal.clone(),
        countered_by: made.countered_by.clone(),
    };
    ok(review.refuted_recorded(&shown, "F1", refutation, None, Some("Fade is tested."), 3.0));
    let all = [
        counter_goal.as_str(),
        made.counter_goal.as_str(),
        made.countered_by.as_str(),
    ];
    let named = review.ids_named();
    assert_eq!(named.len(), nodes.len() + 3, "{named:?}");
    assert!(all.iter().all(|id| named.contains(*id)), "{named:?}");
    // Taken by a node the change that recorded it did not make: open, and
    // its counter goal named still.
    let there = view(session.document(), "en");
    let other = move |_: &str| Origin::Made {
        revision: record.revision + 9,
        restored: false,
    };
    assert!(review.retake(case(session.document(), &there), other));
    assert_eq!(
        review.finding("F2").map(|finding| &finding.status),
        Some(&Status::Open)
    );
    assert_eq!(review.ids_named(), named);
}

const PACKETS: &str = include_str!("../../../testdata/sacm/review-packets.sacm.xmi");

/// #1024: an Assumption, a Justification and a Context are challenged, as
/// claims, strategies and evidence are: a challenge citing SU.1, in the one
/// pass of their profiles, with each kind of doubt the challenge plan gives
/// them; marked as challenged with nothing found; checked in a challenge
/// request; and recorded in the case as a counter goal on the node (W29,
/// W31), which Undo takes back. A counter goal is still not challenged
/// (AF-REVIEW-048).
#[test]
fn issue_1024_an_assumption_justification_and_context_are_challenged_and_recorded() {
    let document = match xmi::read(
        PACKETS.as_bytes(),
        &ReadOptions::default().with_mode(Mode::Strict),
    ) {
        Ok(output) => output.into_document(),
        Err(error) => panic!("setup: {error:?}"),
    };
    let mut session = Session::new(document, 1);
    let shown = view(session.document(), "en");
    let at = case(session.document(), &shown);
    let mut review = Review::new();
    let nodes = ["A1", "J1", "C1"];
    for node in nodes {
        ok(review.mark_challenged(at, node, None, 1.0));
    }
    assert_eq!(
        code(review.mark_challenged(at, "CG1", None, 1.0)),
        (
            NO_CHALLENGE_GUIDELINE,
            vec!["CG1".to_owned(), "challenge_review".to_owned()]
        )
    );
    ok(review.ask_for(
        at,
        RequestKind::Challenge,
        RequestScope::Case,
        nodes.iter().map(|node| (*node).to_owned()).collect(),
        None,
        2.0,
    ));
    let request = review
        .active_request()
        .cloned()
        .unwrap_or_else(|| panic!("R1"));
    for (node, doubt) in [
        ("A1", Doubt::Rebutting),
        ("J1", Doubt::Undercutting),
        ("C1", Doubt::Rebutting),
    ] {
        let filed = ok(review.file(
            at,
            node,
            challenge("It may not hold.", Some(doubt)),
            None,
            3.0,
        ));
        assert_eq!(
            (filed.pass.as_deref(), filed.guidelines.clone()),
            (None, su1()),
            "{node}"
        );
        assert!(review.challenge_checked(&request, node), "{node}");
    }
    // Each recorded in the case: a counter goal on the node itself.
    for (index, node) in nodes.iter().enumerate() {
        let id = format!("F{}", index + 1);
        let before = view(session.document(), "en");
        ok(review.recordable(&before, &id));
        let (added, _) = session
            .challenge_stated(&before, Challenged::Node(node), "It may not hold.", "en")
            .unwrap_or_else(|error| panic!("{node}: {error}"));
        ok(review.recorded(&before, &id, &added.element, None, None, 4.0));
        let recorded = view(session.document(), "en");
        assert!(
            recorded
                .edges
                .iter()
                .any(|edge| edge.kind == af_gsn::view::EdgeKind::Challenge
                    && edge.from == added.element
                    && edge.to == *node),
            "{node}"
        );
        let finding = review
            .finding(&id)
            .cloned()
            .unwrap_or_else(|| panic!("{id}"));
        assert!(!finding.is_open_in(&recorded), "{node}");
        assert!(session.undo().is_some());
        assert!(
            finding.is_open_in(&view(session.document(), "en")),
            "{node}"
        );
        assert!(session.redo().is_some());
    }
}

/// #1024, from the catalogue: SCCG 0.12.0 gives an Assumption's, a
/// Justification's and a Context's profile SU.1 itself, once, so they are
/// challenged; a counter goal's has none. The application no longer adds
/// it (#1397, G4): a catalogue whose profile lacks it leaves the role
/// unchallenged, the profile as published.
#[test]
fn issue_1024_su1_is_the_catalogues_in_the_profiles_a_challenge_reaches() {
    use af_review::challenged;
    use af_sccg::{Role, profile_of};
    let built_in = catalogue();
    for role in [Role::Assumption, Role::Justification, Role::Context] {
        assert!(challenged(built_in, role), "{role:?}");
        let profile = profile_of(built_in, role).unwrap_or_else(|| panic!("{role:?}"));
        assert_eq!(
            profile
                .guideline_ids
                .iter()
                .filter(|id| *id == "SU.1")
                .count(),
            1,
            "{role:?}"
        );
    }
    assert!(!challenged(built_in, Role::Challenge));
    // A catalogue whose assumption profile leaves SU.1 out, as 0.11.0's did.
    let mut json: serde_json::Value =
        serde_json::from_str(af_sccg::built_in_source()).unwrap_or_else(|error| panic!("{error}"));
    let assumption = json["review_profiles"]
        .as_array_mut()
        .and_then(|profiles| {
            profiles
                .iter_mut()
                .find(|profile| profile["id"] == "assumption_review")
        })
        .unwrap_or_else(|| panic!("assumption_review"));
    if let Some(ids) = assumption["guideline_ids"].as_array_mut() {
        ids.retain(|id| id != "SU.1");
    }
    let without = af_sccg::read(&json.to_string()).unwrap_or_else(|error| panic!("{error:?}"));
    assert!(!challenged(&without, Role::Assumption));
    assert!(challenged(&without, Role::Context));
    let profile = profile_of(&without, Role::Assumption).unwrap_or_else(|| panic!("assumption"));
    assert!(!profile.guideline_ids.iter().any(|id| id == "SU.1"));
    assert!(profile.review_passes.is_empty());
}

/// #1753: a counter goal Redo brings back stands for its challenge, opened
/// again meanwhile; a node another change made with its id does not.
#[test]
fn issue_1753_only_its_own_counter_goal_stands_for_a_challenge_opened_again() {
    let mut session = Session::new(parse(), 1);
    let mut review = Review::new();
    let before = view(session.document(), "en");
    ok(review.file(
        case(session.document(), &before),
        "G2",
        challenge("It may not hold.", Some(Doubt::Rebutting)),
        None,
        1.0,
    ));
    let (added, record) = session
        .challenge_stated(&before, Challenged::Node("G2"), "It may not hold.", "en")
        .unwrap_or_else(|error| panic!("{error}"));
    review.recording("F1", [added.element.as_str()], record.revision);
    ok(review.recorded(&before, "F1", &added.element, None, None, 2.0));
    let there = view(session.document(), "en");
    let stands = (
        "AF-REVIEW-051",
        vec!["F1".to_owned(), added.element.clone()],
    );
    assert_eq!(
        code(review.reopen_in(case(session.document(), &there), "F1")),
        stands
    );
    assert!(session.undo().is_some());
    let undone = view(session.document(), "en");
    ok(review.reopen_in(case(session.document(), &undone), "F1"));

    let made = |revision: u32| {
        move |_: &str| Origin::Made {
            revision,
            restored: false,
        }
    };
    // Another change made a node with its id, or the file held it before it
    // was recorded.
    review.retake(case(session.document(), &there), made(record.revision + 5));
    ok(review.recordable(&there, "F1"));
    review.retake(case(session.document(), &there), |_: &str| Origin::File);
    ok(review.recordable(&there, "F1"));
    // Its own, by the change that made it.
    review.retake(case(session.document(), &there), made(record.revision));
    assert_eq!(code(review.recordable(&there, "F1")), stands);
    review.retake(case(session.document(), &undone), made(record.revision));
    ok(review.recordable(&undone, "F1"));

    // Another review's finding with its id is another.
    let mut other = Review::new();
    ok(other.file(
        case(session.document(), &undone),
        "G1",
        challenge("The brake may fade.", Some(Doubt::Rebutting)),
        None,
        9.0,
    ));
    review.replace(other, session.document());
    review.retake(case(session.document(), &there), made(record.revision));
    ok(review.recordable(&there, "F1"));
}

/// #1854: a finding removed comes back with its own counter goal, not with
/// a node another change made, or the file held, with that id.
#[test]
fn issue_1854_only_its_own_counter_goal_brings_a_removed_finding_back() {
    let mut session = Session::new(parse(), 1);
    let mut review = Review::new();
    let before = view(session.document(), "en");
    ok(review.file(
        case(session.document(), &before),
        "G2",
        challenge("It may not hold.", Some(Doubt::Rebutting)),
        None,
        1.0,
    ));
    let (added, record) = session
        .challenge_stated(&before, Challenged::Node("G2"), "It may not hold.", "en")
        .unwrap_or_else(|error| panic!("{error}"));
    review.recording("F1", [added.element.as_str()], record.revision);
    ok(review.recorded(&before, "F1", &added.element, None, None, 2.0));
    let there = view(session.document(), "en");
    let document = session.document().clone();
    assert!(review.remove_in(&before, "F1").is_ok());

    let made = |revision: u32| {
        move |_: &str| Origin::Made {
            revision,
            restored: false,
        }
    };
    assert!(!review.retake(case(&document, &there), made(record.revision + 5)));
    assert!(!review.retake(case(&document, &there), |_: &str| Origin::File));
    assert!(review.findings().is_empty());
    assert!(review.retake(case(&document, &there), made(record.revision)));
    assert_eq!(review.findings().len(), 1);
    // Another review read in its place has none to give back.
    assert!(review.remove_in(&before, "F1").is_ok());
    review.replace(Review::new(), &document);
    assert!(!review.retake(case(&document, &there), made(record.revision)));
    assert!(review.findings().is_empty());
}
