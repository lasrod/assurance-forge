//! `cargo xtask assurance [<commit>] [--since <commit>] [--checks]` says
//! which of the pilot's evidence a commit asks to be looked at again (#1503).
//!
//! [`BASELINE`] names a release, a few pieces of evidence of the security
//! case, and what each covers: a file or a folder at its git object, or a
//! crate at the version `Cargo.lock` locks. This writes a change file (WC5 of
//! `docs/roadmap/change-impact.md`) with the same at the commit, and asks
//! `af-changes`, as the application does, what it affects. It decides
//! nothing and changes no baseline: a person does, and moves it by a pull
//! request.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;
use std::process::Command;

use af_changes::{ChangeFile, Compared, Impact, ReportImpact, State};
use af_gsn::view::{NodeKind, View, view};
use af_registers::evidence::evidence;
use sacm::model::Document;
use sacm::xmi::{self, Mode, ReadOptions};
use serde::Deserialize;

/// The baseline's path from the repository's root.
pub const BASELINE: &str = "docs/assurance/baseline.json";
/// The security case's.
pub const CASE: &str = "docs/assurance/security-1-0.sacm";
/// Where on GitHub the case's evidence is, by commit and `path#name`
/// (`crates/af-api/examples/common/cited.rs`).
const LINKS: &str = include_str!("../../../docs/assurance/links.json");
/// Where the change file is written, for the application to open.
pub const CHANGES: &str = "target/assurance/changes.json";
/// What begins the key of a crate `Cargo.lock` locks; any other is a path.
const LOCKED: &str = "crate ";

/// The release the evidence was accepted at.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Baseline {
    pub release: String,
    pub commit: String,
    pub date: String,
    pub inputs: Vec<Input>,
    pub evidence: Vec<Evidence>,
}

/// Something evidence covers, at the version it has at the release.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub key: String,
    pub version: String,
}

/// A Solution of the case, by its location.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Evidence {
    pub location: String,
    /// The CI job that runs it.
    pub check: String,
    pub covers: Vec<String>,
}

/// How a CI job ended at the commit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Check {
    Passed,
    Failed,
    /// It has not ended.
    Running,
    /// CI left it out, or never had it, for this commit.
    NotRun,
}

/// The inputs at a commit, by key; one that is not there has no version.
pub type Versions = BTreeMap<String, Option<String>>;

/// Reads the baseline.
///
/// # Errors
///
/// What in it is wrong: it cannot be read, or names an input twice, not at
/// all, or without use.
pub fn read(text: &str) -> Result<Baseline, String> {
    let baseline: Baseline =
        serde_json::from_str(text).map_err(|error| format!("{BASELINE}: {error}"))?;
    // A branch or a tag can move, and the release accepted with it.
    let hex = |byte: u8| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte);
    if baseline.commit.len() != 40 || !baseline.commit.bytes().all(hex) {
        return Err(format!(
            "{BASELINE}: {} is not a commit's full id",
            baseline.commit
        ));
    }
    for (at, input) in baseline.inputs.iter().enumerate() {
        if baseline.inputs[..at].iter().any(|it| it.key == input.key) {
            return Err(format!("{BASELINE}: {} is there twice", input.key));
        }
        if !baseline
            .evidence
            .iter()
            .any(|evidence| evidence.covers.contains(&input.key))
        {
            return Err(format!("{BASELINE}: nothing covers {}", input.key));
        }
    }
    for (at, evidence) in baseline.evidence.iter().enumerate() {
        if baseline.evidence[..at]
            .iter()
            .any(|it| it.location == evidence.location)
        {
            return Err(format!("{BASELINE}: {} is there twice", evidence.location));
        }
        for (index, key) in evidence.covers.iter().enumerate() {
            if evidence.covers[..index].contains(key) {
                return Err(format!(
                    "{BASELINE}: {} covers {key} twice",
                    evidence.location
                ));
            }
            if !baseline.inputs.iter().any(|input| input.key == *key) {
                return Err(format!(
                    "{BASELINE}: {} covers {key}, which is no input",
                    evidence.location
                ));
            }
        }
    }
    Ok(baseline)
}

