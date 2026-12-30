//! What a commit asks to be looked at again (`cargo xtask assurance`,
//! #1503): the committed baseline and case, with controlled changes.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;

use xtask::assurance::{
    BASELINE, Baseline, CASE, Check, Checks, Versions, changes, read, report, unlike, versions,
};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn text(path: &str) -> String {
    std::fs::read_to_string(root().join(path)).unwrap_or_else(|error| panic!("{path}: {error}"))
}

fn baseline() -> Baseline {
    read(&text(BASELINE)).unwrap_or_else(|error| panic!("{error}"))
}

/// Everything as at the release.
fn accepted(baseline: &Baseline) -> Versions {
    baseline
        .inputs
        .iter()
        .map(|input| (input.key.clone(), Some(input.version.clone())))
        .collect()
}

/// The report on `now`, against `accepted`.
fn reported(now: &Versions, checks: &Checks) -> String {
    let baseline = baseline();
    let before = accepted(&baseline);
    let changes = changes("a candidate", now, Some(&before)).to_string();
    report(&baseline, &text(CASE), changes.as_bytes(), checks)
        .unwrap_or_else(|error| panic!("{error}"))
}

/// The row of the evidence at `location`.
fn row<'a>(report: &'a str, location: &str) -> &'a str {
    report
        .lines()
        .find(|line| line.starts_with('|') && line.contains(location))
        .unwrap_or_else(|| panic!("no {location} in {report}"))
}

#[test]
fn a_commit_that_changes_nothing_covered_asks_for_nothing() {
    let report = reported(&accepted(&baseline()), &Checks::NotAsked);
    assert!(
        report.contains("**0 to look at again**, 4 not affected, 0 not known"),
        "{report}"
    );
    // What is not followed is said to be not known, never not affected.
    assert!(report.contains("is not known"), "{report}");
}

#[test]
fn a_changed_input_asks_for_the_evidence_that_covers_it_alone() {
    let mut now = accepted(&baseline());
    now.insert("deny.toml".to_owned(), Some("1".repeat(40)));
    let report = reported(&now, &Checks::NotAsked);
    assert!(
        report.contains("**1 to look at again**, 3 not affected, 0 not known"),
        "{report}"
    );
    let row = row(&report, "security.yml#cargo-deny");
    assert!(row.contains("Look at again"), "{row}");
    assert!(
        row.contains("`deny.toml`: c8275275cd28 → 111111111111 (changed by this change)"),
        "{row}"
    );
    // The claims it reaches, and not the case's others.
    assert!(row.contains("| G1, G1.6, G1.6.8, G1.6.1 |"), "{row}");
}

#[test]
fn a_report_that_says_nothing_of_what_it_covers_is_not_followed() {
    // As every piece of evidence has one once the case is pinned.
    let mut baseline = baseline();
    let changes = changes("a candidate", &accepted(&baseline), None).to_string();
    let left = baseline.evidence.pop().expect("setup: evidence");
    let report = report(
        &baseline,
        &text(CASE),
        changes.as_bytes(),
        &Checks::NotAsked,
    )
    .unwrap_or_else(|error| panic!("{error}"));
    assert!(report.contains("of the 3 pieces of evidence followed"));
    // Every other Solution, by its identifier.
    let others = text(CASE).matches("<value content=\"Sn").count() - 3;
    let said = format!("the case's other {others} pieces");
    assert!(others > 100 && report.contains(&said), "{said}: {report}");
    assert!(!report.contains(&left.location), "{report}");
}

#[test]
fn what_is_not_there_is_not_known() {
    let mut now = accepted(&baseline());
    now.insert("crates/af-link".to_owned(), None);
    let report = reported(&now, &Checks::NotAsked);
    assert!(
        report.contains("**0 to look at again**, 3 not affected, 1 not known"),
        "{report}"
    );
    let row = row(&report, "an_agent_reads_and_files");
    assert!(
        row.contains("`crates/af-link`: not there, or not named"),
        "{row}"
    );
}

#[test]
fn a_job_failed_or_not_run_is_said_and_one_passed_changes_no_answer() {
    let mut now = accepted(&baseline());
    now.insert("deny.toml".to_owned(), Some("1".repeat(40)));
    let known = Checks::Known(BTreeMap::from([
        ("Rust dependencies (cargo-deny)".to_owned(), Check::Passed),
        (
            "Desktop (Windows build and smoke test)".to_owned(),
            Check::Failed,
        ),
    ]));
    let report = reported(&now, &known);
    let deny = row(&report, "security.yml#cargo-deny");
    assert!(
        deny.contains("Look at again") && deny.contains(": passed"),
        "{deny}"
    );
    assert!(
        row(&report, "an_agent_reads_and_files").contains("**failed**"),
        "{report}"
    );
    assert!(
        row(&report, "every_sample_written").contains("**not run** at this commit"),
        "{report}"
    );
    let report = reported(&now, &Checks::NotKnown("gh: no network".to_owned()));
    assert!(report.contains("not known: gh: no network."), "{report}");
}

