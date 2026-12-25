//! `cargo xtask results` writes the pages of test results the security case
//! cites, `docs/assurance/results/<page>.md`, and `cargo xtask results record
//! <page> <commit> [<evidence>…]` first looks the results up in GitHub's CI
//! runs of a commit of main.
//!
//! A reader of the case opens a result in plain words, not the code of a test
//! (decided on 25 December 2026, SD17 of `docs/roadmap/security-1-0.md`).
//! [`CHECKS`], written by hand, says what each check looks at; [`RECORD`],
//! written by `record` alone, holds what CI said. A check that failed, did
//! not run, or did not print what shows that it ran is refused, so no page
//! says that it passed. GitHub keeps a run's log for 90 days, so a page is
//! recorded within that time; the page and the record stay.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;
use std::process::Command;

use serde::{Deserialize, Serialize};

/// What is checked, from the repository's root.
pub const CHECKS: &str = "docs/assurance/checks.toml";
/// What CI said, from the repository's root.
pub const RECORD: &str = "docs/assurance/results.json";
/// The folder of the pages.
pub const PAGES: &str = "docs/assurance/results";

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
    pub limits: String,
    pub from: Vec<From>,
}

/// A CI job a result is read from.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct From {
    pub workflow: String,
    pub job: String,
    /// The lines its log must have; one that ends with `*` begins so.
    pub says: Vec<String>,
}

/// What CI said, by page.
#[derive(Debug, Default, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Record {
    pub pages: BTreeMap<String, Page>,
}

/// The results at one commit.
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Page {
    pub commit: String,
    /// By the check's evidence.
    pub passed: BTreeMap<String, Passed>,
}

/// A check that passed.
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Passed {
    /// The day its last job ended, UTC.
    pub date: String,
    /// The pages of the jobs, in the order of the check's.
    pub jobs: Vec<String>,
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
                    .all(|line| !line.trim_end_matches('*').trim().is_empty())
        };
        if check.from.is_empty() || !check.from.iter().all(shown) {
            return Err(format!(
                "{CHECKS}: {} does not say what shows that it ran",
                check.evidence
            ));
        }
    }
    Ok(file.check)
}

/// Reads the record.
///
/// # Errors
///
/// When it cannot be read.
pub fn record(text: &str) -> Result<Record, String> {
    serde_json::from_str(text).map_err(|error| format!("{RECORD}: {error}"))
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
        let said = |line: &str| match wanted.strip_suffix('*') {
            Some(start) => line.starts_with(start),
            None => line == wanted,
        };
        if !log.lines().map(printed).any(said) {
            return Err(format!("the job {} did not print: {wanted}", job.name));
        }
    }
    Ok(())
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

/// The page `name`: each check it has a result of, in the order of `checks`.
///
/// # Errors
///
/// When it has a result of a check that is not there.
pub fn page(name: &str, page: &Page, checks: &[Check]) -> Result<String, String> {
    for evidence in page.passed.keys() {
        if !checks.iter().any(|check| check.evidence == *evidence) {
            return Err(format!(
                "{RECORD}: {name} has {evidence}, no check of {CHECKS}"
            ));
        }
    }
    let commit = &page.commit;
    let short = commit.get(..8).unwrap_or(commit);
    let version = if name == "main" {
        "the development version".to_owned()
    } else {
        format!("release {name}")
    };
    let mut out = format!(
        "# Test results: {version}\n\n\
         <!-- Made by `cargo xtask results` from docs/assurance/checks.toml and \
         docs/assurance/results.json. Do not edit. -->\n\n\
         What was checked of Assurance Forge, and what came out, for a reader of its \
         security case. All of it is of {version} at commit \
         [{short}]({REPOSITORY}/commit/{commit}).\n\n\
         The checks run automatically on GitHub. A result is copied here only when \
         GitHub says that the check ran and passed.\n"
    );
    for check in checks {
        let Some(passed) = page.passed.get(&check.evidence) else {
            continue;
        };
        let path = check.evidence.split('#').next().unwrap_or_default();
        let runs: Vec<String> = check
            .from
            .iter()
            .zip(&passed.jobs)
            .map(|(from, url)| format!("[{}]({url})", from.job))
            .collect();
        // Writing to a String does not fail.
        let _ = write!(
            out,
            "\n## {}\n\n\
             **Passed** on {}.\n\n\
             **What was checked.** {}\n\n\
             **What this does not show.** {}\n\n\
             **To look closer.** The run on GitHub: {}. What does the checking: \
             [{path}]({REPOSITORY}/blob/{commit}/{path}).\n",
            check.title,
            day(&passed.date),
            check.checked,
            check.limits,
            runs.join(", "),
        );
    }
    out.push_str("\nGitHub keeps the full log of a run for 90 days. This page stays.\n");
    Ok(out)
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
    let mut written = Vec::new();
    for (name, results) in &record(&read(RECORD)?)?.pages {
        let path = format!("{PAGES}/{name}.md");
        std::fs::write(root.join(&path), page(name, results, &checks)?)
            .map_err(|error| format!("{path}: {error}"))?;
        written.push(path);
    }
    Ok(written)
}