/// What `git` says, or why it did not.
fn git(root: &Path, arguments: &[&str]) -> Result<String, String> {
    let output = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(arguments)
        .output()
        .map_err(|error| format!("git: {error}"))?;
    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).trim().to_owned())
    } else {
        Err(format!(
            "git {}: {}",
            arguments.join(" "),
            String::from_utf8_lossy(&output.stderr).trim()
        ))
    }
}

/// The full id of the commit `name` says.
///
/// # Errors
///
/// When the repository has no such commit.
pub fn commit(root: &Path, name: &str) -> Result<String, String> {
    git(
        root,
        &[
            "rev-parse",
            "--verify",
            "--end-of-options",
            &format!("{name}^{{commit}}"),
        ],
    )
}

/// The version of the crate `name` in `lock`; more than one, all of them.
fn locked(lock: &str, name: &str) -> Result<Option<String>, String> {
    #[derive(Deserialize)]
    struct Lock {
        package: Vec<Package>,
    }
    #[derive(Deserialize)]
    struct Package {
        name: String,
        version: String,
    }
    let lock: Lock = toml::from_str(lock).map_err(|error| format!("Cargo.lock: {error}"))?;
    let versions: Vec<String> = lock
        .package
        .into_iter()
        .filter(|package| package.name == name)
        .map(|package| package.version)
        .collect();
    Ok((!versions.is_empty()).then(|| versions.join(", ")))
}

/// What the baseline's inputs are at `commit`, a full id.
///
/// # Errors
///
/// When git cannot say.
pub fn versions(root: &Path, baseline: &Baseline, commit: &str) -> Result<Versions, String> {
    let mut found = Versions::new();
    for input in &baseline.inputs {
        let version = if let Some(name) = input.key.strip_prefix(LOCKED) {
            locked(
                &git(root, &["show", &format!("{commit}:Cargo.lock")])?,
                name,
            )?
        } else {
            // `<mode> <type> <object>\t<path>`, or nothing for no such path.
            git(
                root,
                &["ls-tree", "--full-tree", commit, "--", input.key.as_str()],
            )?
            .split_whitespace()
            .nth(2)
            .map(str::to_owned)
        };
        found.insert(input.key.clone(), version);
    }
    Ok(found)
}

/// Where the versions the baseline records are not those of its commit.
#[must_use]
pub fn unlike(baseline: &Baseline, there: &Versions) -> Vec<String> {
    baseline
        .inputs
        .iter()
        .filter(|input| there.get(&input.key).and_then(Option::as_deref) != Some(&input.version))
        .map(|input| {
            format!(
                "{BASELINE}: {} is {} at release {}, not {}",
                input.key,
                there
                    .get(&input.key)
                    .and_then(Option::as_deref)
                    .unwrap_or("not there"),
                baseline.release,
                input.version
            )
        })
        .collect()
}

/// The change file: each input as it is `now`, named `name`. What is not
/// there is left out, so it is not known. With `before`, an input that is
/// another there says so.
#[must_use]
pub fn changes(name: &str, now: &Versions, before: Option<&Versions>) -> serde_json::Value {
    let inputs: Vec<serde_json::Value> = now
        .iter()
        .filter_map(|(key, version)| {
            let version = version.as_ref()?;
            let mut input = serde_json::json!({ "key": key, "version": version });
            if before.is_some_and(|before| before.get(key) != now.get(key)) {
                input["note"] = "changed by this change".into();
            }
            Some(input)
        })
        .collect();
    serde_json::json!({
        "format": af_changes::file::FORMAT,
        "version": af_changes::file::VERSION,
        "name": name,
        "inputs": inputs,
    })
}

