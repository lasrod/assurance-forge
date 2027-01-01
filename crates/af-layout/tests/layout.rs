//! `af-layout` against goal G3 of the diagram plan: text measured and wrapped
//! from font bytes, deterministic output, no overlapping nodes, edges that end
//! on their nodes' outlines, children below their parent and context beside
//! it.

use af_gsn::view::{EdgeKind, Multiplicity, MultiplicityKind, NodeKind, View, view};
use af_layout::{
    Arrowhead, Decorator, Diagram, DiagramEdge, DiagramNode, Engine, Font, Fonts, LineStyle,
    Placement, Point, SharedLeaves, Style, TextRole, Weight, check,
};
use sacm::xmi::{self, Mode, ReadOptions};
use std::collections::{HashMap, HashSet};

const SAMPLES: [&str; 27] = [
    "challenges.sacm.xmi",
    "sacm_example_core_argument.sacm.xmi",
    "sample.sacm.xmi",
    "open-autonomy-safety-case.updated.v2.sacm.xmi",
    "oasc-ja.sacm.xmi",
    "safety-case-sanitized-strict.sacm.xmi",
    // The layout gallery (testdata/sacm/README.md).
    "gallery-shared-support.sacm.xmi",
    "gallery-attachments.sacm.xmi",
    "gallery-long-text.sacm.xmi",
    "gallery-japanese.sacm.xmi",
    "gallery-roots-and-cycle.sacm.xmi",
    // The welcome page's example.
    "assurance-forge-example.sacm.xmi",
    // Multiplicity and optionality: the gallery's pattern, and another
    // tool's file.
    "pattern.sacm.xmi",
    "multiplicity.sacm.xmi",
    // A choice (the pattern plan's G5, E14), and a ball before one (G5-Q1).
    "pattern-choice.sacm.xmi",
    "pattern-choice-ball.sacm.xmi",
    // Modules: away elements (the modular plan's M1), the public
    // decorator (M7), module and contract references (M8), and goals to be
    // supported by contract (M9).
    "modular.sacm.xmi",
    "modular-public.sacm.xmi",
    "modular-references.sacm.xmi",
    // To be supported by contract (M9).
    "modular-contract.sacm.xmi",
    "modular-contract-checks.sacm.xmi",
    // Contract modules (the contracts plan's K1).
    "contract.sacm.xmi",
    "contract-checks.sacm.xmi",
    // Identifiers per module (the modular plan's M11).
    "modules-numbered-per-module.sacm.xmi",
    // Marks where lines run together (#809).
    "marks-on-shared-lines.sacm.xmi",
    // Marks in a wide fan (#818).
    "marks-in-a-wide-fan.sacm.xmi",
    // Defeat: the cross on nodes and lines (the challenges plan's G5).
    "defeat.sacm.xmi",
];

fn testdata(path: &str) -> Vec<u8> {
    let path = format!("{}/../../testdata/{path}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"))
}

fn fonts() -> Fonts {
    match Fonts::new(
        testdata("fonts/IBMPlexSans-Regular.ttf"),
        testdata("fonts/IBMPlexSans-SemiBold.ttf"),
        testdata("fonts/AFTestSansJP-Regular.ttf"),
        testdata("fonts/AFTestSansJP-SemiBold.ttf"),
        testdata("fonts/IBMPlexMono-Regular.ttf"),
    ) {
        Ok(fonts) => fonts,
        Err(error) => panic!("setup: {error:?}"),
    }
}

fn engine() -> Engine {
    Engine::new(fonts(), Style::default())
}

fn sample_view(name: &str, language: &str) -> View {
    let bytes = testdata(&format!("sacm/{name}"));
    match xmi::read(&bytes, &ReadOptions::default().with_mode(Mode::Strict)) {
        Ok(output) => view(output.document(), language),
        Err(error) => panic!("setup: {name}: {error:?}"),
    }
}

fn node<'a>(diagram: &'a Diagram, id: &str) -> &'a DiagramNode {
    match diagram.nodes.iter().find(|node| node.id == id) {
        Some(node) => node,
        None => panic!("no node {id}"),
    }
}

/// The node `edge` points at as drawn: for a shared leaf (#996), the copy
/// under the node the line is from.
fn to_node<'a>(diagram: &'a Diagram, edge: &DiagramEdge) -> &'a DiagramNode {
    match diagram
        .nodes
        .iter()
        .find(|node| node.id == edge.to && node.is_end_of(edge))
    {
        Some(node) => node,
        None => panic!("no node {} for the line from {}", edge.to, edge.from),
    }
}

/// An engine that draws a shared leaf once, with a line from each parent,
/// as before #996: what the tests of second parents' lines measure.
fn engine_once() -> Engine {
    let mut engine = engine();
    engine.set_shared_leaves(SharedLeaves::Once);
    engine
}

/// Whether `point` is inside the node's shape, by the ray from its centre.
fn inside(node: &DiagramNode, point: Point) -> bool {
    let c = node.shape.rect.centre();
    let (dx, dy) = (point.x - c.x, point.y - c.y);
    let on = node.shape.outline_point(dx, dy);
    dx.hypot(dy) <= (on.x - c.x).hypot(on.y - c.y) + 0.01
}

fn first_edge<'a>(diagram: &'a Diagram, relationship: &str) -> &'a DiagramEdge {
    match diagram
        .edges
        .iter()
        .find(|edge| edge.relationship == relationship)
    {
        Some(edge) => edge,
        None => panic!("no edge of {relationship}"),
    }
}

/// An edge's whole line: its points, and on to the arrowhead's tip.
fn line(edge: &DiagramEdge) -> Vec<Point> {
    let mut line = edge.points.clone();
    line.push(edge.head[0]);
    line
}

/// How far `point` is from an edge's line.
fn distance_to_line(edge: &DiagramEdge, point: Point) -> f32 {
    line(edge)
        .windows(2)
        .map(|pair| {
            let (a, b) = (pair[0], pair[1]);
            let (dx, dy) = (b.x - a.x, b.y - a.y);
            let length = dx * dx + dy * dy;
            let t = if length == 0.0 {
                0.0
            } else {
                (((point.x - a.x) * dx + (point.y - a.y) * dy) / length).clamp(0.0, 1.0)
            };
            (point.x - (a.x + dx * t)).hypot(point.y - (a.y + dy * t))
        })
        .fold(f32::INFINITY, f32::min)
}

/// The points of an edge's line, a pixel or so apart.
fn along(edge: &DiagramEdge) -> Vec<Point> {
    let mut points = Vec::new();
    for pair in line(edge).windows(2) {
        let (a, b) = (pair[0], pair[1]);
        let steps = (b.x - a.x).hypot(b.y - a.y).ceil().max(1.0) as usize;
        for step in 0..=steps {
            let t = step as f32 / steps as f32;
            points.push(Point {
                x: a.x + (b.x - a.x) * t,
                y: a.y + (b.y - a.y) * t,
            });
        }
    }
    points
}

/// Whether `point` is inside the node's shape by more than a pixel.
fn well_inside(node: &DiagramNode, point: Point) -> bool {
    let r = node.shape.rect;
    point.x > r.x && point.x < r.right() && point.y > r.y && point.y < r.bottom() && {
        let c = r.centre();
        let (dx, dy) = (point.x - c.x, point.y - c.y);
        let on = node.shape.outline_point(dx, dy);
        dx.hypot(dy) < (on.x - c.x).hypot(on.y - c.y) - 1.0
    }
}

// ===== Text =====

#[test]
fn latin_text_is_kerned() {
    let engine = engine();
    let pair = engine.measure("AV", 14.0, Font::Regular);
    let apart = engine.measure("A", 14.0, Font::Regular) + engine.measure("V", 14.0, Font::Regular);
    assert!(pair < apart - 0.1, "AV {pair} against A + V {apart}");
}

/// Each pair's width less its two characters' widths, at 14 px.
fn kerned(engine: &Engine, pair: &str) -> f32 {
    let apart: f32 = pair
        .chars()
        .map(|c| engine.measure(&c.to_string(), 14.0, Font::Regular))
        .sum();
    engine.measure(pair, 14.0, Font::Regular) - apart
}

#[test]
fn japanese_kerning_that_sets_glyphs_together_is_not_counted() {
    // Browsers kern Japanese three ways (#1015), so a Japanese line is
    // measured no narrower than any of them draws it. The face kerns ー then
    // ノ by -60 units, す then 。 by -140 (which Chromium and WebKit apply,
    // across kana and punctuation) and く then く by -211 (WebKit alone).
    let engine = engine();
    for pair in ["ーノ", "す。", "くく", "ア。"] {
        let kerned = kerned(&engine, pair);
        assert!(kerned.abs() < 0.001, "{pair} kerned by {kerned} px");
    }
}

#[test]
fn japanese_kerning_that_sets_glyphs_apart_is_counted() {
    // The face kerns い then い by +15 units: 0.21 px at 14 px, which WebKit
    // applies. Measured without it, WebKit would draw the line wider.
    let engine = engine();
    let kerned = kerned(&engine, "いい");
    assert!((kerned - 0.21).abs() < 0.001, "いい kerned by {kerned} px");
}

#[test]
fn a_character_the_latin_face_lacks_comes_from_the_japanese_face() {
    // A kanji is one em wide in the Japanese face.
    let engine = engine();
    let width = engine.measure("自動", 14.0, Font::Regular);
    assert!((width - 28.0).abs() < 0.01, "自動 is {width}");
}

#[test]
fn wrapped_lines_fit_and_keep_every_word() {
    let engine = engine();
    let text = "The braking system architecture mitigates identified hazardous failures in every operating mode.";
    let lines = engine.wrap(text, 14.0, Font::Regular, 160.0);
    assert!(lines.len() > 2, "{lines:?}");
    for line in &lines {
        assert!(line.width <= 160.0, "{line:?}");
        assert_eq!(line.text, line.text.trim(), "{line:?}");
        let measured = engine.measure(&line.text, 14.0, Font::Regular);
        assert!((measured - line.width).abs() < 0.001, "{line:?}");
    }
    let joined: Vec<&str> = lines.iter().map(|line| line.text.as_str()).collect();
    assert_eq!(joined.join(" "), text);
}

#[test]
fn a_word_wider_than_the_line_is_broken_between_characters() {
    let engine = engine();
    let word = "Reasoning_ArchitectureAndVerification";
    let lines = engine.wrap(word, 14.0, Font::SemiBold, 120.0);
    assert!(lines.len() > 1, "{lines:?}");
    assert!(lines.iter().all(|line| line.width <= 120.0), "{lines:?}");
    let joined: String = lines.iter().map(|line| line.text.as_str()).collect();
    assert_eq!(joined, word);
}

#[test]
fn japanese_wraps_between_characters_and_a_newline_ends_a_line() {
    let engine = engine();
    let lines = engine.wrap(
        "自動運転車は導入するのに十分安全である。",
        14.0,
        Font::Regular,
        100.0,
    );
    assert!(lines.len() > 1, "{lines:?}");
    assert!(lines.iter().all(|line| line.width <= 100.0), "{lines:?}");
    let lines = engine.wrap("first\nsecond", 14.0, Font::Regular, 500.0);
    let texts: Vec<&str> = lines.iter().map(|line| line.text.as_str()).collect();
    assert_eq!(texts, ["first", "second"]);
    assert!(engine.wrap("", 14.0, Font::Regular, 100.0).is_empty());
}

#[test]
fn a_file_that_is_not_a_font_is_refused() {
    let refused = Fonts::new(
        b"not a font".to_vec(),
        testdata("fonts/IBMPlexSans-SemiBold.ttf"),
        testdata("fonts/AFTestSansJP-Regular.ttf"),
        testdata("fonts/AFTestSansJP-SemiBold.ttf"),
        testdata("fonts/IBMPlexMono-Regular.ttf"),
    );
    assert!(matches!(refused, Err(error) if error.face == af_layout::FaceName::SansRegular));
    let refused = Fonts::new(
        testdata("fonts/IBMPlexSans-Regular.ttf"),
        testdata("fonts/IBMPlexSans-SemiBold.ttf"),
        testdata("fonts/AFTestSansJP-Regular.ttf"),
        testdata("fonts/AFTestSansJP-SemiBold.ttf"),
        b"not a font".to_vec(),
    );
    assert!(matches!(refused, Err(error) if error.face == af_layout::FaceName::MonoRegular));
}

#[test]
fn an_identifier_is_set_in_plex_mono() {
    // Every Plex Mono advance is 600 units in 1,000 (DATUM decision 0027).
    let engine = engine();
    let width = engine.measure("cl_top", 100.0, Font::Mono);
    assert!((width - 360.0).abs() < 0.01, "cl_top is {width}");
    // Not the sans face, whose letters differ in width.
    let sans = engine.measure("cl_top", 100.0, Font::Regular);
    assert!((width - sans).abs() > 1.0, "mono {width}, sans {sans}");
}

#[test]
fn a_character_plex_mono_lacks_comes_from_the_faces_after_it() {
    // Plex Mono has no kanji: it is the Japanese face's, one em wide.
    let engine = engine();
    let width = engine.measure("G自", 100.0, Font::Mono);
    assert!((width - 160.0).abs() < 0.01, "G自 is {width}");
}

#[test]
fn every_identifier_in_the_diagram_is_measured_in_plex_mono() {
    let mut engine = engine();
    let diagram = engine.layout(&sample_view("sacm_example_core_argument.sacm.xmi", "en"));
    let size = Style::default().identifier_size;
    let identifiers: Vec<_> = diagram
        .nodes
        .iter()
        .flat_map(|node| &node.text)
        .filter(|line| line.role == TextRole::Identifier)
        .collect();
    assert_eq!(identifiers.len(), diagram.nodes.len());
    for line in identifiers {
        let mono = engine.measure(&line.text, size, Font::Mono);
        assert!((line.width - mono).abs() < 0.001, "{line:?} against {mono}");
        assert_eq!(line.weight, Weight::Regular, "{line:?}");
    }
}

// ===== The core sample =====

#[test]
fn the_core_sample_is_drawn_as_the_plan_expects() {
    let view = sample_view("sacm_example_core_argument.sacm.xmi", "en");
    let diagram = engine().layout(&view);
    assert_eq!(diagram.nodes.len(), 8);
    assert_eq!(diagram.edges.len(), 7);

    let top = node(&diagram, "cl_top");
    let context = node(&diagram, "ctx_1");
    assert!((context.shape.rect.centre().y - top.shape.rect.centre().y).abs() < 0.01);
    assert!(context.bounds.x >= top.bounds.right());
    assert!(node(&diagram, "ar_1").bounds.y >= top.bounds.bottom());

    let undeveloped = node(&diagram, "cl_sub_2");
    assert!(
        undeveloped
            .decorators
            .iter()
            .any(|decorator| matches!(decorator, Decorator::Undeveloped { .. }))
    );
    let assumption = node(&diagram, "cl_assumption_1");
    assert!(
        assumption
            .decorators
            .iter()
            .any(|decorator| matches!(decorator, Decorator::Letter { text: 'A', .. }))
    );

    for edge in &diagram.edges {
        let expected = match edge.kind {
            EdgeKind::SupportedBy => Arrowhead::Filled,
            EdgeKind::InContextOf => Arrowhead::Hollow,
            EdgeKind::Challenge | EdgeKind::Neutral => Arrowhead::Open,
        };
        assert_eq!(edge.arrowhead, expected, "{}", edge.relationship);
        assert_eq!(edge.style, LineStyle::Solid);
    }
    // The text shows identifier, name and statement.
    let texts: Vec<&str> = top.text.iter().map(|line| line.text.as_str()).collect();
    assert_eq!(texts.first(), Some(&"cl_top"));
    assert!(texts.contains(&"TopClaim"));
}

// ===== Every sample =====

#[test]
fn the_layout_is_deterministic() {
    for name in SAMPLES {
        let view = sample_view(name, "en");
        let first = engine().layout(&view);
        let mut warm = engine();
        warm.layout(&view);
        assert_eq!(first, warm.layout(&view), "{name}");
    }
}

#[test]
fn every_node_and_edge_of_the_view_is_drawn() {
    for name in SAMPLES {
        let view = sample_view(name, "en");
        let diagram = engine().layout(&view);
        // A shared leaf's copies (#996) are next to each other, where it is
        // in the view's order.
        let mut ids: Vec<&str> = diagram.nodes.iter().map(|node| node.id.as_str()).collect();
        ids.dedup();
        let expected: Vec<&str> = view.nodes.iter().map(|node| node.id.as_str()).collect();
        assert_eq!(ids, expected, "{name}");
        assert_eq!(diagram.edges.len(), view.edges.len(), "{name}");
        let once = engine_once().layout(&view);
        let ids: Vec<&str> = once.nodes.iter().map(|node| node.id.as_str()).collect();
        assert_eq!(ids, expected, "{name}: drawn once");
        assert!(once.nodes.iter().all(|node| node.copy_under.is_none()));
    }
}

#[test]
fn no_two_nodes_overlap() {
    for name in SAMPLES {
        let diagram = engine().layout(&sample_view(name, "en"));
        for (i, a) in diagram.nodes.iter().enumerate() {
            for b in &diagram.nodes[i + 1..] {
                assert!(
                    !a.bounds.overlaps(&b.bounds),
                    "{name}: {} and {} overlap",
                    a.id,
                    b.id
                );
            }
        }
    }
}

/// Whether `point` is on the node's outline, or, for a line leaving or
/// entering the bottom centre where a mark is, on the mark's lower edge: the
/// diamond's lower edges, the triangle's base, or the contract symbol's
/// bottom or its lower tab's.
fn on_outline_or_mark(node: &DiagramNode, point: Point) -> bool {
    let below = |(centre, half): (Point, f32), diamond: bool| {
        let across = (point.x - centre.x).abs();
        let lowest = if diamond {
            centre.y + half - across
        } else {
            centre.y
        };
        across <= half && (point.y - lowest).abs() < 0.05
    };
    node.shape.outline_distance(point) < 0.05
        || mark(node, true).is_some_and(|m| below(m, true))
        || mark(node, false).is_some_and(|m| below(m, false))
        || contract_mark(node).is_some_and(|(symbol, [_, tab])| {
            [symbol, tab].iter().any(|part| {
                point.x >= part.x - 0.05
                    && point.x <= part.right() + 0.05
                    && (point.y - part.bottom()).abs() < 0.05
            })
        })
}

#[test]
fn edges_start_and_end_on_their_nodes_outlines() {
    for name in SAMPLES {
        let diagram = engine().layout(&sample_view(name, "en"));
        for edge in &diagram.edges {
            let from = node(&diagram, &edge.from);
            let start = edge.points[0];
            let tip = edge.head[0];
            assert!(
                on_outline_or_mark(from, start),
                "{name}: {} starts off {}",
                edge.relationship,
                from.id
            );
            if edge.to_relationship {
                // A challenge of a relationship ends on that relationship's line.
                let off = distance_to_line(first_edge(&diagram, &edge.to), tip);
                assert!(
                    off < 0.05,
                    "{name}: {} ends {off} off the line of {}",
                    edge.relationship,
                    edge.to
                );
                continue;
            }
            let to = to_node(&diagram, edge);
            assert!(
                on_outline_or_mark(to, tip),
                "{name}: {} ends off {}",
                edge.relationship,
                to.id
            );
        }
    }
}

#[test]
fn children_sit_below_their_parent_and_context_beside_it() {
    for name in SAMPLES {
        let diagram = engine().layout(&sample_view(name, "en"));
        let mut placed = 0;
        for edge in diagram.edges.iter().filter(|edge| !edge.to_relationship) {
            let parent = node(&diagram, &edge.from);
            let child = to_node(&diagram, edge);
            match edge.placement {
                Placement::Below => {
                    assert!(
                        child.bounds.y >= parent.bounds.bottom(),
                        "{name}: {} not below {}",
                        child.id,
                        parent.id
                    );
                    placed += 1;
                }
                Placement::Beside => {
                    // In a lane on either side, from the parent's row down.
                    let (a, b) = (parent.shape.rect.centre().y, child.shape.rect.centre().y);
                    assert!(b >= a - 0.01, "{name}: {} above {}", child.id, parent.id);
                    assert!(
                        child.bounds.x >= parent.bounds.right()
                            || child.bounds.right() <= parent.bounds.x,
                        "{name}: {} not beside {}",
                        child.id,
                        parent.id
                    );
                    if edge.kind == EdgeKind::InContextOf {
                        placed += 1;
                    }
                }
                Placement::Challenger | Placement::None => {}
            }
        }
        assert!(placed > 0, "{name}: no edge placed anything");
    }
}

#[test]
fn text_stays_inside_its_shape() {
    for (name, language) in [
        ("sacm_example_core_argument.sacm.xmi", "en"),
        ("oasc-ja.sacm.xmi", "ja"),
        ("safety-case-sanitized-strict.sacm.xmi", "en"),
    ] {
        let diagram = engine().layout(&sample_view(name, language));
        for node in &diagram.nodes {
            for line in &node.text {
                let top = line.baseline - line.size;
                let bottom = line.baseline + line.size * 0.25;
                for corner in [
                    Point { x: line.x, y: top },
                    Point {
                        x: line.x + line.width,
                        y: top,
                    },
                    Point {
                        x: line.x,
                        y: bottom,
                    },
                    Point {
                        x: line.x + line.width,
                        y: bottom,
                    },
                ] {
                    assert!(
                        inside(node, corner),
                        "{name}: {:?} leaves {} ({:?})",
                        line.text,
                        node.id,
                        node.kind
                    );
                }
            }
        }
    }
}

#[test]
fn the_large_case_draws_its_justifications_as_ellipses() {
    let diagram = engine().layout(&sample_view("safety-case-sanitized-strict.sacm.xmi", "en"));
    let ellipses = diagram
        .nodes
        .iter()
        .filter(|node| node.kind == NodeKind::Justification)
        .filter(|node| matches!(node.shape.kind, af_layout::ShapeKind::Ellipse))
        .map(|node| node.id.as_str())
        .collect::<std::collections::HashSet<_>>()
        .len();
    assert_eq!(ellipses, 13);
    let neutral = diagram
        .nodes
        .iter()
        .filter(|node| matches!(node.shape.kind, af_layout::ShapeKind::Neutral))
        .count();
    assert_eq!(neutral, 20);
}

