//! Findings (milestone 4, step 1, G1): filing checked against the catalogue
//! and the node's profile with a code for each refusal (FI2, FI3), editing,
//! resolving, removing, and a finding's state against the case as it is
//! (FI4), undo included.

use af_gsn::commands::TextField;
use af_gsn::view::{View, view};
use af_review::{Assessed, Case, Change, Content, Finding, Looked, Refusal, Review, State, Status};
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
      <description xmi:id="d_G1"><content><value lang="en" content="The brake is safe."/><value lang="ja" content="ブレーキは安全である。"/></content></description>
    </argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G2"><name content="G2"/>
      <description xmi:id="d_G2"><content><value lang="en" content="Loss of braking is mitigated."/></content></description>
    </argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G9" assertionDeclaration="asCited"><name content="G9"/></argumentElement>
    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="Sn1"><name content="Sn1"/>
      <description xmi:id="d_Sn1"><content><value lang="en" content="Brake test report."/></content></description>
    </argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="I1" source="G2 G9" target="G1"><name content="I1"/></argumentElement>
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

/// The guideline ids of `profile`'s pass `index`, or of the profile itself
/// when `index` is `None`.
fn guidelines_of(profile: &str, index: Option<usize>) -> Vec<String> {
    let profile = catalogue()
        .review_profiles
        .iter()
        .find(|each| each.id == profile)
        .unwrap_or_else(|| panic!("no profile {profile}"));
    match index {
        Some(index) => profile.review_passes[index].guideline_ids.clone(),
        None => profile.guideline_ids.clone(),
    }
}

/// A case: its document and its view, held together.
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

fn content(guidelines: &[String], problem: &str) -> Content {
    Content {
        guidelines: guidelines.to_vec(),
        problem: problem.to_owned(),
        repair: None,
        doubt: None,
    }
}

fn file(
    review: &mut Review,
    held: &Held,
    node: &str,
    guidelines: &[String],
) -> Result<Finding, Refusal> {
    review
        .file(
            held.case(),
            node,
            content(guidelines, "Vague."),
            Some("Ana"),
            1000.0,
        )
        .cloned()
}

fn refused(result: Result<Finding, Refusal>) -> (String, Vec<String>) {
    match result {
        Ok(finding) => panic!("filed: {finding:?}"),
        Err(refusal) => (refusal.code.to_owned(), refusal.arguments),
    }
}

#[test]
fn fi1_a_finding_records_its_node_guidelines_pass_and_catalogue() {
    let held = Held::new(parse(CASE));
    let mut review = Review::new();
    let pass = guidelines_of("claim_review", Some(1));
    // Asked twice: the one guideline, once.
    let asked = vec![pass[1].clone(), pass[1].clone()];
    let finding =
        file(&mut review, &held, "G1", &asked).unwrap_or_else(|refusal| panic!("{refusal:?}"));
    assert_eq!(finding.id, "F1");
    assert_eq!(finding.node, "G1");
    assert_eq!(finding.guidelines, vec![pass[1].clone()]);
    let profile = catalogue()
        .review_profiles
        .iter()
        .find(|each| each.id == "claim_review");
    assert_eq!(
        finding.pass,
        profile.map(|profile| profile.review_passes[1].id.clone())
    );
    assert_eq!(finding.problem, "Vague.");
    assert_eq!(finding.repair, None);
    assert_eq!(finding.reviewer.as_deref(), Some("Ana"));
    assert_eq!(finding.filed_at, 1000.0);
    assert_eq!(finding.sccg_version, catalogue().sccg_version);
    assert_eq!(finding.filed_against.role, "claim");
    assert_eq!(finding.filed_against.identifier, "G1");
    let statement: Vec<(Option<&str>, &str)> = finding
        .filed_against
        .statement
        .iter()
        .map(|text| (text.lang.as_deref(), text.text.as_str()))
        .collect();
    assert_eq!(
        statement,
        vec![
            (Some("en"), "The brake is safe."),
            (Some("ja"), "ブレーキは安全である。")
        ]
    );
    assert_eq!(finding.status, Status::Open);
    assert_eq!(review.revision(), 1);
}

#[test]
fn fi2_a_profile_without_passes_gives_no_pass() {
    let held = Held::new(parse(CASE));
    let mut review = Review::new();
    let evidence = guidelines_of("evidence_review", None);
    assert!(
        catalogue()
            .review_profiles
            .iter()
            .any(|profile| profile.id == "evidence_review" && profile.review_passes.is_empty()),
        "setup: evidence_review has passes now; pick a profile without"
    );
    let finding = file(&mut review, &held, "Sn1", &evidence[..1])
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    assert_eq!(finding.pass, None);
    assert_eq!(finding.filed_against.role, "evidence");
}

#[test]
fn fi3_each_refusal_has_its_code() {
    let held = Held::new(parse(CASE));
    let mut review = Review::new();
    let claim = guidelines_of("claim_review", None);
    let first = &claim[..1];

    assert_eq!(
        refused(file(&mut review, &held, "G404", first)),
        ("AF-REVIEW-001".to_owned(), vec!["G404".to_owned()])
    );
    // Drawn neutral (cited): no role, no profile.
    assert_eq!(
        refused(file(&mut review, &held, "G9", first)),
        ("AF-REVIEW-002".to_owned(), vec!["G9".to_owned()])
    );
    assert_eq!(
        refused(file(&mut review, &held, "G1", &["XX.99".to_owned()])),
        ("AF-REVIEW-003".to_owned(), vec!["XX.99".to_owned()])
    );
    let retired = &catalogue().retired_guidelines[0];
    let mut named = vec![retired.id.clone()];
    named.extend(retired.replaced_by.iter().cloned());
    assert_eq!(
        refused(file(
            &mut review,
            &held,
            "G1",
            std::slice::from_ref(&retired.id)
        )),
        ("AF-REVIEW-004".to_owned(), named)
    );
    let outside = guidelines_of("evidence_review", None)
        .into_iter()
        .find(|id| !claim.contains(id))
        .unwrap_or_else(|| panic!("setup: every evidence guideline is a claim guideline"));
    assert_eq!(
        refused(file(
            &mut review,
            &held,
            "G1",
            std::slice::from_ref(&outside)
        )),
        (
            "AF-REVIEW-005".to_owned(),
            vec![outside, "claim_review".to_owned()]
        )
    );
    let mixed = vec![
        guidelines_of("claim_review", Some(0))[0].clone(),
        guidelines_of("claim_review", Some(2))[0].clone(),
    ];
    // Two guidelines are refused as two, before their passes are looked at
    // (D1 of the SCCG 0.12 plan): AF-REVIEW-006 is a saved finding's.
    assert_eq!(
        refused(file(&mut review, &held, "G1", &mixed)),
        ("AF-REVIEW-060".to_owned(), mixed.clone())
    );
    assert_eq!(
        refused(file(&mut review, &held, "G1", &[])),
        ("AF-REVIEW-007".to_owned(), vec![])
    );
    let blank = review
        .file(held.case(), "G1", content(first, " \n "), None, 0.0)
        .cloned();
    assert_eq!(refused(blank), ("AF-REVIEW-008".to_owned(), vec![]));
    assert_eq!(
        refused(review.resolve("F7", None, None, 0.0).cloned()).0,
        "AF-REVIEW-009"
    );

    // Nothing was filed, and the review did not change.
    assert!(review.is_empty());
    assert_eq!(review.revision(), 0);
    // The same filing with each fault taken away is accepted.
    assert!(file(&mut review, &held, "G1", first).is_ok());
}

