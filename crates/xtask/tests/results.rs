//! The pages of test results the security case cites are what CI said, and a
//! check that did not pass gets on none (`xtask::results`).

use std::path::{Path, PathBuf};

use xtask::results::{CHECKS, From, Job, PAGES, RECORD, checks, page, record, shows};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read(path: &str) -> String {
    std::fs::read_to_string(root().join(path))
        .unwrap_or_else(|error| panic!("{path}: {error}"))
        .replace("\r\n", "\n")
}

#[test]
fn each_page_of_results_is_what_the_record_makes() {
    let checks = checks(&read(CHECKS)).unwrap_or_else(|error| panic!("{error}"));
    let record = record(&read(RECORD)).unwrap_or_else(|error| panic!("{error}"));
    for (name, results) in &record.pages {
        let path = format!("{PAGES}/{name}.md");
        let made = page(name, results, &checks).unwrap_or_else(|error| panic!("{error}"));
        assert!(
            read(&path) == made,
            "{path} is not what the record makes: run `cargo xtask results`"
        );
        for check in &checks {
            if let Some(passed) = results.passed.get(&check.evidence) {
                assert_eq!(passed.jobs.len(), check.from.len(), "{}", check.evidence);
            }
        }
    }
    // No page is there that the record does not have.
    let folder = std::fs::read_dir(root().join(PAGES)).expect("the pages' folder");
    for file in folder {
        let file = file.expect("a page").file_name();
        let name = file.to_string_lossy();
        assert!(
            record.pages.contains_key(name.trim_end_matches(".md")),
            "{PAGES}/{name} is not in {RECORD}"
        );
    }
}

fn job(conclusion: Option<&str>) -> Job {
    Job {
        id: 1,
        name: "Rust".to_owned(),
        conclusion: conclusion.map(str::to_owned),
        completed_at: None,
        html_url: String::new(),
    }
}

#[test]
fn only_a_job_that_passed_and_printed_its_lines_shows_a_pass() {
    let from = |says: &str| From {
        workflow: "CI".to_owned(),
        job: "Rust".to_owned(),
        says: vec![says.to_owned()],
    };
    let test = from("test it_holds ... ok");
    let log = "\u{feff}2026-12-25T08:59:25.8094223Z running 1 test\r\n\
               2026-12-25T08:59:25.8094224Z test it_holds ... ok\r\n";
    assert_eq!(shows(&test, &job(Some("success")), log), Ok(()));
    // Whatever the log says, a job that did not pass shows nothing.
    for conclusion in [Some("failure"), Some("skipped"), Some("cancelled"), None] {
        assert!(
            shows(&test, &job(conclusion), log).is_err(),
            "{conclusion:?}"
        );
    }
    // Not run, left out, or under a longer name.
    for other in [
        "",
        "2026-12-25T08:59:25.8094224Z test it_holds ... ignored",
        "2026-12-25T08:59:25.8094224Z test that_it_holds ... ok",
        "2026-12-25T08:59:25.8094224Z test it_holds ... ok, or so it says",
    ] {
        assert!(
            shows(&test, &job(Some("success")), other).is_err(),
            "{other}"
        );
    }
    // The start of a line, and never the command GitHub shows before it runs it.
    let start = from("cargo build -p af-wasm*");
    let ran = "2026-12-25T08:59:25.8094224Z cargo build -p af-wasm --release";
    let shown = "2026-12-25T08:59:25.8094224Z \u{1b}[36;1mcargo build -p af-wasm\u{1b}[0m";
    let group = "2026-12-25T08:59:25.8094224Z ##[group]Run cargo build -p af-wasm";
    assert_eq!(shows(&start, &job(Some("success")), ran), Ok(()));
    assert!(shows(&start, &job(Some("success")), shown).is_err());
    assert!(shows(&start, &job(Some("success")), group).is_err());
}

#[test]
fn a_check_that_does_not_say_what_shows_that_it_ran_is_refused() {
    let with = |from: &str| {
        checks(&format!(
            "[[check]]\nevidence = \"a#b\"\ntitle = \"T\"\nchecked = \"C\"\nlimits = \"L\"\n{from}"
        ))
    };
    let from =
        |says: &str| format!("[[check.from]]\nworkflow = \"CI\"\njob = \"Rust\"\nsays = {says}\n");
    assert!(with(&from("[\"ok\"]")).is_ok());
    for refused in ["[]", "[\"\"]", "[\"*\"]"] {
        assert!(with(&from(refused)).is_err(), "{refused}");
    }
    assert!(with("from = []\n").is_err());
}
