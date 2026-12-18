//! A piece of evidence stops citing an `Artifact` or a `Resource`, against
//! `testdata/sacm/evidence.sacm.xmi`: W104 of
//! `docs/standards/sacm-gsn-mapping.md` (issue #1380). Each stop is checked
//! to remove only the citation, never the element, to leave every other
//! citer as it was, to write strictly, read back as made and leave the file
//! valid.

use af_gsn::view::view;
use af_registers::edit::{LocationError, Refusal, Uncited, stop_citing};
use af_registers::evidence::{Citable, citable, evidence};
use sacm::model::{Document, ReferenceEnd};
use sacm::xmi::{self, Mode, ReadOptions, WriteOptions};

fn read(bytes: &[u8]) -> Document {
    match xmi::read(bytes, &ReadOptions::default().with_mode(Mode::Strict)) {
        Ok(output) => {
            assert!(
                output.diagnostics().is_empty(),
                "{:?}",
                output.diagnostics()
            );
            output.into_document()
        }
        Err(error) => panic!("a strict read refused it: {error:?}"),
    }
}

fn sample() -> Document {
    let path = format!(
        "{}/../../testdata/sacm/evidence.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"));
    read(&bytes)
}

/// The document written strictly and read back, checked valid and the same.
fn strict(document: &Document) -> Document {
    let written = xmi::write(document, &WriteOptions::default().with_mode(Mode::Strict))
        .unwrap_or_else(|error| panic!("a strict write refused it: {error:?}"));
    let back = read(written.as_bytes());
    assert_eq!(sacm::validation::validate(&back), []);
    assert!(back == *document, "it did not read back as made");
    back
}

fn stopped(
    document: &mut Document,
    evidence: &str,
    element: &str,
) -> Result<Uncited, LocationError> {
    let drawn = view(document, "en");
    stop_citing(document, &drawn, evidence, element)
}

fn refusal(result: Result<Uncited, LocationError>) -> Refusal {
    match result {
        Err(LocationError::Refused(refusal)) => refusal,
        other => panic!("expected a refusal, got {other:?}"),
    }
}

/// What the reference `id` cites by id, in order.
fn cites(document: &Document, id: &str) -> Vec<String> {
    document
        .get(id)
        .map(|reference| {
            reference
                .references(ReferenceEnd::ReferencedArtifactElement)
                .iter()
                .map(|id| id.as_str().to_owned())
                .collect()
        })
        .unwrap_or_default()
}

fn by(rows: &[Citable], id: &str) -> Vec<String> {
    rows.iter()
        .find(|row| row.id == id)
        .unwrap_or_else(|| panic!("{id} is not listed"))
        .cited_by
        .iter()
        .map(|node| node.identifier.clone())
        .collect()
}

#[test]
fn w104_a_shared_resource_is_no_longer_cited_and_kept_for_the_other() {
    let mut document = sample();
    let before = document.clone();
    let uncited = stopped(&mut document, "Sn4", "RES_shared")
        .unwrap_or_else(|error| panic!("refused: {error:?}"));
    assert_eq!(uncited.element, "RES_shared");
    assert_eq!(cites(&document, "Sn4"), Vec::<String>::new());
    // Only the reference changed: the Resource is kept as it was, and Sn5
    // still cites it.
    assert_eq!(
        uncited
            .mutation
            .changed_ids()
            .iter()
            .map(|id| id.as_str())
            .collect::<Vec<_>>(),
        ["Sn4"]
    );
    assert!(uncited.mutation.created_ids().is_empty());
    assert!(uncited.mutation.deleted_ids().is_empty());
    assert!(
        document
            .get("RES_shared")
            .map(|kept| kept.location().is_some())
            == Some(true),
        "the Resource or its location went"
    );
    assert_eq!(cites(&document, "Sn5"), cites(&before, "Sn5"));
    let back = strict(&document);
    let drawn = view(&back, "en");
    assert_eq!(by(&citable(&back, &drawn, "en"), "RES_shared"), ["Sn5"]);
    let rows = evidence(&back, &drawn, "en");
    let sn5 = rows
        .iter()
        .find(|row| row.id == "Sn5")
        .unwrap_or_else(|| panic!("no Sn5"));
    assert_eq!(
        sn5.locations
            .iter()
            .map(|location| location.shared_with.clone())
            .collect::<Vec<_>>(),
        [Vec::<String>::new()]
    );
}

#[test]
fn w104_an_artifact_is_no_longer_cited_and_the_resource_beside_it_stays_cited() {
    let mut document = sample();
    stopped(&mut document, "Sn1", "ART_report").unwrap_or_else(|error| panic!("{error:?}"));
    assert_eq!(cites(&document, "Sn1"), ["RES_report"]);
    assert!(document.get("ART_report").is_some(), "the Artifact went");
    // X1, no evidence, still refers to it.
    assert_eq!(cites(&document, "X1"), ["ART_report"]);
    strict(&document);
}

