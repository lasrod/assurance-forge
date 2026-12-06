//! The architecture view (contracts plan CA9 to CA11 and CA13, K3): the
//! modules and contract modules of the whole case or of a module of
//! modules, and the module relationships CA10 reads from the relationships
//! between their elements, each through what it says it goes through.

use af_gsn::architecture::{Architecture, Connector, Link, Relation, architecture, has_view};
use af_gsn::view::{EdgeKind, NodeKind, view};
use af_gsn::wellformed;
use sacm::model::Document;
use sacm::xmi::{self, Mode, ReadOptions};

const ARCHITECTURE: &str = "architecture.sacm.xmi";

fn sample(name: &str) -> Document {
    let path = format!("{}/../../testdata/sacm/{name}", env!("CARGO_MANIFEST_DIR"));
    let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"));
    let read = xmi::read(&bytes, &ReadOptions::default().with_mode(Mode::Strict))
        .unwrap_or_else(|error| panic!("a strict read refused it: {error:?}"));
    read.document().clone()
}

fn of(document: &Document, scope: Option<&str>) -> Architecture {
    architecture(document, &view(document, "en"), scope, "en").expect("an architecture view")
}

fn symbols(architecture: &Architecture) -> Vec<&str> {
    architecture
        .symbols
        .iter()
        .map(|symbol| symbol.id.as_str())
        .collect()
}

fn link<'a>(architecture: &'a Architecture, a: &str, b: &str) -> &'a Link {
    architecture
        .links
        .iter()
        .find(|link| (link.from == a && link.to == b) || (link.from == b && link.to == a))
        .unwrap_or_else(|| panic!("no link between {a} and {b}: {:?}", architecture.links))
}

/// What runs from `a` to `b`, whichever way the link is drawn.
fn runs(link: &Link, a: &str) -> Relation {
    if link.from == a {
        link.forward
    } else {
        link.backward
    }
}

/// The interfaces drawn on `a`'s end of the link.
fn at(link: &Link, a: &str) -> Vec<String> {
    let connectors: &[Connector] = if link.from == a {
        &link.at_from
    } else {
        &link.at_to
    };
    connectors
        .iter()
        .map(|connector| connector.identifier.clone())
        .collect()
}

const SUPPORT: Relation = Relation {
    support: true,
    context: false,
};
const CONTEXT: Relation = Relation {
    support: false,
    context: true,
};
const COMPOSITE: Relation = Relation {
    support: true,
    context: true,
};
const NONE: Relation = Relation {
    support: false,
    context: false,
};

#[test]
fn the_fixture_reads_strictly_with_no_diagnostic_and_no_gsn_problem() {
    let path = format!(
        "{}/../../testdata/sacm/{ARCHITECTURE}",
        env!("CARGO_MANIFEST_DIR")
    );
    let bytes = std::fs::read(&path).expect("setup");
    let read = xmi::read(&bytes, &ReadOptions::default().with_mode(Mode::Strict)).expect("read");
    assert!(read.diagnostics().is_empty(), "{:?}", read.diagnostics());
    let document = read.document();
    let validated = sacm::validation::validate(document);
    assert!(validated.is_empty(), "{validated:?}");
    let whole = view(document, "en");
    assert!(whole.findings.is_empty(), "{:?}", whole.findings);
    let found = wellformed::check(document, &whole);
    assert!(found.is_empty(), "{found:?}");
}

#[test]
fn the_whole_case_shows_its_top_level_modules_and_contracts_in_document_order() {
    let document = sample(ARCHITECTURE);
    let case = of(&document, None);
    assert_eq!(case.of, None);
    assert_eq!(
        symbols(&case),
        [
            "pkg_vehicle",
            "pkg_steering",
            "pkg_environment",
            "pkg_platform",
            "pkg_braking",
            "contract_braking",
            "pkg_confidence",
        ],
        "a module the platform holds is not at the top"
    );
    let vehicle = &case.symbols[0];
    assert_eq!(vehicle.identifier, "Vehicle", "MX5");
    assert_eq!(
        vehicle.description.as_deref(),
        Some("The vehicle argued over its functions.")
    );
    assert!(!vehicle.contract && !vehicle.holds_modules);
    let platform = &case.symbols[3];
    assert!(
        platform.holds_modules,
        "it opens its architecture view (CA13)"
    );
    let contract = &case.symbols[5];
    assert!(contract.contract);
    assert_eq!(contract.identifier, "BrakingContract", "R28");
    // In the language asked (T3).
    let japanese = architecture(&document, &view(&document, "ja"), None, "ja").expect("view");
    assert_eq!(
        japanese.symbols[0].description.as_deref(),
        Some("機能ごとに論証する車両。")
    );
}

#[test]
fn support_through_an_away_goal_citing_directly_draws_no_connector() {
    let case = of(&sample(ARCHITECTURE), None);
    let link = link(&case, "pkg_vehicle", "pkg_steering");
    assert_eq!(runs(link, "pkg_vehicle"), SUPPORT);
    assert_eq!(runs(link, "pkg_steering"), NONE);
    assert!(
        at(link, "pkg_steering").is_empty(),
        "CA11: no interface citation"
    );
    assert!(at(link, "pkg_vehicle").is_empty());
}

