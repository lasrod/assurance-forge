//! Where the evidence of the security case is, for the example that moves it
//! to another commit and for the case's test.
//!
//! The case gives each piece's address on GitHub at a fixed commit (SCCG
//! EV.8), so that a reader opens it from the case wherever the case is shown.
//! `docs/assurance/links.json` says what each address is of, as `path#name`,
//! a file from the repository's root and what is in it: by commit, the part
//! of the page each name is at there, a line or a heading's anchor. It is made
//! by `cargo run -p af-api --example evidence_links -- <commit>`, never by
//! hand.
//!
//! A check whose result is on a page of results (`cargo xtask results`) is
//! cited there, in plain words, and not in its code (SD17).

use std::collections::BTreeMap;
use std::path::Path;
use std::process::Command;

use serde::{Deserialize, Serialize};

/// The security case's path from the repository's root.
pub const CASE: &str = "docs/assurance/security-1-0.sacm";

/// The path of the addresses' file from the repository's root.
pub const LINKS: &str = "docs/assurance/links.json";

/// The repository's pages of its files.
const BLOB: &str = "https://github.com/lasrod/assurance-forge/blob";

/// Where the pages of results are.
#[allow(dead_code)] // The example alone looks for them.
pub const RESULTS: &str = "docs/assurance/results/";

/// `docs/assurance/links.json`.
#[derive(Default, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Links {
    /// The commit whose files the case cites, but for the evidence the
    /// baseline names, which it cites at the baseline's.
    pub commit: String,
    /// By commit, by `path#name`: the part of the page it is at.
    pub commits: BTreeMap<String, BTreeMap<String, String>>,
    /// The evidence cited by its result.
    pub results: Results,
}

/// Where the results are.
#[derive(Default, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Results {
    /// The commit whose pages of results the case cites: the pages are
    /// written after the commit the results are of.
    pub commit: String,
    /// By `path#name`: the page and the heading there.
    pub at: BTreeMap<String, String>,
}

impl Links {
    /// Each address looked up, with the `path#name` it is of.
    ///
    /// # Errors
    ///
    /// When two are at one address: which a Solution cites could not be told.
    pub fn addresses(&self) -> Result<BTreeMap<String, String>, String> {
        let files = self.commits.iter().flat_map(|(commit, parts)| {
            parts.iter().map(move |(location, part)| {
                let path = location.split('#').next().unwrap_or_default();
                (format!("{BLOB}/{commit}/{path}#{part}"), location.clone())
            })
        });
        let results = self.results.at.iter().map(|(location, at)| {
            let commit = &self.results.commit;
            (format!("{BLOB}/{commit}/{at}"), location.clone())
        });
        let mut all = BTreeMap::new();
        for (address, location) in files.chain(results) {
            if let Some(other) = all.insert(address, location.clone()) {
                return Err(format!("{other} and {location} are at one address"));
            }
        }
        Ok(all)
    }
}

/// The addresses of the repository's files that `case`, its XMI, holds as a
/// whole text.
pub fn given(case: &str) -> impl Iterator<Item = &str> {
    case.split('"').filter(|text| text.starts_with(BLOB))
}

/// `case` with each address it gives that `to` knows changed to what `to`
/// says, and every other character as it was.
pub fn moved<'a>(case: &'a str, to: impl Fn(&str) -> Option<&'a str>) -> String {
    let texts: Vec<&str> = case
        .split('"')
        .map(|text| to(text).unwrap_or(text))
        .collect();
    texts.join("\"")
}

/// What of `docs/assurance/baseline.json` says which evidence is held to its
/// release (#1503).
#[derive(Deserialize)]
pub struct Baseline {
    pub release: String,
    pub commit: String,
    #[allow(dead_code)] // The test alone reads it.
    pub date: String,
    pub evidence: Vec<BaselineEvidence>,
}

/// A Solution, by its location.
#[derive(Deserialize)]
pub struct BaselineEvidence {
    pub location: String,
}

/// `docs/assurance/baseline.json`, as built in.
///
/// # Errors
///
/// What in it cannot be read.
pub fn baseline() -> Result<Baseline, String> {
    serde_json::from_str(include_str!("../../../../docs/assurance/baseline.json"))
        .map_err(|error| format!("docs/assurance/baseline.json: {error}"))
}

/// `docs/assurance/links.json`, as built in.
///
/// # Errors
///
/// What in it cannot be read.
pub fn links() -> Result<Links, String> {
    serde_json::from_str(include_str!("../../../../docs/assurance/links.json"))
        .map_err(|error| format!("{LINKS}: {error}"))
}

