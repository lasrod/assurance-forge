//! The pages of test results the security case cites are what CI said, and a
//! check that did not pass gets on none (`xtask::results`).

use std::path::{Path, PathBuf};

use xtask::results::{
    CHECKS, From, Job, Jobs, PAGES, Page, Passed, Record, Run, SIGNER, checks, corrected,
    is_signed, page, predicate, record, shows, stated, verifying,
};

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
    let record = record(&root()).unwrap_or_else(|error| panic!("{error}"));
    for (name, results) in &record.pages {
        let path = format!("{PAGES}/{name}.md");
        let made = page(name, results, &checks, is_signed(&root(), name))
            .unwrap_or_else(|error| panic!("{error}"));
        assert!(
            read(&path) == made,
            "{path} is not what the record makes: run `cargo xtask results`"
        );
        for check in &checks {
            if let Some(passed) = results.passed.get(&check.evidence) {
                assert!(!passed.runs.is_empty(), "{}", check.evidence);
            }
        }
    }
    // No page is there that the record does not have.
    let folder = std::fs::read_dir(root().join(PAGES)).expect("the pages' folder");
    for file in folder {
        let file = file.expect("a page").file_name();
        let name = file.to_string_lossy();
        let page = [".sigstore.json", ".json", ".md"]
            .iter()
            .find_map(|end| name.strip_suffix(end));
        assert!(
            page.is_some_and(|page| record.pages.contains_key(page)),
            "{PAGES}/{name} is of no page with a record"
        );
    }
}

/// The lines of a workflow that say something: not blank, and no comment.
fn said(workflow: &str) -> String {
    let lines = workflow
        .lines()
        .map(|line| line.split(" #").next().unwrap_or_default().trim_end())
        .filter(|line| !line.is_empty() && !line.trim_start().starts_with('#'));
    lines.collect::<Vec<_>>().join("\n")
}

/// The workflow that signs is the only one accepted, on main and started by
/// hand alone, and its job that may sign is, to the letter, the one reviewed:
/// it runs no code of the repository's (#1666).
#[test]
fn a_record_is_signed_by_one_workflow_that_runs_no_code_where_it_signs() {
    let asked = verifying("main").join(" ");
    for part in [
        "docs/assurance/results/main.json --bundle docs/assurance/results/main.sigstore.json",
        "--cert-identity https://github.com/lasrod/assurance-forge/.github/workflows/results.yml@refs/heads/main",
        "--source-ref refs/heads/main",
        "--predicate-type https://in-toto.io/attestation/test-result/v0.1",
        "--deny-self-hosted-runners",
    ] {
        assert!(asked.contains(part), "{part}: {asked}");
    }
    let workflow = said(&read(SIGNER));
    let (before, jobs) = workflow.split_once("\njobs:\n").expect("the jobs");
    let (record, sign) = jobs.split_once("\n  sign:\n").expect("the job that signs");
    let on = before
        .split_once("\non:\n")
        .and_then(|(_, rest)| rest.split_once("\npermissions: {}\n"))
        .expect("what starts it, then no permissions")
        .0;
    let starts: Vec<_> = on
        .lines()
        .filter(|line| line.starts_with("  ") && !line.starts_with("   "))
        .collect();
    assert_eq!(starts, ["  workflow_dispatch:"]);
    let has = |line: &str| record.lines().any(|it| it == line);
    assert!(has("    if: github.ref == 'refs/heads/main'"));
    assert!(
        record.contains("\n    permissions:\n      contents: read\n      actions: read\n    env:")
    );
    assert!(!record.contains("write"), "the job that records may write");
    assert!(record.contains(
        "run: |\n          set -o pipefail\n          rm -f \"docs/assurance/results/$PAGE.json\""
    ));
    assert_eq!(sign, SIGN, "review the job that signs, then change SIGN");
}

