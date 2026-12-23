//! What was decided of a report a change affects (WC8, WC9, #1489): it
//! answers one change alone, says why, and is kept in the report.

use af_gsn::view::view;
use af_review::report::{self, FIELD_UNKNOWN, MALFORMED};
use af_review::{Case, ChangedInput, Decision, Review, Suggestion, Verdict, question};
use sacm::model::Document;
use sacm::xmi::{self, Mode, ReadOptions};
use serde_json::Value;

fn case() -> Document {
    let path = format!(
        "{}/../../testdata/sacm/assurance-forge-braking-example.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"));
    xmi::read(&bytes, &ReadOptions::default().with_mode(Mode::Strict))
        .unwrap_or_else(|error| panic!("setup: {error:?}"))
        .into_document()
}

fn input(key: &str, examined: &[&str], now: &str) -> ChangedInput {
    ChangedInput {
        key: key.to_owned(),
        name: None,
        examined: examined.iter().map(|&each| each.to_owned()).collect(),
        now: now.to_owned(),
    }
}

fn valid(report: &str, about: Vec<ChangedInput>, reason: Option<&str>) -> Decision {
    Decision {
        report: report.to_owned(),
        name: Some("FIT-07".to_owned()),
        version: Some("1".to_owned()),
        verdict: Verdict::StillValid,
        reason: reason.map(str::to_owned),
        by: Some("Bo".to_owned()),
        at: 5.0,
        change: "Design baseline 4.3".to_owned(),
        about,
        suggested_by: None,
    }
}

fn suggestion(report: &str, about: Vec<ChangedInput>, reason: &str) -> Suggestion {
    Suggestion {
        report: report.to_owned(),
        name: Some("FIT-07".to_owned()),
        version: Some("1".to_owned()),
        verdict: Verdict::StillValid,
        reason: reason.to_owned(),
        client: "Claude Code".to_owned(),
        at: 4.0,
        change: "Design baseline 4.3".to_owned(),
        about,
    }
}

fn decide(review: &mut Review, decision: Decision) {
    review
        .decide(decision)
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
}

fn code(result: Result<impl Sized, af_review::Refusal>) -> &'static str {
    match result {
        Ok(_) => panic!("not refused"),
        Err(refusal) => refusal.code,
    }
}

fn read(bytes: &[u8], case: &Document) -> Result<Review, af_review::Refusal> {
    let catalogue = af_sccg::built_in().unwrap_or_else(|error| panic!("{error:?}"));
    report::read(
        bytes,
        Case {
            document: case,
            view: &view(case, "en"),
            catalogue,
        },
    )
}

#[test]
fn wc9_a_decision_answers_the_change_it_was_made_for_alone() {
    let mut review = Review::new();
    let about = vec![
        input("unit", &["4.1", "4.2"], "4.3"),
        input("pad", &["1"], "2"),
    ];
    decide(
        &mut review,
        valid("FIT", about.clone(), Some("Logging only.")),
    );
    let made = review
        .decision(&question("FIT", Some("1"), &about))
        .cloned();
    let made = made.unwrap_or_else(|| panic!("decided"));
    assert_eq!(made.reason.as_deref(), Some("Logging only."));
    assert_eq!(made.by.as_deref(), Some("Bo"));
    // Neither the order nor a name asks again.
    let mut turned = vec![
        input("pad", &["1"], "2"),
        input("unit", &["4.2", "4.1"], "4.3"),
    ];
    turned[0].name = Some("Pad".to_owned());
    assert!(
        review
            .decision(&question("FIT", Some("1"), &turned))
            .is_some()
    );
    // Another version, one examined besides, another item, another report do.
    for other in [
        vec![
            input("unit", &["4.1", "4.2"], "4.4"),
            input("pad", &["1"], "2"),
        ],
        vec![input("unit", &["4.2"], "4.3"), input("pad", &["1"], "2")],
        vec![input("unit", &["4.1", "4.2"], "4.3")],
        Vec::new(),
    ] {
        assert_eq!(
            review.decision(&question("FIT", Some("1"), &other)),
            None,
            "{other:?}"
        );
    }
    assert_eq!(review.decision(&question("DFA", Some("1"), &about)), None);
    // So does a new issue of the report itself.
    assert_eq!(review.decision(&question("FIT", Some("2"), &about)), None);

    // Decided again for the same change, it is replaced; for another, both
    // are kept.
    let revision = review.revision();
    let mut again = valid("FIT", turned, None);
    again.verdict = Verdict::NeedsNewEvidence;
    decide(&mut review, again);
    assert_eq!(review.decisions().len(), 1);
    assert_eq!(review.decisions()[0].verdict, Verdict::NeedsNewEvidence);
    assert_eq!(review.revision(), revision + 1);
    let later = vec![input("unit", &["4.2"], "4.4")];
    decide(&mut review, valid("FIT", later.clone(), Some("As before.")));
    assert_eq!(review.decisions().len(), 2);
    review
        .undecide("FIT", &question("FIT", Some("1"), &later))
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    assert_eq!(review.decisions().len(), 1);
    assert_eq!(
        code(review.undecide("FIT", &question("FIT", Some("1"), &later))),
        "AF-REVIEW-063"
    );
}

