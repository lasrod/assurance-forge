//! The web addresses a case's drawn text and locations hold (#1038, CS4 and
//! CS9 of `docs/roadmap/clickable-solutions.md`): the canvas's marks, and
//! what the desktop shell may open.

use af_api::Core;
use af_api::contract::{
    DiagramNode, EditResult, OpenResult, PatternBall, PatternUseAsk, PatternValue, TextRole,
};
use af_layout::{Fonts, Style};

fn testdata(path: &str) -> Vec<u8> {
    let path = format!("{}/../../testdata/{path}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"))
}

fn core() -> Core {
    let fonts = Fonts::new(
        testdata("fonts/IBMPlexSans-Regular.ttf"),
        testdata("fonts/IBMPlexSans-SemiBold.ttf"),
        testdata("fonts/AFTestSansJP-Regular.ttf"),
        testdata("fonts/AFTestSansJP-SemiBold.ttf"),
        testdata("fonts/IBMPlexMono-Regular.ttf"),
    )
    .unwrap_or_else(|error| panic!("setup: {error:?}"));
    let mut core = Core::new(fonts, Style::default(), "en");
    let opened = core.open(&testdata("sacm/links.sacm.xmi"));
    assert!(matches!(opened, OpenResult::Opened { .. }), "{opened:?}");
    core
}

fn node(core: &mut Core, id: &str) -> DiagramNode {
    let diagram = core.diagram().unwrap_or_else(|| panic!("a diagram"));
    diagram
        .diagram
        .nodes
        .into_iter()
        .find(|node| node.id == id)
        .unwrap_or_else(|| panic!("no node {id}"))
}

#[test]
fn an_address_in_a_statement_is_marked_on_the_line_that_draws_it() {
    let mut core = core();
    let goal = node(&mut core, "G1");
    assert!(!goal.links.is_empty(), "{goal:?}");
    assert!(
        goal.links
            .iter()
            .all(|mark| mark.address == "https://example.org/safety/plan" && mark.occurrence == 0)
    );
    // On a statement line, within it.
    for mark in &goal.links {
        let line = goal
            .text
            .iter()
            .find(|line| line.role == TextRole::Statement && line.baseline == mark.baseline)
            .unwrap_or_else(|| panic!("no line under {mark:?}"));
        assert!(
            mark.x >= line.x - 0.01 && mark.x + mark.width <= line.x + line.width + 0.01,
            "{mark:?} {line:?}"
        );
        assert!(mark.width > 0.0);
    }
    // In prose, the bracket and the stop are not the address's.
    let context = node(&mut core, "C1");
    assert!(
        context
            .links
            .iter()
            .all(|mark| mark.address == "https://www.iso.org/standard/68383.html"),
        "{context:?}"
    );
    assert!(!context.links.is_empty());
}

#[test]
fn an_address_that_wraps_is_a_mark_on_each_line_with_one_occurrence() {
    let mut core = core();
    let evidence = node(&mut core, "Sn5");
    let lines = evidence
        .text
        .iter()
        .filter(|line| line.role == TextRole::Statement)
        .count();
    assert!(lines >= 2, "the address must wrap: {evidence:?}");
    assert_eq!(evidence.links.len(), lines, "{evidence:?}");
    assert!(evidence.links.iter().all(|mark| mark.occurrence == 0));
    let baselines: Vec<f32> = evidence.links.iter().map(|mark| mark.baseline).collect();
    assert!(
        baselines.windows(2).all(|pair| pair[0] < pair[1]),
        "{baselines:?}"
    );
}

#[test]
fn a_node_with_no_address_has_no_marks() {
    let mut core = core();
    // Its location is a path, or runs something: nothing opens.
    assert!(node(&mut core, "Sn3").links.is_empty());
    assert!(node(&mut core, "Sn4").links.is_empty());
}

#[test]
fn issue_2019_a_solutions_identifier_is_the_one_web_address_it_is_at() {
    let mut core = core();
    let evidence = node(&mut core, "Sn1");
    let [mark] = evidence.links.as_slice() else {
        panic!("one mark: {evidence:?}");
    };
    let line = evidence
        .text
        .iter()
        .find(|line| line.role == TextRole::Identifier)
        .unwrap_or_else(|| panic!("an identifier: {evidence:?}"));
    assert_eq!(
        mark.address,
        "https://wiki.example.org/display/SAF/HIL-run-0412"
    );
    assert_eq!(
        (mark.x, mark.baseline, mark.width, mark.size),
        (line.x, line.baseline, line.width, line.size)
    );
    // Several addresses: nothing says which would open, so its menu alone does.
    assert!(node(&mut core, "Sn2").links.is_empty());
}

