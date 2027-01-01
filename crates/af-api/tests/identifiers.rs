//! Identifiers per module through the core (modular plan MX22, M11): a file
//! whose modules each number from G1 opens with no AF-GSN-009, and where the
//! whole case lists two modules' nodes with one identifier, the Argument
//! Navigator, the problem list, the registers, the relationship details and
//! an agent tell them apart as `[Module]G1` (GSN v3 §2:9.6.4); a module's
//! own diagram does not; and Element Properties edits the identifier itself.

use af_api::Core;
use af_api::contract::{EditResult, OpenResult, TextField};
use af_layout::{Fonts, Style};

fn testdata(path: &str) -> Vec<u8> {
    let path = format!("{}/../../testdata/{path}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"))
}

fn fonts() -> Fonts {
    Fonts::new(
        testdata("fonts/IBMPlexSans-Regular.ttf"),
        testdata("fonts/IBMPlexSans-SemiBold.ttf"),
        testdata("fonts/AFTestSansJP-Regular.ttf"),
        testdata("fonts/AFTestSansJP-SemiBold.ttf"),
        testdata("fonts/IBMPlexMono-Regular.ttf"),
    )
    .unwrap_or_else(|error| panic!("setup: {error:?}"))
}

fn opened() -> Core {
    let mut core = Core::new(fonts(), Style::default(), "en");
    assert!(matches!(
        core.open(&testdata("sacm/modules-numbered-per-module.sacm.xmi")),
        OpenResult::Opened { .. }
    ));
    core
}

#[test]
fn a_file_numbered_per_module_opens_with_no_af_gsn_009() {
    let mut core = opened();
    let problems = core.problems().expect("open").problems;
    assert!(
        problems.iter().all(|problem| problem.code != "AF-GSN-009"),
        "{:?}",
        problems
            .iter()
            .map(|problem| problem.code.as_str())
            .collect::<Vec<_>>()
    );
    // Every problem that names a node names it as it is shown.
    for problem in &problems {
        for element in &problem.elements {
            if let Some(identifier) = &element.identifier
                && ["v_G1", "b_G1"].contains(&element.id.as_str())
            {
                assert!(identifier.ends_with("]G1"), "{identifier}");
            }
        }
    }
}

#[test]
fn the_navigator_tells_two_modules_g1_apart() {
    let core = opened();
    let rows = core.outline().expect("open").rows;
    let row = |id: &str| {
        rows.iter()
            .find(|row| row.id == id && !row.reference)
            .unwrap_or_else(|| panic!("{id} has a row"))
    };
    assert_eq!(row("v_G1").identifier, "[Vehicle]G1");
    assert_eq!(row("v_G1").module.as_deref(), Some("Vehicle"));
    assert_eq!(row("b_G1").identifier, "[Braking]G1");
    assert_eq!(row("b_Sn2").identifier, "Sn2");
    assert_eq!(row("b_Sn2").module, None);
    // The away goal shows the identifier of what it cites, its module in
    // its compartment.
    assert_eq!(row("v_away_G1").identifier, "G1");
    assert_eq!(row("v_away_G1").module, None);
}

#[test]
fn the_registers_and_the_relationship_details_tell_them_apart() {
    let core = opened();
    let evidence = core.evidence().expect("open").rows;
    let front = evidence
        .iter()
        .find(|row| row.id == "b_Sn1")
        .expect("b_Sn1 is evidence");
    assert_eq!(front.identifier, "[Braking]Sn1");
    let steering = evidence
        .iter()
        .find(|row| row.id == "v_Sn1")
        .expect("v_Sn1 is evidence");
    assert_eq!(steering.identifier, "[Vehicle]Sn1");
    let details = core
        .relationship("v_inf_functions")
        .expect("a relationship");
    assert!(
        details
            .target
            .iter()
            .chain(&details.sources)
            .any(|end| end.identifier.as_deref() == Some("[Vehicle]G1")),
        "{details:?}"
    );
}

#[test]
fn a_modules_own_diagram_shows_the_identifier_alone() {
    let mut core = opened();
    let identifier = |core: &mut Core, id: &str| {
        core.diagram()
            .expect("open")
            .diagram
            .nodes
            .iter()
            .find(|node| node.id == id)
            .and_then(|node| {
                node.text
                    .iter()
                    .find(|line| line.role == af_api::contract::TextRole::Identifier)
            })
            .map(|line| line.text.clone())
    };
    assert_eq!(
        identifier(&mut core, "v_G1").as_deref(),
        Some("[Vehicle]G1")
    );
    assert!(core.show_package(Some("pkg_vehicle")));
    assert_eq!(identifier(&mut core, "v_G1").as_deref(), Some("G1"));
}

