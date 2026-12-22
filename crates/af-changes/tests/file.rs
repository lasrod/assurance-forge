//! The change file (WC5): read whole, or refused with the reason.

use af_changes::{Refusal, read};

fn file(inputs: &str) -> String {
    format!(
        r#"{{"format":"assurance-forge-changes","version":1,"name":"Baseline 4.3","inputs":[{inputs}]}}"#
    )
}

#[test]
fn a_file_is_read_with_the_space_around_its_texts_gone() {
    let text = r#"{"format":"assurance-forge-changes","version":1,"name":" Baseline 4.3 ","madeAt":"2027-02-09","tool":"ci",
        "inputs":[{"key":" unit ","version":" 4.3 ","note":" "},{"key":"制動","version":"C","note":"New"}]}"#;
    let read = |bytes: &[u8]| read(bytes).unwrap_or_else(|error| panic!("{error}"));
    let changes = read(text.as_bytes());
    assert_eq!(changes.name, "Baseline 4.3");
    assert_eq!(changes.made_at.as_deref(), Some("2027-02-09"));
    let inputs: Vec<(&str, &str, Option<&str>)> = changes
        .inputs
        .iter()
        .map(|input| {
            (
                input.key.as_str(),
                input.version.as_str(),
                input.note.as_deref(),
            )
        })
        .collect();
    assert_eq!(inputs, [("unit", "4.3", None), ("制動", "C", Some("New"))]);
    // As PowerShell writes it.
    let marked = [b"\xEF\xBB\xBF", text.as_bytes()].concat();
    assert_eq!(read(&marked), changes);
}

#[test]
fn each_file_that_cannot_be_trusted_is_refused_and_says_why() {
    let unit = r#"{"key":"unit","version":"4.3"}"#;
    let cases: Vec<(String, &str)> = vec![
        ("not json".to_owned(), "AF-CHANGE-002"),
        (file(r#"{"key":"unit"}"#), "AF-CHANGE-002"),
        // A version as a number would lose what 4.10 says.
        (file(r#"{"key":"unit","version":4.10}"#), "AF-CHANGE-002"),
        ("[]".to_owned(), "AF-CHANGE-002"),
        // A field twice says two things of one.
        (
            file(r#"{"key":"unit","version":"4.3","version":"4.2"}"#),
            "AF-CHANGE-002",
        ),
        (
            file(unit).replace("\"inputs\"", "\"inputs\":[],\"inputs\""),
            "AF-CHANGE-002",
        ),
        (r#"{"format":"sarif"}"#.to_owned(), "AF-CHANGE-003"),
        (
            file(unit).replace("\"version\":1", "\"version\":2"),
            "AF-CHANGE-004",
        ),
        (file(unit).replace("\"version\":1,", ""), "AF-CHANGE-004"),
        (file(unit).replace("Baseline 4.3", " "), "AF-CHANGE-005"),
        (file(""), "AF-CHANGE-006"),
        (file(r#"{"key":" ","version":"4.3"}"#), "AF-CHANGE-007"),
        (file(r#"{"key":"unit","version":""}"#), "AF-CHANGE-008"),
        (
            file(&format!(r#"{unit},{{"key":"unit ","version":"4.4"}}"#)),
            "AF-CHANGE-009",
        ),
    ];
    for (text, code) in cases {
        let refused = read(text.as_bytes()).err().map(|refusal| refusal.code());
        assert_eq!(refused, Some(code), "{text}");
    }
    let large = vec![b' '; af_changes::file::LARGEST + 1];
    assert_eq!(read(&large), Err(Refusal::TooLarge));
    assert_eq!(
        read(file(&format!("{unit},{unit}")).as_bytes()),
        Err(Refusal::KeyTwice {
            key: "unit".to_owned()
        })
    );
}