#[test]
fn the_addresses_a_case_holds_are_its_locations_and_drawn_texts() {
    let core = core();
    let addresses = core.addresses();
    for held in [
        "https://example.org/safety/plan",
        "https://www.iso.org/standard/68383.html",
        "https://wiki.example.org/display/SAF/HIL-run-0412",
        "https://ex.org/r/0412",
        "https://ex.org/r/0412/annex-b",
        "https://例え.jp/報告",
        "https://wiki.example.org/display/SAF/field-data-of-the-shuttle-fleet-collected-over-the-whole-of-2026",
    ] {
        assert!(
            addresses.iter().any(|address| address == held),
            "{held} in {addresses:?}"
        );
    }
    // A path and a script are not addresses.
    assert!(
        addresses.iter().all(|address| address.starts_with("http")),
        "{addresses:?}"
    );
    assert_eq!(addresses.len(), 7, "{addresses:?}");
}

#[test]
fn nothing_open_holds_no_address() {
    let core = Core::without_fonts(Style::default(), "en");
    assert!(core.addresses().is_empty());
}

/// Every address Element Properties lists for `ids` (each one's name and
/// statement, as `element` gives them) is one the case holds, so the shell
/// opens it (#1038, CS7 and CS9).
fn listed_are_held(core: &Core, ids: &[String]) {
    let held = core.addresses();
    for id in ids {
        let details = core.element(id).unwrap_or_else(|| panic!("{id} is read"));
        for text in details.name.iter().chain(&details.statement) {
            for range in af_weblink::candidates(text) {
                assert!(
                    held.iter().any(|address| *address == text[range.clone()]),
                    "{id}: {} not in {held:?}",
                    &text[range]
                );
            }
        }
    }
}

#[test]
fn an_address_in_a_patterns_copy_is_held_whether_or_not_the_copy_is_shown() {
    let mut core = core();
    assert!(matches!(
        core.new_case("Shell case", "Main argument"),
        OpenResult::Opened { .. }
    ));
    let goal = core.outline().expect("open").rows[0].id.clone();
    let pattern = String::from_utf8(testdata("sacm/pattern-use.sacm.xmi"))
        .expect("setup: UTF-8")
        .replace(
            "The interface reaches the shell by no other way than its commands.",
            "The interface reaches the shell by no other way, as https://ex.org/pattern/tests says.",
        );
    let instance = |command: &str| {
        vec![PatternValue {
            token: "{command}".to_owned(),
            value: command.to_owned(),
        }]
    };
    let ask = PatternUseAsk {
        goal: Some(goal),
        values: vec![PatternValue {
            token: "{list}".to_owned(),
            value: "the shell's command table".to_owned(),
        }],
        balls: vec![
            PatternBall::Optional {
                // Left out of the use, so only the copy holds its text.
                element: "A1".to_owned(),
                within: Vec::new(),
                included: false,
            },
            PatternBall::Many {
                element: "G2".to_owned(),
                within: Vec::new(),
                instances: vec![instance("open_case")],
            },
        ],
        choices: Vec::new(),
        take_statement: true,
        instantiate: false,
    };
    let revision = core.revision();
    assert!(matches!(
        core.use_pattern(&pattern, &ask, revision),
        EditResult::Applied { .. }
    ));
    let copy = core
        .packages()
        .into_iter()
        .find(|package| package.pattern && package.opens)
        .expect("the copy's row");
    assert!(core.show_package(Some(&copy.id)));
    let ids: Vec<String> = core
        .diagram()
        .expect("drawn")
        .diagram
        .nodes
        .into_iter()
        .map(|node| node.id)
        .collect();
    listed_are_held(&core, &ids);
    // The case shown again, a node of the copy still read in Element
    // Properties: its address still held.
    assert!(core.show_package(None));
    listed_are_held(&core, &ids);
    assert!(
        core.addresses()
            .iter()
            .any(|address| address == "https://ex.org/pattern/tests"),
        "{:?}",
        core.addresses()
    );
}

#[test]
fn an_address_an_away_element_shows_is_held() {
    let mut core = core();
    let text = String::from_utf8(testdata("sacm/modular.sacm.xmi"))
        .expect("setup: UTF-8")
        .replace(
            "The braking system is acceptably safe.",
            "The braking system is safe, as https://ex.org/braking argues.",
        );
    assert!(matches!(
        core.open(text.as_bytes()),
        OpenResult::Opened { .. }
    ));
    let nodes = core.diagram().expect("drawn").diagram.nodes;
    assert!(
        nodes.iter().any(|node| node.id == "away_goal_cited"),
        "setup"
    );
    let ids: Vec<String> = nodes.into_iter().map(|node| node.id).collect();
    listed_are_held(&core, &ids);
    let away = core.element("away_goal_cited").expect("the away goal");
    assert!(
        away.statement
            .as_deref()
            .is_some_and(|statement| statement.contains("https://ex.org/braking")),
        "the away goal shows what it cites: {away:?}"
    );
}
