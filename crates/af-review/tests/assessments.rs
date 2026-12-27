//! Per-guideline assessments (D3 of the SCCG 0.12 plan, L6c): each code
//! recorded and refused as the core says, a finding as its guideline's
//! assessment, the pass mark as the shorthand for `no_finding`, when a pass
//! is completed and when it is clean, and staleness as a mark's.

use af_gsn::commands::TextField;
use af_gsn::view::{View, view};
use af_review::{
    Assess, Assessed, AssessmentCode, Case, Change, Content, PassCoverage, Refusal, Review, State,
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

fn parse(text: &str) -> Document {
    match xmi::read(
        text.as_bytes(),
        &ReadOptions::default().with_mode(Mode::Strict),
    ) {
        Ok(output) => output.into_document(),
        Err(error) => panic!("setup: {error:?}"),
    }
}

fn catalogue() -> &'static Catalogue {
    built_in().unwrap_or_else(|error| panic!("{error:?}"))
}

/// The id and guideline ids of `profile`'s pass `index`.
fn pass_of(profile: &str, index: usize) -> (String, Vec<String>) {
    let profile = catalogue()
        .review_profiles
        .iter()
        .find(|each| each.id == profile)
        .unwrap_or_else(|| panic!("no profile {profile}"));
    let pass = &profile.review_passes[index];
    (pass.id.clone(), pass.guideline_ids.clone())
}

struct Held {
    document: Document,
    view: View,
}

impl Held {
    fn new(document: Document) -> Self {
        let view = view(&document, "en");
        Self { document, view }
    }

    fn case(&self) -> Case<'_> {
        Case {
            document: &self.document,
            view: &self.view,
            catalogue: catalogue(),
        }
    }
}

fn no_finding(guideline: &str) -> Assess {
    Assess {
        guideline: guideline.to_owned(),
        code: "no_finding".to_owned(),
        ..Assess::default()
    }
}

fn cannot_judge(guideline: &str) -> Assess {
    Assess {
        guideline: guideline.to_owned(),
        code: "cannot_judge".to_owned(),
        package: Some("DIRECT_CONTEXT".to_owned()),
        reason: Some("31 contexts, 20 sent.".to_owned()),
    }
}

fn code_of(result: Result<(), Refusal>) -> (String, Vec<String>) {
    match result {
        Ok(()) => panic!("assessed"),
        Err(refusal) => (refusal.code.to_owned(), refusal.arguments),
    }
}

fn pass_coverage(review: &Review, held: &Held, node: &str, pass: &str) -> PassCoverage {
    review
        .coverage(held.case(), node)
        .unwrap_or_else(|| panic!("no coverage of {node}"))
        .into_iter()
        .find(|each| each.pass.as_deref() == Some(pass))
        .unwrap_or_else(|| panic!("no pass {pass}"))
}

#[test]
fn d3_each_code_is_recorded_with_its_package_for_cannot_judge() {
    let held = Held::new(parse(CASE));
    let mut review = Review::new();
    let (pass, ids) = pass_of("claim_review", 0);
    let asked = vec![
        no_finding(&ids[0]),
        Assess {
            guideline: ids[1].clone(),
            code: "not_applicable".to_owned(),
            ..Assess::default()
        },
        cannot_judge(&ids[2]),
    ];
    review
        .assess_by(held.case(), "G1", &asked, Some("Ada"), Some("Claude"), 5.0)
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    let made = review.assessments();
    assert_eq!(made.len(), 3);
    assert!(made.iter().all(|each| each.pass.as_deref() == Some(&pass)));
    assert_eq!(made[0].code, AssessmentCode::NoFinding);
    assert_eq!(made[1].code, AssessmentCode::NotApplicable);
    assert_eq!(made[2].code, AssessmentCode::CannotJudge);
    let stopped = made[2].cannot_judge.as_ref().map(|each| {
        (
            each.package.as_str(),
            each.state.as_deref(),
            each.reason.as_deref(),
        )
    });
    assert_eq!(
        stopped,
        Some(("DIRECT_CONTEXT", None, Some("31 contexts, 20 sent.")))
    );
    assert!(made[0].cannot_judge.is_none());
    assert_eq!(made[0].client.as_deref(), Some("Claude"));
    assert_eq!(made[0].by.as_deref(), Some("Ada"));
    assert_eq!(made[0].sccg_version, catalogue().sccg_version);
    assert_eq!(review.revision(), 1);
    assert!(!review.is_empty());

    // Assessed again, the new one takes its place.
    review
        .assess(held.case(), "G1", &[no_finding(&ids[2])], None, 6.0)
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    assert_eq!(review.assessments().len(), 3);
    let again = review
        .assessments()
        .iter()
        .find(|each| each.guideline == ids[2]);
    assert_eq!(again.map(|each| each.code), Some(AssessmentCode::NoFinding));
    assert!(again.is_some_and(|each| each.cannot_judge.is_none()));

    // Removed, and removed again.
    assert!(review.remove_assessment("G1", &ids[2]).is_ok());
    assert_eq!(review.assessments().len(), 2);
    assert_eq!(
        review
            .remove_assessment("G1", &ids[2])
            .map(|_| ())
            .err()
            .map(|refusal| refusal.code),
        Some("AF-REVIEW-072")
    );
}

