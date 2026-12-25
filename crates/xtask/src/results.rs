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
//! recorded within that time; the page and the record stay. What a page
//! holds, and why, is in `docs/testing/test-results.md`.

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
    /// What counts as a pass.
    pub expected: String,
    pub limits: String,
    /// The page that alone can have it, `release` or `weekly`: what CI does
    /// for a release, or each week. Without it, main and every release have
    /// it.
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
}

impl Check {
    /// Whether the page `name` has this check.
    #[must_use]
    pub fn is_on(&self, name: &str) -> bool {
        match name {
            "main" => self.only.is_none(),
            "weekly" => self.only == Some(Only::Weekly),
            _ => self.only != Some(Only::Weekly),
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
    /// The names of those that did not pass.
    pub failed: Vec<String>,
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
        // A browser test that failed, and passed when tried again, says so in
        // its line: that is no pass.
        let said = |line: &str| like(line, wanted) && !line.contains("(retry #");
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

/// The page `name`: each result it has, in the order of `checks`.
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
    let version = version(name);
    let failed = if page.jobs.failed.is_empty() {
        "none failed".to_owned()
    } else {
        format!(
            "{} failed ({})",
            page.jobs.failed.len(),
            page.jobs.failed.join(", ")
        )
    };
    let mut out = format!(
        "# Test results: {version}\n\n\
         <!-- Made by `cargo xtask results` from docs/assurance/checks.toml and \
         docs/assurance/results.json. Do not edit. -->\n\n\
         What was checked of Assurance Forge, and what came out, for a reader of its \
         security case.\n\n\
         | | |\n|---|---|\n\
         | What was tested | Assurance Forge, {version}, at commit [{short}]({REPOSITORY}/commit/{commit}) |\n\
         | Report | {name}-{short}, made on {} |\n\
         | Results in this report | {}, all passed |\n\
         | All the automatic checks of this commit | {} passed, {failed}, {} not needed and skipped |\n\
         | Who did the testing | The project itself, automatically, on GitHub's computers. No independent tester took part |\n\n\
         The results are of this commit alone, and say nothing of a later version. A result is \
         copied here only when GitHub says that the check ran and passed. The report holds the \
         results the security case cites, not every check there is.\n",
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
                "\n**Run again.** Its job failed {times} on this commit before it passed.\n"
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
/// whose evidence is in `only`, and records them on the page `name`: `main`,
/// `weekly`, or a release, by its tag, whose commit it then must be. Named
/// checks join those the page has at the same commit.
///
/// # Errors
///
/// Every check without a pass, and why; then nothing is recorded.
pub fn look_up(root: &Path, name: &str, commit: &str, only: &[&str]) -> Result<(), String> {
    if !matches!(name, "main" | "weekly") {
        let safe = |c: char| c.is_ascii_alphanumeric() || matches!(c, '.' | '-');
        if !name.starts_with(|c: char| c.is_ascii_digit()) || !name.chars().all(safe) {
            return Err(format!("{name} is no page: main, weekly or a release"));
        }
        let tagged = crate::assurance::commit(root, &format!("refs/tags/{name}"))?;
        if tagged != commit {
            return Err(format!("release {name} is {tagged}, not {commit}"));
        }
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
    if let Some(check) = checks
        .iter()
        .find(|check| only.contains(&check.evidence.as_str()) && !check.is_on(name))
    {
        return Err(format!("{} is not for the page {name}", check.evidence));
    }
    let path = root.join(RECORD);
    let mut held = match std::fs::read_to_string(&path) {
        Ok(text) => record(&text)?,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Record::default(),
        Err(error) => return Err(format!("{RECORD}: {error}")),
    };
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
    let jobs = jobs(root, commit)?;
    let mut logs: BTreeMap<u64, String> = BTreeMap::new();
    let mut wrong = Vec::new();
    for check in &checks {
        if !check.is_on(name) || !only.is_empty() && !only.contains(&check.evidence.as_str()) {
            continue;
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
                shown(&named, from, |job| {
                    if let Some(log) = logs.get(&job.id) {
                        return Ok(log.clone());
                    }
                    let log = gh(root, &[&api(&format!("jobs/{}/logs", job.id))])?;
                    logs.insert(job.id, log.clone());
                    Ok(log)
                })
            });
            match result {
                Ok(of) => {
                    let ended = of.job.completed_at.as_deref().unwrap_or_default();
                    let date = ended.split('T').next().unwrap_or_default();
                    found.date = found.date.max(date.to_owned());
                    found.runs.push(Run {
                        job: of.job.name.clone(),
                        on: from.on.clone(),
                        url: of.job.html_url.clone(),
                        failed_before: of.failed_before,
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
    held.pages.insert(
        name.to_owned(),
        Page {
            commit: commit.to_owned(),
            made: gh(root, &["--jq", "now | todate | .[:10]", "rate_limit"])?
                .trim()
                .to_owned(),
            jobs: ended(&jobs)?,
            passed,
        },
    );
    let text = serde_json::to_string_pretty(&held).map_err(|error| error.to_string())?;
    std::fs::write(&path, text + "\n").map_err(|error| format!("{RECORD}: {error}"))
}

/// A job of a run at the commit.
#[derive(Clone, Debug)]
struct Found {
    workflow: String,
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
    for Found { workflow, job, .. } in jobs {
        match job.conclusion.as_deref() {
            Some("success") => all.passed += 1,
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
    let all: Vec<&Found> = jobs
        .iter()
        .filter(|it| it.workflow == from.workflow && like(&it.job.name, &from.job))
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

/// The jobs of the project's runs at `commit`, but those of a pull request,
/// whose files are not the commit's alone.
fn jobs(root: &Path, commit: &str) -> Result<Vec<Found>, String> {
    let select = ".workflow_runs[] | select(.event | IN(\"push\", \"release\", \"schedule\")) \
                  | [.id, .name, .run_attempt] | @json";
    let query = api(&format!("runs?head_sha={commit}&per_page=100"));
    let runs = gh(root, &["--jq", select, &query])?;
    let mut found = Vec::new();
    for run in runs.lines() {
        let (id, workflow, attempt): (u64, String, u64) =
            serde_json::from_str(run).map_err(|error| format!("gh: {error}"))?;
        let mut before: Vec<Job> = Vec::new();
        for earlier in 1..attempt {
            before.extend(listed(root, &format!("runs/{id}/attempts/{earlier}/jobs"))?);
        }
        for job in listed(root, &format!("runs/{id}/jobs"))? {
            let failed_before = before
                .iter()
                .filter(|it| it.name == job.name && it.id != job.id)
                .filter(|it| !matches!(it.conclusion.as_deref(), Some("success" | "skipped")))
                .count();
            found.push(Found {
                workflow: workflow.clone(),
                job,
                failed_before,
            });
        }
    }
    if found.is_empty() {
        return Err(format!(
            "GitHub has no run of {commit} but a pull request's"
        ));
    }
    Ok(found)
}

/// The jobs a path of the Actions API lists.
fn listed(root: &Path, path: &str) -> Result<Vec<Job>, String> {
    let query = api(&format!("{path}?per_page=100"));
    gh(root, &["--paginate", "--jq", ".jobs[] | tojson", &query])?
        .lines()
        .map(|job| serde_json::from_str(job).map_err(|error| format!("gh: {error}")))
        .collect()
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

#[cfg(test)]
mod tests {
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
}