#[test]
fn fi3_an_edit_is_checked_for_what_it_changes() {
    let held = Held::new(parse(CASE));
    let mut review = Review::new();
    let pass = guidelines_of("claim_review", Some(0));
    let filed =
        file(&mut review, &held, "G2", &pass[..1]).unwrap_or_else(|refusal| panic!("{refusal:?}"));

    // The same content again changes nothing.
    let same = Content {
        guidelines: filed.guidelines.clone(),
        problem: filed.problem.clone(),
        repair: None,
        doubt: None,
    };
    let unchanged = review.edit(held.case(), "F1", same, 2000.0).cloned();
    assert_eq!(unchanged.map(|finding| finding.edited_at), Ok(None));
    assert_eq!(review.revision(), 1);

    // A second guideline is refused (D1); another one in its place is not.
    let two = review
        .edit(held.case(), "F1", content(&pass[..2], "Vaguer."), 2000.0)
        .cloned();
    assert_eq!(
        refused(two),
        ("AF-REVIEW-060".to_owned(), pass[..2].to_vec())
    );
    assert_eq!(review.revision(), 1);
    let edited = review
        .edit(
            held.case(),
            "F1",
            Content {
                guidelines: pass[1..2].to_vec(),
                problem: "Vaguer.".to_owned(),
                repair: Some("Say what is mitigated.".to_owned()),
                doubt: None,
            },
            2000.0,
        )
        .cloned()
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    assert_eq!(edited.guidelines, pass[1..2].to_vec());
    assert_eq!(edited.repair.as_deref(), Some("Say what is mitigated."));
    assert_eq!(edited.edited_at, Some(2000.0));
    assert_eq!(edited.filed_at, 1000.0);
    assert_eq!(review.revision(), 2);

    let outside = guidelines_of("evidence_review", None)
        .into_iter()
        .find(|id| !guidelines_of("claim_review", None).contains(id))
        .unwrap_or_default();
    let refusal = review
        .edit(held.case(), "F1", content(&[outside], "Vaguer."), 3000.0)
        .cloned();
    assert_eq!(refused(refusal).0, "AF-REVIEW-005");

    // With its node gone, the texts can still be corrected, the guidelines not.
    let gone = Held::new(parse(&CASE.replace(r#"source="G2 G9""#, r#"source="G9""#).replace(
        r#"<argumentElement xmi:type="sacm:Claim" xmi:id="G2"><name content="G2"/>
      <description xmi:id="d_G2"><content><value lang="en" content="Loss of braking is mitigated."/></content></description>
    </argumentElement>"#,
        "",
    ).replace(r#" target="G2""#, r#" target="G1""#)));
    assert_eq!(review.state(gone.case(), &edited), State::Orphaned);
    let words = review
        .edit(
            gone.case(),
            "F1",
            content(&edited.guidelines, "Typo fixed."),
            4000.0,
        )
        .cloned();
    assert_eq!(
        words.map(|finding| finding.problem),
        Ok("Typo fixed.".to_owned())
    );
    let moved = review
        .edit(
            gone.case(),
            "F1",
            content(&pass[..1], "Typo fixed."),
            5000.0,
        )
        .cloned();
    assert_eq!(refused(moved).0, "AF-REVIEW-001");
}

#[test]
fn fi4_a_finding_goes_stale_with_its_node_and_undo_brings_it_back() {
    let document = parse(CASE);
    let mut session = Session::new(document, 1);
    let mut review = Review::new();
    let pass = guidelines_of("claim_review", Some(0));
    let finding = {
        let held = Held::new(session.document().clone());
        file(&mut review, &held, "G1", &pass[..1]).unwrap_or_else(|refusal| panic!("{refusal:?}"))
    };
    let state = |session: &Session, review: &Review| {
        let held = Held::new(session.document().clone());
        review.state(held.case(), &finding)
    };
    assert_eq!(state(&session, &review), State::Current);

    // The Japanese statement changes: stale.
    let at = view(session.document(), "ja");
    session
        .set_text(
            &at,
            "G1",
            TextField::Statement,
            "ブレーキは十分に安全である。",
            "ja",
        )
        .unwrap_or_else(|error| panic!("{error:?}"));
    assert_eq!(
        state(&session, &review),
        State::Stale(vec![Change::Statement])
    );
    // Undone: current again.
    assert!(session.undo().is_some());
    assert_eq!(state(&session, &review), State::Current);

    // The identifier changes.
    let at = view(session.document(), "en");
    session
        .set_text(&at, "G1", TextField::Identifier, "G1a", "en")
        .unwrap_or_else(|error| panic!("{error:?}"));
    assert_eq!(
        state(&session, &review),
        State::Stale(vec![Change::Identifier])
    );
    assert!(session.undo().is_some());

    // Removed: orphaned; undone: current.
    let at = view(session.document(), "en");
    session
        .remove(&at, "G1")
        .unwrap_or_else(|error| panic!("{error:?}"));
    assert_eq!(state(&session, &review), State::Orphaned);
    assert!(session.undo().is_some());
    assert_eq!(state(&session, &review), State::Current);
}

#[test]
fn fi4_another_role_is_stale_and_still_applies_takes_the_node_as_it_is() {
    let held = Held::new(parse(CASE));
    let mut review = Review::new();
    let claim = guidelines_of("claim_review", Some(0));
    // A guideline of evidence only, so that it is not a claim's.
    let evidence: Vec<String> = guidelines_of("evidence_review", None)
        .into_iter()
        .filter(|id| !guidelines_of("claim_review", None).contains(id))
        .collect();
    file(&mut review, &held, "Sn1", &evidence[..1]).unwrap_or_else(|refusal| panic!("{refusal:?}"));
    file(&mut review, &held, "G2", &claim[..1]).unwrap_or_else(|refusal| panic!("{refusal:?}"));

    // Sn1 becomes a claim, and G2's statement changes.
    let changed = Held::new(parse(
        &CASE
            .replace(
                r#"xmi:type="sacm:ArtifactReference" xmi:id="Sn1""#,
                r#"xmi:type="sacm:Claim" xmi:id="Sn1""#,
            )
            .replace(
                r#"xmi:type="sacm:AssertedEvidence" xmi:id="E1""#,
                r#"xmi:type="sacm:AssertedInference" xmi:id="E1""#,
            )
            .replace(
                "Loss of braking is mitigated.",
                "Loss of braking is detected.",
            ),
    ));
    let sn1 = review
        .finding("F1")
        .cloned()
        .unwrap_or_else(|| panic!("F1"));
    assert_eq!(
        review.state(changed.case(), &sn1),
        State::Stale(vec![Change::Role])
    );
    // Its guidelines are not a claim's: it cannot be said to still apply.
    assert_eq!(
        refused(review.confirm(changed.case(), "F1").cloned()).0,
        "AF-REVIEW-005"
    );

    let g2 = review
        .finding("F2")
        .cloned()
        .unwrap_or_else(|| panic!("F2"));
    assert_eq!(
        review.state(changed.case(), &g2),
        State::Stale(vec![Change::Statement])
    );
    let revision = review.revision();
    let confirmed = review
        .confirm(changed.case(), "F2")
        .cloned()
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    assert_eq!(review.state(changed.case(), &confirmed), State::Current);
    assert_eq!(
        confirmed.filed_against.statement[0].text,
        "Loss of braking is detected."
    );
    assert_eq!(review.revision(), revision + 1);
}

#[test]
fn a_finding_filed_under_another_role_is_no_look_at_its_guideline() {
    // #1924: the evidence it was filed on is a claim now, with the same
    // guideline in its profile.
    let shared = guidelines_of("evidence_review", None)
        .into_iter()
        .find(|id| guidelines_of("claim_review", None).contains(id))
        .unwrap_or_else(|| panic!("setup: no guideline of both"));
    let left = |held: &Held, review: &Review| {
        let left = review.unassessed(held.case(), &["Sn1".to_owned()], |_| true);
        assert_eq!(left.len(), 1);
        left[0].1.guidelines.contains(&shared)
    };
    let held = Held::new(parse(CASE));
    let mut review = Review::new();
    assert!(left(&held, &review));
    file(&mut review, &held, "Sn1", std::slice::from_ref(&shared))
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    assert!(!left(&held, &review));
    let changed = Held::new(parse(
        &CASE
            .replace(
                r#"xmi:type="sacm:ArtifactReference" xmi:id="Sn1""#,
                r#"xmi:type="sacm:Claim" xmi:id="Sn1""#,
            )
            .replace(
                r#"xmi:type="sacm:AssertedEvidence" xmi:id="E1""#,
                r#"xmi:type="sacm:AssertedInference" xmi:id="E1""#,
            ),
    ));
    assert!(left(&changed, &review));
    // Nor is a word on it, said while the node was evidence.
    review
        .still_applies_by("F1", "Sn1", None, None, None, 9.0)
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    assert!(!left(&held, &review));
    assert!(left(&changed, &review));
    // Nor where the new role's profile has no passes either, as a Context's.
    let context = Held::new(parse(
        &CASE.replace("sacm:AssertedEvidence", "sacm:AssertedContext"),
    ));
    assert!(
        guidelines_of("context_review", None).contains(&shared),
        "setup"
    );
    assert!(left(&context, &review));
    // It is open all the same, and itself still to be judged, until it is.
    let before = |looked: Looked<'_>| !matches!(looked, Looked::Finding(_) | Looked::Said(..));
    for held in [&held, &changed, &context] {
        let left = review.unassessed(held.case(), &["Sn1".to_owned()], before);
        assert_eq!(left[0].1.findings, ["F1"]);
    }
    let said = |looked: Looked<'_>| !matches!(looked, Looked::Finding(_));
    let after = review.unassessed(changed.case(), &["Sn1".to_owned()], said);
    assert_eq!(after[0].1.findings, Vec::<String>::new());
    // What it no longer judges can be assessed, or the node was never done.
    let asked = [af_review::Assess {
        guideline: shared.clone(),
        code: "no_finding".to_owned(),
        ..af_review::Assess::default()
    }];
    let held_back = review.may_assess_by(held.case(), "Sn1", &asked).err();
    assert_eq!(held_back.map(|refusal| refusal.code), Some("AF-REVIEW-071"));
    assert_eq!(review.may_assess_by(changed.case(), "Sn1", &asked), Ok(()));
    // And stands as assessed, not as the old finding.
    let stands = |held: &Held, review: &Review| {
        let passes = (review.coverage(held.case(), "Sn1")).unwrap_or_else(|| panic!("coverage"));
        (passes.iter().flat_map(|pass| &pass.guidelines))
            .find(|each| each.guideline == shared)
            .map(|each| each.assessed)
    };
    assert_eq!(stands(&held, &review), Some(Some(Assessed::Finding)));
    assert_eq!(stands(&changed, &review), Some(None));
    assert!(review.found_of(held.case(), "Sn1").contains(&shared));
    assert!(review.found_of(changed.case(), "Sn1").is_empty());
    let blocked = [af_review::Assess {
        guideline: shared.clone(),
        code: "cannot_judge".to_owned(),
        package: Some("EVIDENCE_BASIS".to_owned()),
        reason: Some("Not read.".to_owned()),
    }];
    review
        .assess_by(changed.case(), "Sn1", &blocked, None, None, 10.0)
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    assert_eq!(stands(&changed, &review), Some(Some(Assessed::CannotJudge)));
}

/// #1924: an old mark is dropped once its pass is judged again, and not
/// because of a finding of what the node was.
#[test]
fn a_finding_of_another_role_completes_no_pass() {
    let held = Held::new(parse(CASE));
    let mut review = Review::new();
    let ids = guidelines_of("claim_review", Some(0));
    file(&mut review, &held, "G1", &ids[..1]).unwrap_or_else(|refusal| panic!("{refusal:?}"));
    let json = serde_json::to_string(&review).unwrap_or_else(|error| panic!("{error}"));
    let role = r#""role":"claim""#;
    assert!(json.contains(role), "setup: {json}");
    let json = json.replace(role, r#""role":"strategy""#);
    let mut review: Review = serde_json::from_str(&json).unwrap_or_else(|error| panic!("{error}"));
    let assess = |review: &mut Review, held: &Held, ids: &[String], at: f64| {
        let asked: Vec<_> = (ids.iter())
            .map(|id| af_review::Assess {
                guideline: id.clone(),
                code: "no_finding".to_owned(),
                ..af_review::Assess::default()
            })
            .collect();
        review
            .assess_by(held.case(), "G1", &asked, None, None, at)
            .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    };
    assess(&mut review, &held, &ids, 2.0);
    let changed = Held::new(parse(
        &CASE.replace("The brake is safe.", "The brake stops the train."),
    ));
    // All but the one the old finding cites: that one's is still needed.
    assess(&mut review, &changed, &ids[1..], 3.0);
    assert_eq!(review.assessments().len(), ids.len());
    assess(&mut review, &changed, &ids[..1], 4.0);
    assert!(review.assessments().iter().all(|each| each.at >= 3.0));
}

#[test]
fn a_finding_is_a_look_at_each_guideline_it_cites_in_the_pass_that_has_it_now() {
    // PK7: a finding of several guidelines, one of them of another pass by
    // now, as a review another build kept may hold.
    let held = Held::new(parse(CASE));
    let mut review = Review::new();
    let (pass, other) = (
        guidelines_of("claim_review", Some(0)),
        guidelines_of("claim_review", Some(1)),
    );
    let cited = &pass[..1];
    file(&mut review, &held, "G1", cited).unwrap_or_else(|refusal| panic!("{refusal:?}"));
    let json = serde_json::to_string(&review).unwrap_or_else(|error| panic!("{error}"));
    let one = format!("[\"{}\"]", cited[0]);
    assert!(json.contains(&one), "setup");
    let json = json.replace(&one, &format!("[\"{}\",\"{}\"]", cited[0], other[0]));
    let mut review: Review = serde_json::from_str(&json).unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(
        review.findings()[0].guidelines,
        [cited[0].clone(), other[0].clone()]
    );
    let left = |review: &Review, filed: bool| {
        let of = |looked: Looked<'_>| filed || !matches!(looked, Looked::Finding(_));
        let left = review.unassessed(held.case(), &["G1".to_owned()], of);
        left[0].1.clone()
    };
    let judged = left(&review, true);
    let has = |left: &af_review::Unassessed| {
        [&cited[0], &other[0]].map(|id| left.guidelines.contains(id))
    };
    assert_eq!(has(&judged), [false, false]);
    assert_eq!(judged.findings, Vec::<String>::new());
    // Of an earlier review, it is itself to be judged, until it is.
    let before = left(&review, false);
    assert_eq!(has(&before), [true, true]);
    assert_eq!(before.findings, ["F1"]);
    let id = pass_of_first(&review);
    review
        .still_applies_by("F1", "G1", id.as_deref(), None, None, 9.0)
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    let after = left(&review, false);
    assert_eq!(has(&after), [false, false]);
    assert_eq!(after.findings, Vec::<String>::new());
    // As the coverage has it, and what an assessment is refused for.
    let passes = (review.coverage(held.case(), "G1")).unwrap_or_else(|| panic!("coverage"));
    for (pass, id) in passes.iter().zip([&cited[0], &other[0]]) {
        let covered = pass.guidelines.iter().find(|each| each.guideline == *id);
        assert_eq!(
            covered.map(|each| each.assessed),
            Some(Some(Assessed::Finding))
        );
        assert!(review.found_of(held.case(), "G1").contains(id));
        let asked = [af_review::Assess {
            guideline: id.clone(),
            code: "no_finding".to_owned(),
            ..af_review::Assess::default()
        }];
        let refusal = review.may_assess_by(held.case(), "G1", &asked).err();
        assert_eq!(
            refusal.map(|refusal| (refusal.code, refusal.arguments)),
            Some(("AF-REVIEW-071", vec![id.clone(), "F1".to_owned()]))
        );
    }
}

/// The pass of the review's first finding.
fn pass_of_first(review: &Review) -> Option<String> {
    review.findings()[0].pass.clone()
}

#[test]
fn fi4_a_guideline_this_catalogue_does_not_publish_is_stale_naming_its_replacement() {
    // A finding restored from a copy another build wrote, citing a guideline
    // this catalogue has retired.
    let held = Held::new(parse(CASE));
    let mut review = Review::new();
    let pass = guidelines_of("claim_review", Some(0));
    file(&mut review, &held, "G1", &pass[..1]).unwrap_or_else(|refusal| panic!("{refusal:?}"));
    let retired = &catalogue().retired_guidelines[0];
    let json = serde_json::to_string(&review).unwrap_or_else(|error| panic!("{error}"));
    let json = json.replace(&format!("\"{}\"", pass[0]), &format!("\"{}\"", retired.id));
    let restored: Review = serde_json::from_str(&json).unwrap_or_else(|error| panic!("{error}"));
    let finding = restored
        .finding("F1")
        .cloned()
        .unwrap_or_else(|| panic!("F1"));
    assert_eq!(
        restored.state(held.case(), &finding),
        State::Stale(vec![Change::Guideline {
            id: retired.id.clone(),
            replaced_by: retired.replaced_by.clone(),
        }])
    );
}

#[test]
fn resolve_reopen_and_remove_and_ids_are_never_given_twice() {
    let held = Held::new(parse(CASE));
    let mut review = Review::new();
    let pass = guidelines_of("claim_review", Some(0));
    for _ in 0..2 {
        file(&mut review, &held, "G1", &pass[..1]).unwrap_or_else(|refusal| panic!("{refusal:?}"));
    }
    let resolved = review
        .resolve("F1", Some("Bo"), Some("Reworded."), 3000.0)
        .cloned()
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    assert_eq!(
        resolved.status,
        Status::Resolved {
            at: 3000.0,
            by: Some("Bo".to_owned()),
            note: Some("Reworded.".to_owned()),
            outcome: None,
            together: None,
        }
    );
    let revision = review.revision();
    assert_eq!(
        review
            .reopen_in(held.case(), "F1")
            .map(|finding| finding.status.clone()),
        Ok(Status::Open)
    );
    assert_eq!(review.revision(), revision + 1);
    // Reopening an open finding changes nothing.
    assert!(review.reopen_in(held.case(), "F1").is_ok());
    assert_eq!(review.revision(), revision + 1);

    assert_eq!(
        review
            .remove_in(held.case().view, "F2")
            .map(|finding| finding.id),
        Ok("F2".to_owned())
    );
    assert_eq!(
        refused(review.remove_in(held.case().view, "F2")).0,
        "AF-REVIEW-009"
    );
    let next = file(&mut review, &held, "G1", &pass[..1]).map(|finding| finding.id);
    assert_eq!(next, Ok("F3".to_owned()));

    // Kept and read back (the recovery copy, FI12): the next id goes on.
    let json = serde_json::to_string(&review).unwrap_or_else(|error| panic!("{error}"));
    let mut restored: Review =
        serde_json::from_str(&json).unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(restored.findings(), review.findings());
    let next = file(&mut restored, &held, "G1", &pass[..1]).map(|finding| finding.id);
    assert_eq!(next, Ok("F4".to_owned()));
}

#[test]
fn a_restore_goes_up_from_the_revision_it_replaces_and_gives_no_id_twice() {
    let held = Held::new(parse(CASE));
    let pass = guidelines_of("claim_review", Some(0));
    let mut written = Review::new();
    for _ in 0..3 {
        file(&mut written, &held, "G1", &pass[..1]).unwrap_or_else(|refusal| panic!("{refusal:?}"));
    }
    // A copy whose last id says less than the ids it holds.
    let json = serde_json::to_string(&written).unwrap_or_else(|error| panic!("{error}"));
    assert!(json.contains("\"last\":3"), "{json}");
    let kept: Review = serde_json::from_str(&json.replace("\"last\":3", "\"last\":1"))
        .unwrap_or_else(|error| panic!("{error}"));

    // Into a review of its own: the next id is above every id it holds.
    let mut fresh = Review::new();
    fresh.restore(kept.clone(), &held.document);
    let next = file(&mut fresh, &held, "G1", &pass[..1]).map(|finding| finding.id);
    assert_eq!(next, Ok("F4".to_owned()));

    // In place of a review at revision 5: the revision goes on from there.
    let mut review = Review::new();
    for _ in 0..5 {
        file(&mut review, &held, "G2", &pass[..1]).unwrap_or_else(|refusal| panic!("{refusal:?}"));
    }
    review.restore(kept, &held.document);
    assert_eq!(review.revision(), 6);
    assert_eq!(review.findings().len(), 3);
}

#[test]
fn new_guidelines_are_cited_from_the_catalogue_built_in() {
    let held = Held::new(parse(CASE));
    let pass = guidelines_of("claim_review", Some(0));
    let mut written = Review::new();
    file(&mut written, &held, "G1", &pass[..1]).unwrap_or_else(|refusal| panic!("{refusal:?}"));
    // Written by a build with another catalogue.
    let json = serde_json::to_string(&written).unwrap_or_else(|error| panic!("{error}"));
    let older = json.replace(
        &format!("\"sccgVersion\":\"{}\"", catalogue().sccg_version),
        "\"sccgVersion\":\"0.9.0\"",
    );
    assert_ne!(older, json, "setup");
    let mut review = Review::new();
    review.restore(
        serde_json::from_str(&older).unwrap_or_else(|error| panic!("{error}")),
        &held.document,
    );
    // Its texts alone: the version it was cited from stays.
    let words = review
        .edit(held.case(), "F1", content(&pass[..1], "Reworded."), 2.0)
        .cloned();
    assert_eq!(
        words.map(|finding| finding.sccg_version),
        Ok("0.9.0".to_owned())
    );
    // Another guideline: cited from this catalogue.
    let cited = review
        .edit(held.case(), "F1", content(&pass[1..2], "Reworded."), 3.0)
        .cloned();
    assert_eq!(
        cited.map(|finding| finding.sccg_version),
        Ok(catalogue().sccg_version.clone())
    );
}

#[test]
fn the_revision_goes_up_only_on_a_change() {
    let held = Held::new(parse(CASE));
    let pass = guidelines_of("claim_review", Some(0));
    let mut review = Review::new();
    file(&mut review, &held, "G1", &pass[..1]).unwrap_or_else(|refusal| panic!("{refusal:?}"));
    assert!(review.confirm(held.case(), "F1").is_ok());
    assert_eq!(review.revision(), 1, "still applies to a current finding");
    assert!(review.resolve("F1", Some("Bo"), None, 2.0).is_ok());
    assert!(review.resolve("F1", Some("Bo"), None, 3.0).is_ok());
    assert_eq!(review.revision(), 2, "resolved again the same");
    assert!(review.resolve("F1", Some("Bo"), Some("Done."), 4.0).is_ok());
    assert_eq!(review.revision(), 3, "resolved again with a note");
}

#[test]
fn a_guideline_out_of_the_profile_or_in_another_pass_is_stale() {
    // A review another build wrote: its catalogue placed the guidelines
    // otherwise.
    let held = Held::new(parse(CASE));
    let pass = guidelines_of("claim_review", Some(0));
    let mut written = Review::new();
    let filed =
        file(&mut written, &held, "G1", &pass[..1]).unwrap_or_else(|refusal| panic!("{refusal:?}"));
    let json = serde_json::to_string(&written).unwrap_or_else(|error| panic!("{error}"));

    let outside = guidelines_of("evidence_review", None)
        .into_iter()
        .find(|id| !guidelines_of("claim_review", None).contains(id))
        .unwrap_or_default();
    let mut review = Review::new();
    review.restore(
        serde_json::from_str(&json.replace(&format!("\"{}\"", pass[0]), &format!("\"{outside}\"")))
            .unwrap_or_else(|error| panic!("{error}")),
        &held.document,
    );
    let finding = review
        .finding("F1")
        .cloned()
        .unwrap_or_else(|| panic!("F1"));
    assert_eq!(
        review.state(held.case(), &finding),
        State::Stale(vec![Change::Profile { id: outside }])
    );

    let was = filed.pass.clone().unwrap_or_default();
    let mut review = Review::new();
    review.restore(
        serde_json::from_str(
            &json.replace(&format!("\"pass\":\"{was}\""), "\"pass\":\"elsewhere\""),
        )
        .unwrap_or_else(|error| panic!("{error}")),
        &held.document,
    );
    let finding = review
        .finding("F1")
        .cloned()
        .unwrap_or_else(|| panic!("F1"));
    assert_eq!(
        review.state(held.case(), &finding),
        State::Stale(vec![Change::Pass])
    );
    // Still applies: filed in the pass that carries it now.
    let confirmed = review.confirm(held.case(), "F1").cloned();
    assert_eq!(confirmed.map(|finding| finding.pass), Ok(Some(was)));
}

/// MF18: a later review's agent says an open finding still applies instead
/// of filing it again. Kept on the finding, the last time, with who said
/// it; the finding's text, status and what it was filed against stay. Only
/// an open finding of the node and the pass named is cited, and an edit of
/// what it says takes the word away.
#[test]
fn mf18_an_agent_says_an_open_finding_still_applies() {
    let held = Held::new(parse(CASE));
    let mut review = Review::new();
    let first = guidelines_of("claim_review", Some(0));
    let second = guidelines_of("claim_review", Some(1));
    let pass = |review: &Review, id: &str| {
        review
            .finding(id)
            .and_then(|finding| finding.pass.clone())
            .unwrap_or_else(|| panic!("{id}"))
    };
    file(&mut review, &held, "G2", &first[..1]).unwrap_or_else(|refusal| panic!("{refusal:?}"));
    file(&mut review, &held, "G2", &second[..1]).unwrap_or_else(|refusal| panic!("{refusal:?}"));
    file(&mut review, &held, "G1", &first[..1]).unwrap_or_else(|refusal| panic!("{refusal:?}"));
    let (f1_pass, f2_pass) = (pass(&review, "F1"), pass(&review, "F2"));
    let before = review.finding("F1").cloned();
    let revision = review.revision();

    let said = review
        .still_applies_by(
            "F1",
            "G2",
            Some(&f1_pass),
            None,
            Some("Claude Code"),
            2000.0,
        )
        .cloned()
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    assert_eq!(review.revision(), revision + 1);
    assert_eq!(
        said.still_applies,
        Some(af_review::StillApplies {
            at: 2000.0,
            by: None,
            client: Some("Claude Code".to_owned()),
        })
    );
    // Nothing else of the finding changes.
    assert_eq!(
        Some(Finding {
            still_applies: None,
            ..said.clone()
        }),
        before
    );
    // Said again, the last time is kept, with who said it.
    let again = review
        .still_applies_by(
            "F1",
            "G2",
            Some(&f1_pass),
            Some("Bo"),
            Some("Claude Code"),
            3000.0,
        )
        .cloned()
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    assert_eq!(
        again.still_applies.map(|said| (said.at, said.by)),
        Some((3000.0, Some("Bo".to_owned())))
    );

    // Refused: no such finding, another node's, another pass's, resolved.
    let code = |result: Result<&Finding, Refusal>| match result {
        Ok(finding) => panic!("cited: {finding:?}"),
        Err(refusal) => (refusal.code.to_owned(), refusal.arguments),
    };
    assert_eq!(
        code(review.still_applies_by("F9", "G2", Some(&f1_pass), None, None, 1.0)),
        ("AF-REVIEW-009".to_owned(), vec!["F9".to_owned()])
    );
    assert_eq!(
        code(review.still_applies_by("F3", "G2", Some(&f1_pass), None, None, 1.0)),
        (
            "AF-REVIEW-024".to_owned(),
            vec!["G1".to_owned(), "G2".to_owned()]
        )
    );
    assert_eq!(
        code(review.still_applies_by("F2", "G2", Some(&f1_pass), None, None, 1.0)),
        (
            "AF-REVIEW-039".to_owned(),
            vec!["F2".to_owned(), f2_pass.clone()]
        )
    );
    review
        .resolve("F3", Some("Ana"), None, 1500.0)
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    assert_eq!(
        code(review.still_applies_by("F3", "G1", Some(&f1_pass), None, None, 1.0)),
        ("AF-REVIEW-038".to_owned(), vec!["F3".to_owned()])
    );

    // A person's judgement takes the word away: resolved, and opened
    // again, it was not said after the fix; said to still apply to its
    // node as it is now, it was said of the node before.
    let word = |review: &Review, id: &str| {
        review
            .finding(id)
            .map(|finding| finding.still_applies.is_some())
    };
    let cite_f2 = |review: &mut Review| {
        review
            .still_applies_by("F2", "G2", Some(&f2_pass), None, None, 5000.0)
            .map(|_| ())
            .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    };
    cite_f2(&mut review);
    review
        .resolve("F2", Some("Ana"), None, 5100.0)
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    assert_eq!(word(&review, "F2"), Some(false));
    review
        .reopen_in(held.case(), "F2")
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    assert_eq!(word(&review, "F2"), Some(false));
    cite_f2(&mut review);
    // Confirmed against the node as it is, unchanged: nothing changes.
    review
        .confirm(held.case(), "F2")
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    assert_eq!(word(&review, "F2"), Some(true));
    let changed = Held::new(parse(&CASE.replace(
        "Loss of braking is mitigated.",
        "Loss of braking is detected.",
    )));
    review
        .confirm(changed.case(), "F2")
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    assert_eq!(word(&review, "F2"), Some(false));

    // An edit of what it says takes the word away: it was said of the
    // words before.
    review
        .edit(held.case(), "F1", content(&first[..1], "Vaguer."), 4000.0)
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    assert_eq!(
        review
            .finding("F1")
            .map(|finding| finding.still_applies.clone()),
        Some(None)
    );
}

/// #832: a later review's agent says an open finding no longer applies,
/// and why, for the person to resolve. The finding stays open with its
/// text and what it was filed against; only the word is kept, the last
/// time, with who said it, when and why. The later of the two words, that
/// it still applies or that it no longer does, holds. Resolved, it keeps
/// the word it was resolved on; the person's judgement that it applies
/// takes it away: opening it again, editing what it says, or saying it
/// still applies; and no agent says it of a finding withdrawn,
/// resolved, of another node or pass, or with no reason.
#[test]
fn an_agent_says_an_open_finding_no_longer_applies_for_the_person_to_resolve() {
    let held = Held::new(parse(CASE));
    let mut review = Review::new();
    let first = guidelines_of("claim_review", Some(0));
    let second = guidelines_of("claim_review", Some(1));
    file(&mut review, &held, "G2", &first[..1]).unwrap_or_else(|refusal| panic!("{refusal:?}"));
    file(&mut review, &held, "G2", &second[..1]).unwrap_or_else(|refusal| panic!("{refusal:?}"));
    let pass = |review: &Review, id: &str| {
        review
            .finding(id)
            .and_then(|finding| finding.pass.clone())
            .unwrap_or_else(|| panic!("{id}"))
    };
    let (f1_pass, f2_pass) = (pass(&review, "F1"), pass(&review, "F2"));
    let before = review.finding("F1").cloned();
    let revision = review.revision();

    let said = review
        .no_longer_applies_by(
            held.case(),
            "F1",
            "G2",
            Some(&f1_pass),
            "G2 now names the brake test.",
            None,
            Some("Claude Code"),
            2000.0,
        )
        .cloned()
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    assert_eq!(review.revision(), revision + 1);
    assert_eq!(
        said.no_longer_applies,
        Some(af_review::NoLongerApplies {
            at: 2000.0,
            by: None,
            client: Some("Claude Code".to_owned()),
            reason: "G2 now names the brake test.".to_owned(),
            said_against: before.as_ref().map(|finding| finding.filed_against.clone()),
        })
    );
    // Still open, and nothing else of it changes: the person resolves it.
    assert_eq!(said.status, Status::Open);
    assert_eq!(
        Some(Finding {
            no_longer_applies: None,
            ..said.clone()
        }),
        before
    );

    // The later word holds, either way.
    let still = |review: &mut Review, at: f64| {
        review
            .still_applies_by("F1", "G2", Some(&f1_pass), None, Some("Codex"), at)
            .cloned()
            .unwrap_or_else(|refusal| panic!("{refusal:?}"))
    };
    let no_longer = |review: &mut Review, id: &str, pass: &str, at: f64| {
        review
            .no_longer_applies_by(
                held.case(),
                id,
                "G2",
                Some(pass),
                "Fixed.",
                Some("Bo"),
                None,
                at,
            )
            .cloned()
            .unwrap_or_else(|refusal| panic!("{refusal:?}"))
    };
    let cited = still(&mut review, 3000.0);
    assert!(cited.no_longer_applies.is_none() && cited.still_applies.is_some());
    let again = no_longer(&mut review, "F1", &f1_pass, 4000.0);
    assert!(again.still_applies.is_none());
    assert_eq!(
        again
            .no_longer_applies
            .map(|said| (said.at, said.by, said.client)),
        Some((4000.0, Some("Bo".to_owned()), None))
    );

    // Refused: no reason, no such finding, another node's, another pass's.
    let code = |result: Result<&Finding, Refusal>| match result {
        Ok(finding) => panic!("said: {finding:?}"),
        Err(refusal) => (refusal.code.to_owned(), refusal.arguments),
    };
    assert_eq!(
        code(review.no_longer_applies_by(
            held.case(),
            "F1",
            "G2",
            Some(&f1_pass),
            "  ",
            None,
            None,
            1.0
        )),
        ("AF-REVIEW-059".to_owned(), vec!["F1".to_owned()])
    );
    assert_eq!(
        code(review.no_longer_applies_by(
            held.case(),
            "F9",
            "G2",
            Some(&f1_pass),
            "Fixed.",
            None,
            None,
            1.0
        )),
        ("AF-REVIEW-009".to_owned(), vec!["F9".to_owned()])
    );
    assert_eq!(
        code(review.no_longer_applies_by(
            held.case(),
            "F1",
            "G1",
            Some(&f1_pass),
            "Fixed.",
            None,
            None,
            1.0
        )),
        (
            "AF-REVIEW-024".to_owned(),
            vec!["G2".to_owned(), "G1".to_owned()]
        )
    );
    assert_eq!(
        code(review.no_longer_applies_by(
            held.case(),
            "F2",
            "G2",
            Some(&f1_pass),
            "Fixed.",
            None,
            None,
            1.0
        )),
        (
            "AF-REVIEW-039".to_owned(),
            vec!["F2".to_owned(), f2_pass.clone()]
        )
    );

    // The person's judgement takes the word away.
    let word = |review: &Review, id: &str| {
        review
            .finding(id)
            .map(|finding| finding.no_longer_applies.is_some())
    };
    // Resolved, it keeps the word it was resolved on, and no agent says it
    // of it again; opened again, the person judges it applies.
    review
        .resolve("F1", Some("Ana"), None, 5000.0)
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    assert_eq!(word(&review, "F1"), Some(true));
    assert_eq!(
        code(review.no_longer_applies_by(
            held.case(),
            "F1",
            "G2",
            Some(&f1_pass),
            "Fixed.",
            None,
            None,
            1.0
        )),
        ("AF-REVIEW-038".to_owned(), vec!["F1".to_owned()])
    );
    review
        .reopen_in(held.case(), "F1")
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    assert_eq!(word(&review, "F1"), Some(false));
    // Edited: the word was of what it said before.
    no_longer(&mut review, "F2", &f2_pass, 6000.0);
    review
        .edit(held.case(), "F2", content(&second[..1], "Vaguer."), 6100.0)
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    assert_eq!(word(&review, "F2"), Some(false));
    // Said to still apply by the person, even of the node unchanged.
    no_longer(&mut review, "F2", &f2_pass, 7000.0);
    let revision = review.revision();
    review
        .confirm(held.case(), "F2")
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    assert_eq!(word(&review, "F2"), Some(false));
    assert_eq!(review.revision(), revision + 1);
    // Withdrawn by its reviewer: no agent says it of it.
    review
        .withdraw_by("F2", 8000.0)
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    assert_eq!(
        code(review.no_longer_applies_by(
            held.case(),
            "F2",
            "G2",
            Some(&f2_pass),
            "Fixed.",
            None,
            None,
            1.0
        )),
        ("AF-REVIEW-056".to_owned(), vec!["F2".to_owned()])
    );
}

/// D1 of the SCCG 0.12 plan: a finding cites one guideline. Two given are
/// refused with AF-REVIEW-060, by the person's filing, the check before an
/// agent's, an edit and an amendment, and nothing is filed or changed.
#[test]
fn d1_a_finding_cites_one_guideline() {
    let held = Held::new(parse(CASE));
    let mut review = Review::new();
    let pass = guidelines_of("claim_review", Some(0));
    let two = pass[..2].to_vec();
    assert_eq!(
        refused(file(&mut review, &held, "G1", &two)),
        ("AF-REVIEW-060".to_owned(), two.clone())
    );
    // The same id twice is one, given in the order asked.
    let again = vec![pass[1].clone(), pass[0].clone(), pass[1].clone()];
    assert_eq!(
        refused(file(&mut review, &held, "G1", &again)).1,
        vec![pass[1].clone(), pass[0].clone()]
    );
    let checked = review.may_file_by(held.case(), "G1", &content(&two, "Vague."), Some("Claude"));
    assert_eq!(
        checked.map_err(|refusal| refusal.code),
        Err("AF-REVIEW-060")
    );
    assert!(review.is_empty());
    assert_eq!(review.revision(), 0);

    file(&mut review, &held, "G1", &pass[..1]).unwrap_or_else(|refusal| panic!("{refusal:?}"));
    let amended = review
        .amend_by(
            held.case(),
            "F1",
            af_review::amend::Amend {
                guidelines: Some(two.clone()),
                ..Default::default()
            },
            Some("Claude"),
            2.0,
        )
        .cloned();
    assert_eq!(refused(amended).0, "AF-REVIEW-060");
    let finding = review
        .finding("F1")
        .cloned()
        .unwrap_or_else(|| panic!("F1"));
    assert_eq!(finding.guidelines, pass[..1].to_vec());
    assert!(finding.amended.is_empty());
    assert_eq!(review.revision(), 1);
}

/// D2 of the SCCG 0.12 plan: a finding saved citing several guidelines,
/// from before SCCG 0.12, is read as it is, current while its node is, and
/// resolved, opened again and said still to apply as it is; what it says
/// is changed only to cite one of them, or another.
#[test]
fn d2_a_finding_saved_citing_several_is_kept_until_an_edit_chooses_one() {
    let held = Held::new(parse(CASE));
    let pass = guidelines_of("claim_review", Some(0));
    let mut written = Review::new();
    file(&mut written, &held, "G1", &pass[..1]).unwrap_or_else(|refusal| panic!("{refusal:?}"));
    // As a build before SCCG 0.12 saved it: two guidelines of one pass.
    let json = serde_json::to_string(&written).unwrap_or_else(|error| panic!("{error}"));
    let older = json
        .replace(
            &format!("\"guidelines\":[\"{}\"]", pass[0]),
            &format!("\"guidelines\":[\"{}\",\"{}\"]", pass[0], pass[1]),
        )
        .replace(
            &format!("\"sccgVersion\":\"{}\"", catalogue().sccg_version),
            "\"sccgVersion\":\"0.11.0\"",
        );
    assert_ne!(older, json, "setup");
    let mut review = Review::new();
    review.restore(
        serde_json::from_str(&older).unwrap_or_else(|error| panic!("{error}")),
        &held.document,
    );
    let several = pass[..2].to_vec();
    let kept = review
        .finding("F1")
        .cloned()
        .unwrap_or_else(|| panic!("F1"));
    assert_eq!(kept.guidelines, several);
    assert_eq!(review.state(held.case(), &kept), State::Current);
    // Neither resolving, opening again nor still applies changes what it cites.
    assert!(review.resolve("F1", Some("Bo"), None, 2.0).is_ok());
    assert!(review.reopen_in(held.case(), "F1").is_ok());
    let confirmed = review.confirm(held.case(), "F1").cloned();
    assert_eq!(
        confirmed.map(|finding| finding.guidelines),
        Ok(several.clone())
    );
    let revision = review.revision();

    // An edit keeping both, its words alone changed, is refused; so is an
    // agent's amendment of its words.
    let words = review
        .edit(held.case(), "F1", content(&several, "Reworded."), 3.0)
        .cloned();
    assert_eq!(
        refused(words),
        ("AF-REVIEW-060".to_owned(), several.clone())
    );
    let amended = review
        .amend_by(
            held.case(),
            "F1",
            af_review::amend::Amend {
                problem: Some("Reworded.".to_owned()),
                ..Default::default()
            },
            Some("Claude"),
            3.0,
        )
        .cloned();
    assert_eq!(
        refused(amended),
        ("AF-REVIEW-060".to_owned(), several.clone())
    );
    assert_eq!(review.revision(), revision);
    assert_eq!(
        review.finding("F1").map(|finding| finding.problem.as_str()),
        Some("Vague.")
    );

    // Choosing one of them: it cites that one, from this catalogue.
    let chosen = review
        .edit(held.case(), "F1", content(&pass[1..2], "Reworded."), 4.0)
        .cloned()
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    assert_eq!(chosen.guidelines, pass[1..2].to_vec());
    assert_eq!(chosen.sccg_version, catalogue().sccg_version);
    assert_eq!(chosen.problem, "Reworded.");
    assert_eq!(chosen.edited_at, Some(4.0));
}

/// `review` as another build's catalogue left it: finding `F1` in `pass`.
fn filed_in_pass(review: &Review, held: &Held, was: &str, pass: &str) -> Review {
    let json = serde_json::to_string(review).unwrap_or_else(|error| panic!("{error}"));
    let (was, pass) = (
        format!("\"pass\":\"{was}\""),
        format!("\"pass\":\"{pass}\""),
    );
    assert!(json.contains(&was), "setup: {json}");
    let mut moved = Review::new();
    moved.restore(
        serde_json::from_str(&json.replace(&was, &pass)).unwrap_or_else(|error| panic!("{error}")),
        &held.document,
    );
    moved
}

/// #1853, PK7: SCCG 0.15.0 moved LF.5 from the claim's reasoning to its
/// sufficiency. A finding filed before is open in the pass that carries its
/// guideline now: that one's mark goes, and the other's stays.
#[test]
fn issue_1853_a_finding_open_again_takes_the_mark_of_the_pass_its_guideline_is_in_now() {
    let held = Held::new(parse(CASE));
    let marks = |review: &Review| -> Vec<Option<String>> {
        review
            .marks()
            .iter()
            .map(|mark| mark.pass.clone())
            .collect()
    };
    for edited in [false, true] {
        let mut review = Review::new();
        file(&mut review, &held, "G2", &["LF.5".to_owned()])
            .unwrap_or_else(|refusal| panic!("{refusal:?}"));
        let mut review = filed_in_pass(&review, &held, "sufficiency", "reasoning");
        review
            .resolve("F1", None, None, 2.0)
            .unwrap_or_else(|refusal| panic!("{refusal:?}"));
        for pass in ["reasoning", "sufficiency"] {
            review
                .mark_nothing_found(held.case(), "G2", Some(pass), None, 3.0)
                .unwrap_or_else(|refusal| panic!("{refusal:?}"));
        }
        if edited {
            // Its words alone, resolved: no pass has it open.
            review
                .edit(
                    held.case(),
                    "F1",
                    content(&["LF.5".to_owned()], "Vaguer."),
                    4.0,
                )
                .unwrap_or_else(|refusal| panic!("{refusal:?}"));
            assert_eq!(marks(&review).len(), 2);
        }
        review
            .reopen_in(held.case(), "F1")
            .unwrap_or_else(|refusal| panic!("{refusal:?}"));
        assert_eq!(marks(&review), vec![Some("reasoning".to_owned())]);
    }
}

/// #1853, FI4: a finding filed on evidence is not said to still apply to the
/// claim the node is now, though both profiles have its guideline. Given
/// another guideline it is the claim's, and can be.
#[test]
fn issue_1853_a_finding_of_another_profile_is_not_confirmed_until_it_is_given_a_guideline() {
    let held = Held::new(parse(CASE));
    let mut review = Review::new();
    file(&mut review, &held, "Sn1", &["EV.1".to_owned()])
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    let changed = Held::new(parse(
        &CASE
            .replace(
                r#"xmi:type="sacm:ArtifactReference" xmi:id="Sn1""#,
                r#"xmi:type="sacm:Claim" xmi:id="Sn1""#,
            )
            .replace(
                r#"xmi:type="sacm:AssertedEvidence" xmi:id="E1""#,
                r#"xmi:type="sacm:AssertedInference" xmi:id="E1""#,
            )
            .replace("Brake test report.", "The brake was tested."),
    ));
    let before = review.finding("F1").cloned();
    let revision = review.revision();
    let another = ("AF-REVIEW-078".to_owned(), vec!["F1".to_owned()]);
    assert_eq!(
        refused(review.confirm(changed.case(), "F1").cloned()),
        another
    );
    assert_eq!(review.finding("F1").cloned(), before, "nothing changed");
    assert_eq!(review.revision(), revision);
    // Its words alone do not say it is of what the node is now.
    review
        .edit(
            changed.case(),
            "F1",
            content(&["EV.1".to_owned()], "Vaguer."),
            2.0,
        )
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    assert_eq!(
        refused(review.confirm(changed.case(), "F1").cloned()),
        another
    );
    // Another guideline does; its statement is still another.
    let edited = review
        .edit(
            changed.case(),
            "F1",
            content(&["CL.1".to_owned()], "Vague."),
            3.0,
        )
        .cloned()
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    assert_eq!(
        review.state(changed.case(), &edited),
        State::Stale(vec![Change::Statement])
    );
    let confirmed = review
        .confirm(changed.case(), "F1")
        .cloned()
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    assert_eq!(review.state(changed.case(), &confirmed), State::Current);
}