#[test]
fn context_through_an_interface_has_its_connector_and_support_back_runs_on_the_same_line() {
    let case = of(&sample(ARCHITECTURE), None);
    let link = link(&case, "pkg_vehicle", "pkg_environment");
    // The vehicle's goal is in the context of the environment's away context.
    assert_eq!(runs(link, "pkg_vehicle"), CONTEXT);
    // The environment's goal is supported by an away goal citing the
    // vehicle's speed goal: one line, an arrow at either end (Table 1:4-4).
    assert_eq!(runs(link, "pkg_environment"), SUPPORT);
    assert_eq!(at(link, "pkg_environment"), ["EnvironmentInterface"]);
    assert_eq!(at(link, "pkg_vehicle"), ["VehicleInterface"]);
}

#[test]
fn a_direct_relationship_between_two_packages_is_a_module_relationship() {
    let case = of(&sample(ARCHITECTURE), None);
    // MX12: the steering goal's context is a node of the environment module.
    let link = link(&case, "pkg_steering", "pkg_environment");
    assert_eq!(runs(link, "pkg_steering"), CONTEXT);
    assert_eq!(runs(link, "pkg_environment"), NONE);
    assert!(at(link, "pkg_environment").is_empty());
}

#[test]
fn a_module_reference_and_a_citation_of_a_held_module_go_to_the_module_of_modules() {
    let case = of(&sample(ARCHITECTURE), None);
    let link = link(&case, "pkg_vehicle", "pkg_platform");
    assert_eq!(runs(link, "pkg_vehicle"), SUPPORT);
    assert_eq!(runs(link, "pkg_platform"), NONE);
    // The away goal goes through the platform's own interface, which
    // promotes the sensors' goal (1:4.6.5).
    assert_eq!(at(link, "pkg_platform"), ["PlatformInterface"]);
    assert!(
        !case.links.iter().any(|link| [&link.from, &link.to]
            .iter()
            .any(|end| end.as_str() == "pkg_sensors")),
        "a held module is drawn in its holder at the top"
    );
}

#[test]
fn through_a_contract_its_top_goal_s_module_is_supported_by_it_and_it_by_its_lower_goals_modules() {
    let case = of(&sample(ARCHITECTURE), None);
    let above = link(&case, "pkg_vehicle", "contract_braking");
    // The contract reference, and the top away goal citing the vehicle's
    // goal through its interface.
    assert_eq!(runs(above, "pkg_vehicle"), SUPPORT);
    assert_eq!(runs(above, "contract_braking"), NONE);
    assert_eq!(at(above, "pkg_vehicle"), ["VehicleInterface"]);
    assert!(at(above, "contract_braking").is_empty());
    // Below: support by the braking goal, in the context of its
    // conditions: composite (Table 1:4-4).
    let below = link(&case, "contract_braking", "pkg_braking");
    assert_eq!(runs(below, "contract_braking"), COMPOSITE);
    assert!(runs(below, "contract_braking").composite());
    assert_eq!(runs(below, "pkg_braking"), NONE);
    assert_eq!(at(below, "pkg_braking"), ["BrakingInterface"]);
    assert!(
        case.links.iter().all(
            |link| !(link.from == "pkg_vehicle" && link.to == "pkg_braking")
                && !(link.from == "pkg_braking" && link.to == "pkg_vehicle")
        ),
        "the contract stands between them"
    );
}

#[test]
fn an_acp_s_confidence_argument_in_another_module_is_not_drawn() {
    let case = of(&sample(ARCHITECTURE), None);
    assert!(
        case.links
            .iter()
            .all(|link| link.from != "pkg_confidence" && link.to != "pkg_confidence"),
        "{:?}",
        case.links
    );
}

#[test]
fn the_whole_case_has_exactly_its_six_links() {
    let case = of(&sample(ARCHITECTURE), None);
    let pairs: Vec<(&str, &str)> = case
        .links
        .iter()
        .map(|link| (link.from.as_str(), link.to.as_str()))
        .collect();
    assert_eq!(
        pairs,
        [
            ("pkg_vehicle", "pkg_steering"),
            ("pkg_vehicle", "pkg_environment"),
            ("pkg_vehicle", "contract_braking"),
            ("pkg_vehicle", "pkg_platform"),
            ("pkg_steering", "pkg_environment"),
            ("contract_braking", "pkg_braking"),
        ]
    );
    for link in &case.links {
        assert!(link.forward.any(), "{link:?}");
        assert_eq!(link.id, format!("{}->{}", link.from, link.to));
    }
}