const SIGN: &str = r#"    name: Sign
    needs: record
    runs-on: ubuntu-latest
    timeout-minutes: 10
    permissions:
      id-token: write
      attestations: write
    steps:
      - uses: actions/download-artifact@9000827ccba6bdab643e8b6fd33ac0654aef8333
        with:
          name: record
          path: ${{ runner.temp }}/record
      - name: The record is the one asked for, and what is said of it is in it
        working-directory: ${{ runner.temp }}/record
        env:
          PAGE: ${{ inputs.page }}
          COMMIT: ${{ inputs.commit }}
        run: |
          jq -e --arg page "$PAGE" --arg commit "$COMMIT" --slurpfile said predicate.json \
            '.page == $page and .commit == $commit and (.passed | keys) == ($said[0].passedTests | sort)
              and $said[0].configuration[0].digest.gitCommit == $commit' "$PAGE.json"
      - uses: actions/attest@1e69f48acb82d1966a394da916b4c1698aa569d6
        id: attest
        with:
          subject-path: ${{ runner.temp }}/record/${{ inputs.page }}.json
          predicate-type: https://in-toto.io/attestation/test-result/v0.1
          predicate-path: ${{ runner.temp }}/record/predicate.json
      - uses: actions/upload-artifact@cf430e030ddbb5b0abf93d22962f4752f3646cd9
        with:
          name: signature
          path: ${{ steps.attest.outputs.bundle-path }}
          if-no-files-found: error
          retention-days: 7"#;

/// `gh` compares a file's digest alone, so a genuine signature of another
/// page would do for it.
#[test]
fn a_signature_of_another_page_or_that_says_something_else_is_refused() {
    let answer = |subject: &str, passed: &str| {
        format!(
            r#"[{{"verificationResult":{{"statement":{{"subject":[{{"name":"{subject}"}}],"predicate":{{"passedTests":["{passed}"]}}}}}}}}]"#
        )
    };
    let predicate = r#"{"passedTests":["a#b"]}"#;
    assert_eq!(
        stated("main", predicate, &answer("main.json", "a#b")),
        Ok(())
    );
    assert!(stated("main", predicate, &answer("weekly.json", "a#b")).is_err());
    assert!(stated("main", predicate, &answer("main.json", "c#d")).is_err());
    assert!(stated("main", predicate, "[]").is_err());
}