#[test]
fn wc8_still_valid_needs_a_reason_and_something_changed() {
    let mut review = Review::new();
    let about = vec![input("unit", &["4.2"], "4.3")];
    for reason in [None, Some(" \n")] {
        assert_eq!(
            code(review.decide(valid("FIT", about.clone(), reason))),
            "AF-REVIEW-062"
        );
    }
    assert_eq!(
        code(review.decide(valid("FIT", Vec::new(), Some("Why.")))),
        "AF-REVIEW-061"
    );
    assert!(review.is_empty());
    assert_eq!(review.revision(), 0);
}

#[test]
fn a_review_with_a_decision_reads_back() {
    let case = case();
    let mut review = Review::new();
    let about = vec![input("unit", &["4.2"], "4.3")];
    decide(&mut review, valid("FIT", about, Some("Logging only.")));
    assert!(!review.is_empty());
    let bytes = report::write(&review, &case, "brake.sacm", "0.12.2", 10.0);
    let file: Value = serde_json::from_slice(&bytes).unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(file["reviewers"][0], "Bo");
    assert_eq!(file["decisions"][0]["verdict"], "stillValid");
    assert_eq!(file["decisions"][0]["about"][0]["now"], "4.3");
    let back = read(&bytes, &case).unwrap_or_else(|refusal| panic!("{refusal:?}"));
    assert_eq!(back.decisions(), review.decisions());
    let mut restored = Review::new();
    restored.restore(back, &case);
    assert_eq!(restored.decisions(), review.decisions());

    let refused = |change: &dyn Fn(&mut Value)| {
        let mut other = file.clone();
        change(&mut other);
        code(read(other.to_string().as_bytes(), &case))
    };
    assert_eq!(
        refused(&|file| file["decisions"][0]["more"] = 1.into()),
        FIELD_UNKNOWN
    );
    assert_eq!(
        refused(&|file| file["decisions"][0]["reason"] = Value::Null),
        MALFORMED
    );
    assert_eq!(
        refused(&|file| file["decisions"][0]["about"] = Value::Array(Vec::new())),
        MALFORMED
    );
    assert_eq!(
        refused(&|file| {
            let twice = file["decisions"][0].clone();
            if let Some(all) = file["decisions"].as_array_mut() {
                all.push(twice);
            }
        }),
        MALFORMED
    );
}

#[test]
fn very_many_decisions_are_read_in_one_pass() {
    let case = case();
    let mut review = Review::new();
    decide(
        &mut review,
        valid("FIT", vec![input("unit", &["4.2"], "0")], Some("Why.")),
    );
    let bytes = report::write(&review, &case, "brake.sacm", "0.12.2", 10.0);
    let mut file: Value = serde_json::from_slice(&bytes).unwrap_or_else(|error| panic!("{error}"));
    let one = file["decisions"][0].clone();
    file["decisions"] = (0..50_000)
        .map(|now| {
            let mut each = one.clone();
            each["about"][0]["now"] = now.to_string().into();
            each
        })
        .collect();
    let started = std::time::Instant::now();
    let back = read(file.to_string().as_bytes(), &case);
    assert_eq!(
        back.map(|review| review.decisions().len()).ok(),
        Some(50_000)
    );
    // Compared two by two it is over a billion comparisons: minutes.
    assert!(started.elapsed().as_secs() < 30, "{:?}", started.elapsed());
}

