//! A search of the open case, as the interface asks for it (#1918).

use af_api::Core;
use af_api::contract::{
    EditResult, FindFilters, FindGroupKind, FindNotSearched, FindState, Found, OpenResult,
    TextField,
};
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
    core.find(typed, 50, &FindFilters::default(), None)
        .unwrap_or_else(|| panic!("open"))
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
            .find("a", 1, &FindFilters::default(), None)
            .is_none()
    );
}

/// The filters and the counts pass through the contract as `af-find` has them.
#[test]
fn a_filter_narrows_and_each_value_says_what_it_gives() {
    let core = opened("demo/braking/braking.sacm");
    let g7 = find(&core, "G7").groups[0].hits[0].id.clone();
    let filters = FindFilters {
        states: vec![FindState::Undeveloped],
        under: vec![g7.clone()],
        ..FindFilters::default()
    };
    let found = core
        .find("", 50, &filters, None)
        .unwrap_or_else(|| panic!("open"));
    assert_eq!(found.groups.len(), 1);
    assert_eq!(found.groups[0].kind, FindGroupKind::Filtered);
    let named: Vec<&str> = found.groups[0]
        .hits
        .iter()
        .map(|hit| hit.identifier.as_str())
        .collect();
    assert_eq!(named, ["G9"]);
    assert!(found.unfiltered.is_empty() && found.gone.is_empty());
    let state = found
        .lists
        .states
        .iter()
        .find(|offered| offered.state == FindState::Undeveloped);
    assert_eq!(state.map(|offered| offered.count), Some(1));
    assert_eq!(found.lists.under.len(), 1);
    assert_eq!(found.lists.under[0].element.id, g7);

    // The element selected is counted, chosen or not.
    let near = core
        .find("", 50, &FindFilters::default(), Some(&g7))
        .unwrap_or_else(|| panic!("open"));
    assert!(near.groups.is_empty());
    assert!(near.lists.under[0].count > 1);
}