/// Where each result is at `commit`, by the evidence it is of: on the page of
/// the baseline's release, where that has it, and nowhere else for evidence
/// the baseline holds to that release (`accepted`); else on that of main, or
/// on the page that has its newest result.
///
/// # Errors
///
/// When the pages or their record are not there or do not agree, or the
/// release's page is of another commit than the baseline's.
#[allow(dead_code)] // The example looks them up; the test reads what it wrote.
pub fn results_at(
    root: &Path,
    commit: &str,
    (release, released): (&str, &str),
    accepted: impl Fn(&str) -> bool,
) -> Result<BTreeMap<String, String>, String> {
    #[derive(Deserialize)]
    struct Page {
        commit: String,
        passed: BTreeMap<String, Passed>,
    }
    #[derive(Deserialize)]
    struct Passed {
        title: String,
        date: String,
    }
    let read = |path: &str| file_at(root, commit, path);
    let listed = git(root, &["ls-tree", "--name-only", commit, "--", RESULTS])?;
    let mut pages: BTreeMap<String, Page> = BTreeMap::new();
    for path in listed.lines() {
        let name = path
            .strip_prefix(RESULTS)
            .and_then(|file| file.strip_suffix(".json"))
            .filter(|name| !name.ends_with(".sigstore"));
        if let Some(name) = name {
            let page =
                serde_json::from_str(&read(path)?).map_err(|error| format!("{path}: {error}"))?;
            pages.insert(name.to_owned(), page);
        }
    }
    if let Some(page) = pages.get(release)
        && page.commit != released
    {
        return Err(format!(
            "the page of {release} is of {}, and the baseline of {released}",
            page.commit
        ));
    }
    // By evidence, the page to cite: the first by rank, then the newest.
    let mut chosen: BTreeMap<&str, ((u8, &str), &str, &str)> = BTreeMap::new();
    for (name, page) in &pages {
        for (evidence, passed) in &page.passed {
            let rank = match name.as_str() {
                name if name == release => 2,
                _ if accepted(evidence) => continue,
                "main" => 1,
                _ => 0,
            };
            let order = (rank, passed.date.as_str());
            if chosen.get(evidence.as_str()).is_none_or(|it| it.0 < order) {
                chosen.insert(evidence, (order, name, &passed.title));
            }
        }
    }
    chosen
        .into_iter()
        .map(|(evidence, (_, page, title))| {
            let path = format!("{RESULTS}{page}.md");
            let heading = part(&format!("{path}#{}", anchor(title)), read)?;
            Ok((evidence.to_owned(), format!("{path}#{heading}")))
        })
        .collect()
}

/// The file `path` at `commit`, as git holds it.
///
/// # Errors
///
/// When it is not there, or git cannot say.
pub fn file_at(root: &Path, commit: &str, path: &str) -> Result<String, String> {
    git(
        root,
        &["show", "--end-of-options", &format!("{commit}:{path}")],
    )
    .map_err(|error| format!("{path}: {error}"))
}

/// What git answers in the clone at `root`.
fn git(root: &Path, arguments: &[&str]) -> Result<String, String> {
    let output = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(arguments)
        .output()
        .map_err(|error| format!("git: {error}"))?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).trim().to_owned());
    }
    String::from_utf8(output.stdout).map_err(|error| error.to_string())
}

/// The part of the page GitHub shows of a file that `location`, `path#name`,
/// names in it, `read` giving the file at a path from the repository's root:
/// the line of a test's function in a Rust file, a function in a Python
/// script, a job's id in a workflow, a table in a TOML file, or in a script
/// of the interface, a test's title or a rule's name as its anchor, or a
/// function's name; or a heading's anchor in a Markdown page.
///
/// # Errors
///
/// When it names nothing there.
pub fn part(
    location: &str,
    read: impl Fn(&str) -> Result<String, String>,
) -> Result<String, String> {
    let Some((path, name)) = location.split_once('#') else {
        return Err("names no part of the file (SCCG EV.4)".to_owned());
    };
    if path.is_empty() || path.starts_with('/') || path.contains('\\') || path.contains("..") {
        return Err("not a path from the repository's root".to_owned());
    }
    let text = read(path)?;
    let holds = |wanted: String| text.lines().position(|line| line.contains(&wanted));
    let line = match Path::new(path)
        .extension()
        .and_then(|extension| extension.to_str())
    {
        Some("rs") => test_line(&text, name),
        Some("ps1") => holds(format!("function {name}(")),
        Some("py") => holds(format!("def {name}(")),
        Some("yml" | "yaml") => job_ids(&text)
            .find(|(_, id)| *id == name)
            .map(|(line, _)| line),
        Some("toml") => text
            .lines()
            .position(|line| line.trim() == format!("[{name}]")),
        Some("md") => {
            return github_anchor(&text, name).ok_or_else(|| format!("no {name} in {path}"));
        }
        Some("ts" | "js" | "mjs") => holds(format!("function {name}(")).or_else(|| {
            literals(&text)
                .find(|(_, line, literal)| anchor(literal) == name && in_force(path, line))
                .map(|(line, _, _)| line)
        }),
        _ => return Err("a name in a file of this kind cannot be checked".to_owned()),
    };
    line.map(|line| format!("L{}", line + 1))
        .ok_or_else(|| format!("no {name} in {path}"))
}

