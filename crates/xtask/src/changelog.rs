//! The changelog's fragments: each pull request that changes what a user
//! sees adds a file of its own to `changes/`, and a release folds them into
//! `CHANGELOG.md` (`cargo xtask changelog release`). Two pull requests then
//! never edit the same lines, so they never conflict over the changelog.
//!
//! A fragment is `changes/<issue>.<group>.md`, or
//! `changes/<issue>-<word>.<group>.md` for a second one of the same issue:
//! `1081.security.md`, `1045-browser.fixed.md`. Its group is one of
//! [`GROUPS`], written in lower case, and its text is one or more of the
//! changelog's entries: each a line starting `- `, its next lines indented
//! by two spaces. A release puts each group's entries under its heading, the
//! groups in the order of [`GROUPS`], the entries in the order of their
//! issue's number.
//!
//! Each check is a function of names and texts, so its tests show what it
//! finds; [`read`] is the one function that reads the folder.

use std::path::Path;

/// The folder of the fragments, from the repository's root.
pub const FOLDER: &str = "changes";

/// The folder's own explanation, which is no fragment.
pub const README: &str = "README.md";

/// The changelog, from the repository's root.
pub const CHANGELOG: &str = "CHANGELOG.md";

/// The groups of a release's section, in the order a release writes them:
/// Upgrading (what the release does to the files of the one before), then
/// Keep a Changelog's six.
pub const GROUPS: [&str; 7] = [
    "Upgrading",
    "Added",
    "Changed",
    "Deprecated",
    "Removed",
    "Fixed",
    "Security",
];

/// The repository's address, as the changelog's link references begin.
const REPOSITORY: &str = "https://github.com/lasrod/assurance-forge";

/// One fragment: its file name, the index of its group in [`GROUPS`], its
/// issue's number and the text after it in the name, and its entries.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fragment {
    pub name: String,
    pub group: usize,
    pub issue: u64,
    pub word: String,
    pub text: String,
}

/// The fragment named `name` holding `text`, or what is wrong with it.
pub fn fragment(name: &str, text: &str) -> Result<Fragment, Vec<String>> {
    let mut problems = Vec::new();
    let parsed = parse_name(name);
    if parsed.is_none() {
        problems.push(format!(
            "{FOLDER}/{name}: name it <issue>.<group>.md or <issue>-<word>.<group>.md, \
             the group one of {}",
            GROUPS
                .iter()
                .map(|group| group.to_lowercase())
                .collect::<Vec<_>>()
                .join(", ")
        ));
    }
    let text = text.replace("\r\n", "\n");
    let body = text.trim_matches('\n');
    if body.trim().is_empty() {
        problems.push(format!("{FOLDER}/{name}: it is empty"));
    } else {
        for (index, line) in body.lines().enumerate() {
            let number = index + 1;
            let fine = if index == 0 {
                line.starts_with("- ")
            } else {
                line.starts_with("- ") || line.starts_with("  ") || line.is_empty()
            };
            if !fine {
                problems.push(format!(
                    "{FOLDER}/{name}:{number}: an entry starts `- ` and its next lines are \
                     indented by two spaces (no headings: its group is in its name)"
                ));
            }
            if line.trim_end() != line {
                problems.push(format!("{FOLDER}/{name}:{number}: spaces at the end"));
            }
        }
    }
    match parsed {
        Some((issue, word, group)) if problems.is_empty() => Ok(Fragment {
            name: name.to_owned(),
            group,
            issue,
            word,
            text: body.to_owned(),
        }),
        _ => Err(problems),
    }
}

/// `<issue>[-<word>].<group>.md`: the issue's number, the word (empty when
/// there is none) and the group's index.
fn parse_name(name: &str) -> Option<(u64, String, usize)> {
    let stem = name.strip_suffix(".md")?;
    let (head, group) = stem.rsplit_once('.')?;
    let group = GROUPS
        .iter()
        .position(|known| known.to_lowercase() == group)?;
    let (number, word) = match head.split_once('-') {
        Some((number, word)) => {
            // A hyphen is followed by a word: `1045-browser`, never `1045-`.
            let fine = word.split('-').all(|part| {
                !part.is_empty()
                    && part
                        .chars()
                        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
            });
            if !fine {
                return None;
            }
            (number, word)
        }
        None => (head, ""),
    };
    if number.is_empty() || !number.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    Some((number.parse().ok()?, word.to_owned(), group))
}

