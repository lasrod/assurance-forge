//! PF6 of `docs/roadmap/problem-filters.md`: AF-REG-004 went because each
//! Goal it reported is reported by another rule: a claim by SCCG's
//! `check-evidence-trace` (EV.1), a counter goal, which SCCG gives the role
//! challenge and EV.1 does not check, by GSN's AF-GSN-037 (decided by the
//! user on 17 December 2026, #1329). Across every sample in `testdata/sacm`,
//! AF-REG-004's rule, kept here, finds no Goal neither reports, but a
//! counter goal whose challenge is settled: itself defeated, or its every
//! challenge line defeated (rebutted). GSN v3 §1:6.3.8 asks a challenge to
//! be completed, by an argument developed and evidenced; a defeated one is
//! not to be, and the undeveloped mark is refused on a defeated goal (DF8).

use std::collections::BTreeSet;

use af_gsn::view::{EdgeKind, NodeKind, View, view};
use af_problems::{Problem, problems};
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

/// What AF-REG-004 reported, the rule kept here once it went: each Goal that no `SupportedBy` line leaves,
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

/// The counter goals of `view`: each Goal a challenge line leaves.
fn counter_goals(view: &View) -> BTreeSet<String> {
    view.edges
        .iter()
        .filter(|edge| edge.kind == EdgeKind::Challenge)
        .map(|edge| edge.from.clone())
        .collect()
}

/// The counter goals of `view` whose challenge is settled: each defeated
/// itself, or with no challenge line leaving it that is not defeated.
fn settled(view: &View) -> BTreeSet<String> {
    let live: BTreeSet<&str> = view
        .edges
        .iter()
        .filter(|edge| edge.kind == EdgeKind::Challenge && !edge.defeated)
        .map(|edge| edge.from.as_str())
        .collect();
    let defeated: BTreeSet<&str> = view
        .nodes
        .iter()
        .filter(|node| node.defeated)
        .map(|node| node.id.as_str())
        .collect();
    counter_goals(view)
        .into_iter()
        .filter(|id| defeated.contains(id.as_str()) || !live.contains(id.as_str()))
        .collect()
}

#[test]
fn pf6_each_goal_af_reg_004_reported_check_evidence_trace_or_af_gsn_037_reports() {
    let (mut claims, mut counters) = (0, 0);
    let mut missed_all: Vec<String> = Vec::new();
    let mut settled_all: Vec<String> = Vec::new();
    for (name, document) in samples() {
        let shown = view(&document, "en");
        let list = problems(&[], &document, &shown);
        assert!(reported(&list, "AF-REG-004").is_empty(), "{name}");
        let trace = reported(&list, af_sccg::prechecks::EVIDENCE_TRACE);
        let undeveloped_counters = reported(&list, "AF-GSN-037");
        let challenging = counter_goals(&shown);
        let done = settled(&shown);
        let unsupported = claims_with_no_evidence(&shown);
        for goal in &unsupported {
            // A settled challenge is not to be completed: neither reports it.
            if done.contains(goal) {
                assert!(!undeveloped_counters.contains(goal), "{name}: {goal}");
                assert!(!trace.contains(goal), "{name}: {goal}");
                settled_all.push(format!("{name}: {goal}"));
                continue;
            }
            let counter = challenging.contains(goal);
            let by = if counter {
                counters += 1;
                &undeveloped_counters
            } else {
                claims += 1;
                &trace
            };
            if !by.contains(goal) {
                missed_all.push(format!("{name}: {goal} (counter goal: {counter})"));
            }
        }
        // AF-GSN-037 says nothing AF-REG-004 did not.
        let extra: Vec<&String> = undeveloped_counters.difference(&unsupported).collect();
        assert!(extra.is_empty(), "{name}: {extra:?}");
    }
    // Not a loop over nothing: the nine counter goals of #1329 among them,
    // defeat.sacm.xmi's CG3, whose only challenge line CH4 is defeated,
    // settled.
    assert!(claims > 10, "setup: {claims} claims across the samples");
    assert!(counters >= 8, "setup: {counters} counter goals");
    assert_eq!(settled_all, ["defeat.sacm.xmi: CG3"]);
    assert!(
        missed_all.is_empty(),
        "of the goals AF-REG-004 reported, neither check-evidence-trace (a claim) nor \
         AF-GSN-037 (a counter goal) reports:\n{}",
        missed_all.join("\n")
    );
}