#[test]
fn a_module_of_modules_shows_what_its_modules_relate() {
    let document = sample(ARCHITECTURE);
    let platform = of(&document, Some("pkg_platform"));
    assert_eq!(platform.of.as_deref(), Some("pkg_platform"));
    assert_eq!(symbols(&platform), ["pkg_sensors", "pkg_compute"]);
    assert_eq!(platform.links.len(), 1, "{:?}", platform.links);
    let link = link(&platform, "pkg_compute", "pkg_sensors");
    assert_eq!(runs(link, "pkg_compute"), SUPPORT);
    assert_eq!(at(link, "pkg_sensors"), ["SensorsInterface"]);
    // Nothing outside it: the vehicle module's citation of the sensors'
    // goal is the whole case's.
    assert!(
        platform
            .links
            .iter()
            .all(|link| link.from != "pkg_vehicle" && link.to != "pkg_vehicle")
    );
}

#[test]
fn only_a_module_that_holds_modules_has_a_view_of_its_own() {
    let document = sample(ARCHITECTURE);
    let whole = view(&document, "en");
    assert!(architecture(&document, &whole, Some("pkg_vehicle"), "en").is_none());
    assert!(architecture(&document, &whole, Some("contract_braking"), "en").is_none());
    assert!(architecture(&document, &whole, Some("G1"), "en").is_none());
    assert!(architecture(&document, &whole, Some("nothing"), "en").is_none());
    assert!(has_view(&document, "pkg_platform"));
    assert!(has_view(&document, "case_architecture"));
    assert!(!has_view(&document, "pkg_vehicle"));
    assert!(!has_view(&document, "contract_braking"));
}

#[test]
fn the_nested_fixture_s_levels() {
    let document = sample("nested-modules.sacm.xmi");
    let case = of(&document, None);
    assert_eq!(symbols(&case), ["pkg_system", "pkg_operations"]);
    let above = link(&case, "pkg_operations", "pkg_system");
    assert_eq!(runs(above, "pkg_operations"), SUPPORT);
    // The away goal through the system's interface, and the module
    // reference, are one link.
    assert_eq!(at(above, "pkg_system"), ["SystemInterface"]);
    assert_eq!(case.links.len(), 1);
    let system = of(&document, Some("pkg_system"));
    assert_eq!(symbols(&system), ["pkg_vehicle", "pkg_braking"]);
    let inside = link(&system, "pkg_vehicle", "pkg_braking");
    assert_eq!(runs(inside, "pkg_vehicle"), SUPPORT);
    assert!(
        at(inside, "pkg_braking").is_empty(),
        "the citation is direct"
    );
}

#[test]
fn a_mixed_package_has_an_architecture_view_of_the_modules_it_holds() {
    let document = sample("nested-modules-mixed.sacm.xmi");
    let mixed = of(&document, Some("pkg_system"));
    assert_eq!(symbols(&mixed), ["pkg_braking"]);
    assert!(mixed.links.is_empty());
    let case = of(&document, None);
    assert_eq!(symbols(&case), ["pkg_system"]);
    assert!(case.symbols[0].holds_modules);
}

#[test]
fn as_a_view_it_is_one_node_per_symbol_and_one_edge_per_link() {
    let case = of(&sample(ARCHITECTURE), None);
    let drawn = case.as_view();
    assert_eq!(drawn.nodes.len(), case.symbols.len());
    assert_eq!(drawn.nodes[0].kind, NodeKind::Module);
    assert_eq!(drawn.nodes[5].kind, NodeKind::Contract);
    assert_eq!(drawn.nodes[0].identifier, "Vehicle");
    assert_eq!(drawn.edges.len(), case.links.len());
    let context = drawn
        .edges
        .iter()
        .find(|edge| edge.to == "pkg_environment" && edge.from == "pkg_vehicle")
        .expect("edge");
    assert_eq!(context.kind, EdgeKind::InContextOf);
    assert!(drawn.findings.is_empty());
}

#[test]
fn an_interface_of_a_held_module_is_not_drawn_on_its_holder() {
    // Operations' away goal cites the braking module's interface, which
    // implements a module System holds: at the whole case's level the line
    // reaches System, and no connector is drawn for an interface that is
    // not System's (proposed with K3).
    let path = format!(
        "{}/../../testdata/sacm/nested-modules.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    let text = std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("setup: {error}"));
    let cited = "xmi:id=\"OG2\" isCitation=\"true\" citedElement=\"api_system_BG1\"";
    assert!(
        text.contains(cited),
        "setup: OG2 cites the system's interface"
    );
    let changed = text.replace(
        cited,
        "xmi:id=\"OG2\" isCitation=\"true\" citedElement=\"api_BG1\"",
    );
    let read = xmi::read(
        changed.as_bytes(),
        &ReadOptions::default().with_mode(Mode::Strict),
    )
    .unwrap_or_else(|error| panic!("setup: {error:?}"));
    let document = read.document();
    let case = of(document, None);
    let above = link(&case, "pkg_operations", "pkg_system");
    assert_eq!(runs(above, "pkg_operations"), SUPPORT);
    assert!(at(above, "pkg_system").is_empty(), "{above:?}");
    // In System's own view the same interface is the braking module's.
    let system = of(document, Some("pkg_system"));
    assert!(
        system
            .links
            .iter()
            .all(|link| link.from != "pkg_operations")
    );
}