#[test]
fn measurements_are_kept_and_dropped_with_the_style() {
    let view = sample_view("open-autonomy-safety-case.updated.v2.sacm.xmi", "en");
    let mut engine = engine();
    engine.layout(&view);
    let kept = engine.cached_texts();
    assert!(kept > 0);
    engine.layout(&view);
    assert_eq!(
        engine.cached_texts(),
        kept,
        "a second layout measured again"
    );
    engine.set_style(Style {
        text_size: 16.0,
        ..Style::default()
    });
    assert_eq!(engine.cached_texts(), 0);
}

#[test]
fn a_larger_text_size_makes_larger_nodes() {
    let view = sample_view("sacm_example_core_argument.sacm.xmi", "en");
    let small = engine().layout(&view);
    let mut large_engine = Engine::new(
        fonts(),
        Style {
            text_size: 18.0,
            text_line_height: 26.0,
            ..Style::default()
        },
    );
    let large = large_engine.layout(&view);
    let height = |diagram: &Diagram| node(diagram, "cl_top").shape.rect.height;
    assert!(height(&large) > height(&small));
}

/// The plan's budget for native layout, in a release build. Run with
/// `cargo test --release -p af-layout --test layout -- --ignored`.
#[test]
#[ignore = "a timing check: run it in release on the development machine"]
fn native_layout_is_within_budget() {
    for (name, budget_ms) in [
        ("sacm_example_core_argument.sacm.xmi", 10.0),
        ("safety-case-sanitized-strict.sacm.xmi", 300.0),
    ] {
        let view = sample_view(name, "en");
        let fonts = fonts();
        let mut best = f64::INFINITY;
        for _ in 0..5 {
            let mut engine = Engine::new(fonts.clone(), Style::default());
            let start = std::time::Instant::now();
            engine.layout(&view);
            best = best.min(start.elapsed().as_secs_f64() * 1000.0);
        }
        println!("{name}: first layout {best:.2} ms (budget {budget_ms} ms)");
        assert!(
            best <= budget_ms,
            "{name}: {best:.2} ms over {budget_ms} ms"
        );
    }
}

// ===== Found by the code review =====

#[test]
fn trailing_newline_and_spaces_add_no_line_and_blank_lines_between_are_kept() {
    let engine = engine();
    let lines = engine.wrap("Statement text\n    ", 14.0, Font::Regular, 500.0);
    let texts: Vec<&str> = lines.iter().map(|line| line.text.as_str()).collect();
    assert_eq!(texts, ["Statement text"]);
    let lines = engine.wrap("a\n\nb", 14.0, Font::Regular, 500.0);
    let texts: Vec<&str> = lines.iter().map(|line| line.text.as_str()).collect();
    assert_eq!(texts, ["a", "", "b"]);
}

#[test]
fn a_wrapped_line_is_as_full_as_it_can_be() {
    // Greedy wrapping: no line could take the next line's first word.
    let engine = engine();
    let text = "Verification activities demonstrate that the braking requirements are satisfied in every mode we know of today.";
    let lines = engine.wrap(text, 14.0, Font::Regular, 150.0);
    for pair in lines.windows(2) {
        let next_word = pair[1].text.split(' ').next().unwrap_or_default();
        let joined = format!("{} {next_word}", pair[0].text);
        assert!(
            engine.measure(&joined, 14.0, Font::Regular) > 150.0,
            "{:?} could have taken {next_word:?}",
            pair[0].text
        );
    }
}

#[test]
fn the_bounds_hold_every_edge_too() {
    // An edge from a node to itself loops out past the node.
    let text = r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="C"/>
  <argumentPackage xmi:id="p"><name content="P"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="g"><name content="g"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="i" source="g" target="g"><name content="i"/></argumentElement>
  </argumentPackage>
</sacm:AssuranceCasePackage>"#;
    let document = match xmi::read(
        text.as_bytes(),
        &ReadOptions::default().with_mode(Mode::Strict),
    ) {
        Ok(output) => output.into_document(),
        Err(error) => panic!("setup: {error:?}"),
    };
    let diagram = engine().layout(&view(&document, "en"));
    let b = diagram.bounds;
    for edge in &diagram.edges {
        for point in edge.points.iter().chain(&edge.head) {
            assert!(
                point.x >= b.x && point.x <= b.right() && point.y >= b.y && point.y <= b.bottom(),
                "{point:?} is outside {b:?}"
            );
        }
    }
}

#[test]
fn indented_text_starts_with_its_first_word() {
    let engine = engine();
    let lines = engine.wrap("\n  The system is safe", 14.0, Font::Regular, 120.0);
    // Without its indentation it fits on one line.
    let texts: Vec<&str> = lines.iter().map(|line| line.text.as_str()).collect();
    assert_eq!(texts, ["The system is safe"]);
    let lines = engine.wrap(
        "   Averyveryverylongwordthatmustbreak",
        14.0,
        Font::Regular,
        120.0,
    );
    assert!(lines.iter().all(|line| !line.text.is_empty()), "{lines:?}");
    assert!(lines[0].text.starts_with('A'), "{lines:?}");
    let lines = engine.wrap(
        "abc\n   Averyveryverylongwordthatmustbreak",
        14.0,
        Font::Regular,
        120.0,
    );
    assert_eq!(lines[0].text, "abc");
    assert!(lines[1].text.starts_with('A'), "{lines:?}");
}

#[test]
fn a_cycle_is_rooted_at_its_first_node_that_is_not_only_context() {
    // G1 and G2 support each other; C1 is G2's context and comes first.
    let text = r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="C"/>
  <argumentPackage xmi:id="p"><name content="P"/>
    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="c1"><name content="c1"/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="g1"><name content="g1"/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="g2"><name content="g2"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="i1" source="g2" target="g1"><name content="i1"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="i2" source="g1" target="g2"><name content="i2"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedContext" xmi:id="x1" source="c1" target="g2"><name content="x1"/></argumentElement>
  </argumentPackage>
</sacm:AssuranceCasePackage>"#;
    let document = match xmi::read(
        text.as_bytes(),
        &ReadOptions::default().with_mode(Mode::Strict),
    ) {
        Ok(output) => output.into_document(),
        Err(error) => panic!("setup: {error:?}"),
    };
    let diagram = engine().layout(&view(&document, "en"));
    let context = diagram.edges.iter().find(|edge| edge.relationship == "x1");
    assert_eq!(context.map(|edge| edge.placement), Some(Placement::Beside));
}

#[test]
fn blank_lines_before_only_spaces_are_dropped() {
    let engine = engine();
    for text in ["Statement text\n\n    ", "Statement text\n\n\n"] {
        let lines = engine.wrap(text, 14.0, Font::Regular, 500.0);
        let texts: Vec<&str> = lines.iter().map(|line| line.text.as_str()).collect();
        assert_eq!(texts, ["Statement text"], "{text:?}");
    }
}

#[test]
fn a_size_that_is_not_a_number_changes_nothing() {
    let mut engine = engine();
    let unresolved = Style {
        text_size: f32::NAN,
        ..Style::default()
    };
    assert!(!engine.set_style(unresolved));
    assert!(
        !engine.set_style(unresolved),
        "NaN is never equal to itself"
    );
    assert_eq!(engine.style(), Style::default());
    assert!(engine.set_style(Style {
        text_size: 16.0,
        ..Style::default()
    }));
}

// ===== Lanes, challenges and the lines between =====

fn case_view(body: &str) -> View {
    let text = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="C"/>
  <argumentPackage xmi:id="p"><name content="P"/>
    {body}
  </argumentPackage>
</sacm:AssuranceCasePackage>"#
    );
    match xmi::read(
        text.as_bytes(),
        &ReadOptions::default().with_mode(Mode::Strict),
    ) {
        Ok(output) => view(output.document(), "en"),
        Err(error) => panic!("setup: {error:?}"),
    }
}

fn element(kind: &str, id: &str, attributes: &str) -> String {
    format!(
        r#"<argumentElement xmi:type="sacm:{kind}" xmi:id="{id}"{attributes}><name content="{id}"/></argumentElement>"#
    )
}

#[test]
fn no_line_crosses_a_node() {
    // Every line, also those that placed nothing: a second parent's, a
    // cycle's closing line, a context of two nodes. The check itself is
    // shown to see such a line in `the_geometry_check_finds_each_defect_made_by_hand`.
    for name in SAMPLES {
        let report = check(&engine().layout(&sample_view(name, "en")));
        assert_eq!(report.edge_node_intersections, [], "{name}");
    }
}

