//! Shared leaves drawn once under each parent (#996): a Solution, Context,
//! Assumption or Justification with nothing under it that several nodes use
//! is drawn under each of them, with the same SACM id; a shared Goal or
//! Strategy is drawn once; [`SharedLeaves::Once`] draws every shared leaf
//! once, as before.

use std::path::PathBuf;

use af_gsn::view::{EdgeKind, NodeKind, View, view};
use af_layout::{Diagram, DiagramEdge, DiagramNode, Engine, Fonts, SharedLeaves, Style, check};
use sacm::xmi::{self, Mode, ReadOptions};

fn testdata(path: &str) -> Vec<u8> {
    let full = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../testdata")
        .join(path);
    match std::fs::read(&full) {
        Ok(bytes) => bytes,
        Err(error) => panic!("setup: {}: {error}", full.display()),
    }
}

fn engine(shared: SharedLeaves) -> Engine {
    let fonts = match Fonts::new(
        testdata("fonts/IBMPlexSans-Regular.ttf"),
        testdata("fonts/IBMPlexSans-SemiBold.ttf"),
        testdata("fonts/AFTestSansJP-Regular.ttf"),
        testdata("fonts/AFTestSansJP-SemiBold.ttf"),
        testdata("fonts/IBMPlexMono-Regular.ttf"),
    ) {
        Ok(fonts) => fonts,
        Err(error) => panic!("setup: {error:?}"),
    };
    let mut engine = Engine::new(fonts, Style::default());
    engine.set_shared_leaves(shared);
    engine
}

fn read(bytes: &[u8]) -> View {
    match xmi::read(bytes, &ReadOptions::default().with_mode(Mode::Strict)) {
        Ok(output) => view(output.document(), "en"),
        Err(error) => panic!("setup: {error:?}"),
    }
}

fn shared_leaves() -> View {
    read(&testdata("sacm/shared-leaves.sacm.xmi"))
}

fn small_case(body: &str) -> View {
    let text = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="C"/>
  <argumentPackage xmi:id="p"><name content="P"/>{body}</argumentPackage>
</sacm:AssuranceCasePackage>"#
    );
    read(text.as_bytes())
}

fn el(kind: &str, id: &str, attributes: &str) -> String {
    format!(
        r#"<argumentElement xmi:type="sacm:{kind}" xmi:id="{id}"{attributes}><name content="{id}"/></argumentElement>"#
    )
}

/// Every node drawn for `id`, in the diagram's order.
fn drawn<'a>(diagram: &'a Diagram, id: &str) -> Vec<&'a DiagramNode> {
    diagram.nodes.iter().filter(|node| node.id == id).collect()
}

/// The parents each node drawn for `id` is under: `None` for one drawn once.
fn under(diagram: &Diagram, id: &str) -> Vec<Option<String>> {
    drawn(diagram, id)
        .into_iter()
        .map(|node| node.copy_under.clone())
        .collect()
}

/// The line of `relationship` from `from`.
fn line<'a>(diagram: &'a Diagram, relationship: &str, from: &str) -> &'a DiagramEdge {
    match diagram
        .edges
        .iter()
        .find(|edge| edge.relationship == relationship && edge.from == from)
    {
        Some(edge) => edge,
        None => panic!("no line of {relationship} from {from}"),
    }
}

/// The node the line points at as drawn.
fn end<'a>(diagram: &'a Diagram, edge: &DiagramEdge) -> &'a DiagramNode {
    let ends: Vec<&DiagramNode> = diagram
        .nodes
        .iter()
        .filter(|node| node.id == edge.to && node.is_end_of(edge))
        .collect();
    assert_eq!(ends.len(), 1, "{} from {}", edge.relationship, edge.from);
    ends[0]
}

fn some(ids: &[&str]) -> Vec<Option<String>> {
    ids.iter().map(|id| Some((*id).to_owned())).collect()
}

#[test]
fn a_shared_solution_is_drawn_under_each_goal_that_uses_it() {
    let diagram = engine(SharedLeaves::Copied).layout(&shared_leaves());
    // Sn1 supports five Goals: five copies, one under each, in the order of
    // the lines into it; Sn2 supports two.
    assert_eq!(
        under(&diagram, "Sn1"),
        some(&["G2", "G3", "G4", "G5", "G6"])
    );
    assert_eq!(under(&diagram, "Sn2"), some(&["G2", "G4"]));
    // Each copy is the element: the same kind, shape and text.
    let copies = drawn(&diagram, "Sn1");
    for copy in &copies[1..] {
        assert_eq!(copy.kind, NodeKind::Solution);
        assert_eq!(copy.text.len(), copies[0].text.len());
        for (a, b) in copy.text.iter().zip(&copies[0].text) {
            assert_eq!(a.text, b.text);
        }
        assert_eq!(copy.shape.rect.width, copies[0].shape.rect.width);
    }
    // Each line into Sn1 ends at the copy under the Goal it is from, which
    // it placed: below the Goal, never routed across the diagram.
    for (relationship, goal) in [
        ("e1", "G2"),
        ("e2", "G3"),
        ("e3", "G4"),
        ("e4", "G5"),
        ("e5", "G6"),
    ] {
        let edge = line(&diagram, relationship, goal);
        assert_eq!(edge.to, "Sn1");
        let copy = end(&diagram, edge);
        assert_eq!(copy.copy_under.as_deref(), Some(goal));
        assert_eq!(edge.placement, af_layout::Placement::Below, "{goal}");
        let parent = drawn(&diagram, goal)[0];
        assert!(copy.bounds.y >= parent.bounds.bottom());
    }
    // Every line is drawn once, as in the view.
    assert_eq!(diagram.edges.len(), shared_leaves().edges.len());
}