/// The fragments of `names_and_texts`, in the order a release writes them,
/// or every problem of every one.
pub fn fragments(names_and_texts: &[(String, String)]) -> Result<Vec<Fragment>, Vec<String>> {
    let mut found = Vec::new();
    let mut problems = Vec::new();
    for (name, text) in names_and_texts {
        if name == README {
            continue;
        }
        match fragment(name, text) {
            Ok(fragment) => found.push(fragment),
            Err(mut more) => problems.append(&mut more),
        }
    }
    if !problems.is_empty() {
        return Err(problems);
    }
    found.sort_by(|a, b| {
        (a.group, a.issue, &a.word, &a.name).cmp(&(b.group, b.issue, &b.word, &b.name))
    });
    Ok(found)
}

/// The names and texts of the files in `folder`, the README included; none
/// when there is no folder. Anything that is not a file is a problem.
pub fn read(folder: &Path) -> Result<Vec<(String, String)>, Vec<String>> {
    let entries = match std::fs::read_dir(folder) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(vec![format!("{}: {error}", folder.display())]),
    };
    let mut files = Vec::new();
    let mut problems = Vec::new();
    for entry in entries {
        let entry = match entry {
            Ok(entry) => entry,
            Err(error) => {
                problems.push(format!("{}: {error}", folder.display()));
                continue;
            }
        };
        let name = entry.file_name().to_string_lossy().into_owned();
        if !entry.path().is_file() {
            problems.push(format!("{FOLDER}/{name}: not a file"));
            continue;
        }
        match std::fs::read_to_string(entry.path()) {
            Ok(text) => files.push((name, text)),
            Err(error) => problems.push(format!("{FOLDER}/{name}: {error}")),
        }
    }
    files.sort();
    if problems.is_empty() {
        Ok(files)
    } else {
        Err(problems)
    }
}

/// The groups and entries of `fragments`, as a section's body: each group
/// that has any, `### <group>`, then its entries, a blank line between.
pub fn body(fragments: &[Fragment]) -> String {
    let mut out = String::new();
    for (index, group) in GROUPS.iter().enumerate() {
        let entries: Vec<&str> = fragments
            .iter()
            .filter(|fragment| fragment.group == index)
            .map(|fragment| fragment.text.as_str())
            .collect();
        if entries.is_empty() {
            continue;
        }
        if !out.is_empty() {
            out.push('\n');
        }
        out.push_str(&format!("### {group}\n\n{}\n", entries.join("\n\n")));
    }
    out
}

/// What `## [Unreleased]` holds in `changelog`, other than blank lines,
/// up to the next `## ` heading: nothing, now that entries are fragments.
pub fn unreleased_problems(changelog: &str) -> Vec<String> {
    let text = changelog.replace("\r\n", "\n");
    let lines: Vec<&str> = text.lines().collect();
    let Some(start) = lines
        .iter()
        .position(|line| line.trim_end() == "## [Unreleased]")
    else {
        return vec![format!("{CHANGELOG} has no `## [Unreleased]`")];
    };
    let held: Vec<usize> = lines[start + 1..]
        .iter()
        .take_while(|line| !line.starts_with("## ") && !is_reference(line))
        .enumerate()
        .filter(|(_, line)| !line.trim().is_empty())
        .map(|(offset, _)| start + 2 + offset)
        .collect();
    match held.first() {
        Some(line) => vec![format!(
            "{CHANGELOG}:{line}: `## [Unreleased]` holds entries: put each in a fragment in \
             {FOLDER}/ instead ({FOLDER}/{README})"
        )],
        None => Vec::new(),
    }
}

fn is_reference(line: &str) -> bool {
    line.starts_with('[') && line.contains("]: ")
}

