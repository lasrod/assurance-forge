//! `cargo xtask results` writes the pages of test results the security case
//! cites, `docs/assurance/results/<page>.md`, and `cargo xtask results record
//! <page> <commit> [<evidence>…]` first looks the results up in GitHub's CI
//! runs of a commit of main.
//!
//! A reader of the case opens a result in plain words, not the code of a test
//! (decided on 25 December 2026, SD17 of `docs/roadmap/security-1-0.md`).
//! [`CHECKS`], written by hand, says what each check looks at; each page's
//! record, `<page>.json` beside it, written by `record` alone, holds what CI
//! said. The workflow [`SIGNER`] makes a record on GitHub and signs it;
//! `cargo xtask results verify` checks the signatures (#1666). A check that failed, did
//! not run, or did not print what shows that it ran is refused, so no page
//! says that it passed. GitHub keeps a run's log for 90 days, so a page is
//! recorded within that time; the page and the record stay. What a page
//! holds, and why, is in `docs/testing/test-results.md`.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;
use std::process::Command;

use serde::{Deserialize, Serialize};

/// What is checked, from the repository's root.
pub const CHECKS: &str = "docs/assurance/checks.toml";
/// The folder of the pages, `<page>.md`, with what CI said for each,
/// `<page>.json`, and that file's signature, `<page>.sigstore.json`.
pub const PAGES: &str = "docs/assurance/results";
/// The end of a signature's file name.
const SIGNATURE: &str = ".sigstore.json";
/// The workflow that makes and signs a record. It is the only one accepted,
/// and its runs are no checks of a commit.
pub const SIGNER: &str = ".github/workflows/results.yml";
/// What a signature says of a record: in-toto's Test Result.
const PREDICATE: &str = "https://in-toto.io/attestation/test-result/v0.1";

const REPOSITORY: &str = "https://github.com/lasrod/assurance-forge";

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct CheckFile {
    check: Vec<Check>,
}

/// A check, in the words of a reader who does not know the code.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Check {
    /// What does the checking, `path#name`.
    pub evidence: String,
    pub title: String,
    pub checked: String,
    /// What counts as a pass.
    pub expected: String,
    pub limits: String,
    /// The page that alone can have it, `release` or `weekly`: what CI does
    /// for a release, or each week; or `retired`, for one that is no longer
    /// made and stays for the pages that have it. Without it, main and every
    /// release have it.
    pub only: Option<Only>,
    pub from: Vec<From>,
    /// What was found wrong with a result after its page was made.
    #[serde(default)]
    pub correction: Vec<Correction>,
}

/// The page a check is on, when not on main's and each release's.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Only {
    Release,
    Weekly,
    Retired,
}

impl Check {
    /// Whether the page `name`, recorded now, has this check.
    #[must_use]
    pub fn is_on(&self, name: &str) -> bool {
        match name {
            "main" => self.only.is_none(),
            "weekly" => self.only == Some(Only::Weekly),
            _ => matches!(self.only, None | Some(Only::Release)),
        }
    }
}

/// What a reader of a page made before must know of a check.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Correction {
    pub page: String,
    pub text: String,
}

/// A CI job a result is read from.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct From {
    pub workflow: String,
    /// Its name, or with `*` for any text, the names of the jobs that share
    /// the work: all must pass, and one must have the lines.
    pub job: String,
    /// The system it runs on.
    pub on: String,
    /// The lines its log must have, `*` for any text: a count or a time.
    pub says: Vec<String>,
    /// Read from the run somebody started by hand, for a job that no other
    /// run of the commit has. The page says so, and two such runs are
    /// refused. The same run tried again is taken, and the page says that it
    /// was; a run deleted on GitHub leaves no trace.
    #[serde(default)]
    pub by_hand: bool,
}

/// What CI said, by page.
#[derive(Debug, Default)]
pub struct Record {
    pub pages: BTreeMap<String, Page>,
}

/// The results at one commit.
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Page {
    /// Its own name: a record signed for one page is not another's.
    pub page: String,
    pub commit: String,
    /// The day it was last recorded, UTC.
    pub made: String,
    /// How every job of the workflows the results are from ended.
    pub jobs: Jobs,
    /// By the check's evidence.
    pub passed: BTreeMap<String, Passed>,
}

/// How the jobs of a commit ended: the results are chosen from among them, so
/// a reader is told of the rest.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Jobs {
    pub passed: usize,
    pub skipped: usize,
    /// The names of those that did not pass, and of runs that failed with no
    /// job to blame.
    pub failed: Vec<String>,
    /// The names of those that passed only when run again.
    #[serde(default)]
    pub again: Vec<String>,
}

/// A check that passed, in the words it had when it was recorded: a check
/// made stronger later never says so of an earlier result.
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Passed {
    pub title: String,
    pub checked: String,
    pub expected: String,
    pub limits: String,
    /// The day its last job ended, UTC.
    pub date: String,
    pub runs: Vec<Run>,
}

/// A job a result was read from.
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Run {
    pub job: String,
    pub on: String,
    pub url: String,
    /// How often it had failed at this commit before it passed.
    pub failed_before: usize,
    /// Whether somebody started it by hand.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub by_hand: bool,
}

/// A CI job as GitHub gives it.
#[derive(Clone, Debug, Deserialize)]
pub struct Job {
    pub id: u64,
    pub name: String,
    pub conclusion: Option<String>,
    pub completed_at: Option<String>,
    pub html_url: String,
}

