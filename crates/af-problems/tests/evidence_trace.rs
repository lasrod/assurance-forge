//! PF6 of `docs/roadmap/problem-filters.md`: AF-REG-004 goes because SCCG's
//! `check-evidence-trace` reports every Goal it reported. Across every
//! sample in `testdata/sacm`, each Goal AF-REG-004 reports is reported by
//! `check-evidence-trace` too.

use std::collections::BTreeSet;

use af_gsn::view::{EdgeKind, NodeKind, View, view};
use af_problems::{Options, Problem, problems};
use sacm::model::Document;
use sacm::xmi::{self, Mode, ReadOptions};

/// Every sample that reads, with its file name.
fn samples() -> Vec<(String, Document)> {
    let folder = format!("{}/../../testdata/sacm", env!("CARGO_MANIFEST_DIR"));
    let mut names: Vec<String> = std::fs::read_dir(&folder)
        .unwrap_or_else(|error| panic!("setup: {folder}: {error}"))
        .filter_map(Result::ok)
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .filter(|name| name.ends_with(".xmi"))
        .collect();
    names.sort();
    let read: Vec<(String, Document)> = names
        .iter()
        .filter_map(|name| {
            let bytes = std::fs::read(format!("{folder}/{name}")).ok()?;
            let output =
                xmi::read(&bytes, &ReadOptions::default().with_mode(Mode::Tolerant)).ok()?;
            Some((name.clone(), output.into_document()))
        })
        .collect();
    assert!(read.len() > 50, "setup: {} of {names:?}", read.len());
    read
}

/// The SACM ids of the first element of each problem of `code`.
fn reported(list: &[Problem], code: &str) -> BTreeSet<String> {
    list.iter()
        .filter(|problem| problem.code == code)
        .filter_map(|problem| problem.elements.first().cloned())
        .collect()
}

/// What AF-REG-004 reported: each Goal that no `SupportedBy` line leaves,
/// a defeated one not counted (DF4), that is not marked undeveloped or to
/// be supported by contract (R29, MX18), and that is neither a node of
/// another package drawn in this one nor an away goal (MX20).
fn claims_with_no_evidence(view: &View) -> BTreeSet<String> {
    let supported: BTreeSet<&str> = view
        .edges
        .iter()
        .filter(|edge| edge.kind == EdgeKind::SupportedBy && !edge.defeated)
        .map(|edge| edge.from.as_str())
        .collect();
    view.nodes
        .iter()
        .filter(|node| {
            node.kind == NodeKind::Goal
                && !node.needs_support()
                && node.elsewhere.is_none()
                && node.away.is_none()
                && !supported.contains(node.id.as_str())
        })
        .map(|node| node.id.clone())
        .collect()
}

#[test]
fn pf6_each_goal_af_reg_004_reports_check_evidence_trace_reports_too() {
    let mut goals = 0;
    let mut missed_all: Vec<String> = Vec::new();
    for (name, document) in samples() {
        let shown = view(&document, "en");
        let list = problems(&[], &document, &shown, Options { cse: true });
        let af_reg_004 = reported(&list, "AF-REG-004");
        // The rule as written here is AF-REG-004's, so the test can stand
        // without it.
        assert_eq!(claims_with_no_evidence(&shown), af_reg_004, "{name}");
        let trace = reported(&list, af_sccg::prechecks::EVIDENCE_TRACE);
        let missed: Vec<&String> = af_reg_004.difference(&trace).collect();
        if !missed.is_empty() {
            missed_all.push(format!("{name}: {missed:?}"));
        }
        goals += af_reg_004.len();
    }
    // Not a loop over nothing.
    assert!(goals > 10, "setup: {goals} goals across the samples");
    assert!(
        missed_all.is_empty(),
        "of {goals} goals AF-REG-004 reports, check-evidence-trace does not report:\n{}",
        missed_all.join("\n")
    );
}
