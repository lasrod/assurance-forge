//! `docs/engineering/decisions.md` finds every series of decisions (#1494):
//! each range is the one its page holds, and each table of decisions in the
//! plans, the architecture and the security pages is there.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

const INDEX: &str = "docs/engineering/decisions.md";

fn docs() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs")
}

/// `CA-12` as `CA-` and 12.
fn id(text: &str) -> Option<(String, u32)> {
    let text = text.trim().trim_matches('*');
    let at = text.find(|c: char| c.is_ascii_digit())?;
    let (letters, number) = text.split_at(at);
    let name = letters.trim_end_matches('-');
    let known = (1..=3).contains(&name.len()) && name.chars().all(|c| c.is_ascii_uppercase());
    known.then_some(())?;
    Some((letters.to_owned(), number.parse().ok()?))
}

fn cells(line: &str) -> Vec<&str> {
    line.trim().trim_matches('|').split(" | ").collect()
}

/// The ids a page's tables and headings give, by their letters; with
/// `decisions`, only those of a table whose header says it holds decisions.
fn given(text: &str, decisions: bool) -> BTreeMap<String, BTreeSet<u32>> {
    let mut found: BTreeMap<String, BTreeSet<u32>> = BTreeMap::new();
    let mut header: Option<bool> = None;
    for line in text.lines() {
        let first = if line.starts_with('|') {
            let cells = cells(line);
            if header.is_none() {
                header = Some(cells.iter().take(3).any(|cell| cell.contains("Decision")));
                continue;
            }
            if decisions && header == Some(false) {
                continue;
            }
            cells[0]
        } else {
            header = None;
            if decisions {
                continue;
            }
            let line = line.trim_start_matches(['#', '-', '*', ' ']);
            line.split(['.', ':', ' ', '*']).next().unwrap_or_default()
        };
        if let Some((letters, number)) = id(first) {
            found.entry(letters).or_default().insert(number);
        }
    }
    found
}

/// Each row of the index: the page, the letters and the last number.
fn indexed(index: &str) -> BTreeMap<(String, String), u32> {
    let mut rows = BTreeMap::new();
    for line in index.lines().filter(|line| line.starts_with('|')) {
        let cells = cells(line);
        let Some((first, last)) = cells[0].split_once(" to ") else {
            continue;
        };
        let (letters, one) = id(first).unwrap_or_else(|| panic!("{INDEX}: {first}"));
        let (same, last) = id(last).unwrap_or_else(|| panic!("{INDEX}: {last}"));
        assert_eq!((one, &same), (1, &letters), "{INDEX}: {}", cells[0]);
        let page = cells[1]
            .split_once("](../")
            .and_then(|(_, rest)| rest.split_once(')'))
            .unwrap_or_else(|| panic!("{INDEX}: {} links no page", cells[0]))
            .0;
        rows.insert((page.to_owned(), letters), last);
    }
    rows
}

#[test]
fn every_series_of_decisions_is_in_the_index_with_its_range() {
    let index = std::fs::read_to_string(docs().join("engineering/decisions.md")).expect(INDEX);
    let rows = indexed(&index);
    assert!(rows.len() > 40, "setup: {} rows read", rows.len());
    let mut wrong = Vec::new();
    for ((page, letters), last) in &rows {
        let text = std::fs::read_to_string(docs().join(page))
            .unwrap_or_else(|error| panic!("{INDEX}: {page}: {error}"));
        let has = given(&text, false).remove(letters).unwrap_or_default();
        let missing: Vec<u32> = (1..=*last).filter(|number| !has.contains(number)).collect();
        if !missing.is_empty() {
            wrong.push(format!("{page} gives no {letters}{missing:?}"));
        }
        if let Some(newest) = given(&text, true)
            .get(letters)
            .and_then(BTreeSet::last)
            .filter(|&newest| newest > last)
        {
            wrong.push(format!("{page} goes on to {letters}{newest}"));
        }
    }
    for folder in ["architecture", "roadmap", "security"] {
        for entry in std::fs::read_dir(docs().join(folder)).expect(folder) {
            let path = entry.expect("a page").path();
            if path.extension().is_none_or(|extension| extension != "md") {
                continue;
            }
            let page = format!(
                "{folder}/{}",
                path.file_name().unwrap_or_default().to_string_lossy()
            );
            let text = std::fs::read_to_string(&path).expect("a page's text");
            for letters in given(&text, true).into_keys() {
                if !rows.contains_key(&(page.clone(), letters.clone())) {
                    wrong.push(format!("{page}: {letters}1 and on are not in the index"));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{INDEX}:\n{}", wrong.join("\n"));
}

#[test]
fn a_table_of_decisions_is_told_from_another() {
    let page = "| | Decision |\n|---|---|\n| AB1 | x |\n| **AB2** | y |\n\n| Goal | Done |\n|---|---|\n| G1 | z |\n### AB3. A heading\n";
    let of = |decisions| {
        given(page, decisions)
            .into_iter()
            .map(|(letters, numbers)| (letters, numbers.len()))
            .collect::<Vec<_>>()
    };
    assert_eq!(of(true), [("AB".to_owned(), 2)]);
    assert_eq!(of(false), [("AB".to_owned(), 3), ("G".to_owned(), 1)]);
}