/// Reads the checks.
///
/// # Errors
///
/// What in them is wrong: they cannot be read, one is there twice, or one
/// says nothing of what shows that it ran.
pub fn checks(text: &str) -> Result<Vec<Check>, String> {
    let file: CheckFile = toml::from_str(text).map_err(|error| format!("{CHECKS}: {error}"))?;
    for (at, check) in file.check.iter().enumerate() {
        let before = &file.check[..at];
        if before
            .iter()
            .any(|it| it.evidence == check.evidence || it.title == check.title)
        {
            return Err(format!("{CHECKS}: {} is there twice", check.evidence));
        }
        let shown = |from: &From| {
            !from.says.is_empty()
                && from
                    .says
                    .iter()
                    .all(|line| line.contains(char::is_alphanumeric))
        };
        if check.from.is_empty() || !check.from.iter().all(shown) {
            return Err(format!(
                "{CHECKS}: {} does not say what shows that it ran",
                check.evidence
            ));
        }
        let words = [&check.title, &check.checked, &check.expected, &check.limits];
        if words.iter().any(|text| text.trim().is_empty()) {
            return Err(format!("{CHECKS}: {} leaves a text empty", check.evidence));
        }
    }
    Ok(file.check)
}

/// Reads the record of each page.
///
/// # Errors
///
/// When one cannot be read.
pub fn record(root: &Path) -> Result<Record, String> {
    let mut all = Record::default();
    let folder =
        std::fs::read_dir(root.join(PAGES)).map_err(|error| format!("{PAGES}: {error}"))?;
    for file in folder {
        let file = file.map_err(|error| format!("{PAGES}: {error}"))?;
        let file = file.file_name().to_string_lossy().into_owned();
        if file.ends_with(SIGNATURE) {
            continue;
        }
        if let Some(name) = file.strip_suffix(".json") {
            let path = format!("{PAGES}/{file}");
            let page: Page = std::fs::read_to_string(root.join(&path))
                .map_err(|error| error.to_string())
                .and_then(|text| serde_json::from_str(&text).map_err(|error| error.to_string()))
                .map_err(|error| format!("{path}: {error}"))?;
            if page.page != name {
                return Err(format!("{path} is the record of the page {}", page.page));
            }
            all.pages.insert(name.to_owned(), page);
        }
    }
    Ok(all)
}

/// Whether the record of the page `name` has a signature beside it.
#[must_use]
pub fn is_signed(root: &Path, name: &str) -> bool {
    root.join(PAGES)
        .join(format!("{name}{SIGNATURE}"))
        .is_file()
}

/// What the signature of the page `name` says of it, as in-toto's Test Result
/// has it: the commit tested, which holds the workflows too, where GitHub
/// shows its checks, and the checks that passed.
///
/// # Errors
///
/// When the page has no record.
pub fn predicate(root: &Path, name: &str) -> Result<String, String> {
    let record = record(root)?;
    let page = record
        .pages
        .get(name)
        .ok_or_else(|| format!("{PAGES}/{name}.json is not there"))?;
    let said = serde_json::json!({
        "result": "PASSED",
        "configuration": [{
            "uri": format!("git+{REPOSITORY}@{}", page.commit),
            "digest": { "gitCommit": page.commit },
        }],
        "url": format!("{REPOSITORY}/commit/{}/checks", page.commit),
        "passedTests": page.passed.keys().collect::<Vec<_>>(),
    });
    serde_json::to_string_pretty(&said)
        .map(|text| text + "\n")
        .map_err(|error| error.to_string())
}

/// What `gh` is asked to check the record of the page `name` by.
#[must_use]
pub fn verifying(name: &str) -> Vec<String> {
    let mut asked = vec![
        "attestation".to_owned(),
        "verify".to_owned(),
        format!("{PAGES}/{name}.json"),
        "--bundle".to_owned(),
        format!("{PAGES}/{name}{SIGNATURE}"),
    ];
    let signer = format!("{REPOSITORY}/{SIGNER}@refs/heads/main");
    for (option, value) in [
        ("--repo", "lasrod/assurance-forge"),
        ("--cert-identity", signer.as_str()),
        ("--source-ref", "refs/heads/main"),
        ("--predicate-type", PREDICATE),
        ("--format", "json"),
    ] {
        asked.extend([option.to_owned(), value.to_owned()]);
    }
    asked.push("--deny-self-hosted-runners".to_owned());
    asked
}

/// Whether what `gh` said of a signature, `answer`, is of the page `name` and
/// says `predicate` of it: `gh` itself compares the file's digest alone.
///
/// # Errors
///
/// Why it is not.
pub fn stated(name: &str, predicate: &str, answer: &str) -> Result<(), String> {
    let read = |text: &str| {
        serde_json::from_str::<serde_json::Value>(text).map_err(|error| error.to_string())
    };
    let answer = read(answer)?;
    let [one] = answer.as_array().map(Vec::as_slice).unwrap_or_default() else {
        return Err("not one signature".to_owned());
    };
    let statement = &one["verificationResult"]["statement"];
    let subjects: Vec<_> = statement["subject"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|subject| subject["name"].as_str().unwrap_or_default())
        .collect();
    if subjects != [format!("{name}.json")] {
        return Err(format!("the signature is of {}", subjects.join(", ")));
    }
    if statement["predicate"] != read(predicate)? {
        return Err("the signature says something else than the record".to_owned());
    }
    Ok(())
}

