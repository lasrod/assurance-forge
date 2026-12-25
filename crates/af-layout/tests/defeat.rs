//! GSN's defeated decorator in the one geometry (the challenges plan's G5):
//! the cross over a defeated node (DF3, DF7) and on a defeated
//! relationship's first edge, clear of an ACP's square and a ball (DF4),
//! drawn by the SVG export from the same model, and measured by
//! `af_layout::check`.

use af_gsn::view::{View, view};
use af_layout::{
    Cross, Decorator, Diagram, DiagramEdge, DiagramNode, Engine, Fonts, Point, Style, check,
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

fn defeat_view() -> View {
    let bytes = testdata("sacm/defeat.sacm.xmi");
    match xmi::read(&bytes, &ReadOptions::default().with_mode(Mode::Strict)) {
        Ok(output) => view(output.document(), "en"),
        Err(error) => panic!("setup: {error:?}"),
    }
}

fn node<'a>(diagram: &'a Diagram, id: &str) -> &'a DiagramNode {
    diagram
        .nodes
        .iter()
        .find(|node| node.id == id)
        .unwrap_or_else(|| panic!("no node {id}"))
}

fn crosses(node: &DiagramNode) -> Vec<Cross> {
    node.decorators
        .iter()
        .filter_map(|decorator| match decorator {
            Decorator::Defeated { cross } => Some(*cross),
            _ => None,
        })
        .collect()
}

fn edges<'a>(diagram: &'a Diagram, relationship: &str) -> Vec<&'a DiagramEdge> {
    diagram
        .edges
        .iter()
        .filter(|edge| edge.relationship == relationship)
        .collect()
}

fn distance_to_line(point: Point, line: &[Point]) -> f32 {
    line.windows(2)
        .map(|pair| {
            let (a, b) = (pair[0], pair[1]);
            let (dx, dy) = (b.x - a.x, b.y - a.y);
            let length = dx * dx + dy * dy;
            let t = if length > 0.0 {
                (((point.x - a.x) * dx + (point.y - a.y) * dy) / length).clamp(0.0, 1.0)
            } else {
                0.0
            };
            (point.x - a.x - t * dx).hypot(point.y - a.y - t * dy)
        })
        .fold(f32::INFINITY, f32::min)
}

#[test]
fn the_defeat_fixture_lays_out_with_a_valid_geometry() {
    let diagram = engine().layout(&defeat_view());
    let report = check(&diagram);
    assert!(report.is_valid(), "{report:#?}");
    assert!(report.crosses_misplaced.is_empty());
}

#[test]
fn df3_a_defeated_node_has_one_cross_from_corner_to_corner_of_its_shape() {
    let diagram = engine().layout(&defeat_view());
    for id in ["A1", "J1", "G2", "G3", "G4", "G5", "AG2", "AG3", "AA1"] {
        let drawn = node(&diagram, id);
        let [cross] = crosses(drawn)[..] else {
            panic!("{id}: {:?}", drawn.decorators);
        };
        // Each stroke reaches the outline and goes nowhere beyond it.
        let centre = drawn.shape.rect.centre();
        for [a, b] in cross.strokes {
            let distance = |p: Point| drawn.shape.outline_distance(p);
            assert!(distance(a).min(distance(b)) <= 0.5, "{id}: {a:?} {b:?}");
            for end in [a, b] {
                let on = drawn
                    .shape
                    .outline_point(end.x - centre.x, end.y - centre.y);
                let reach = |p: Point| (p.x - centre.x).hypot(p.y - centre.y);
                assert!(reach(end) <= reach(on) + 0.5, "{id}: {end:?}");
            }
        }
        // The two strokes cross at the shape's centre and span it.
        let centre = drawn.shape.rect.centre();
        assert!((cross.centre().x - centre.x).abs() < 0.5, "{id}");
        assert!((cross.centre().y - centre.y).abs() < 0.5, "{id}");
        let spans = cross.bounds();
        assert!(spans.width > drawn.shape.rect.width * 0.6, "{id}");
        assert!(spans.height > drawn.shape.rect.height * 0.6, "{id}");
        // Drawn inside the node's bounds.
        assert!(spans.x >= drawn.bounds.x - 0.01 && spans.right() <= drawn.bounds.right() + 0.01);
    }
    // On a rectangle, from corner to corner.
    let goal = node(&diagram, "G2");
    let [cross] = crosses(goal)[..] else {
        panic!("G2");
    };
    let r = goal.shape.rect;
    let [[a, b], [c, d]] = cross.strokes;
    let near = |p: Point, x: f32, y: f32| (p.x - x).abs() < 0.01 && (p.y - y).abs() < 0.01;
    assert!(near(a, r.x, r.y) && near(b, r.right(), r.bottom()));
    assert!(near(c, r.right(), r.y) && near(d, r.x, r.bottom()));
    // DF8: the undeveloped mark stays with the cross.
    assert!(
        node(&diagram, "G3")
            .decorators
            .iter()
            .any(|decorator| matches!(decorator, Decorator::Undeveloped { .. }))
    );
    assert!(
        node(&diagram, "AG3")
            .decorators
            .iter()
            .any(|decorator| matches!(decorator, Decorator::Undeveloped { .. }))
    );
    // What is not defeated has none.
    for id in ["G1", "C1", "S1", "G6", "Sn1", "CG1", "V1"] {
        assert!(crosses(node(&diagram, id)).is_empty(), "{id}");
    }
}

