//! DE4 of docs/security/threat-model.md: an action or a reusable workflow a
//! GitHub workflow uses is named by the commit it is at, never by a tag or a
//! branch, which its owner can move to other code. The Scorecard job reports
//! one that is not, and passes all the same; this fails.

use std::path::Path;

/// What each `uses:` of a workflow names, with its line. The workflows are
/// read line by line, as they are written here: a key and its value on one
/// line.
fn uses(text: &str) -> Vec<(usize, &str)> {
    text.lines()
        .enumerate()
        .filter_map(|(at, line)| {
            let line = line.trim_start();
            let line = line.strip_prefix("- ").unwrap_or(line).trim_start();
            let value = line
                .strip_prefix("uses:")
                .or_else(|| line.strip_prefix("\"uses\":"))
                .or_else(|| line.strip_prefix("'uses':"))?;
            let value = value.split(" #").next().unwrap_or_default().trim();
            Some((at + 1, value.trim_matches(['"', '\''])))
        })
        .collect()
}

/// The lines that have a `uses` key in any spelling: quoted, with a space
/// before its colon, or inside braces. One `uses` does not read is found here.
fn has_uses(text: &str) -> Vec<usize> {
    text.lines()
        .enumerate()
        .filter(|(_, line)| !line.trim_start().starts_with('#'))
        .filter(|(_, line)| {
            line.match_indices("uses").any(|(at, word)| {
                let before = line[..at].chars().next_back();
                let after = line[at + word.len()..].trim_start_matches(['"', '\'']);
                !before.is_some_and(|c| c.is_alphanumeric() || c == '_' || c == '-')
                    && after.trim_start().starts_with(':')
            })
        })
        .map(|(at, _)| at + 1)
        .collect()
}

/// Whether `name` ends with a whole commit, or is a workflow of this
/// repository, which is read here itself. An action of the repository is not
/// pinned: what it uses in turn is not read.
fn is_pinned(name: &str) -> bool {
    name.strip_prefix("./.github/workflows/")
        .is_some_and(|file| !file.contains('/'))
        || name.rsplit_once('@').is_some_and(|(action, commit)| {
            !action.is_empty()
                && commit.len() == 40
                && commit.bytes().all(|byte| byte.is_ascii_hexdigit())
        })
}

#[test]
fn every_action_a_workflow_uses_is_pinned_to_a_commit() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.github/workflows");
    let mut read = 0;
    let mut loose = Vec::new();
    for entry in std::fs::read_dir(&folder).expect("the workflows") {
        let path = entry.expect("a workflow").path();
        let text = std::fs::read_to_string(&path).expect("a workflow's text");
        let found = uses(&text);
        // One written in a way `uses` does not read is not passed over.
        let lines: Vec<usize> = found.iter().map(|(line, _)| *line).collect();
        assert_eq!(
            lines,
            has_uses(&text),
            "{}: a `uses` not read",
            path.display()
        );
        read += found.len();
        for (line, name) in found {
            if !is_pinned(name) {
                loose.push(format!("{}:{line}: {name}", path.display()));
            }
        }
    }
    assert!(read > 50, "only {read} uses read");
    assert!(
        loose.is_empty(),
        "not pinned to a commit:\n{}",
        loose.join("\n")
    );
}

#[test]
fn an_action_named_by_a_tag_or_a_branch_is_not_pinned() {
    let commit = "3d3c42e5aac5ba805825da76410c181273ba90b1";
    let text = format!(
        "      - uses: actions/checkout@{commit} # v7.0.1\n        uses: \"a/b/.github/workflows/c.yml@{commit}\"\n      - uses: ./.github/workflows/own.yml\n"
    );
    let found = uses(&text);
    assert_eq!(found.len(), 3, "{found:?}");
    assert!(found.iter().all(|(_, name)| is_pinned(name)), "{found:?}");
    for loose in [
        "actions/checkout@v7",
        "actions/checkout@main",
        "actions/checkout@3d3c42e",
        "actions/checkout",
        "docker://alpine:3.22",
        "./.github/actions/own",
        "./.github/workflows/../actions/own",
        "@3d3c42e5aac5ba805825da76410c181273ba90b1",
    ] {
        assert!(!is_pinned(loose), "{loose}");
    }
}

#[test]
fn a_uses_in_another_spelling_is_found() {
    for line in [
        "      - uses : actions/checkout@v7",
        "      - {uses: actions/checkout@v7}",
        "      - {\"uses\": \"actions/checkout@v7\"}",
        "      - 'uses' : actions/checkout@v7",
    ] {
        assert_eq!(has_uses(line), [1], "{line}");
        assert!(uses(line).is_empty(), "{line}");
    }
    assert!(has_uses("# uses: a/b@v1\n      - run: echo this uses nothing").is_empty());
}
