//! A reviewer's own finding amended or withdrawn while the review is under
//! way (#997): what it said before kept with when and by which client, a
//! withdrawn one kept and never counted open, each refused once the person
//! acted on it; and the identifiers a finding's text names that no node has.

use af_gsn::view::{View, view};
use af_review::amend::{Amend, KEPT};
use af_review::{
    Case, Content, FINDING_ANSWERED, FINDING_RESOLVED, FINDING_UNKNOWN, FINDING_WITHDRAWN,
    NO_PROBLEM, Review, Status, unknown_identifiers,
};
use af_sccg::{Catalogue, built_in};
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

fn content(problem: &str) -> Content {
    Content {
        guidelines: vec!["SU.1".to_owned()],
        problem: problem.to_owned(),
        repair: Some("Cite clippy.toml.".to_owned()),
        doubt: None,
    }
}

fn problem(text: &str) -> Amend {
    Amend {
        problem: Some(text.to_owned()),
        ..Amend::default()
    }
}

/// A review with F1 filed on G1 by an agent.
fn filed(document: &Document, view: &View) -> Review {
    let mut review = Review::new();
    review
        .file_by(
            case(document, view),
            "G1",
            content("Cites crates/sacm/clippy.toml."),
            Some("Ana"),
            Some("Claude Code"),
            1.0,
        )
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    review
}

fn code<T: std::fmt::Debug>(result: Result<T, af_review::Refusal>) -> (&'static str, Vec<String>) {
    match result {
        Ok(done) => panic!("not refused: {done:?}"),
        Err(refusal) => (refusal.code, refusal.arguments),
    }
}

#[test]
fn an_amended_finding_says_the_new_text_and_keeps_what_it_said_before() {
    let document = parse();
    let shown = view(&document, "en");
    let mut review = filed(&document, &shown);
    let revision = review.revision();
    let finding = review
        .amend_by(
            case(&document, &shown),
            "F1",
            problem("Cites clippy.toml at the repository root."),
            Some("Claude Code"),
            2.0,
        )
        .unwrap_or_else(|refusal| panic!("{refusal:?}"))
        .clone();
    assert_eq!(finding.problem, "Cites clippy.toml at the repository root.");
    assert_eq!(finding.repair.as_deref(), Some("Cite clippy.toml."));
    assert_eq!(finding.status, Status::Open);
    assert_eq!(finding.edited_at, Some(2.0));
    assert_eq!(finding.amended.len(), 1);
    let was = &finding.amended[0];
    assert_eq!(was.problem, "Cites crates/sacm/clippy.toml.");
    assert_eq!(was.repair.as_deref(), Some("Cite clippy.toml."));
    assert_eq!(was.guidelines, vec!["SU.1".to_owned()]);
    assert_eq!((was.at, was.client.as_deref()), (2.0, Some("Claude Code")));
    assert!(review.revision() > revision);
    // The same text again changes nothing, and keeps nothing.
    let revision = review.revision();
    let again = review
        .amend_by(
            case(&document, &shown),
            "F1",
            problem("Cites clippy.toml at the repository root."),
            Some("Claude Code"),
            3.0,
        )
        .unwrap_or_else(|refusal| panic!("{refusal:?}"))
        .clone();
    assert_eq!(again.amended.len(), 1);
    assert_eq!(review.revision(), revision);
    // A repair given blank is taken away; a blank problem is refused.
    let cleared = review
        .amend_by(
            case(&document, &shown),
            "F1",
            Amend {
                repair: Some(" ".to_owned()),
                ..Amend::default()
            },
            Some("Claude Code"),
            4.0,
        )
        .unwrap_or_else(|refusal| panic!("{refusal:?}"))
        .clone();
    assert_eq!(cleared.repair, None);
    assert_eq!(cleared.amended.len(), 2);
    assert_eq!(
        code(review.amend_by(case(&document, &shown), "F1", problem(" "), None, 5.0)),
        (NO_PROBLEM, Vec::new())
    );
    assert_eq!(
        code(review.amend_by(case(&document, &shown), "F9", problem("x"), None, 5.0)),
        (FINDING_UNKNOWN, vec!["F9".to_owned()])
    );
}

#[test]
fn an_amended_finding_keeps_the_text_it_was_filed_with_and_the_latest() {
    let document = parse();
    let shown = view(&document, "en");
    let mut review = filed(&document, &shown);
    for each in 0..KEPT + 3 {
        review
            .amend_by(
                case(&document, &shown),
                "F1",
                problem(&format!("Text {each}.")),
                Some("Claude Code"),
                2.0 + f64::from(u32::try_from(each).unwrap_or_default()),
            )
            .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    }
    let amended = &review.findings()[0].amended;
    assert_eq!(amended.len(), KEPT);
    assert_eq!(amended[0].problem, "Cites crates/sacm/clippy.toml.");
    assert_eq!(amended[KEPT - 1].problem, format!("Text {}.", KEPT + 1));
    assert_eq!(review.findings()[0].problem, format!("Text {}.", KEPT + 2));
}

