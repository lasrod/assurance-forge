//! What an undo and a redo say of the edit they are of (#2023), and what an
//! element's details say of a counter goal (#2018).
#![allow(clippy::panic)]

use af_api::Core;
use af_api::contract::{EditResult, OpenResult, TextField};
use af_layout::Style;

fn opened(name: &str) -> Core {
    let path = format!(
        "{}/../../testdata/sacm/{name}.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("{path}: {error}"));
    let mut core = Core::without_fonts(Style::default(), "en");
    assert!(matches!(core.open(&bytes), OpenResult::Opened { .. }));
    core
}

/// The revision an edit made, and the edit an undo or a redo was of.
fn applied(result: EditResult) -> (u32, Option<u32>) {
    match result {
        EditResult::Applied { revision, edit, .. } => (revision, edit),
        other => panic!("{other:?}"),
    }
}

#[test]
fn issue_2023_undo_and_redo_say_which_edit_they_are_of() {
    let mut core = opened("challenges");
    let (first, of) = applied(core.set_text("cg_complete", TextField::Statement, "One."));
    assert_eq!(of, None, "an edit is of no other");
    let (second, _) = applied(core.set_text("cg_complete", TextField::Statement, "Two."));
    // Each by the revision it was first made at, however many came since.
    assert_eq!(applied(core.undo()).1, Some(second));
    assert_eq!(applied(core.undo()).1, Some(first));
    assert_eq!(applied(core.redo()).1, Some(first));
    assert_eq!(applied(core.undo()).1, Some(first));
}

#[test]
fn issue_2018_a_goal_that_challenges_is_said_to_be_a_counter_goal() {
    let core = opened("challenges");
    let counter = |id: &str| {
        core.element(id)
            .unwrap_or_else(|| panic!("no {id}"))
            .counter
    };
    assert!(counter("cg_complete"));
    let claim = core
        .outline()
        .and_then(|rows| rows.rows.first().map(|row| row.id.clone()))
        .unwrap_or_else(|| panic!("a top goal"));
    assert!(!counter(&claim));
}