#[test]
fn a_shared_context_and_assumption_are_drawn_beside_each_goal() {
    let diagram = engine(SharedLeaves::Copied).layout(&shared_leaves());
    assert_eq!(under(&diagram, "C1"), some(&["G2", "G3"]));
    assert_eq!(under(&diagram, "A1"), some(&["G4", "G5"]));
    for (relationship, goal) in [("x1", "G2"), ("x2", "G3"), ("x3", "G4"), ("x4", "G5")] {
        let edge = line(&diagram, relationship, goal);
        assert_eq!(edge.kind, EdgeKind::InContextOf);
        assert_eq!(edge.placement, af_layout::Placement::Beside, "{goal}");
        assert_eq!(end(&diagram, edge).copy_under.as_deref(), Some(goal));
    }
}

#[test]
fn a_shared_goal_with_a_subtree_is_drawn_once_with_its_lines() {
    let diagram = engine(SharedLeaves::Copied).layout(&shared_leaves());
    // G7 is under G5 and G6, with Sn3 under it: drawn once, and the line
    // from its second parent routed to it as before.
    assert_eq!(under(&diagram, "G7"), vec![None]);
    assert_eq!(under(&diagram, "Sn3"), vec![None]);
    let placed: Vec<af_layout::Placement> = [("i2", "G5"), ("i3", "G6")]
        .iter()
        .map(|(relationship, goal)| line(&diagram, relationship, goal).placement)
        .collect();
    assert!(placed.contains(&af_layout::Placement::Below));
    assert!(placed.contains(&af_layout::Placement::None));
    // A node used once, and the Strategy, are drawn once.
    for id in ["G1", "S1", "Sn4"] {
        assert_eq!(under(&diagram, id), vec![None], "{id}");
    }
}

#[test]
fn drawn_once_a_shared_leaf_is_one_node_with_a_line_from_each_parent() {
    let view = shared_leaves();
    let diagram = engine(SharedLeaves::Once).layout(&view);
    let ids: Vec<&str> = diagram.nodes.iter().map(|node| node.id.as_str()).collect();
    let expected: Vec<&str> = view.nodes.iter().map(|node| node.id.as_str()).collect();
    assert_eq!(ids, expected);
    assert!(diagram.nodes.iter().all(|node| node.copy_under.is_none()));
    assert_eq!(diagram.edges.len(), view.edges.len());
    // Four of the five lines into Sn1 placed nothing: routed to it.
    let routed = ["e1", "e2", "e3", "e4", "e5"]
        .iter()
        .zip(["G2", "G3", "G4", "G5", "G6"])
        .filter(|(relationship, goal)| {
            line(&diagram, relationship, goal).placement == af_layout::Placement::None
        })
        .count();
    assert_eq!(routed, 4);
}

#[test]
fn the_copies_and_their_keys_are_the_same_at_each_layout() {
    let view = shared_leaves();
    let first = engine(SharedLeaves::Copied).layout(&view);
    let mut warm = engine(SharedLeaves::Copied);
    warm.layout(&view);
    assert_eq!(first, warm.layout(&view));
    // Each node drawn is keyed by its id and the parent it is under: no
    // two the same.
    let mut keys: Vec<(&str, Option<&str>)> = first
        .nodes
        .iter()
        .map(|node| (node.id.as_str(), node.copy_under.as_deref()))
        .collect();
    let all = keys.len();
    keys.sort_unstable();
    keys.dedup();
    assert_eq!(keys.len(), all);
    // Switched to once and back, the engine draws as it did.
    assert!(warm.set_shared_leaves(SharedLeaves::Once));
    assert!(!warm.set_shared_leaves(SharedLeaves::Once));
    assert_ne!(warm.layout(&view), first);
    assert!(warm.set_shared_leaves(SharedLeaves::Copied));
    assert_eq!(warm.layout(&view), first);
    assert_eq!(Engine::shared_leaves(&warm), SharedLeaves::Copied);
}

