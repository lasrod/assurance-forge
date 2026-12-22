//! The guidance for people and agents stays one (#1494): `CLAUDE.md` takes in
//! `AGENTS.md` instead of repeating it, both stay short, and what the root's
//! pages link to in the repository is there.

use std::path::{Path, PathBuf};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read(path: &str) -> String {
    std::fs::read_to_string(root().join(path)).unwrap_or_else(|error| panic!("{path}: {error}"))
}

/// What the Markdown `text` links to.
fn links(text: &str) -> impl Iterator<Item = &str> {
    text.split("](")
        .skip(1)
        .filter_map(|rest| rest.split_once(')').map(|(link, _)| link))
}

/// A heading's anchor, as GitHub makes it.
fn anchor(heading: &str) -> String {
    heading
        .to_lowercase()
        .chars()
        .filter_map(|c| match c {
            ' ' => Some('-'),
            c if c.is_alphanumeric() || c == '-' || c == '_' => Some(c),
            _ => None,
        })
        .collect()
}

#[test]
fn claude_code_reads_the_shared_guide() {
    let claude = read("CLAUDE.md");
    assert_eq!(claude.lines().next(), Some("@AGENTS.md"));
    let shared = read("AGENTS.md");
    for line in claude.lines().filter(|line| line.len() > 40) {
        assert!(!shared.contains(line), "in both: {line}");
    }
    // Loaded into every session: what is long belongs in a page it links.
    assert!(shared.lines().count() + claude.lines().count() <= 140);
}

#[test]
fn what_the_roots_pages_link_to_is_there() {
    let mut followed = 0;
    for page in [
        "AGENTS.md",
        "CLAUDE.md",
        "CONTRIBUTING.md",
        "GOVERNANCE.md",
        "README.md",
        "ARCHITECTURE.md",
        "SECURITY.md",
        "SUPPORT.md",
    ] {
        let text = read(page);
        for link in links(&text) {
            if link.contains("://") || link.starts_with("mailto:") {
                continue;
            }
            let (file, heading) = link.split_once('#').unwrap_or((link, ""));
            let file = if file.is_empty() { page } else { file };
            let path = root().join(file);
            assert!(path.exists(), "{page}: {link} is not in the repository");
            followed += 1;
            if heading.is_empty() || !path.is_file() {
                continue;
            }
            assert!(
                read(file)
                    .lines()
                    .filter(|line| line.starts_with('#'))
                    .any(|line| anchor(line.trim_start_matches('#').trim()) == heading),
                "{page}: {link}: no such heading"
            );
        }
    }
    assert!(followed > 40, "setup: only {followed} links followed");
}
