//! A person's confirmation of an agent's word that a finding no longer
//! applies (#1929): whether the word is of the element as it is, what
//! confirming it records and refuses, and the last decision on a finding
//! taken back in one step.

use af_gsn::commands::{Challenged, TextField};
use af_gsn::view::{View, view};
use af_review::{
    Case, Content, Doubt, Finding, NOT_TO_CONFIRM, Outcome, Refusal, Review, Standing, Status,
    report,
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

fn ok<T>(result: Result<T, Refusal>) -> T {
    result.unwrap_or_else(|refusal| panic!("{refusal:?}"))
}

fn code<T: std::fmt::Debug>(result: Result<T, Refusal>) -> (&'static str, Vec<String>) {
    match result {
        Ok(done) => panic!("not refused: {done:?}"),
        Err(refusal) => (refusal.code, refusal.arguments),
    }
}

fn held() -> Held {
    Held::new(parse(CASE))
}

/// The case with the statement of `node` changed to `text`.
fn reworded(held: &Held, node: &str, text: &str) -> Held {
    let mut session = Session::unbounded(held.document.clone(), 0);
    if let Err(error) = session.set_text(&held.view, node, TextField::Statement, text, "en") {
        panic!("{error}");
    }
    Held::new(session.document().clone())
}

/// A review of `held` with F1 on G2, a challenge when `doubt` says so.
fn filed(held: &Held, doubt: Option<Doubt>) -> Review {
    let mut review = Review::new();
    ok(review.file(
        held.case(),
        "G2",
        Content {
            guidelines: vec!["SU.1".to_owned()],
            problem: "It may not hold.".to_owned(),
            repair: None,
            doubt,
        },
        Some("Ana"),
        1000.0,
    ));
    review
}

/// An agent says of F1 on G2, at `at`, that it no longer applies.
fn say(review: &mut Review, held: &Held, at: f64) {
    let pass = the(review).pass.clone();
    ok(review.no_longer_applies_by(
        held.case(),
        "F1",
        "G2",
        pass.as_deref(),
        "G2 now names the test.",
        None,
        Some("Claude Code"),
        at,
    ));
}

fn the(review: &Review) -> &Finding {
    review.finding("F1").unwrap_or_else(|| panic!("F1"))
}

#[test]
fn a_word_is_current_until_its_element_changes() {
    let before = held();
    let mut review = filed(&before, None);
    assert_eq!(review.standing(before.case(), the(&review)), None);
    // The element changed since the finding was filed, which is stale: the
    // word is of the element as it is now, and stands.
    let fixed = reworded(&before, "G2", "Loss of braking is mitigated (T1).");
    say(&mut review, &fixed, 2000.0);
    assert_eq!(
        review.standing(fixed.case(), the(&review)),
        Some(Standing::Current)
    );
    // Another element changed: nothing to it.
    let other = reworded(&fixed, "G1", "The brake holds.");
    assert_eq!(
        review.standing(other.case(), the(&review)),
        Some(Standing::Current)
    );
    // Its own did, and is then again as the word was given of it.
    let changed = reworded(&fixed, "G2", "Loss of braking is unlikely.");
    assert_eq!(
        review.standing(changed.case(), the(&review)),
        Some(Standing::OutOfDate)
    );
    let back = reworded(&changed, "G2", "Loss of braking is mitigated (T1).");
    assert_eq!(
        review.standing(back.case(), the(&review)),
        Some(Standing::Current)
    );
    // Not in the case any more.
    let gone = Held::new(parse(&CASE.replace("G2", "G7")));
    assert_eq!(
        review.standing(gone.case(), the(&review)),
        Some(Standing::OutOfDate)
    );
}

#[test]
fn a_confirmation_is_an_outcome_of_its_own_and_keeps_the_word() {
    let held = held();
    let mut review = filed(&held, None);
    say(&mut review, &held, 2000.0);
    let word = the(&review).no_longer_applies.clone();
    let revision = review.revision();
    ok(review.confirm_no_longer(held.case(), "F1", 2000.0, Some("Bo"), 3000.0));
    assert_eq!(review.revision(), revision + 1);
    assert_eq!(
        the(&review).status,
        Status::Resolved {
            at: 3000.0,
            by: Some("Bo".to_owned()),
            note: None,
            outcome: Some(Outcome::NoLongerApplies),
        }
    );
    assert_eq!(the(&review).no_longer_applies, word);
    // Resolved now: nothing waits to be confirmed.
    assert_eq!(
        code(review.confirm_no_longer(held.case(), "F1", 2000.0, None, 4000.0)),
        (NOT_TO_CONFIRM, vec!["F1".to_owned()])
    );
}

#[test]
fn a_doubt_confirmed_is_fixed() {
    let held = held();
    let mut review = filed(&held, Some(Doubt::Rebutting));
    say(&mut review, &held, 2000.0);
    ok(review.confirm_no_longer(held.case(), "F1", 2000.0, None, 3000.0));
    assert!(matches!(
        the(&review).status,
        Status::Resolved {
            outcome: Some(Outcome::Fixed),
            ..
        }
    ));
}

#[test]
fn a_finding_that_needs_work_is_not_confirmed() {
    let held = held();
    let refused = |review: &mut Review, held: &Held, said: f64| {
        let before = the(review).clone();
        let code = code(review.confirm_no_longer(held.case(), "F1", said, None, 9000.0));
        assert_eq!(the(review), &before);
        assert_eq!(code.1, ["F1"]);
        code.0
    };
    // No agent said so.
    let mut review = filed(&held, None);
    assert_eq!(refused(&mut review, &held, 0.0), NOT_TO_CONFIRM);
    // The element changed since the agent said so.
    say(&mut review, &held, 2000.0);
    let changed = reworded(&held, "G2", "Loss of braking is unlikely.");
    assert_eq!(refused(&mut review, &changed, 2000.0), NOT_TO_CONFIRM);
    // Another word has taken the place of the one read.
    say(&mut review, &held, 2500.0);
    assert_eq!(refused(&mut review, &held, 2000.0), "AF-REVIEW-076");
    // Said by the person to still apply.
    ok(review.confirm(held.case(), "F1"));
    assert_eq!(refused(&mut review, &held, 2500.0), NOT_TO_CONFIRM);
}

/// `review` written and read back, `change` made to its first finding.
fn read_back(review: &Review, held: &Held, change: impl FnOnce(&mut serde_json::Value)) -> Review {
    let version = &held.case().catalogue.sccg_version;
    let bytes = report::write(review, &held.document, "a.sacm", version, 1.0);
    let mut value: serde_json::Value =
        serde_json::from_slice(&bytes).unwrap_or_else(|error| panic!("{error}"));
    change(&mut value["findings"][0]);
    let bytes = serde_json::to_vec(&value).unwrap_or_default();
    ok(report::read(&bytes, held.case()))
}

#[test]
fn a_word_of_an_older_report_is_of_unknown_age_and_can_be_confirmed() {
    let held = held();
    let mut review = filed(&held, None);
    say(&mut review, &held, 2000.0);
    // As 0.10.0 wrote it: with nothing of what the element was.
    let mut older = read_back(&review, &held, |finding| {
        let word = finding["noLongerApplies"].as_object_mut();
        assert!(
            word.and_then(|word| word.remove("saidAgainst")).is_some(),
            "the word says what the element was"
        );
    });
    let changed = reworded(&held, "G2", "Loss of braking is unlikely.");
    for case in [&held, &changed] {
        assert_eq!(
            older.standing(case.case(), the(&older)),
            Some(Standing::Unknown)
        );
    }
    // Written back, it is still not known.
    let again = read_back(&older, &held, |finding| {
        assert!(finding["noLongerApplies"].get("saidAgainst").is_none());
    });
    assert_eq!(again.findings(), older.findings());
    ok(older.confirm_no_longer(changed.case(), "F1", 2000.0, None, 3000.0));
    assert_eq!(
        read_back(&older, &held, |finding| {
            let status = &finding["status"];
            assert_eq!(status["confirmed"], true);
            assert!(status.get("outcome").is_none(), "{status}");
        })
        .findings(),
        older.findings()
    );
}

#[test]
fn a_decision_is_taken_back_in_one_step_with_the_word() {
    let held = held();
    let mut review = filed(&held, None);
    let changed = reworded(&held, "G2", "Loss of braking is unlikely.");
    say(&mut review, &held, 2000.0);
    let before = the(&review).clone();
    assert_eq!(review.takes_back(), None);
    type Decide = fn(&mut Review, &Held);
    let decisions: [(&str, &Held, Decide); 4] = [
        ("confirmed", &held, |review, held| {
            ok(review.confirm_no_longer(held.case(), "F1", 2000.0, Some("Bo"), 3000.0));
        }),
        ("resolved", &held, |review, _| {
            ok(review.resolve("F1", Some("Bo"), Some("Reworded."), 3000.0));
        }),
        ("still applies", &held, |review, held| {
            ok(review.confirm(held.case(), "F1"));
        }),
        // Out of date: it is filed against the element as it is.
        ("still applies, changed", &changed, |review, held| {
            ok(review.confirm(held.case(), "F1"));
        }),
    ];
    for (what, case, decide) in decisions {
        decide(&mut review, case);
        assert_ne!(the(&review), &before, "{what}");
        assert_eq!(review.takes_back(), Some("F1"), "{what}");
        let revision = review.revision();
        ok(review.take_back("F1"));
        assert_eq!(the(&review), &before, "{what}");
        assert_eq!(review.revision(), revision + 1, "{what}");
        // One step: there is nothing before it.
        assert_eq!(review.takes_back(), None, "{what}");
        assert_eq!(
            code(review.take_back("F1")),
            ("AF-REVIEW-076", vec!["F1".to_owned()]),
            "{what}"
        );
    }
    // Opening again is not taking back: the word goes (#832).
    ok(review.resolve("F1", None, None, 3000.0));
    ok(review.reopen_in(held.case(), "F1"));
    assert_eq!(the(&review).no_longer_applies, None);
    // It changed since the decision, which is not taken back.
    assert_eq!(review.takes_back(), None);
    assert_eq!(code(review.take_back("F1")).0, "AF-REVIEW-076");
}

/// A challenge recorded in the case left its counter goal there: taking the
/// decision back alone would leave a counter goal no finding names.
#[test]
fn what_changed_the_case_is_not_taken_back() {
    let held = held();
    let mut review = filed(&held, Some(Doubt::Rebutting));
    let mut session = Session::unbounded(held.document.clone(), 0);
    let (added, _) = session
        .challenge_stated(&held.view, Challenged::Node("G2"), "It may not hold.", "en")
        .unwrap_or_else(|error| panic!("{error}"));
    ok(review.recorded(&held.view, "F1", &added.element, None, None, 2000.0));
    assert_eq!(review.takes_back(), None);
}
