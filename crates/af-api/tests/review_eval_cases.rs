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

/// The unscored migration case stays separate from the frozen answer keys.
/// Exercise the links in the file people open, including the shared report.
#[test]
fn platform_gates_exercises_the_contract_five_profiles() {
    let mut core = Core::without_fonts(Style::default(), "en");
    let xmi = std::fs::read(
        root().join("testdata/review-scenarios/platform-gates/platform-gates.sacm.xmi"),
    )
    .expect("platform gate case");
    assert!(matches!(core.open(&xmi), OpenResult::Opened { .. }));
    let problems = core.problems().expect("case").problems;
    assert!(
        problems
            .iter()
            .any(|p| p.requirement.as_deref() == Some("EV.1")
                && p.elements.iter().any(|node| node.id == "G4"))
    );
    for problem in problems {
        assert_eq!(problem.source, ProblemSource::Guidelines, "{problem:?}");
    }
    let mut packet = |node: &str| -> Value {
        let PacketResult::Packet { packet, .. } = core.packet(node, None) else {
            panic!("no packet for {node}");
        };
        serde_json::from_str(&packet.json).expect("packet JSON")
    };
    let package = |p: Value, id: &str| -> Value {
        p["data_packages"]
            .as_array()
            .expect("packages")
            .iter()
            .find(|each| each["id"] == id)
            .expect("package")["data"]
            .clone()
    };
    // An unowned archived trace and a managed live count have different defects.
    let trace = package(packet("Sn2"), "EVIDENCE_ITEM");
    assert_eq!(trace["version"], "B");
    assert!(trace.get("owner").is_none());
    let live = package(packet("Sn3"), "EVIDENCE_ITEM");
    assert_eq!(live["owner"], "Station Operations");
    assert!(live.get("version").is_none());
    let claims = package(packet("Sn1"), "SUPPORTED_CLAIMS");
    assert_eq!(claims["supported_claims"][0]["element_id"], "G2");
    assert_eq!(claims["supported_claims"][1]["element_id"], "G3");
    // SCCG #107: each claim's other evidence, or that there is none.
    assert_eq!(
        claims["supported_claims"][0]["other_evidence_ids"],
        serde_json::json!([])
    );
    assert_eq!(
        claims["supported_claims"][1]["other_evidence_ids"],
        serde_json::json!(["Sn2"])
    );
    let trace = package(packet("Sn2"), "SUPPORTED_CLAIMS");
    assert_eq!(trace["supported_claims"][0]["element_id"], "G3");
    assert_eq!(
        trace["supported_claims"][0]["other_evidence_ids"],
        serde_json::json!(["Sn1"])
    );
    let count = package(packet("Sn3"), "SUPPORTED_CLAIMS");
    assert_eq!(count["supported_claims"][0]["element_id"], "G5");
    assert_eq!(
        count["supported_claims"][0]["other_evidence_ids"],
        serde_json::json!(["Sn4"])
    );
    // SCCG #108: the claim that covers the restart is beside G2.
    let siblings = package(packet("G2"), "SIBLING_CLAIMS");
    let siblings: Vec<&str> = siblings["siblings"]
        .as_array()
        .expect("siblings")
        .iter()
        .filter_map(|each| each["element_id"].as_str())
        .collect();
    assert!(
        siblings.contains(&"G3") && siblings.contains(&"G4") && !siblings.contains(&"G2"),
        "{siblings:?}"
    );
    let support = package(packet("J1"), "EVIDENCE_PATH");
    let origins: Vec<_> = support["evidence_items"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|each| (each["element_id"].clone(), each["support_origins"].clone()))
        .collect();
    assert_eq!(
        origins,
        [
            ("Sn1".into(), serde_json::json!(["G2", "G3"])),
            ("Sn2".into(), serde_json::json!(["G3"])),
        ]
    );
    let challenge = packet("CG1");
    assert_eq!(challenge["profile"]["id"], "challenge_review");
    assert_eq!(
        package(challenge.clone(), "DIRECT_CONTEXT")["assumptions"][0]["element_id"],
        "A1"
    );
    assert_eq!(
        package(challenge, "INHERITED_CONTEXT")["ancestor_assumptions"][0]["element_id"],
        "A1"
    );
    assert_eq!(
        package(packet("Sn5"), "SUPPORTED_CLAIMS")["supported_claims"][0]["element_id"],
        "CG1"
    );
    assert_eq!(
        package(packet("G4"), "EVIDENCE_PATH")["evidence_items"],
        serde_json::json!([])
    );
}