/// Checks that each record is one the workflow [`SIGNER`] made on `main` for
/// that page, by its signature, and answers with their pages. A release's is
/// of the commit its tag names.
///
/// # Errors
///
/// Every page whose record has no signature, or not its own.
pub fn verify(root: &Path) -> Result<Vec<String>, String> {
    let record = record(root)?;
    if record.pages.is_empty() {
        return Err(format!("{PAGES} has no record"));
    }
    let mut wrong = Vec::new();
    for (name, page) in &record.pages {
        if !matches!(name.as_str(), "main" | "weekly")
            && let Err(error) = released(root, name, &page.commit)
        {
            wrong.push(error);
            continue;
        }
        if !is_signed(root, name) {
            wrong.push(format!("{PAGES}/{name}.json has no signature"));
            continue;
        }
        let output = Command::new("gh")
            .current_dir(root)
            .args(verifying(name))
            .output()
            .map_err(|error| format!("gh: {error}"))?;
        let is_it = if output.status.success() {
            stated(
                name,
                &predicate(root, name)?,
                &String::from_utf8_lossy(&output.stdout),
            )
        } else {
            Err(String::from_utf8_lossy(&output.stderr).trim().to_owned())
        };
        if let Err(error) = is_it {
            wrong.push(format!(
                "{PAGES}/{name}.json could not be verified: {error}"
            ));
        }
    }
    if wrong.is_empty() {
        Ok(record.pages.into_keys().collect())
    } else {
        Err(wrong.join("\n"))
    }
}

/// Whether `job`, whose log is `log`, shows that what `from` names passed.
///
/// # Errors
///
/// Why it does not.
pub fn shows(from: &From, job: &Job, log: &str) -> Result<(), String> {
    let conclusion = job.conclusion.as_deref().unwrap_or("not ended");
    if conclusion != "success" {
        return Err(format!("the job {} is {conclusion}", job.name));
    }
    for wanted in &from.says {
        // A browser test that failed, and passed when tried again, says so in
        // its line: that is no pass. Nor is a file of interface tests with
        // one left out: its line says how many, not which.
        let said = |line: &str| {
            like(line, wanted) && !line.contains("(retry #") && !line.contains(" skipped")
        };
        if !log.lines().map(printed).any(said) {
            return Err(format!("the job {} did not print: {wanted}", job.name));
        }
    }
    Ok(())
}

/// Whether `text` is `pattern`, in which `*` stands for any text.
fn like(text: &str, pattern: &str) -> bool {
    let Some((start, rest)) = pattern.split_once('*') else {
        return text == pattern;
    };
    text.strip_prefix(start).is_some_and(|after| {
        rest.is_empty() || after.char_indices().any(|(at, _)| like(&after[at..], rest))
    })
}

/// A line of a job's log without the time GitHub puts before it. A command
/// GitHub shows before it runs it keeps its colour codes, and so is never
/// taken for what the command printed.
fn printed(line: &str) -> &str {
    let line = line.trim_start_matches('\u{feff}').trim_end();
    match line.split_once(' ') {
        Some((time, rest)) if time.ends_with('Z') && time.contains('T') => rest,
        _ => line,
    }
}

/// What the page `name` is of.
fn version(name: &str) -> String {
    match name {
        "main" => "the development version".to_owned(),
        "weekly" => "the weekly run".to_owned(),
        _ => format!("release {name}"),
    }
}

