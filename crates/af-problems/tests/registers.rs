//! The problems of the registers and the glossary (milestone 3, step 4; PL1
//! to PL3 and PL10 to PL12 of `docs/roadmap/milestone-3-problems.md`),
//! against `testdata/sacm/problems-registers.sacm.xmi`.

use af_gsn::view::view;
use af_problems::{Options, Problem, Severity, Source, Value, problems};
use sacm::model::Document;
use sacm::xmi::{self, Mode, ReadOptions};

fn read(name: &str) -> Document {
    let path = format!("{}/../../testdata/sacm/{name}", env!("CARGO_MANIFEST_DIR"));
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
        Err(error) => panic!("setup: a strict read refused {name}: {error:?}"),
    }
}

fn listed(document: &Document, language: &str, cse: bool) -> Vec<Problem> {
    problems(&[], document, &view(document, language), Options { cse })
}

/// The problems of `source`, as code, elements and the text they name.
fn of(found: &[Problem], source: Source) -> Vec<(String, Vec<String>, Option<String>)> {
    found
        .iter()
        .filter(|problem| problem.source == source)
        .map(|problem| {
            let text = problem
                .arguments
                .iter()
                .find(|(name, _)| name == "text" || name == "name")
                .map(|(_, value)| match value {
                    Value::Text(text) => text.clone(),
                    Value::Count(count) => count.to_string(),
                });
            (problem.code.clone(), problem.elements.clone(), text)
        })
        .collect()
}

fn row(code: &str, elements: &[&str], text: Option<&str>) -> (String, Vec<String>, Option<String>) {
    (
        code.to_owned(),
        elements.iter().map(|id| (*id).to_owned()).collect(),
        text.map(str::to_owned),
    )
}

#[test]
fn the_sample_is_valid_sacm() {
    assert_eq!(
        sacm::validation::validate(&read("problems-registers.sacm.xmi")),
        []
    );
}

#[test]
fn the_evidence_register_reports_evidence_for_nothing_no_location_and_a_resource_cited_by_nothing()
{
    let found = listed(&read("problems-registers.sacm.xmi"), "en", false);
    assert_eq!(
        of(&found, Source::Evidence),
        [
            // The warning first (P6). Sn1 and CE1 have locations; Sn3's
            // href is one.
            row("AF-REG-001", &["Sn9"], None),
            row("AF-REG-002", &["Sn2"], None),
            row("AF-REG-002", &["Sn9"], None),
            // A Resource is named by its name, when it has one.
            row("AF-REG-003", &["RES_old"], Some("Old report")),
            row("AF-REG-003", &["RES_unnamed"], None),
        ]
    );
}

#[test]
fn the_glossary_reports_one_text_of_several_terms_a_term_with_no_definition_and_undefined_acronyms()
{
    let found = listed(&read("problems-registers.sacm.xmi"), "en", false);
    assert_eq!(
        of(&found, Source::Glossary),
        [
            // Once for the text, naming both terms.
            row("AF-GLOS-001", &["term_odd", "term_odd_ja"], Some("ODD")),
            // By its label: its name, else its text. A definition in Japanese
            // only is a definition; an empty one is none.
            row("AF-GLOS-002", &["term_hara"], Some("Hazard analysis")),
            row("AF-GLOS-002", &["term_fmea"], Some("FMEA")),
            // In either language, each once; not ASIL-D, which a term
            // begins, nor the identifier G3.
            row("AF-GLOS-003", &["G2"], Some("ECU")),
            row("AF-GLOS-003", &["G2"], Some("ISO")),
            row("AF-GLOS-003", &["G2"], Some("SOTIF")),
        ]
    );
}

#[test]
fn the_cse_register_reports_a_claim_with_nothing_under_it_only_when_asked() {
    let document = read("problems-registers.sacm.xmi");
    // Off (CS11): none.
    assert!(of(&listed(&document, "en", false), Source::Cse).is_empty());
    // On: G3, and G5, which is only challenged; not G4, undeveloped.
    assert_eq!(
        of(&listed(&document, "en", true), Source::Cse),
        [
            row("AF-REG-004", &["G3"], None),
            row("AF-REG-004", &["G5"], None)
        ]
    );
}

#[test]
fn none_is_an_error_and_only_contradictions_are_warnings() {
    let found = listed(&read("problems-registers.sacm.xmi"), "en", true);
    for problem in found.iter().filter(|problem| {
        matches!(
            problem.source,
            Source::Evidence | Source::Glossary | Source::Cse
        )
    }) {
        let warning = matches!(problem.code.as_str(), "AF-REG-001" | "AF-GLOS-001");
        let expected = if warning {
            Severity::Warning
        } else {
            Severity::Info
        };
        assert_eq!(problem.severity, expected, "{}", problem.code);
    }
}

#[test]
fn the_list_is_the_same_in_either_language() {
    let document = read("problems-registers.sacm.xmi");
    assert_eq!(listed(&document, "en", true), listed(&document, "ja", true));
}

#[test]
fn a_case_with_no_glossary_raises_no_glossary_problem() {
    // Its statements have capitals, but it keeps no glossary (PL10).
    let found = listed(&read("acps.sacm.xmi"), "en", true);
    assert!(of(&found, Source::Glossary).is_empty());
}
