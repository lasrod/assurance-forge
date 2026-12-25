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

/// Whether `name` is of the repository itself, or ends with a whole commit.
fn is_pinned(name: &str) -> bool {
    name.starts_with("./")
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
        let named = text
            .lines()
            .filter(|line| !line.trim_start().starts_with('#') && line.contains("uses:"))
            .count();
        assert_eq!(found.len(), named, "{}: a `uses:` not read", path.display());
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
        "      - uses: actions/checkout@{commit} # v7.0.1\n        uses: \"a/b/.github/workflows/c.yml@{commit}\"\n      - uses: ./.github/actions/own\n"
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
        "@3d3c42e5aac5ba805825da76410c181273ba90b1",
    ] {
        assert!(!is_pinned(loose), "{loose}");
    }
}
