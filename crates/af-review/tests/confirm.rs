//! A person's confirmation of an agent's word that a finding no longer
//! applies (#1929): whether the word is of the element as it is, what
//! confirming it records and refuses, and the decisions on findings taken
//! back, each in one step.

use af_gsn::commands::{Challenged, TextField};
use af_gsn::view::{View, view};
use af_review::challenge::Ending;
use af_review::{
    CONFIRMED_NOT_EDITED, Case, Content, Doubt, Finding, NOT_TO_CONFIRM, Outcome, Refusal, Review,
    Said, Standing, Status, report,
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

/// The word [`say`] gives at `at`, as shown to who decides on it.
fn word(at: f64) -> Said<'static> {
    Said {
        at,
        by: None,
        client: Some("Claude Code"),
        reason: "G2 now names the test.",
        against: Some(AGAINST.as_str()),
    }
}

/// What tells G2 of the case as it is from G2 changed.
static AGAINST: std::sync::LazyLock<String> =
    std::sync::LazyLock::new(|| the(&filed(&held(), None)).filed_against.digest());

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
    let kept = the(&review).no_longer_applies.clone();
    let revision = review.revision();
    ok(review.confirm_no_longer(held.case(), "F1", word(2000.0), Some("Bo"), 3000.0));
    assert_eq!(review.revision(), revision + 1);
    assert_eq!(
        the(&review).status,
        Status::Resolved {
            at: 3000.0,
            by: Some("Bo".to_owned()),
            note: None,
            outcome: Some(Outcome::NoLongerApplies),
            together: None,
        }
    );
    assert_eq!(the(&review).no_longer_applies, kept);
    // Resolved now: nothing waits to be confirmed.
    assert_eq!(
        code(review.confirm_no_longer(held.case(), "F1", word(2000.0), None, 4000.0)),
        (NOT_TO_CONFIRM, vec!["F1".to_owned()])
    );
}

#[test]
fn a_doubt_confirmed_is_fixed() {
    let held = held();
    let mut review = filed(&held, Some(Doubt::Rebutting));
    say(&mut review, &held, 2000.0);
    ok(review.confirm_no_longer(held.case(), "F1", word(2000.0), None, 3000.0));
    assert!(matches!(
        the(&review).status,
        Status::Resolved {
            outcome: Some(Outcome::Fixed { confirmed: true }),
            ..
        }
    ));
    // Said so in a report too, and one a person said is fixed is not.
    let mut own = filed(&held, Some(Doubt::Rebutting));
    ok(own.resolve_challenge(
        &held.view,
        "F1",
        Ending::Fixed,
        None,
        Some("Reworded."),
        3000.0,
    ));
    for (review, confirmed) in [(&review, true), (&own, false)] {
        let back = read_back(review, &held, |finding| {
            assert_eq!(finding["status"]["outcome"], "fixed");
            assert_eq!(finding["status"].get("confirmed").is_some(), confirmed);
        });
        assert_eq!(back.findings(), review.findings());
        assert_eq!(the(&back).confirmed(), confirmed);
    }
}