/// Looks up the result at `commit`, a full id, of each check, or of those
/// whose evidence is in `only`, and records them as the page `name`.
///
/// # Errors
///
/// Every check without a pass, and why; then nothing is recorded.
pub fn look_up(root: &Path, name: &str, commit: &str, only: &[&str]) -> Result<(), String> {
    let safe = |c: char| c.is_ascii_alphanumeric() || matches!(c, '.' | '-');
    if name.is_empty() || name.starts_with('.') || !name.chars().all(safe) {
        return Err(format!("{name} is no name of a page"));
    }
    let text =
        std::fs::read_to_string(root.join(CHECKS)).map_err(|error| format!("{CHECKS}: {error}"))?;
    let checks = checks(&text)?;
    if let Some(unknown) = only
        .iter()
        .find(|evidence| !checks.iter().any(|check| check.evidence == **evidence))
    {
        return Err(format!("{unknown} is no check of {CHECKS}"));
    }
    let jobs = jobs(root, commit)?;
    let mut logs: BTreeMap<u64, String> = BTreeMap::new();
    let mut passed = BTreeMap::new();
    let mut wrong = Vec::new();
    for check in &checks {
        if !only.is_empty() && !only.contains(&check.evidence.as_str()) {
            continue;
        }
        let mut found = Passed {
            date: String::new(),
            jobs: Vec::new(),
        };
        for from in &check.from {
            let result = job(&jobs, from).and_then(|job| {
                if job.conclusion.as_deref() == Some("success") && !logs.contains_key(&job.id) {
                    let path = format!("repos/{{owner}}/{{repo}}/actions/jobs/{}/logs", job.id);
                    logs.insert(job.id, gh(root, &[&path])?);
                }
                shows(from, job, logs.get(&job.id).map_or("", String::as_str))?;
                Ok(job)
            });
            match result {
                Ok(job) => {
                    let ended = job.completed_at.as_deref().unwrap_or_default();
                    let date = ended.split('T').next().unwrap_or_default();
                    found.date = found.date.max(date.to_owned());
                    found.jobs.push(job.html_url.clone());
                }
                Err(error) => wrong.push(format!("{}: {error}", check.evidence)),
            }
        }
        passed.insert(check.evidence.clone(), found);
    }
    if !wrong.is_empty() {
        return Err(format!("nothing is recorded:\n{}", wrong.join("\n")));
    }
    let path = root.join(RECORD);
    let mut held = match std::fs::read_to_string(&path) {
        Ok(text) => record(&text)?,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Record::default(),
        Err(error) => return Err(format!("{RECORD}: {error}")),
    };
    held.pages.insert(
        name.to_owned(),
        Page {
            commit: commit.to_owned(),
            passed,
        },
    );
    let text = serde_json::to_string_pretty(&held).map_err(|error| error.to_string())?;
    std::fs::write(&path, text + "\n").map_err(|error| format!("{RECORD}: {error}"))
}

/// The one job `from` names.
fn job<'a>(jobs: &'a [(String, Job)], from: &From) -> Result<&'a Job, String> {
    let mut named = jobs
        .iter()
        .filter(|(workflow, job)| *workflow == from.workflow && job.name == from.job)
        .map(|(_, job)| job);
    match (named.next(), named.next()) {
        (Some(job), None) => Ok(job),
        (None, _) => Err(format!("{} has no job {}", from.workflow, from.job)),
        _ => Err(format!("{} has several jobs {}", from.workflow, from.job)),
    }
}

/// The jobs of the runs a push of `commit` to main started, each with its
/// workflow's name.
fn jobs(root: &Path, commit: &str) -> Result<Vec<(String, Job)>, String> {
    let query = format!(
        "repos/{{owner}}/{{repo}}/actions/runs?head_sha={commit}&branch=main&event=push&per_page=100"
    );
    let runs = gh(
        root,
        &["--jq", ".workflow_runs[] | [.id, .name] | @json", &query],
    )?;
    let mut found = Vec::new();
    for run in runs.lines() {
        let (id, workflow): (u64, String) =
            serde_json::from_str(run).map_err(|error| format!("gh: {error}"))?;
        let query = format!("repos/{{owner}}/{{repo}}/actions/runs/{id}/jobs?per_page=100");
        let jobs = gh(root, &["--paginate", "--jq", ".jobs[] | tojson", &query])?;
        for job in jobs.lines() {
            let job = serde_json::from_str(job).map_err(|error| format!("gh: {error}"))?;
            found.push((workflow.clone(), job));
        }
    }
    if found.is_empty() {
        return Err(format!("GitHub has no run of a push of {commit} to main"));
    }
    Ok(found)
}

/// What `gh api` answers.
fn gh(root: &Path, arguments: &[&str]) -> Result<String, String> {
    let output = Command::new("gh")
        .current_dir(root)
        .arg("api")
        .args(arguments)
        .output()
        .map_err(|error| format!("gh: {error}"))?;
    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).into_owned())
    } else {
        Err(format!(
            "gh: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ))
    }
}