/// The page `name`: each result it has, in the order of `checks`, and how a
/// reader checks its record when it `is_signed`.
///
/// # Errors
///
/// When it has a result of a check that is not there.
pub fn page(name: &str, page: &Page, checks: &[Check], is_signed: bool) -> Result<String, String> {
    for evidence in page.passed.keys() {
        if !checks.iter().any(|check| check.evidence == *evidence) {
            return Err(format!(
                "{PAGES}/{name}.json has {evidence}, no check of {CHECKS}"
            ));
        }
    }
    let commit = &page.commit;
    let short = commit.get(..8).unwrap_or(commit);
    let version = version(name);
    let failed = if page.jobs.failed.is_empty() {
        "none failed".to_owned()
    } else {
        format!(
            "{} did not pass ({})",
            page.jobs.failed.len(),
            page.jobs.failed.join(", ")
        )
    };
    let again = if page.jobs.again.is_empty() {
        String::new()
    } else {
        format!(
            ". {} of those that passed did so only when run again ({})",
            page.jobs.again.len(),
            page.jobs.again.join(", ")
        )
    };
    let mut out = format!(
        "# Test results: {version}\n\n\
         <!-- Made by `cargo xtask results` from docs/assurance/checks.toml and \
         docs/assurance/results/{name}.json. Do not edit. -->\n\n\
         What was checked of Assurance Forge, and what came out, for a reader of its \
         security case.\n\n\
         | | |\n|---|---|\n\
         | What was tested | Assurance Forge, {version}, at commit [{short}]({REPOSITORY}/commit/{commit}) |\n\
         | Report | {name}-{short}, made on {} |\n\
         | Results in this report | {}, all passed |\n\
         | All the automatic checks of this commit, but those of pull requests | {} passed, {failed}, {} not needed and skipped{again} |\n\
         | Who did the testing | The project itself, automatically, on GitHub's computers. No independent tester took part |\n\n\
         The results are of this commit alone, and say nothing of a later version. A result is \
         copied here only when GitHub says that the check ran and passed. The report holds \
         checks the security case cites, and may leave some of them out.\n",
        day(&page.made),
        page.passed.len(),
        page.jobs.passed,
        page.jobs.skipped,
    );
    for check in checks {
        let Some(passed) = page.passed.get(&check.evidence) else {
            continue;
        };
        let path = check.evidence.split('#').next().unwrap_or_default();
        let links: Vec<String> = passed
            .runs
            .iter()
            .map(|run| format!("[{}]({})", run.job, run.url))
            .collect();
        let mut systems: Vec<&str> = Vec::new();
        for run in &passed.runs {
            if !systems.contains(&run.on.as_str()) {
                systems.push(&run.on);
            }
        }
        // Writing to a String does not fail.
        let _ = write!(
            out,
            "\n## {}\n\n**Passed** on {}, on {}.\n",
            passed.title,
            day(&passed.date),
            in_words(&systems),
        );
        let failed: usize = passed.runs.iter().map(|run| run.failed_before).sum();
        if failed > 0 {
            let times = if failed == 1 {
                "once"
            } else {
                "more than once"
            };
            let _ = write!(
                out,
                "\n**Run again.** Its job ended {times} on this commit without a pass before it passed.\n"
            );
        }
        if passed.runs.iter().any(|run| run.by_hand) {
            out.push_str(
                "\n**Started by hand.** Somebody in the project started this check on this \
                 version. It does not run on every version by itself.\n",
            );
        }
        for correction in check.correction.iter().filter(|it| it.page == name) {
            let _ = write!(out, "\n**Found later.** {}\n", correction.text);
        }
        let _ = write!(
            out,
            "\n**What was checked.** {}\n\n\
             **What counts as a pass.** {}\n\n\
             **What this does not show.** {}\n\n\
             **To look closer.** The run on GitHub: {}. What does the checking: \
             [{path}]({REPOSITORY}/blob/{commit}/{path}).\n",
            passed.checked,
            passed.expected,
            passed.limits,
            links.join(", "),
        );
    }
    if is_signed {
        // Writing to a String does not fail.
        let _ = write!(
            out,
            "\n## Where these results come from\n\n\
             The record behind this page, [{name}.json]({name}.json), was made on GitHub's \
             computers from what GitHub says of the runs, and signed there. Anyone can check \
             that it has not been changed since: \
             [how to check a page](../../testing/test-results.md#checking-a-page).\n"
        );
    }
    out.push_str(
        "\n---\n\nEnd of the report. GitHub keeps the full log of a run for 90 days. This page \
         stays.\n",
    );
    Ok(out)
}

/// The names as a sentence has them: "Linux, Windows and macOS".
fn in_words(names: &[&str]) -> String {
    match names {
        [first @ .., last] if !first.is_empty() => format!("{} and {last}", first.join(", ")),
        _ => names.concat(),
    }
}

/// `2026-12-25` as `25 December 2026`; anything else as it is.
fn day(date: &str) -> String {
    const MONTHS: [&str; 12] = [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ];
    let parts: Vec<&str> = date.split('-').collect();
    let [year, month, day] = parts.as_slice() else {
        return date.to_owned();
    };
    let name = month
        .parse::<usize>()
        .ok()
        .and_then(|month| MONTHS.get(month.checked_sub(1)?));
    match name {
        Some(name) => format!("{} {name} {year}", day.trim_start_matches('0')),
        None => date.to_owned(),
    }
}

/// Whether each correction is of a result the record has: one of another
/// page or check would show nowhere.
///
/// # Errors
///
/// The first that is not.
pub fn corrected(record: &Record, checks: &[Check]) -> Result<(), String> {
    for check in checks {
        for Correction { page, .. } in &check.correction {
            let there = record.pages.get(page);
            if !there.is_some_and(|page| page.passed.contains_key(&check.evidence)) {
                return Err(format!(
                    "{CHECKS}: {} has a correction of {page}, which has no result of it",
                    check.evidence
                ));
            }
        }
    }
    Ok(())
}

/// Writes each page of the record.
///
/// # Errors
///
/// What cannot be read, made or written.
pub fn write(root: &Path) -> Result<Vec<String>, String> {
    let read = |path: &str| {
        std::fs::read_to_string(root.join(path)).map_err(|error| format!("{path}: {error}"))
    };
    let checks = checks(&read(CHECKS)?)?;
    let record = record(root)?;
    corrected(&record, &checks)?;
    let mut written = Vec::new();
    for (name, results) in &record.pages {
        let path = format!("{PAGES}/{name}.md");
        std::fs::write(
            root.join(&path),
            page(name, results, &checks, is_signed(root, name))?,
        )
        .map_err(|error| format!("{path}: {error}"))?;
        written.push(path);
    }
    Ok(written)
}