#[test]
fn a_line_that_closes_a_cycle_goes_around_the_nodes_and_keeps_its_direction() {
    // a <- b <- c <- a: the search from a meets a again at c's line, which
    // places nothing. It is drawn, from c to a, and not through b.
    let diagram = engine().layout(&case_view(
        &[
            element("Claim", "a", ""),
            element("Claim", "b", ""),
            element("Claim", "c", ""),
            element("AssertedInference", "i1", r#" source="b" target="a""#),
            element("AssertedInference", "i2", r#" source="c" target="b""#),
            element("AssertedInference", "i3", r#" source="a" target="c""#),
        ]
        .concat(),
    ));
    let closing = first_edge(&diagram, "i3");
    assert_eq!(closing.placement, Placement::None);
    assert_eq!((closing.from.as_str(), closing.to.as_str()), ("c", "a"));
    assert!(
        node(&diagram, "c")
            .shape
            .outline_distance(closing.points[0])
            < 0.05
    );
    assert!(node(&diagram, "a").shape.outline_distance(closing.head[0]) < 0.05);
    let between = node(&diagram, "b");
    assert!(
        !along(closing)
            .iter()
            .any(|point| well_inside(between, *point))
    );
    // The line runs across and down only, its corners rounded.
    assert!(closing.points.len() > 2);
}

#[test]
fn a_node_supported_from_two_rows_hangs_below_the_lower() {
    // Sn3 supports G2 directly and through G5, a row lower. It sits below
    // G5, so every line of support into it runs down.
    let diagram = engine_once().layout(&sample_view("gallery-shared-support.sacm.xmi", "en"));
    let (g2, g5, sn3) = (
        node(&diagram, "G2"),
        node(&diagram, "G5"),
        node(&diagram, "Sn3"),
    );
    assert!(g5.bounds.y >= g2.bounds.bottom());
    assert!(sn3.bounds.y >= g5.bounds.bottom());
    let from = |parent: &str| {
        diagram
            .edges
            .iter()
            .find(|edge| edge.from == parent && edge.to == "Sn3")
            .unwrap_or_else(|| panic!("no line {parent} to Sn3"))
    };
    assert_eq!(from("G5").placement, Placement::Below);
    assert_eq!(from("G2").placement, Placement::None);
    // Both are support, in GSN direction, ending on Sn3.
    for parent in ["G2", "G5"] {
        let edge = from(parent);
        assert_eq!(edge.kind, EdgeKind::SupportedBy);
        assert_eq!(edge.arrowhead, Arrowhead::Filled);
        assert!(sn3.shape.outline_distance(edge.head[0]) < 0.05);
    }
    // The outline agrees with the picture: Sn3 under G5.
    let view = sample_view("gallery-shared-support.sacm.xmi", "en");
    let rows = af_layout::outline(&view);
    let at = |id: &str| {
        rows.iter()
            .position(|row| view.nodes[row.node].id == id && !row.reference)
            .unwrap_or_else(|| panic!("{id} not in the outline"))
    };
    assert_eq!(rows[at("Sn3")].level, rows[at("G5")].level + 1);
    assert!(at("G5") < at("Sn3"));
}

#[test]
fn the_outline_lists_a_node_under_each_parent_its_other_rows_references() {
    // Sn2 is supported by G4 (which places it), G6 and G3 (SP8).
    let view = sample_view("gallery-shared-support.sacm.xmi", "en");
    let rows = af_layout::outline(&view);
    let id = |row: &af_layout::OutlineRow| view.nodes[row.node].id.as_str();
    // Every node has one row that is not a reference.
    for (index, node) in view.nodes.iter().enumerate() {
        let own = rows
            .iter()
            .filter(|row| row.node == index && !row.reference)
            .count();
        assert_eq!(own, 1, "{}", node.id);
    }
    // The parent of a row: the nearest row before it a level up.
    let parent = |at: usize| {
        rows[..at]
            .iter()
            .rev()
            .find(|row| row.level + 1 == rows[at].level)
            .map(|row| id(row).to_owned())
    };
    let mut under: Vec<(String, bool)> = rows
        .iter()
        .enumerate()
        .filter(|(_, row)| id(row) == "Sn2")
        .map(|(at, row)| (parent(at).unwrap_or_default(), row.reference))
        .collect();
    under.sort();
    assert_eq!(
        under,
        vec![
            ("G3".to_owned(), true),
            ("G4".to_owned(), false),
            ("G6".to_owned(), true)
        ]
    );
    // A reference is a leaf: nothing is listed under it.
    for (at, row) in rows.iter().enumerate() {
        if row.reference {
            assert!(rows.get(at + 1).is_none_or(|next| next.level <= row.level));
        }
    }
}

#[test]
fn a_reference_by_context_comes_with_context_and_one_by_support_with_support() {
    // C2 is context of G2 (which places it) and of G3; G4 is under S2
    // (which places it) and S3.
    let view = sample_view("review-packets.sacm.xmi", "en");
    let rows = af_layout::outline(&view);
    let at = |id: &str, reference: bool| {
        rows.iter()
            .position(|row| view.nodes[row.node].id == id && row.reference == reference)
            .unwrap_or_else(|| panic!("{id} {reference}"))
    };
    // Under G3: the reference to C2 before G3's Strategies.
    assert!(at("G3", false) < at("C2", true));
    assert!(at("C2", true) < at("S2", false));
    // Under S3: the reference to G4 after S3's own Goal.
    assert!(at("G6", false) < at("G4", true));
    assert_eq!(rows[at("G4", true)].level, rows[at("S3", false)].level + 1);
}

#[test]
fn two_lines_into_one_node_enter_apart() {
    // Sn2 is supported by G4 (which places it), G6 and G3: three arrowheads,
    // none on another.
    let diagram = engine().layout(&sample_view("gallery-shared-support.sacm.xmi", "en"));
    let tips: Vec<Point> = diagram
        .edges
        .iter()
        .filter(|edge| edge.to == "Sn2")
        .map(|edge| edge.head[0])
        .collect();
    assert_eq!(tips.len(), 3);
    for (i, a) in tips.iter().enumerate() {
        for b in &tips[i + 1..] {
            assert!((a.x - b.x).hypot(a.y - b.y) > 12.0, "{a:?} and {b:?}");
        }
    }
}

#[test]
fn context_takes_both_sides_and_stacks_from_its_node_down() {
    let diagram = engine().layout(&sample_view("challenges.sacm.xmi", "en"));
    let top = node(&diagram, "g_top");
    let first = node(&diagram, "c_scope");
    let second = node(&diagram, "c_definition");
    let third = node(&diagram, "a_maintained");
    let level = |a: &DiagramNode, b: &DiagramNode| {
        (a.shape.rect.centre().y - b.shape.rect.centre().y).abs() < 0.01
    };
    // The first on the right, the second on the left, both level with it.
    assert!(first.bounds.x >= top.bounds.right());
    assert!(second.bounds.right() <= top.bounds.x);
    assert!(level(first, top) && level(second, top));
    // The third is under the first, their near sides in line.
    assert!(third.bounds.y >= first.bounds.bottom());
    assert!((third.shape.rect.x - first.shape.rect.x).abs() < 0.01);
    // What is beside a node pushes its children down, not sideways.
    let strategy = node(&diagram, "s_hazards");
    assert!(strategy.bounds.y >= third.bounds.bottom());
    assert!((strategy.shape.rect.centre().x - top.shape.rect.centre().x).abs() < 0.01);
}

#[test]
fn a_challenge_sits_by_what_it_challenges_and_points_at_it() {
    let diagram = engine().layout(&sample_view("challenges.sacm.xmi", "en"));
    for edge in &diagram.edges {
        if edge.kind == EdgeKind::Challenge {
            assert_eq!(edge.style, LineStyle::Dashed, "{}", edge.relationship);
            assert_eq!(edge.arrowhead, Arrowhead::Open, "{}", edge.relationship);
            assert_eq!(
                edge.placement,
                Placement::Challenger,
                "{}",
                edge.relationship
            );
        } else {
            assert_eq!(edge.style, LineStyle::Solid, "{}", edge.relationship);
        }
    }
    let beside = |a: &DiagramNode, b: &DiagramNode| {
        a.bounds.x >= b.bounds.right() || a.bounds.right() <= b.bounds.x
    };

    // Of a claim: in a lane beside it.
    let (claim, counter) = (node(&diagram, "g_trap"), node(&diagram, "cg_thin"));
    assert!(beside(counter, claim));
    assert!(counter.bounds.y < claim.bounds.bottom() && claim.bounds.y < counter.bounds.bottom());
    assert!(
        claim
            .shape
            .outline_distance(first_edge(&diagram, "k_thin").head[0])
            < 0.05
    );

    // Of a context, which is itself in a lane: under it.
    let (context, counter) = (node(&diagram, "c_definition"), node(&diagram, "ce_audit"));
    assert!(counter.bounds.y >= context.bounds.bottom());
    assert!(
        context
            .shape
            .outline_distance(first_edge(&diagram, "k_audit").head[0])
            < 0.05
    );

    // Of the line down into a node: beside that line, between its ends.
    let (goal, evidence) = (node(&diagram, "g_trap"), node(&diagram, "sn_trials"));
    let counter = node(&diagram, "cg_sample");
    assert!(counter.bounds.y >= goal.bounds.bottom());
    assert!(counter.bounds.bottom() <= evidence.bounds.y);
    let tip = first_edge(&diagram, "k_sample").head[0];
    assert!((tip.x - evidence.shape.rect.centre().x).abs() < 0.01);
    assert!((tip.y - counter.shape.rect.centre().y).abs() < 0.01);

    // Of an inference with a Strategy: at its first edge, the one into the
    // Strategy.
    let tip = first_edge(&diagram, "k_complete").head[0];
    let into_strategy = first_edge(&diagram, "i_hazards");
    assert_eq!(into_strategy.to, "s_hazards");
    assert!(distance_to_line(into_strategy, tip) < 0.05);

    // Of the line out to a context: under the context, its arrow coming up
    // between the context and its node.
    let (top, context) = (node(&diagram, "g_top"), node(&diagram, "c_scope"));
    let counter = node(&diagram, "cg_scope");
    assert!(counter.bounds.y >= context.bounds.bottom());
    let tip = first_edge(&diagram, "k_scope").head[0];
    assert!(tip.x > top.bounds.right() && tip.x < context.bounds.x);
    assert!(distance_to_line(first_edge(&diagram, "x_scope"), tip) < 0.05);

    // Of a challenge: at the dashed line it challenges.
    let tip = first_edge(&diagram, "k_rebuttal").head[0];
    assert!(distance_to_line(first_edge(&diagram, "k_thin"), tip) < 0.05);
}

#[test]
fn a_bent_line_ends_straight_for_its_arrowhead() {
    for name in SAMPLES {
        let diagram = engine().layout(&sample_view(name, "en"));
        for edge in diagram.edges.iter().filter(|edge| edge.points.len() > 2) {
            let line = line(edge);
            let (tip, before) = (line[line.len() - 1], line[line.len() - 2]);
            let earlier = line[line.len() - 3];
            let run = (tip.x - earlier.x).hypot(tip.y - earlier.y);
            let turn = (tip.x - before.x) * (before.y - earlier.y)
                - (tip.y - before.y) * (before.x - earlier.x);
            assert!(
                turn.abs() < 0.01 && run >= 10.0,
                "{name}: {} bends under its arrowhead",
                edge.relationship
            );
        }
    }
}

#[test]
fn challenges_that_point_at_each_other_are_still_drawn() {
    let diagram = engine().layout(&case_view(
        &[
            element("Claim", "g", ""),
            element("Claim", "a", ""),
            element("Claim", "b", ""),
            element(
                "AssertedInference",
                "k0",
                r#" source="a" target="g" isCounter="true""#,
            ),
            element(
                "AssertedInference",
                "k1",
                r#" source="a" target="k2" isCounter="true""#,
            ),
            element(
                "AssertedInference",
                "k2",
                r#" source="b" target="k1" isCounter="true""#,
            ),
        ]
        .concat(),
    ));
    assert_eq!(diagram.edges.len(), 3);
    for edge in &diagram.edges {
        assert!(edge.points.len() >= 2, "{}", edge.relationship);
        for point in edge.points.iter().chain(&edge.head) {
            assert!(
                point.x.is_finite() && point.y.is_finite(),
                "{}",
                edge.relationship
            );
        }
    }
}

#[test]
fn a_neutral_edge_is_dotted_and_keeps_its_end_in_the_tree() {
    // A cited inference is still drawn below its conclusion (E9).
    let diagram = engine().layout(&case_view(
        &[
            element("Claim", "top", ""),
            element("Claim", "sub", ""),
            element(
                "AssertedInference",
                "i",
                r#" source="sub" target="top" isCitation="true""#,
            ),
        ]
        .concat(),
    ));
    let edge = first_edge(&diagram, "i");
    assert_eq!(edge.kind, EdgeKind::Neutral);
    assert_eq!(edge.style, LineStyle::Dotted);
    assert_eq!(edge.arrowhead, Arrowhead::Open);
    assert_eq!(edge.placement, Placement::Below);
    assert!(node(&diagram, "sub").bounds.y >= node(&diagram, "top").bounds.bottom());
}

#[test]
fn an_assumption_reached_by_support_still_sits_beside_its_goal() {
    // The core sample reaches its Assumption by an AssertedInference. GSN
    // puts an Assumption beside its goal; the line stays as the file says.
    let diagram = engine().layout(&sample_view("sacm_example_core_argument.sacm.xmi", "en"));
    let (goal, assumption) = (
        node(&diagram, "cl_sub_1"),
        node(&diagram, "cl_assumption_1"),
    );
    let level = (goal.shape.rect.centre().y - assumption.shape.rect.centre().y).abs() < 0.01;
    assert!(level, "not level with its goal");
    assert!(
        assumption.bounds.x >= goal.bounds.right() || assumption.bounds.right() <= goal.bounds.x
    );
    let edge = first_edge(&diagram, "inf_2");
    assert_eq!(edge.placement, Placement::Beside);
    assert_eq!(edge.kind, EdgeKind::SupportedBy);
    assert_eq!(edge.arrowhead, Arrowhead::Filled);
    // The evidence is still below.
    assert!(node(&diagram, "ev_1").bounds.y >= goal.bounds.bottom());
}

// ===== The geometry check =====

#[test]
fn the_geometry_check_passes_every_sample_on_overlap_and_text() {
    for name in SAMPLES {
        let language = if name.contains("ja") { "ja" } else { "en" };
        let report = check(&engine().layout(&sample_view(name, language)));
        assert_eq!(report.node_overlaps, [], "{name}");
        assert_eq!(report.text_escapes, [], "{name}");
    }
}

/// The check judges geometry, so it is shown wrong geometry: a valid layout
/// broken by hand in each way it must find. A check that cannot fail checks
/// nothing.
#[test]
fn the_geometry_check_finds_each_defect_made_by_hand() {
    let valid = engine().layout(&sample_view("sacm_example_core_argument.sacm.xmi", "en"));
    let report = check(&valid);
    assert!(report.is_valid(), "{report:?}");
    assert_eq!(report.edge_crossings, 0);
    assert_eq!((report.nodes, report.edges), (8, 7));

    // A node moved onto another.
    let mut overlapping = valid.clone();
    let on = node(&overlapping, "cl_sub_2").bounds;
    let moved = overlapping
        .nodes
        .iter_mut()
        .find(|node| node.id == "ev_1")
        .map(|node| node.bounds = on);
    assert!(moved.is_some());
    let report = check(&overlapping);
    assert!(!report.is_valid());
    assert!(
        report
            .node_overlaps
            .iter()
            .any(|(a, b)| [a.as_str(), b.as_str()].contains(&"ev_1")
                && [a.as_str(), b.as_str()].contains(&"cl_sub_2")),
        "{report:?}"
    );

    // A line from cl_top to ar_1 sent through ev_1, which it does not join.
    let mut through = valid.clone();
    let detour = node(&through, "ev_1").shape.rect.centre();
    let edge = through
        .edges
        .iter_mut()
        .find(|edge| edge.from == "cl_top" && edge.to == "ar_1");
    let Some(edge) = edge else {
        panic!("no edge cl_top to ar_1")
    };
    let start = edge.points[0];
    edge.points = vec![start, detour, edge.head[0]];
    edge.bounds = af_layout::Rect {
        x: -1e4,
        y: -1e4,
        width: 2e4,
        height: 2e4,
    };
    let report = check(&through);
    assert!(!report.is_valid());
    assert!(
        report
            .edge_node_intersections
            .iter()
            .any(|i| i.node == "ev_1"),
        "{report:?}"
    );
    // Its own ends are not counted.
    assert!(
        !report
            .edge_node_intersections
            .iter()
            .any(|i| i.node == "cl_top" || i.node == "ar_1"),
        "{report:?}"
    );

    // A line of text pushed out of its node.
    let mut escaping = valid.clone();
    escaping.nodes[0].text[0].x += 400.0;
    let report = check(&escaping);
    assert_eq!(report.text_escapes.len(), 1, "{report:?}");
    assert_eq!(report.text_escapes[0].node, escaping.nodes[0].id);

    // Two lines across each other: counted, not a defect.
    let mut crossing = valid.clone();
    let (a, b) = (Point { x: 0.0, y: 0.0 }, Point { x: 100.0, y: 100.0 });
    let (c, d) = (Point { x: 0.0, y: 100.0 }, Point { x: 100.0, y: 0.0 });
    let whole = af_layout::Rect {
        x: 0.0,
        y: 0.0,
        width: 100.0,
        height: 100.0,
    };
    for (edge, (from, to)) in crossing.edges.iter_mut().zip([(a, b), (c, d)]) {
        edge.points = vec![from];
        edge.head[0] = to;
        edge.bounds = whole;
    }
    let report = check(&crossing);
    assert_eq!(report.edge_crossings, 1, "{report:?}");
    // Lines that only meet at an end do not cross.
    let mut touching = crossing.clone();
    touching.edges[1].points = vec![b];
    touching.edges[1].head[0] = Point { x: 200.0, y: 0.0 };
    assert_eq!(check(&touching).edge_crossings, 0);
}

#[test]
fn a_neutral_link_does_not_take_a_node_from_its_support() {
    // X is supported by the root G1, and reached neutral (a cited
    // inference, E9) from G2 under G1. The support places X, in G2's row; the
    // neutral line is routed to it.
    let diagram = engine().layout(&case_view(
        &[
            element("Claim", "g1", ""),
            element("Claim", "g2", ""),
            element("Claim", "x", ""),
            element("AssertedInference", "i2", r#" source="g2" target="g1""#),
            element("AssertedInference", "i1", r#" source="x" target="g1""#),
            element(
                "AssertedInference",
                "i3",
                r#" source="x" target="g2" isCitation="true""#,
            ),
        ]
        .concat(),
    ));
    assert_eq!(first_edge(&diagram, "i1").placement, Placement::Below);
    assert_eq!(first_edge(&diagram, "i3").kind, EdgeKind::Neutral);
    assert_ne!(first_edge(&diagram, "i3").placement, Placement::Below);
    let (x, g2) = (node(&diagram, "x"), node(&diagram, "g2"));
    assert!(
        (x.shape.rect.y - g2.shape.rect.y).abs() < 0.01,
        "x is in g2's row"
    );
}

#[test]
fn five_lines_into_one_node_enter_apart() {
    // X is supported by five goals in a row: one places it, and four lines
    // come into its top from one side. No arrowhead is on another.
    let mut body = vec![element("Claim", "r", ""), element("Claim", "x", "")];
    for n in 1..=5 {
        body.push(element("Claim", &format!("g{n}"), ""));
        body.push(element(
            "AssertedInference",
            &format!("r{n}"),
            &format!(r#" source="g{n}" target="r""#),
        ));
    }
    for n in 1..=5 {
        body.push(element(
            "AssertedInference",
            &format!("x{n}"),
            &format!(r#" source="x" target="g{n}""#),
        ));
    }
    let diagram = engine().layout(&case_view(&body.concat()));
    let tips: Vec<Point> = diagram
        .edges
        .iter()
        .filter(|edge| edge.to == "x")
        .map(|edge| edge.head[0])
        .collect();
    assert_eq!(tips.len(), 5);
    for (i, a) in tips.iter().enumerate() {
        for b in &tips[i + 1..] {
            assert!((a.x - b.x).hypot(a.y - b.y) > 8.0, "{a:?} and {b:?}");
        }
    }
}

/// How far two straight runs lie along each other, on the same line: both
/// across or both down, within 2 px, and overlapping.
fn run_along(a: (Point, Point), b: (Point, Point)) -> f32 {
    let across = |p: (Point, Point)| (p.0.y - p.1.y).abs() < 0.5;
    let down = |p: (Point, Point)| (p.0.x - p.1.x).abs() < 0.5;
    let overlap = |lo: f32, hi: f32, rlo: f32, rhi: f32| (hi.min(rhi) - lo.max(rlo)).max(0.0);
    if across(a) && across(b) && (a.0.y - b.0.y).abs() < 2.0 {
        overlap(
            a.0.x.min(a.1.x),
            a.0.x.max(a.1.x),
            b.0.x.min(b.1.x),
            b.0.x.max(b.1.x),
        )
    } else if down(a) && down(b) && (a.0.x - b.0.x).abs() < 2.0 {
        overlap(
            a.0.y.min(a.1.y),
            a.0.y.max(a.1.y),
            b.0.y.min(b.1.y),
            b.0.y.max(b.1.y),
        )
    } else {
        0.0
    }
}

/// A guard: no sample has shown a routed line along a placed one (the
/// router's penalties keep them apart), and it passed before the router was
/// given the placed lines too.
#[test]
fn a_routed_line_does_not_run_along_a_placed_line_of_another_node() {
    for name in SAMPLES {
        let diagram = engine().layout(&sample_view(name, "en"));
        let runs = |edge: &DiagramEdge| -> Vec<(Point, Point)> {
            edge.points
                .windows(2)
                .map(|pair| (pair[0], pair[1]))
                .collect()
        };
        for routed in diagram
            .edges
            .iter()
            .filter(|edge| edge.placement == Placement::None)
        {
            for placed in diagram
                .edges
                .iter()
                .filter(|edge| edge.placement != Placement::None && edge.from != routed.from)
            {
                for a in runs(routed) {
                    for b in runs(placed) {
                        let length = run_along(a, b);
                        assert!(
                            length < 24.0,
                            "{name}: {} runs {length} px along {}",
                            routed.relationship,
                            placed.relationship
                        );
                    }
                }
            }
        }
    }
}

// ===== Many trees =====

#[test]
fn many_trees_are_packed_in_shelves_in_their_order() {
    // Forty goals that nothing joins: forty trees. In one row they would be
    // over 11 000 px wide.
    let body: String = (0..40)
        .map(|i| element("Claim", &format!("g{i:02}"), ""))
        .collect();
    let diagram = engine().layout(&case_view(&body));
    assert!(diagram.bounds.width < 3600.0, "{:?}", diagram.bounds);
    assert!(diagram.bounds.height > 2.0 * 48.0);
    // In their order: along a shelf, then the next shelf below.
    let centres: Vec<Point> = (0..40)
        .map(|i| node(&diagram, &format!("g{i:02}")).shape.rect.centre())
        .collect();
    for pair in centres.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        assert!(
            (b.x > a.x && (b.y - a.y).abs() < 0.5) || b.y > a.y,
            "{a:?} then {b:?}"
        );
    }
    assert!(check(&diagram).is_valid());
}

#[test]
fn a_few_trees_stay_in_one_row() {
    let diagram = engine().layout(&sample_view("gallery-roots-and-cycle.sacm.xmi", "en"));
    let (r1, r2) = (node(&diagram, "R1"), node(&diagram, "R2"));
    assert!((r1.shape.rect.centre().y - r2.shape.rect.centre().y).abs() < 0.5);
    assert!(r2.bounds.x > r1.bounds.right());
}

// ===== Terms on the canvas (L5 of the terminology plan) =====

/// The terms sample laid out in `language`, the node `id`, and its statement.
fn statement_of(language: &str, id: &str) -> (Engine, DiagramNode, String) {
    let mut engine = engine();
    let view = sample_view("terms.sacm.xmi", language);
    let diagram = engine.layout(&view);
    let statement = view
        .nodes
        .iter()
        .find(|each| each.id == id)
        .and_then(|each| each.statement.clone())
        .unwrap_or_else(|| panic!("no statement for {id}"));
    (engine, node(&diagram, id).clone(), statement)
}

/// The statement lines of `node`, and where each is in `statement`.
fn statement_lines<'a>(
    node: &'a DiagramNode,
    statement: &str,
) -> Vec<(&'a af_layout::TextLine, usize)> {
    let mut cursor = 0;
    node.text
        .iter()
        .filter(|line| line.role == TextRole::Statement)
        .map(|line| {
            let at = cursor
                + statement[cursor..]
                    .find(line.text.as_str())
                    .unwrap_or_else(|| panic!("{:?} is not in the statement", line.text));
            cursor = at + line.text.len();
            (line, at)
        })
        .collect()
}

#[test]
fn a_term_is_marked_where_its_line_draws_it() {
    let (engine, node, statement) = statement_of("en", "G1");
    // "…safe in its ODD, whatever the ODDS of failure."
    let start = statement.find("ODD,").unwrap_or_else(|| panic!("no ODD"));
    let marks = engine.term_marks(
        &node,
        &statement,
        &[(start..start + 3, "term_odd".to_owned())],
    );
    assert_eq!(marks.len(), 1, "{marks:?}");
    let mark = &marks[0];
    let (line, at) = statement_lines(&node, &statement)
        .into_iter()
        .find(|(line, at)| (*at..*at + line.text.len()).contains(&start))
        .unwrap_or_else(|| panic!("no line holds ODD"));
    assert_eq!((mark.term.as_str(), mark.occurrence), ("term_odd", 0));
    assert_eq!((mark.baseline, mark.size), (line.baseline, line.size));
    let before = engine.measure(&statement[at..start], line.size, Font::Regular);
    assert!(
        (mark.x - (line.x + before)).abs() < 0.01,
        "{mark:?} {line:?}"
    );
    assert!((mark.width - engine.measure("ODD", line.size, Font::Regular)).abs() < 0.01);
    assert!(mark.x + mark.width <= line.x + line.width + 0.01);
}

#[test]
fn a_use_that_wraps_is_a_mark_on_each_line_with_one_occurrence() {
    let (engine, node, statement) = statement_of("en", "G1");
    let lines = statement_lines(&node, &statement);
    assert!(lines.len() >= 2, "the statement must wrap: {lines:?}");
    // From the last word of the first line to the first word of the second.
    let (first, first_at) = lines[0];
    let (second, second_at) = lines[1];
    let start = first_at + first.text.rfind(' ').map_or(0, |space| space + 1);
    let end = second_at + second.text.find(' ').unwrap_or(second.text.len());
    let uses = [
        (0..4, "term_this".to_owned()),
        (start..end, "term_wrapped".to_owned()),
    ];
    let marks = engine.term_marks(&node, &statement, &uses);
    let wrapped: Vec<_> = marks
        .iter()
        .filter(|mark| mark.term == "term_wrapped")
        .collect();
    assert_eq!(wrapped.len(), 2, "{marks:?}");
    assert!(wrapped.iter().all(|mark| mark.occurrence == 1));
    assert_eq!(
        (wrapped[0].baseline, wrapped[1].baseline),
        (first.baseline, second.baseline)
    );
    // It runs to the end of the first line and from the start of the second.
    assert!((wrapped[0].x + wrapped[0].width - (first.x + first.width)).abs() < 0.01);
    assert!((wrapped[1].x - second.x).abs() < 0.01);
    // In text order.
    assert_eq!(marks[0].term, "term_this");
}

#[test]
fn a_latin_term_in_japanese_text_is_marked_where_it_is_drawn() {
    let (engine, node, statement) = statement_of("ja", "G1");
    // "この論証は、ODD において…"
    let start = statement.find("ODD").unwrap_or_else(|| panic!("no ODD"));
    let marks = engine.term_marks(
        &node,
        &statement,
        &[(start..start + 3, "term_odd".to_owned())],
    );
    assert_eq!(marks.len(), 1, "{marks:?}");
    let (line, at) = statement_lines(&node, &statement)[0];
    let before = engine.measure(&statement[at..start], line.size, Font::Regular);
    assert!(
        (marks[0].x - (line.x + before)).abs() < 0.01,
        "{marks:?} {line:?}"
    );
    assert!(before > 0.0);
}

#[test]
fn a_node_with_no_uses_has_no_marks_and_layout_leaves_them_out() {
    let (engine, node, statement) = statement_of("en", "G1");
    assert!(node.terms.is_empty(), "layout itself marks nothing");
    let none: [(std::ops::Range<usize>, String); 0] = [];
    assert!(engine.term_marks(&node, &statement, &none).is_empty());
}

#[test]
fn a_statement_drawn_as_the_name_is_marked_on_the_name_lines() {
    // A statement that repeats the name is drawn once, as the name (T3).
    let text = r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="C"/>
  <argumentPackage xmi:id="p"><name content="P"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="g"><name content="Every hazard is mitigated"/><description xmi:id="d"><content><value lang="en" content="Every hazard is mitigated"/></content></description></argumentElement>
  </argumentPackage>
</sacm:AssuranceCasePackage>"#;
    let document = match xmi::read(
        text.as_bytes(),
        &ReadOptions::default().with_mode(Mode::Strict),
    ) {
        Ok(output) => output.into_document(),
        Err(error) => panic!("setup: {error:?}"),
    };
    let view = view(&document, "en");
    let mut engine = engine();
    let diagram = engine.layout(&view);
    let goal = node(&diagram, "g");
    assert!(
        goal.text
            .iter()
            .all(|line| line.role != TextRole::Statement)
    );
    let statement = "Every hazard is mitigated";
    let marks = engine.term_marks(goal, statement, &[(6..12, "hazard".to_owned())]);
    assert_eq!(marks.len(), 1, "{marks:?}");
    let name = goal
        .text
        .iter()
        .find(|line| line.role == TextRole::Name)
        .unwrap_or_else(|| panic!("no name line"));
    assert_eq!(marks[0].baseline, name.baseline);
    let before = engine.measure("Every ", name.size, Font::SemiBold);
    assert!(
        (marks[0].x - (name.x + before)).abs() < 0.01,
        "{marks:?} {name:?}"
    );
}

#[test]
fn a_name_that_repeats_the_identifier_is_drawn_once() {
    // A name that is the identifier again says nothing more: the node shows
    // the identifier and the statement.
    let text = r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="C"/>
  <argumentPackage xmi:id="p"><name content="P"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G1"><name content="G1"/><description xmi:id="d1"><content><value lang="en" content="Every hazard is mitigated"/></content></description></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G2"><name content="Hazards"/><description xmi:id="d2"><content><value lang="en" content="Each hazard is identified"/></content></description></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="I1" source="G2" target="G1"><name content="I1"/></argumentElement>
  </argumentPackage>
</sacm:AssuranceCasePackage>"#;
    let document = match xmi::read(
        text.as_bytes(),
        &ReadOptions::default().with_mode(Mode::Strict),
    ) {
        Ok(output) => output.into_document(),
        Err(error) => panic!("setup: {error:?}"),
    };
    let view = view(&document, "en");
    let mut engine = engine();
    let diagram = engine.layout(&view);
    let roles = |id: &str| -> Vec<TextRole> {
        let mut roles: Vec<TextRole> = node(&diagram, id)
            .text
            .iter()
            .map(|line| line.role)
            .collect();
        roles.dedup();
        roles
    };
    assert_eq!(roles("G1"), vec![TextRole::Identifier, TextRole::Statement]);
    assert_eq!(
        roles("G2"),
        vec![TextRole::Identifier, TextRole::Name, TextRole::Statement]
    );
}

/// `review-packets.sacm.xmi` with C2 also context of G7: a context of three
/// goals in one row, the case trying the review packets showed (SP10).
fn three_goal_context() -> View {
    let text = String::from_utf8(testdata("sacm/review-packets.sacm.xmi")).unwrap_or_default();
    let anchor = r#"<argumentElement xmi:type="sacm:AssertedContext" xmi:id="X5" source="C2" target="G3"><name content="X5" /></argumentElement>"#;
    assert!(text.contains(anchor), "setup: the sample changed");
    let text = text.replace(
        anchor,
        &format!(
            r#"{anchor}<argumentElement xmi:type="sacm:AssertedContext" xmi:id="X6" source="C2" target="G7"><name content="X6" /></argumentElement>"#
        ),
    );
    match xmi::read(
        text.as_bytes(),
        &ReadOptions::default().with_mode(Mode::Strict),
    ) {
        Ok(output) => view(output.document(), "en"),
        Err(error) => panic!("setup: {error:?}"),
    }
}

#[test]
fn sp10_context_lines_into_one_node_enter_apart_and_through_no_node() {
    // C2 is context of G2 (which places it), G3 and G7, all in one row: the
    // lines from G3 and G7 both come into its right side.
    let diagram = engine().layout(&three_goal_context());
    let report = af_layout::check(&diagram);
    assert!(report.is_valid(), "{report:?}");
    let tips: Vec<Point> = diagram
        .edges
        .iter()
        .filter(|edge| edge.to == "C2")
        .map(|edge| edge.head[0])
        .collect();
    assert_eq!(tips.len(), 3);
    for (i, a) in tips.iter().enumerate() {
        for b in &tips[i + 1..] {
            assert!((a.x - b.x).hypot(a.y - b.y) > 12.0, "{a:?} and {b:?}");
        }
    }
}

#[test]
fn one_context_line_into_a_node_still_enters_the_middle_of_its_side() {
    // C2 under G2 and G3, as the sample has it: G3's line enters the middle
    // of C2's right side, as before SP10.
    let diagram = engine().layout(&sample_view("review-packets.sacm.xmi", "en"));
    let c2 = node(&diagram, "C2");
    let line = diagram
        .edges
        .iter()
        .find(|edge| edge.from == "G3" && edge.to == "C2")
        .unwrap_or_else(|| panic!("no line from G3"));
    let middle = c2.shape.rect.y + c2.shape.rect.height / 2.0;
    assert!(
        (line.head[0].y - middle).abs() < 0.5,
        "{:?} {middle}",
        line.head
    );
}

#[test]
fn sp10_no_two_context_arrowheads_into_a_node_meet_in_any_sample() {
    // Placed or routed, into a side, the top or the bottom: every context
    // line into one node ends apart from every other.
    let mut views: Vec<(String, View)> = [
        "acps",
        "assurance-forge-example",
        "challenges",
        "cse",
        "evidence",
        "gallery-attachments",
        "gallery-japanese",
        "gallery-long-text",
        "gallery-roots-and-cycle",
        "gallery-shared-support",
        "no-problems",
        "oasc-ja",
        "open-autonomy-safety-case.updated.v2",
        "prechecks",
        "problems-registers",
        "review-packets",
        "sacm_example_core_argument",
        "safety-case-sanitized-strict",
        "sample",
        "terms",
    ]
    .into_iter()
    .map(|name| {
        (
            name.to_owned(),
            sample_view(&format!("{name}.sacm.xmi"), "en"),
        )
    })
    .collect();
    views.push(("three-goal context".to_owned(), three_goal_context()));
    let mut engine = engine();
    let mut shared = 0;
    for (name, view) in &views {
        let diagram = engine.layout(view);
        let mut tips: std::collections::HashMap<&str, Vec<Point>> =
            std::collections::HashMap::new();
        for edge in diagram
            .edges
            .iter()
            .filter(|edge| edge.kind == EdgeKind::InContextOf)
        {
            tips.entry(edge.to.as_str()).or_default().push(edge.head[0]);
        }
        for (node, points) in &tips {
            shared += usize::from(points.len() > 1);
            for (i, a) in points.iter().enumerate() {
                for b in &points[i + 1..] {
                    assert!(
                        (a.x - b.x).hypot(a.y - b.y) > 12.0,
                        "{name}: into {node}: {a:?} and {b:?}"
                    );
                }
            }
        }
    }
    assert!(shared > 0, "setup: no node has two context lines");
}

/// A case of one argument package holding `body`.
fn small_case(body: &str) -> View {
    let text = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="C"/>
  <argumentPackage xmi:id="p"><name content="P"/>{body}</argumentPackage>
</sacm:AssuranceCasePackage>"#
    );
    match xmi::read(
        text.as_bytes(),
        &ReadOptions::default().with_mode(Mode::Strict),
    ) {
        Ok(output) => view(output.document(), "en"),
        Err(error) => panic!("setup: {error:?}"),
    }
}

fn el(kind: &str, id: &str, attributes: &str) -> String {
    format!(
        r#"<argumentElement xmi:type="sacm:{kind}" xmi:id="{id}"{attributes}><name content="{id}"/></argumentElement>"#
    )
}

#[test]
fn sp10_a_routed_context_line_does_not_land_on_the_line_that_placed_the_context() {
    // `c` sits in the lane right of `g2`, entered by its line at the middle
    // of its left side. `g3`, left of `g2`, comes round to that side too.
    let view = small_case(
        &[
            el("Claim", "g1", ""),
            el("Claim", "g3", ""),
            el("Claim", "g2", ""),
            el("ArtifactReference", "c", ""),
            el("AssertedInference", "i", r#" source="g3 g2" target="g1""#),
            el("AssertedContext", "x1", r#" source="c" target="g2""#),
            el("AssertedContext", "x2", r#" source="c" target="g3""#),
        ]
        .concat(),
    );
    let diagram = engine_once().layout(&view);
    let tip = |from: &str| {
        diagram
            .edges
            .iter()
            .find(|edge| edge.from == from && edge.to == "c")
            .unwrap_or_else(|| panic!("no line from {from}"))
            .head[0]
    };
    let (placed, routed) = (tip("g2"), tip("g3"));
    let left = node(&diagram, "c").bounds.x;
    // Setup: both end on the left side; a Context's corners are round, so
    // a point off the middle is a little in.
    assert!(
        (placed.x - left).abs() < 8.0 && (routed.x - left).abs() < 8.0,
        "{placed:?} {routed:?}"
    );
    assert!(
        (placed.x - routed.x).hypot(placed.y - routed.y) > 12.0,
        "{placed:?} {routed:?}"
    );
}

// ===== The uninstantiated mark =====

/// The centre and half-width of the node's mark of `which` kind.
fn mark(node: &DiagramNode, undeveloped: bool) -> Option<(Point, f32)> {
    node.decorators
        .iter()
        .find_map(|decorator| match *decorator {
            Decorator::Undeveloped { centre, half } if undeveloped => Some((centre, half)),
            Decorator::Uninstantiated { centre, half } if !undeveloped => Some((centre, half)),
            _ => None,
        })
}

/// Whether `point` is inside the triangle about `centre`, apex up, by more
/// than half a pixel.
fn in_triangle(centre: Point, half: f32, point: Point) -> bool {
    point.y < centre.y - 0.5 && point.y > centre.y - half + (point.x - centre.x).abs() + 0.5
}

#[test]
fn an_uninstantiated_node_has_the_triangle_and_an_undeveloped_one_the_combined_mark() {
    // GSN v3 Table 1:3-2: a hollow triangle at the bottom centre, overlaid
    // on the undeveloped diamond where both apply. `top` is a pattern Goal
    // supported through the abstract Strategy `s` by `sub`, which is
    // undeveloped too, and by the abstract evidence `e`.
    let diagram = engine().layout(&case_view(
        &[
            element("Claim", "top", r#" isAbstract="true""#),
            element("ArgumentReasoning", "s", r#" isAbstract="true""#),
            element(
                "Claim",
                "sub",
                r#" isAbstract="true" assertionDeclaration="needsSupport""#,
            ),
            element("Claim", "other", ""),
            element("ArtifactReference", "e", r#" isAbstract="true""#),
            element(
                "AssertedInference",
                "i",
                r#" source="sub other" target="top" reasoning="s""#,
            ),
            element("AssertedEvidence", "ie", r#" source="e" target="other""#),
        ]
        .concat(),
    ));
    for id in ["top", "s", "sub", "e"] {
        let drawn = node(&diagram, id);
        let rect = drawn.shape.rect;
        let (centre, half) = mark(drawn, false).unwrap_or_else(|| panic!("{id}: no triangle"));
        // At the bottom centre, its apex on the shape's bottom, inside the
        // node's bounds.
        assert!((centre.x - rect.centre().x).abs() < 0.01, "{id}");
        assert!((centre.y - half - rect.bottom()).abs() < 0.01, "{id}");
        assert!(drawn.bounds.bottom() >= centre.y - 0.01, "{id}");
        assert!(drawn.bounds.x <= centre.x - half + 0.01, "{id}");
        assert!(drawn.bounds.right() >= centre.x + half - 0.01, "{id}");
    }
    // Undeveloped and uninstantiated: the diamond and the triangle about one
    // centre, the triangle its upper half.
    let sub = node(&diagram, "sub");
    assert_eq!(mark(sub, true), mark(sub, false));
    assert!(mark(node(&diagram, "top"), true).is_none());
    assert!(mark(node(&diagram, "other"), false).is_none());
    // A line leaving the bottom centre starts at the triangle's base and
    // does not cross it.
    for (id, relationship) in [("top", "i"), ("s", "i")] {
        let (centre, half) = mark(node(&diagram, id), false).unwrap_or_else(|| panic!("{id}"));
        let leaving = diagram
            .edges
            .iter()
            .find(|edge| edge.relationship == relationship && edge.from == id)
            .unwrap_or_else(|| panic!("no line of {relationship} from {id}"));
        let start = leaving.points[0];
        assert!(
            (start.y - centre.y).abs() < 0.05,
            "{id}: starts at {start:?}"
        );
        assert!(
            (start.x - centre.x).abs() <= half,
            "{id}: starts at {start:?}"
        );
        assert!(
            !along(leaving)
                .iter()
                .any(|point| in_triangle(centre, half, *point)),
            "{id}: the line crosses the triangle"
        );
    }
    let report = check(&diagram);
    assert!(report.is_valid(), "{report:?}");
}

// ===== A choice (E14) =====

#[test]
fn e14_a_choice_is_a_solid_diamond_its_label_beside_it_and_no_arrowhead_into_it() {
    let diagram = engine().layout(&sample_view("pattern-choice.sacm.xmi", "en"));
    let choice = node(&diagram, "Ch1");
    assert_eq!(choice.kind, NodeKind::Choice);
    assert!(matches!(choice.shape.kind, af_layout::ShapeKind::Diamond));
    // Wider than high, as Figure 1:3-1 draws it, and no text inside.
    assert!(choice.shape.rect.width > choice.shape.rect.height);
    assert!(choice.text.is_empty(), "{:?}", choice.text);
    // The label "1 of 3" to its right, vertically centred, in its bounds,
    // and over no other node.
    let labels: Vec<&af_layout::TextLine> = choice
        .decorators
        .iter()
        .filter_map(|decorator| match decorator {
            af_layout::Decorator::ChoiceLabel { label } => Some(label),
            _ => None,
        })
        .collect();
    let [label] = labels.as_slice() else {
        panic!("one label: {:?}", choice.decorators);
    };
    assert_eq!(label.text, "1 of 3");
    assert_eq!(label.role, TextRole::Choice);
    let shape = choice.shape.rect;
    assert!(label.x >= shape.right());
    let middle = label_box(label).y + label_box(label).height / 2.0;
    assert!(
        (middle - (shape.y + shape.height / 2.0)).abs() < label.size,
        "{middle}"
    );
    let b = choice.bounds;
    assert!(label.x + label.width <= b.right() + 0.01);
    for other in diagram.nodes.iter().filter(|other| other.id != "Ch1") {
        assert!(!label_box(label).overlaps(&other.bounds), "{}", other.id);
    }
    // The line from G1 ends on the diamond's top corner, with no arrowhead;
    // each line to an alternative has the filled one.
    let into = diagram
        .edges
        .iter()
        .find(|edge| edge.from == "G1" && edge.to == "Ch1")
        .unwrap_or_else(|| panic!("no line into the choice"));
    assert_eq!(into.arrowhead, Arrowhead::None);
    let tip = into.points[into.points.len() - 1];
    assert!(
        (tip.x - (shape.x + shape.width / 2.0)).abs() < 0.5,
        "{tip:?}"
    );
    assert!((tip.y - shape.y).abs() < 0.5, "{tip:?}");
    assert!(into.head.iter().all(|point| *point == tip));
    for to in ["G2", "G3", "G4"] {
        let edge = diagram
            .edges
            .iter()
            .find(|edge| edge.from == "Ch1" && edge.to == to)
            .unwrap_or_else(|| panic!("no line to {to}"));
        assert_eq!(edge.arrowhead, Arrowhead::Filled, "{to}");
    }
    // The geometry check finds nothing.
    let report = af_layout::check(&diagram);
    assert!(report.is_valid(), "{report:?}");
    assert!(report.choice_label_overlaps.is_empty());
}

/// G5-Q1 (decided 13 December 2026, option a): a ball on the line into a
/// choice is the choice's, drawn on that line near the diamond as E13 draws
/// a ball, with its label; the choice's mark, which the ball's label needs
/// in SACM (PT6), is not drawn: GSN draws no decorator on a choice (E14).
#[test]
fn e14_a_ball_before_a_choice_sits_on_the_line_into_the_diamond_and_no_triangle() {
    let diagram = engine().layout(&sample_view("pattern-choice-ball.sacm.xmi", "en"));
    let choice = node(&diagram, "Ch1");
    assert!(
        choice
            .decorators
            .iter()
            .all(|decorator| !matches!(decorator, Decorator::Uninstantiated { .. })),
        "{:?}",
        choice.decorators
    );
    // The Goals below it keep theirs.
    assert!(
        node(&diagram, "G2")
            .decorators
            .iter()
            .any(|decorator| matches!(decorator, Decorator::Uninstantiated { .. }))
    );
    let into = diagram
        .edges
        .iter()
        .find(|edge| edge.from == "G1" && edge.to == "Ch1")
        .unwrap_or_else(|| panic!("no line into the choice"));
    assert_eq!(into.arrowhead, Arrowhead::None);
    let ball = into
        .multiplicity
        .as_ref()
        .expect("a ball on the line into the choice");
    assert_eq!(ball.kind, MultiplicityKind::Many);
    assert_eq!(
        ball.label.as_ref().map(|label| label.text.as_str()),
        Some("one per hazard")
    );
    // On the line, nearer the diamond than the Goal, and over no node.
    assert!(distance_to_line(into, ball.centre) < 0.01);
    let tip = into.points[into.points.len() - 1];
    let start = into.points[0];
    let to_tip = (ball.centre.x - tip.x).hypot(ball.centre.y - tip.y);
    let to_start = (ball.centre.x - start.x).hypot(ball.centre.y - start.y);
    assert!(to_tip < to_start, "{to_tip} {to_start}");
    for each in &diagram.nodes {
        assert!(
            !contains(&each.shape.rect, ball.centre),
            "the ball is on {}",
            each.id
        );
    }
    let report = check(&diagram);
    assert!(report.is_valid(), "{report:?}");
}

/// #1193: the ball's label on the line into a choice and the choice's label
/// start at one x, the choice label's, so the two read as one block, not a
/// ragged pair; each still clear of its own mark.
#[test]
fn e14_a_ball_before_a_choice_starts_its_label_where_the_choice_label_starts() {
    for locale in ["en", "ja"] {
        let diagram = engine().layout(&sample_view("pattern-choice-ball.sacm.xmi", locale));
        let choice = node(&diagram, "Ch1");
        let choice_label = choice
            .decorators
            .iter()
            .find_map(|decorator| match decorator {
                Decorator::ChoiceLabel { label } => Some(label),
                _ => None,
            })
            .expect("the choice's label");
        let into = diagram
            .edges
            .iter()
            .find(|edge| edge.from == "G1" && edge.to == "Ch1")
            .expect("the line into the choice");
        let ball = into.multiplicity.as_ref().expect("its ball");
        let label = ball.label.as_ref().expect("the ball's label");
        assert!(
            (label.x - choice_label.x).abs() < 0.01,
            "{locale}: the ball's label at x {}, the choice's at {}",
            label.x,
            choice_label.x
        );
        assert!(label.x >= ball.centre.x + ball.radius, "{locale}");
        assert!(choice_label.x >= choice.shape.rect.right(), "{locale}");
        // Two lines, the ball's above the choice's, not over each other.
        assert!(
            !label_box(label).overlaps(&label_box(choice_label)),
            "{locale}"
        );
        let report = check(&diagram);
        assert!(report.is_valid(), "{locale}: {report:?}");
    }
}

// ===== Multiplicity and optionality (E13) =====

/// The box a label's text is drawn in, as the geometry check measures it.
fn label_box(label: &af_layout::TextLine) -> af_layout::Rect {
    af_layout::Rect {
        x: label.x,
        y: label.baseline - label.size,
        width: label.width,
        height: label.size * 1.25,
    }
}

fn contains(rect: &af_layout::Rect, point: Point) -> bool {
    point.x > rect.x && point.x < rect.right() && point.y > rect.y && point.y < rect.bottom()
}

#[test]
fn e13_a_ball_sits_on_its_line_just_before_the_arrowhead() {
    let diagram = engine().layout(&sample_view("pattern.sacm.xmi", "en"));
    let mut balls: Vec<(&str, &str, MultiplicityKind, Option<&str>)> = diagram
        .edges
        .iter()
        .filter_map(|edge| {
            let ball = edge.multiplicity.as_ref()?;
            Some((
                edge.from.as_str(),
                edge.to.as_str(),
                ball.kind,
                ball.label.as_ref().map(|label| label.text.as_str()),
            ))
        })
        .collect();
    balls.sort_by_key(|(from, to, _, _)| (*from, *to));
    assert_eq!(
        balls,
        [
            ("G2", "C2", MultiplicityKind::Many, Some("one per threat")),
            ("G2", "G4", MultiplicityKind::Optional, None),
            ("G3", "Sn1", MultiplicityKind::Many, None),
            (
                "S1",
                "G2",
                MultiplicityKind::Many,
                Some("one per command (99)")
            ),
        ]
    );
    for edge in &diagram.edges {
        let Some(ball) = &edge.multiplicity else {
            continue;
        };
        let what = format!("{} {}->{}", edge.relationship, edge.from, edge.to);
        // On the line.
        assert!(distance_to_line(edge, ball.centre) < 0.01, "{what}");
        // Just before the arrowhead's base, which the line ends at: closer
        // to it than to anything else on the line, and clear of it.
        let base = edge.points[edge.points.len() - 1];
        let gap = (ball.centre.x - base.x).hypot(ball.centre.y - base.y);
        assert!(
            gap > ball.radius && gap < 2.0 * ball.radius + 4.0,
            "{what}: {gap}"
        );
        // Its box is in the edge's bounds, and its label too.
        let b = edge.bounds;
        assert!(
            ball.centre.x - ball.radius >= b.x - 0.01
                && ball.centre.x + ball.radius <= b.right() + 0.01
                && ball.centre.y - ball.radius >= b.y - 0.01
                && ball.centre.y + ball.radius <= b.bottom() + 0.01,
            "{what}"
        );
        if let Some(label) = &ball.label {
            assert_eq!(label.role, TextRole::Multiplicity);
            assert!(
                label.x >= b.x - 0.01 && label.x + label.width <= b.right() + 0.01,
                "{what}"
            );
        }
    }
    // A line down into a node: the ball on its straight run, above the
    // arrowhead, even when the line comes across from its parent first.
    for (from, to) in [("S1", "G2"), ("G2", "G4"), ("G3", "Sn1")] {
        let edge = diagram
            .edges
            .iter()
            .find(|edge| edge.from == from && edge.to == to)
            .unwrap_or_else(|| panic!("no edge {from}->{to}"));
        let ball = edge
            .multiplicity
            .as_ref()
            .unwrap_or_else(|| panic!("no ball"));
        assert!(
            (ball.centre.x - edge.head[0].x).abs() < 0.01,
            "{from}->{to}"
        );
        assert!(ball.centre.y < edge.head[0].y, "{from}->{to}");
    }
}

#[test]
fn e13_a_label_is_beside_a_line_down_and_above_a_line_across() {
    let diagram = engine().layout(&sample_view("pattern.sacm.xmi", "en"));
    let ball_of = |from: &str, to: &str| {
        diagram
            .edges
            .iter()
            .find(|edge| edge.from == from && edge.to == to)
            .and_then(|edge| edge.multiplicity.clone())
            .unwrap_or_else(|| panic!("no ball {from}->{to}"))
    };
    // Down from S1: to the right of the ball, level with it.
    let ball = ball_of("S1", "G2");
    let label = ball.label.unwrap_or_else(|| panic!("no label"));
    let text = label_box(&label);
    assert!(text.x > ball.centre.x + ball.radius, "{text:?}");
    assert!(
        text.y < ball.centre.y && text.bottom() > ball.centre.y,
        "{text:?}"
    );
    // Across to the context C2, on G2's right: above the line, reaching
    // back from the ball towards G2, and clear of G2.
    let ball = ball_of("G2", "C2");
    let label = ball.label.unwrap_or_else(|| panic!("no label"));
    let text = label_box(&label);
    assert!(text.bottom() < ball.centre.y, "{text:?}");
    assert!(
        text.right() <= ball.centre.x + ball.radius + 0.01,
        "{text:?}"
    );
    assert!(!text.overlaps(&node(&diagram, "G2").bounds), "{text:?}");
    // A hollow ball takes no label (GSN v3 Table 1:3-1).
    assert!(ball_of("G2", "G4").label.is_none());
}

#[test]
fn e13_no_ball_or_label_is_drawn_over_a_node_its_marks_or_its_own_line() {
    for name in ["pattern.sacm.xmi", "multiplicity.sacm.xmi"] {
        for language in ["en", "ja"] {
            let diagram = engine().layout(&sample_view(name, language));
            let report = check(&diagram);
            assert!(report.is_valid(), "{name} {language}: {report:?}");
            let mut seen = 0;
            for edge in &diagram.edges {
                let Some(ball) = &edge.multiplicity else {
                    continue;
                };
                seen += 1;
                let Some(label) = &ball.label else {
                    continue;
                };
                let text = label_box(label);
                // Not over a node, nor a mark at a node's bottom centre,
                // which a node's bounds hold.
                for node in &diagram.nodes {
                    assert!(
                        !text.overlaps(&node.bounds),
                        "{name} {language}: {} over {}",
                        label.text,
                        node.id
                    );
                }
                // Not across its own line.
                assert!(
                    along(edge).into_iter().all(|point| !contains(&text, point)),
                    "{name} {language}: {} on its line",
                    label.text
                );
            }
            assert!(seen >= 4, "{name}: {seen} balls");
        }
    }
}

/// Every sample with a labelled ball on each line of support and context
/// into a node that no other such line reaches, as the view draws one: the
/// label of a line into a row clear of the node beside it, one into a lane
/// clear of an assurance claim point on the line, and every ball on its
/// line's straight end (E13).
#[test]
fn e13_a_label_on_every_line_of_every_sample_covers_no_node_or_claim_point() {
    let mut labelled = 0;
    for name in SAMPLES.into_iter().chain(["acps.sacm.xmi"]) {
        let mut view = sample_view(name, "en");
        // As the view draws a ball: only on the one line that reaches an
        // element (R18).
        let line = |edge: &af_gsn::view::Edge| {
            !edge.to_relationship
                && matches!(edge.kind, EdgeKind::SupportedBy | EdgeKind::InContextOf)
        };
        let mut reached: HashMap<String, usize> = HashMap::new();
        for edge in view.edges.iter().filter(|edge| line(edge)) {
            *reached.entry(edge.to.clone()).or_default() += 1;
        }
        for edge in &mut view.edges {
            if line(edge) && reached[&edge.to] == 1 {
                edge.multiplicity = Some(Multiplicity {
                    kind: MultiplicityKind::Many,
                    label: Some("one per hazard of the system (99)".to_owned()),
                });
            }
        }
        let diagram = engine().layout(&view);
        let report = check(&diagram);
        assert!(
            report.ball_overlaps.is_empty(),
            "{name}: {:?}",
            report.ball_overlaps
        );
        assert!(
            report.node_overlaps.is_empty(),
            "{name}: {:?}",
            report.node_overlaps
        );
        for edge in &diagram.edges {
            let Some(ball) = &edge.multiplicity else {
                continue;
            };
            labelled += 1;
            let n = edge.points.len();
            let (a, base) = (edge.points[n - 2], edge.points[n - 1]);
            let last = (base.x - a.x).hypot(base.y - a.y);
            let back = (ball.centre.x - base.x).hypot(ball.centre.y - base.y);
            assert!(
                last >= back + ball.radius - 0.01,
                "{name} {} {}->{}: the ball is on a bend ({last} < {back} + {})",
                edge.relationship,
                edge.from,
                edge.to,
                ball.radius
            );
        }
    }
    assert!(labelled > 300, "{labelled}");
}

/// A line of context with a labelled ball and an assurance claim point: the
/// label clear of the point's square and label (E13, R17), and the geometry
/// check says when one is not.
#[test]
fn e13_a_label_is_clear_of_an_assurance_claim_point_on_its_line() {
    let mut view = sample_view("pattern.sacm.xmi", "en");
    view.acps.push(af_gsn::view::Acp {
        description: false,
        relationship: "X2".to_owned(),
        from: "G2".to_owned(),
        to: "C2".to_owned(),
        claim: "G1".to_owned(),
        label: "G1".to_owned(),
        package: None,
    });
    let diagram = engine().layout(&view);
    let report = check(&diagram);
    assert!(report.is_valid(), "{report:?}");
    let edge = diagram
        .edges
        .iter()
        .find(|edge| edge.from == "G2" && edge.to == "C2")
        .unwrap_or_else(|| panic!("setup: no edge"));
    assert_eq!(edge.acps.len(), 1, "setup: the point is on the line");
    let ball = edge
        .multiplicity
        .as_ref()
        .unwrap_or_else(|| panic!("no ball"));
    let label = ball.label.as_ref().unwrap_or_else(|| panic!("no label"));
    let text = label_box(label);
    let acp = &edge.acps[0];
    assert!(!text.overlaps(&acp.square), "{text:?}");
    assert!(!text.overlaps(&label_box(&acp.label)), "{text:?}");

    // The point's label moved onto the ball's.
    let mut moved = diagram.clone();
    let acp = moved
        .edges
        .iter_mut()
        .find(|edge| edge.from == "G2" && edge.to == "C2")
        .and_then(|edge| edge.acps.first_mut())
        .unwrap_or_else(|| panic!("setup: no point"));
    acp.label.x = label.x;
    acp.label.baseline = label.baseline;
    let report = check(&moved);
    assert!(!report.is_valid());
    assert_eq!(report.ball_overlaps.len(), 1, "{report:?}");
    assert_eq!(report.ball_overlaps[0].node, "G1");
}

#[test]
fn the_geometry_check_finds_a_ball_or_its_label_over_a_node() {
    let valid = engine().layout(&sample_view("pattern.sacm.xmi", "en"));
    assert!(check(&valid).ball_overlaps.is_empty());
    let g1 = node(&valid, "G1").bounds;
    // The ball moved onto G1.
    let mut moved = valid.clone();
    let edge = moved
        .edges
        .iter_mut()
        .find(|edge| edge.from == "G2" && edge.to == "G4")
        .unwrap_or_else(|| panic!("setup: no edge"));
    if let Some(ball) = edge.multiplicity.as_mut() {
        ball.centre = g1.centre();
    }
    let report = check(&moved);
    assert!(!report.is_valid());
    assert_eq!(report.ball_overlaps.len(), 1, "{report:?}");
    assert_eq!(report.ball_overlaps[0].node, "G1");
    // The label moved onto G1, the ball left where it was.
    let mut moved = valid.clone();
    let edge = moved
        .edges
        .iter_mut()
        .find(|edge| edge.from == "S1" && edge.to == "G2")
        .unwrap_or_else(|| panic!("setup: no edge"));
    if let Some(label) = edge
        .multiplicity
        .as_mut()
        .and_then(|ball| ball.label.as_mut())
    {
        label.x = g1.x + 4.0;
        label.baseline = g1.y + 20.0;
    }
    let report = check(&moved);
    assert_eq!(report.ball_overlaps.len(), 1, "{report:?}");
    assert_eq!(report.ball_overlaps[0].node, "G1");
}

// ===== Assurance claim points' labels (E11, #754) =====

/// Every sample in `testdata/sacm`, in English and in Japanese: no
/// assurance claim point's label crossed by a line or over a node.
#[test]
fn e11_no_assurance_claim_points_label_crosses_a_line_or_covers_a_node_in_any_sample() {
    let dir = format!("{}/../../testdata/sacm", env!("CARGO_MANIFEST_DIR"));
    let mut names: Vec<String> = std::fs::read_dir(&dir)
        .unwrap_or_else(|error| panic!("setup: {dir}: {error}"))
        .filter_map(Result::ok)
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .filter(|name| name.ends_with(".sacm.xmi"))
        .collect();
    names.sort();
    let mut labels = 0;
    for name in &names {
        let bytes = testdata(&format!("sacm/{name}"));
        let read = xmi::read(&bytes, &ReadOptions::default().with_mode(Mode::Strict))
            .or_else(|_| xmi::read(&bytes, &ReadOptions::default()))
            .unwrap_or_else(|error| panic!("setup: {name}: {error:?}"));
        for language in ["en", "ja"] {
            let diagram = engine().layout(&view(read.document(), language));
            labels += diagram
                .edges
                .iter()
                .map(|edge| edge.acps.len())
                .sum::<usize>();
            let report = check(&diagram);
            assert_eq!(report.acp_label_overlaps, [], "{name} {language}");
        }
    }
    // The samples hold assurance claim points: the check measured some.
    assert!(labels >= 18, "{labels}");
}

/// The example's ACP2, on the line from G2 to Sn1 where G2's two lines
/// part: its label clear of both lines, and the check finds it where it was
/// drawn before, to the right of its square, across its own line.
#[test]
fn e11_an_assurance_claim_points_label_where_lines_part_is_clear_of_them() {
    let diagram = engine().layout(&sample_view("assurance-forge-example.sacm.xmi", "en"));
    let report = check(&diagram);
    assert!(report.is_valid(), "{report:?}");
    let edge = diagram
        .edges
        .iter()
        .find(|edge| edge.from == "G2" && edge.to == "Sn1")
        .unwrap_or_else(|| panic!("setup: no line from G2 to Sn1"));
    assert_eq!(edge.acps.len(), 1, "setup: ACP2 is on the line");
    assert_eq!(edge.acps[0].label.text, "ACP2[FmeaConfidence]");

    // Put back to the right of its square, centred on it.
    let mut before = diagram.clone();
    let acp = before
        .edges
        .iter_mut()
        .find(|edge| edge.from == "G2" && edge.to == "Sn1")
        .and_then(|edge| edge.acps.first_mut())
        .unwrap_or_else(|| panic!("setup: no point"));
    acp.label.x = acp.square.right() + 4.0;
    acp.label.baseline = acp.square.centre().y + 0.35 * acp.label.size;
    let report = check(&before);
    assert!(!report.is_valid());
    assert!(
        report
            .acp_label_overlaps
            .iter()
            .all(|overlap| overlap.claim == "ACP2")
            && report
                .acp_label_overlaps
                .iter()
                .any(|overlap| overlap.other == "E1"),
        "{:?}",
        report.acp_label_overlaps
    );
}

/// Where G2's lines part, the example's line to Sn1 given a second
/// assurance claim point, and each of G2's lines a labelled ball: every
/// label clear of every line, node, ball and other point, and no two
/// points' squares on each other.
#[test]
fn e11_two_assurance_claim_points_where_lines_part_keep_clear_of_each_other_and_of_balls() {
    let mut view = sample_view("assurance-forge-example.sacm.xmi", "en");
    let first = view
        .acps
        .iter()
        .find(|acp| acp.claim == "ACP2")
        .cloned()
        .unwrap_or_else(|| panic!("setup: no ACP2"));
    view.acps.push(af_gsn::view::Acp {
        description: false,
        claim: "ACP9".to_owned(),
        label: "ACP9[ElsewhereConfidence]".to_owned(),
        ..first
    });
    for edge in view.edges.iter_mut().filter(|edge| edge.from == "G2") {
        edge.multiplicity = Some(Multiplicity {
            kind: MultiplicityKind::Many,
            label: Some("one per brake channel".to_owned()),
        });
    }
    let diagram = engine().layout(&view);
    let report = check(&diagram);
    assert!(report.is_valid(), "{report:?}");
    let squares: Vec<af_layout::Rect> = diagram
        .edges
        .iter()
        .flat_map(|edge| edge.acps.iter().map(|acp| acp.square))
        .collect();
    assert_eq!(squares.len(), 3, "setup: three points");
    for (i, a) in squares.iter().enumerate() {
        for b in &squares[i + 1..] {
            assert!(!a.overlaps(b), "{a:?} {b:?}");
        }
    }
    assert_eq!(
        diagram
            .edges
            .iter()
            .filter(|edge| edge.multiplicity.is_some())
            .count(),
        2,
        "setup: two balls"
    );
}

#[test]
fn the_geometry_check_finds_an_assurance_claim_point_over_another() {
    let diagram = engine().layout(&sample_view("acps.sacm.xmi", "en"));
    assert_eq!(check(&diagram).acp_label_overlaps, []);
    let marks: Vec<(String, af_layout::Rect)> = diagram
        .edges
        .iter()
        .flat_map(|edge| &edge.acps)
        .map(|acp| (acp.claim.clone(), acp.square))
        .collect();
    assert!(marks.len() >= 2, "setup: {marks:?}");
    // The second point's label moved onto the first point's square.
    let mut moved = diagram.clone();
    let second = moved
        .edges
        .iter_mut()
        .flat_map(|edge| &mut edge.acps)
        .nth(1)
        .unwrap_or_else(|| panic!("setup: no second point"));
    second.label.x = marks[0].1.x;
    second.label.baseline = marks[0].1.bottom();
    let report = check(&moved);
    assert!(!report.is_valid());
    assert!(
        report
            .acp_label_overlaps
            .iter()
            .any(|overlap| { [&overlap.claim, &overlap.other] == [&marks[0].0, &marks[1].0] }),
        "{:?}",
        report.acp_label_overlaps
    );
}

#[test]
fn the_geometry_check_finds_an_assurance_claim_points_label_over_a_node() {
    let diagram = engine().layout(&sample_view("acps.sacm.xmi", "en"));
    assert_eq!(check(&diagram).acp_label_overlaps, []);
    let mut moved = diagram.clone();
    let target = moved.nodes[0].clone();
    let acp = moved
        .edges
        .iter_mut()
        .find_map(|edge| edge.acps.first_mut())
        .unwrap_or_else(|| panic!("setup: no assurance claim point"));
    let claim = acp.claim.clone();
    acp.label.x = target.shape.rect.x;
    acp.label.baseline = target.shape.rect.centre().y;
    let report = check(&moved);
    assert!(!report.is_valid());
    assert!(
        report
            .acp_label_overlaps
            .iter()
            .any(|overlap| overlap.claim == claim && overlap.other == target.id),
        "{:?}",
        report.acp_label_overlaps
    );
}

// ===== Marks where lines run together (#809) =====

/// A Goal with a context tall enough that the line to its evidence, which
/// carries an assurance claim point, shares a long stem with the line to
/// its sub-goal: the line's midpoint is on the stem.
fn acp_on_a_shared_stem() -> View {
    let described = |kind: &str, id: &str, extra: &str, text: &str| {
        format!(
            r#"<argumentElement xmi:type="sacm:{kind}" xmi:id="{id}"><name content="{id}"/>{extra}<description xmi:id="d_{id}"><content><value lang="en" content="{text}"/></content></description></argumentElement>"#
        )
    };
    let acp = r#"<taggedValue xmi:id="tv_ACP1"><key><value content="assuranceForge.gsn.acp"/></key><content><value content="description"/></content></taggedValue>"#;
    case_view(
        &[
            described("Claim", "G1", "", "The braking system is acceptably safe."),
            described(
                "Claim",
                "G2",
                "",
                "The brake controller is acceptably safe.",
            ),
            described("ArtifactReference", "Sn1", "", "Brake test report."),
            described(
                "Claim",
                "ACP1",
                acp,
                "The brake tests ran on the released build.",
            ),
            described("ArtifactReference", "C1", "", TALL_CONTEXT),
            element("AssertedContext", "X1", r#" source="C1" target="G1""#),
            element("AssertedInference", "I1", r#" source="G2" target="G1""#),
            element(
                "AssertedEvidence",
                "E1",
                r#" source="Sn1" target="G1" metaClaim="ACP1""#,
            ),
        ]
        .concat(),
    )
}

/// The point `from_middle` along an edge's points from their midpoint.
fn from_midpoint(edge: &DiagramEdge, from_middle: f32) -> Point {
    let length: f32 = edge
        .points
        .windows(2)
        .map(|pair| (pair[1].x - pair[0].x).hypot(pair[1].y - pair[0].y))
        .sum();
    let mut left = length / 2.0 + from_middle;
    for pair in edge.points.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        let step = (b.x - a.x).hypot(b.y - a.y);
        if step > 0.0 && step >= left {
            let t = left / step;
            return Point {
                x: a.x + (b.x - a.x) * t,
                y: a.y + (b.y - a.y) * t,
            };
        }
        left -= step;
    }
    edge.points
        .last()
        .copied()
        .unwrap_or(Point { x: 0.0, y: 0.0 })
}

/// The square of the assurance claim point on the line from `from` to `to`.
fn acp_square(diagram: &Diagram, from: &str, to: &str) -> af_layout::Rect {
    diagram
        .edges
        .iter()
        .find(|edge| edge.from == from && edge.to == to)
        .and_then(|edge| edge.acps.first())
        .map(|acp| acp.square)
        .unwrap_or_else(|| panic!("setup: no point on {from} to {to}"))
}

/// Where G1's lines to G2 and to Sn1 share a stem and the line to Sn1 has
/// its midpoint on it, its assurance claim point is moved along its line,
/// towards the arrowhead, off the stem: on its own line only, its label
/// clear.
#[test]
fn e11_an_assurance_claim_points_square_on_a_shared_stem_moves_off_it() {
    let diagram = engine().layout(&acp_on_a_shared_stem());
    let report = check(&diagram);
    assert!(report.is_valid(), "{report:?}");
    let to_g2 = first_edge(&diagram, "I1");
    let to_sn1 = first_edge(&diagram, "E1");
    // Setup: the two lines leave G1 together, down a stem longer than
    // the rest of the line to Sn1, so that line's midpoint is on it.
    let stem = to_sn1.points[1];
    assert_eq!(to_g2.points[..2], to_sn1.points[..2], "setup: one stem");
    let middle = from_midpoint(to_sn1, 0.0);
    assert!(
        (middle.x - stem.x).abs() < 0.01 && middle.y < stem.y,
        "setup: the midpoint {middle:?} is not on the stem down to {stem:?}"
    );
    // The square is on its line, past where the lines part, and the line
    // to G2 runs nowhere through it.
    let square = acp_square(&diagram, "G1", "Sn1");
    assert!(
        distance_to_line(to_sn1, square.centre()) < 0.01,
        "{square:?}"
    );
    assert!(square.y > stem.y, "{square:?} {stem:?}");
    assert!(
        along(to_g2).iter().all(|point| {
            point.x <= square.x
                || point.x >= square.right()
                || point.y <= square.y
                || point.y >= square.bottom()
        }),
        "{square:?}"
    );
}

/// An assurance claim point whose line has no other line near its middle
/// stays at the midpoint: G1's two lines part straight away.
#[test]
fn e11_an_assurance_claim_points_square_with_no_line_near_stays_at_its_lines_midpoint() {
    let view = case_view(
        &[
            element("Claim", "G1", ""),
            element("Claim", "G2", ""),
            element("ArtifactReference", "Sn1", ""),
            r#"<argumentElement xmi:type="sacm:Claim" xmi:id="ACP1"><name content="ACP1"/><taggedValue xmi:id="tv_ACP1"><key><value content="assuranceForge.gsn.acp"/></key><content><value content="description"/></content></taggedValue></argumentElement>"#.to_owned(),
            element("AssertedInference", "I1", r#" source="G2" target="G1""#),
            element(
                "AssertedEvidence",
                "E1",
                r#" source="Sn1" target="G1" metaClaim="ACP1""#,
            ),
        ]
        .concat(),
    );
    let diagram = engine().layout(&view);
    let report = check(&diagram);
    assert!(report.is_valid(), "{report:?}");
    let middle = from_midpoint(first_edge(&diagram, "E1"), 0.0);
    let centre = acp_square(&diagram, "G1", "Sn1").centre();
    assert!(
        (centre.x - middle.x).abs() < 0.01 && (centre.y - middle.y).abs() < 0.01,
        "{centre:?} is not the midpoint {middle:?}"
    );
}

/// The context of `acp_on_a_shared_stem`, tall enough that the lines
/// below its goal share a long stem.
const TALL_CONTEXT: &str = "The operating conditions: wet and dry roads, gradients up to twelve percent, loads from empty to the gross vehicle weight, ambient temperatures from minus thirty to plus fifty degrees, and speeds up to the vehicle's maximum, as the vehicle specification, revision four, lists them in its second chapter, with the limits of each and the combinations the hazard analysis found to matter most for stopping distance, brake fade and the wear of the friction material over the service life.";

/// G1 below a tall context, with `body` after it.
fn below_a_tall_context(body: &str) -> View {
    case_view(&format!(
        r#"<argumentElement xmi:type="sacm:Claim" xmi:id="G1"><name content="G1"/><description xmi:id="d_G1"><content><value lang="en" content="The braking system is acceptably safe."/></content></description></argumentElement><argumentElement xmi:type="sacm:ArtifactReference" xmi:id="C1"><name content="C1"/><description xmi:id="d_C1"><content><value lang="en" content="{TALL_CONTEXT}"/></content></description></argumentElement>{}{body}"#,
        element("AssertedContext", "X1", r#" source="C1" target="G1""#),
    ))
}

/// One relationship's lines share a stem: its assurance claim point stays
/// on the stem, at its first line's midpoint, about the whole relationship,
/// and the check finds nothing.
#[test]
fn e11_an_assurance_claim_point_on_the_stem_of_its_own_relationships_lines_stays_there() {
    let acp = r#"<argumentElement xmi:type="sacm:Claim" xmi:id="ACP1"><name content="ACP1"/><taggedValue xmi:id="tv_ACP1"><key><value content="assuranceForge.gsn.acp"/></key><content><value content="description"/></content></taggedValue></argumentElement>"#;
    let diagram = engine().layout(&below_a_tall_context(&format!(
        "{}{}{}{acp}{}",
        element("ArtifactReference", "Sn1", ""),
        element("ArtifactReference", "Sn2", ""),
        element("ArtifactReference", "Sn3", ""),
        element(
            "AssertedEvidence",
            "E1",
            r#" source="Sn1 Sn2 Sn3" target="G1" metaClaim="ACP1""#,
        ),
    )));
    let report = check(&diagram);
    assert!(report.is_valid(), "{report:?}");
    let first = diagram
        .edges
        .iter()
        .find(|edge| edge.relationship == "E1" && !edge.acps.is_empty())
        .unwrap_or_else(|| panic!("setup: no point"));
    // Setup: the line's midpoint is on the stem its relationship's other
    // lines share.
    let stem = first.points[1];
    let middle = from_midpoint(first, 0.0);
    assert!(
        (middle.x - stem.x).abs() < 0.01 && middle.y < stem.y,
        "setup: {middle:?} {stem:?}"
    );
    let centre = first.acps[0].square.centre();
    assert!(
        (centre.x - middle.x).abs() < 0.01 && (centre.y - middle.y).abs() < 0.01,
        "{centre:?} is not the midpoint {middle:?}"
    );
}

/// Where no place on its own line has a clear place for its label, the
/// point keeps off the other lines and lets a line cross its label: an
/// identifier on the line straight down to the middle of five goals, wider
/// than the room between that line and the next on either side, even in
/// the room made for labels above the row (#818).
#[test]
fn e11_where_no_label_place_is_clear_the_square_still_keeps_off_other_relationships_lines() {
    let mut body = r#"<argumentElement xmi:type="sacm:Claim" xmi:id="ACP1"><name content="ACP1"/><taggedValue xmi:id="tv_ACP1"><key><value content="assuranceForge.gsn.acp"/></key><content><value content="description"/></content></taggedValue><taggedValue xmi:id="tv_ACP1_id"><key><value content="assuranceForge.gsn.identifier"/></key><content><value content="ACP1[BrakeTestConfidenceArgumentOfTheWholeFleetOfVehiclesAndOfTheirMaintenance]"/></content></taggedValue></argumentElement>"#.to_owned();
    for n in 0..5 {
        body += &element("Claim", &format!("H{n}"), "");
        let claim = if n == 2 { r#" metaClaim="ACP1""# } else { "" };
        body += &element(
            "AssertedInference",
            &format!("I{n}"),
            &format!(r#" source="H{n}" target="G1"{claim}"#),
        );
    }
    let diagram = engine().layout(&below_a_tall_context(&body));
    let report = check(&diagram);
    assert_eq!(report.acp_square_overlaps, [], "{report:?}");
    // Setup: no place for the label is clear of every line.
    assert!(
        !report.acp_label_overlaps.is_empty(),
        "setup: the label found a clear place"
    );
    let square = acp_square(&diagram, "G1", "H2");
    assert!(
        distance_to_line(first_edge(&diagram, "I2"), square.centre()) < 0.01,
        "{square:?}"
    );
}

/// G3, below a context tall enough that its lines share a long stem,
/// and its evidence: four solutions, the third large and marked by a
/// labelled ball. The line to it comes from the left, so its label's first
/// side is the right, where the line to the small fourth solution still
/// runs down; on the left, no line runs.
fn ball_label_beside_a_sibling_line() -> View {
    let described = |kind: &str, id: &str, name: &str, extra: &str, text: &str, inner: &str| {
        format!(
            r#"<argumentElement xmi:type="sacm:{kind}" xmi:id="{id}"{extra}><name content="{name}"/><description xmi:id="d_{id}"><content><value lang="en" content="{text}"/></content></description>{inner}</argumentElement>"#
        )
    };
    let ball = r#"<implementationConstraint xmi:id="ic_Sn4"><content><value lang="en" content="one per function of the brake controller"/></content></implementationConstraint><taggedValue xmi:id="tv_Sn4_ball"><key><value content="assuranceForge.gsn.multiplicity"/></key><content><value content="many"/></content></taggedValue><taggedValue xmi:id="tv_Sn4_label"><key><value content="assuranceForge.gsn.multiplicity.label"/></key><content><value content="ic_Sn4"/></content></taggedValue>"#;
    case_view(
        &[
            described("Claim", "G3", "BrakingVerified", "", "The braking functions are verified.", ""),
            described("ArtifactReference", "Sn2", "ValidationReport", "", "Validation report VR-04, section 6.3, table 12.", ""),
            described("ArtifactReference", "Sn3", "Inspection", "", "Inspection record.", ""),
            described(
                "ArtifactReference",
                "Sn4",
                "FunctionTests",
                r#" isAbstract="true""#,
                "The test report of {function}, from the verification campaign of the released brake software, version 17.",
                ball,
            ),
            described("ArtifactReference", "Sn5", "Judgement", "", "Engineering judgement", ""),
            element(
                "AssertedEvidence",
                "E2",
                r#" source="Sn2 Sn3 Sn4 Sn5" target="G3""#,
            ),
            described(
                "ArtifactReference",
                "C1",
                "OperatingConditions",
                "",
                "The operating conditions: wet and dry roads, gradients up to twelve percent, loads from empty to the gross vehicle weight, ambient temperatures from minus thirty to plus fifty degrees, and speeds up to the vehicle's maximum, as the vehicle specification, revision four, lists them in its second chapter, with the limits of each and the combinations the hazard analysis found to matter most for stopping distance, brake fade and the wear of the friction material over the service life.",
                "",
            ),
            element("AssertedContext", "X2", r#" source="C1" target="G3""#),
        ]
        .concat(),
    )
}

/// E13: a ball's label whose first side a sibling line crosses goes to its
/// other side, which no line crosses.
#[test]
fn e13_a_balls_label_crossed_by_a_sibling_line_goes_to_its_clear_side() {
    let diagram = engine().layout(&ball_label_beside_a_sibling_line());
    let report = check(&diagram);
    assert!(report.is_valid(), "{report:?}");
    let edge = diagram
        .edges
        .iter()
        .find(|edge| edge.to == "Sn4")
        .unwrap_or_else(|| panic!("setup: no line to Sn4"));
    let ball = edge
        .multiplicity
        .as_ref()
        .unwrap_or_else(|| panic!("setup: no ball"));
    let label = ball
        .label
        .as_ref()
        .unwrap_or_else(|| panic!("setup: no label"));
    // Setup: the line comes into Sn4 from the left, so its label's first
    // side is the right.
    assert!(edge.points[0].x < ball.centre.x, "setup: {:?}", edge.points);
    // To the left of the ball.
    assert!(label.x + label.width < ball.centre.x, "{label:?} {ball:?}");
    // On the right, the line to Sn5 would run through it.
    let mut right = diagram.clone();
    let moved = right
        .edges
        .iter_mut()
        .find(|edge| edge.to == "Sn4")
        .and_then(|edge| edge.multiplicity.as_mut())
        .and_then(|ball| ball.label.as_mut())
        .unwrap_or_else(|| panic!("setup: no label"));
    moved.x = ball.centre.x + ball.radius + 4.0;
    let report = check(&right);
    assert!(!report.is_valid());
    assert_eq!(
        report.ball_label_crossings,
        [af_layout::BallLabelCrossing {
            relationship: "E2".to_owned(),
            other: "E2".to_owned(),
        }],
    );
}

#[test]
fn the_geometry_check_finds_an_assurance_claim_points_square_crossed_by_another_line() {
    let diagram = engine().layout(&acp_on_a_shared_stem());
    assert_eq!(check(&diagram).acp_square_overlaps, []);
    // The square put back at its line's midpoint, on the stem the line to
    // G2 shares.
    let middle = from_midpoint(first_edge(&diagram, "E1"), 0.0);
    let mut moved = diagram.clone();
    let acp = moved
        .edges
        .iter_mut()
        .find(|edge| edge.relationship == "E1")
        .and_then(|edge| edge.acps.first_mut())
        .unwrap_or_else(|| panic!("setup: no point"));
    acp.square.x = middle.x - acp.square.width / 2.0;
    acp.square.y = middle.y - acp.square.height / 2.0;
    let report = check(&moved);
    assert!(!report.is_valid());
    // The line to G2 crosses it; its own line, which runs through it, not.
    assert_eq!(
        report.acp_square_overlaps,
        [af_layout::AcpSquareOverlap {
            claim: "ACP1".to_owned(),
            relationship: "I1".to_owned(),
        }],
    );
}

#[test]
fn the_geometry_check_finds_a_balls_label_crossed_by_its_own_line() {
    let diagram = engine().layout(&sample_view("pattern.sacm.xmi", "en"));
    assert_eq!(check(&diagram).ball_label_crossings, []);
    // A label moved onto the line that carries its ball.
    let mut moved = diagram.clone();
    let edge = moved
        .edges
        .iter_mut()
        .find(|edge| {
            edge.multiplicity
                .as_ref()
                .is_some_and(|ball| ball.label.is_some())
        })
        .unwrap_or_else(|| panic!("setup: no labelled ball"));
    let relationship = edge.relationship.clone();
    let centre = edge
        .multiplicity
        .as_ref()
        .map(|ball| ball.centre)
        .unwrap_or_else(|| panic!("setup: no ball"));
    if let Some(label) = edge
        .multiplicity
        .as_mut()
        .and_then(|ball| ball.label.as_mut())
    {
        label.x = centre.x - label.width / 2.0;
        label.baseline = centre.y - 20.0;
    }
    let report = check(&moved);
    assert!(!report.is_valid());
    assert!(
        report
            .ball_label_crossings
            .iter()
            .any(|crossing| crossing.relationship == relationship && crossing.other == relationship),
        "{:?}",
        report.ball_label_crossings
    );
}

// ===== Away elements (R19, MX14 of the modular plan) =====

#[test]
fn mx14_the_modular_fixture_is_held_by_the_geometry_check_in_both_languages() {
    for language in ["en", "ja"] {
        let diagram = engine().layout(&sample_view("modular.sacm.xmi", language));
        let report = check(&diagram);
        assert!(report.is_valid(), "{language}: {report:?}");
        let away = diagram
            .nodes
            .iter()
            .filter(|node| node.away.is_some())
            .count();
        assert_eq!(away, 10, "{language}");
    }
}

#[test]
fn mx14_an_away_solution_is_a_semicircle_on_a_body_and_its_compartment() {
    let diagram = engine().layout(&sample_view("modular.sacm.xmi", "en"));
    for (id, module) in [
        ("away_solution", "Braking"),
        ("away_solution_interface", "BrakingInterface"),
    ] {
        let drawn = node(&diagram, id);
        assert_eq!(drawn.kind, NodeKind::Solution, "{id}");
        let af_layout::ShapeKind::Dome { height } = drawn.shape.kind else {
            panic!("{id}: {:?}", drawn.shape.kind);
        };
        let rect = drawn.shape.rect;
        let away = drawn.away.as_ref().expect("a compartment");
        // Table 1:4-1: a semi-circle across the whole width, its ends run
        // straight down to the compartment's line.
        assert!((height - rect.width / 2.0).abs() < 0.01, "{id}: {height}");
        assert!(away.divider >= rect.y + height, "{id}");
        let label: Vec<&str> = away.label.iter().map(|line| line.text.as_str()).collect();
        assert_eq!(label, [module], "{id}");
        assert_eq!(away.cites, "BSn1", "{id}");
        // The text is above the line, inside the shape; no letter.
        for line in &drawn.text {
            assert!(line.baseline < away.divider, "{id}: {line:?}");
        }
        assert!(
            drawn
                .decorators
                .iter()
                .all(|decorator| !matches!(decorator, Decorator::Letter { .. })),
            "{id}"
        );
        // A line comes into the top of the arch, its middle.
        let top = drawn.shape.outline_point(0.0, -1.0);
        assert!((top.y - rect.y).abs() < 0.01, "{id}: {top:?}");
    }
}

#[test]
fn mx14_an_away_context_has_its_top_corners_rounded_and_its_compartment_square() {
    let diagram = engine().layout(&sample_view("modular.sacm.xmi", "en"));
    let drawn = node(&diagram, "away_context");
    assert_eq!(drawn.kind, NodeKind::Context);
    let af_layout::ShapeKind::RoundedTop { radius } = drawn.shape.kind else {
        panic!("{:?}", drawn.shape.kind);
    };
    assert!(radius > 0.0);
    let rect = drawn.shape.rect;
    let away = drawn.away.as_ref().expect("a compartment");
    assert!(away.divider > rect.y + radius && away.divider < rect.bottom());
    for line in &drawn.text {
        assert!(line.baseline < away.divider, "{line:?}");
    }
    let label: Vec<&str> = away.label.iter().map(|line| line.text.as_str()).collect();
    assert_eq!(label, ["Braking"]);
    // A local context's shape is unchanged.
    assert!(matches!(
        node(&diagram, "BC1").shape.kind,
        af_layout::ShapeKind::RoundedRectangle { .. }
    ));
}

#[test]
fn mx14_a_rounded_top_s_outline_is_round_above_and_square_below() {
    let shape = af_layout::Shape {
        kind: af_layout::ShapeKind::RoundedTop { radius: 20.0 },
        rect: af_layout::Rect {
            x: 0.0,
            y: 0.0,
            width: 120.0,
            height: 80.0,
        },
    };
    let c = shape.rect.centre();
    // To the corners: the bottom ones are reached, the top ones cut by the
    // radius.
    let bottom = shape.outline_point(60.0, 40.0);
    assert!(
        (bottom.x - 120.0).abs() < 0.01 && (bottom.y - 80.0).abs() < 0.01,
        "{bottom:?}"
    );
    let top = shape.outline_point(60.0, -40.0);
    assert!(top.x < 120.0 - 1.0 && top.y > 1.0, "{top:?}");
    let (u, v) = (top.x - 100.0, top.y - 20.0);
    assert!((u.hypot(v) - 20.0).abs() < 0.01, "{top:?}");
    for step in 0..72 {
        let angle = step as f32 * std::f32::consts::TAU / 72.0;
        let point = shape.outline_point(angle.cos(), angle.sin());
        let (x, y) = (point.x, point.y);
        let in_corner = y < 20.0 && (x < 20.0 || x > 100.0);
        let on_corner = in_corner && {
            let cx = if x < 20.0 { 20.0 } else { 100.0 };
            ((x - cx).hypot(y - 20.0) - 20.0).abs() < 0.01
        };
        let on_edge = !in_corner
            && (x.abs() < 0.01
                || (x - 120.0).abs() < 0.01
                || y.abs() < 0.01
                || (y - 80.0).abs() < 0.01);
        assert!(on_corner || on_edge, "angle {angle}: {point:?} from {c:?}");
    }
}

#[test]
fn mx14_an_away_goal_is_a_rectangle_with_the_module_in_a_compartment_below_its_text() {
    let diagram = engine().layout(&sample_view("modular.sacm.xmi", "en"));
    let goal = node(&diagram, "away_goal_interface");
    assert_eq!(goal.kind, NodeKind::Goal);
    assert_eq!(goal.shape.kind, af_layout::ShapeKind::Rectangle);
    let away = goal.away.as_ref().expect("a compartment");
    let rect = goal.shape.rect;
    assert!(away.divider > rect.y && away.divider < rect.bottom());
    // The identifier, name and statement are above the line.
    for line in &goal.text {
        assert!(line.baseline < away.divider, "{line:?}");
    }
    let label: Vec<&str> = away.label.iter().map(|line| line.text.as_str()).collect();
    assert_eq!(label, ["BrakingInterface"]);
    assert!(away.label.iter().all(|line| line.role == TextRole::Module));
    assert_eq!(
        (away.cites.as_str(), away.package.as_str()),
        ("BG2", "pkg_braking")
    );
    // The symbol is left of the identifier, its tab on its top left.
    assert!(away.symbol.right() < away.label[0].x);
    assert_eq!(away.tab.x, away.symbol.x);
    assert!((away.tab.bottom() - away.symbol.y).abs() < 0.01);
    // The cited goal is undeveloped: the diamond is below the compartment.
    let diamond = goal
        .decorators
        .iter()
        .find_map(|decorator| match decorator {
            Decorator::Undeveloped { centre, .. } => Some(*centre),
            _ => None,
        })
        .expect("the undeveloped mark");
    assert!(diamond.y > rect.bottom());
}

#[test]
fn mx14_an_away_assumption_is_a_shallow_arch_on_a_body_and_its_compartment_with_its_letter_at_the_top_right()
 {
    let diagram = engine().layout(&sample_view("modular.sacm.xmi", "en"));
    for (id, letter) in [
        ("away_assumption_cited", 'A'),
        ("away_justification_cited", 'J'),
    ] {
        let drawn = node(&diagram, id);
        let af_layout::ShapeKind::Dome { height } = drawn.shape.kind else {
            panic!("{id}: {:?}", drawn.shape.kind);
        };
        let rect = drawn.shape.rect;
        let away = drawn.away.as_ref().expect("a compartment");
        // Table 1:4-1's figure: an arch a quarter as high as it is wide, its
        // ends run straight down to the compartment's line.
        assert!((height - rect.width / 4.0).abs() < 0.01, "{id}: {height}");
        assert!(
            drawn.bounds.y >= rect.y - 0.01,
            "{id}: the letter is below the top"
        );
        assert!(away.divider > rect.y + height + 1.0, "{id}");
        // The text between the arch and the line, the statement in the body.
        for line in &drawn.text {
            assert!(line.baseline < away.divider, "{id}: {line:?}");
            assert!(line.baseline - line.size > rect.y, "{id}: {line:?}");
        }
        let statement = drawn
            .text
            .iter()
            .rfind(|line| line.role == TextRole::Statement)
            .expect("a statement");
        assert!(statement.baseline > rect.y + height, "{id}: {statement:?}");
        // A line comes into the top of the dome, its middle.
        let top = drawn.shape.outline_point(0.0, -1.0);
        assert!((top.y - rect.y).abs() < 0.01, "{id}: {top:?}");
        let (x, baseline) = drawn
            .decorators
            .iter()
            .find_map(|decorator| match decorator {
                Decorator::Letter {
                    text, x, baseline, ..
                } if *text == letter => Some((*x, *baseline)),
                _ => None,
            })
            .expect("the letter");
        assert!(x > rect.centre().x && baseline < rect.y + height, "{id}");
        assert!(x < rect.right() && x > rect.right() - 20.0, "{id}: {x}");
        assert!(
            !inside(drawn, Point { x, y: baseline }),
            "{id}: the letter is outside the dome"
        );
    }
}

#[test]
fn mx14_a_narrow_dome_raises_its_arch_to_hold_its_letter_inside_the_node_s_top() {
    // The narrowest away assumption, with short texts and module, at the
    // default identifier size and a larger one.
    let mut narrow = sample_view("modular.sacm.xmi", "en");
    for node in &mut narrow.nodes {
        if let Some(away) = node.away.as_mut() {
            away.module_name = "B".into();
            node.identifier = "A1".into();
            node.name = None;
            node.statement = Some("x".into());
        }
    }
    for identifier_size in [12.0, 16.0] {
        let style = Style {
            identifier_size,
            identifier_line_height: identifier_size * 4.0 / 3.0,
            ..Style::default()
        };
        let diagram = Engine::new(fonts(), style).layout(&narrow);
        assert!(check(&diagram).is_valid(), "{identifier_size}");
        for id in ["away_assumption_cited", "away_justification_cited"] {
            let drawn = node(&diagram, id);
            let af_layout::ShapeKind::Dome { height } = drawn.shape.kind else {
                panic!("{id}: {:?}", drawn.shape.kind);
            };
            let rect = drawn.shape.rect;
            // The letter's footprint starts at the node's top or below it,
            // and the arch is no lower than a quarter of the width.
            assert!(
                drawn.bounds.y >= rect.y - 0.01,
                "{id} {identifier_size}: {:?} {rect:?}",
                drawn.bounds
            );
            assert!(height >= rect.width / 4.0 - 0.01, "{id}");
            let (x, baseline) = drawn
                .decorators
                .iter()
                .find_map(|decorator| match decorator {
                    Decorator::Letter { x, baseline, .. } => Some((*x, *baseline)),
                    _ => None,
                })
                .expect("the letter");
            assert!(!inside(drawn, Point { x, y: baseline }), "{id}");
            assert!(x < rect.right(), "{id}");
        }
    }
}

#[test]
fn mx14_a_dome_s_outline_meets_every_ray_on_its_curve_or_its_sides() {
    let shape = af_layout::Shape {
        kind: af_layout::ShapeKind::Dome { height: 40.0 },
        rect: af_layout::Rect {
            x: 0.0,
            y: 0.0,
            width: 120.0,
            height: 70.0,
        },
    };
    let c = shape.rect.centre();
    for step in 0..72 {
        let angle = step as f32 * std::f32::consts::TAU / 72.0;
        let point = shape.outline_point(angle.cos(), angle.sin());
        let (x, y) = (point.x, point.y);
        let on_curve = y <= 40.0 + 0.01 && {
            let (u, v) = ((x - 60.0) / 60.0, (y - 40.0) / 40.0);
            (u * u + v * v - 1.0).abs() < 0.01
        };
        let on_sides = y >= 40.0 - 0.01
            && ((x.abs() < 0.01 || (x - 120.0).abs() < 0.01) || (y - 70.0).abs() < 0.01);
        assert!(on_curve || on_sides, "angle {angle}: {point:?} from {c:?}");
    }
}

#[test]
fn mx14_the_check_reports_text_on_the_wrong_side_of_the_compartment_s_line() {
    let valid = engine().layout(&sample_view("modular.sacm.xmi", "en"));
    let at = valid
        .nodes
        .iter()
        .position(|node| node.id == "away_goal_cited")
        .expect("the away goal");
    // The module identifier moved above the line.
    let mut diagram = valid.clone();
    let away = diagram.nodes[at].away.as_mut().expect("a compartment");
    let divider = away.divider;
    away.label[0].baseline = divider - 2.0;
    let report = check(&diagram);
    assert!(!report.is_valid());
    let texts = valid.nodes[at].text.len();
    assert_eq!(report.text_escapes[0].line, texts);
    // The statement moved below it.
    let mut diagram = valid.clone();
    let last = diagram.nodes[at].text.len() - 1;
    diagram.nodes[at].text[last].baseline = divider + 4.0;
    let report = check(&diagram);
    assert_eq!(report.text_escapes.len(), 1);
    assert_eq!(report.text_escapes[0].line, last);
    // The symbol moved out of the compartment.
    let mut diagram = valid.clone();
    let away = diagram.nodes[at].away.as_mut().expect("a compartment");
    away.symbol.y = divider - away.symbol.height;
    assert!(!check(&diagram).is_valid());
    // A dome's widest line raised into its arch, where the arch is
    // narrower than the line: outside the shape, though inside its box.
    let mut diagram = valid;
    let dome = diagram
        .nodes
        .iter()
        .position(|node| node.id == "away_assumption_cited")
        .expect("the away assumption");
    let af_layout::ShapeKind::Dome { height } = diagram.nodes[dome].shape.kind else {
        panic!("setup: not a dome");
    };
    let rect = diagram.nodes[dome].shape.rect;
    let widest = (0..diagram.nodes[dome].text.len())
        .max_by(|a, b| {
            let text = &diagram.nodes[dome].text;
            text[*a].width.total_cmp(&text[*b].width)
        })
        .expect("setup: text");
    let statement = &mut diagram.nodes[dome].text[widest];
    assert!(statement.width > rect.width / 2.0, "setup: {statement:?}");
    statement.baseline = rect.y + height / 3.0 + statement.size;
    let report = check(&diagram);
    assert_eq!(report.text_escapes.len(), 1, "{report:?}");
    assert_eq!(report.text_escapes[0].line, widest);
}

#[test]
fn a_diagram_marked_at_once_keeps_each_width_to_its_font_and_size() {
    // H5: one marker for a diagram keeps the widths it measured; a text
    // drawn as a name (semibold) and the same text as a statement (regular)
    // are each measured in their own font, as for one node at a time.
    let text = r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="C"/>
  <argumentPackage xmi:id="p"><name content="P"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="g"><name content="Every hazard is mitigated"/><description xmi:id="d"><content><value lang="en" content="Every hazard is mitigated"/></content></description></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="h"><name content="G2"/><description xmi:id="e"><content><value lang="en" content="Every hazard is mitigated"/></content></description></argumentElement>
  </argumentPackage>
</sacm:AssuranceCasePackage>"#;
    let document = match xmi::read(
        text.as_bytes(),
        &ReadOptions::default().with_mode(Mode::Strict),
    ) {
        Ok(output) => output.into_document(),
        Err(error) => panic!("setup: {error:?}"),
    };
    let view = view(&document, "en");
    let mut engine = engine();
    let statement = "Every hazard is mitigated";
    let uses = [(6..12, "hazard".to_owned())];
    for style in [
        Style::default(),
        Style {
            text_size: 18.0,
            ..Style::default()
        },
    ] {
        assert!(engine.set_style(style) || style == Style::default());
        let diagram = engine.layout(&view);
        let nodes = [node(&diagram, "g"), node(&diagram, "h")];
        let measured: Vec<_> = nodes
            .iter()
            .map(|each| engine.term_marks(each, statement, &uses))
            .collect();
        // Setup: the name's semibold "hazard" is wider than the statement's.
        assert_ne!(measured[0][0].width, measured[1][0].width, "{measured:?}");
        let mut marker = engine.term_marker();
        let kept: Vec<_> = nodes
            .iter()
            .map(|each| marker.term_marks(each, statement, &uses))
            .collect();
        assert_eq!(kept, measured);
    }
}

/// Each mark holds the whole id of its term, on each copy of a shared leaf:
/// a small file could ask for more memory than there is (#1681).
#[test]
fn the_marks_of_one_diagram_hold_no_more_than_their_limit() {
    let (mut engine, node, statement) = statement_of("en", "G1");
    let term = "t".repeat(1 << 20);
    let uses = [(0..3, term.as_str())];
    let mut marker = engine.term_marker();
    let made: usize = (0..100)
        .map(|_| marker.term_marks(&node, &statement, &uses).len())
        .sum();
    assert!((20..=32).contains(&made), "{made}");
    // Characters without a width stay on one line, however many: the line
    // before each use is measured, so those count too.
    let mut long = node.clone();
    let line = long
        .text
        .iter_mut()
        .find(|line| line.role == af_layout::TextRole::Statement)
        .unwrap_or_else(|| panic!("no statement"));
    line.text = "\u{2060}".repeat(12_000);
    let text = line.text.clone();
    long.text
        .retain(|line| line.role != af_layout::TextRole::Statement || line.text == text);
    let each: Vec<_> = (0..12_000).map(|i| (i * 3..i * 3 + 3, "t")).collect();
    let mut marker = engine.term_marker();
    let made = marker.term_marks(&long, &text, &each).len();
    assert!((1_000..4_000).contains(&made), "{made}");
    // The next diagram's are its own.
    let mut marker = engine.term_marker();
    assert_eq!(marker.term_marks(&node, &statement, &uses).len(), 1);
}

/// A text measured in part when a layout is given up is not kept: the next
/// layout, of the same texts, is as a new engine's (#1681).
#[test]
fn a_layout_given_up_gives_nothing_and_keeps_nothing() {
    let mut view = sample_view("terms.sacm.xmi", "en");
    view.nodes[0].statement = Some("b".repeat(200_000));
    let mut engine = engine();
    let asked = std::cell::Cell::new(0);
    let given_up = engine.layout_until(&view, &|| {
        asked.set(asked.get() + 1);
        true
    });
    assert!(given_up.is_none());
    assert_eq!(asked.get(), 1, "asked no more once told");
    assert_eq!(engine.cached_texts(), 0);
    let whole = engine.layout_until(&view, &|| false);
    assert_eq!(whole, Some(self::engine().layout(&view)));
}

// ===== The public decorator (R26; MX16 of the modular plan) =====

/// The public decorator's two rectangles, symbol and tab, of the node `id`.
fn public_mark(diagram: &Diagram, id: &str) -> (af_layout::Rect, af_layout::Rect) {
    node(diagram, id)
        .decorators
        .iter()
        .find_map(|decorator| match decorator {
            Decorator::Public { symbol, tab } => Some((*symbol, *tab)),
            _ => None,
        })
        .unwrap_or_else(|| panic!("{id}: no public decorator"))
}

#[test]
fn mx16_the_public_fixtures_are_held_by_the_geometry_check_in_both_languages() {
    for (sample, public) in [
        (
            "modular.sacm.xmi",
            ["BG1", "BG2", "BA1", "BJ1", "BSn1", "BC1"].as_slice(),
        ),
        (
            "modular-public.sacm.xmi",
            ["BG1", "BA1", "away_through"].as_slice(),
        ),
    ] {
        for language in ["en", "ja"] {
            let diagram = engine().layout(&sample_view(sample, language));
            let report = check(&diagram);
            assert!(report.is_valid(), "{sample} {language}: {report:?}");
            let mut drawn: Vec<&str> = diagram
                .nodes
                .iter()
                .filter(|node| {
                    node.decorators
                        .iter()
                        .any(|decorator| matches!(decorator, Decorator::Public { .. }))
                })
                .map(|node| node.id.as_str())
                .collect();
            drawn.sort_unstable();
            let mut expected = public.to_vec();
            expected.sort_unstable();
            assert_eq!(drawn, expected, "{sample} {language}");
        }
    }
}

#[test]
fn mx16_on_a_box_the_decorator_is_inside_at_the_top_right_with_the_text_below_it() {
    // Table 1:4-1: "superimposed on" the symbol, "at the top right ...
    // within the element shape".
    let diagram = engine().layout(&sample_view("modular.sacm.xmi", "en"));
    for id in ["BG1", "BC1"] {
        let drawn = node(&diagram, id);
        let rect = drawn.shape.rect;
        let (symbol, tab) = public_mark(&diagram, id);
        // Inside, nearer the right than the left, at the top.
        for part in [symbol, tab] {
            assert!(
                part.x > rect.x + rect.width / 2.0 && part.right() < rect.right(),
                "{id}: {part:?}"
            );
            assert!(
                part.y > rect.y && part.bottom() < rect.y + rect.height / 2.0,
                "{id}: {part:?}"
            );
        }
        // The tab on the symbol, at its left.
        assert!(
            (tab.bottom() - symbol.y).abs() < 0.01 && (tab.x - symbol.x).abs() < 0.01,
            "{id}"
        );
        // Every line of text starts below the symbol.
        for line in &drawn.text {
            assert!(
                line.baseline - line.size >= symbol.bottom(),
                "{id}: {line:?} under {symbol:?}"
            );
        }
    }
}

#[test]
fn mx16_on_a_curved_shape_the_decorator_is_outside_up_and_right_of_its_top_right() {
    // "Where this is not practical": an ellipse's or a circle's top right
    // leaves no room inside, so it is drawn just outside, there.
    let diagram = engine().layout(&sample_view("modular.sacm.xmi", "en"));
    for id in ["BA1", "BJ1", "BSn1"] {
        let drawn = node(&diagram, id);
        let rect = drawn.shape.rect;
        let corner = drawn.shape.outline_point(rect.width, -rect.height);
        let (symbol, tab) = public_mark(&diagram, id);
        assert!(
            symbol.x > corner.x && symbol.bottom() < corner.y,
            "{id}: {symbol:?} {corner:?}"
        );
        assert!(tab.x > corner.x && tab.bottom() <= symbol.y + 0.01, "{id}");
        // Within the node's bounds, so nothing is laid over it.
        for part in [symbol, tab] {
            assert!(
                part.right() <= drawn.bounds.right() && part.y >= drawn.bounds.y,
                "{id}"
            );
        }
    }
}

#[test]
fn mx16_on_an_away_assumption_the_decorator_goes_beyond_its_letter() {
    // Its dome's top right holds the letter A (Table 1:4-1): the decorator
    // is beyond it, outside the shape, its foot on the letter's baseline.
    let diagram = engine().layout(&sample_view("modular-public.sacm.xmi", "en"));
    let drawn = node(&diagram, "away_through");
    let (x, baseline) = drawn
        .decorators
        .iter()
        .find_map(|decorator| match decorator {
            Decorator::Letter { x, baseline, .. } => Some((*x, *baseline)),
            _ => None,
        })
        .expect("its letter");
    let (symbol, tab) = public_mark(&diagram, "away_through");
    assert!(symbol.x > x && tab.x > x, "{symbol:?} {x}");
    assert!(symbol.x >= drawn.shape.rect.right(), "{symbol:?}");
    assert!(
        (symbol.bottom() - baseline).abs() < 0.01,
        "{symbol:?} {baseline}"
    );
    assert!(check(&diagram).public_overlaps.is_empty());
}

#[test]
fn mx16_the_geometry_check_finds_a_public_decorator_over_the_text() {
    let valid = engine().layout(&sample_view("modular-public.sacm.xmi", "en"));
    assert!(check(&valid).public_overlaps.is_empty());
    let mut moved = valid.clone();
    let bg1 = moved
        .nodes
        .iter_mut()
        .find(|node| node.id == "BG1")
        .unwrap_or_else(|| panic!("setup: BG1"));
    let (x, top) = (bg1.text[0].x, bg1.text[0].baseline - bg1.text[0].size);
    for decorator in &mut bg1.decorators {
        if let Decorator::Public { symbol, tab } = decorator {
            symbol.x = x;
            symbol.y = top;
            tab.x = x;
            tab.y = top - tab.height;
        }
    }
    let report = check(&moved);
    assert!(!report.is_valid());
    assert_eq!(report.public_overlaps.len(), 1, "{report:?}");
    assert_eq!(report.public_overlaps[0].node, "BG1");
    // Half in and half out of an ellipse is found too.
    let mut moved = valid.clone();
    let ba1 = moved
        .nodes
        .iter_mut()
        .find(|node| node.id == "BA1")
        .unwrap_or_else(|| panic!("setup: BA1"));
    let corner = ba1
        .shape
        .outline_point(ba1.shape.rect.width, -ba1.shape.rect.height);
    for decorator in &mut ba1.decorators {
        if let Decorator::Public { symbol, tab } = decorator {
            symbol.x = corner.x - symbol.width / 2.0;
            symbol.y = corner.y - symbol.height / 2.0;
            tab.x = symbol.x;
            tab.y = symbol.y - tab.height;
        }
    }
    let report = check(&moved);
    assert_eq!(report.public_overlaps.len(), 1, "{report:?}");
    assert_eq!(report.public_overlaps[0].node, "BA1");
}

#[test]
fn dx9_an_off_diagram_decorator_over_another_node_or_under_a_line_is_reported() {
    // G2 of the shared support, repeated at the bottom of a fragment: its
    // triangle at the right of its bottom edge, its label below it.
    let view = sample_view("gallery-shared-support.sacm.xmi", "en");
    let marks = [af_layout::OffDiagram {
        node: "G2".to_owned(),
        up: false,
        label: "Diagram 2".to_owned(),
    }];
    let valid = engine().layout_split(&view, &marks);
    let report = check(&valid);
    assert!(report.is_valid(), "{report:?}");
    let mark = node(&valid, "G2")
        .decorators
        .iter()
        .find_map(|decorator| match decorator {
            Decorator::OffDiagram {
                triangle, label, ..
            } => Some((*triangle, label.clone())),
            _ => None,
        });
    let Some((triangle, label)) = mark else {
        panic!("no off-diagram decorator on G2")
    };
    assert_eq!(label.role, TextRole::OffDiagram);
    // The node's bounds hold it, so the layout keeps others clear of it.
    let bounds = node(&valid, "G2").bounds;
    assert!(bounds.bottom() >= label.baseline && bounds.bottom() >= triangle[0].y);

    // Another node drawn over the triangle.
    let mut covered = valid.clone();
    let at = af_layout::Rect {
        x: triangle[1].x,
        y: triangle[1].y,
        width: triangle[2].x - triangle[1].x,
        height: triangle[0].y - triangle[1].y,
    };
    let moved = covered
        .nodes
        .iter_mut()
        .find(|node| node.id == "G1")
        .map(|node| node.bounds = at);
    assert!(moved.is_some());
    let report = check(&covered);
    assert!(!report.is_valid());
    assert!(
        report
            .off_diagram_overlaps
            .iter()
            .any(|overlap| overlap.node == "G2" && overlap.other == "G1"),
        "{report:?}"
    );

    // A line run across the label.
    let mut crossed = valid.clone();
    let Some(edge) = crossed.edges.first_mut() else {
        panic!("setup: no edge")
    };
    let middle = label.baseline - label.size / 2.0;
    edge.points = vec![
        Point {
            x: label.x - 5.0,
            y: middle,
        },
        Point {
            x: label.x + label.width + 5.0,
            y: middle,
        },
    ];
    edge.head[0] = edge.points[1];
    let relationship = edge.relationship.clone();
    let report = check(&crossed);
    assert!(
        report
            .off_diagram_overlaps
            .iter()
            .any(|overlap| overlap.node == "G2" && overlap.other == relationship),
        "{report:?}"
    );
    assert!(!report.is_valid());

    // The canvas's layout of the same view has none.
    assert!(
        engine()
            .layout(&view)
            .nodes
            .iter()
            .flat_map(|node| &node.decorators)
            .all(|decorator| !matches!(decorator, Decorator::OffDiagram { .. }))
    );
}

// ===== Module and contract references (R27, R28; MX17 of the modular plan) =====

#[test]
fn mx17_references_are_drawn_with_their_tabs_and_held_by_the_check_in_both_languages() {
    for language in ["en", "ja"] {
        let diagram = engine().layout(&sample_view("modular-references.sacm.xmi", language));
        let report = check(&diagram);
        assert!(report.is_valid(), "{language}: {report:?}");
        for (id, tabs) in [
            ("ref_braking", 1),
            ("ref_steering", 1),
            ("ref_braking_context", 1),
            ("ref_contract", 2),
        ] {
            let drawn = node(&diagram, id);
            let rect = drawn.shape.rect;
            let found = drawn.shape.tabs();
            assert_eq!(found.len(), tabs, "{id}");
            // Table 1:4-1: "a second smaller rectangle adjoining at the top
            // left", and a contract reference's "at the top left and bottom
            // right", of equal size.
            let top = found[0];
            assert!(
                (top.x - rect.x).abs() < 0.01 && (top.bottom() - rect.y).abs() < 0.01,
                "{id}"
            );
            assert!(
                top.width < rect.width / 2.0,
                "{id}: a line meets the middle of the top"
            );
            if let Some(bottom) = found.get(1) {
                assert!((bottom.right() - rect.right()).abs() < 0.01, "{id}");
                assert!((bottom.y - rect.bottom()).abs() < 0.01, "{id}");
                assert_eq!((bottom.width, bottom.height), (top.width, top.height));
            }
            // Inside the bounds, so nothing is laid over them.
            for tab in &found {
                assert!(
                    tab.y >= drawn.bounds.y && tab.bottom() <= drawn.bounds.bottom(),
                    "{id}"
                );
            }
            // The module identifier first (Table 1:4-1, "{module Identifier}").
            assert_eq!(
                drawn.text.first().map(|line| line.role),
                Some(TextRole::Identifier),
                "{id}"
            );
        }
    }
}

#[test]
fn mx17_the_geometry_check_finds_a_tab_that_does_not_adjoin_its_rectangle() {
    let valid = engine().layout(&sample_view("modular-references.sacm.xmi", "en"));
    assert!(check(&valid).tabs_misplaced.is_empty());
    let mut moved = valid.clone();
    let index = moved
        .nodes
        .iter()
        .position(|node| node.id == "ref_contract")
        .expect("drawn");
    // The rectangle moved down off its tabs, as a layout that forgot them
    // would draw it.
    moved.nodes[index].shape.rect.y += 4.0;
    let report = check(&moved);
    assert_eq!(
        report
            .tabs_misplaced
            .iter()
            .map(|tab| tab.node.as_str())
            .collect::<Vec<_>>(),
        vec!["ref_contract"]
    );
    assert!(!report.is_valid());
}

// ===== To be supported by contract (R29, M9) =====

/// The node's to-be-supported-by-contract symbol and tabs, if it has one.
fn contract_mark(node: &DiagramNode) -> Option<(af_layout::Rect, [af_layout::Rect; 2])> {
    node.decorators
        .iter()
        .find_map(|decorator| match *decorator {
            Decorator::Contract { symbol, tabs } => Some((symbol, tabs)),
            _ => None,
        })
}

#[test]
fn mx18_the_contract_decorator_hangs_below_the_goal_and_is_held_by_the_check() {
    for language in ["en", "ja"] {
        let diagram = engine().layout(&sample_view("modular-contract.sacm.xmi", language));
        let report = check(&diagram);
        assert!(report.is_valid(), "{language}: {report:?}");
        for id in ["G2", "G4"] {
            let drawn = node(&diagram, id);
            let rect = drawn.shape.rect;
            let (symbol, [first, second]) =
                contract_mark(drawn).unwrap_or_else(|| panic!("{id}: no contract mark"));
            // Table 1:4-1: "attached centrally immediately below the goal".
            assert!((symbol.centre().x - rect.centre().x).abs() < 0.01, "{id}");
            assert!((first.y - rect.bottom()).abs() < 0.01, "{id}");
            // A miniature contract module symbol: tabs of equal size at the
            // top left and the bottom right.
            assert!((first.x - symbol.x).abs() < 0.01 && (first.bottom() - symbol.y).abs() < 0.01);
            assert!(
                (second.right() - symbol.right()).abs() < 0.01
                    && (second.y - symbol.bottom()).abs() < 0.01
            );
            assert_eq!((first.width, first.height), (second.width, second.height));
            assert!(drawn.bounds.bottom() >= second.bottom() - 0.01, "{id}");
            // Instead of the undeveloped diamond (mutually exclusive).
            assert!(mark(drawn, true).is_none(), "{id}");
        }
        // The undeveloped goal keeps its diamond and has no contract mark.
        let steering = node(&diagram, "G3");
        assert!(mark(steering, true).is_some());
        assert!(contract_mark(steering).is_none());
        // With "to be instantiated": the triangle about the diamond's centre,
        // its apex on the first tab's top and its base across the symbol
        // (Table 1:4-1's combined mark).
        let pattern = node(&diagram, "G4");
        let (centre, half) = mark(pattern, false).expect("G4's triangle");
        let (symbol, [first, _]) = contract_mark(pattern).expect("G4's mark");
        assert!((centre.y - half - first.y).abs() < 0.01);
        assert!((2.0 * half - symbol.width).abs() < 0.01);
        assert!(centre.y > symbol.y && centre.y < symbol.bottom());
        assert!(contract_mark(node(&diagram, "G1")).is_none());
    }
}

#[test]
fn mx18_a_line_from_a_supported_marked_goal_leaves_below_its_symbol() {
    // AF-GSN-020's goal: G1 is to be supported by contract and supported.
    let diagram = engine().layout(&sample_view("modular-contract-checks.sacm.xmi", "en"));
    assert!(check(&diagram).is_valid(), "{:?}", check(&diagram));
    let (symbol, [_, second]) = contract_mark(node(&diagram, "G1")).expect("G1's mark");
    let leaving = diagram
        .edges
        .iter()
        .find(|edge| edge.relationship == "inf_vehicle" && edge.from == "G1")
        .expect("the line from G1");
    let start = leaving.points[0];
    assert!(
        start.y >= symbol.bottom() - 0.01,
        "starts at {start:?}, inside {symbol:?}"
    );
    let crossing = along(leaving).into_iter().any(|point| {
        [symbol, second].iter().any(|part| {
            point.x > part.x + 0.5
                && point.x < part.right() - 0.5
                && point.y > part.y + 0.5
                && point.y < part.bottom() - 0.5
        })
    });
    assert!(!crossing, "the line crosses the symbol");
    // The away goal repeating a marked goal shows its mark too.
    assert!(contract_mark(node(&diagram, "away_braking")).is_some());
}

#[test]
fn mx18_the_geometry_check_finds_a_contract_decorator_out_of_place() {
    let valid = engine().layout(&sample_view("modular-contract.sacm.xmi", "en"));
    assert!(check(&valid).contracts_misplaced.is_empty());
    let moved_by = |id: &str, change: &dyn Fn(&mut DiagramNode)| {
        let mut moved = valid.clone();
        let index = moved
            .nodes
            .iter()
            .position(|node| node.id == id)
            .expect("drawn");
        change(&mut moved.nodes[index]);
        check(&moved)
    };
    // Off the goal's bottom: not "immediately below" it.
    let report = moved_by("G2", &|node| {
        for decorator in &mut node.decorators {
            if let Decorator::Contract { symbol, tabs } = decorator {
                symbol.y += 6.0;
                for tab in tabs {
                    tab.y += 6.0;
                }
            }
        }
    });
    assert_eq!(
        report
            .contracts_misplaced
            .iter()
            .map(|found| found.node.as_str())
            .collect::<Vec<_>>(),
        vec!["G2"]
    );
    assert!(!report.is_valid());
    // Beside the undeveloped diamond, which it excludes.
    let report = moved_by("G2", &|node| {
        node.decorators.push(Decorator::Undeveloped {
            centre: Point {
                x: node.shape.rect.centre().x,
                y: node.shape.rect.bottom() + 16.0,
            },
            half: 16.0,
        });
    });
    assert_eq!(report.contracts_misplaced.len(), 1, "{report:?}");
    // On a node that is no Goal.
    let report = moved_by("S1", &|node| {
        let pattern = valid
            .nodes
            .iter()
            .find(|other| other.id == "G2")
            .expect("G2");
        let mut mark = contract_mark(pattern).expect("G2's mark");
        let dx = node.shape.rect.centre().x - mark.0.centre().x;
        let dy = node.shape.rect.bottom() - mark.1[0].y;
        for part in std::iter::once(&mut mark.0).chain(mark.1.iter_mut()) {
            part.x += dx;
            part.y += dy;
        }
        node.bounds.height = node.bounds.height.max(mark.1[1].bottom() - node.bounds.y);
        node.decorators.push(Decorator::Contract {
            symbol: mark.0,
            tabs: mark.1,
        });
    });
    assert_eq!(
        report
            .contracts_misplaced
            .iter()
            .map(|found| found.node.as_str())
            .collect::<Vec<_>>(),
        vec!["S1"]
    );
}

#[test]
fn k1_a_contract_module_is_laid_out_as_an_argument_view() {
    // R30 (contracts plan CA5): its own diagram, drawn with the argument
    // view's notation (GSN v3 §1:4.3.5, §2:9.4): the away goal requiring
    // support on top, the one providing it below, each away context and
    // assumption beside its goal. One geometry, held by the check.
    let bytes = testdata("sacm/contract.sacm.xmi");
    let output = xmi::read(&bytes, &ReadOptions::default().with_mode(Mode::Strict))
        .unwrap_or_else(|error| panic!("setup: {error:?}"));
    let document = output.document();
    for language in ["en", "ja"] {
        let whole = view(document, language);
        let contract = af_gsn::view::of_package(document, &whole, "contract_braking")
            .expect("a contract module");
        let diagram = engine().layout(&contract);
        let report = check(&diagram);
        assert!(report.is_valid(), "{language}: {report:?}");
        assert_eq!(diagram.nodes.len(), 4);
        let top = node(&diagram, "away_required").shape.rect;
        let provided = node(&diagram, "away_provided").shape.rect;
        assert!(provided.y > top.bottom(), "{language}: support below");
        for (context, of) in [
            ("away_assumption", "away_required"),
            ("away_context", "away_provided"),
        ] {
            let context = node(&diagram, context).shape.rect;
            let of = node(&diagram, of).shape.rect;
            assert!(
                context.x >= of.right() || context.right() <= of.x,
                "{language}: context beside"
            );
        }
        // Each is drawn with its module compartment (Table 1:4-1).
        for id in [
            "away_required",
            "away_assumption",
            "away_provided",
            "away_context",
        ] {
            assert!(node(&diagram, id).away.is_some(), "{language}: {id}");
        }
        // The contract reference in the vehicle module opens it (R28).
        let vehicle = engine().layout(&whole);
        assert_eq!(
            node(&vehicle, "ref_contract").opens_module.as_deref(),
            Some("contract_braking")
        );
    }
}

// ===== Identifiers per module (modular plan MX22, M11) =====

#[test]
fn the_whole_case_draws_two_modules_g1_as_module_and_identifier() {
    // Each module numbers from G1: the whole case draws `[Vehicle]G1` and
    // `[Braking]G1` (GSN v3 §2:9.6.4), measured as identifiers are; a
    // package's diagram draws `G1`; the away goal draws G1 over its
    // module's compartment.
    let mut engine = engine();
    let bytes = testdata("sacm/modules-numbered-per-module.sacm.xmi");
    let read = xmi::read(&bytes, &ReadOptions::default().with_mode(Mode::Strict))
        .unwrap_or_else(|error| panic!("setup: {error:?}"));
    let document = read.document();
    let whole = view(document, "en");
    let diagram = engine.layout(&whole);
    let identifier = |diagram: &Diagram, id: &str| {
        node(diagram, id)
            .text
            .iter()
            .find(|line| line.role == TextRole::Identifier)
            .map(|line| line.text.clone())
            .unwrap_or_default()
    };
    assert_eq!(identifier(&diagram, "v_G1"), "[Vehicle]G1");
    assert_eq!(identifier(&diagram, "b_G1"), "[Braking]G1");
    assert_eq!(identifier(&diagram, "b_Sn2"), "Sn2");
    assert_eq!(identifier(&diagram, "v_away_G1"), "G1");
    let size = Style::default().identifier_size;
    let line = node(&diagram, "v_G1")
        .text
        .iter()
        .find(|line| line.role == TextRole::Identifier)
        .expect("drawn");
    let mono = engine.measure("[Vehicle]G1", size, Font::Mono);
    assert!((line.width - mono).abs() < 0.001, "{line:?} against {mono}");
    let vehicle = af_gsn::view::of_package(document, &whole, "pkg_vehicle").expect("a package");
    let diagram = engine.layout(&vehicle);
    assert_eq!(identifier(&diagram, "v_G1"), "G1");
}

/// Every file in `testdata/sacm`, read strictly where it can be.
fn every_sample() -> Vec<(String, af_gsn::view::View, af_gsn::view::View)> {
    let dir = format!("{}/../../testdata/sacm", env!("CARGO_MANIFEST_DIR"));
    let mut names: Vec<String> = std::fs::read_dir(&dir)
        .unwrap_or_else(|error| panic!("setup: {dir}: {error}"))
        .filter_map(Result::ok)
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .filter(|name| name.ends_with(".sacm.xmi"))
        .collect();
    names.sort();
    names
        .into_iter()
        .map(|name| {
            let bytes = testdata(&format!("sacm/{name}"));
            let read = xmi::read(&bytes, &ReadOptions::default().with_mode(Mode::Strict))
                .or_else(|_| xmi::read(&bytes, &ReadOptions::default()))
                .unwrap_or_else(|error| panic!("setup: {name}: {error:?}"));
            let en = view(read.document(), "en");
            let ja = view(read.document(), "ja");
            (name, en, ja)
        })
        .collect()
}

/// An assurance claim point on every support line, each its own.
fn with_a_point_on_every_support_line(mut view: View) -> View {
    let lines: Vec<af_gsn::view::Edge> = view
        .edges
        .iter()
        .filter(|edge| !edge.to_relationship && edge.kind == EdgeKind::SupportedBy)
        .cloned()
        .collect();
    for (n, edge) in lines.into_iter().enumerate() {
        view.acps.push(af_gsn::view::Acp {
            description: false,
            relationship: edge.relationship,
            from: edge.from,
            to: edge.to,
            claim: format!("FORCED_ACP{n}"),
            label: format!("ACP{n}"),
            package: None,
        });
    }
    view
}

/// A labelled ball on every support line that is the one line reaching
/// its element, where the view would draw one (R18).
fn with_a_ball_on_every_support_line(mut view: View) -> View {
    let reaching = |edge: &af_gsn::view::Edge| {
        !edge.to_relationship && matches!(edge.kind, EdgeKind::SupportedBy | EdgeKind::InContextOf)
    };
    let mut reached: HashMap<String, usize> = HashMap::new();
    for edge in view.edges.iter().filter(|edge| reaching(edge)) {
        *reached.entry(edge.to.clone()).or_default() += 1;
    }
    for edge in &mut view.edges {
        if reaching(edge) && edge.kind == EdgeKind::SupportedBy && reached[&edge.to] == 1 {
            edge.multiplicity = Some(Multiplicity {
                kind: MultiplicityKind::Many,
                label: Some("one per hazard (9)".to_owned()),
            });
        }
    }
    view
}

/// #818: in `modular-large`'s fan of 80 support lines, an assurance claim
/// point on every line finds no clear place in the band the lines bend in.
/// The layout makes room above the row for the labels, and every label is
/// clear of every line, node and mark, its square on its own line only.
#[test]
fn e11_in_a_wide_fan_every_assurance_claim_points_label_finds_room() {
    let plain = sample_view("modular-large.sacm.xmi", "en");
    let marked = with_a_point_on_every_support_line(plain.clone());
    let before = engine().layout(&plain);
    let diagram = engine().layout(&marked);
    let report = check(&diagram);
    assert_eq!(report.acp_label_overlaps, [], "{report:?}");
    assert_eq!(report.acp_square_overlaps, [], "{report:?}");
    assert_eq!(report.ball_overlaps, [], "{report:?}");
    let fan: Vec<&DiagramEdge> = diagram
        .edges
        .iter()
        .filter(|edge| edge.from == "s_S1" && edge.kind == EdgeKind::SupportedBy)
        .collect();
    assert!(fan.len() >= 80, "setup: the fan has {} lines", fan.len());
    assert!(fan.iter().all(|edge| edge.acps.len() == 1), "setup");
    // Setup: the room was made, below the band the fan bends in.
    let (row, row_before) = (node(&diagram, "s_G101"), node(&before, "s_G101"));
    assert!(
        row.shape.rect.y > row_before.shape.rect.y,
        "no room: {:?} {:?}",
        row.shape.rect,
        row_before.shape.rect
    );
    // Each square on its own line.
    for edge in &fan {
        let square = edge.acps[0].square;
        assert!(
            distance_to_line(edge, square.centre()) < 0.01,
            "{} {square:?}",
            edge.to
        );
    }
}

/// #818: every sample with an assurance claim point on every support line,
/// with a labelled ball on every support line that the view would draw one
/// on, and with both: no label of either is crossed by a line or drawn over
/// a node or another mark, in English and Japanese.
#[test]
fn e11_e13_marks_on_every_support_line_of_every_sample_have_clear_labels() {
    let mut engine = engine();
    let mut points = 0;
    let mut balls = 0;
    for (name, en, ja) in every_sample() {
        for (language, plain) in [("en", en), ("ja", ja)] {
            let marked = [
                with_a_point_on_every_support_line(plain.clone()),
                with_a_ball_on_every_support_line(plain.clone()),
                with_a_ball_on_every_support_line(with_a_point_on_every_support_line(plain)),
            ];
            for (variant, view) in marked.iter().enumerate() {
                let diagram = engine.layout(view);
                let report = check(&diagram);
                let at = format!("{name} {language} variant {variant}");
                assert_eq!(report.acp_label_overlaps, [], "{at}");
                assert_eq!(report.acp_square_overlaps, [], "{at}");
                assert_eq!(report.ball_label_crossings, [], "{at}");
                assert_eq!(report.ball_overlaps, [], "{at}");
                points += diagram.edges.iter().map(|e| e.acps.len()).sum::<usize>();
                balls += diagram
                    .edges
                    .iter()
                    .filter(|e| e.multiplicity.as_ref().is_some_and(|b| b.label.is_some()))
                    .count();
            }
        }
    }
    // The marks were drawn, and measured.
    assert!(points > 2_000, "{points}");
    assert!(balls > 2_000, "{balls}");
}

/// #818: the layout makes room for labels only where one found no clear
/// place. In every sample but the two fans that need it, an assurance claim
/// point on every support line moves no node.
#[test]
fn e11_points_whose_labels_find_a_place_move_no_node() {
    let mut engine = engine();
    let mut compared = 0;
    for (name, en, _) in every_sample() {
        if ["modular-large.sacm.xmi", "marks-in-a-wide-fan.sacm.xmi"].contains(&name.as_str()) {
            continue;
        }
        let before = engine.layout(&en);
        let after = engine.layout(&with_a_point_on_every_support_line(en));
        assert_eq!(before.nodes, after.nodes, "{name}");
        compared += after.edges.iter().filter(|e| !e.acps.is_empty()).count();
    }
    assert!(compared > 500, "{compared}");
}

/// #818, the gallery's fan: twelve lines into a row, each with an
/// assurance claim point. With no clear place in the band for every label,
/// the row is laid out lower than it is without the points, each square on
/// the straight run of its own line into its goal, and no label is crossed.
#[test]
fn e11_the_gallerys_wide_fan_makes_room_for_its_points_labels() {
    let marked = sample_view("marks-in-a-wide-fan.sacm.xmi", "en");
    let mut plain = marked.clone();
    plain.acps.clear();
    let diagram = engine().layout(&marked);
    let report = check(&diagram);
    assert!(report.is_valid(), "{report:?}");
    let before = engine().layout(&plain);
    assert!(
        node(&diagram, "G1").shape.rect.y > node(&before, "G1").shape.rect.y,
        "setup: no room was made"
    );
    // The goal above is where it was.
    assert_eq!(node(&diagram, "G0"), node(&before, "G0"));
    let mut on_runs = 0;
    for edge in diagram.edges.iter().filter(|edge| edge.from == "G0") {
        assert_eq!(edge.acps.len(), 1, "{}", edge.to);
        let square = edge.acps[0].square;
        assert!(distance_to_line(edge, square.centre()) < 0.01, "{square:?}");
        let end = edge.points[edge.points.len() - 1];
        if (square.centre().x - end.x).abs() < 0.01 {
            on_runs += 1;
        }
    }
    // Setup: some found no place in the band.
    assert!(on_runs > 0, "no square is on its line's straight run");
}

/// `before` small trees, a tree whose top goal is supported by twelve goals,
/// each by a relationship an assurance claim point marks, and `after` small
/// trees, the first's last goal `pad` characters longer: without the
/// points, and with them.
fn trees_beside_a_marked_fan(before: usize, after: usize, pad: usize) -> (View, View) {
    let claim = |id: &str, text: &str, extra: &str| {
        format!(
            r#"<argumentElement xmi:type="sacm:Claim" xmi:id="{id}"><name content="{id}"/>{extra}<description xmi:id="d_{id}"><content><value lang="en" content="{text}"/></content></description></argumentElement>"#
        )
    };
    let support = |id: &str, from: &str, to: &str, meta: &str| {
        format!(
            r#"<argumentElement xmi:type="sacm:AssertedInference" xmi:id="{id}" source="{from}" target="{to}"{meta}><name content="{id}"/></argumentElement>"#
        )
    };
    let mut body = String::new();
    for t in 0..before + 1 + after {
        if t == before {
            body += &claim(
                "F0",
                "Every identified hazard of the brake system is mitigated.",
                "",
            );
            for k in 1..=12 {
                body += &claim(&format!("F{k}"), &format!("Hazard H{k} is mitigated."), "");
                body += &claim(
                    &format!("ACP{k}"),
                    &format!("The analysis of hazard H{k} is complete."),
                    &format!(
                        r#"<taggedValue xmi:id="tv_ACP{k}"><key><value content="assuranceForge.gsn.acp"/></key><content><value content="description"/></content></taggedValue>"#
                    ),
                );
                body += &support(
                    &format!("FI{k}"),
                    &format!("F{k}"),
                    "F0",
                    &format!(r#" metaClaim="ACP{k}""#),
                );
            }
            continue;
        }
        // A goal over two, one of them over a third: three rows.
        let id = |n: usize| format!("T{t}_{n}");
        for n in 0..4 {
            let wider = if t == 0 && n == 2 {
                "x".repeat(pad)
            } else {
                String::new()
            };
            body += &claim(&id(n), &format!("Claim {n} of tree {t} holds.{wider}"), "");
        }
        for (n, (from, to)) in [(1, 0), (2, 0), (3, 1)].into_iter().enumerate() {
            body += &support(&format!("T{t}_I{n}"), &id(from), &id(to), "");
        }
    }
    let marked = case_view(&body);
    let mut plain = marked.clone();
    plain.acps.clear();
    (plain, marked)
}

/// #818: the room made above a row of one tree moves no other tree to
/// another shelf or sideways. Rows line up across a shelf, so a tree on the
/// marked tree's shelf has its rows from that one down lower by the room,
/// and every tree on a shelf below is lower by it as a whole; a tree on a
/// shelf above is where it was.
#[test]
fn e11_room_for_one_trees_labels_moves_no_other_tree_to_another_shelf() {
    let (before, after, pad) = BESIDE_THE_FAN;
    let (shelves, moved) = shelf_moves(before, after, pad);
    assert_eq!(moved, Vec::<String>::new());
    // Setup: trees on the shelf above, beside the fan and below.
    assert!(
        shelves.0 > 0 && shelves.1 > 0 && shelves.2 > 0,
        "{shelves:?}"
    );
}

/// How many small trees go before the marked fan and after it, and how
/// many characters longer the first's last goal is: chosen so that the
/// room, were it counted in the trees' area, would move trees to other
/// shelves.
const BESIDE_THE_FAN: (usize, usize, usize) = (8, 46, 400);

/// The other trees' nodes on the shelves above the fan's, on it and below
/// it, and those that moved other than room above the fan's row moves
/// them.
fn shelf_moves(before: usize, after: usize, pad: usize) -> ((usize, usize, usize), Vec<String>) {
    let (plain, marked) = trees_beside_a_marked_fan(before, after, pad);
    let mut engine = engine();
    let (was, now) = (engine.layout(&plain), engine.layout(&marked));
    assert!(check(&now).is_valid(), "{:?}", check(&now));
    let room = node(&now, "F1").shape.rect.y - node(&was, "F1").shape.rect.y;
    assert!(room > 0.0, "setup: no room was made");
    let fan_top = node(&was, "F0").shape.rect.centre().y;
    let mut shelves = (0, 0, 0);
    let mut moved = Vec::new();
    for t in (0..before + 1 + after).filter(|&t| t != before) {
        let root = node(&was, &format!("T{t}_0")).shape.rect.centre().y;
        for n in 0..4 {
            let id = format!("T{t}_{n}");
            let (a, b) = (node(&was, &id).shape.rect, node(&now, &id).shape.rect);
            let dy = b.y - a.y;
            let fine = if root < fan_top - 0.5 {
                shelves.0 += 1;
                dy == 0.0
            } else if root > fan_top + 0.5 {
                shelves.2 += 1;
                (dy - room).abs() < 0.01
            } else {
                shelves.1 += 1;
                dy == 0.0 || (dy - room).abs() < 0.01
            };
            if a.x != b.x || !fine {
                moved.push(format!("{id}: {a:?} -> {b:?}, room {room}"));
            }
        }
    }
    (shelves, moved)
}

/// #818: room above a row helps a point's label only if the label fits
/// beside its line between the next lines. In the gallery's fan with
/// labels too wide for that, no room is made and no node moves.
#[test]
fn e11_no_room_is_made_for_labels_too_wide_to_fit_between_the_lines() {
    let marked = sample_view("marks-in-a-wide-fan.sacm.xmi", "en");
    let mut wide = marked.clone();
    for acp in &mut wide.acps {
        acp.label = format!(
            "{}[TheConfidenceArgumentOfTheWholeFleetOfVehicles]",
            acp.label
        );
    }
    // The fan's first and last lines have room for any label on their outer
    // side: theirs are left out.
    let goals: Vec<String> = wide.acps.iter().map(|acp| acp.to.clone()).collect();
    let outer = [goals.first().cloned(), goals.last().cloned()];
    wide.acps
        .retain(|acp| !outer.contains(&Some(acp.to.clone())));
    assert!(wide.acps.len() >= 8, "setup: {goals:?}");
    let mut plain = marked.clone();
    plain.acps.clear();
    let mut engine = engine();
    // Setup: with their own labels, room is made.
    assert_ne!(engine.layout(&marked).nodes, engine.layout(&plain).nodes);
    assert_eq!(engine.layout(&wide).nodes, engine.layout(&plain).nodes);
}

#[test]
fn every_line_drawn_is_the_line_of_exactly_one_row() {
    // The canvas reaches a line from the row it places (#1291): a second
    // parent's line, a challenger's second target and a second line between
    // the same two nodes each have a reference row of their own.
    let directory = format!("{}/../../testdata/sacm", env!("CARGO_MANIFEST_DIR"));
    let mut read = 0;
    let mut entries: Vec<_> = std::fs::read_dir(&directory)
        .unwrap_or_else(|error| panic!("setup: {directory}: {error}"))
        .filter_map(Result::ok)
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .filter(|name| name.ends_with(".sacm.xmi"))
        .collect();
    entries.sort();
    let mut engine = engine();
    for name in entries {
        let bytes = testdata(&format!("sacm/{name}"));
        let Ok(output) = xmi::read(&bytes, &ReadOptions::default()) else {
            continue;
        };
        read += 1;
        let view = view(output.document(), "en");
        let diagram = engine.layout(&view);
        let rows = af_layout::outline(&view);
        let mut counts: HashMap<(String, String, String), usize> = HashMap::new();
        for row in &rows {
            if let Some(edge) = row.edge {
                let edge = &view.edges[edge];
                *counts
                    .entry((
                        edge.relationship.clone(),
                        edge.from.clone(),
                        edge.to.clone(),
                    ))
                    .or_default() += 1;
            }
        }
        for edge in &diagram.edges {
            let key = (
                edge.relationship.clone(),
                edge.from.clone(),
                edge.to.clone(),
            );
            assert_eq!(
                counts.get(&key).copied().unwrap_or(0),
                1,
                "{name}: the line {key:?}"
            );
        }
        // Every node still has one row of its own.
        for (index, node) in view.nodes.iter().enumerate() {
            let own = rows
                .iter()
                .filter(|row| row.node == index && !row.reference)
                .count();
            assert_eq!(own, 1, "{name}: {}", node.id);
        }
        // Every row has its own key, as the canvas and the Navigator make it.
        let keys = row_keys(&view, &rows);
        let unique: HashSet<&String> = keys.iter().collect();
        assert_eq!(
            unique.len(),
            keys.len(),
            "{name}: two rows share a key: {keys:?}"
        );
    }
    assert!(read > 20, "only {read} samples read");
}

/// Each row's key, as the canvas (`rows.ts`) and the Navigator (`outline.ts`)
/// make it (#1291): a node's own row by its id, a reference row by its
/// parent's id, its line's relationship and its node's id.
fn row_keys(view: &af_gsn::view::View, rows: &[af_layout::OutlineRow]) -> Vec<String> {
    let mut path: Vec<usize> = Vec::new();
    rows.iter()
        .map(|row| {
            path.truncate(row.level - 1);
            let key = if row.reference {
                let parent = path.last().map_or("", |&node| view.nodes[node].id.as_str());
                let relationship = row
                    .edge
                    .map_or("", |edge| view.edges[edge].relationship.as_str());
                format!(" {parent} {relationship} {}", view.nodes[row.node].id)
            } else {
                view.nodes[row.node].id.clone()
            };
            path.push(row.node);
            key
        })
        .collect()
}

#[test]
fn a_challenger_of_a_node_and_of_the_line_into_it_has_two_rows_under_it_each_its_own_key() {
    // X is placed beside M, which it challenges first; it also challenges N
    // and the line into N, so it is listed twice under N, once by each line.
    let text = r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="p"><name content="P"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="top"><name content="top"/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="m"><name content="m"/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="n"><name content="n"/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="x"><name content="x"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="i1" source="m" target="top"><name content="i1"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="i2" source="n" target="top"><name content="i2"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="k1" source="x" target="m" isCounter="true"><name content="k1"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="k2" source="x" target="n" isCounter="true"><name content="k2"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="k3" source="x" target="i2" isCounter="true"><name content="k3"/></argumentElement>
  </argumentPackage>
</sacm:AssuranceCasePackage>"#;
    let document = xmi::read(
        text.as_bytes(),
        &ReadOptions::default().with_mode(Mode::Strict),
    )
    .unwrap_or_else(|error| panic!("{error:?}"));
    let view = view(document.document(), "en");
    let rows = af_layout::outline(&view);
    let keys = row_keys(&view, &rows);
    let under_n: Vec<&String> = keys
        .iter()
        .filter(|key| key.starts_with(" n ") && key.ends_with(" x"))
        .collect();
    assert_eq!(under_n.len(), 2, "{keys:?}");
    let unique: HashSet<&String> = keys.iter().collect();
    assert_eq!(unique.len(), keys.len(), "{keys:?}");
}

/// #1291: `repeated` marks a reference row under its own node, or under a
/// parent that lists its node already, and no other row.
#[test]
fn repeated_marks_a_node_under_itself_and_again_under_the_same_parent() {
    // top; m under top, again under top; n under top, again under itself;
    // s under m, again under n (a second parent: kept).
    let rows = [
        ("top", 1, false),
        ("m", 2, false),
        ("s", 3, false),
        ("m", 2, true),
        ("n", 2, false),
        ("n", 3, true),
        ("s", 3, true),
    ];
    assert_eq!(
        af_layout::repeated(rows),
        vec![false, false, false, true, false, true, false]
    );
}
