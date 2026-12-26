//! Review requests (milestone 5, step 2, DL16): kept in the review, one
//! active at a time, the next replacing it; withdrawn or dismissed by the
//! user; ids never given twice, also after a review is restored.

use af_gsn::view::view;
use af_review::{
    Case, NODE_UNKNOWN, PROPOSING, REQUEST_EMPTY, REQUEST_ENDED, REQUEST_UNKNOWN, RequestScope,
    RequestStatus, Review,
};
use af_sccg::built_in;
use sacm::model::Document;
use sacm::xmi::{self, Mode, ReadOptions};

const CASE: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="p"><name content="P"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G1"><name content="G1"/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G2"><name content="G2"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="I1" source="G2" target="G1"><name content="I1"/></argumentElement>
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

fn with_case<T>(document: &Document, run: impl FnOnce(Case<'_>) -> T) -> T {
    let view = view(document, "en");
    run(Case {
        document,
        view: &view,
        catalogue: built_in().unwrap_or_else(|error| panic!("{error:?}")),
    })
}

fn ask(
    review: &mut Review,
    document: &Document,
    nodes: &[&str],
    at: f64,
) -> Result<String, (&'static str, Vec<String>)> {
    with_case(document, |case| {
        review
            .ask(
                case,
                RequestScope::Branch,
                nodes.iter().map(|node| (*node).to_owned()).collect(),
                Some("Ana"),
                at,
            )
            .map(|request| request.id.clone())
            .map_err(|refusal| (refusal.code, refusal.arguments))
    })
}

#[test]
fn asking_again_replaces_the_active_request() {
    let document = parse();
    let mut review = Review::new();
    assert!(review.is_empty());
    assert_eq!(review.next_request(), "R1");
    let revision = review.revision();
    assert_eq!(
        ask(&mut review, &document, &["G1", "G2"], 1.0)
            .ok()
            .as_deref(),
        Some("R1")
    );
    // A change to the review: it is no longer empty, and its revision goes up.
    assert!(!review.is_empty());
    assert!(review.revision() > revision);
    let first = &review.requests()[0];
    assert_eq!(
        (
            first.scope,
            first.nodes.as_slice(),
            first.by.as_deref(),
            first.at
        ),
        (
            RequestScope::Branch,
            ["G1".to_owned(), "G2".to_owned()].as_slice(),
            Some("Ana"),
            1.0
        )
    );
    assert_eq!(
        ask(&mut review, &document, &["G2"], 2.0).ok().as_deref(),
        Some("R2")
    );
    assert_eq!(
        review.requests()[0].status,
        RequestStatus::Replaced { at: 2.0 }
    );
    assert_eq!(
        review.active_request().map(|request| request.id.as_str()),
        Some("R2")
    );
}

#[test]
fn withdrawn_or_dismissed_it_ends_and_ends_once() {
    let document = parse();
    let mut review = Review::new();
    let _ = ask(&mut review, &document, &["G1"], 1.0);
    assert_eq!(
        review
            .withdraw_request("R1", 2.0)
            .map(|request| request.status.clone())
            .ok(),
        Some(RequestStatus::Withdrawn { at: 2.0 })
    );
    assert!(review.active_request().is_none());
    // Ended: not again, nor dismissed.
    let again = review.withdraw_request("R1", 3.0).map(|_| ());
    let dismissed = review.dismiss_request("R1", 3.0).map(|_| ());
    for refused in [again, dismissed] {
        assert_eq!(
            refused.map_err(|refusal| (refusal.code, refusal.arguments)),
            Err((REQUEST_ENDED, vec!["R1".to_owned()]))
        );
    }
    let _ = ask(&mut review, &document, &["G1"], 4.0);
    assert_eq!(
        review
            .dismiss_request("R2", 5.0)
            .map(|request| request.status.clone())
            .ok(),
        Some(RequestStatus::Dismissed { at: 5.0 })
    );
    assert_eq!(
        review
            .withdraw_request("R9", 6.0)
            .map(|_| ())
            .map_err(|refusal| (refusal.code, refusal.arguments)),
        Err((REQUEST_UNKNOWN, vec!["R9".to_owned()]))
    );
}

#[test]
fn a_request_names_nodes_of_the_case() {
    let document = parse();
    let mut review = Review::new();
    assert_eq!(
        ask(&mut review, &document, &[], 1.0),
        Err((REQUEST_EMPTY, Vec::new()))
    );
    assert_eq!(
        ask(&mut review, &document, &["G1", "G7"], 1.0),
        Err((NODE_UNKNOWN, vec!["G7".to_owned()]))
    );
    // Nothing was asked: the next is still R1.
    assert!(review.requests().is_empty());
    assert_eq!(review.next_request(), "R1");
}

/// Asking and dismissing wait while a proposal is open (PP8); cancelling
/// does not, as an agent still files then (AU5; RP4 of the review progress
/// plan).
#[test]
fn not_while_a_proposal_is_open_but_a_cancel() {
    let document = parse();
    let mut review = Review::new();
    let _ = ask(&mut review, &document, &["G1"], 1.0);
    let started = review
        .start(&document, None, None, 2.0)
        .map(|proposal| proposal.id.clone());
    assert_eq!(started.ok().as_deref(), Some("P1"));
    assert_eq!(
        ask(&mut review, &document, &["G1"], 3.0).map_err(|refused| refused.0),
        Err(PROPOSING)
    );
    assert_eq!(
        review
            .dismiss_request("R1", 3.0)
            .map(|_| ())
            .map_err(|refusal| refusal.code),
        Err(PROPOSING)
    );
    assert_eq!(
        review
            .withdraw_request("R1", 3.0)
            .map(|request| request.status.clone())
            .map_err(|refusal| refusal.code),
        Ok(RequestStatus::Withdrawn { at: 3.0 })
    );
}

#[test]
fn ids_are_never_given_twice_after_a_restore() {
    let document = parse();
    let mut kept = Review::new();
    for at in [1.0, 2.0, 3.0] {
        let _ = ask(&mut kept, &document, &["G1"], at);
    }
    // As a recovery copy holds it.
    let json = serde_json::to_string(&kept).unwrap_or_default();
    let back: Review = serde_json::from_str(&json).unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(back.requests(), kept.requests());
    let mut review = Review::new();
    review.restore(back, &document);
    assert_eq!(
        review.active_request().map(|request| request.id.as_str()),
        Some("R3")
    );
    assert_eq!(
        ask(&mut review, &document, &["G2"], 4.0).ok().as_deref(),
        Some("R4")
    );
    // A review with none writes none, as one before requests did.
    let none = serde_json::to_value(Review::new()).unwrap_or_default();
    assert!(none.get("requests").is_none() && none.get("lastRequest").is_none());
}

/// Were two requests ever to have one id, the active one is the one ended:
/// it is what the user sees and cancels.
#[test]
fn the_active_request_is_ended_whatever_has_its_id() {
    let document = parse();
    let mut kept = Review::new();
    for at in [1.0, 2.0] {
        let _ = ask(&mut kept, &document, &["G1"], at);
    }
    let mut json = serde_json::to_value(&kept).unwrap_or_default();
    json["requests"][0]["id"] = "R2".into();
    let mut review: Review = serde_json::from_value(json).unwrap_or_else(|error| panic!("{error}"));
    assert!(!review.ids_in_order(), "a copy of it is not read");
    assert!(review.withdraw_request("R2", 3.0).is_ok());
    assert!(review.active_request().is_none());
}
