//! The web addresses a case's drawn text and locations hold (#1038, CS4 and
//! CS9 of `docs/roadmap/clickable-solutions.md`): the canvas's marks, and
//! what the desktop shell may open.

use af_api::Core;
use af_api::contract::{DiagramNode, OpenResult, TextRole};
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
    assert!(node(&mut core, "Sn1").links.is_empty());
    assert!(node(&mut core, "Sn3").links.is_empty());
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