#[test]
fn a_baseline_that_is_wrong_is_refused() {
    let good = text(BASELINE);
    let with = |from: &str, to: &str| {
        assert!(good.contains(from), "setup: {from}");
        read(&good.replacen(from, to, 1)).map(|_| ())
    };
    assert!(with("\"key\": \"deny.toml\"", "\"key\": \"Cargo.lock\"").is_err());
    assert!(with("\"key\": \"deny.toml\"", "\"key\": \"other.toml\"").is_err());
    assert!(with("\"release\"", "\"released\"").is_err());
    let mut value: serde_json::Value = serde_json::from_str(&good).expect("baseline");
    let keys = value["evidence"][0]["covers"]
        .as_array_mut()
        .expect("inputs");
    keys.push(keys[0].clone());
    assert!(
        read(&value.to_string())
            .expect_err("duplicate key")
            .contains("twice")
    );
    // A version recorded that its commit does not have.
    let mut baseline = baseline();
    let there = accepted(&baseline);
    assert!(unlike(&baseline, &there).is_empty());
    baseline.inputs[0].version = "0".repeat(40);
    assert_eq!(unlike(&baseline, &there).len(), 1);
}

#[test]
fn an_input_is_read_from_the_commit_not_from_the_folder() {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join("assurance-commits");
    if folder.exists() {
        std::fs::remove_dir_all(&folder).expect("setup: the last run's folder goes");
    }
    std::fs::create_dir_all(folder.join("part")).expect("setup: a folder");
    let git = |arguments: &[&str]| {
        let output = Command::new("git")
            .arg("-C")
            .arg(&folder)
            .args(["-c", "user.name=test", "-c", "user.email=test@example.com"])
            .args(["-c", "commit.gpgsign=false", "-c", "core.autocrlf=false"])
            .args(arguments)
            .output()
            .expect("setup: git runs");
        assert!(output.status.success(), "setup: {output:?}");
        String::from_utf8_lossy(&output.stdout).trim().to_owned()
    };
    let put = |path: &str, text: &str| {
        std::fs::write(folder.join(path), text).expect("setup: a file is written");
    };
    let commit = || {
        git(&["add", "-A"]);
        git(&["commit", "-q", "-m", "a change"]);
        git(&["rev-parse", "HEAD"])
    };
    let lock = |version: &str| format!("[[package]]\nname = \"sacm\"\nversion = \"{version}\"\n");
    git(&["init", "-q"]);
    put("part/a.rs", "one");
    put("Cargo.lock", &lock("0.7.3"));
    let first = commit();
    put("beside.md", "not covered");
    let beside = commit();
    put("part/a.rs", "two");
    put("Cargo.lock", &lock("0.7.4"));
    let covered = commit();
    put("part/a.rs", "not committed");

    let baseline = read(
        r#"{ "release": "1", "commit": "0000000000000000000000000000000000000000", "date": "2026-12-22",
             "inputs": [{ "key": "part", "version": "" }, { "key": "crate sacm", "version": "" },
                        { "key": "gone", "version": "" }],
             "evidence": [{ "location": "a", "check": "b", "covers": ["part", "crate sacm", "gone"] }] }"#,
    )
    .expect("setup: a baseline");
    let at = |commit: &str| versions(&folder, &baseline, commit).expect("git says");
    let was = at(&first);
    assert_eq!(was["crate sacm"].as_deref(), Some("0.7.3"));
    assert_eq!(was["gone"], None);
    assert!(was["part"].is_some());
    assert_eq!(at(&beside), was, "a change beside what is covered");
    let now = at(&covered);
    assert_ne!(now["part"], was["part"]);
    assert_eq!(now["crate sacm"].as_deref(), Some("0.7.4"));
}

#[test]
fn a_second_job_at_one_location_cannot_silently_disappear() {
    let mut value: serde_json::Value = serde_json::from_str(&text(BASELINE)).expect("baseline");
    let rows = value["evidence"].as_array_mut().expect("evidence");
    let mut other = rows[0].clone();
    other["check"] = serde_json::json!("another job");
    rows.push(other);
    let error = read(&value.to_string()).expect_err("the first job would hide the second");
    assert!(error.contains("twice"), "{error}");
}

