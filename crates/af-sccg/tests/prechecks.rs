//! SCCG 0.10.0's pre-checks (SG6, SG7; V15 to V19 of the mapping record)
//! against `testdata/sacm/prechecks.sacm.xmi`: each fires where its
//! `fires_when` says, and stays silent where it does not.

use af_gsn::view::view;
use af_sccg::built_in;
use af_sccg::prechecks::{Candidate, prechecks};
use sacm::model::Document;
use sacm::xmi::{self, Mode, ReadOptions};

fn sample() -> Document {
    let path = format!(
        "{}/../../testdata/sacm/prechecks.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"));
    match xmi::read(&bytes, &ReadOptions::default().with_mode(Mode::Strict)) {
        Ok(output) => {
            assert!(
                output.diagnostics().is_empty(),
                "{:?}",
                output.diagnostics()
            );
            output.into_document()
        }
        Err(error) => panic!("setup: {error:?}"),
    }
}

fn found(language: &str) -> Vec<Candidate> {
    let document = sample();
    let catalogue = built_in().unwrap_or_else(|error| panic!("{error:?}"));
    prechecks(&document, &view(&document, language), catalogue)
}

/// The candidates as check, node and the guideline it relates to, sorted.
fn summary(found: &[Candidate]) -> Vec<(String, String, String)> {
    let mut rows: Vec<(String, String, String)> = found
        .iter()
        .map(|candidate| {
            (
                candidate.check.to_owned(),
                candidate.element.clone(),
                candidate.guideline.clone(),
            )
        })
        .collect();
    rows.sort();
    rows
}

fn row(check: &str, element: &str, guideline: &str) -> (String, String, String) {
    (check.to_owned(), element.to_owned(), guideline.to_owned())
}

#[test]
fn the_sample_is_valid_sacm() {
    assert_eq!(sacm::validation::validate(&sample()), []);
}

#[test]
fn each_check_fires_where_it_says_and_nowhere_else() {
    assert_eq!(
        summary(&found("en")),
        [
            // Sn2: a whole report, nothing controlled.
            row("check-evidence-citation-precision", "Sn2", "EV.4"),
            row("check-evidence-control-attributes", "Sn2", "EV.7"),
            // Sn3: a live wiki page.
            row("check-evidence-state-fixed", "Sn3", "EV.8"),
            // G3: nothing below it, not undeveloped.
            row("check-evidence-trace", "G3", "EV.1"),
            // G2: supported directly by the claim G4.
            row("check-explicit-strategy", "G2", "AR.2"),
        ]
    );
}

#[test]
fn ev7_names_every_field_missing() {
    let found = found("en");
    let ev7 = found
        .iter()
        .find(|candidate| candidate.check == "check-evidence-control-attributes");
    assert_eq!(
        ev7.map(|candidate| candidate.missing.clone()),
        Some(vec!["owner", "version", "status", "date", "location"])
    );
}

#[test]
fn the_result_is_the_same_in_either_language() {
    assert_eq!(found("en"), found("ja"));
}
