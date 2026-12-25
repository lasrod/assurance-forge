//! Makes the security assurance case (SR14, SD21 of
//! `docs/roadmap/security-1-0.md`) by the core's own commands and writes it
//! to `docs/assurance/security-1-0.sacm`, or to `<out>` when given.
//!
//! ```text
//! cargo run -p af-api --example security_case -- [<out>] [--pin <commit> <YYYY-MM-DD>]
//! cargo run -p af-api --example security_case -- --link <commit> [--results <commit>]
//! ```
//!
//! The argument is `examples/common/security_case.rs`: change it there and
//! run this again; `tests/security_case.rs` fails while the file and the
//! generator differ. `--pin` is for the release checkpoint (SR15): each
//! Solution then cites an artifact whose version is the release commit and
//! whose date is the release's (SD17). It is refused until a person has moved
//! `docs/assurance/baseline.json` to that release (#1503), and until the
//! case cites that release's files.
//!
//! `--link` looks up where each piece of evidence is at a commit, and writes
//! `docs/assurance/links.json`, from which the case gives its address there.
//! The commit must stay in the repository: one on `main`, or on a branch
//! that is merged with a merge commit. The pages of results are cited at that
//! commit too, or at the one `--results` names, for a release, whose pages are
//! written after it. Then run this again without it. It is
//! needed when a piece of evidence is added or renamed, and for a release.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

#[path = "common/cited.rs"]
mod cited;
#[path = "common/security_case.rs"]
mod security_case;

/// Writes where each piece of evidence is at `name`, a commit, and at the
/// baseline's what the baseline names; and where the results are at
/// `results`, or at `name`.
fn link(name: &str, results: Option<&str>) -> Result<PathBuf, String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let commit = commit_of(&root, name)?;
    let results_commit = commit_of(&root, results.unwrap_or(name))?;
    let baseline = security_case::baseline()?;
    let accepted = |location: &str| baseline.evidence.iter().any(|it| it.location == location);
    let locations = security_case::locations();
    let mut at = cited::results_at(
        &root,
        &results_commit,
        (&baseline.release, &baseline.commit),
        accepted,
    )?;
    at.retain(|location, _| locations.contains(&location.as_str()));
    let mut links = cited::Links {
        commit: commit.clone(),
        results: cited::Results {
            commit: results_commit,
            at,
        },
        ..Default::default()
    };
    for location in locations {
        if links.results.at.contains_key(location) {
            continue;
        }
        let at = if accepted(location) {
            &baseline.commit
        } else {
            &commit
        };
        let part = cited::part(location, |path| cited::file_at(&root, at, path))
            .map_err(|error| format!("{location} at {at}: {error}"))?;
        links
            .commits
            .entry(at.clone())
            .or_default()
            .insert(location.to_owned(), part);
    }
    let text = serde_json::to_string_pretty(&links).map_err(|error| error.to_string())?;
    let out = root.join(cited::LINKS);
    std::fs::write(&out, text + "\n").map_err(|error| format!("{}: {error}", out.display()))?;
    Ok(out)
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
        return Err(format!("--link: {name} is not a commit here"));
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_owned())
}

fn run() -> Result<PathBuf, String> {
    let mut args = std::env::args().skip(1);
    let mut out = None;
    let mut pin = None;
    while let Some(arg) = args.next() {
        if arg == "--link" {
            let commit = args.next().ok_or("--link takes a commit")?;
            let results = match args.next().as_deref() {
                None => None,
                Some("--results") => Some(args.next().ok_or("--results takes a commit")?),
                Some(more) => return Err(format!("unexpected argument: {more}")),
            };
            return match args.next() {
                None => link(&commit, results.as_deref()),
                Some(more) => Err(format!("unexpected argument: {more}")),
            };
        } else if arg == "--pin" {
            let commit = args.next().ok_or("--pin takes a commit and a date")?;
            let date = args.next().ok_or("--pin takes a commit and a date")?;
            if !(commit.len() >= 7 && commit.chars().all(|c| c.is_ascii_hexdigit())) {
                return Err(format!("--pin: {commit} is not a commit"));
            }
            if !is_date(&date) {
                return Err(format!("--pin: {date} is not a date, YYYY-MM-DD"));
            }
            if pin.replace((commit, date)).is_some() {
                return Err("--pin is given twice".to_owned());
            }
        } else if arg.starts_with('-') {
            return Err(format!("unknown option: {arg}"));
        } else if out.is_none() {
            out = Some(PathBuf::from(arg));
        } else {
            return Err(format!("unexpected argument: {arg}"));
        }
    }
    let out = out.unwrap_or_else(|| {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .join(security_case::PATH)
    });
    if let Some((commit, _)) = &pin {
        let links = cited::links()?;
        let cited = &links.commit;
        if cited != commit {
            return Err(format!(
                "the case cites the files of {cited}, not of the release pinned: run this with \
                 --link {commit} first"
            ));
        }
        // What main or a weekly run said is not of the release.
        let page = format!(
            "{}{}.md#",
            cited::RESULTS,
            security_case::baseline()?.release
        );
        let others: Vec<&String> = links
            .results
            .at
            .values()
            .filter(|at| !at.starts_with(&page))
            .collect();
        if !others.is_empty() {
            return Err(format!(
                "a case pinned to a release cites the results of that release alone, not \
                 {others:?}: record them on its page, and run this with --link"
            ));
        }
    }
    let xmi = security_case::make(
        pin.as_ref()
            .map(|(commit, date)| security_case::Pin { commit, date }),
    )?;
    std::fs::write(&out, xmi).map_err(|error| format!("{}: {error}", out.display()))?;
    Ok(out)
}

/// Whether `text` is a date as `YYYY-MM-DD`, its month and day in range.
fn is_date(text: &str) -> bool {
    let parts: Vec<&str> = text.split('-').collect();
    let [year, month, day] = parts.as_slice() else {
        return false;
    };
    let number = |part: &str, digits: usize| {
        (part.len() == digits && part.chars().all(|c| c.is_ascii_digit()))
            .then(|| part.parse::<u32>().ok())
            .flatten()
    };
    matches!(
        (number(year, 4), number(month, 2), number(day, 2)),
        (Some(_), Some(1..=12), Some(1..=31))
    )
}

fn main() -> ExitCode {
    match run() {
        Ok(out) => {
            let counts = security_case::counts();
            println!("wrote {}: {counts:?}", out.display());
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("security_case: {error}");
            ExitCode::FAILURE
        }
    }
}
