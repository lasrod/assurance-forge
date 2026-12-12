//! `CHANGELOG.md` kept in the shape of Keep a Changelog 1.1.0 and ahead of
//! the workspace's version (#1028):
//!
//! - the workspace's version has its section: `## [Unreleased]` or its own
//!   while the version ends in `-dev`, and its own, dated, once it does not,
//!   so a release is not tagged before its notes are written (SR15);
//! - each release's heading is `## [<version>] - <YYYY-MM-DD>`, a real date,
//!   each version once, the newest first, and `## [Unreleased]` only above
//!   them all;
//! - each group is one of Keep a Changelog's, or Upgrading, which says what
//!   the release does to existing files;
//! - entries wait as fragments in `changes/`, well formed, and
//!   `## [Unreleased]` holds none (`xtask::changelog`);
//! - each heading's link reference is there, once, and names its release's
//!   page, or for Unreleased the comparison with the latest release; and no
//!   link reference names no heading.
//!
//! Each check is a function of the file's text that returns what is wrong,
//! so the tests at the end show that each finds what it is for.

use std::cmp::Ordering;
use std::path::{Path, PathBuf};

/// The file, from the repository's root.
const CHANGELOG: &str = "CHANGELOG.md";

/// The repository's address, as the link references begin.
const REPOSITORY: &str = "https://github.com/lasrod/assurance-forge";

/// The version of Keep a Changelog the file follows, as it links it.
const KEEP_A_CHANGELOG: &str = "https://keepachangelog.com/en/1.1.0/";

/// The suffix of a version under development, which has no release.
const DEVELOPMENT: &str = "-dev";

/// The groups of a section: Keep a Changelog's six, and Upgrading, what
/// the release does to the files of the one before (silver's
/// `maintenance_or_update`).
const GROUPS: [&str; 7] = [
    "Upgrading",
    "Added",
    "Changed",
    "Deprecated",
    "Removed",
    "Fixed",
    "Security",
];

const UNRELEASED: &str = "Unreleased";

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn changelog() -> String {
    let path = root().join(CHANGELOG);
    std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

/// The workspace's version, `[workspace.package]` of the root's Cargo.toml.
fn workspace_version() -> String {
    let path = root().join("Cargo.toml");
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("{}: {error}", path.display()));
    let manifest: toml::Table = toml::from_str(&text).expect("Cargo.toml is TOML");
    manifest["workspace"]["package"]["version"]
        .as_str()
        .expect("the workspace's version")
        .to_owned()
}

/// A `## ` heading: its name in brackets and the text after it, which for
/// a release is ` - <date>`.
#[derive(Debug)]
struct Heading {
    name: String,
    rest: String,
}

/// The `## ` headings of `text`, in order. A heading whose name is not in
/// brackets has the whole heading as its name and nothing after it.
fn headings(text: &str) -> Vec<Heading> {
    text.lines()
        .filter_map(|line| line.strip_prefix("## "))
        .map(|heading| {
            match heading
                .strip_prefix('[')
                .and_then(|rest| rest.split_once(']'))
            {
                Some((name, rest)) => Heading {
                    name: name.to_owned(),
                    rest: rest.to_owned(),
                },
                None => Heading {
                    name: heading.to_owned(),
                    rest: String::new(),
                },
            }
        })
        .collect()
}

/// The link reference definitions of `text`, `[name]: target`, each a line
/// of its own.
fn references(text: &str) -> Vec<(&str, &str)> {
    text.lines()
        .filter_map(|line| {
            let (name, target) = line.strip_prefix('[')?.split_once("]: ")?;
            Some((name, target.trim()))
        })
        .collect()
}