#[test]
fn element_properties_edit_the_identifier_itself_per_module() {
    let mut core = opened();
    // Element Properties shows the identifier, not `[Module]G1`.
    assert_eq!(core.element("v_G1").expect("a node").identifier, "G1");
    // Another vehicle node's identifier is refused (W15, AF-EDIT-013) ...
    assert!(matches!(
        core.set_text("v_G2", TextField::Identifier, "G3"),
        EditResult::Refused { ref code } if code == "AF-EDIT-013"
    ));
    // ... and the braking module's Sn2, which the vehicle module does not
    // have, is not (MX22).
    assert!(matches!(
        core.set_text("v_Sn1", TextField::Identifier, "Sn2"),
        EditResult::Applied { .. }
    ));
    let problems = core.problems().expect("open").problems;
    assert!(problems.iter().all(|problem| problem.code != "AF-GSN-009"));
}

#[test]
fn a_kept_description_names_the_node_as_the_whole_case_shows_it() {
    // #944: the relationship an add under a Strategy gives one more premise
    // keeps its description, and the menu names the node it supports as the
    // whole case tells the two modules' G1 apart.
    let text = String::from_utf8(testdata("sacm/modules-numbered-per-module.sacm.xmi"))
        .unwrap_or_else(|error| panic!("setup: {error}"));
    let name = r#"<name content="v_inf_functions" />"#;
    assert_eq!(text.matches(name).count(), 1, "setup");
    let described = text.replace(
        name,
        &format!(
            r#"{name}<description xmi:id="d_v_inf"><content><value lang="en" content="The two functions."/></content></description>"#
        ),
    );
    let mut core = Core::new(fonts(), Style::default(), "en");
    assert!(matches!(
        core.open(described.as_bytes()),
        OpenResult::Opened { .. }
    ));
    let menu = core.add_choices(Some("v_S1")).expect("open");
    let goal = menu
        .choices
        .iter()
        .find(|choice| choice.kind == af_api::contract::ElementKind::Goal)
        .expect("a Goal");
    assert_eq!(goal.described, ["[Vehicle]G1"]);
}

/// Two nodes that share the largest number an identifier can end in are
/// listed with the repair that numbers one anew, where making the list
/// stopped the core as the file was opened.
#[test]
fn a_file_whose_nodes_share_the_largest_identifier_has_its_problems_listed() {
    let text = String::from_utf8(testdata("sacm/modules-numbered-per-module.sacm.xmi"))
        .expect("setup: UTF-8");
    let largest = format!("content=\"G{}\"", u64::MAX);
    let mut parts = text.splitn(3, "content=\"G2\"");
    let shared: String = [parts.next(), parts.next(), parts.next()]
        .map(|part| part.expect("setup: two modules number a G2"))
        .join(&largest);
    let shared = shared.replacen("content=\"G3\"", &largest, 1);
    let mut core = Core::new(fonts(), Style::default(), "en");
    assert!(matches!(
        core.open(shared.as_bytes()),
        OpenResult::Opened { .. }
    ));
    let problems = core.problems().expect("open").problems;
    assert!(
        problems.iter().any(|problem| problem.code == "AF-GSN-009"),
        "setup: they share it"
    );
}

/// Two goals that share any identifier are numbered past the largest, which
/// another has: the problems of the file opened are listed, though the
/// repair has no higher number to offer.
#[test]
fn a_shared_identifier_below_the_largest_has_its_problems_listed() {
    let text = String::from_utf8(testdata("sacm/modules-numbered-per-module.sacm.xmi"))
        .expect("setup: UTF-8");
    let largest = format!("content=\"G{}\"", u64::MAX);
    // The vehicle's G2 becomes a second G1, and its G3 the largest.
    let file = text
        .replacen("content=\"G2\"", "content=\"G1\"", 1)
        .replacen("content=\"G3\"", &largest, 1);
    assert!(file.contains(&largest), "setup: a G3");
    let mut core = Core::new(fonts(), Style::default(), "en");
    assert!(matches!(
        core.open(file.as_bytes()),
        OpenResult::Opened { .. }
    ));
    let problems = core.problems().expect("open").problems;
    assert!(
        problems.iter().any(|problem| problem.code == "AF-GSN-009"),
        "setup: two share a G1"
    );
}

/// The first goal added to a file opened with the largest number in it.
#[test]
fn a_goal_is_added_to_a_file_with_the_largest_identifier() {
    let text = String::from_utf8(testdata("sacm/modules-numbered-per-module.sacm.xmi"))
        .expect("setup: UTF-8");
    let largest = format!("content=\"G{}\"", u64::MAX);
    let file = text.replacen("content=\"G3\"", &largest, 1);
    assert!(file.contains(&largest), "setup: a G3");
    let mut core = Core::new(fonts(), Style::default(), "en");
    let OpenResult::Opened { revision, .. } = core.open(file.as_bytes()) else {
        panic!("setup: opened");
    };
    let added = core.add(Some("v_G2"), af_api::contract::ElementKind::Goal, revision);
    assert!(matches!(added, EditResult::Applied { .. }), "{added:?}");
}