#[test]
fn d3_each_refusal_fires_and_nothing_is_assessed() {
    let held = Held::new(parse(CASE));
    let mut review = Review::new();
    let (_, ids) = pass_of("claim_review", 0);
    let mut assess = |asked: Vec<Assess>| review.assess(held.case(), "G1", &asked, None, 1.0);
    assert_eq!(code_of(assess(Vec::new())).0, "AF-REVIEW-074");
    // `finding` is a finding filed, and an unknown code is no code.
    for code in ["finding", "clean", ""] {
        let asked = Assess {
            guideline: ids[0].clone(),
            code: code.to_owned(),
            ..Assess::default()
        };
        assert_eq!(
            code_of(assess(vec![asked])),
            ("AF-REVIEW-068".to_owned(), vec![code.to_owned()])
        );
    }
    // cannot_judge names its package and reason; no other code does.
    let mut bare = cannot_judge(&ids[0]);
    bare.reason = None;
    assert_eq!(
        code_of(assess(vec![bare])),
        ("AF-REVIEW-069".to_owned(), vec![ids[0].clone()])
    );
    let mut with = no_finding(&ids[0]);
    with.package = Some("DIRECT_CONTEXT".to_owned());
    assert_eq!(code_of(assess(vec![with])).0, "AF-REVIEW-069");
    let mut unknown = cannot_judge(&ids[0]);
    unknown.package = Some("NO_SUCH".to_owned());
    assert_eq!(
        code_of(assess(vec![unknown])),
        ("AF-REVIEW-070".to_owned(), vec!["NO_SUCH".to_owned()])
    );
    let mut state = cannot_judge(&ids[0]);
    state.package = Some("SELECTED_CLAIM".to_owned());
    assert_eq!(code_of(assess(vec![state])).0, "AF-REVIEW-070");
    // Twice in one call; a guideline not the node's; one unknown.
    assert_eq!(
        code_of(assess(vec![no_finding(&ids[0]), no_finding(&ids[0])])),
        ("AF-REVIEW-073".to_owned(), vec![ids[0].clone()])
    );
    let evidence_only = catalogue()
        .review_profiles
        .iter()
        .find(|each| each.id == "evidence_review")
        .and_then(|profile| {
            profile.guideline_ids.iter().find(|id| {
                !catalogue()
                    .review_profiles
                    .iter()
                    .find(|each| each.id == "claim_review")
                    .is_some_and(|claim| claim.guideline_ids.contains(id))
            })
        })
        .cloned()
        .unwrap_or_else(|| panic!("setup: an evidence guideline a claim has not"));
    assert_eq!(
        code_of(assess(vec![no_finding(&evidence_only)])).0,
        "AF-REVIEW-005"
    );
    assert_eq!(code_of(assess(vec![no_finding("XX.9")])).0, "AF-REVIEW-003");
    // One refused, none assessed.
    let mut late = cannot_judge(&ids[1]);
    late.package = None;
    assert_eq!(
        code_of(assess(vec![no_finding(&ids[0]), late])).0,
        "AF-REVIEW-069"
    );
    assert!(review.assessments().is_empty());
    assert_eq!(review.revision(), 0);
    // A node with no profile, and none in the case.
    assert_eq!(
        code_of(review.assess(held.case(), "I1", &[no_finding(&ids[0])], None, 1.0)).0,
        "AF-REVIEW-001"
    );
    assert_eq!(
        code_of(review.assess(held.case(), "G7", &[no_finding(&ids[0])], None, 1.0)).0,
        "AF-REVIEW-001"
    );
}