#[test]
fn a_withdrawn_finding_is_kept_withdrawn_and_is_not_open() {
    let document = parse();
    let shown = view(&document, "en");
    let mut review = filed(&document, &shown);
    let finding = review
        .withdraw_by("F1", 2.0)
        .unwrap_or_else(|refusal| panic!("{refusal:?}"))
        .clone();
    assert_eq!(finding.status, Status::Withdrawn { at: 2.0 });
    assert_eq!(finding.problem, "Cites crates/sacm/clippy.toml.");
    assert_eq!(review.findings().len(), 1);
    // Withdrawn, it is neither amended nor withdrawn again.
    assert_eq!(
        code(review.withdraw_by("F1", 3.0)),
        (FINDING_WITHDRAWN, vec!["F1".to_owned()])
    );
    assert_eq!(
        code(review.amend_by(case(&document, &shown), "F1", problem("x"), None, 3.0)),
        (FINDING_WITHDRAWN, vec!["F1".to_owned()])
    );
    // The person can still remove it (#1853).
    assert!(review.clone().remove_in(&shown, "F1").is_ok());
    // The person does not reopen it, and a later review does not cite it:
    // each is told it is withdrawn, not that the person acted on it.
    assert_eq!(
        code(review.reopen_in(case(&document, &shown), "F1")),
        (FINDING_WITHDRAWN, vec!["F1".to_owned()])
    );
    assert_eq!(
        code(review.still_applies_by(
            "F1",
            &finding.node,
            finding.pass.as_deref(),
            None,
            Some("Claude Code"),
            3.0
        )),
        (FINDING_WITHDRAWN, vec!["F1".to_owned()])
    );
    assert_eq!(review.findings()[0].status, Status::Withdrawn { at: 2.0 });
}

#[test]
fn once_the_person_acted_on_a_finding_it_is_not_amended_or_withdrawn() {
    let document = parse();
    let shown = view(&document, "en");
    // Resolved.
    let mut review = filed(&document, &shown);
    review
        .resolve("F1", Some("Bo"), Some("Fixed."), 2.0)
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    assert_eq!(
        code(review.amend_by(case(&document, &shown), "F1", problem("x"), None, 3.0)),
        (FINDING_RESOLVED, vec!["F1".to_owned()])
    );
    assert_eq!(
        code(review.withdraw_by("F1", 3.0)),
        (FINDING_RESOLVED, vec!["F1".to_owned()])
    );
    // Answered by a proposal the person accepted, the finding left open.
    let mut review = filed(&document, &shown);
    let proposal = review
        .start(&document, Some("F1"), Some("Bo"), 2.0)
        .unwrap_or_else(|refusal| panic!("{refusal:?}"))
        .id
        .clone();
    let mut copy = af_session::Session::unbounded(document.clone(), 1);
    let now = view(copy.document(), "en");
    copy.set_text(
        &now,
        "G1",
        af_gsn::commands::TextField::Statement,
        "Reworded.",
        "en",
    )
    .unwrap_or_else(|error| panic!("{error}"));
    review
        .record(copy.steps())
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    review
        .close(&document, copy.document(), 2.5)
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    let mut session = af_session::Session::new(document.clone(), 1);
    // Accepted with F1 left open, it is as any open finding (#1929).
    let mut left = review.clone();
    left.accept(
        &proposal,
        &mut af_session::Session::new(document.clone(), 1),
        "en",
        None,
        Some("Bo"),
        3.0,
    )
    .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    assert_eq!(left.findings()[0].status, Status::Open);
    left.amend_by(case(&document, &shown), "F1", problem("x"), None, 4.0)
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    assert_eq!(left.findings()[0].problem, "x");
    left.withdraw_by("F1", 4.0)
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    // Resolved by the accept, it is the person's.
    let note = Some("Accepted.");
    review
        .accept(&proposal, &mut session, "en", note, Some("Bo"), 3.0)
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    assert_eq!(
        code(review.amend_by(case(&document, &shown), "F1", problem("x"), None, 4.0)),
        (FINDING_ANSWERED, vec!["F1".to_owned(), proposal.clone()])
    );
    assert_eq!(
        code(review.withdraw_by("F1", 4.0)),
        (FINDING_ANSWERED, vec!["F1".to_owned(), proposal])
    );
}

