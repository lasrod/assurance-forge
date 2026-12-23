//! The braking demonstration (`testdata/demo/braking`) is the example the
//! application opens, with documents that can be read in place of the
//! example's web addresses. After a change to the example, or to the change
//! file, `AF_UPDATE_DEMO=1` writes both again.

use std::path::PathBuf;

const CASE: &str = "demo/braking/braking.sacm";
const CHANGES: &str = "demo/braking/baseline-4.3.changes.json";
const ADDRESS: &str = "https://example.org/braking/";

fn path(name: &str) -> PathBuf {
    PathBuf::from(format!(
        "{}/../../testdata/{name}",
        env!("CARGO_MANIFEST_DIR")
    ))
}

fn text(name: &str) -> String {
    std::fs::read_to_string(path(name))
        .unwrap_or_else(|error| panic!("{name}: {error}"))
        .replace("\r\n", "\n")
}

/// What follows each web address of the example: a document and its part.
fn cited(example: &str) -> Vec<(String, String)> {
    example
        .split(ADDRESS)
        .skip(1)
        .map(|rest| {
            let address = rest.split('"').next().unwrap_or_default();
            let (document, part) = address
                .split_once('#')
                .unwrap_or_else(|| panic!("{address} names no part"));
            (document.to_owned(), part.to_owned())
        })
        .collect()
}

#[test]
fn the_demonstration_is_the_example_with_documents_to_read() {
    let example = text("sacm/assurance-forge-braking-example.sacm.xmi");
    let mut case = example.clone();
    for (document, _) in cited(&example) {
        case = case.replace(
            &format!("{ADDRESS}{document}#"),
            &format!("reports/{document}.md#"),
        );
    }
    let changes = text("changes/braking-baseline-4.3.changes.json");
    if std::env::var_os("AF_UPDATE_DEMO").is_some() {
        for (name, content) in [(CASE, &case), (CHANGES, &changes)] {
            std::fs::write(path(name), content).unwrap_or_else(|error| panic!("{name}: {error}"));
        }
    }
    assert!(text(CASE) == case, "{CASE}: run with AF_UPDATE_DEMO=1");
    assert!(
        text(CHANGES) == changes,
        "{CHANGES}: run with AF_UPDATE_DEMO=1"
    );
}

#[test]
fn every_part_the_case_cites_is_in_its_document() {
    let cited = cited(&text("sacm/assurance-forge-braking-example.sacm.xmi"));
    assert_eq!(cited.len(), 16);
    for (document, part) in cited {
        let report = text(&format!("demo/braking/reports/{document}.md"));
        let heading = format!("## {}", part.replace('-', " "));
        assert!(
            report.lines().any(|line| {
                line.split(':')
                    .next()
                    .is_some_and(|start| start.eq_ignore_ascii_case(&heading))
            }),
            "{document} has no {part}"
        );
        assert!(
            report.contains("Invented for a demonstration."),
            "{document}"
        );
    }
}