#[test]
fn d3_a_finding_is_its_guidelines_assessment() {
    let held = Held::new(parse(CASE));
    let mut review = Review::new();
    let (pass, ids) = pass_of("claim_review", 0);
    review
        .assess(held.case(), "G1", &[no_finding(&ids[0])], None, 1.0)
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    let filed = review
        .file(
            held.case(),
            "G1",
            Content {
                guidelines: vec![ids[0].clone()],
                problem: "Vague.".to_owned(),
                repair: None,
                doubt: None,
            },
            None,
            2.0,
        )
        .map(|finding| finding.id.clone())
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    // The filing takes the earlier no_finding's place.
    assert!(review.assessments().is_empty());
    let covered = pass_coverage(&review, &held, "G1", &pass);
    assert_eq!(covered.guidelines[0].assessed, Some(Assessed::Finding));
    assert_eq!(covered.assessed(), 1);
    // While it is open, the guideline is not assessed otherwise.
    assert_eq!(
        code_of(review.assess(held.case(), "G1", &[cannot_judge(&ids[0])], None, 3.0)),
        (
            "AF-REVIEW-071".to_owned(),
            vec![ids[0].clone(), filed.clone()]
        )
    );
    // Resolved, it is not: the guideline may be assessed again.
    review
        .resolve(&filed, None, None, 4.0)
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    let covered = pass_coverage(&review, &held, "G1", &pass);
    assert_eq!(covered.guidelines[0].assessed, None);
    assert!(
        review
            .assess(held.case(), "G1", &[no_finding(&ids[0])], None, 5.0)
            .is_ok()
    );
}

#[test]
fn d3_nothing_found_is_no_finding_on_every_guideline_of_the_pass() {
    let held = Held::new(parse(CASE));
    let mut review = Review::new();
    let (pass, ids) = pass_of("claim_review", 0);
    review
        .mark_nothing_found(held.case(), "G1", Some(&pass), None, 1.0)
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    let covered = pass_coverage(&review, &held, "G1", &pass);
    assert_eq!(covered.guidelines.len(), ids.len());
    assert!(
        covered
            .guidelines
            .iter()
            .all(|each| each.assessed == Some(Assessed::NoFinding)),
        "{covered:?}"
    );
    assert!(covered.completed());
    assert!(covered.clean());
    // The other passes are not marked.
    let coverage = review.coverage(held.case(), "G1").unwrap_or_default();
    assert!(
        coverage
            .iter()
            .filter(|each| each.pass.as_deref() != Some(&pass))
            .all(|each| each.assessed() == 0)
    );
    // A guideline assessed on its own stands as assessed: cannot_judge is
    // never made clean by the mark.
    review
        .assess(held.case(), "G1", &[cannot_judge(&ids[1])], None, 2.0)
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    let covered = pass_coverage(&review, &held, "G1", &pass);
    assert_eq!(covered.guidelines[1].assessed, Some(Assessed::CannotJudge));
    assert!(covered.completed());
    assert!(!covered.clean());
}

