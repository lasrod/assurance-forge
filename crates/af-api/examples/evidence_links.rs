//! Moves the security case's evidence to where it is at a commit (SR14, SD21
//! of `docs/roadmap/security-1-0.md`).
//!
//! ```text
//! cargo run -p af-api --example evidence_links -- <commit> [--results <commit>] [--add <path#name>]...
//! ```
//!
//! The case, `docs/assurance/security-1-0.sacm`, is edited in Assurance Forge
//! alone. This changes the addresses of its evidence there and nothing else,
//! and writes `docs/assurance/links.json`, which holds what each address is
//! of. It is a stopgap: doing this belongs in Assurance Forge (#1375).
//!
//! The commit must stay in the repository: one on `main`, or on a branch
//! that is merged with a merge commit. The pages of results are cited at that
//! commit too, or at the one `--results` names, for a release, whose pages are
//! written after it. `--add` prints the address of evidence the case does not
//! cite yet, and writes nothing: propose it in Assurance Forge, and run the same
//! again once the saved case has it. Evidence renamed is added so too; the old
//! name goes when the case no longer cites it.

use std::collections::BTreeMap;
use std::path::Path;
use std::process::ExitCode;

#[path = "common/cited.rs"]
mod cited;

/// Looks up where each piece of evidence of the case, and each of `more`, is
/// at `name`, a commit, and at the baseline's what the baseline names; and
/// where the results are at `results`, or at `name`. Gives what to say.
fn link(name: &str, results: Option<&str>, more: &[String]) -> Result<String, String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let commit = commit_of(&root, name)?;
    let results_commit = commit_of(&root, results.unwrap_or(name))?;
    let baseline = cited::baseline()?;
    let accepted = |location: &str| baseline.evidence.iter().any(|it| it.location == location);
    let of_results = cited::results_at(
        &root,
        &results_commit,
        (&baseline.release, &baseline.commit),
        accepted,
    )?;
    let look_up = |locations: &[&str]| -> Result<cited::Links, String> {
        let mut links = cited::Links {
            commit: commit.clone(),
            results: cited::Results {
                commit: results_commit.clone(),
                ..Default::default()
            },
            ..Default::default()
        };
        for location in locations {
            if let Some(at) = of_results.get(*location) {
                (links.results.at).insert((*location).to_owned(), at.clone());
                continue;
            }
            let at = if accepted(location) {
                &baseline.commit
            } else {
                &commit
            };
            let part = cited::part(location, |path| cited::file_at(&root, at, path))
                .map_err(|error| format!("{location} at {at}: {error}"))?;
            (links.commits.entry(at.clone()).or_default()).insert((*location).to_owned(), part);
        }
        Ok(links)
    };
    // New evidence is known by the address this gave it, so that the case can
    // be moved once it cites it.
    let more: Vec<&str> = more.iter().map(String::as_str).collect();
    let added = look_up(&more)?.addresses()?;
    let old = cited::links()?;
    let mut before = old.addresses()?;
    before.extend(added.clone());
    let case = std::fs::read_to_string(root.join(cited::CASE))
        .map_err(|error| format!("{}: {error}", cited::CASE))?;
    let unknown: Vec<&str> = cited::given(&case)
        .filter(|address| !before.contains_key(*address))
        .collect();
    if !unknown.is_empty() {
        return Err(format!(
            "{} does not say what these are of, so they cannot be moved: {unknown:#?}. Name \
             each with --add, at the commit it is cited at",
            cited::LINKS
        ));
    }
    let mut locations: Vec<&str> = cited::given(&case)
        .map(|address| before[address].as_str())
        .collect();
    locations.sort_unstable();
    locations.dedup();
    let waiting: String = (added.iter())
        .filter(|(_, location)| !locations.contains(&location.as_str()))
        .map(|(address, location)| format!("\n{location}: {address}"))
        .collect();
    if !waiting.is_empty() {
        return Ok(format!(
            "nothing is written: the case does not cite these yet. Propose them in Assurance \
             Forge by these addresses, and run this again once the case has them:{waiting}"
        ));
    }
    // A Solution that says a result is not to open the code instead.
    if let Some(lost) = (locations.iter())
        .find(|it| old.results.at.contains_key(**it) && !of_results.contains_key(**it))
    {
        return Err(format!(
            "{lost} is cited by its result, and no page of results at {results_commit} has it"
        ));
    }
    let links = look_up(&locations)?;
    let after: BTreeMap<String, String> = links
        .addresses()?
        .into_iter()
        .map(|(address, location)| (location, address))
        .collect();
    let moved = cited::moved(&case, |address| Some(after[before.get(address)?].as_str()));
    let text = serde_json::to_string_pretty(&links).map_err(|error| error.to_string())? + "\n";
    write_both(&root, [(cited::LINKS, &text), (cited::CASE, &moved)])?;
    Ok(format!("wrote {} and {}", cited::LINKS, cited::CASE))
}

/// Writes each text beside its file, and only when both are written puts them
/// in place; the first is put back when the second cannot be.
fn write_both(root: &Path, files: [(&str, &str); 2]) -> Result<(), String> {
    let new = |path: &str| root.join(format!("{path}.new"));
    let said = |path: &str| {
        let path = path.to_owned();
        move |error: std::io::Error| format!("{path}: {error}")
    };
    for (path, text) in files {
        std::fs::write(new(path), text).map_err(said(path))?;
    }
    let [(first, _), (second, _)] = files;
    let was = std::fs::read(root.join(first)).map_err(said(first))?;
    std::fs::rename(new(first), root.join(first)).map_err(said(first))?;
    std::fs::rename(new(second), root.join(second)).map_err(|error| {
        let _ = std::fs::remove_file(new(second));
        match std::fs::write(root.join(first), was) {
            Ok(()) => format!("{second}: {error}. Neither is changed"),
            Err(back) => format!("{second}: {error}, and {first} is not put back: {back}"),
        }
    })
}

/// The full id of the commit `name` says.
fn commit_of(root: &Path, name: &str) -> Result<String, String> {
    let output = std::process::Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["rev-parse", "--verify", "--end-of-options"])
        .arg(format!("{name}^{{commit}}"))
        .output()
        .map_err(|error| format!("git: {error}"))?;
    if !output.status.success() {
        return Err(format!("{name} is not a commit here"));
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_owned())
}

fn run() -> Result<String, String> {
    let mut args = std::env::args().skip(1);
    let (mut commit, mut results, mut more) = (None, None, Vec::new());
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--results" => results = Some(args.next().ok_or("--results takes a commit")?),
            "--add" => more.push(args.next().ok_or("--add takes a path#name")?),
            option if option.starts_with('-') => return Err(format!("unknown option: {option}")),
            _ if commit.is_none() => commit = Some(arg),
            _ => return Err(format!("unexpected argument: {arg}")),
        }
    }
    let commit = commit.ok_or("name a commit that has the evidence")?;
    link(&commit, results.as_deref(), &more)
}

fn main() -> ExitCode {
    match run() {
        Ok(said) => {
            println!("{said}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("evidence_links: {error}");
            ExitCode::FAILURE
        }
    }
}
