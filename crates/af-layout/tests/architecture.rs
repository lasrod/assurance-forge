//! The architecture view laid out (contracts plan CA9 to CA11 and CA13, K3):
//! module and contract symbols with their tabs, one line per link with the
//! arrowheads of GSN v3 Table 1:4-4, interface connectors on the symbols'
//! edges, and geometry `af_layout::check` finds valid.

use af_gsn::architecture::{Architecture, architecture};
use af_gsn::view::{NodeKind, view};
use af_layout::{
    Arrowhead, Decorator, Diagram, DiagramEdge, DiagramNode, Engine, Fonts, ShapeKind, Style,
    TextRole, check,
};
use sacm::xmi::{self, Mode, ReadOptions};

fn testdata(path: &str) -> Vec<u8> {
    let path = format!("{}/../../testdata/{path}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"))
}

fn engine() -> Engine {
    let fonts = Fonts::new(
        testdata("fonts/IBMPlexSans-Regular.ttf"),
        testdata("fonts/IBMPlexSans-SemiBold.ttf"),
        testdata("fonts/AFTestSansJP-Regular.ttf"),
        testdata("fonts/AFTestSansJP-SemiBold.ttf"),
        testdata("fonts/IBMPlexMono-Regular.ttf"),
    )
    .unwrap_or_else(|error| panic!("setup: {error:?}"));
    Engine::new(fonts, Style::default())
}

fn of(name: &str, scope: Option<&str>, language: &str) -> Architecture {
    let bytes = testdata(&format!("sacm/{name}"));
    let read = xmi::read(&bytes, &ReadOptions::default().with_mode(Mode::Strict))
        .unwrap_or_else(|error| panic!("setup: {name}: {error:?}"));
    let document = read.document();
    architecture(document, &view(document, language), scope, language).expect("a view")
}

fn node<'a>(diagram: &'a Diagram, id: &str) -> &'a DiagramNode {
    diagram
        .nodes
        .iter()
        .find(|node| node.id == id)
        .unwrap_or_else(|| panic!("no node {id}"))
}

fn edge<'a>(diagram: &'a Diagram, from: &str, to: &str) -> &'a DiagramEdge {
    diagram
        .edges
        .iter()
        .find(|edge| edge.from == from && edge.to == to)
        .unwrap_or_else(|| panic!("no edge from {from} to {to}"))
}

/// The interface identifiers on `node`, in order.
fn connectors(node: &DiagramNode) -> Vec<&str> {
    node.decorators
        .iter()
        .filter_map(|decorator| match decorator {
            Decorator::Connector { label, .. } => Some(label.text.as_str()),
            _ => None,
        })
        .collect()
}

#[test]
fn every_view_of_the_fixtures_is_valid_geometry_and_the_same_every_time() {
    for (name, scope, language) in [
        ("architecture.sacm.xmi", None, "en"),
        ("architecture.sacm.xmi", None, "ja"),
        ("architecture.sacm.xmi", Some("pkg_platform"), "en"),
        ("architecture.sacm.xmi", Some("pkg_platform"), "ja"),
        ("nested-modules.sacm.xmi", None, "en"),
        ("nested-modules.sacm.xmi", Some("pkg_system"), "en"),
        ("nested-modules-mixed.sacm.xmi", Some("pkg_system"), "en"),
        ("contract.sacm.xmi", None, "en"),
        ("modular.sacm.xmi", None, "en"),
    ] {
        let architecture = of(name, scope, language);
        let mut engine = engine();
        let diagram = engine.layout_architecture(&architecture);
        let report = check(&diagram);
        assert!(report.is_valid(), "{name} {scope:?} {language}: {report:?}");
        assert_eq!(report.edge_crossings, 0, "{name} {scope:?}");
        assert_eq!(diagram.nodes.len(), architecture.symbols.len());
        assert_eq!(diagram.edges.len(), architecture.links.len());
        assert_eq!(engine.layout_architecture(&architecture), diagram, "{name}");
    }
}

