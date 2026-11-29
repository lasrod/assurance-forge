//! The evidence register against `testdata/sacm/evidence.sacm.xmi`, and V1 to
//! V4 of `docs/standards/sacm-gsn-mapping.md`: a row is a node drawn as a
//! Solution, counter evidence marked; what it supports and challenges;
//! what it cites; and the location of each Resource it cites, in the
//! language shown, with the others that share it.

use af_gsn::view::view;
use af_registers::evidence::{Cited, Evidence, Location, Target, evidence};
use sacm::model::Document;
use sacm::xmi::{self, Mode, ReadOptions};

fn sample() -> Document {
    let path = format!(
        "{}/../../testdata/sacm/evidence.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"));
    match xmi::read(&bytes, &ReadOptions::default().with_mode(Mode::Strict)) {
        Ok(output) => output.into_document(),
        Err(error) => panic!("setup: a strict read refused the sample: {error:?}"),
    }
}

fn rows(language: &str) -> Vec<Evidence> {
    let document = sample();
    let drawn = view(&document, language);
    evidence(&document, &drawn, language)
}

fn row<'a>(rows: &'a [Evidence], id: &str) -> &'a Evidence {
    rows.iter()
        .find(|row| row.id == id)
        .unwrap_or_else(|| panic!("no row {id}"))
}

fn node(id: &str) -> Target {
    Target::Node {
        id: id.to_owned(),
        identifier: id.to_owned(),
    }
}

#[test]
fn v1_a_row_is_each_node_drawn_as_a_solution_counter_evidence_included() {
    let found = rows("en");
    let ids: Vec<&str> = found.iter().map(|row| row.id.as_str()).collect();
    assert_eq!(
        ids,
        [
            "Sn1", "Sn2", "Sn3", "Sn4", "Sn5", "Sn6", "Sn7", "Sn8", "CE1", "CE2", "Sn9"
        ]
    );
    // Not evidence: a reference reached by nothing (R11), a Context, a term
    // context.
    for not in ["X1", "C1", "C2"] {
        assert!(!ids.contains(&not), "{not}");
    }
    assert!(row(&found, "CE1").counter && row(&found, "CE2").counter);
    assert!(!row(&found, "Sn1").counter);
    let sn1 = row(&found, "Sn1");
    assert_eq!(sn1.identifier, "Sn1");
    assert_eq!(sn1.name.as_deref(), Some("BrakeTestReport"));
    assert_eq!(sn1.statement.as_deref(), Some("Brake test report"));
    assert_eq!(sn1.package.as_deref(), Some("pkg_evidence"));
}

#[test]
fn v2_what_it_supports_and_challenges() {
    let found = rows("en");
    assert_eq!(row(&found, "Sn1").supports, [node("G2")]);
    assert_eq!(row(&found, "Sn3").supports, [node("G2"), node("G3")]);
    assert!(row(&found, "Sn3").challenges.is_empty());
    let ce1 = row(&found, "CE1");
    assert!(ce1.supports.is_empty());
    assert_eq!(ce1.challenges, [node("G1")]);
    // A line: named by its relationship and the ends of its line.
    assert_eq!(
        row(&found, "CE2").challenges,
        [Target::Line {
            relationship: "AE2".to_owned(),
            from: "G2".to_owned(),
            to: "Sn2".to_owned(),
        }]
    );
    // By its recorded type, linked to nothing.
    let sn9 = row(&found, "Sn9");
    assert!(sn9.supports.is_empty() && sn9.challenges.is_empty() && !sn9.counter);
}

#[test]
fn v3_what_it_cites_by_class_and_name_and_an_href_as_written() {
    let found = rows("en");
    assert_eq!(
        row(&found, "Sn1").cites,
        [
            Cited {
                id: "ART_report".to_owned(),
                class: Some("Artifact"),
                name: Some("Brake test report, issue 3".to_owned()),
            },
            Cited {
                id: "RES_report".to_owned(),
                class: Some("Resource"),
                name: Some("Report file".to_owned()),
            },
        ]
    );
    // A Resource with an empty name has none.
    assert_eq!(row(&found, "Sn2").cites[0].name, None);
    let sn6 = row(&found, "Sn6");
    assert_eq!(sn6.cites.len(), 2);
    assert_eq!(sn6.hrefs, ["standards.sacm.xmi#iso26262"]);
    assert!(row(&found, "Sn7").cites.is_empty() && row(&found, "Sn7").locations.is_empty());
}

#[test]
fn v4_the_location_of_each_cited_resource_in_the_language_shown() {
    let english = rows("en");
    let location = |rows: &[Evidence], id: &str| -> Vec<String> {
        row(rows, id)
            .locations
            .iter()
            .map(|l| l.text.clone())
            .collect()
    };
    assert_eq!(
        location(&english, "Sn1"),
        ["https://example.org/reports/brake-0412.pdf"]
    );
    assert_eq!(location(&english, "Sn2"), ["reports/hil/run-0412.pdf"]);
    assert_eq!(location(&english, "Sn3"), ["manuals/en/esc-controller.pdf"]);
    assert_eq!(
        location(&rows("ja"), "Sn3"),
        ["manuals/ja/esc-controller.pdf"]
    );
    // In the order cited.
    assert_eq!(
        location(&english, "Sn6"),
        ["safety/fta/esc.fta", "reviews/fta-esc.md"]
    );
    // A location that names a term reads as the term (L8).
    assert_eq!(location(&english, "Sn8"), ["rigs/hil-04"]);
    // An Artifact has no location.
    assert_eq!(row(&english, "CE1").locations, []);
}

#[test]
fn ev8_a_shared_resource_says_which_others_cite_it() {
    let found = rows("en");
    assert_eq!(
        row(&found, "Sn4").locations,
        [Location {
            resource: "RES_shared".to_owned(),
            text: "field/2026/braking-events.csv".to_owned(),
            shared_with: vec!["Sn5".to_owned()],
        }]
    );
    assert_eq!(row(&found, "Sn5").locations[0].shared_with, ["Sn4"]);
    assert!(row(&found, "Sn1").locations[0].shared_with.is_empty());
}

#[test]
fn the_sample_is_valid_sacm() {
    let document = sample();
    let found = sacm::validation::validate(&document);
    let codes: Vec<String> = found
        .iter()
        .map(|d| format!("{} {}", d.code().as_str(), d.template()))
        .collect();
    assert!(codes.is_empty(), "{codes:#?}");
}