/// Looks up the result at `commit`, a full id, of each check, or of those
/// whose evidence is in `only`, and records them on the page `name`: `main`,
/// `weekly`, or a release, by its tag, whose commit it then must be. Named
/// checks join those the page has at the same commit. Answers with the checks
/// whose file is not as it was at `commit`: their words are of the file as it
/// is now, and are to be read against the earlier one.
///
/// # Errors
///
/// Every check without a pass, and why; then nothing is recorded.
pub fn look_up(
    root: &Path,
    name: &str,
    commit: &str,
    only: &[&str],
) -> Result<Vec<String>, String> {
    if !matches!(name, "main" | "weekly") {
        let safe = |c: char| c.is_ascii_alphanumeric() || matches!(c, '.' | '-');
        if !name.starts_with(|c: char| c.is_ascii_digit()) || !name.chars().all(safe) {
            return Err(format!("{name} is no page: main, weekly or a release"));
        }
        released(root, name, commit)?;
    }
    is_on_main(root, commit)?;
    let text =
        std::fs::read_to_string(root.join(CHECKS)).map_err(|error| format!("{CHECKS}: {error}"))?;
    let checks = checks(&text)?;
    if let Some(unknown) = only
        .iter()
        .find(|evidence| !checks.iter().any(|check| check.evidence == **evidence))
    {
        return Err(format!("{unknown} is no check of {CHECKS}"));
    }
    if let Some(check) = checks
        .iter()
        .find(|check| only.contains(&check.evidence.as_str()) && !check.is_on(name))
    {
        return Err(format!("{} is not for the page {name}", check.evidence));
    }
    let mut held = record(root)?;
    let mut passed = BTreeMap::new();
    if !only.is_empty()
        && let Some(page) = held.pages.remove(name)
    {
        if page.commit != commit {
            return Err(format!(
                "the page {name} is of {}: record all its checks at {commit}, or name none",
                page.commit
            ));
        }
        passed = page.passed;
    }
    let jobs = jobs(root, name, commit)?;
    let mut logs: BTreeMap<u64, String> = BTreeMap::new();
    let mut wrong = Vec::new();
    let mut changed = Vec::new();
    for check in &checks {
        if !check.is_on(name) || !only.is_empty() && !only.contains(&check.evidence.as_str()) {
            continue;
        }
        if is_changed(root, commit, &check.evidence)? {
            changed.push(check.evidence.clone());
        }
        let mut found = Passed {
            title: check.title.clone(),
            checked: check.checked.clone(),
            expected: check.expected.clone(),
            limits: check.limits.clone(),
            date: String::new(),
            runs: Vec::new(),
        };
        for from in &check.from {
            let result = named(&jobs, from).and_then(|named| {
                let failed_before: usize = named.iter().map(|it| it.failed_before).sum();
                shown(&named, from, |job| {
                    if let Some(log) = logs.get(&job.id) {
                        return Ok(log.clone());
                    }
                    let log = gh(root, &[&api(&format!("jobs/{}/logs", job.id))])?;
                    logs.insert(job.id, log.clone());
                    Ok(log)
                })
                .map(|of| (of, failed_before))
            });
            match result {
                Ok((of, failed_before)) => {
                    let ended = of.job.completed_at.as_deref().unwrap_or_default();
                    let date = ended.split('T').next().unwrap_or_default();
                    found.date = found.date.max(date.to_owned());
                    found.runs.push(Run {
                        job: of.job.name.clone(),
                        on: from.on.clone(),
                        url: of.job.html_url.clone(),
                        failed_before,
                        by_hand: from.by_hand,
                    });
                }
                Err(error) => wrong.push(format!("{}: {error}", check.evidence)),
            }
        }
        passed.insert(check.evidence.clone(), found);
    }
    if !wrong.is_empty() {
        return Err(format!("nothing is recorded:\n{}", wrong.join("\n")));
    }
    let page = Page {
        page: name.to_owned(),
        commit: commit.to_owned(),
        made: gh(root, &["--jq", "now | todate | .[:10]", "rate_limit"])?
            .trim()
            .to_owned(),
        jobs: ended(&jobs)?,
        passed,
    };
    let text = serde_json::to_string_pretty(&page).map_err(|error| error.to_string())?;
    let path = format!("{PAGES}/{name}.json");
    std::fs::write(root.join(&path), text + "\n").map_err(|error| format!("{path}: {error}"))?;
    // A signature there is of the record before.
    let signature = root.join(PAGES).join(format!("{name}{SIGNATURE}"));
    if signature.exists() {
        std::fs::remove_file(&signature)
            .map_err(|error| format!("{PAGES}/{name}{SIGNATURE}: {error}"))?;
    }
    Ok(changed)
}

/// Whether the tag of the release `name` is at `commit`.
fn released(root: &Path, name: &str, commit: &str) -> Result<(), String> {
    let tagged = crate::assurance::commit(root, &format!("refs/tags/{name}"))?;
    if tagged == commit {
        Ok(())
    } else {
        Err(format!("release {name} is {tagged}, not {commit}"))
    }
}

/// Whether `commit` is on `main`, as the clone last had it from GitHub: on
/// another branch, whoever may push it says what its runs do and print.
fn is_on_main(root: &Path, commit: &str) -> Result<(), String> {
    let status = Command::new("git")
        .current_dir(root)
        .args(["merge-base", "--is-ancestor", commit, "origin/main"])
        .status()
        .map_err(|error| format!("git: {error}"))?;
    match status.code() {
        Some(0) => Ok(()),
        Some(1) => Err(format!("{commit} is not on main")),
        _ => Err("git cannot say whether the commit is on main".to_owned()),
    }
}