#[test]
fn wc11_a_suggestion_decides_nothing_and_is_the_agents_only_as_it_stood() {
    let about = || vec![input("unit", &["4.2"], "4.3")];
    let asked = question("FIT", Some("1"), &about());
    let mut review = Review::new();
    assert_eq!(
        code(review.suggest(suggestion("FIT", Vec::new(), "Why."))),
        af_review::NOTHING_TO_DECIDE
    );
    assert_eq!(
        code(review.suggest(suggestion("FIT", about(), " "))),
        af_review::SUGGESTED_WITHOUT_REASON
    );
    assert!(review.is_empty());
    for reason in ["First.", " Logging only. "] {
        review
            .suggest(suggestion("FIT", about(), reason))
            .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    }
    // The later in place of the earlier; and nothing is decided.
    assert_eq!(review.suggestions().len(), 1);
    assert_eq!(review.decision(&asked), None);
    assert!(!review.is_empty());

    let by = |review: &Review| {
        review
            .decision(&asked)
            .and_then(|each| each.suggested_by.clone())
    };
    // The person's own reason, or verdict, is theirs, whatever they claim.
    let mut own = valid("FIT", about(), Some("Read it myself."));
    own.suggested_by = Some("Someone".to_owned());
    decide(&mut review, own);
    assert_eq!(by(&review), None);
    let mut other = valid("FIT", about(), Some("Logging only."));
    other.verdict = Verdict::NeedsNewEvidence;
    decide(&mut review, other);
    assert_eq!(by(&review), None);
    decide(&mut review, valid("FIT", about(), Some("Logging only.")));
    assert_eq!(by(&review).as_deref(), Some("Claude Code"));

    // Decided, it is the person's: no agent suggests another.
    assert_eq!(
        code(review.suggest(suggestion("FIT", about(), "Else."))),
        af_review::DECIDED_ALREADY
    );
    // Taken back, the suggestion is there still, until dismissed.
    assert!(review.undecide("FIT", &asked).is_ok());
    let made = review.suggestion(&asked).map_or(0.0, |each| each.at);
    assert_eq!(review.waiting_suggestions().count(), 1);

    // Another in its place is not the one read: neither taken nor lost.
    let mut later = suggestion("FIT", about(), "Read it whole.");
    later.at = made + 1.0;
    later.client = "Other".to_owned();
    assert!(review.suggest(later).is_ok());
    for result in [
        review.accept_suggestion("FIT", &asked, made, Some("Bo"), 9.0),
        review.dismiss("FIT", &asked, made),
    ] {
        assert_eq!(code(result), af_review::SUGGESTION_UNKNOWN);
    }
    assert_eq!(review.decision(&asked), None);
    assert!(
        review
            .accept_suggestion("FIT", &asked, made + 1.0, Some("Bo"), 9.0)
            .is_ok()
    );
    let decision = review
        .decision(&asked)
        .unwrap_or_else(|| panic!("accepted"));
    assert_eq!(decision.reason.as_deref(), Some("Read it whole."));
    assert_eq!(decision.by.as_deref(), Some("Bo"));
    assert_eq!(by(&review).as_deref(), Some("Other"));
    // Decided on, it waits no more, and is there again when taken back.
    assert_eq!(review.waiting_suggestions().count(), 0);
    assert!(review.undecide("FIT", &asked).is_ok());
    assert_eq!(review.waiting_suggestions().count(), 1);
    assert!(review.dismiss("FIT", &asked, made + 1.0).is_ok());
    assert_eq!(
        code(review.dismiss("FIT", &asked, made + 1.0)),
        af_review::SUGGESTION_UNKNOWN
    );
    assert!(review.is_empty());
}

#[test]
fn a_review_with_a_suggestion_reads_back() {
    let case = case();
    let mut review = Review::new();
    review
        .suggest(suggestion(
            "FIT",
            vec![input("unit", &["4.2"], "4.3")],
            "Why.",
        ))
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    let bytes = report::write(&review, &case, "brake.sacm", "0.12.2", 10.0);
    let file: Value = serde_json::from_slice(&bytes).unwrap_or_else(|error| panic!("{error}"));
    let back = read(&bytes, &case).unwrap_or_else(|refusal| panic!("{refusal:?}"));
    assert_eq!(back.suggestions(), review.suggestions());
    let mut restored = Review::new();
    restored.restore(back, &case);
    assert_eq!(restored.suggestions(), review.suggestions());

    let refused = |change: &dyn Fn(&mut Value)| {
        let mut other = file.clone();
        change(&mut other);
        code(read(other.to_string().as_bytes(), &case))
    };
    assert_eq!(
        refused(&|file| file["suggestions"][0]["more"] = 1.into()),
        FIELD_UNKNOWN
    );
    assert_eq!(
        refused(&|file| file["suggestions"][0]["reason"] = " ".into()),
        MALFORMED
    );
    assert_eq!(
        refused(&|file| {
            let twice = file["suggestions"][0].clone();
            if let Some(all) = file["suggestions"].as_array_mut() {
                all.push(twice);
            }
        }),
        MALFORMED
    );
}
