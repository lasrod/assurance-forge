//! The example the welcome page opens
//! (`testdata/sacm/assurance-forge-braking-example.sacm.xmi`): a small safety
//! case written as a good one. It reads strictly, the problem list has
//! nothing to say of it, every goal has evidence under it but the one left
//! open on purpose, and every text is in English and Japanese.

use std::collections::BTreeSet;

use af_gsn::view::{EdgeKind, NodeKind, View, view};
use af_problems::problems;
use sacm::xmi::{self, Mode, ReadOptions};

fn example() -> (Vec<sacm::diagnostic::Diagnostic>, sacm::model::Document) {
    let path = format!(
        "{}/../../testdata/sacm/assurance-forge-braking-example.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("{path}: {error}"));
    match xmi::read(&bytes, &ReadOptions::default().with_mode(Mode::Strict)) {
        Ok(output) => (output.diagnostics().to_vec(), output.into_document()),
        Err(error) => panic!("a strict read refused the example: {error:?}"),
    }
}

/// Whether evidence is reached from `id` down its support, through away
/// goals to the goals they cite.
fn supported(shown: &View, id: &str) -> bool {
    let cited = id.strip_prefix("away_").unwrap_or(id);
    if shown
        .nodes
        .iter()
        .any(|node| node.id == cited && node.kind == NodeKind::Solution)
    {
        return true;
    }
    let below: Vec<&str> = shown
        .edges
        .iter()
        .filter(|edge| edge.kind == EdgeKind::SupportedBy && edge.from == cited)
        .map(|edge| edge.to.as_str())
        .collect();
    !below.is_empty() && below.iter().any(|to| supported(shown, to))
}

#[test]
fn the_example_reads_strictly_and_has_no_problems() {
    let (diagnostics, document) = example();
    assert!(diagnostics.is_empty(), "{diagnostics:?}");
    assert!(sacm::validation::validate(&document).is_empty());
    let found = problems(&diagnostics, &document, &view(&document, "en"));
    assert!(found.is_empty(), "{found:?}");
}

#[test]
fn every_goal_reaches_evidence_but_the_one_left_open() {
    let (_, document) = example();
    let shown = view(&document, "en");
    let open: Vec<&str> = shown
        .nodes
        .iter()
        .filter(|node| node.kind == NodeKind::Goal && !supported(&shown, &node.id))
        .map(|node| node.id.as_str())
        .collect();
    assert_eq!(open, ["G9"]);
    let undeveloped: Vec<&str> = shown
        .nodes
        .iter()
        .filter(|node| node.undeveloped)
        .map(|node| node.id.as_str())
        .collect();
    assert_eq!(undeveloped, ["G9"]);
}

#[test]
fn its_one_doubt_is_answered() {
    let (_, document) = example();
    let shown = view(&document, "en");
    let challenges: Vec<(&str, &str)> = shown
        .edges
        .iter()
        .filter(|edge| edge.kind == EdgeKind::Challenge)
        .map(|edge| (edge.from.as_str(), edge.to.as_str()))
        .collect();
    assert_eq!(challenges, [("CG1", "G6"), ("CG2", "CG1")]);
}

#[test]
fn every_text_is_in_english_and_japanese() {
    let (_, document) = example();
    let (english, japanese) = (view(&document, "en"), view(&document, "ja"));
    let kinds: BTreeSet<String> = english
        .nodes
        .iter()
        .map(|node| format!("{:?}", node.kind))
        .collect();
    assert_eq!(kinds.len(), 6, "every kind of node: {kinds:?}");
    for (en, ja) in english.nodes.iter().zip(&japanese.nodes) {
        assert_eq!(en.id, ja.id);
        assert!(en.statement.is_some(), "{} says nothing", en.id);
        assert_ne!(en.statement, ja.statement, "{} is in one language", en.id);
    }
}

/// What each report covers, by the keys a change file uses, and at which
/// version (#1489): the brake control unit is under five reports, and
/// nothing is said of the field report or its investigation.
#[test]
fn its_reports_say_what_they_cover() {
    let (_, document) = example();
    let covered = |report: &str| -> Vec<(String, String)> {
        af_registers::covers::covers(&document, report)
            .into_iter()
            .map(|it| (it.key.unwrap_or_default(), it.version.unwrap_or_default()))
            .collect()
    };
    let at = |keys: &[&str], version: &str| -> Vec<(String, String)> {
        keys.iter()
            .map(|key| ((*key).to_owned(), version.to_owned()))
            .collect()
    };
    let (unit, pedal, actuators, backup) = (
        "brake-control-unit",
        "pedal-sensors",
        "electric-actuators",
        "hydraulic-backup",
    );
    let and_the_fmea = |keys: &[&str]| {
        let mut all = at(keys, "4.2");
        all.extend(at(&["fmea-brk-12"], "5"));
        all
    };
    let parts = [unit, pedal, actuators, backup];
    // Both test every failure the FMEA links to a safety goal.
    assert_eq!(covered("ART_FIT"), and_the_fmea(&[unit, actuators]));
    assert_eq!(covered("ART_TT"), and_the_fmea(&parts));
    assert_eq!(covered("ART_DFA"), at(&[unit, actuators, backup], "4.2"));
    assert_eq!(covered("ART_FMEA"), at(&parts, "4.2"));
    assert_eq!(covered("ART_CL"), at(&parts, "4.2"));
    assert_eq!(covered("ART_HARA"), at(&["operating-conditions"], "C"));
    assert_eq!(covered("ART_RR"), at(&["fmea-brk-12"], "5"));
    assert!(covered("ART_FR").is_empty());
    assert!(covered("ART_INV").is_empty());
}