/// Whether the file of `evidence` is not as it was at `commit`.
fn is_changed(root: &Path, commit: &str, evidence: &str) -> Result<bool, String> {
    let path = evidence.split('#').next().unwrap_or_default();
    let status = Command::new("git")
        .current_dir(root)
        .args(["diff", "--quiet", commit, "--", path])
        .status()
        .map_err(|error| format!("git: {error}"))?;
    match status.code() {
        Some(0) => Ok(false),
        Some(1) => Ok(true),
        _ => Err(format!("git cannot compare {path} with {commit}")),
    }
}

/// A job of a run at the commit.
#[derive(Clone, Debug)]
struct Found {
    workflow: String,
    /// Whether results are read from it: not from a run started by hand,
    /// which is there to be counted alone, but for a check that says
    /// `by_hand`.
    cited: bool,
    by_hand: bool,
    job: Job,
    failed_before: usize,
}

/// How the jobs ended.
///
/// # Errors
///
/// When one still runs: how it ends would be missing from the page.
fn ended(jobs: &[Found]) -> Result<Jobs, String> {
    let mut all = Jobs::default();
    for Found {
        workflow,
        job,
        failed_before,
        ..
    } in jobs
    {
        match job.conclusion.as_deref() {
            Some("success") => {
                all.passed += 1;
                if *failed_before > 0 {
                    all.again.push(format!("{workflow}: {}", job.name));
                }
            }
            Some("skipped" | "neutral") => all.skipped += 1,
            Some(_) => all.failed.push(format!("{workflow}: {}", job.name)),
            None => return Err(format!("{workflow}: {} has not ended", job.name)),
        }
    }
    Ok(all)
}

/// The jobs `from` names that ran: one, unless it names several with `*`.
///
/// # Errors
///
/// When none ran, or several did and `from` names one.
fn named<'a>(jobs: &'a [Found], from: &From) -> Result<Vec<&'a Found>, String> {
    let is_it = |it: &Found| it.workflow == from.workflow && like(&it.job.name, &from.job);
    let ran_by_itself = jobs
        .iter()
        .any(|it| it.cited && is_it(it) && it.job.conclusion.as_deref() != Some("skipped"));
    if from.by_hand && ran_by_itself {
        return Err(format!(
            "the job {} also ran by itself: read that one, not the one by hand",
            from.job
        ));
    }
    let all: Vec<&Found> = jobs
        .iter()
        .filter(|it| if from.by_hand { it.by_hand } else { it.cited })
        .filter(|it| is_it(it))
        .collect();
    let ran: Vec<&Found> = all
        .iter()
        .copied()
        .filter(|it| it.job.conclusion.as_deref() != Some("skipped"))
        .collect();
    if all.is_empty() {
        Err(format!("{} has no job {}", from.workflow, from.job))
    } else if ran.is_empty() {
        Err(format!("the job {} is skipped", from.job))
    } else if ran.len() > 1 && !from.job.contains('*') {
        Err(format!("{} has several jobs {}", from.workflow, from.job))
    } else {
        Ok(ran)
    }
}

/// The one of `jobs` that shows what `from` names, `log` giving a job's log.
///
/// # Errors
///
/// When one of them did not pass, or none shows it.
fn shown<'a>(
    jobs: &[&'a Found],
    from: &From,
    mut log: impl FnMut(&Job) -> Result<String, String>,
) -> Result<&'a Found, String> {
    if let Some(of) = jobs
        .iter()
        .find(|it| it.job.conclusion.as_deref() != Some("success"))
    {
        shows(from, &of.job, "")?;
    }
    let mut why = String::new();
    for of in jobs {
        match shows(from, &of.job, &log(&of.job)?) {
            Ok(()) => return Ok(of),
            Err(error) => why = error,
        }
    }
    Err(why)
}

/// The path of the project's own Actions API, whatever the clone's remote.
fn api(of: &str) -> String {
    format!("repos/lasrod/assurance-forge/actions/{of}")
}

/// A run of a workflow, as GitHub gives it.
#[derive(Clone, Debug, Deserialize)]
struct Started {
    id: u64,
    name: String,
    event: String,
    /// The branch or the tag it is of.
    head_branch: Option<String>,
    /// The workflow's file.
    path: String,
    status: String,
    conclusion: Option<String>,
    run_attempt: u64,
    html_url: String,
}

impl Started {
    /// Whether it says something of its commit: not a pull request's, whose
    /// files are not the commit's alone, nor one that records results, which
    /// may be what asks.
    fn counts(&self) -> bool {
        !self.event.starts_with("pull_request") && self.path.split('@').next() != Some(SIGNER)
    }

    /// Whether it is the release's build of `main` each night, which releases
    /// nothing: on a release's own commit it stands beside the tag's.
    fn is_a_dry_run(&self) -> bool {
        self.event == "schedule" && self.path.starts_with(".github/workflows/release.yml")
    }

    /// Whether a result for the page `page` may be read from it: a run of
    /// `main` or of the release's tag, whose workflow is then main's too. On
    /// another branch, whoever pushed it says what it does.
    fn is_of(&self, page: &str) -> bool {
        matches!(self.head_branch.as_deref(), Some(of) if of == "main" || of == page)
    }
}