/// How each CI job ended at `commit`, by its name, as GitHub says with `gh`.
///
/// # Errors
///
/// When `gh` cannot say.
pub fn checks(root: &Path, commit: &str) -> Result<BTreeMap<String, Check>, String> {
    let output = Command::new("gh")
        .current_dir(root)
        .args([
            "api",
            "--paginate",
            "--jq",
            ".check_runs[] | [.name, .conclusion // \"\"] | @json",
            &format!("repos/{{owner}}/{{repo}}/commits/{commit}/check-runs?per_page=100"),
        ])
        .output()
        .map_err(|error| format!("gh: {error}"))?;
    if !output.status.success() {
        return Err(format!(
            "gh: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    let mut found = BTreeMap::new();
    for line in String::from_utf8_lossy(&output.stdout).lines() {
        let (name, conclusion): (String, String) =
            serde_json::from_str(line).map_err(|error| format!("gh: {error}"))?;
        let check = ended(&conclusion);
        // Two jobs of one name: what is wrong with either is said.
        found
            .entry(name)
            .and_modify(|held| *held = worse(*held, check))
            .or_insert(check);
    }
    Ok(found)
}

/// How a job with GitHub's `conclusion` ended; one it has none for runs.
fn ended(conclusion: &str) -> Check {
    match conclusion {
        "success" => Check::Passed,
        "" => Check::Running,
        "skipped" | "neutral" => Check::NotRun,
        _ => Check::Failed,
    }
}

fn worse(one: Check, other: Check) -> Check {
    let rank = |check| match check {
        Check::Passed => 0,
        Check::NotRun => 1,
        Check::Running => 2,
        Check::Failed => 3,
    };
    if rank(one) >= rank(other) { one } else { other }
}

/// What is known of the CI jobs.
#[derive(Clone, Debug)]
pub enum Checks {
    /// Nobody asked.
    NotAsked,
    /// GitHub did not say, and why.
    NotKnown(String),
    Known(BTreeMap<String, Check>),
}

/// What `changes` affects in the case `xmi`, as Markdown for a pull
/// request's summary or a release's report.
///
/// # Errors
///
/// When the case or the change file is refused, or the case does not have
/// the baseline's evidence.
pub fn report(
    baseline: &Baseline,
    xmi: &str,
    changes: &[u8],
    checks: &Checks,
) -> Result<String, String> {
    let output = xmi::read(
        xmi.as_bytes(),
        &ReadOptions::default().with_mode(Mode::Strict),
    )
    .map_err(|error| format!("{CASE}: {error:?}"))?;
    let document = output.into_document();
    let view = view(&document, "en");
    let file = af_changes::read(changes).map_err(|error| format!("the change file: {error}"))?;
    let impact = af_changes::impact(&document, &view, &file);
    let located = located(&document, &view)?;
    for evidence in &baseline.evidence {
        let mut matches = impact.reports.iter().filter(|report| {
            (report.evidence.iter()).any(|id| located.get(id) == Some(&evidence.location))
        });
        let Some(report) = matches.next() else {
            return Err(format!(
                "{CASE}: no evidence at {}, which the baseline names",
                evidence.location
            ));
        };
        if matches.next().is_some() {
            return Err(format!(
                "{CASE}: several reports at {}, which {BASELINE} names once",
                evidence.location
            ));
        }
        // The report is shown once, with the job of the first that names it.
        if let Some(other) = named(baseline, report, &located)
            && other.location != evidence.location
        {
            return Err(format!(
                "{CASE}: one report at {} and {}, which {BASELINE} names apart",
                other.location, evidence.location
            ));
        }
        check_scope(baseline, evidence, report)?;
    }
    Ok(markdown(baseline, &file, &impact, &view, &located, checks))
}

/// The pilot generates each report from the accepted baseline. A stale
/// case could leave out a newly listed input and say "not affected" even
/// when that input changed. Check what the report examined, independently
/// of whether the candidate commit still has each input.
fn check_scope(
    baseline: &Baseline,
    evidence: &Evidence,
    report: &ReportImpact,
) -> Result<(), String> {
    let mismatch = |what: &str| {
        format!(
            "{CASE}: {} differs from {BASELINE} for {what}. Check the baseline and regenerate the case.",
            evidence.location
        )
    };
    if report.version.as_deref() != Some(&baseline.commit) {
        return Err(mismatch("the release commit"));
    }
    let covered = || report.inputs.iter().filter(|input| !input.itself);
    for key in &evidence.covers {
        let accepted = baseline
            .inputs
            .iter()
            .find(|it| it.key == *key)
            .ok_or_else(|| mismatch(key))?;
        let Some(input) = covered().find(|it| it.key.as_ref() == Some(key)) else {
            return Err(mismatch(key));
        };
        if input.unversioned || input.examined.as_slice() != std::slice::from_ref(&accepted.version)
        {
            return Err(mismatch(key));
        }
    }
    if report.unread || covered().count() != evidence.covers.len() {
        return Err(mismatch("the set of inputs"));
    }
    Ok(())
}

/// Where each Solution is, by its SACM id: as `path#name`, as the baseline
/// says it, where the case gives its address.
fn located(document: &Document, view: &View) -> Result<BTreeMap<String, String>, String> {
    #[derive(Deserialize)]
    struct Links {
        commits: BTreeMap<String, BTreeMap<String, String>>,
        results: Results,
    }
    #[derive(Deserialize)]
    struct Results {
        commit: String,
        at: BTreeMap<String, String>,
    }
    let links: Links = serde_json::from_str(LINKS)
        .map_err(|error| format!("docs/assurance/links.json: {error}"))?;
    let mut names = BTreeMap::new();
    for (commit, parts) in &links.commits {
        for (location, part) in parts {
            let path = location.split('#').next().unwrap_or_default();
            names.insert(
                format!("https://github.com/lasrod/assurance-forge/blob/{commit}/{path}#{part}"),
                location,
            );
        }
    }
    // A check the case cites by its result.
    for (location, at) in &links.results.at {
        let commit = &links.results.commit;
        names.insert(
            format!("https://github.com/lasrod/assurance-forge/blob/{commit}/{at}"),
            location,
        );
    }
    Ok(evidence(document, view, "en")
        .into_iter()
        .filter_map(|row| {
            let address = row.locations.into_iter().next()?.text;
            let name = names.get(&address).map(|name| (*name).clone());
            Some((row.id, name.unwrap_or(address)))
        })
        .collect())
}

fn markdown(
    baseline: &Baseline,
    file: &ChangeFile,
    impact: &Impact,
    view: &View,
    located: &BTreeMap<String, String>,
    checks: &Checks,
) -> String {
    // A case pinned to a release has a report for every piece of evidence;
    // those the baseline does not name say nothing of what they cover.
    let followed: Vec<&ReportImpact> = impact
        .reports
        .iter()
        .filter(|report| named(baseline, report, located).is_some())
        .collect();
    let others = impact.no_report.len()
        + impact
            .reports
            .iter()
            .filter(|report| named(baseline, report, located).is_none())
            .map(|report| report.evidence.len())
            .sum::<usize>();
    let count = |state| {
        followed
            .iter()
            .filter(|report| report.state == state)
            .count()
    };
    let mut out = String::new();
    let _ = writeln!(
        out,
        "## Evidence to look at again: {}\n\n\
         Compared with release {} (`{}`), of the {} pieces of evidence followed: \
         **{} to look at again**, {} not affected, {} not known.\n",
        file.name,
        baseline.release,
        short(&baseline.commit),
        followed.len(),
        count(State::LookAgain),
        count(State::NotAffected),
        count(State::NotKnown),
    );
    out.push_str(
        "| Evidence | Answer | Why | Goals that rest on it | CI job |\n|---|---|---|---|---|\n",
    );
    for report in followed {
        let _ = writeln!(
            out,
            "| {} | {} | {} | {} | {} |",
            shown(report, view, located),
            match report.state {
                State::LookAgain => "**Look at again**",
                State::NotAffected => "Not affected",
                State::NotKnown => "Not known",
            },
            why(report),
            goals(report, view),
            job(baseline, report, located, checks),
        );
    }
    let _ = writeln!(
        out,
        "\nNothing says what the case's other {} pieces of evidence cover: whether \
         this affects them is not known.",
        others
    );
    if !impact.elsewhere.is_empty() {
        let _ = writeln!(
            out,
            "{} nodes rest on another file, of which nothing is known.",
            impact.elsewhere.len()
        );
    }
    if let Checks::NotKnown(reason) = checks {
        let _ = writeln!(out, "How the CI jobs ended is not known: {reason}.");
    }
    out.push_str(
        "\nA passed job does not make evidence valid. A person decides whether each \
         still holds or is needed anew; nothing here moves the baseline.\n",
    );
    out
}

/// The Solutions citing `report`, with their location.
fn shown(report: &ReportImpact, view: &View, located: &BTreeMap<String, String>) -> String {
    report
        .evidence
        .iter()
        .map(|id| {
            format!(
                "{} `{}`",
                identifier(view, id),
                located.get(id).map_or("no location", String::as_str)
            )
        })
        .collect::<Vec<_>>()
        .join("<br>")
}

fn why(report: &ReportImpact) -> String {
    let of = |compared| {
        report
            .inputs
            .iter()
            .filter(move |input| input.compared == compared)
    };
    let mut said: Vec<String> = of(Compared::Changed)
        .map(|input| {
            format!(
                "`{}`: {} → {}{}",
                input.key.as_deref().unwrap_or_default(),
                input
                    .examined
                    .iter()
                    .map(|version| short(version))
                    .collect::<Vec<_>>()
                    .join(", "),
                input.now.as_deref().map_or("not known", short),
                input
                    .note
                    .as_deref()
                    .map(|note| format!(" ({note})"))
                    .unwrap_or_default()
            )
        })
        .collect();
    said.extend(of(Compared::NotKnown).map(|input| {
        format!(
            "`{}`: not there, or not named",
            input.key.as_deref().unwrap_or("something without a key")
        )
    }));
    if said.is_empty() {
        said.push(if report.inputs.is_empty() {
            "Nothing says what it covers".to_owned()
        } else {
            "All it covers is as at the release".to_owned()
        });
    }
    said.join("<br>")
}

fn goals(report: &ReportImpact, view: &View) -> String {
    view.nodes
        .iter()
        .filter(|node| {
            // An away goal is the Goal it cites, which is listed itself.
            node.kind == NodeKind::Goal && node.away.is_none() && report.rests.contains(&node.id)
        })
        .map(|node| node.identifier.as_str())
        .collect::<Vec<_>>()
        .join(", ")
}

/// The baseline's evidence that `report` is.
fn named<'a>(
    baseline: &'a Baseline,
    report: &ReportImpact,
    located: &BTreeMap<String, String>,
) -> Option<&'a Evidence> {
    baseline.evidence.iter().find(|evidence| {
        report
            .evidence
            .iter()
            .any(|id| located.get(id) == Some(&evidence.location))
    })
}

fn job(
    baseline: &Baseline,
    report: &ReportImpact,
    located: &BTreeMap<String, String>,
    checks: &Checks,
) -> String {
    let Some(evidence) = named(baseline, report, located) else {
        return "Not known".to_owned();
    };
    let ended = match checks {
        Checks::NotAsked => "not asked",
        Checks::NotKnown(_) => "not known",
        Checks::Known(found) => match found.get(&evidence.check) {
            Some(Check::Passed) => "passed",
            Some(Check::Failed) => "**failed**",
            Some(Check::Running) => "not finished",
            Some(Check::NotRun) | None => "**not run** at this commit",
        },
    };
    format!("{}: {ended}", evidence.check)
}

fn identifier<'a>(view: &'a View, id: &str) -> &'a str {
    view.nodes
        .iter()
        .find(|node| node.id == id)
        .map_or("?", |node| node.identifier.as_str())
}

/// A git object's id cut to twelve, as git shows it; anything else whole.
fn short(version: &str) -> &str {
    if version.len() == 40 && version.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        &version[..12]
    } else {
        version
    }
}