#[test]
fn a_module_symbol_and_a_contract_symbol_in_the_full_form() {
    let diagram = engine().layout_architecture(&of("architecture.sacm.xmi", None, "en"));
    let vehicle = node(&diagram, "pkg_vehicle");
    assert_eq!(vehicle.kind, NodeKind::Module);
    assert!(matches!(
        vehicle.shape.kind,
        ShapeKind::ModuleReference { .. }
    ));
    assert_eq!(vehicle.shape.tabs().len(), 1, "Table 1:4-3: one tab");
    let texts: Vec<(TextRole, &str)> = vehicle
        .text
        .iter()
        .map(|line| (line.role, line.text.as_str()))
        .collect();
    assert_eq!(texts[0], (TextRole::Identifier, "Vehicle"), "MX5");
    assert!(
        texts
            .iter()
            .skip(1)
            .all(|(role, _)| *role == TextRole::Statement),
        "then its description: {texts:?}"
    );
    let contract = node(&diagram, "contract_braking");
    assert_eq!(contract.kind, NodeKind::Contract);
    assert!(
        matches!(contract.shape.kind, ShapeKind::ContractReference { .. }),
        "CA9: the full form, two tabs"
    );
    assert_eq!(contract.shape.tabs().len(), 2);
}

#[test]
fn a_click_on_a_symbol_opens_its_module_and_a_module_of_modules_its_architecture_view() {
    let diagram = engine().layout_architecture(&of("architecture.sacm.xmi", None, "en"));
    for node in &diagram.nodes {
        assert_eq!(node.opens_module.as_deref(), Some(node.id.as_str()));
        assert_eq!(
            node.opens_architecture,
            node.id == "pkg_platform",
            "{}",
            node.id
        );
    }
}

#[test]
fn support_context_composite_and_both_ways_have_table_1_4_4_s_arrowheads() {
    let diagram = engine().layout_architecture(&of("architecture.sacm.xmi", None, "en"));
    let support = edge(&diagram, "pkg_vehicle", "pkg_steering");
    assert_eq!(support.arrowhead, Arrowhead::Filled);
    assert!(support.heads.is_empty());
    let context = edge(&diagram, "pkg_steering", "pkg_environment");
    assert_eq!(context.arrowhead, Arrowhead::Hollow);
    assert!(context.heads.is_empty());
    // Two open chevrons, one behind the other along the line.
    let composite = edge(&diagram, "contract_braking", "pkg_braking");
    assert_eq!(composite.arrowhead, Arrowhead::Open);
    assert_eq!(composite.heads.len(), 1);
    assert_eq!(composite.heads[0].arrowhead, Arrowhead::Open);
    let (tip, behind) = (composite.head[0], composite.heads[0].points[0]);
    assert!(tip.y > behind.y, "the second chevron is behind the first");
    // Context to the environment, and support back from it: one line, a
    // hollow head at the environment and a filled one at the vehicle.
    let both = edge(&diagram, "pkg_vehicle", "pkg_environment");
    assert_eq!(both.arrowhead, Arrowhead::Hollow);
    assert_eq!(both.heads.len(), 1);
    assert_eq!(both.heads[0].arrowhead, Arrowhead::Filled);
    let vehicle = node(&diagram, "pkg_vehicle").shape.rect;
    let back = both.heads[0].points[0];
    assert!(
        (back.y - vehicle.bottom()).abs() <= 6.0,
        "its tip is at the vehicle: {back:?} {vehicle:?}"
    );
    let environment = node(&diagram, "pkg_environment").shape.rect;
    assert!((both.head[0].y - environment.y).abs() <= 6.0);
    // A closed head hides no line: the line stops at its base.
    let base = |points: [af_layout::Point; 3]| af_layout::Point {
        x: (points[1].x + points[2].x) / 2.0,
        y: (points[1].y + points[2].y) / 2.0,
    };
    assert_eq!(both.points[0], base(both.heads[0].points));
    assert_eq!(*both.points.last().expect("points"), base(both.head));
}