/// The anchor GitHub gives the first heading of `text`, a Markdown page,
/// whose anchor on the project's site ([`anchor`]) is `name`: lower case,
/// punctuation left out, each space a hyphen, and a number after one that
/// was given before on the page.
fn github_anchor(text: &str, name: &str) -> Option<String> {
    let mut given: BTreeMap<String, usize> = BTreeMap::new();
    for heading in headings(text) {
        let slug: String = heading
            .to_lowercase()
            .chars()
            .filter(|c| c.is_alphanumeric() || matches!(c, '_' | '-' | ' '))
            .map(|c| if c == ' ' { '-' } else { c })
            .collect();
        let before = given.entry(slug.clone()).or_default();
        let github = if *before == 0 {
            slug
        } else {
            format!("{slug}-{before}")
        };
        *before += 1;
        if anchor(heading) == name {
            return Some(github);
        }
    }
    None
}

/// Whether the line of a script holding a name keeps what it names in
/// force: in a browser test, a test's title given to `test(`, not skipped
/// or marked to fix; in a lint configuration, a rule not turned off.
fn in_force(path: &str, line: &str) -> bool {
    let off = ["'off'", "\"off\"", ": 0", ".skip(", ".fixme(", ".fail("];
    let test = !path.contains(".spec.") || line.trim_start().starts_with("test(");
    test && !off.iter().any(|marker| line.contains(marker))
}

/// The line, from 0, of the function `name` of `text`, Rust, marked as a
/// test and not ignored: the attributes just above it hold `#[test]` and no
/// `#[ignore]`.
fn test_line(text: &str, name: &str) -> Option<usize> {
    let lines: Vec<&str> = text.lines().collect();
    let signature = format!("fn {name}(");
    lines.iter().enumerate().position(|(at, line)| {
        let attributes = || {
            lines[..at]
                .iter()
                .rev()
                .map(|line| line.trim())
                .take_while(|line| line.starts_with("#[") || line.starts_with("///"))
        };
        line.trim_start().starts_with(&signature)
            && attributes().any(|line| line == "#[test]")
            && !attributes().any(|line| line.starts_with("#[ignore"))
    })
}

/// The string literals of a script, each on one line, with its line and that
/// line's number, from 0: what is between a quote and the next of the same
/// kind not escaped.
fn literals(text: &str) -> impl Iterator<Item = (usize, &str, &str)> {
    text.lines().enumerate().flat_map(|(number, line)| {
        let mut found = Vec::new();
        let mut open: Option<(char, usize)> = None;
        let mut escaped = false;
        for (at, c) in line.char_indices() {
            match open {
                Some((quote, from)) => {
                    if escaped {
                        escaped = false;
                    } else if c == '\\' {
                        escaped = true;
                    } else if c == quote {
                        found.push((number, line, &line[from..at]));
                        open = None;
                    }
                }
                None if matches!(c, '\'' | '"' | '`') => open = Some((c, at + c.len_utf8())),
                None => {}
            }
        }
        found
    })
}

/// The ids of the jobs of a GitHub workflow: the keys indented two spaces
/// under `jobs:`, each with its line, from 0.
fn job_ids(text: &str) -> impl Iterator<Item = (usize, &str)> {
    text.lines()
        .enumerate()
        .skip_while(|(_, line)| line.trim_end() != "jobs:")
        .skip(1)
        .take_while(|(_, line)| line.is_empty() || line.starts_with(' ') || line.starts_with('#'))
        .filter_map(|(at, line)| {
            let key = line.strip_prefix("  ")?.strip_suffix(':')?;
            (!key.starts_with([' ', '#'])).then_some((at, key))
        })
}

/// The headings of a Markdown page, outside its fenced code.
fn headings(text: &str) -> impl Iterator<Item = &str> {
    let mut fenced = false;
    text.lines().filter_map(move |line| {
        let start = line.trim_start();
        if start.starts_with("```") || start.starts_with("~~~") {
            fenced = !fenced;
            return None;
        }
        if fenced {
            return None;
        }
        let heading = line.trim_start_matches('#');
        (heading.len() < line.len() && heading.starts_with(' ')).then(|| heading.trim())
    })
}

/// The anchor MkDocs gives a heading of ASCII text (Python-Markdown's
/// `slugify`): word characters, spaces and hyphens kept, lower case, each
/// run of spaces and hyphens one hyphen. GitHub gives a heading of words
/// and spaces the same (SECURITY.md). Python-Markdown folds other letters
/// to ASCII, which this does not, so a name with any other is refused; and
/// MkDocs numbers a repeated heading's anchor, so only its first is
/// matched. A heading with a link or an attribute list is not cited.
pub fn anchor(heading: &str) -> String {
    if !heading.is_ascii() {
        return String::new();
    }
    let kept: String = heading
        .chars()
        .filter(|c| c.is_alphanumeric() || *c == '_' || *c == '-' || c.is_whitespace())
        .collect::<String>()
        .trim()
        .to_lowercase();
    let mut anchor = String::new();
    for c in kept.chars() {
        if c == '-' || c.is_whitespace() {
            if !anchor.ends_with('-') {
                anchor.push('-');
            }
        } else {
            anchor.push(c);
        }
    }
    anchor
}
