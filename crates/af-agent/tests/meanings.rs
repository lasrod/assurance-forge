//! What each code means to an agent (MF15; found trying af-mcp with Claude
//! Code, G3): every code an agent can meet has a meaning, and the meaning
//! is added beside the code without touching anything else.

use af_agent::{Refusal, explain, meaning, refusal_meaning};
use serde_json::json;

/// The families of codes an agent meets: af-mcp's own, the review's and its
/// report's, and the problems. Edits, glossary edits and recovery are the
/// interface's alone. AF-VIEW-007 is no longer sent (af-gsn's `Code`).
const FAMILIES: [&str; 7] = ["MCP", "REVIEW", "REPORT", "GSN", "REG", "GLOS", "VIEW"];
const RETIRED: [&str; 1] = ["AF-VIEW-007"];

/// Every `AF-<family>-<number>` written in the crates' sources.
fn codes_in_the_sources() -> std::collections::BTreeSet<String> {
    let crates = format!("{}/..", env!("CARGO_MANIFEST_DIR"));
    let mut found = std::collections::BTreeSet::new();
    let mut folders = vec![std::path::PathBuf::from(crates)];
    while let Some(folder) = folders.pop() {
        let Ok(entries) = std::fs::read_dir(&folder) else {
            continue;
        };
        for entry in entries.filter_map(Result::ok) {
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().into_owned();
            if path.is_dir() {
                if name != "target" && name != "tests" {
                    folders.push(path);
                }
            } else if name.ends_with(".rs") {
                let text = std::fs::read_to_string(&path).unwrap_or_default();
                for (at, _) in text.match_indices("\"AF-") {
                    let rest = &text[at + 1..];
                    let code: String = rest
                        .chars()
                        .take_while(|c| c.is_ascii_alphanumeric() || *c == '-')
                        .collect();
                    let mut parts = code.split('-');
                    let (Some("AF"), Some(family), Some(number)) =
                        (parts.next(), parts.next(), parts.next())
                    else {
                        continue;
                    };
                    if FAMILIES.contains(&family)
                        && number.len() == 3
                        && number.chars().all(|c| c.is_ascii_digit())
                        && parts.next().is_none()
                    {
                        found.insert(code);
                    }
                }
            }
        }
    }
    found
}

#[test]
fn every_code_an_agent_can_meet_has_a_meaning() {
    let codes = codes_in_the_sources();
    // The scan finds them: af-mcp's, the review's and the problems'.
    for known in ["AF-MCP-016", "AF-REVIEW-025", "AF-REPORT-002", "AF-GSN-004"] {
        assert!(codes.contains(known), "{known} not found: {codes:?}");
    }
    let without: Vec<&String> = codes
        .iter()
        .filter(|code| !RETIRED.contains(&code.as_str()) && meaning(code).is_none())
        .collect();
    assert!(without.is_empty(), "no meaning: {without:?}");
    assert!(meaning("AF-SAVE-005").is_some(), "af-mcp's save");
    // Each is said once, as a sentence.
    for (index, (code, said)) in af_agent::meanings::MEANINGS.iter().enumerate() {
        assert!(
            af_agent::meanings::MEANINGS[index + 1..]
                .iter()
                .all(|(other, _)| other != code),
            "{code} twice"
        );
        assert!(said.ends_with('.'), "{code}");
    }
}

#[test]
fn a_meaning_is_added_beside_each_code_and_nothing_else_changes() {
    let mut answer = json!({
        "rows": [
            { "code": "AF-GSN-004", "elements": ["G1", "C1"] },
            { "code": "NOT-A-CODE-1", "elements": [] },
            { "code": "AF-GSN-010", "meaning": "kept" }
        ],
        "packet": { "data_packages": [ { "reason": { "code": "AF-REVIEW-020", "arguments": [] } } ] },
        "statement": "AF-GSN-004",
        "text": { "words": "code" }
    });
    explain(&mut answer);
    assert_eq!(
        answer["rows"][0]["meaning"],
        meaning("AF-GSN-004").unwrap_or_default()
    );
    assert!(answer["rows"][1].get("meaning").is_none());
    assert_eq!(answer["rows"][2]["meaning"], "kept");
    assert_eq!(
        answer["packet"]["data_packages"][0]["reason"]["meaning"],
        meaning("AF-REVIEW-020").unwrap_or_default()
    );
    // A case's text that reads like a code is left as it is.
    assert_eq!(answer["statement"], "AF-GSN-004");
    assert_eq!(answer["text"], json!({ "words": "code" }));
}

#[test]
fn a_refusal_means_its_code_and_the_code_it_carries() {
    let opened = Refusal::new(
        "AF-MCP-003",
        vec![
            "brake.review.json".to_owned(),
            "AF-REPORT-002".to_owned(),
            "3".to_owned(),
        ],
    );
    let said = refusal_meaning(&opened).unwrap_or_default();
    assert!(
        said.starts_with(meaning("AF-MCP-003").unwrap_or_default()),
        "{said}"
    );
    assert!(said.contains("AF-REPORT-002: "), "{said}");
    assert!(refusal_meaning(&Refusal::new("NOT-A-CODE-1", Vec::new())).is_none());
}
