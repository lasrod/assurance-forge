//! Giving evidence a version and a date, against
//! `testdata/sacm/evidence.sacm.xmi`: W53 of
//! `docs/standards/sacm-gsn-mapping.md` (issue #671). Each change is checked
//! to write strictly, read back as made and leave the file valid, and the
//! register to read it back.

use af_gsn::view::view;
use af_registers::edit::{
    ArtifactField, ArtifactPlace, Dated, LocationError, Refusal, set_artifact,
};
use af_registers::evidence::{ArtifactDates, evidence};
use sacm::edit::{self, AddReference};
use sacm::model::{Document, ElementKind, ReferenceEnd};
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

fn set(
    document: &mut Document,
    evidence: &str,
    artifact: Option<&str>,
    field: ArtifactField,
    text: &str,
) -> Result<Option<Dated>, LocationError> {
    let drawn = view(document, "en");
    let place = ArtifactPlace {
        artifact,
        new_package_name: "Evidence",
    };
    set_artifact(document, &drawn, evidence, place, field, text)
}

fn made(result: Result<Option<Dated>, LocationError>) -> Dated {
    match result {
        Ok(Some(dated)) => dated,
        other => panic!("expected a change, got {other:?}"),
    }
}

fn refusal(result: Result<Option<Dated>, LocationError>) -> Refusal {
    match result {
        Err(LocationError::Refused(refusal)) => refusal,
        other => panic!("expected a refusal, got {other:?}"),
    }
}

/// The Artifacts the row of `id` lists, with their versions and dates.
fn dates(document: &Document, id: &str) -> Vec<ArtifactDates> {
    let drawn = view(document, "en");
    evidence(document, &drawn, "en")
        .into_iter()
        .find(|row| row.id == id)
        .unwrap_or_else(|| panic!("no row {id}"))
        .artifacts
}

fn dated(artifact: &str, version: Option<&str>, date: Option<&str>) -> ArtifactDates {
    ArtifactDates {
        artifact: artifact.to_owned(),
        version: version.map(str::to_owned),
        date: date.map(str::to_owned),
    }
}

#[test]
fn w53_the_artifact_cited_is_given_a_version_and_a_date_each_cleared_alone() {
    let mut document = sample();
    assert_eq!(dates(&document, "Sn1"), [dated("ART_report", None, None)]);
    // With none named, the one cited; the text without the space around it.
    let set_version = made(set(
        &mut document,
        "Sn1",
        None,
        ArtifactField::Version,
        "  issue 3 (abc1234)  ",
    ));
    assert_eq!(set_version.artifact, "ART_report");
    assert!(set_version.mutation.created_ids().is_empty());
    made(set(
        &mut document,
        "Sn1",
        Some("ART_report"),
        ArtifactField::Date,
        "2026-12-03",
    ));
    let both = dated("ART_report", Some("issue 3 (abc1234)"), Some("2026-12-03"));
    assert_eq!(dates(&document, "Sn1"), [both]);
    strict(&document);
    // The same again changes nothing.
    assert!(matches!(
        set(
            &mut document,
            "Sn1",
            None,
            ArtifactField::Date,
            "2026-12-03"
        ),
        Ok(None)
    ));

    // Cleared, one at a time; the Artifact stays, cited (EV9).
    made(set(&mut document, "Sn1", None, ArtifactField::Version, " "));
    assert_eq!(
        dates(&document, "Sn1"),
        [dated("ART_report", None, Some("2026-12-03"))]
    );
    made(set(&mut document, "Sn1", None, ArtifactField::Date, ""));
    assert_eq!(dates(&document, "Sn1"), [dated("ART_report", None, None)]);
    assert!(document.contains("ART_report"));
    // Nothing left to clear: no change.
    assert!(matches!(
        set(&mut document, "Sn1", None, ArtifactField::Date, ""),
        Ok(None)
    ));
    strict(&document);
}

#[test]
fn w53_a_date_is_held_as_typed() {
    // SACM 2.3 gives a date no form, and libSACM types it a string.
    let mut document = sample();
    made(set(
        &mut document,
        "Sn1",
        None,
        ArtifactField::Date,
        "spring 2026",
    ));
    assert_eq!(
        document
            .get("ART_report")
            .and_then(|artifact| artifact.date()),
        Some("spring 2026")
    );
    strict(&document);
}