#[test]
fn interface_connectors_sit_where_a_line_goes_through_an_interface() {
    let diagram = engine().layout_architecture(&of("architecture.sacm.xmi", None, "en"));
    assert_eq!(
        connectors(node(&diagram, "pkg_environment")),
        ["EnvironmentInterface"]
    );
    assert_eq!(
        connectors(node(&diagram, "pkg_vehicle")),
        ["VehicleInterface", "VehicleInterface"],
        "one for the support back from the environment, one for the contract"
    );
    assert_eq!(
        connectors(node(&diagram, "pkg_braking")),
        ["BrakingInterface"]
    );
    assert_eq!(
        connectors(node(&diagram, "pkg_platform")),
        ["PlatformInterface"]
    );
    for id in ["pkg_steering", "contract_braking", "pkg_confidence"] {
        assert!(connectors(node(&diagram, id)).is_empty(), "{id}");
    }
    let environment = node(&diagram, "pkg_environment");
    let Some(Decorator::Connector { square, .. }) = environment.decorators.first() else {
        panic!("a connector");
    };
    assert!((square.centre().y - environment.shape.rect.y).abs() < 0.01);
}

#[test]
fn a_line_through_several_interfaces_meets_one_connector_naming_them_all() {
    use af_gsn::architecture::{Connector, Link, Relation, Symbol};
    let symbol = |id: &str| Symbol {
        id: id.to_owned(),
        contract: false,
        identifier: id.to_owned(),
        description: None,
        description_language: None,
        holds_modules: false,
    };
    let connector = |interface: &str| Connector {
        interface: interface.to_owned(),
        identifier: interface.to_owned(),
    };
    let architecture = Architecture {
        of: None,
        symbols: vec![symbol("A"), symbol("B")],
        links: vec![Link {
            id: "A->B".to_owned(),
            from: "A".to_owned(),
            to: "B".to_owned(),
            forward: Relation {
                support: true,
                context: false,
            },
            backward: Relation::default(),
            at_from: vec![connector("AInterface")],
            at_to: vec![connector("BFirst"), connector("BSecond")],
        }],
    };
    let diagram = engine().layout_architecture(&architecture);
    let report = check(&diagram);
    assert!(report.is_valid(), "{report:?}");
    assert_eq!(connectors(node(&diagram, "B")), ["BFirst, BSecond"]);
    let Some(Decorator::Connector { interfaces, .. }) = node(&diagram, "B").decorators.first()
    else {
        panic!("a connector");
    };
    assert_eq!(interfaces, &["BFirst", "BSecond"]);
    assert_eq!(connectors(node(&diagram, "A")), ["AInterface"]);
}

#[test]
fn the_check_finds_a_connector_off_its_symbol_s_edge_or_over_its_text() {
    let good = engine().layout_architecture(&of("architecture.sacm.xmi", None, "en"));
    let mut moved = good.clone();
    let environment = moved
        .nodes
        .iter_mut()
        .find(|node| node.id == "pkg_environment")
        .expect("node");
    let rect = environment.shape.rect;
    for decorator in &mut environment.decorators {
        if let Decorator::Connector { square, .. } = decorator {
            square.y = rect.centre().y;
        }
    }
    let report = check(&moved);
    assert_eq!(report.connectors_misplaced.len(), 1, "{report:?}");
    assert!(!report.is_valid());
    let mut over = good.clone();
    let vehicle = over
        .nodes
        .iter_mut()
        .find(|node| node.id == "pkg_vehicle")
        .expect("node");
    let identifier = vehicle.text[0].clone();
    if let Some(Decorator::Connector { label, .. }) = vehicle.decorators.first_mut() {
        label.x = identifier.x;
        label.baseline = identifier.baseline;
    }
    assert!(!check(&over).connectors_misplaced.is_empty());
}

#[test]
fn a_view_with_nothing_in_it_is_an_empty_diagram() {
    let diagram = engine().layout_architecture(&Architecture::default());
    assert!(diagram.nodes.is_empty() && diagram.edges.is_empty());
    assert!(check(&diagram).is_valid());
}