/// The jobs of the project's runs at `commit`, with which of them
/// the page `page` may cite.
///
/// # Errors
///
/// When a run has not ended: GitHub does not list a job before those it
/// waits for have ended.
fn jobs(root: &Path, page: &str, commit: &str) -> Result<Vec<Found>, String> {
    let select = ".workflow_runs[] | {id, name, event, head_branch, path, status, conclusion, \
                  run_attempt, html_url} | tojson";
    let query = api(&format!("runs?head_sha={commit}&per_page=100"));
    let runs = gh(root, &["--paginate", "--jq", select, &query])?;
    let mut found = Vec::new();
    for run in runs.lines() {
        let run: Started = serde_json::from_str(run).map_err(|error| format!("gh: {error}"))?;
        if !run.counts() {
            continue;
        }
        if run.status != "completed" {
            return Err(format!("{} has not ended: {}", run.name, run.html_url));
        }
        let id = run.id;
        let mut before: Vec<Job> = Vec::new();
        for earlier in 1..run.run_attempt {
            before.extend(listed(root, &format!("runs/{id}/attempts/{earlier}/jobs"))?);
        }
        found.extend(of_run(
            &run,
            page,
            &before,
            listed(root, &format!("runs/{id}/jobs"))?,
        ));
    }
    if !found.iter().any(|it| it.cited) {
        return Err(format!(
            "GitHub has no run of {commit} on main but a pull request's or one started by hand"
        ));
    }
    Ok(found)
}

/// The `jobs` of `run`, with how often each had ended without a pass in
/// `before`, the jobs of its earlier attempts. A run that did not pass with no
/// job that did not stands as a job of its own.
fn of_run(run: &Started, page: &str, before: &[Job], jobs: Vec<Job>) -> Vec<Found> {
    const FINE: [&str; 3] = ["success", "skipped", "neutral"];
    let is_fine = |conclusion: &Option<String>| {
        conclusion
            .as_deref()
            .is_some_and(|conclusion| FINE.contains(&conclusion))
    };
    let found = |job: Job, failed_before| Found {
        workflow: run.name.clone(),
        cited: run.is_of(page)
            && matches!(run.event.as_str(), "push" | "release" | "schedule")
            && !run.is_a_dry_run(),
        by_hand: run.is_of(page) && run.event == "workflow_dispatch",
        job,
        failed_before,
    };
    let blamed = jobs.iter().any(|job| !is_fine(&job.conclusion));
    let mut all: Vec<Found> = jobs
        .into_iter()
        .map(|job| {
            // An attempt lists again the jobs it did not run again: one end
            // is counted once.
            let ends: std::collections::BTreeSet<&Option<String>> = before
                .iter()
                .filter(|it| it.name == job.name && it.id != job.id)
                .filter(|it| !is_fine(&it.conclusion) && it.completed_at != job.completed_at)
                .map(|it| &it.completed_at)
                .collect();
            let failed_before = ends.len();
            found(job, failed_before)
        })
        .collect();
    if !blamed && !is_fine(&run.conclusion) {
        let job = Job {
            id: run.id,
            name: "the run itself".to_owned(),
            conclusion: Some(
                run.conclusion
                    .clone()
                    .unwrap_or_else(|| "unknown".to_owned()),
            ),
            completed_at: None,
            html_url: run.html_url.clone(),
        };
        all.push(found(job, 0));
    }
    all
}

/// The jobs a path of the Actions API lists.
fn listed(root: &Path, path: &str) -> Result<Vec<Job>, String> {
    let query = api(&format!("{path}?per_page=100"));
    gh(root, &["--paginate", "--jq", ".jobs[] | tojson", &query])?
        .lines()
        .map(|job| serde_json::from_str(job).map_err(|error| format!("gh: {error}")))
        .collect()
}

/// The flag without which a newer `gh` refuses to give out a log that holds
/// the terminal's colour codes; an older one does not know it.
const COLOURED: &str = "--allow-escape-sequences";