#[test]
fn a_challenged_or_challenging_leaf_is_drawn_once() {
    // `s` supports g2 and g3 and is challenged by `ce`: drawn once, its
    // challenger beside it, as before. `u` supports both and is copied.
    let view = small_case(
        &[
            el("Claim", "g1", ""),
            el("Claim", "g2", ""),
            el("Claim", "g3", ""),
            el("ArtifactReference", "s", ""),
            el("ArtifactReference", "u", ""),
            el("ArtifactReference", "ce", ""),
            el("AssertedInference", "i", r#" source="g2 g3" target="g1""#),
            el("AssertedEvidence", "e1", r#" source="s" target="g2""#),
            el("AssertedEvidence", "e2", r#" source="s" target="g3""#),
            el("AssertedEvidence", "e3", r#" source="u" target="g2""#),
            el("AssertedEvidence", "e4", r#" source="u" target="g3""#),
            el(
                "AssertedEvidence",
                "c",
                r#" source="ce" target="s" isCounter="true""#,
            ),
        ]
        .concat(),
    );
    assert!(
        view.edges
            .iter()
            .any(|edge| edge.kind == EdgeKind::Challenge && edge.to == "s"),
        "setup: ce challenges s"
    );
    let diagram = engine(SharedLeaves::Copied).layout(&view);
    assert_eq!(under(&diagram, "s"), vec![None]);
    assert_eq!(under(&diagram, "u"), some(&["g2", "g3"]));
}

#[test]
fn the_copies_are_laid_out_cleanly() {
    let view = shared_leaves();
    for shared in [SharedLeaves::Copied, SharedLeaves::Once] {
        let diagram = engine(shared).layout(&view);
        let report = check(&diagram);
        assert!(report.node_overlaps.is_empty(), "{shared:?}: {report:?}");
        assert!(
            report.edge_node_intersections.is_empty(),
            "{shared:?}: {report:?}"
        );
    }
    // With copies no line is routed across the diagram but the shared
    // Goal's second one.
    let diagram = engine(SharedLeaves::Copied).layout(&view);
    assert_eq!(check(&diagram).unplaced_edges, 1);
}

#[test]
fn a_line_into_a_copy_is_checked_against_the_other_copies() {
    // The check skips only the ends a line has as drawn: a line into one
    // copy that crossed another would be counted.
    let diagram = engine(SharedLeaves::Copied).layout(&shared_leaves());
    let edge = line(&diagram, "e1", "G2");
    let other = drawn(&diagram, "Sn1")
        .into_iter()
        .find(|node| node.copy_under.as_deref() == Some("G3"))
        .expect("a copy under G3");
    assert!(!other.is_end_of(edge));
    assert!(end(&diagram, edge).is_end_of(edge));
}

#[test]
fn a_shared_goal_with_nothing_under_it_is_drawn_once() {
    // `g4` supports g2 and g3 and has nothing under it: a Goal is never
    // copied, with a subtree or not (SL3); the Solution beside it is.
    let view = small_case(
        &[
            el("Claim", "g1", ""),
            el("Claim", "g2", ""),
            el("Claim", "g3", ""),
            el("Claim", "g4", ""),
            el("ArtifactReference", "s", ""),
            el("AssertedInference", "i", r#" source="g2 g3" target="g1""#),
            el("AssertedInference", "j", r#" source="g4" target="g2""#),
            el("AssertedInference", "k", r#" source="g4" target="g3""#),
            el("AssertedEvidence", "e1", r#" source="s" target="g2""#),
            el("AssertedEvidence", "e2", r#" source="s" target="g3""#),
        ]
        .concat(),
    );
    let diagram = engine(SharedLeaves::Copied).layout(&view);
    assert_eq!(under(&diagram, "g4"), vec![None]);
    assert_eq!(under(&diagram, "s"), some(&["g2", "g3"]));
}

#[test]
fn an_off_diagram_mark_over_another_copy_is_reported() {
    // A split's off-diagram mark is drawn on each copy: a copy over another
    // copy's mark is an overlap, though both are the same element.
    let marks = [af_layout::OffDiagram {
        node: "Sn1".to_owned(),
        up: false,
        label: "Diagram 2".to_owned(),
    }];
    let valid = engine(SharedLeaves::Copied).layout_split(&shared_leaves(), &marks);
    assert!(check(&valid).is_valid(), "{:?}", check(&valid));
    let at = |diagram: &Diagram, under: &str| {
        diagram
            .nodes
            .iter()
            .position(|node| node.id == "Sn1" && node.copy_under.as_deref() == Some(under))
            .expect("a copy of Sn1")
    };
    let triangle = valid.nodes[at(&valid, "G2")]
        .decorators
        .iter()
        .find_map(|decorator| match decorator {
            af_layout::Decorator::OffDiagram { triangle, .. } => Some(*triangle),
            _ => None,
        })
        .expect("an off-diagram mark on the copy under G2");
    let mut covered = valid.clone();
    let moved = at(&covered, "G3");
    covered.nodes[moved].bounds = af_layout::Rect {
        x: triangle[1].x,
        y: triangle[1].y,
        width: triangle[2].x - triangle[1].x,
        height: triangle[0].y - triangle[1].y,
    };
    let report = check(&covered);
    assert!(
        report
            .off_diagram_overlaps
            .iter()
            .any(|overlap| overlap.node == "Sn1" && overlap.other == "Sn1"),
        "{report:?}"
    );
}