#[test]
fn a_finding_that_needs_work_is_not_confirmed() {
    let held = held();
    let refused = |review: &mut Review, held: &Held, said: f64| {
        let before = the(review).clone();
        let code = code(review.confirm_no_longer(held.case(), "F1", word(said), None, 9000.0));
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
    // Another given at the same time: what it says tells them apart.
    let other = Said {
        reason: "The requirement was removed.",
        ..word(2500.0)
    };
    // Or of what element: it was read as said of another.
    let elsewhere = the(&filed(&changed, None)).filed_against.digest();
    let of_another = Said {
        against: Some(&elsewhere),
        ..word(2500.0)
    };
    let of_none = Said {
        against: None,
        ..word(2500.0)
    };
    let before = the(&review).clone();
    for other in [other, of_another, of_none] {
        let told = code(review.confirm_no_longer(held.case(), "F1", other, None, 9000.0));
        assert_eq!(told.0, "AF-REVIEW-076", "{other:?}");
        assert_eq!(the(&review), &before);
    }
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
    let of_none = Said {
        against: None,
        ..word(2000.0)
    };
    ok(older.confirm_no_longer(changed.case(), "F1", of_none, None, 3000.0));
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

/// A report that says a finding was confirmed with no word it was confirmed
/// on, or as a challenge is when it is not one, is refused: there
/// is no such decision.
#[test]
fn a_report_that_says_confirmed_as_none_is_is_refused() {
    let held = held();
    for doubt in [None, Some(Doubt::Rebutting)] {
        let mut review = filed(&held, doubt);
        say(&mut review, &held, 2000.0);
        ok(review.confirm_no_longer(held.case(), "F1", word(2000.0), None, 3000.0));
        let version = &held.case().catalogue.sccg_version;
        let bytes = report::write(&review, &held.document, "a.sacm", version, 1.0);
        type Change = fn(&mut serde_json::Value);
        let changes: [(&str, Change); 6] = [
            ("no word", |finding| {
                finding
                    .as_object_mut()
                    .and_then(|finding| finding.remove("noLongerApplies"));
            }),
            ("the other kind", |finding| {
                finding["doubt"] = if finding["doubt"].is_null() {
                    "rebutting".into()
                } else {
                    serde_json::Value::Null
                };
            }),
            ("refuted", |finding| {
                finding["doubt"] = "rebutting".into();
                finding["status"]["outcome"] = "refuted".into();
            }),
            ("with itself alone", |finding| {
                finding["status"]["together"] = 1.into();
            }),
            // F1 is the only one there was.
            ("with one never filed", |finding| {
                finding["status"]["together"] = 2.into();
            }),
            ("with more than there may be", |finding| {
                finding["status"]["together"] = u32::MAX.into();
            }),
        ];
        for (said, change) in changes {
            let mut value: serde_json::Value =
                serde_json::from_slice(&bytes).unwrap_or_else(|error| panic!("{error}"));
            change(&mut value["findings"][0]);
            let bytes = serde_json::to_vec(&value).unwrap_or_default();
            assert_eq!(
                code(report::read(&bytes, held.case())),
                ("AF-REPORT-003", vec!["F1 outcome".to_owned()]),
                "{doubt:?}, {said}"
            );
        }
    }
}

/// How many were confirmed together is of a finding confirmed: of one
/// resolved otherwise it is refused, though as many were filed.
#[test]
fn a_report_that_says_together_of_one_not_confirmed_is_refused() {
    let held = held();
    let (mut review, _) = two_said(&held);
    ok(review.resolve("F1", None, Some("Reworded."), 3000.0));
    let version = &held.case().catalogue.sccg_version;
    let bytes = report::write(&review, &held.document, "a.sacm", version, 1.0);
    ok(report::read(&bytes, held.case()));
    let mut value: serde_json::Value =
        serde_json::from_slice(&bytes).unwrap_or_else(|error| panic!("{error}"));
    value["findings"][0]["status"]["together"] = 2.into();
    let bytes = serde_json::to_vec(&value).unwrap_or_default();
    assert_eq!(
        code(report::read(&bytes, held.case())),
        ("AF-REPORT-003", vec!["F1 outcome".to_owned()])
    );
}

/// What the element was when the word was given is not what it was when the
/// finding was filed: a report keeps both, in each language.
#[test]
fn a_report_keeps_what_the_element_was_when_the_word_was_given() {
    let filed_on = held();
    for (language, text) in [
        ("en", "Loss of braking is mitigated (T1)."),
        ("ja", "ブレーキの喪失は軽減される。"),
    ] {
        let mut session = Session::unbounded(filed_on.document.clone(), 0);
        if let Err(error) =
            session.set_text(&filed_on.view, "G2", TextField::Statement, text, language)
        {
            panic!("{error}");
        }
        let said_on = Held::new(session.document().clone());
        let mut review = filed(&filed_on, None);
        say(&mut review, &said_on, 2000.0);
        let back = read_back(&review, &said_on, |finding| {
            assert_ne!(
                finding["noLongerApplies"]["saidAgainst"], finding["filedAgainst"],
                "{language}"
            );
        });
        assert_eq!(back.findings(), review.findings(), "{language}");
        let standing = |held: &Held| back.standing(held.case(), the(&back));
        assert_eq!(standing(&said_on), Some(Standing::Current), "{language}");
        assert_eq!(standing(&filed_on), Some(Standing::OutOfDate), "{language}");
    }
}

/// The word a finding was confirmed on is why it is resolved, and is of what
/// the finding said: that is not changed until it is opened again. Of an open
/// one, the word goes.
#[test]
fn a_confirmed_finding_is_not_edited_and_keeps_its_word() {
    let held = held();
    let mut review = filed(&held, None);
    let content = |problem: &str| Content {
        guidelines: vec!["SU.1".to_owned()],
        problem: problem.to_owned(),
        repair: None,
        doubt: None,
    };
    say(&mut review, &held, 2000.0);
    ok(review.confirm_no_longer(held.case(), "F1", word(2000.0), None, 3000.0));
    let confirmed = the(&review).clone();
    let repaired = Content {
        repair: Some("Say when.".to_owned()),
        ..content("It may not hold.")
    };
    for other in [content("It might not hold."), repaired] {
        assert_eq!(
            code(review.edit(held.case(), "F1", other, 4000.0)),
            (CONFIRMED_NOT_EDITED, vec!["F1".to_owned()])
        );
    }
    // Saved as it is, nothing is changed.
    ok(review.edit(held.case(), "F1", content("It may not hold."), 4000.0));
    assert_eq!(the(&review), &confirmed);
    // Nor is it lost where the person says the finding is of the element now.
    let changed = reworded(&held, "G2", "Loss of braking is unlikely.");
    for case in [&held, &changed] {
        ok(review.confirm(case.case(), "F1"));
        assert!(the(&review).no_longer_applies.is_some());
        assert_eq!(review.confirmed_wrongly(), None);
    }
    ok(review.reopen_in(held.case(), "F1"));
    ok(review.confirm(held.case(), "F1"));
    say(&mut review, &held, 5000.0);
    ok(review.edit(held.case(), "F1", content("It may fail."), 6000.0));
    assert_eq!(the(&review).no_longer_applies, None);
}

#[test]
fn a_decision_is_taken_back_in_one_step_with_the_word() {
    let held = held();
    let mut review = filed(&held, None);
    let changed = reworded(&held, "G2", "Loss of braking is unlikely.");
    say(&mut review, &held, 2000.0);
    let before = the(&review).clone();
    assert_eq!(review.takes_back(None), None);
    type Decide = fn(&mut Review, &Held);
    let decisions: [(&str, &Held, Decide); 4] = [
        ("confirmed", &held, |review, held| {
            ok(review.confirm_no_longer(held.case(), "F1", word(2000.0), Some("Bo"), 3000.0));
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
        assert_eq!(review.takes_back(None), Some("F1"), "{what}");
        let revision = review.revision();
        ok(review.take_back(case.case(), "F1", None));
        assert_eq!(the(&review), &before, "{what}");
        assert_eq!(review.revision(), revision + 1, "{what}");
        // One step: there is nothing before it.
        assert_eq!(review.takes_back(None), None, "{what}");
        assert_eq!(
            code(review.take_back(case.case(), "F1", None)),
            ("AF-REVIEW-076", vec!["F1".to_owned()]),
            "{what}"
        );
    }
    // Opening again is not taking back: the word goes (#832), and comes back
    // when that is taken back.
    ok(review.resolve("F1", None, Some("Reworded."), 3000.0));
    let resolved = the(&review).clone();
    ok(review.reopen_in(held.case(), "F1"));
    assert_eq!(the(&review).no_longer_applies, None);
    ok(review.take_back(held.case(), "F1", None));
    assert_eq!(the(&review), &resolved);
    ok(review.take_back(held.case(), "F1", None));
    assert_eq!(the(&review), &before);
}

/// Undo takes back what was done last, a decision or a change of the case:
/// each decision has its place among the case's steps, named by revision.
#[test]
fn decisions_are_taken_back_the_last_first_among_the_cases_steps() {
    let held = held();
    let mut review = filed(&held, None);
    ok(review.file(
        held.case(),
        "G1",
        Content {
            guidelines: vec!["SU.1".to_owned()],
            problem: "Vague.".to_owned(),
            repair: None,
            doubt: None,
        },
        None,
        1000.0,
    ));
    let note = Some("Reworded.");
    // The case's step 3, F1, F2, then the case's step 5.
    review.at_step(Some(3));
    ok(review.resolve("F1", None, note, 2000.0));
    ok(review.resolve("F2", None, note, 2100.0));
    assert_eq!(review.takes_back(Some(5)), None);
    // That step undone, or one undone and another made.
    assert_eq!(review.takes_back(Some(3)), Some("F2"));
    // Not one before the last.
    assert_eq!(
        code(review.take_back(held.case(), "F1", Some(3))).0,
        "AF-REVIEW-076"
    );
    ok(review.take_back(held.case(), "F2", Some(3)));
    assert_eq!(review.takes_back(Some(3)), Some("F1"));
    ok(review.take_back(held.case(), "F1", Some(3)));
    assert!(
        review
            .findings()
            .iter()
            .all(|each| each.status == Status::Open)
    );
    assert_eq!(review.takes_back(Some(3)), None);
}

/// One changed since is not taken back, and says so rather than give way to
/// what was done before it; asked again, that is next.
#[test]
fn a_decision_on_a_finding_changed_since_is_refused_then_forgotten() {
    let held = held();
    let mut review = filed(&held, None);
    ok(review.resolve("F1", None, Some("Reworded."), 2000.0));
    let content = Content {
        guidelines: vec!["SU.1".to_owned()],
        problem: "It might not hold.".to_owned(),
        repair: None,
        doubt: None,
    };
    ok(review.edit(held.case(), "F1", content, 3000.0));
    assert_eq!(review.takes_back(None), Some("F1"));
    let edited = the(&review).clone();
    assert_eq!(
        code(review.take_back(held.case(), "F1", None)),
        ("AF-REVIEW-076", vec!["F1".to_owned()])
    );
    assert_eq!(the(&review), &edited);
    assert_eq!(review.takes_back(None), None);
}

/// Open again, a finding takes away the mark filed since that its pass
/// found nothing, as when it is reopened (AF-REVIEW-022, PK7).
#[test]
fn a_finding_taken_back_takes_the_mark_made_since() {
    let held = held();
    let mut review = filed(&held, None);
    let pass = the(&review).pass.clone();
    ok(review.resolve("F1", None, Some("Reworded."), 2000.0));
    ok(review.mark_nothing_found(held.case(), "G2", pass.as_deref(), None, 3000.0));
    assert_eq!(review.marks().len(), 1);
    ok(review.take_back(held.case(), "F1", None));
    assert_eq!(the(&review).status, Status::Open);
    assert!(review.marks().is_empty());
}

/// Opened again by mistake, a finding took its pass's mark: taking that back
/// brings the mark back.
#[test]
fn what_a_decision_took_away_comes_back_with_it() {
    let held = held();
    let mut review = filed(&held, None);
    let pass = the(&review).pass.clone();
    ok(review.resolve("F1", None, Some("Reworded."), 2000.0));
    ok(review.mark_nothing_found(held.case(), "G2", pass.as_deref(), None, 3000.0));
    let marks = review.marks().to_vec();
    ok(review.reopen_in(held.case(), "F1"));
    assert!(review.marks().is_empty());
    ok(review.take_back(held.case(), "F1", None));
    assert_eq!(review.marks(), marks);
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
    assert_eq!(review.takes_back(None), None);
}

/// Those confirmed together are said so in a report, which reads back as it
/// was written; one decided alone says nothing of it.
#[test]
fn issue_1929_a_report_keeps_that_findings_were_confirmed_together() {
    let held = held();
    let mut review = filed(&held, None);
    ok(review.file(
        held.case(),
        "G2",
        Content {
            guidelines: vec!["SU.1".to_owned()],
            problem: "It names no test.".to_owned(),
            repair: None,
            doubt: Some(Doubt::Undermining),
        },
        Some("Ana"),
        1000.0,
    ));
    let pass = the(&review).pass.clone();
    say(&mut review, &held, 2000.0);
    ok(review.no_longer_applies_by(
        held.case(),
        "F2",
        "G2",
        pass.as_deref(),
        "G2 now names the test.",
        None,
        Some("Claude Code"),
        2000.0,
    ));
    ok(review.confirm_together(
        held.case(),
        &[("F1", word(2000.0)), ("F2", word(2000.0))],
        Some("Bo"),
        3000.0,
    ));
    let back = read_back(&review, &held, |finding| {
        assert_eq!(finding["status"]["together"], 2);
    });
    assert_eq!(back.findings(), review.findings());
    assert!(back.findings().iter().all(Finding::confirmed));
    ok(review.take_back(held.case(), "F1", None));
    ok(review.confirm_no_longer(held.case(), "F1", word(2000.0), None, 4000.0));
    read_back(&review, &held, |finding| {
        assert_eq!(finding["status"].get("together"), None);
    });
}

/// F1 and F2 on G2, each with a word of its own that it no longer applies,
/// and what each word says.
fn two_said(held: &Held) -> (Review, [&'static str; 2]) {
    let mut review = filed(held, None);
    ok(review.file(
        held.case(),
        "G2",
        Content {
            guidelines: vec!["SU.1".to_owned()],
            problem: "It names no test.".to_owned(),
            repair: None,
            doubt: Some(Doubt::Undermining),
        },
        Some("Ana"),
        1000.0,
    ));
    let pass = the(&review).pass.clone();
    let reasons = ["The hazard is named.", "The test is named."];
    for (id, reason) in ["F1", "F2"].into_iter().zip(reasons) {
        ok(review.no_longer_applies_by(
            held.case(),
            id,
            "G2",
            pass.as_deref(),
            reason,
            None,
            Some("Claude Code"),
            2000.0,
        ));
    }
    (review, reasons)
}

/// Of several, one whose word is not the one read, or is of the element
/// before it changed, is named and none is confirmed: nothing at all of the
/// review is another after it.
#[test]
fn issue_1929_a_later_one_refused_leaves_the_earlier_as_they_were() {
    let held = held();
    let (mut review, [first, second]) = two_said(&held);
    let said = |reason: &'static str| Said {
        reason,
        ..word(2000.0)
    };
    // Something Undo has to take back, and a mark, to be left as they are.
    ok(review.file(
        held.case(),
        "G1",
        Content {
            guidelines: vec!["SU.1".to_owned()],
            problem: "Vague.".to_owned(),
            repair: None,
            doubt: None,
        },
        None,
        1000.0,
    ));
    ok(review.resolve("F3", None, Some("Reworded."), 2500.0));
    let pass = the(&review).pass.clone();
    let on_g1 = review
        .finding("F3")
        .and_then(|finding| finding.pass.clone());
    assert_eq!(on_g1, pass, "setup");
    ok(review.mark_nothing_found(held.case(), "G1", pass.as_deref(), None, 2600.0));
    let state = |review: &Review| {
        (
            review.findings().to_vec(),
            review.marks().to_vec(),
            review.revision(),
            review.takes_back(None).map(str::to_owned),
            review.takes_back_count(),
        )
    };
    let before = state(&review);
    assert_eq!(before.3.as_deref(), Some("F3"));
    let mut together = |ids: &[(&str, Said<'_>)]| {
        let refused = code(review.confirm_together(held.case(), ids, None, 3000.0));
        assert_eq!(state(&review), before);
        refused
    };
    // Each word with the other's finding.
    assert_eq!(
        together(&[("F1", said(first)), ("F2", said(first))]),
        ("AF-REVIEW-076", vec!["F2".to_owned()])
    );
    assert_eq!(
        together(&[("F1", said(second)), ("F2", said(first))]),
        ("AF-REVIEW-076", vec!["F1".to_owned()])
    );
    // F2's word is of G2 before it was reworded; F1's is said again since.
    let changed = reworded(&held, "G2", "Loss of braking is unlikely.");
    say(&mut review, &changed, 2700.0);
    let now = the(&filed(&changed, None)).filed_against.digest();
    let again = Said {
        against: Some(&now),
        ..word(2700.0)
    };
    let before = state(&review);
    assert_eq!(
        code(review.confirm_together(
            changed.case(),
            &[("F1", again), ("F2", said(second))],
            None,
            3000.0
        )),
        (NOT_TO_CONFIRM, vec!["F2".to_owned()])
    );
    assert_eq!(state(&review), before);
}

/// Confirmed together, they are not taken back where a later one changed
/// since: it is named, and the others stay as they are.
#[test]
fn issue_1929_a_later_one_changed_since_is_named_and_none_taken_back() {
    let held = held();
    let (mut review, reasons) = two_said(&held);
    let said = reasons.map(|reason| Said {
        reason,
        ..word(2000.0)
    });
    ok(review.confirm_together(
        held.case(),
        &[("F1", said[0]), ("F2", said[1])],
        None,
        3000.0,
    ));
    assert_eq!(review.takes_back_count(), 2);
    ok(review.remove_in(&held.view, "F2"));
    let left = review.findings().to_vec();
    assert_eq!(
        code(review.take_back(held.case(), "F1", None)),
        ("AF-REVIEW-076", vec!["F2".to_owned()])
    );
    assert_eq!(review.findings(), left);
    assert!(the(&review).confirmed());
}
