//! The files a case cites by `href`, as the core lists them and holds what
//! the shells hand in (`docs/roadmap/modular-files.md`, SF-1): nothing is
//! read until a shell hands in bytes, which the user chose to read; each
//! opening of a case starts again with nothing read; a file the case does
//! not cite, or cites by an absolute reference, is refused.

use af_api::Core;
use af_api::contract::{LinkResult, LinkedFile, LinkedState, OpenResult};
use af_layout::Style;

fn sample(name: &str) -> Vec<u8> {
    let path = format!("{}/../../testdata/sacm/{name}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"))
}

fn opened(name: &str) -> Core {
    let mut core = Core::without_fonts(Style::default(), "en");
    assert!(
        matches!(core.open(&sample(name)), OpenResult::Opened { .. }),
        "setup: {name}"
    );
    core
}

/// Each file's document part, its citations, state and code.
fn states(core: &Core) -> Vec<(String, u32, LinkedState, Option<String>)> {
    core.linked_files()
        .into_iter()
        .map(
            |LinkedFile {
                 document,
                 citations,
                 state,
                 code,
                 ..
             }| (document, citations, state, code),
        )
        .collect()
}

#[test]
fn a_case_lists_the_files_it_cites_each_unread_until_a_shell_hands_it_in() {
    let mut core = opened("linked-case.sacm.xmi");
    assert_eq!(
        states(&core),
        [
            (
                "linked-steering.sacm.xmi".to_owned(),
                6,
                LinkedState::Unread,
                None
            ),
            (
                "linked-absent.sacm.xmi".to_owned(),
                1,
                LinkedState::Unread,
                None
            ),
        ]
    );
    let read = core.link_file(
        "linked-steering.sacm.xmi",
        &sample("linked-steering.sacm.xmi"),
    );
    assert!(
        matches!(&read, LinkResult::Read { document, elements } if document == "linked-steering.sacm.xmi" && *elements > 0),
        "{read:?}"
    );
    assert!(core.link_failed("linked-absent.sacm.xmi", "AF-LINKED-001"));
    assert_eq!(
        states(&core),
        [
            (
                "linked-steering.sacm.xmi".to_owned(),
                6,
                LinkedState::Read,
                None
            ),
            (
                "linked-absent.sacm.xmi".to_owned(),
                1,
                LinkedState::Failed,
                Some("AF-LINKED-001".to_owned())
            ),
        ]
    );

    // Each opening asks again: nothing is kept from the last.
    assert!(matches!(
        core.open(&sample("linked-case.sacm.xmi")),
        OpenResult::Opened { .. }
    ));
    assert!(
        states(&core)
            .iter()
            .all(|(_, _, state, _)| *state == LinkedState::Unread)
    );
}

#[test]
fn bytes_that_are_not_sacm_are_refused_with_the_readers_code() {
    let mut core = opened("linked-case.sacm.xmi");
    let refused = core.link_file("linked-steering.sacm.xmi", b"not a case");
    let LinkResult::Refused { code, cause } = refused else {
        panic!("{refused:?}");
    };
    assert_eq!(code, "AF-LINKED-007");
    assert!(cause.is_some_and(|cause| cause.starts_with("SACM-")));
    let listed = core.linked_files();
    assert_eq!(listed[0].state, LinkedState::Failed);
    assert_eq!(listed[0].code.as_deref(), Some("AF-LINKED-007"));
}

#[test]
fn a_file_the_case_does_not_cite_is_refused_and_nothing_is_recorded() {
    let mut core = opened("linked-case.sacm.xmi");
    let refused = core.link_file("other.sacm.xmi", &sample("linked-steering.sacm.xmi"));
    assert_eq!(
        refused,
        LinkResult::Refused {
            code: "AF-LINKED-005".to_owned(),
            cause: None
        }
    );
    assert!(!core.link_failed("other.sacm.xmi", "AF-LINKED-001"));
    // Nor a code that is not a linked file's.
    assert!(!core.link_failed("linked-absent.sacm.xmi", "anything"));
    assert_eq!(core.linked_files().len(), 2);

    // Nothing open: nothing is cited.
    let mut empty = Core::without_fonts(Style::default(), "en");
    assert!(empty.linked_files().is_empty());
    assert!(matches!(
        empty.link_file("linked-steering.sacm.xmi", b""),
        LinkResult::Refused { code, .. } if code == "AF-LINKED-005"
    ));
}

#[test]
fn an_absolute_reference_is_listed_as_not_read_and_never_read() {
    let case = String::from_utf8(sample("linked-case.sacm.xmi"))
        .unwrap_or_default()
        .replace(
            "linked-absent.sacm.xmi#AG1",
            "https://example.org/absent.sacm.xmi#AG1",
        );
    let mut core = Core::without_fonts(Style::default(), "en");
    assert!(matches!(
        core.open(case.as_bytes()),
        OpenResult::Opened { .. }
    ));
    let listed = core.linked_files();
    let absolute = listed
        .iter()
        .find(|file| file.document.starts_with("https:"))
        .unwrap_or_else(|| panic!("{listed:?}"));
    assert_eq!(absolute.state, LinkedState::Failed);
    assert_eq!(absolute.code.as_deref(), Some("AF-LINKED-004"));
    assert!(matches!(
        core.link_file("https://example.org/absent.sacm.xmi", &sample("linked-steering.sacm.xmi")),
        LinkResult::Refused { code, .. } if code == "AF-LINKED-004"
    ));
}

#[test]
fn a_case_that_cites_no_file_lists_none() {
    let core = opened("sample.sacm.xmi");
    assert!(core.linked_files().is_empty());
}
