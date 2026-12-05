//! An away solution (R25 of `docs/standards/sacm-gsn-mapping.md`; M4 of
//! `docs/roadmap/modular-extension.md`) is no evidence of its own module:
//! V1 lists no citation, so the registers leave it out, and its location,
//! version and date are the cited solution's, refused on it (AF-EVID-001,
//! W45, W53), the document unchanged. Where the registers list the cited
//! evidence instead is MX20, M5.

use af_gsn::view::{NodeKind, view};
use af_registers::cse::pairings;
use af_registers::edit::{
    ArtifactField, ArtifactPlace, LocationError, Place, Refusal, set_artifact, set_location,
};
use af_registers::evidence::evidence;
use sacm::model::Document;
use sacm::xmi::{self, Mode, ReadOptions, WriteOptions};

fn sample() -> Document {
    let path = format!(
        "{}/../../testdata/sacm/modular.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"));
    xmi::read(&bytes, &ReadOptions::default().with_mode(Mode::Strict))
        .unwrap_or_else(|error| panic!("setup: {error:?}"))
        .into_document()
}

fn written(document: &Document) -> String {
    xmi::write(document, &WriteOptions::default()).expect("written")
}

const AWAY: [&str; 2] = ["away_solution", "away_solution_interface"];

#[test]
fn v1_an_away_solution_is_not_listed_as_evidence() {
    let document = sample();
    let shown = view(&document, "en");
    for id in AWAY {
        let node = shown.nodes.iter().find(|node| node.id == id).expect(id);
        assert_eq!(node.kind, NodeKind::Solution, "setup: {id}");
        assert!(node.away.is_some(), "setup: {id}");
    }
    let rows: Vec<String> = evidence(&document, &shown, "en")
        .into_iter()
        .map(|row| row.id)
        .collect();
    assert_eq!(rows, ["BSn1"]);
    let paired: Vec<String> = pairings(&document, &shown)
        .into_iter()
        .map(|pairing| pairing.evidence.id)
        .collect();
    assert_eq!(paired, ["BSn1"]);
}

#[test]
fn af_evid_001_an_away_solution_s_location_version_and_date_are_the_cited_one_s() {
    let mut document = sample();
    let before = written(&document);
    let shown = view(&document, "en");
    for id in AWAY {
        let place = Place {
            resource: None,
            new_package_name: "Evidence",
        };
        assert!(
            matches!(
                set_location(&mut document, &shown, id, place, "report.pdf", "en"),
                Err(LocationError::Refused(Refusal::NotEvidence))
            ),
            "{id}"
        );
        for field in [ArtifactField::Version, ArtifactField::Date] {
            let place = ArtifactPlace {
                artifact: None,
                new_package_name: "Evidence",
            };
            assert!(
                matches!(
                    set_artifact(&mut document, &shown, id, place, field, "1"),
                    Err(LocationError::Refused(Refusal::NotEvidence))
                ),
                "{id} {field:?}"
            );
        }
        assert_eq!(written(&document), before, "{id}");
    }
    // The cited solution takes a location as any does.
    let place = Place {
        resource: None,
        new_package_name: "Evidence",
    };
    set_location(&mut document, &shown, "BSn1", place, "report.pdf", "en").expect("BSn1");
}