#[test]
fn df4_a_defeated_line_has_one_cross_on_its_first_edge_clear_of_its_marks() {
    let diagram = engine().layout(&defeat_view());
    for relationship in ["X1", "I2", "E1", "CH4"] {
        let drawn = edges(&diagram, relationship);
        let [first, rest @ ..] = drawn.as_slice() else {
            panic!("{relationship}");
        };
        let cross = first.cross.unwrap_or_else(|| panic!("{relationship}"));
        assert!(rest.iter().all(|edge| edge.cross.is_none()));
        // On the line, each stroke at 45° to it.
        let centre = cross.centre();
        assert!(
            distance_to_line(centre, &first.points) < 0.5,
            "{relationship}"
        );
        for [a, b] in cross.strokes {
            let length = (b.x - a.x).hypot(b.y - a.y);
            assert!((length - 10.0 * std::f32::consts::SQRT_2).abs() < 0.01);
        }
        // Clear of its ACP's square and label, and of its ball.
        let area = cross.bounds();
        for acp in &first.acps {
            assert!(!area.overlaps(&acp.square), "{relationship}");
            let label = af_layout::Rect {
                x: acp.label.x,
                y: acp.label.baseline - acp.label.size,
                width: acp.label.width,
                height: acp.label.size * 1.25,
            };
            assert!(!area.overlaps(&label), "{relationship}");
        }
        if let Some(ball) = &first.multiplicity {
            let (dx, dy) = (ball.centre.x - centre.x, ball.centre.y - centre.y);
            assert!(dx.hypot(dy) > ball.radius + 5.0, "{relationship}");
        }
        assert!(first.bounds.x <= area.x && first.bounds.right() >= area.right());
    }
    // The line with an ACP and the one with a ball carry them.
    assert_eq!(edges(&diagram, "I2")[0].acps.len(), 1);
    assert!(edges(&diagram, "E1")[0].multiplicity.is_some());
    // No other line has a cross.
    for edge in &diagram.edges {
        if !["X1", "I2", "E1", "CH4"].contains(&edge.relationship.as_str()) {
            assert!(edge.cross.is_none(), "{}", edge.relationship);
        }
    }
}

#[test]
fn df4_the_cross_of_an_inference_through_a_strategy_is_on_the_line_into_it() {
    let text = r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="p"><name content="P"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="top"><name content="top"/></argumentElement>
    <argumentElement xmi:type="sacm:ArgumentReasoning" xmi:id="s"><name content="s"/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="a"><name content="a"/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="b"><name content="b"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="i" source="a b" target="top" reasoning="s" assertionDeclaration="defeated"><name content="i"/></argumentElement>
  </argumentPackage>
</sacm:AssuranceCasePackage>"#;
    let document = xmi::read(
        text.as_bytes(),
        &ReadOptions::default().with_mode(Mode::Strict),
    )
    .unwrap_or_else(|error| panic!("{error:?}"));
    let diagram = engine().layout(&view(document.document(), "en"));
    let drawn = edges(&diagram, "i");
    assert_eq!(drawn.len(), 3);
    assert_eq!((drawn[0].from.as_str(), drawn[0].to.as_str()), ("top", "s"));
    assert!(drawn[0].cross.is_some());
    assert!(drawn[1..].iter().all(|edge| edge.cross.is_none()));
    assert!(check(&diagram).is_valid());
}