#[test]
fn w53_a_first_version_is_a_new_artifact_beside_the_resource_cited() {
    let mut document = sample();
    // Sn2 cites only RES_relative, in arp_evidence.
    let first = made(set(
        &mut document,
        "Sn2",
        None,
        ArtifactField::Version,
        "rev C",
    ));
    let artifact = first.artifact.clone();
    let element = document
        .get(&artifact)
        .unwrap_or_else(|| panic!("no {artifact}"));
    assert_eq!(element.kind(), ElementKind::Artifact);
    assert_eq!(
        element
            .parent()
            .map(|parent| parent.id().as_str().to_owned()),
        Some("arp_evidence".to_owned())
    );
    // No name (W12); the reference cites it after what it cited.
    assert_eq!(
        element.name().and_then(|name| name.content()),
        None,
        "{:?}",
        element.name()
    );
    let cites: Vec<String> = document
        .get("Sn2")
        .map(|reference| {
            reference
                .references(ReferenceEnd::ReferencedArtifactElement)
                .iter()
                .map(|id| id.as_str().to_owned())
                .collect()
        })
        .unwrap_or_default();
    assert_eq!(cites, ["RES_relative".to_owned(), artifact.clone()]);
    assert_eq!(
        dates(&document, "Sn2"),
        [dated(&artifact, Some("rev C"), None)]
    );
    // The date then goes to it: the only one cited.
    let second = made(set(
        &mut document,
        "Sn2",
        None,
        ArtifactField::Date,
        "2026-11-30",
    ));
    assert_eq!(second.artifact, artifact);
    // Both cleared: it stays, cited, with neither (EV9).
    made(set(&mut document, "Sn2", None, ArtifactField::Version, ""));
    made(set(&mut document, "Sn2", None, ArtifactField::Date, ""));
    assert_eq!(dates(&document, "Sn2"), [dated(&artifact, None, None)]);
    strict(&document);
}

#[test]
fn w53_nothing_to_clear_on_evidence_citing_no_artifact_changes_nothing() {
    let mut document = sample();
    let before = document.clone();
    assert!(matches!(
        set(&mut document, "Sn2", None, ArtifactField::Version, "  "),
        Ok(None)
    ));
    assert!(document == before);
}

#[test]
fn w53_a_file_with_no_artifact_package_gets_one_named_as_the_interface_says() {
    let text = r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="p"><name content="P"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G1"><name content="Safe"/></argumentElement>
    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="Sn1"><name content="Tests"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="AE1" source="Sn1" target="G1"><name content="AE1"/></argumentElement>
  </argumentPackage>
</sacm:AssuranceCasePackage>"#;
    let mut document = read(text.as_bytes());
    let first = made(set(
        &mut document,
        "Sn1",
        None,
        ArtifactField::Date,
        "2026-12-03",
    ));
    let package = document
        .get(&first.artifact)
        .and_then(|artifact| artifact.parent())
        .unwrap_or_else(|| panic!("no package"));
    assert_eq!(package.kind(), ElementKind::ArtifactPackage);
    assert_eq!(
        package.name().and_then(|name| name.content()),
        Some("Evidence")
    );
    assert_eq!(
        package.parent().map(|case| case.id().as_str().to_owned()),
        Some("case".to_owned())
    );
    strict(&document);
}

#[test]
fn af_evid_001_only_a_solution_has_a_version() {
    let mut document = sample();
    assert_eq!(
        refusal(set(&mut document, "G1", None, ArtifactField::Version, "1")),
        Refusal::NotEvidence
    );
}

#[test]
fn af_evid_008_an_artifact_the_evidence_does_not_cite_is_not_changed() {
    let mut document = sample();
    let before = document.clone();
    // ART_audit is cited by CE1, not Sn1; RES_report is no Artifact.
    for other in ["ART_audit", "RES_report", "nothing"] {
        assert_eq!(
            refusal(set(
                &mut document,
                "Sn1",
                Some(other),
                ArtifactField::Version,
                "1"
            )),
            Refusal::ArtifactNotCited,
            "{other}"
        );
    }
    assert_eq!(Refusal::ArtifactNotCited.code(), "AF-EVID-008");
    assert!(document == before, "the document changed");
}

#[test]
fn af_evid_009_with_several_artifacts_cited_one_is_named() {
    let mut document = sample();
    let cited = edit::apply(
        &mut document,
        AddReference::new("Sn1", ReferenceEnd::ReferencedArtifactElement, "ART_audit"),
    );
    assert!(cited.is_ok(), "setup: {cited:?}");
    let before = document.clone();
    assert_eq!(
        refusal(set(&mut document, "Sn1", None, ArtifactField::Version, "1")),
        Refusal::ChooseArtifact
    );
    assert_eq!(Refusal::ChooseArtifact.code(), "AF-EVID-009");
    assert!(document == before, "the document changed");
    // Named, the one named alone changes.
    made(set(
        &mut document,
        "Sn1",
        Some("ART_audit"),
        ArtifactField::Version,
        "2",
    ));
    assert_eq!(
        dates(&document, "Sn1"),
        [
            dated("ART_report", None, None),
            dated("ART_audit", Some("2"), None)
        ]
    );
}

#[test]
fn a_character_a_file_cannot_hold_is_refused_and_changes_nothing() {
    let mut document = sample();
    let before = document.clone();
    let result = set(&mut document, "Sn1", None, ArtifactField::Version, "v\u{1}");
    assert!(matches!(result, Err(LocationError::Edit(_))), "{result:?}");
    assert!(document == before, "the document changed");
}