/// `changelog` with a section for `version`, dated `date`, made of
/// `fragments`, below `## [Unreleased]`, which stays empty; its link
/// reference added, and Unreleased's comparing with it.
pub fn release(
    changelog: &str,
    version: &str,
    date: &str,
    fragments: &[Fragment],
) -> Result<String, String> {
    if fragments.is_empty() {
        return Err(format!("{FOLDER}/ has no fragments: a release needs notes"));
    }
    if !is_date(date) {
        return Err(format!("{date}: give the date as YYYY-MM-DD"));
    }
    if version.is_empty() || version.starts_with('v') || version.contains(char::is_whitespace) {
        return Err(format!(
            "{version}: give the version as Cargo.toml has it, with no `v`"
        ));
    }
    let text = changelog.replace("\r\n", "\n");
    if let Some(problem) = unreleased_problems(&text).into_iter().next() {
        return Err(problem);
    }
    let heading = format!("## [{version}]");
    if text.lines().any(|line| line.starts_with(&heading)) {
        return Err(format!("{CHANGELOG} already has `{heading}`"));
    }
    let mut lines: Vec<String> = text.lines().map(str::to_owned).collect();
    let Some(start) = lines
        .iter()
        .position(|line| line.trim_end() == "## [Unreleased]")
    else {
        return Err(format!("{CHANGELOG} has no `## [Unreleased]`"));
    };
    let end = lines[start + 1..]
        .iter()
        .position(|line| line.starts_with("## ") || is_reference(line))
        .map_or(lines.len(), |offset| start + 1 + offset);
    let mut section = vec![String::new(), format!("{heading} - {date}"), String::new()];
    section.extend(body(fragments).lines().map(str::to_owned));
    section.push(String::new());
    lines.splice(start + 1..end, section);

    let unreleased = format!("[Unreleased]: {REPOSITORY}/compare/{version}...main");
    let reference = format!("[{version}]: {REPOSITORY}/releases/tag/{version}");
    match lines
        .iter()
        .position(|line| line.starts_with("[Unreleased]: "))
    {
        Some(at) => {
            lines[at] = unreleased;
            lines.insert(at + 1, reference);
        }
        None => {
            lines.push(String::new());
            lines.push(unreleased);
            lines.push(reference);
        }
    }
    let mut out = lines.join("\n");
    out.push('\n');
    Ok(out)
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
    let (Ok(year), Ok(month), Ok(day)) = (
        year.parse::<u32>(),
        month.parse::<u32>(),
        day.parse::<u32>(),
    ) else {
        return false;
    };
    let leap = (year % 4 == 0 && year % 100 != 0) || year % 400 == 0;
    let days = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => return false,
    };
    (1..=days).contains(&day)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn named(name: &str, text: &str) -> (String, String) {
        (name.to_owned(), text.to_owned())
    }

    #[test]
    fn a_fragment_is_named_by_its_issue_and_group() {
        let fragment = fragment("1081.security.md", "- **A.** b (#1081).\n").unwrap();
        assert_eq!((fragment.issue, fragment.group), (1081, 6));
        let second = fragment_or_panic("1045-browser.fixed.md");
        assert_eq!((second.issue, second.word.as_str()), (1045, "browser"));
        for wrong in [
            "1081.md",
            "1081.securty.md",
            "1081.Security.md",
            "fix.added.md",
            "1081-.added.md",
            "1081-Big.added.md",
            "1081.added.txt",
            "-1.added.md",
        ] {
            assert!(super::fragment(wrong, "- a\n").is_err(), "{wrong}");
        }
    }

    fn fragment_or_panic(name: &str) -> Fragment {
        fragment(name, "- a\n").unwrap()
    }

    #[test]
    fn a_fragment_holds_entries_only() {
        assert!(fragment("1.added.md", "- **A.** one\n  two\n\n- **B.** three\n").is_ok());
        for wrong in [
            "",
            "\n\n",
            "### Added\n\n- a\n",
            "plain words\n",
            "- a\nnot indented\n",
            "- a  \n",
        ] {
            assert!(fragment("1.added.md", wrong).is_err(), "{wrong:?}");
        }
        assert!(fragment("1.added.md", "- a\r\n  b\r\n").is_ok());
    }

    #[test]
    fn the_readme_is_no_fragment_and_every_problem_is_told() {
        let found =
            fragments(&[named(README, "# anything"), named("2.fixed.md", "- b\n")]).unwrap();
        assert_eq!(found.len(), 1);
        let problems = fragments(&[named("x.md", "- a\n"), named("3.fixed.md", "")]).unwrap_err();
        assert_eq!(problems.len(), 2, "{problems:?}");
    }

    #[test]
    fn a_release_orders_groups_then_issues() {
        let found = fragments(&[
            named("900.fixed.md", "- **F900.**\n"),
            named("1038.added.md", "- **A1038.**\n"),
            named("775.added.md", "- **A775.**\n"),
            named("1081.security.md", "- **S1081.**\n"),
            named("12.upgrading.md", "- **U12.**\n"),
        ])
        .unwrap();
        assert_eq!(
            body(&found),
            "### Upgrading\n\n- **U12.**\n\n### Added\n\n- **A775.**\n\n- **A1038.**\n\n\
             ### Fixed\n\n- **F900.**\n\n### Security\n\n- **S1081.**\n"
        );
    }

    const BEFORE: &str = "# Changelog\n\nIntro.\n\n## [Unreleased]\n\n## [0.4.0-alpha.1] - 2026-12-11\n\n### Added\n\n- old\n\n[Unreleased]: https://github.com/lasrod/assurance-forge/compare/0.4.0-alpha.1...main\n[0.4.0-alpha.1]: https://github.com/lasrod/assurance-forge/releases/tag/0.4.0-alpha.1\n";

    #[test]
    fn a_release_writes_its_section_and_references() {
        let found = fragments(&[named("1081.security.md", "- **S.** x\n  y\n")]).unwrap();
        let after = release(BEFORE, "0.4.0-alpha.2", "2026-12-20", &found).unwrap();
        assert_eq!(
            after,
            "# Changelog\n\nIntro.\n\n## [Unreleased]\n\n## [0.4.0-alpha.2] - 2026-12-20\n\n\
             ### Security\n\n- **S.** x\n  y\n\n## [0.4.0-alpha.1] - 2026-12-11\n\n### Added\n\n- old\n\n\
             [Unreleased]: https://github.com/lasrod/assurance-forge/compare/0.4.0-alpha.2...main\n\
             [0.4.0-alpha.2]: https://github.com/lasrod/assurance-forge/releases/tag/0.4.0-alpha.2\n\
             [0.4.0-alpha.1]: https://github.com/lasrod/assurance-forge/releases/tag/0.4.0-alpha.1\n"
        );
        assert!(unreleased_problems(&after).is_empty());
    }

    #[test]
    fn a_release_refuses_what_it_cannot_write_correctly() {
        let found = fragments(&[named("1.fixed.md", "- a\n")]).unwrap();
        assert!(release(BEFORE, "0.4.0-alpha.2", "2026-12-20", &[]).is_err());
        assert!(release(BEFORE, "0.4.0-alpha.2", "2026-02-30", &found).is_err());
        assert!(release(BEFORE, "v0.4.0-alpha.2", "2026-12-20", &found).is_err());
        assert!(release(BEFORE, "0.4.0-alpha.1", "2026-12-20", &found).is_err());
        let held = BEFORE.replace(
            "## [Unreleased]\n",
            "## [Unreleased]\n\n### Fixed\n\n- direct\n",
        );
        assert!(release(&held, "0.4.0-alpha.2", "2026-12-20", &found).is_err());
    }

    #[test]
    fn unreleased_must_hold_nothing() {
        assert!(unreleased_problems(BEFORE).is_empty());
        // A heading written with a space after it still counts, and a
        // missing one is a problem, not a pass.
        let spaced = BEFORE.replace("## [Unreleased]\n", "## [Unreleased] \n\n- direct\n");
        assert_eq!(unreleased_problems(&spaced).len(), 1);
        assert_eq!(unreleased_problems("# Changelog\n").len(), 1);
        let held = BEFORE.replace(
            "## [Unreleased]\n",
            "## [Unreleased]\n\n### Fixed\n\n- direct\n",
        );
        let problems = unreleased_problems(&held);
        assert_eq!(problems.len(), 1);
        assert!(problems[0].starts_with("CHANGELOG.md:7:"), "{problems:?}");
    }
}