/// Whether `date` is `YYYY-MM-DD` and a day of the calendar.
fn is_date(date: &str) -> bool {
    let parts: Vec<&str> = date.split('-').collect();
    let [year, month, day] = parts.as_slice() else {
        return false;
    };
    let digits = |part: &str, length: usize| {
        part.len() == length && part.chars().all(|c| c.is_ascii_digit())
    };
    if !digits(year, 4) || !digits(month, 2) || !digits(day, 2) {
        return false;
    }
    let (year, month, day): (u32, u32, u32) = (
        year.parse().expect("digits"),
        month.parse().expect("digits"),
        day.parse().expect("digits"),
    );
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let days = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => return false,
    };
    (1..=days).contains(&day)
}

/// Whether `version` is a Semantic Versioning version: three numbers, and
/// a pre-release label of letters, digits, `.` and `-` after a `-`.
fn is_version(version: &str) -> bool {
    let (core, label) = version.split_once('-').unwrap_or((version, ""));
    let numbers: Vec<&str> = core.split('.').collect();
    numbers.len() == 3
        && numbers
            .iter()
            .all(|number| !number.is_empty() && number.chars().all(|c| c.is_ascii_digit()))
        && (!version.contains('-')
            || (!label.is_empty()
                && label
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-')))
}

/// Semantic Versioning's precedence of two versions `is_version` accepts
/// (semver.org, item 11): the numbers in turn; then a version with no
/// pre-release label above one with a label; then the labels' dotted parts
/// in turn, numbers by value and below words, words in ASCII order, and
/// more parts above fewer.
fn precedence(a: &str, b: &str) -> Ordering {
    let parts = |version: &str| -> (Vec<u64>, Option<Vec<String>>) {
        let (core, label) = match version.split_once('-') {
            Some((core, label)) => (core, Some(label)),
            None => (version, None),
        };
        (
            core.split('.')
                .map(|number| number.parse().unwrap_or(0))
                .collect(),
            label.map(|label| label.split('.').map(str::to_owned).collect()),
        )
    };
    let ((a_core, a_label), (b_core, b_label)) = (parts(a), parts(b));
    a_core.cmp(&b_core).then_with(|| match (a_label, b_label) {
        (None, None) => Ordering::Equal,
        (None, Some(_)) => Ordering::Greater,
        (Some(_), None) => Ordering::Less,
        (Some(a_label), Some(b_label)) => {
            for (x, y) in a_label.iter().zip(&b_label) {
                let order = match (x.parse::<u64>(), y.parse::<u64>()) {
                    (Ok(x), Ok(y)) => x.cmp(&y),
                    (Ok(_), Err(_)) => Ordering::Less,
                    (Err(_), Ok(_)) => Ordering::Greater,
                    (Err(_), Err(_)) => x.cmp(y),
                };
                if order != Ordering::Equal {
                    return order;
                }
            }
            a_label.len().cmp(&b_label.len())
        }
    })
}

/// The date of a release's heading, ` - <date>`, if it has one.
fn date(heading: &Heading) -> Option<&str> {
    heading.rest.strip_prefix(" - ")
}

/// What is wrong with `text` for the workspace's `version`: while it ends
/// in `-dev`, it needs `## [Unreleased]` or the section of the version
/// without the suffix; otherwise the version's own section, dated.
fn version_problems(text: &str, version: &str) -> Vec<String> {
    let headings = headings(text);
    let has = |name: &str| headings.iter().any(|heading| heading.name == name);
    if let Some(next) = version.strip_suffix(DEVELOPMENT) {
        if has(UNRELEASED) || has(next) {
            Vec::new()
        } else {
            vec![format!(
                "the workspace is at {version}, and {CHANGELOG} has neither `## [{UNRELEASED}]` nor `## [{next}] - <date>`"
            )]
        }
    } else if headings
        .iter()
        .any(|heading| heading.name == version && date(heading).is_some_and(is_date))
    {
        Vec::new()
    } else {
        vec![format!(
            "the workspace is at {version}, a release, and {CHANGELOG} has no `## [{version}] - <date>`: write its notes before its tag"
        )]
    }
}

/// What is wrong with the shape of `text` as Keep a Changelog 1.1.0 has it.
fn shape_problems(text: &str) -> Vec<String> {
    let mut problems = Vec::new();
    if text.lines().next() != Some("# Changelog") {
        problems.push("the first line should be `# Changelog`".to_owned());
    }
    if !text.contains(KEEP_A_CHANGELOG) {
        problems.push(format!("the file should link {KEEP_A_CHANGELOG}"));
    }
    let headings = headings(text);
    let mut releases: Vec<(&str, &str)> = Vec::new();
    for (at, heading) in headings.iter().enumerate() {
        if heading.name == UNRELEASED {
            if at != 0 {
                problems.push(format!("`## [{UNRELEASED}]` should be the first section"));
            }
            if !heading.rest.is_empty() {
                problems.push(format!(
                    "`## [{UNRELEASED}]` should have no date, not `{}`",
                    heading.rest
                ));
            }
            continue;
        }
        if !is_version(&heading.name) {
            problems.push(format!(
                "`## {}{}` is no release: `## [<version>] - <YYYY-MM-DD>`",
                heading.name, heading.rest
            ));
            continue;
        }
        match date(heading) {
            Some(day) if is_date(day) => releases.push((&heading.name, day)),
            _ => problems.push(format!(
                "`## [{}]{}` has no date: `## [{}] - <YYYY-MM-DD>`",
                heading.name, heading.rest, heading.name
            )),
        }
    }
    for (at, (version, _)) in releases.iter().enumerate() {
        if releases[..at].iter().any(|(earlier, _)| earlier == version) {
            problems.push(format!("`## [{version}]` is there twice"));
        }
    }
    for pair in releases.windows(2) {
        let [(newer, newer_date), (older, older_date)] = pair else {
            continue;
        };
        if newer_date < older_date {
            problems.push(format!(
                "`## [{newer}]` of {newer_date} stands above `## [{older}]` of {older_date}: the newest first"
            ));
        } else if newer_date == older_date && precedence(newer, older) == Ordering::Less {
            problems.push(format!(
                "`## [{newer}]` stands above `## [{older}]`, a later version of the same day: the newest first"
            ));
        }
    }
    for group in text.lines().filter_map(|line| line.strip_prefix("### ")) {
        if !GROUPS.contains(&group) {
            problems.push(format!("`### {group}` is none of {GROUPS:?}"));
        }
    }
    problems.extend(reference_problems(text, &headings, &releases));
    problems
}

/// What is wrong with the link references of `text`: each heading of a
/// release or of Unreleased has one, once, to its release's page, or for
/// Unreleased to the comparison of the latest of `releases` with main; each
/// reference names a heading.
fn reference_problems(text: &str, headings: &[Heading], releases: &[(&str, &str)]) -> Vec<String> {
    let mut problems = Vec::new();
    let references = references(text);
    let sections = headings
        .iter()
        .filter(|heading| heading.name == UNRELEASED || is_version(&heading.name));
    for heading in sections {
        let name = heading.name.as_str();
        let given: Vec<&str> = references
            .iter()
            .filter(|(reference, _)| *reference == name)
            .map(|&(_, target)| target)
            .collect();
        let expected = if name == UNRELEASED {
            match releases.first() {
                Some((latest, _)) => format!("{REPOSITORY}/compare/{latest}...main"),
                None => format!("{REPOSITORY}/commits/main"),
            }
        } else {
            format!("{REPOSITORY}/releases/tag/{name}")
        };
        match given.as_slice() {
            [] => problems.push(format!(
                "`## [{name}]` has no link reference `[{name}]: {expected}`"
            )),
            [target] if *target != expected => {
                problems.push(format!("`[{name}]` links {target}, not {expected}"))
            }
            [_] => {}
            _ => problems.push(format!("`[{name}]` has {} link references", given.len())),
        }
    }
    for (reference, _) in &references {
        if !headings.iter().any(|heading| heading.name == *reference) {
            problems.push(format!(
                "the link reference `[{reference}]` names no section"
            ));
        }
    }
    problems
}

fn assert_none(problems: &[String]) {
    assert!(
        problems.is_empty(),
        "{CHANGELOG}:\n{}",
        problems
            .iter()
            .map(|problem| format!("- {problem}"))
            .collect::<Vec<_>>()
            .join("\n")
    );
}

#[test]
fn the_workspace_version_has_its_section() {
    assert_none(&version_problems(&changelog(), &workspace_version()));
}

#[test]
fn the_changelog_is_in_keep_a_changelog_shape() {
    assert_none(&shape_problems(&changelog()));
}

/// Entries wait in `changes/` until a release folds them in, so pull
/// requests never edit the same lines of the changelog: each fragment is
/// named and written as `changes/README.md` says, and `## [Unreleased]`
/// holds none.
#[test]
fn the_fragments_are_well_formed_and_unreleased_holds_none() {
    use xtask::changelog;
    let files = changelog::read(&root().join(changelog::FOLDER)).unwrap_or_else(|problems| {
        panic!("{}", problems.join("\n"))
    });
    let mut problems = changelog::fragments(&files).err().unwrap_or_default();
    problems.extend(changelog::unreleased_problems(&changelog()));
    assert_none(&problems);
}

// Each check finds what it is for, on a sample changed in one place: a
// sample, so that these hold whatever the file holds as it grows and as a
// release turns Unreleased into its section.

/// A changelog in the file's shape.
const SAMPLE: &str = "# Changelog

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

### Upgrading

- Files of 0.2.0 open as they are.

### Added

- A new view.

## [0.2.0] - 2026-04-26

### Removed

- An old view.

## [0.1.1] - 2026-04-23

A fix.

## [0.1.0] - 2026-04-20

The first release.

[Unreleased]: https://github.com/lasrod/assurance-forge/compare/0.2.0...main
[0.2.0]: https://github.com/lasrod/assurance-forge/releases/tag/0.2.0
[0.1.1]: https://github.com/lasrod/assurance-forge/releases/tag/0.1.1
[0.1.0]: https://github.com/lasrod/assurance-forge/releases/tag/0.1.0
";

/// The sample with `from` replaced by `to`, which must be in it once.
fn changed(from: &str, to: &str) -> String {
    assert_eq!(
        SAMPLE.matches(from).count(),
        1,
        "`{from}` once in the sample"
    );
    SAMPLE.replacen(from, to, 1)
}

#[test]
fn the_sample_is_in_shape() {
    assert_none(&shape_problems(SAMPLE));
    assert_none(&version_problems(SAMPLE, "0.3.0-dev"));
}

#[test]
fn a_version_without_its_section_is_found() {
    assert!(version_problems(SAMPLE, "0.1.1").is_empty());
    assert!(
        version_problems(SAMPLE, "0.3.0")
            .iter()
            .any(|problem| problem.contains("no `## [0.3.0] - <date>`"))
    );
    let released = changed("## [Unreleased]", "## [0.3.0] - 2026-12-31");
    assert!(version_problems(&released, "0.3.0").is_empty());
    assert!(version_problems(&released, "0.3.0-dev").is_empty());
    let without = changed("## [Unreleased]", "## Next");
    assert!(
        version_problems(&without, "0.3.0-dev")
            .iter()
            .any(|problem| problem.contains("neither `## [Unreleased]` nor `## [0.3.0] - <date>`"))
    );
}

#[test]
fn a_release_without_a_real_date_is_found() {
    let none = changed("## [0.1.1] - 2026-04-23", "## [0.1.1]");
    assert!(
        shape_problems(&none)
            .iter()
            .any(|problem| problem.contains("`## [0.1.1]` has no date"))
    );
    let impossible = changed("## [0.1.1] - 2026-04-23", "## [0.1.1] - 2026-04-31");
    assert!(
        shape_problems(&impossible)
            .iter()
            .any(|problem| problem.contains("`## [0.1.1] - 2026-04-31` has no date"))
    );
    assert!(is_date("2028-02-29") && !is_date("2026-02-29") && !is_date("2026-4-23"));
}

#[test]
fn releases_out_of_order_or_twice_are_found() {
    let order = changed("## [0.1.1] - 2026-04-23", "## [0.1.1] - 2026-04-27");
    assert!(
        shape_problems(&order)
            .iter()
            .any(|problem| problem.contains("`## [0.2.0]` of 2026-04-26 stands above"))
    );
    // Two releases of one day: the later version first, as SemVer orders them.
    let same_day = changed("## [0.1.1] - 2026-04-23", "## [0.1.1] - 2026-04-20");
    assert!(
        shape_problems(&same_day).is_empty(),
        "{:?}",
        shape_problems(&same_day)
    );
    let swapped = changed(
        "## [0.1.1] - 2026-04-23\n\nA fix.\n\n## [0.1.0] - 2026-04-20\n\nThe first release.\n",
        "## [0.1.0] - 2026-04-20\n\nThe first release.\n\n## [0.1.1] - 2026-04-20\n\nA fix.\n",
    );
    assert!(shape_problems(&swapped).iter().any(|problem| {
        problem.contains("`## [0.1.0]` stands above `## [0.1.1]`, a later version of the same day")
    }));
    assert_eq!(
        precedence("0.1.0-alpha.2", "0.1.0-alpha.1"),
        Ordering::Greater
    );
    assert_eq!(
        precedence("0.1.0-alpha.10", "0.1.0-alpha.9"),
        Ordering::Greater
    );
    assert_eq!(precedence("0.1.0", "0.1.0-alpha.9"), Ordering::Greater);
    assert_eq!(precedence("0.1.0-alpha", "0.1.0-alpha.1"), Ordering::Less);
    assert_eq!(precedence("0.1.0-1", "0.1.0-alpha"), Ordering::Less);
    let twice = changed("## [0.1.1] - 2026-04-23", "## [0.1.0] - 2026-04-23");
    assert!(
        shape_problems(&twice)
            .iter()
            .any(|problem| problem.contains("`## [0.1.0]` is there twice"))
    );
}

#[test]
fn a_group_keep_a_changelog_does_not_have_is_found() {
    let group = changed("### Removed", "### Gone");
    assert!(
        shape_problems(&group)
            .iter()
            .any(|problem| problem.contains("`### Gone` is none of"))
    );
}

#[test]
fn a_link_reference_missing_wrong_or_naming_nothing_is_found() {
    let missing = changed(
        "[0.1.1]: https://github.com/lasrod/assurance-forge/releases/tag/0.1.1\n",
        "",
    );
    assert!(
        shape_problems(&missing)
            .iter()
            .any(|problem| problem.contains("`## [0.1.1]` has no link reference"))
    );
    let wrong = changed("releases/tag/0.1.1\n", "releases/tag/0.1.0\n");
    assert!(
        shape_problems(&wrong)
            .iter()
            .any(|problem| problem.contains("`[0.1.1]` links"))
    );
    let stray = format!("{SAMPLE}[0.0.9]: {REPOSITORY}/releases/tag/0.0.9\n");
    assert!(
        shape_problems(&stray)
            .iter()
            .any(|problem| problem.contains("`[0.0.9]` names no section"))
    );
}

#[test]
fn unreleased_compares_with_the_latest_release() {
    let latest = changed("compare/0.2.0...main", "compare/0.1.1...main");
    assert!(
        shape_problems(&latest)
            .iter()
            .any(|problem| problem.contains("`[Unreleased]` links"))
    );
}

#[test]
fn unreleased_below_a_release_is_found() {
    let below = changed(
        "## [Unreleased]\n\n### Upgrading\n\n- Files of 0.2.0 open as they are.\n\n### Added\n\n- A new view.\n\n## [0.2.0] - 2026-04-26\n",
        "## [0.2.0] - 2026-04-26\n\n## [Unreleased]\n\n### Added\n\n- A new view.\n",
    );
    assert!(
        shape_problems(&below)
            .iter()
            .any(|problem| problem.contains("`## [Unreleased]` should be the first section"))
    );
}
