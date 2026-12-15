//! The legend of GSN's symbols (#1320): a piece for every symbol, made from
//! the render model's own parts, well formed, drawn by the SVG export as a
//! diagram is; and `used`, what a diagram draws, which the legend's "In this
//! case" shows.

use std::collections::HashSet;

use af_gsn::view::view;
use af_layout::legend::{self, Group, Symbol};
use af_layout::{Arrowhead, Decorator, Diagram, Engine, Fonts, Rect, ShapeKind, Style, check};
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

fn laid_out(file: &str) -> Diagram {
    let bytes = testdata(&format!("sacm/{file}"));
    let read = xmi::read(&bytes, &ReadOptions::default().with_mode(Mode::Strict))
        .unwrap_or_else(|error| panic!("setup: {file}: {error:?}"));
    engine().layout(&view(read.document(), "en"))
}

fn inside(outer: &Rect, inner: &Rect) -> bool {
    inner.x >= outer.x - 0.01
        && inner.y >= outer.y - 0.01
        && inner.right() <= outer.right() + 0.01
        && inner.bottom() <= outer.bottom() + 0.01
}

#[test]
fn every_symbol_has_one_piece_in_the_legends_order_with_a_code_of_its_own() {
    let pieces = engine().legend();
    let symbols: Vec<Symbol> = pieces.iter().map(|piece| piece.symbol).collect();
    assert_eq!(symbols, Symbol::ALL.to_vec());
    let codes: HashSet<&str> = Symbol::ALL.iter().map(|symbol| symbol.code()).collect();
    assert_eq!(codes.len(), Symbol::ALL.len(), "two symbols share a code");
    // Each group's symbols are listed together, in the groups' order.
    let groups: Vec<Group> = Symbol::ALL.iter().map(|symbol| symbol.group()).collect();
    let mut seen: Vec<Group> = Vec::new();
    for group in groups {
        if seen.last() != Some(&group) {
            assert!(!seen.contains(&group), "{group:?} is listed in two places");
            seen.push(group);
        }
    }
    assert_eq!(
        seen,
        [
            Group::Elements,
            Group::Relationships,
            Group::Decorators,
            Group::Modules,
            Group::Confidence
        ]
    );
}

#[test]
fn each_piece_is_well_formed_and_draws_its_own_symbol() {
    for piece in engine().legend() {
        let diagram = &piece.diagram;
        let symbol = piece.symbol;
        assert!(
            !diagram.nodes.is_empty() || !diagram.edges.is_empty(),
            "{symbol:?} draws nothing"
        );
        assert!(diagram.bounds.width > 0.0 && diagram.bounds.height > 0.0);
        // Small enough for a legend's row, everything drawn inside its bounds.
        assert!(
            diagram.bounds.width <= 96.0 && diagram.bounds.height <= 80.0,
            "{symbol:?} is {} by {}",
            diagram.bounds.width,
            diagram.bounds.height
        );
        for node in &diagram.nodes {
            assert!(inside(&diagram.bounds, &node.bounds), "{symbol:?}: a node");
            // An away element's module identifier on one line.
            if let Some(away) = &node.away {
                assert_eq!(away.label.len(), 1, "{symbol:?}: {:?}", away.label);
            }
            assert!(
                inside(&node.bounds, &node.shape.rect),
                "{symbol:?}: a shape"
            );
        }
        for edge in &diagram.edges {
            assert!(inside(&diagram.bounds, &edge.bounds), "{symbol:?}: a line");
        }
        // The layout's own check finds nothing wrong with it.
        let report = check(diagram);
        assert!(report.node_overlaps.is_empty(), "{symbol:?}");
        assert!(report.text_escapes.is_empty(), "{symbol:?}");
        assert!(report.ball_overlaps.is_empty(), "{symbol:?}");
        assert!(report.acp_label_overlaps.is_empty(), "{symbol:?}");
        assert!(report.public_overlaps.is_empty(), "{symbol:?}");
        assert!(report.tabs_misplaced.is_empty(), "{symbol:?}");
        assert!(report.contracts_misplaced.is_empty(), "{symbol:?}");
        assert!(report.crosses_misplaced.is_empty(), "{symbol:?}");
        // What it draws is what `used` reads as its symbol: "In this case"
        // and the legend agree.
        assert!(
            legend::used(diagram).contains(&symbol),
            "{symbol:?} reads as {:?}",
            legend::used(diagram)
        );
    }
}

