//! A search of the open case, as the interface asks for it (#1918).

use af_api::Core;
use af_api::contract::{
    EditResult, FindConnectedTo, FindFilters, FindGroupKind, FindItemKind, FindKind,
    FindNotSearched, FindProblem, FindProblems, FindRelation, FindStanding, FindState, FindThings,
    Found, OpenResult, ProblemSeverity, ReviewResult, TextField,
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

fn looked(found: &Found, what: FindThings) -> u32 {
    let of = found.looked.iter().find(|looked| looked.what == what);
    of.map_or(0, |looked| looked.count)
}

#[test]
fn a_search_says_what_it_found_and_what_it_did_not_look_through() {
    let core = opened("demo/braking/braking.sacm");
    let found = find(&core, "sensor failure");
    assert_eq!(found.revision, core.revision());
    assert_eq!(found.groups[0].kind, FindGroupKind::SomeWords);
    assert_eq!(found.groups[0].hits[0].identifier, "C3");
    assert_eq!(looked(&found, FindThings::Elements), 55);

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
    assert!(long.looked.is_empty() && long.not_searched.is_empty());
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

/// The core has no words for a problem: it searches those the interface hands
/// in, and says it did not until it has them for the case as it is.
#[test]
fn problems_are_found_by_the_words_handed_in_while_they_are_of_the_case_as_it_is() {
    let mut core = opened("demo/braking/braking.sacm");
    assert!(
        find(&core, "zz")
            .not_searched
            .contains(&FindNotSearched::Problems)
    );
    let g9 = find(&core, "G9").groups[0].hits[0].id.clone();
    core.find_in_problems(FindProblems {
        revision: core.revision(),
        problems: vec![FindProblem {
            place: 7,
            code: "AF-GSN-001".into(),
            severity: ProblemSeverity::Warning,
            text: "G9 を支えるものがありません".into(),
            elements: vec![g9.clone()],
        }],
    });
    for typed in ["af-gsn-001", "支える"] {
        let found = find(&core, typed);
        assert!(!found.not_searched.contains(&FindNotSearched::Problems));
        assert_eq!(looked(&found, FindThings::Problems), 1);
        let hits = found.groups.iter().flat_map(|group| &group.hits);
        let of_problems: Vec<_> = hits
            .filter(|hit| hit.kind == FindKind::Item(FindItemKind::Problem))
            .collect();
        assert_eq!(of_problems.len(), 1, "{typed}");
        assert_eq!(of_problems[0].id, "7");
        assert_eq!(of_problems[0].on[0].id, g9);
        assert_eq!(of_problems[0].standing, Some(FindStanding::Warning));
    }
    let edited = core.set_text(&g9, TextField::Statement, "Other");
    assert!(matches!(edited, EditResult::Applied { .. }), "setup");
    let found = find(&core, "af-gsn-001");
    assert!(found.groups.is_empty());
    assert!(found.not_searched.contains(&FindNotSearched::Problems));
}

/// A problem is called by its sentence, which without its start may name another
/// thing: "Context C1 is marked defeated", of a line to C1.
#[test]
fn a_problem_is_shown_from_the_start_of_its_sentence() {
    let mut core = opened("demo/braking/braking.sacm");
    let g9 = find(&core, "G9").groups[0].hits[0].id.clone();
    let text =
        "The line from Goal G1 to Context C1 is marked defeated, but no challenge targets it.";
    core.find_in_problems(FindProblems {
        revision: core.revision(),
        problems: vec![FindProblem {
            place: 0,
            code: "AF-GSN-001".into(),
            severity: ProblemSeverity::Warning,
            text: text.into(),
            elements: vec![g9],
        }],
    });
    let found = find(&core, "targets");
    let mut hits = found.groups.iter().flat_map(|group| &group.hits);
    let problem = hits
        .find(|hit| hit.kind == FindKind::Item(FindItemKind::Problem))
        .expect("the problem is found");
    let excerpt = problem.excerpt.as_ref().expect("its sentence is shown");
    let shown: String = excerpt
        .pieces
        .iter()
        .map(|piece| piece.text.as_str())
        .collect();
    assert_eq!((excerpt.starts_late, shown.as_str()), (false, text));
}

fn of_kind(found: &Found, kind: FindItemKind) -> Vec<(&str, Option<FindStanding>)> {
    let hits = found.groups.iter().flat_map(|group| &group.hits);
    hits.filter(|hit| hit.kind == FindKind::Item(kind))
        .map(|hit| (hit.identifier.as_str(), hit.standing))
        .collect()
}

/// The review changes at a revision of its own: a search follows it, and shows
/// how each finding and proposal stands.
#[test]
fn findings_and_proposals_are_found_as_the_review_changes() {
    let mut core = opened("demo/braking/braking.sacm");
    let g9 = find(&core, "G9").groups[0].hits[0].id.clone();
    assert!(find(&core, "aquaplaning").groups.is_empty());
    let guideline = ["CL.1".to_owned()];
    let filed = core.file_finding(&g9, &guideline, "Ignores aquaplaning.", None, None, 1.0);
    assert!(matches!(filed, ReviewResult::Done { .. }), "{filed:?}");
    let found = find(&core, "aquaplaning");
    let open = [("F1", Some(FindStanding::Open))];
    assert_eq!(of_kind(&found, FindItemKind::Finding), open);
    assert_eq!(found.groups[0].hits[0].on[0].identifier, "G9");
    assert_eq!(looked(&found, FindThings::Findings), 1);
    assert_eq!(found.revision, core.revision());

    core.resolve_finding("F1", None, None, Some("Shown on the skidpad."), 2.0);
    let found = find(&core, "skidpad");
    let resolved = [("F1", Some(FindStanding::Resolved))];
    assert_eq!(of_kind(&found, FindItemKind::Finding), resolved);

    core.start_proposal(None, None, 3.0);
    let text = "SG3 is met on standing water.";
    core.set_text(&g9, TextField::Statement, text);
    core.close_proposal(4.0);
    let found = find(&core, "standing water");
    let proposed = [("P1", Some(FindStanding::Open))];
    assert_eq!(of_kind(&found, FindItemKind::Proposal), proposed);
    // The case has it not yet.
    assert_eq!(found.groups[0].count, 1);
    core.reject_proposal("P1", None, Some("Out of scope."), 5.0);
    let found = find(&core, "standing water");
    let rejected = [("P1", Some(FindStanding::Rejected))];
    assert_eq!(of_kind(&found, FindItemKind::Proposal), rejected);
}

/// Measures the first search after a change of the review, which reads
/// everything again: `cargo test --release -p af-api --test find -- --ignored`.
#[test]
#[ignore = "a measurement"]
fn measure_the_first_search_of_a_large_case() {
    let path = std::env::var("AF_FIND_CASE").unwrap_or_else(|_| panic!("AF_FIND_CASE"));
    let bytes = std::fs::read(path).unwrap_or_else(|error| panic!("{error}"));
    let mut core = Core::without_fonts(Style::default(), "en");
    core.open(&bytes);
    for typed in ["system", "system", "failure", "after"] {
        if typed == "after" {
            let revision = core.revision();
            core.find_in_problems(FindProblems {
                revision,
                problems: Vec::new(),
            });
        }
        let start = std::time::Instant::now();
        let found = find(&core, typed);
        println!("{typed}: {:?} {}", start.elapsed(), found.groups.len());
    }
}

#[test]
fn a_result_says_how_many_connections_it_has_and_they_are_what_the_case_draws() {
    let mut core = opened("demo/braking/braking.sacm");
    let hit = find(&core, "G6").groups[0].hits[0].clone();
    let connections = core.connections(&hit.id).unwrap_or_else(|| panic!("open"));
    let counted: Vec<_> = hit
        .connected
        .iter()
        .map(|each| (each.relation, each.count as usize))
        .collect();
    let listed: Vec<_> = connections
        .iter()
        .map(|each| (each.relation, each.to.len()))
        .collect();
    assert_eq!(counted, listed);
    assert_eq!(listed[0], (FindRelation::ChallengedBy, 1));
    let challenge = &connections[0].to[0];
    assert!(challenge.is_defeated);
    let FindConnectedTo::Element { identifier, .. } = &challenge.to else {
        panic!("{challenge:?}");
    };
    assert_eq!(identifier, "CG1");

    let goal = find(&core, "Sn4").groups[0].hits[0].id.clone();
    let edited = core.remove(&goal, core.revision());
    assert!(
        matches!(edited, EditResult::Applied { .. }),
        "setup: {edited:?}"
    );
    let after = core.connections(&hit.id).unwrap_or_else(|| panic!("open"));
    assert!(
        after
            .iter()
            .all(|each| each.relation != FindRelation::SupportedBy)
    );
    assert_eq!(core.connections(&goal), Some(Vec::new()));
}