/// What `gh api` answers. Nothing of it is shown on a terminal as it is.
fn gh(root: &Path, arguments: &[&str]) -> Result<String, String> {
    let ask = |more: &[&str]| {
        Command::new("gh")
            .current_dir(root)
            .arg("api")
            .args(more)
            .args(arguments)
            .output()
            .map_err(|error| format!("gh: {error}"))
    };
    let mut output = ask(&[])?;
    if !output.status.success() && String::from_utf8_lossy(&output.stderr).contains(COLOURED) {
        output = ask(&[COLOURED])?;
    }
    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).into_owned())
    } else {
        Err(format!(
            "gh: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::{Found, From, Job, Started, ended, named, of_run};

    fn job(name: &str, conclusion: &str, at: &str, id: u64) -> Job {
        Job {
            id,
            name: name.to_owned(),
            conclusion: Some(conclusion.to_owned()),
            completed_at: Some(at.to_owned()),
            html_url: String::new(),
        }
    }

    fn run(event: &str, conclusion: &str) -> Started {
        Started {
            id: 1,
            name: "CI".to_owned(),
            event: event.to_owned(),
            head_branch: Some("main".to_owned()),
            path: ".github/workflows/ci.yml".to_owned(),
            status: "completed".to_owned(),
            conclusion: Some(conclusion.to_owned()),
            run_attempt: 3,
            html_url: String::new(),
        }
    }

    #[test]
    fn a_run_that_failed_with_no_job_to_blame_is_told_of() {
        let failed = |found: Vec<Found>| ended(&found).expect("all ended").failed;
        let run = run("push", "startup_failure");
        assert_eq!(
            failed(of_run(&run, "main", &[], Vec::new())),
            ["CI: the run itself"]
        );
        let jobs = vec![job("a", "failure", "1", 2), job("b", "success", "1", 3)];
        assert_eq!(failed(of_run(&run, "main", &[], jobs)), ["CI: a"]);
    }

    #[test]
    fn a_job_that_passed_only_when_run_again_is_told_of_and_each_end_counted_once() {
        // The second attempt lists b's first end again, under another id.
        let before = [
            job("a", "failure", "1", 2),
            job("b", "failure", "2", 3),
            job("b", "failure", "2", 5),
        ];
        let now = vec![
            job("a", "success", "3", 4),
            job("b", "success", "4", 6),
            job("c", "success", "1", 7),
        ];
        let found = of_run(&run("push", "success"), "main", &before, now);
        let counts: Vec<usize> = found.iter().map(|it| it.failed_before).collect();
        assert_eq!(counts, [1, 1, 0]);
        assert_eq!(ended(&found).expect("all ended").again, ["CI: a", "CI: b"]);
    }

    #[test]
    fn a_run_started_by_hand_is_counted_and_not_cited() {
        let jobs = || vec![job("a", "failure", "1", 2)];
        let by_hand = of_run(&run("workflow_dispatch", "failure"), "main", &[], jobs());
        assert!(!by_hand[0].cited);
        assert_eq!(ended(&by_hand).expect("all ended").failed, ["CI: a"]);
        assert!(of_run(&run("push", "failure"), "main", &[], jobs())[0].cited);
    }

    #[test]
    fn a_releases_result_is_read_from_its_tag_and_not_from_the_nights_dry_run() {
        let release = |event: &str, of: &str, id| {
            let run = Started {
                name: "Release".to_owned(),
                head_branch: Some(of.to_owned()),
                path: ".github/workflows/release.yml".to_owned(),
                ..run(event, "success")
            };
            let jobs = vec![job("Package (windows)", "success", "1", id)];
            of_run(&run, "1.0.0", &[], jobs)
        };
        let from = From {
            workflow: "Release".to_owned(),
            job: "Package (windows)".to_owned(),
            on: "Windows".to_owned(),
            says: vec!["it holds".to_owned()],
            by_hand: false,
        };
        let mut all = release("schedule", "main", 1);
        all.extend(release("push", "1.0.0", 2));
        let found = named(&all, &from).expect("the tag's run");
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].job.id, 2);
    }

    #[test]
    fn a_check_by_hand_is_read_from_the_one_run_started_by_hand() {
        let from = |by_hand| From {
            workflow: "CI".to_owned(),
            job: "a".to_owned(),
            on: "Windows".to_owned(),
            says: vec!["it holds".to_owned()],
            by_hand,
        };
        let of = |event, conclusion, id| {
            of_run(
                &run(event, conclusion),
                "main",
                &[],
                vec![job("a", conclusion, "1", id)],
            )
        };
        let mut all = of("push", "skipped", 1);
        all.extend(of("workflow_dispatch", "success", 2));
        let found = named(&all, &from(true)).expect("the run by hand");
        assert_eq!(found[0].job.id, 2);
        assert!(named(&all, &from(false)).is_err());
        // One that ran by itself too, whatever came out, is not read by hand.
        let mut both = all.clone();
        both.extend(of("push", "failure", 4));
        assert!(named(&both, &from(true)).is_err());
        // Two runs by hand: neither is taken.
        all.extend(of("workflow_dispatch", "failure", 3));
        assert!(named(&all, &from(true)).is_err());
    }

    #[test]
    fn systems_are_listed_as_a_sentence_lists_them() {
        for (names, words) in [
            (&["Linux"][..], "Linux"),
            (&["Linux", "Windows"], "Linux and Windows"),
            (&["Linux", "Windows", "macOS"], "Linux, Windows and macOS"),
        ] {
            assert_eq!(super::in_words(names), words);
        }
    }

    #[test]
    fn a_run_of_another_branch_or_of_the_recording_itself_does_not_count() {
        let run = |event: &str, of: &str, path: &str| Started {
            id: 1,
            name: "CI".to_owned(),
            event: event.to_owned(),
            head_branch: Some(of.to_owned()),
            path: path.to_owned(),
            status: "completed".to_owned(),
            conclusion: Some("success".to_owned()),
            run_attempt: 1,
            html_url: String::new(),
        };
        let ci = ".github/workflows/ci.yml";
        assert!(run("push", "main", ci).is_of("main"));
        assert!(run("push", "0.7.0", ci).is_of("0.7.0"));
        assert!(run("push", "main", ci).is_of("0.7.0"));
        assert!(!run("push", "0.7.0", ci).is_of("main"));
        let passed = || vec![job("Rust", "success", "2026-12-25", 1)];
        for event in ["push", "workflow_dispatch"] {
            let forged = of_run(&run(event, "forged", ci), "main", &[], passed());
            assert!(!forged[0].cited && !forged[0].by_hand, "{event}");
            // It is counted among the commit's checks all the same.
            assert!(run(event, "forged", ci).counts());
        }
        assert!(of_run(&run("push", "main", ci), "main", &[], passed())[0].cited);
        assert!(!run("pull_request", "main", ci).counts());
        assert!(!run("workflow_dispatch", "main", super::SIGNER).counts());
    }
}
