//! Citing an `Artifact` or a `Resource` the file holds already, against
//! `testdata/sacm/evidence.sacm.xmi`: W101 of
//! `docs/standards/sacm-gsn-mapping.md` (issue #1380). Each citation is
//! checked to write strictly, read back as made and leave the file valid,
//! and the register to read it back.

use af_gsn::view::view;
use af_registers::edit::{Citation, LocationError, Refusal, cite};
use af_registers::evidence::{Citable, NodeRef, citable, evidence};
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

fn cited(
    document: &mut Document,
    evidence: &str,
    element: &str,
) -> Result<Citation, LocationError> {
    let drawn = view(document, "en");
    cite(document, &drawn, evidence, element)
}

fn refusal(result: Result<Citation, LocationError>) -> Refusal {
    match result {
        Err(LocationError::Refused(refusal)) => refusal,
        other => panic!("expected a refusal, got {other:?}"),
    }
}

/// What the reference `id` cites, by id, in order.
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

fn row<'a>(rows: &'a [Citable], id: &str) -> &'a Citable {
    rows.iter()
        .find(|row| row.id == id)
        .unwrap_or_else(|| panic!("{id} is not listed"))
}

fn by(rows: &[Citable], id: &str) -> Vec<String> {
    row(rows, id)
        .cited_by
        .iter()
        .map(|node| node.identifier.clone())
        .collect()
}

#[test]
fn w101_an_artifact_another_solution_cites_is_cited_after_what_it_cites() {
    let mut document = sample();
    let before = document.clone();
    let citation = cited(&mut document, "Sn2", "ART_report")
        .unwrap_or_else(|error| panic!("refused: {error:?}"));
    assert_eq!(citation.element, "ART_report");
    assert_eq!(cites(&document, "Sn2"), ["RES_relative", "ART_report"]);
    // Only the reference changed: the Artifact and Sn1 are as they were.
    assert_eq!(
        citation
            .mutation
            .changed_ids()
            .iter()
            .map(|id| id.as_str())
            .collect::<Vec<_>>(),
        ["Sn2"]
    );
    assert!(citation.mutation.created_ids().is_empty());
    assert!(citation.mutation.deleted_ids().is_empty());
    assert_eq!(cites(&document, "Sn1"), cites(&before, "Sn1"));
    let back = strict(&document);
    // The register reads it back: Sn2 has the Artifact, shared with Sn1.
    let drawn = view(&back, "en");
    let rows = evidence(&back, &drawn, "en");
    let sn2 = rows.iter().find(|row| row.id == "Sn2");
    assert_eq!(
        sn2.map(|row| row
            .artifacts
            .iter()
            .map(|artifact| artifact.artifact.as_str())
            .collect::<Vec<_>>()),
        Some(vec!["ART_report"])
    );
    assert_eq!(
        by(&citable(&back, &drawn, "en"), "ART_report"),
        ["Sn1", "Sn2"]
    );
}

#[test]
fn w101_a_resource_is_cited_and_its_location_read_for_both() {
    let mut document = sample();
    cited(&mut document, "Sn1", "RES_shared").unwrap_or_else(|error| panic!("{error:?}"));
    let back = strict(&document);
    let drawn = view(&back, "en");
    let rows = evidence(&back, &drawn, "en");
    let sn1 = rows
        .iter()
        .find(|row| row.id == "Sn1")
        .unwrap_or_else(|| panic!("no Sn1"));
    let shared = sn1
        .locations
        .iter()
        .find(|location| location.resource == "RES_shared")
        .unwrap_or_else(|| panic!("no location"));
    assert_eq!(shared.text, "field/2026/braking-events.csv");
    assert_eq!(shared.shared_with, ["Sn4", "Sn5"]);
}

#[test]
fn w101_an_uncited_artifact_is_cited() {
    let mut document = sample();
    // ART_audit is cited by CE1 alone; X1 is no evidence. Remove nothing:
    // cite an Artifact a counter evidence cites from a Solution citing none.
    cited(&mut document, "Sn9", "ART_audit").unwrap_or_else(|error| panic!("{error:?}"));
    assert_eq!(cites(&document, "Sn9"), ["ART_audit"]);
    strict(&document);
}