#[test]
fn changing_the_scope_in_the_baseline_alone_cannot_leave_evidence_unaffected() {
    let mut baseline = baseline();
    let mut now = accepted(&baseline);
    now.insert("deny.toml".to_owned(), Some("1".repeat(40)));
    let file = changes("a candidate", &now, None).to_string();
    let evidence = baseline
        .evidence
        .iter_mut()
        .find(|it| {
            it.location
                .ends_with("#no_crate_of_the_project_opens_a_connection")
        })
        .expect("network check");
    evidence.covers.push("deny.toml".to_owned());
    let location = evidence.location.clone();
    let error = report(&baseline, &text(CASE), file.as_bytes(), &Checks::NotAsked)
        .expect_err("the case has not been regenerated with the added input");
    assert!(
        error.contains(&location) && error.contains("deny.toml"),
        "{error}"
    );
}

#[test]
fn the_case_must_name_the_same_release_and_input_versions_as_the_baseline() {
    let baseline = baseline();
    let file = changes("a candidate", &accepted(&baseline), None).to_string();
    for old in [&baseline.commit, &baseline.inputs[0].version] {
        let case = text(CASE).replace(&format!(r#"version="{old}""#), r#"version="older-version""#);
        assert_ne!(case, text(CASE));
        let error = report(&baseline, &case, file.as_bytes(), &Checks::NotAsked)
            .expect_err("a different release or input in the case");
        assert!(error.contains(BASELINE) && error.contains(CASE), "{error}");
    }
}

/// The address the case gives the evidence the baseline names `location`.
fn address(location: &str) -> String {
    let links: serde_json::Value =
        serde_json::from_str(&text("docs/assurance/links.json")).expect("the links");
    let blob = "https://github.com/lasrod/assurance-forge/blob";
    if let Some(at) = links["results"]["at"][location].as_str() {
        let commit = links["results"]["commit"].as_str().expect("its commit");
        return format!("{blob}/{commit}/{at}");
    }
    let path = location.split('#').next().expect("a path");
    let case = text(CASE);
    (links["commits"].as_object().expect("commits").iter())
        .filter_map(|(commit, parts)| {
            let part = parts[location].as_str()?;
            Some(format!("{blob}/{commit}/{path}#{part}"))
        })
        .find(|address| case.contains(&format!("\"{address}\"")))
        .unwrap_or_else(|| panic!("the case does not cite {location}"))
}

#[test]
fn each_location_of_the_baseline_is_one_report_of_the_case() {
    let baseline = baseline();
    let file = changes("a candidate", &accepted(&baseline), None).to_string();
    let first = &baseline.evidence[0].location;
    let moved = |from: &str, to: &str| {
        let case = text(CASE).replace(&format!("\"{from}\""), &format!("\"{to}\""));
        assert_ne!(case, text(CASE), "setup");
        report(&baseline, &case, file.as_bytes(), &Checks::NotAsked).expect_err("refused")
    };
    let error = moved(&address(first), "https://example.org/another");
    assert!(
        error.contains("no evidence at") && error.contains(first.as_str()),
        "{error}"
    );
    let error = moved(&address(&baseline.evidence[1].location), &address(first));
    assert!(
        error.contains("several reports at") && error.contains(first.as_str()),
        "{error}"
    );
}

#[test]
fn a_report_that_covers_more_than_the_baseline_says_is_refused() {
    let mut baseline = baseline();
    let file = changes("a candidate", &accepted(&baseline), None).to_string();
    let evidence = (baseline.evidence.iter_mut())
        .find(|it| it.covers.len() > 1)
        .expect("one that covers two");
    evidence.covers.pop();
    let location = evidence.location.clone();
    let error = report(&baseline, &text(CASE), file.as_bytes(), &Checks::NotAsked)
        .expect_err("the case covers one input more");
    assert!(
        error.contains(&location) && error.contains("the set of inputs"),
        "{error}"
    );
}

#[test]
fn the_release_is_named_by_its_commit_which_cannot_move() {
    let good = baseline().commit;
    let not_hex = "g".repeat(40);
    for name in ["HEAD", "v0.5.0", &good[..12], &not_hex] {
        let moved = text(BASELINE).replace(&good, name);
        let error = read(&moved).expect_err(name);
        assert!(error.contains("full id"), "{error}");
    }
}
