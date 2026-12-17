//! The core rebuild over the samples (step 1 of
//! `docs/roadmap/rebuild-testing.md`): the cases the editor made itself
//! rebuild with no gap (RB8), and each sample's constructs not made are
//! those `testdata/rebuild/gaps.toml` lists, no more and no fewer (RB6).

use std::path::PathBuf;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn gaps() -> Vec<af_rebuild::gaps::Gap> {
    let path = root().join("testdata/rebuild/gaps.toml");
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("setup: {}: {error}", path.display()));
    af_rebuild::gaps::read(&text).unwrap_or_else(|problems| panic!("{}", problems.join("\n")))
}

#[test]
fn rb8_a_case_the_editor_made_rebuilds_with_no_gap() {
    for (name, document) in af_rebuild::editor_made::cases() {
        let report = af_rebuild::rebuild(&document);
        assert!(
            report.issues.is_empty() && report.blocked.is_empty(),
            "{}",
            af_rebuild::markdown(name, &report, &[])
        );
        assert_eq!(report.made, report.nodes, "{name}");
        assert_eq!(report.ran, report.steps, "{name}");
    }
}

#[test]
fn rb6_each_sample_holds_the_gaps_listed_and_no_other() {
    let gaps = gaps();
    let mut problems = Vec::new();
    for sample in af_rebuild::SAMPLES {
        let path = root().join("testdata/sacm").join(sample);
        let bytes = std::fs::read(&path)
            .unwrap_or_else(|error| panic!("setup: {}: {error}", path.display()));
        let document = af_rebuild::read(&bytes).unwrap_or_else(|error| panic!("{sample}: {error}"));
        let report = af_rebuild::rebuild(&document);
        problems.extend(af_rebuild::gaps::check(sample, &report, &gaps));
    }
    for gap in &gaps {
        if !af_rebuild::SAMPLES.contains(&gap.sample.as_str()) {
            problems.push(format!("{}: listed, and not a sample rebuilt", gap.sample));
        }
    }
    assert!(
        problems.is_empty(),
        "{}\n\n`cargo xtask rebuild` prints each sample's report",
        problems.join("\n")
    );
}

/// The ids of the away elements of `document` that cite an interface's
/// citation, not the element itself (R20).
fn away_through_an_interface(document: &sacm::model::Document) -> Vec<String> {
    af_gsn::view::view(document, "en")
        .nodes
        .iter()
        .filter(|node| {
            node.away
                .as_ref()
                .is_some_and(|away| away.module != away.package)
        })
        .map(|node| node.id.clone())
        .collect()
}

#[test]
fn rb5_an_away_element_citing_an_interfaces_citation_means_what_one_citing_the_element_means() {
    // A sample's away elements citing interfaces' citations are rebuilt
    // citing the element itself, as Add Away does in a module (W60), with no
    // difference: the two forms are one meaning (R20, decided on
    // 17 December 2026).
    let mut through = 0;
    for sample in [
        "architecture.sacm.xmi",
        "modular-large.sacm.xmi",
        "contract-table.sacm.xmi",
    ] {
        let path = root().join("testdata/sacm").join(sample);
        let bytes = std::fs::read(&path)
            .unwrap_or_else(|error| panic!("setup: {}: {error}", path.display()));
        let document = af_rebuild::read(&bytes).unwrap_or_else(|error| panic!("{sample}: {error}"));
        let away = away_through_an_interface(&document);
        through += away.len();
        let report = af_rebuild::rebuild(&document);
        let named: Vec<String> = report
            .issues
            .iter()
            .filter(|issue| {
                issue.construct.starts_with("away ")
                    && away
                        .iter()
                        .any(|id| issue.construct.split_whitespace().last() == Some(id))
            })
            .map(|issue| format!("{} {}: {}", issue.construct, issue.code, issue.detail))
            .collect();
        assert!(named.is_empty(), "{sample}: {}", named.join("\n"));
    }
    assert!(
        through >= 8,
        "setup: {through} away elements citing an interface's citation"
    );
}