#[test]
fn af_evid_001_only_a_solution_cites() {
    let mut document = sample();
    let before = document.clone();
    // A Goal, a Context, an unconnected reference (no evidence, R11) and
    // nothing at all.
    for evidence in ["G1", "C1", "X1", "nothing"] {
        assert_eq!(
            refusal(cited(&mut document, evidence, "ART_audit")),
            Refusal::NotEvidence,
            "{evidence}"
        );
    }
    assert!(document == before, "the document changed");
}

#[test]
fn af_evid_011_only_an_artifact_or_a_resource_of_the_file_is_cited() {
    let mut document = sample();
    let before = document.clone();
    // A term, a Goal, another reference, a package and nothing at all.
    for element in ["term_rig", "G1", "Sn4", "arp_evidence", "nothing"] {
        assert_eq!(
            refusal(cited(&mut document, "Sn1", element)),
            Refusal::NotCitable,
            "{element}"
        );
    }
    assert_eq!(Refusal::NotCitable.code(), "AF-EVID-011");
    assert!(document == before, "the document changed");
}

#[test]
fn af_evid_012_what_the_solution_cites_already_is_not_cited_again() {
    let mut document = sample();
    let before = document.clone();
    for element in ["ART_report", "RES_report"] {
        assert_eq!(
            refusal(cited(&mut document, "Sn1", element)),
            Refusal::AlreadyCited,
            "{element}"
        );
    }
    assert_eq!(Refusal::AlreadyCited.code(), "AF-EVID-012");
    assert!(document == before, "the document changed");
}

#[test]
fn w101_the_citable_list_holds_every_artifact_and_resource_with_its_citers() {
    let document = sample();
    let drawn = view(&document, "en");
    let rows = citable(&document, &drawn, "en");
    assert_eq!(
        rows.iter().map(|row| row.id.as_str()).collect::<Vec<_>>(),
        [
            "ART_report",
            "ART_audit",
            "ART_rig",
            "RES_report",
            "RES_relative",
            "RES_bilingual",
            "RES_shared",
            "RES_tree",
            "RES_review",
            "RES_rig",
        ]
    );
    let report = row(&rows, "ART_report");
    assert_eq!(report.class, "Artifact");
    assert_eq!(report.name.as_deref(), Some("Brake test report, issue 3"));
    assert_eq!(report.location, None);
    // X1 cites it too, but is no evidence (R11).
    assert_eq!(
        report.cited_by,
        [NodeRef {
            id: "Sn1".to_owned(),
            identifier: "Sn1".to_owned()
        }]
    );
    assert_eq!(by(&rows, "RES_shared"), ["Sn4", "Sn5"]);
    let relative = row(&rows, "RES_relative");
    assert_eq!(relative.class, "Resource");
    assert_eq!(relative.name, None);
    assert_eq!(
        relative.location.as_deref(),
        Some("reports/hil/run-0412.pdf")
    );
    // A location in the language asked.
    let japanese = citable(&document, &drawn, "ja");
    assert_eq!(
        row(&japanese, "RES_bilingual").location.as_deref(),
        Some("manuals/ja/esc-controller.pdf")
    );
}

#[test]
fn w101_a_version_and_a_date_are_listed_as_written() {
    let mut document = sample();
    let set = sacm::edit::apply(
        &mut document,
        sacm::edit::SetVersion::new("ART_audit", "2.1"),
    );
    assert!(set.is_ok(), "setup: {set:?}");
    let set = sacm::edit::apply(
        &mut document,
        sacm::edit::SetDate::new("ART_audit", "2026-11-30"),
    );
    assert!(set.is_ok(), "setup: {set:?}");
    let drawn = view(&document, "en");
    let rows = citable(&document, &drawn, "en");
    let audit = row(&rows, "ART_audit");
    assert_eq!(audit.version.as_deref(), Some("2.1"));
    assert_eq!(audit.date.as_deref(), Some("2026-11-30"));
    assert_eq!(by(&rows, "ART_audit"), ["CE1"]);
}