#[test]
fn a_signature_says_what_was_tested_and_what_passed() {
    let record = record(&root()).unwrap_or_else(|error| panic!("{error}"));
    for (name, page) in &record.pages {
        let said = predicate(&root(), name).unwrap_or_else(|error| panic!("{error}"));
        let said: serde_json::Value = serde_json::from_str(&said).expect("JSON");
        assert_eq!(said["result"], "PASSED");
        assert_eq!(
            said["configuration"][0]["digest"]["gitCommit"],
            page.commit.as_str()
        );
        let passed: Vec<_> = page.passed.keys().map(String::as_str).collect();
        assert_eq!(said["passedTests"], serde_json::json!(passed));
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
        on: "Linux".to_owned(),
        says: vec![says.to_owned()],
        by_hand: false,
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
    // A browser's test: its place among the others and its time are not
    // known before. One that passed only when tried again is no pass.
    let browser = from("  ok * [chromium] › *csp.spec.ts:* › it holds (*s)");
    let line = |rest: &str| format!("2026-12-25T08:59:25.8094224Z   {rest}");
    for (rest, passes) in [
        (
            r"ok  49 [chromium] › e2e\csp.spec.ts:71:1 › it holds (6.5s)",
            true,
        ),
        (
            "ok 7 [chromium] › e2e/csp.spec.ts:71:1 › it holds (1.2s)",
            true,
        ),
        (
            "ok 7 [chromium] › e2e/csp.spec.ts:71:1 › it holds (retry #1) (1.2s)",
            false,
        ),
        (
            "ok 7 [firefox] › e2e/csp.spec.ts:71:1 › it holds (1.2s)",
            false,
        ),
        (
            "ok 7 [chromium] › e2e/csp.spec.ts:71:1 › it holds not (1.2s)",
            false,
        ),
        (
            "x  7 [chromium] › e2e/csp.spec.ts:71:1 › it holds (1.2s)",
            false,
        ),
    ] {
        let shown = shows(&browser, &job(Some("success")), &line(rest));
        assert_eq!(shown.is_ok(), passes, "{rest}");
    }
    // A file of interface tests: its line has no names, so a test left out
    // may be the one the check is about.
    let interface = from("*✓*src/core/webAgents.test.ts *tests*");
    for (rest, passes) in [
        (
            "\u{1b}[32m✓\u{1b}[39m src/core/webAgents.test.ts \u{1b}[2m(\u{1b}[22m\u{1b}[2m33 tests\u{1b}[22m\u{1b}[2m)\u{1b}[22m",
            true,
        ),
        (
            "\u{1b}[32m✓\u{1b}[39m src/core/webAgents.test.ts \u{1b}[2m(\u{1b}[22m\u{1b}[2m33 tests\u{1b}[22m\u{1b}[2m | \u{1b}[22m\u{1b}[33m1 skipped\u{1b}[39m\u{1b}[2m)\u{1b}[22m",
            false,
        ),
    ] {
        let shown = shows(&interface, &job(Some("success")), &line(rest));
        assert_eq!(shown.is_ok(), passes, "{rest}");
    }
}

/// Whether the file of `evidence`, a test of the core or the interface, has
/// the test it names. An interface test is named by its title's letters and
/// digits.
fn has_its_test(file: &str, evidence: &str) -> bool {
    let (path, name) = evidence.split_once('#').expect("a file and a test");
    if path.ends_with(".rs") {
        return file.contains(&format!("fn {name}("));
    }
    let plain = |text: &str| -> String {
        text.chars()
            .filter(char::is_ascii_alphanumeric)
            .map(|letter| letter.to_ascii_lowercase())
            .collect()
    };
    plain(file).contains(&plain(name))
}

/// CI's log names the file of an interface test and not the test, so one that
/// was removed or renamed would still seem to pass.
#[test]
fn each_check_names_a_test_its_file_has() {
    let checks = checks(&read(CHECKS)).expect("the checks");
    let mut looked_at = 0;
    for check in &checks {
        let path = check.evidence.split('#').next().unwrap_or_default();
        let is_test = path.contains("/tests") && path.ends_with(".rs") || path.ends_with(".ts");
        // A retired check is on no page recorded from now on.
        let is_used = ["main", "weekly", "1.0.0"].iter().any(|on| check.is_on(on));
        if !is_test || !is_used {
            continue;
        }
        assert!(
            has_its_test(&read(path), &check.evidence),
            "{} is not in its file",
            check.evidence
        );
        looked_at += 1;
    }
    assert!(looked_at > 100, "only {looked_at} were looked at");
    let evidence = "ui/src/core/webAgents.test.ts#proves-nothing-to-a-program";
    assert!(has_its_test("it('proves nothing to a program')", evidence));
    assert!(!has_its_test("it('proves something')", evidence));
}

#[test]
fn a_check_that_does_not_say_what_shows_that_it_ran_is_refused() {
    let with = |from: &str| {
        checks(&format!(
            "[[check]]\nevidence = \"a#b\"\ntitle = \"T\"\nchecked = \"C\"\nexpected = \"E\"\nlimits = \"L\"\n{from}"
        ))
    };
    let from = |says: &str| {
        format!(
            "[[check.from]]\nworkflow = \"CI\"\njob = \"Rust\"\non = \"Linux\"\nsays = {says}\n"
        )
    };
    assert!(with(&from("[\"ok\"]")).is_ok());
    for refused in ["[]", "[\"\"]", "[\"*\"]"] {
        assert!(with(&from(refused)).is_err(), "{refused}");
    }
    assert!(with("from = []\n").is_err());
}

#[test]
fn a_check_is_recorded_on_the_pages_it_says_alone() {
    let with = |only: &str| {
        checks(&format!(
            "[[check]]\nevidence = \"a#b\"\ntitle = \"T\"\nchecked = \"C\"\nexpected = \"E\"\nlimits = \"L\"\n{only}\
             [[check.from]]\nworkflow = \"CI\"\njob = \"Rust\"\non = \"Linux\"\nsays = [\"ok\"]\n"
        ))
    };
    for (only, pages) in [
        ("", [true, true, false]),
        ("only = \"release\"\n", [false, true, false]),
        ("only = \"weekly\"\n", [false, false, true]),
        ("only = \"retired\"\n", [false, false, false]),
    ] {
        let check = &with(only).unwrap_or_else(|error| panic!("{error}"))[0];
        assert_eq!(
            ["main", "0.6.0", "weekly"].map(|page| check.is_on(page)),
            pages,
            "{only}"
        );
    }
    assert!(with("only = \"monthly\"\n").is_err());
}

/// A reader is told what does not show in a list of passes: other checks of
/// the commit that failed, a run that had failed before, a mistake found
/// later, on its own page alone; and an old result keeps its words.
#[test]
fn a_page_says_what_a_list_of_passes_hides() {
    let checks = checks(
        "[[check]]\nevidence = \"a#b\"\ntitle = \"New title\"\nchecked = \"C\"\n\
         expected = \"E\"\nlimits = \"L\"\n\
         [[check.from]]\nworkflow = \"CI\"\njob = \"Rust\"\non = \"Linux\"\nsays = [\"ok\"]\n\
         [[check.correction]]\npage = \"0.5.0\"\ntext = \"It read half the files.\"\n",
    )
    .unwrap_or_else(|error| panic!("{error}"));
    let results = |failed_before, failed: &[&str]| Page {
        page: "main".to_owned(),
        commit: "0123456789abcdef".to_owned(),
        made: "2026-12-05".to_owned(),
        jobs: Jobs {
            passed: 30,
            skipped: 2,
            failed: failed.iter().map(|name| (*name).to_owned()).collect(),
            again: Vec::new(),
        },
        passed: [(
            "a#b".to_owned(),
            Passed {
                title: "Old title".to_owned(),
                checked: "Old check.".to_owned(),
                expected: "E".to_owned(),
                limits: "L".to_owned(),
                date: "2026-12-05".to_owned(),
                runs: vec![Run {
                    job: "Rust".to_owned(),
                    on: "Linux".to_owned(),
                    url: "https://example.com".to_owned(),
                    failed_before,
                    by_hand: false,
                }],
            },
        )]
        .into(),
    };
    let made = |name, results| page(name, &results, &checks, false).expect("a page");
    let main = made("main", results(0, &[]));
    assert!(main.contains("## Old title") && !main.contains("New title"));
    assert!(main.contains("30 passed, none failed, 2 not needed"));
    assert!(main.contains("**Passed** on 5 December 2026, on Linux."));
    assert!(!main.contains("Run again") && !main.contains("Found later"));
    assert!(!main.contains("Started by hand"));
    let mut by_hand = results(0, &[]);
    by_hand.passed.get_mut("a#b").expect("setup").runs[0].by_hand = true;
    assert!(made("0.7.0", by_hand).contains("**Started by hand.** Somebody in the project"));
    let mut rerun = results(1, &["CI: Interface"]);
    rerun.jobs.again = vec!["CI: Rust".to_owned()];
    let main = made("main", rerun);
    assert!(main.contains("1 did not pass (CI: Interface)"));
    assert!(main.contains("1 of those that passed did so only when run again (CI: Rust)"));
    assert!(main.contains("ended once on this commit without a pass before it passed"));
    assert!(made("0.5.0", results(0, &[])).contains("**Found later.** It read half the files."));
    let signed = page("main", &results(0, &[]), &checks, true).expect("a page");
    assert!(signed.contains("## Where these results come from"));
    assert!(!main.contains("## Where these results come from"));
    // A correction that would show on no page is refused.
    let of = |name: &str| Record {
        pages: [(name.to_owned(), results(0, &[]))].into(),
    };
    assert_eq!(corrected(&of("0.5.0"), &checks), Ok(()));
    assert!(corrected(&of("0.5"), &checks).is_err());
}

#[test]
fn the_weekly_properties_checks_require_the_active_session_and_all_files() {
    let checks = checks(&read(CHECKS)).expect("the checks");
    let source = |evidence: &str| {
        let check = checks
            .iter()
            .find(|check| check.evidence == evidence)
            .unwrap_or_else(|| panic!("missing {evidence}"));
        assert!(check.is_on("weekly"));
        assert!(!check.is_on("main") && !check.is_on("0.8.0"));
        let [from] = check.from.as_slice() else {
            panic!("one job for {evidence}")
        };
        assert_eq!(from.workflow, "Properties");
        assert!(from.by_hand);
        from
    };
    let active = source("crates/af-desktop/packaging/network-use.mjs#use");
    assert_eq!(active.job, "Connections while the application is used");
    assert_eq!(active.on, "Windows");
    let passed = job(Some("success"));
    let lines = [
        "network-check: a request of the page to another computer is noticed, and so is a connection",
        "network-check: the case is opened and edited",
        "network-check: the case is saved",
        "network-check: the diagram is exported",
        "network-check: while a case was opened, edited, saved and exported, the webview made no connection beyond the computer",
    ];
    let log = lines.join("\n");
    assert_eq!(shows(active, &passed, &log), Ok(()));
    let idle =
        "network-check: the webview of the release build made no connection beyond the computer";
    for line in lines {
        for instead in [idle, ""] {
            assert!(
                shows(active, &passed, &log.replace(line, instead)).is_err(),
                "{line}, with {instead:?}"
            );
        }
    }
    let files = source("crates/af-api/examples/hostile.rs#all");
    assert_eq!(files.job, "Files made to be slow");
    assert_eq!(files.on, "Linux");
    assert_eq!(shows(files, &passed, "23 files opened, 0 failed"), Ok(()));
    for wrong in ["22 files opened, 0 failed", "23 files opened, 1 failed"] {
        assert!(shows(files, &passed, wrong).is_err());
    }
}