#[test]
fn d3_a_pass_completes_only_with_every_guideline_assessed_and_cannot_judge_is_never_clean() {
    let held = Held::new(parse(CASE));
    let mut review = Review::new();
    let (pass, ids) = pass_of("claim_review", 0);
    assert!(ids.len() > 2, "setup: a pass of several guidelines");
    let empty = pass_coverage(&review, &held, "G1", &pass);
    assert_eq!((empty.assessed(), empty.completed()), (0, false));
    // All but the last: not completed, so not clean.
    let most: Vec<Assess> = ids[..ids.len() - 1]
        .iter()
        .map(|id| no_finding(id))
        .collect();
    review
        .assess(held.case(), "G1", &most, None, 1.0)
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    let covered = pass_coverage(&review, &held, "G1", &pass);
    assert_eq!(covered.assessed(), ids.len() - 1);
    assert!(!covered.completed());
    assert!(!covered.clean());
    // The last cannot be judged: completed, not clean.
    let last = &ids[ids.len() - 1];
    review
        .assess(held.case(), "G1", &[cannot_judge(last)], None, 2.0)
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    let covered = pass_coverage(&review, &held, "G1", &pass);
    assert!(covered.completed());
    assert!(!covered.clean());
    // Judged, not applicable: completed and clean.
    let not_applicable = Assess {
        guideline: last.clone(),
        code: "not_applicable".to_owned(),
        ..Assess::default()
    };
    review
        .assess(held.case(), "G1", &[not_applicable], None, 3.0)
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    let covered = pass_coverage(&review, &held, "G1", &pass);
    assert!(covered.completed());
    assert!(covered.clean());
    // A finding: completed, not clean.
    review
        .file(
            held.case(),
            "G1",
            Content {
                guidelines: vec![ids[0].clone()],
                problem: "Vague.".to_owned(),
                repair: None,
                doubt: None,
            },
            None,
            4.0,
        )
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    let covered = pass_coverage(&review, &held, "G1", &pass);
    assert!(covered.completed());
    assert!(!covered.clean());
    // Each node with something filed is in the batch, with its profile.
    let all = review.coverages(held.case(), &["G2".to_owned()]);
    let named: Vec<(&str, &str)> = all
        .iter()
        .map(|(node, profile, _)| (node.as_str(), profile.as_str()))
        .collect();
    assert_eq!(named, vec![("G1", "claim_review"), ("G2", "claim_review")]);
    assert_eq!(
        all[0].2,
        review.coverage(held.case(), "G1").unwrap_or_default()
    );
}

#[test]
fn d3_an_assessment_goes_stale_with_its_node_and_assesses_nothing_then() {
    let document = parse(CASE);
    let mut session = Session::new(document, 1);
    let mut review = Review::new();
    let (pass, ids) = pass_of("claim_review", 0);
    {
        let held = Held::new(session.document().clone());
        review
            .assess(held.case(), "G1", &[cannot_judge(&ids[0])], None, 1.0)
            .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    }
    let state = |session: &Session, review: &Review| {
        let held = Held::new(session.document().clone());
        let assessment = &review.assessments()[0];
        (
            review.assessment_state(held.case(), assessment),
            pass_coverage(review, &held, "G1", &pass).guidelines[0].assessed,
        )
    };
    assert_eq!(
        state(&session, &review),
        (State::Current, Some(Assessed::CannotJudge))
    );
    let at = view(session.document(), "en");
    session
        .set_text(
            &at,
            "G1",
            TextField::Statement,
            "The brake is safe enough.",
            "en",
        )
        .unwrap_or_else(|error| panic!("{error:?}"));
    assert_eq!(
        state(&session, &review),
        (State::Stale(vec![Change::Statement]), None)
    );
    assert!(session.undo().is_some());
    assert_eq!(
        state(&session, &review),
        (State::Current, Some(Assessed::CannotJudge))
    );
}

/// The brake case after G1's statement is changed.
fn changed(session: &mut Session) -> Held {
    let at = view(session.document(), "en");
    session
        .set_text(
            &at,
            "G1",
            TextField::Statement,
            "The brake is safe enough.",
            "en",
        )
        .unwrap_or_else(|error| panic!("{error:?}"));
    Held::new(session.document().clone())
}

#[test]
fn d3_a_pass_marked_again_drops_what_was_assessed_of_the_node_before() {
    let mut session = Session::new(parse(CASE), 1);
    let mut review = Review::new();
    let (pass, ids) = pass_of("claim_review", 0);
    let (_, others) = pass_of("claim_review", 1);
    let before = Held::new(session.document().clone());
    let asked = [
        no_finding(&ids[0]),
        cannot_judge(&ids[1]),
        no_finding(&others[0]),
    ];
    review
        .assess(before.case(), "G1", &asked, None, 1.0)
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    let now = changed(&mut session);
    review
        .mark_nothing_found(now.case(), "G1", Some(&pass), None, 2.0)
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    // The other pass is not reviewed again: what was assessed of it stays.
    let left: Vec<&str> = review
        .assessments()
        .iter()
        .map(|each| each.guideline.as_str())
        .collect();
    assert_eq!(left, vec![others[0].as_str()]);
    assert!(pass_coverage(&review, &now, "G1", &pass).clean());
}