#[test]
fn guidelines_amended_are_checked_against_the_node() {
    let document = parse();
    let shown = view(&document, "en");
    let mut review = filed(&document, &shown);
    let refused = review.amend_by(
        case(&document, &shown),
        "F1",
        Amend {
            guidelines: Some(vec!["NO.SUCH".to_owned()]),
            ..Amend::default()
        },
        None,
        2.0,
    );
    assert_eq!(code(refused).0, af_review::GUIDELINE_UNKNOWN);
    assert!(review.findings()[0].amended.is_empty());
}

#[test]
fn an_identifier_no_node_has_is_named_and_others_are_not() {
    let document = parse();
    let shown = view(&document, "en");
    // The case has G1, G2, S1, A1 and Sn1: Sn15 and G7 are of its kinds
    // and no node's; F3, R1 and SHA256 are of none of its kinds.
    assert_eq!(
        unknown_identifiers(
            &shown,
            &[
                "Sn15 and G7 cite G1; see F3, R1, SHA256 and Sn1.",
                "G7 again, and A1."
            ]
        ),
        vec!["Sn15".to_owned(), "G7".to_owned()]
    );
    assert!(unknown_identifiers(&shown, &["Sn1 supports G2 under S1."]).is_empty());
    // A dot within a word is hierarchical numbering; one after it ends a
    // sentence.
    assert_eq!(
        unknown_identifiers(&shown, &["G1.2 differs from G1. So does Sn15."]),
        vec!["G1.2".to_owned(), "Sn15".to_owned()]
    );
}

/// #1753: withdrawn while the person's Resolve form was open, it is not
/// resolved, nor a challenge resolved or recorded in the case.
#[test]
fn issue_1753_a_withdrawn_finding_is_neither_resolved_nor_recorded() {
    let document = parse();
    let shown = view(&document, "en");
    let withdrawn = (FINDING_WITHDRAWN, vec!["F1".to_owned()]);
    let mut review = filed(&document, &shown);
    if let Err(refusal) = review.withdraw_by("F1", 2.0) {
        panic!("{refusal:?}");
    }
    assert_eq!(code(review.resolve("F1", None, None, 3.0)), withdrawn);
    assert_eq!(review.findings()[0].status, Status::Withdrawn { at: 2.0 });

    let mut review = Review::new();
    let content = Content {
        guidelines: vec!["SU.1".to_owned()],
        problem: "It may not hold.".to_owned(),
        repair: None,
        doubt: Some(af_review::Doubt::Rebutting),
    };
    let client = Some("Claude Code");
    if let Err(refusal) = review.file_by(case(&document, &shown), "G1", content, None, client, 1.0)
    {
        panic!("{refusal:?}");
    }
    if let Err(refusal) = review.withdraw_by("F1", 2.0) {
        panic!("{refusal:?}");
    }
    for ending in [
        af_review::challenge::Ending::Fixed,
        af_review::challenge::Ending::Refuted,
    ] {
        assert_eq!(
            code(review.resolve_challenge(&shown, "F1", ending, None, Some("Why."), 3.0)),
            withdrawn
        );
    }
    assert_eq!(code(review.recordable(&shown, "F1")), withdrawn);
    assert_eq!(
        code(review.refutable(&shown, "F1", Some("Why."))),
        withdrawn
    );
    assert_eq!(review.findings()[0].status, Status::Withdrawn { at: 2.0 });
}

/// #1853: an agent's own finding given another guideline is of the role its
/// node has now, as one a person edits is; given other words, of the one it
/// was filed on.
#[test]
fn issue_1853_a_finding_amended_to_another_guideline_is_of_the_role_its_node_has_now() {
    let document = parse();
    let shown = view(&document, "en");
    let mut review = filed(&document, &shown);
    let json = serde_json::to_string(&review).unwrap_or_else(|error| panic!("{error}"));
    let evidence = json.replace("\"role\":\"claim\"", "\"role\":\"evidence\"");
    assert_ne!(evidence, json, "setup: {json}");
    review.restore(
        serde_json::from_str(&evidence).unwrap_or_else(|error| panic!("{error}")),
        &document,
    );
    let at = case(&document, &shown);
    let mut role = |amend: Amend| {
        review
            .amend_by(at, "F1", amend, None, 2.0)
            .map(|finding| finding.filed_against.role.clone())
            .unwrap_or_else(|refusal| panic!("{refusal:?}"))
    };
    assert_eq!(role(problem("Other words.")), "evidence");
    assert_eq!(
        role(Amend {
            guidelines: Some(vec!["CL.1".to_owned()]),
            ..Amend::default()
        }),
        "claim"
    );
}