#[test]
fn the_svg_export_draws_every_cross_over_the_node_s_text() {
    let diagram = engine().layout(&defeat_view());
    let words = af_layout::svg::Words {
        title: "Defeat",
        description: "The defeat fixture",
        language: "en",
        texts: None,
    };
    let mut svg = String::new();
    af_layout::svg::drawing(&diagram, &words, |_| None).write(&mut svg);
    let crossed = diagram
        .nodes
        .iter()
        .map(|node| crosses(node).len())
        .sum::<usize>()
        + diagram
            .edges
            .iter()
            .filter(|edge| edge.cross.is_some())
            .count();
    assert_eq!(crossed, 13);
    assert_eq!(svg.matches(r#"class="af-cross""#).count(), crossed);
    // A node's cross comes after its text, so it is drawn over it.
    let g2 = svg.find(r#"id="af-G2""#).expect("G2 drawn");
    let rest = &svg[g2..];
    let end = rest.find("</g>").expect("G2's group");
    let group = &rest[..end];
    let cross = group.find("af-cross").expect("G2's cross");
    let text = group.rfind("<text").expect("G2's text");
    assert!(cross > text);
}

#[test]
fn the_geometry_check_finds_a_cross_out_of_place() {
    let valid = engine().layout(&defeat_view());
    let found = |diagram: &Diagram| {
        check(diagram)
            .crosses_misplaced
            .iter()
            .map(|found| found.element.clone())
            .collect::<Vec<_>>()
    };
    assert!(found(&valid).is_empty());
    // A node's cross moved off its outline.
    let mut moved = valid.clone();
    let index = moved
        .nodes
        .iter()
        .position(|node| node.id == "G2")
        .expect("G2");
    for decorator in &mut moved.nodes[index].decorators {
        if let Decorator::Defeated { cross } = decorator {
            cross.strokes[0][0].x += 6.0;
        }
    }
    assert_eq!(found(&moved), ["G2"]);
    assert!(!check(&moved).is_valid());
    // A second cross on a node.
    let mut twice = valid.clone();
    let index = twice
        .nodes
        .iter()
        .position(|node| node.id == "A1")
        .expect("A1");
    let cross = crosses(&twice.nodes[index])[0];
    twice.nodes[index]
        .decorators
        .push(Decorator::Defeated { cross });
    assert_eq!(found(&twice), ["A1"]);
    // A line's cross moved off its line.
    let mut off = valid.clone();
    let index = off
        .edges
        .iter()
        .position(|edge| edge.relationship == "X1")
        .expect("X1");
    if let Some(cross) = &mut off.edges[index].cross {
        for stroke in &mut cross.strokes {
            for end in stroke {
                end.y += 30.0;
            }
        }
    }
    assert_eq!(found(&off), ["X1"]);
    // A line's cross over its ACP's square.
    let mut over = valid.clone();
    let index = over
        .edges
        .iter()
        .position(|edge| edge.relationship == "I2")
        .expect("I2");
    let square = over.edges[index].acps[0].square.centre();
    if let Some(cross) = &mut over.edges[index].cross {
        let centre = cross.centre();
        let (dx, dy) = (square.x - centre.x, square.y - centre.y);
        for stroke in &mut cross.strokes {
            for end in stroke {
                end.x += dx;
                end.y += dy;
            }
        }
    }
    assert_eq!(found(&over), ["I2"]);
    // A cross on a line that is not its relationship's first.
    let mut second = valid.clone();
    let lines: Vec<usize> = second
        .edges
        .iter()
        .enumerate()
        .filter(|(_, edge)| edge.relationship == "I1")
        .map(|(index, _)| index)
        .collect();
    let carried = valid
        .edges
        .iter()
        .find(|edge| edge.relationship == "X1")
        .and_then(|edge| edge.cross)
        .expect("X1's cross");
    second.edges[lines[1]].cross = Some(carried);
    assert!(found(&second).contains(&"I1".to_owned()));
}