#[test]
fn d3_a_pass_assessed_again_drops_the_mark_of_the_node_before() {
    let mut session = Session::new(parse(CASE), 1);
    let mut review = Review::new();
    let (pass, ids) = pass_of("claim_review", 0);
    let before = Held::new(session.document().clone());
    review
        .mark_nothing_found(before.case(), "G1", Some(&pass), None, 1.0)
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    let now = changed(&mut session);
    let asked: Vec<Assess> = ids.iter().map(|id| no_finding(id)).collect();
    review
        .assess(now.case(), "G1", &asked[1..], None, 2.0)
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    assert_eq!(review.marks().len(), 1, "not the whole pass yet");
    review
        .assess(now.case(), "G1", &asked[..1], None, 3.0)
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    assert!(review.marks().is_empty());
    assert_eq!(review.assessments().len(), ids.len());
}

#[test]
fn d3_a_pass_assessed_with_no_mark_is_set_back_whole() {
    let held = Held::new(parse(CASE));
    let mut review = Review::new();
    let (pass, ids) = pass_of("claim_review", 0);
    let (_, others) = pass_of("claim_review", 1);
    let asked = [
        no_finding(&ids[0]),
        cannot_judge(&ids[1]),
        no_finding(&others[0]),
    ];
    review
        .assess(held.case(), "G1", &asked, None, 1.0)
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    assert_eq!(review.assessed_passes().len(), 2);
    review
        .mark_nothing_found(held.case(), "G1", Some(&pass), None, 2.0)
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    assert_eq!(
        review.assessed_passes().len(),
        1,
        "a marked pass is its mark"
    );
    // The mark first, then what was assessed of the pass, then nothing.
    assert_eq!(review.remove_mark("G1", Some(&pass)), Ok(()));
    assert_eq!(review.assessments().len(), 3);
    assert_eq!(review.remove_mark("G1", Some(&pass)), Ok(()));
    assert_eq!(review.assessments().len(), 1);
    assert!(review.remove_mark("G1", Some(&pass)).is_err());
    assert_eq!(review.assessments().len(), 1);
}

/// #1834: each guideline is judged from the packet of the filing that says
/// how it stands, in whichever order they came; packets that differ in their
/// history alone are recorded apart, and are the same data.
#[test]
fn a_guideline_is_judged_from_the_packet_of_the_filing_it_stands_by() {
    use af_review::availability::Snapshot;
    let held = Held::new(parse(CASE));
    let (pass, ids) = pass_of("claim_review", 0);
    let snapshot = |letter: &str, history: &str| Snapshot {
        number: 0,
        node: "G1".to_owned(),
        profile: "claim_review".to_owned(),
        sccg_version: catalogue().sccg_version.clone(),
        digest: letter.repeat(64),
        package_availability: serde_json::from_value(
            serde_json::json!({ "CHANGE_HISTORY": { "state": history } }),
        )
        .unwrap_or_else(|error| panic!("{error}")),
        not_performed: None,
    };
    let assess = |review: &mut Review, of: Snapshot| {
        review
            .assess_by(
                held.case(),
                "G1",
                &[no_finding(&ids[0])],
                None,
                Some("C"),
                5.0,
            )
            .unwrap_or_else(|refusal| panic!("{refusal:?}"));
        review.record_packet_of_assessments(of, &ids[..1]);
    };
    let mark = |review: &mut Review, of: Snapshot| {
        review
            .mark_nothing_found_by(held.case(), "G1", Some(&pass), None, Some("C"), 5.0)
            .unwrap_or_else(|refusal| panic!("{refusal:?}"));
        review.record_packet_of_mark(of, Some(&pass));
    };
    let judged = |review: &Review| {
        let passes = review.coverage(held.case(), "G1").unwrap_or_default();
        let packets: Vec<u32> = passes[0].packets.iter().copied().collect();
        (packets, review.packet_data().differ(&passes))
    };
    let mut review = Review::new();
    assess(&mut review, snapshot("a", "empty"));
    mark(&mut review, snapshot("b", "empty"));
    assert_eq!(judged(&review), (vec![1, 2], true));
    // The guideline assessed again from the packet of the rest.
    assess(&mut review, snapshot("b", "empty"));
    assert_eq!(judged(&review), (vec![2], false));

    let mut review = Review::new();
    mark(&mut review, snapshot("a", "empty"));
    assess(&mut review, snapshot("b", "empty"));
    assert_eq!(judged(&review), (vec![1, 2], true));

    let mut review = Review::new();
    mark(&mut review, snapshot("a", "empty"));
    assess(&mut review, snapshot("a", "available"));
    assert_eq!(judged(&review), (vec![1, 2], false));
}
