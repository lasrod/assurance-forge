//! The review-quality eval's seeded cases (L9, tier T1, #1397;
//! `docs/testing/review-eval.md`): each case in `testdata/review-eval/`
//! opens in Assurance Forge, every node its key names has a review packet,
//! and the case reports no problem but SCCG's pre-checks on the nodes a
//! planted defect may be counted on. A problem elsewhere would be one more
//! thing for a reviewer to find, and every node but the planted ones is
//! meant clean, so that what a reviewer files there counts as false.

use std::path::{Path, PathBuf};

use af_api::Core;
use af_api::contract::{OpenResult, PacketResult, ProblemSource};
use af_layout::Style;
use serde_json::Value;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Each key, with its case's path from the repository's root.
fn keys() -> Vec<(String, Value)> {
    let folder = root().join("testdata/review-eval-answers");
    let mut keys: Vec<_> = std::fs::read_dir(&folder)
        .unwrap_or_else(|error| panic!("{}: {error}", folder.display()))
        .map(|entry| entry.expect("an entry").path())
        .filter(|path| path.to_string_lossy().ends_with(".answers.json"))
        .map(|path| {
            let text = std::fs::read_to_string(&path).expect("a key");
            let key: Value = serde_json::from_str(&text).expect("a key in JSON");
            (
                path.file_name().unwrap().to_string_lossy().into_owned(),
                key,
            )
        })
        .collect();
    keys.sort_by(|a, b| a.0.cmp(&b.0));
    assert!(keys.len() >= 8, "{} keys", keys.len());
    keys
}

fn strings(value: &Value) -> Vec<String> {
    value
        .as_array()
        .expect("a list")
        .iter()
        .map(|item| item.as_str().expect("a string").to_owned())
        .collect()
}

#[test]
fn every_seeded_case_opens_with_no_problem_but_on_its_planted_defects() {
    let mut wrong = Vec::new();
    for (name, key) in keys() {
        let case = key["case"].as_str().expect("the case's path");
        let path = root().join(case);
        let xmi =
            std::fs::read(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
        let mut core = Core::without_fonts(Style::default(), "en");
        if let OpenResult::Refused(refusal) = core.open(&xmi) {
            wrong.push(format!("{case}: refused: {refusal:?}"));
            continue;
        }
        let defects = key["defects"].as_array().expect("defects");
        let counted: Vec<String> = defects
            .iter()
            .flat_map(|defect| strings(&defect["countOn"]))
            .collect();
        for problem in core.problems().expect("open").problems {
            let on: Vec<_> = problem
                .elements
                .iter()
                .map(|element| element.id.clone())
                .collect();
            let planted = !on.is_empty() && on.iter().all(|id| counted.contains(id));
            if !(problem.source == ProblemSource::Guidelines && planted) {
                wrong.push(format!(
                    "{case}: {:?} {} on {on:?}",
                    problem.source, problem.code
                ));
            }
        }
        // Every Solution cites an Artifact, by its name, and where it is, as
        // Forge's evidence sections write them: its review packet carries
        // the evidence item.
        for row in core.evidence().expect("open").rows {
            if row.artifacts.is_empty() || row.locations.is_empty() {
                wrong.push(format!(
                    "{case}: {} cites no artifact or no location",
                    row.id
                ));
            }
        }
        // Every node the key names is one a reviewer gets a packet for.
        let mut named: Vec<String> = defects
            .iter()
            .map(|defect| defect["node"].as_str().expect("node").to_owned())
            .collect();
        named.extend(counted.iter().cloned());
        named.extend(strings(&key["clean"]));
        named.extend(strings(&key["others"]));
        named.sort();
        named.dedup();
        for node in named {
            if let PacketResult::Refused { code, .. } = core.packet(&node, None) {
                wrong.push(format!("{name}: {node}: no packet ({code})"));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}