#[test]
fn w104_the_other_citations_and_an_href_are_kept_in_order() {
    let mut document = sample();
    let hrefs = |document: &Document| {
        document
            .get("Sn6")
            .map(|sn6| sn6.hrefs(ReferenceEnd::ReferencedArtifactElement).to_vec())
            .unwrap_or_default()
    };
    let href = hrefs(&document);
    assert_eq!(href.len(), 1, "setup");
    stopped(&mut document, "Sn6", "RES_tree").unwrap_or_else(|error| panic!("{error:?}"));
    assert_eq!(cites(&document, "Sn6"), ["RES_review"]);
    assert_eq!(hrefs(&document), href);
    assert!(document.get("RES_tree").is_some(), "the Resource went");
}

#[test]
fn w104_an_element_cited_twice_is_no_longer_cited_at_all() {
    let mut document = sample();
    let twice = sacm::edit::apply(
        &mut document,
        sacm::edit::AddReference::new(
            "Sn2",
            ReferenceEnd::ReferencedArtifactElement,
            "RES_relative",
        ),
    );
    assert!(twice.is_ok(), "setup: {twice:?}");
    assert_eq!(cites(&document, "Sn2"), ["RES_relative", "RES_relative"]);
    stopped(&mut document, "Sn2", "RES_relative").unwrap_or_else(|error| panic!("{error:?}"));
    assert_eq!(cites(&document, "Sn2"), Vec::<String>::new());
}

#[test]
fn af_evid_001_only_a_solution_stops_citing() {
    let mut document = sample();
    let before = document.clone();
    // A Goal, a Context, an unconnected reference (no evidence, R11) and
    // nothing at all.
    for evidence in ["G1", "C1", "X1", "nothing"] {
        assert_eq!(
            refusal(stopped(&mut document, evidence, "ART_report")),
            Refusal::NotEvidence,
            "{evidence}"
        );
    }
    assert!(document == before, "the document changed");
}

#[test]
fn af_evid_017_what_the_solution_does_not_cite_is_not_stopped() {
    let mut document = sample();
    let before = document.clone();
    // Cited by another Solution, by none, no element, and nothing at all.
    for element in ["RES_shared", "ART_rig", "G1", "nothing"] {
        assert_eq!(
            refusal(stopped(&mut document, "Sn1", element)),
            Refusal::NotCitedBy,
            "{element}"
        );
    }
    assert_eq!(Refusal::NotCitedBy.code(), "AF-EVID-017");
    assert!(document == before, "the document changed");
}

#[test]
fn af_edit_103_a_solution_a_patterns_copy_holds_does_not_stop_citing() {
    let path = format!(
        "{}/../../testdata/sacm/evidence.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    let text = std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("setup: {error}"));
    // A copy a use made, whose Solution cites the case's report: no edit of
    // the case changes it (TP14), whatever it cites.
    let text = text.replace(
        "</sacm:AssuranceCasePackage>",
        r#"  <assuranceCasePackage xmi:id="pat" isAbstract="true"><name content="Pattern"/><argumentPackage xmi:id="pat_arg"><name content="PatternArgument"/><argumentElement xmi:type="sacm:ArtifactReference" xmi:id="Sn_pat" referencedArtifactElement="ART_report"><name content="Sn_pat"/></argumentElement></argumentPackage></assuranceCasePackage>
</sacm:AssuranceCasePackage>"#,
    );
    let mut document = read(text.as_bytes());
    assert!(
        af_registers::edit::in_pattern_copy(&document, "Sn_pat"),
        "setup"
    );
    let before = document.clone();
    assert_eq!(
        refusal(stopped(&mut document, "Sn_pat", "ART_report")),
        Refusal::InPatternPackage
    );
    assert_eq!(Refusal::InPatternPackage.code(), "AF-EDIT-103");
    assert!(document == before, "the document changed");
}

#[test]
fn af_evid_018_a_cited_element_that_is_no_artifact_or_resource_is_not_stopped() {
    let path = format!(
        "{}/../../testdata/sacm/evidence.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    let text = std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("setup: {error}"));
    // §11.9 lets a reference cite any ArtifactElement: Sn7 cites a Technique.
    let text = text
        .replace(
            r#"<argumentElement xmi:type="sacm:ArtifactReference" xmi:id="Sn7">"#,
            r#"<argumentElement xmi:type="sacm:ArtifactReference" xmi:id="Sn7" referencedArtifactElement="TECH_fmea">"#,
        )
        .replace(
            r#"<artifactElement xmi:type="sacm:Resource" xmi:id="RES_shared">"#,
            r#"<artifactElement xmi:type="sacm:Technique" xmi:id="TECH_fmea"><name content="FMEA" /></artifactElement>
    <artifactElement xmi:type="sacm:Resource" xmi:id="RES_shared">"#,
        );
    let mut document = read(text.as_bytes());
    assert_eq!(cites(&document, "Sn7"), ["TECH_fmea"], "setup");
    let before = document.clone();
    assert_eq!(
        refusal(stopped(&mut document, "Sn7", "TECH_fmea")),
        Refusal::NotEvidenceCited
    );
    assert_eq!(Refusal::NotEvidenceCited.code(), "AF-EVID-018");
    assert!(document == before, "the document changed");
}