#[test]
fn a_ball_stands_clear_of_the_arrowhead() {
    // The mock-up's ball sat on the arrowhead; the layout's leaves a gap
    // between the ball and the arrowhead's base (E13).
    for piece in engine().legend() {
        for edge in &piece.diagram.edges {
            let Some(ball) = &edge.multiplicity else {
                continue;
            };
            let base = edge.points.last().copied().unwrap_or(edge.head[0]);
            let gap = (base.x - ball.centre.x).hypot(base.y - ball.centre.y) - ball.radius;
            assert!(
                gap >= 2.9,
                "{:?}: the ball is {gap} from the arrowhead",
                piece.symbol
            );
            assert_eq!(edge.arrowhead, Arrowhead::Filled);
        }
    }
}

#[test]
fn a_contract_reference_has_both_tabs_where_table_1_4_1_draws_them() {
    let pieces = engine().legend();
    let piece = pieces
        .iter()
        .find(|piece| piece.symbol == Symbol::ContractReference)
        .unwrap_or_else(|| panic!("no contract reference"));
    let node = &piece.diagram.nodes[0];
    assert!(matches!(
        node.shape.kind,
        ShapeKind::ContractReference { .. }
    ));
    let tabs = node.shape.tabs();
    assert_eq!(tabs.len(), 2);
    let rect = node.shape.rect;
    // Above the top left, and below the bottom right, each a third as wide.
    assert_eq!((tabs[0].x, tabs[0].bottom()), (rect.x, rect.y));
    assert_eq!((tabs[1].right(), tabs[1].y), (rect.right(), rect.bottom()));
    assert!((tabs[0].width - rect.width / 3.0).abs() < 0.01);
}

#[test]
fn the_decorators_are_the_layouts_own() {
    let pieces = engine().legend();
    let decorators = |symbol: Symbol| -> Vec<Decorator> {
        pieces
            .iter()
            .find(|piece| piece.symbol == symbol)
            .map(|piece| piece.diagram.nodes[0].decorators.clone())
            .unwrap_or_default()
    };
    assert!(matches!(
        decorators(Symbol::Undeveloped)[..],
        [Decorator::Undeveloped { .. }]
    ));
    assert!(matches!(
        decorators(Symbol::SupportedByContract)[..],
        [Decorator::Contract { .. }]
    ));
    assert!(matches!(
        decorators(Symbol::Assumption)[..],
        [Decorator::Letter { text: 'A', .. }]
    ));
    assert!(matches!(
        decorators(Symbol::AwayJustification)[..],
        [Decorator::Letter { text: 'J', .. }]
    ));
    assert!(matches!(
        decorators(Symbol::Defeated)[..],
        [Decorator::Defeated { .. }]
    ));
}

#[test]
fn used_reads_what_a_case_draws() {
    let example = legend::used(&laid_out("assurance-forge-example.sacm.xmi"));
    for symbol in [
        Symbol::Goal,
        Symbol::Strategy,
        Symbol::Solution,
        Symbol::Context,
        Symbol::Assumption,
        Symbol::Justification,
        Symbol::SupportedBy,
        Symbol::InContextOf,
        Symbol::Undeveloped,
        Symbol::AssuranceClaimPoint,
        Symbol::Challenge,
    ] {
        assert!(example.contains(&symbol), "{symbol:?} not in {example:?}");
    }
    for symbol in [
        Symbol::AwayGoal,
        Symbol::ModuleReference,
        Symbol::Multiplicity,
    ] {
        assert!(!example.contains(&symbol), "{symbol:?} in {example:?}");
    }
    // In the legend's order.
    let mut sorted = example.clone();
    sorted.sort();
    assert_eq!(example, sorted);

    let balls = legend::used(&laid_out("multiplicity.sacm.xmi"));
    assert!(balls.contains(&Symbol::Multiplicity), "{balls:?}");
    assert!(balls.contains(&Symbol::Optionality), "{balls:?}");

    let defeat = legend::used(&laid_out("defeat.sacm.xmi"));
    assert!(defeat.contains(&Symbol::Defeated), "{defeat:?}");

    let choice = legend::used(&laid_out("pattern-choice.sacm.xmi"));
    assert!(choice.contains(&Symbol::Choice), "{choice:?}");
}

#[test]
fn a_domes_letter_stands_under_its_top() {
    // As the layout raises a narrow dome's arch until its letter fits (#1320, code review).
    let engine = engine();
    for piece in engine.legend() {
        for node in &piece.diagram.nodes {
            for decorator in &node.decorators {
                if let Decorator::Letter { baseline, size, .. } = *decorator {
                    assert!(
                        baseline - size * 0.7 >= node.shape.rect.y - 0.5,
                        "{}: the letter's top {} above the node's {}",
                        piece.symbol.code(),
                        baseline - size * 0.7,
                        node.shape.rect.y
                    );
                }
            }
        }
    }
}
