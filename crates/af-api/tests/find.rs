//! A search of the open case, as the interface asks for it (#1918).

use af_api::Core;
use af_api::contract::{EditResult, FindGroupKind, FindNotSearched, Found, OpenResult, TextField};
use af_layout::Style;

fn opened(name: &str) -> Core {
    let path = format!("{}/../../testdata/{name}", env!("CARGO_MANIFEST_DIR"));
    let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"));
    let mut core = Core::without_fonts(Style::default(), "en");
    assert!(
        matches!(core.open(&bytes), OpenResult::Opened { .. }),
        "setup: {name}"
    );
    core
}

fn find(core: &Core, typed: &str) -> Found {
    core.find(typed, 50).unwrap_or_else(|| panic!("open"))
}

#[test]
fn a_search_says_what_it_found_and_what_it_did_not_look_through() {
    let core = opened("demo/braking/braking.sacm");
    let found = find(&core, "sensor failure");
    assert_eq!(found.revision, core.revision());
    assert_eq!(found.groups[0].kind, FindGroupKind::SomeWords);
    assert_eq!(found.groups[0].hits[0].identifier, "C3");
    assert_eq!(found.elements, 55);

    let nothing = find(&core, "cybersecurity");
    assert!(nothing.groups.is_empty());
    assert_eq!(nothing.nowhere, ["cybersecurity"]);
    assert!(
        nothing
            .not_searched
            .contains(&FindNotSearched::LinkedContents)
    );

    let long = find(&core, &"a".repeat(301));
    assert!(long.too_long && long.groups.is_empty());
    assert_eq!(long.longest, 300);
    assert!(long.elements == 0 && long.searched.is_empty() && long.not_searched.is_empty());
}

#[test]
fn a_search_follows_an_edit_and_its_undo() {
    let mut core = opened("demo/braking/braking.sacm");
    let id = find(&core, "G9").groups[0].hits[0].id.clone();
    assert!(find(&core, "aquaplaning").groups.is_empty());
    let text = "SG3 is met when aquaplaning.";
    let edited = core.set_text(&id, TextField::Statement, text);
    assert!(
        matches!(edited, EditResult::Applied { .. }),
        "setup: {edited:?}"
    );
    assert_eq!(find(&core, "aquaplaning").groups[0].hits[0].id, id);
    core.undo();
    assert!(find(&core, "aquaplaning").groups.is_empty());
}

#[test]
fn a_search_shows_the_language_read() {
    let mut core = opened("demo/braking/braking.sacm");
    let shown = |core: &Core| {
        let found = find(core, "FR-118");
        // What mentions the report: its own name is in English alone.
        let mentions = found
            .groups
            .iter()
            .find(|group| group.kind == FindGroupKind::AllWords);
        let excerpt = mentions.and_then(|group| group.hits[0].excerpt.clone());
        excerpt.and_then(|excerpt| excerpt.language)
    };
    assert_eq!(shown(&core).as_deref(), Some("en"));
    core.set_language("ja");
    assert_eq!(shown(&core).as_deref(), Some("ja"));
}

#[test]
fn nothing_open_is_not_nothing_found() {
    assert!(
        Core::without_fonts(Style::default(), "en")
            .find("a", 1)
            .is_none()
    );
}
