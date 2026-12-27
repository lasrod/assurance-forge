//! The split (X2 of `docs/roadmap/diagram-export.md`, and its "how it is
//! tested"): on the gallery's fixtures and the samples, with cuts chosen
//! by the test, every element drawn whole in exactly one fragment, every
//! line drawn once, each cut repeated at the top of its fragment, each
//! decorator naming a fragment that exists, laid out where §1:2.2.20 puts
//! it and kept clear of the rest by `af_layout::check`; and what a
//! fragment holds when the argument is not a tree (DX10).

use std::collections::{BTreeMap, BTreeSet};

use af_export::split::{Fragment, NotACut, can_cut, cuttable_ids, split};
use af_gsn::view::View;
use af_layout::svg::{Theme, Words};
use af_layout::{Decorator, Diagram, Engine, Fonts, OffDiagram, Style, TextRole, check};
use sacm::xmi::{self, Mode, ReadOptions};

const FIXTURES: [(&str, &str); 12] = [
    ("sacm_example_core_argument.sacm.xmi", "en"),
    ("assurance-forge-example.sacm.xmi", "en"),
    ("gallery-shared-support.sacm.xmi", "en"),
    ("gallery-attachments.sacm.xmi", "en"),
    ("gallery-long-text.sacm.xmi", "en"),
    ("gallery-japanese.sacm.xmi", "ja"),
    ("gallery-roots-and-cycle.sacm.xmi", "en"),
    ("challenges.sacm.xmi", "en"),
    ("acps.sacm.xmi", "en"),
    ("pattern.sacm.xmi", "en"),
    ("modular.sacm.xmi", "en"),
    ("sample.sacm.xmi", "en"),
];

fn testdata(path: &str) -> Vec<u8> {
    let path = format!("{}/../../testdata/{path}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"))
}

fn engine() -> Engine {
    let face = |name: &str| testdata(&format!("fonts/{name}"));
    match Fonts::new(
        face("IBMPlexSans-Regular.ttf"),
        face("IBMPlexSans-SemiBold.ttf"),
        face("AFTestSansJP-Regular.ttf"),
        face("AFTestSansJP-SemiBold.ttf"),
        face("IBMPlexMono-Regular.ttf"),
    ) {
        Ok(fonts) => Engine::new(fonts, Style::default()),
        Err(error) => panic!("setup: {error:?}"),
    }
}

fn view_of(file: &str, language: &str) -> View {
    let document = xmi::read(
        &testdata(&format!("sacm/{file}")),
        &ReadOptions::default().with_mode(Mode::Strict),
    )
    .unwrap_or_else(|error| panic!("setup: {file}: {}", error.code().as_str()));
    af_gsn::view::view(document.document(), language)
}

/// The nodes the diagram may be cut at, in the view's order.
fn candidates(view: &View) -> Vec<String> {
    view.nodes
        .iter()
        .filter(|node| can_cut(view, &node.id))
        .map(|node| node.id.clone())
        .collect()
}

fn name(fragment: usize) -> String {
    format!("Diagram {}", fragment + 1)
}

/// The decorators a fragment asks of the layout, each naming its
/// fragments as the core names them.
fn marks(fragment: &Fragment) -> Vec<OffDiagram> {
    fragment
        .marks
        .iter()
        .map(|mark| OffDiagram {
            node: mark.node.clone(),
            up: mark.up,
            label: mark
                .fragments
                .iter()
                .map(|&other| name(other))
                .collect::<Vec<_>>()
                .join(", "),
        })
        .collect()
}

/// The off-diagram decorators of `diagram`: node, up, label.
fn drawn_marks(diagram: &Diagram) -> BTreeSet<(String, bool, String)> {
    diagram
        .nodes
        .iter()
        .flat_map(|node| {
            node.decorators
                .iter()
                .filter_map(|decorator| match decorator {
                    Decorator::OffDiagram { up, label, .. } => {
                        Some((node.id.clone(), *up, label.text.clone()))
                    }
                    _ => None,
                })
        })
        .collect()
}

/// What every split must hold, `view` cut at `cuts`; each fragment laid
/// out and checked. Gives the fragments and their diagrams.
fn holds(file: &str, view: &View, cuts: &[&str]) -> Vec<(Fragment, Diagram)> {
    let fragments = split(view, cuts).unwrap_or_else(|NotACut(node)| panic!("{file}: {node}"));
    assert_eq!(fragments.len(), cuts.len() + 1, "{file}");
    assert_eq!(fragments[0].cut, None, "{file}");

    // Each node drawn whole in exactly one fragment; copies only of nodes
    // drawn whole elsewhere.
    let mut whole: BTreeMap<&str, usize> = BTreeMap::new();
    for (n, fragment) in fragments.iter().enumerate() {
        for node in &fragment.view.nodes {
            if fragment.copies.contains(&node.id) {
                continue;
            }
            if let Some(before) = whole.insert(node.id.as_str(), n) {
                panic!("{file} {cuts:?}: {} whole in {before} and {n}", node.id);
            }
        }
    }
    for node in &view.nodes {
        assert!(
            whole.contains_key(node.id.as_str()),
            "{file} {cuts:?}: {} in none",
            node.id
        );
    }
    for (n, fragment) in fragments.iter().enumerate() {
        for copy in &fragment.copies {
            assert_ne!(whole[copy.as_str()], n, "{file}: {copy} a copy at home");
        }
    }

    // Each line from its source's home; a challenge of a relationship where
    // that relationship is drawn, its challenger copied there if need be.
    for (n, fragment) in fragments.iter().enumerate() {
        for edge in &fragment.view.edges {
            if edge.to_relationship {
                assert!(
                    fragment
                        .view
                        .edges
                        .iter()
                        .any(|line| line.relationship == edge.to),
                    "{file} {cuts:?}: {edge:?} without its relationship"
                );
            } else {
                assert_eq!(whole[edge.from.as_str()], n, "{file}: {edge:?} from a copy");
            }
        }
    }

    // Each cut at the top of its fragment, pointing up at a fragment that
    // repeats it with the decorator pointing down; each decorator naming
    // fragments that exist and are not its own.
    for (n, fragment) in fragments.iter().enumerate() {
        for mark in &fragment.marks {
            assert!(!mark.fragments.is_empty(), "{file}: {mark:?}");
            for &other in &mark.fragments {
                assert!(other < fragments.len() && other != n, "{file}: {mark:?}");
            }
            if mark.up {
                assert_eq!(fragment.cut.as_deref(), Some(mark.node.as_str()), "{file}");
                for &other in &mark.fragments {
                    let there = &fragments[other];
                    assert!(there.copies.contains(&mark.node), "{file}: {mark:?}");
                    assert!(
                        there.marks.iter().any(|down| !down.up
                            && down.node == mark.node
                            && down.fragments == [n]),
                        "{file}: {mark:?}"
                    );
                }
            } else {
                assert!(fragment.copies.contains(&mark.node), "{file}: {mark:?}");
                assert_eq!(mark.fragments, [whole[mark.node.as_str()]], "{file}");
            }
        }
        if let Some(cut) = &fragment.cut {
            assert_eq!(whole[cut.as_str()], n, "{file}");
            assert!(
                fragment
                    .marks
                    .iter()
                    .any(|mark| mark.up && &mark.node == cut),
                "{file}: {cut} not marked at its top"
            );
        }
    }

    // Each fragment laid out with its decorators where §1:2.2.20 puts
    // them, clear of every other node and line.
    let mut engine = engine();
    let laid: Vec<(Fragment, Diagram)> = fragments
        .into_iter()
        .map(|fragment| {
            let marks = marks(&fragment);
            let diagram = engine.layout_split(&fragment.view, &marks);
            let report = check(&diagram);
            assert!(
                report.is_valid(),
                "{file} {cuts:?} {:?}: {report:?}",
                fragment.cut
            );
            let asked: BTreeSet<(String, bool, String)> = marks
                .iter()
                .map(|mark| (mark.node.clone(), mark.up, mark.label.clone()))
                .collect();
            assert_eq!(drawn_marks(&diagram), asked, "{file}");
            for node in &diagram.nodes {
                for decorator in &node.decorators {
                    let Decorator::OffDiagram {
                        triangle,
                        up,
                        label,
                    } = decorator
                    else {
                        continue;
                    };
                    let r = node.shape.rect;
                    let [tip, a, b] = *triangle;
                    assert_eq!(label.role, TextRole::OffDiagram);
                    assert!(a.y == b.y && (b.x - a.x) > 0.0, "{file}: {triangle:?}");
                    if *up {
                        assert!(
                            tip.y < a.y && (a.y - r.y).abs() < 0.01,
                            "{file}: {triangle:?}"
                        );
                        assert!(label.baseline < tip.y, "{file}");
                    } else {
                        assert!(tip.y > a.y, "{file}: {triangle:?}");
                        assert!(label.baseline > tip.y, "{file}");
                    }
                    assert!(
                        node.bounds.x <= label.x
                            && label.x + label.width <= node.bounds.right() + 0.01
                    );
                }
            }
            (fragment, diagram)
        })
        .collect();

    // Each line the whole diagram draws drawn once, in the fragments as
    // laid out.
    let key = |edge: &af_layout::DiagramEdge| {
        (
            edge.relationship.clone(),
            edge.from.clone(),
            edge.to.clone(),
        )
    };
    let mut lines: BTreeMap<_, usize> = BTreeMap::new();
    for (_, diagram) in &laid {
        for edge in &diagram.edges {
            *lines.entry(key(edge)).or_default() += 1;
        }
    }
    for edge in &engine.layout(view).edges {
        assert_eq!(lines.get(&key(edge)), Some(&1), "{file} {cuts:?}: {edge:?}");
    }
    laid
}

#[test]
fn every_fixture_split_at_every_node_it_may_be_cut_at_holds_together() {
    let mut cut_somewhere = 0;
    for (file, language) in FIXTURES {
        let view = view_of(file, language);
        let all = candidates(&view);
        if all.is_empty() {
            continue;
        }
        cut_somewhere += 1;
        let cuts: Vec<&str> = all.iter().map(String::as_str).collect();
        holds(file, &view, &cuts);
        for cut in &cuts {
            holds(file, &view, &[cut]);
        }
    }
    assert!(
        cut_somewhere >= 10,
        "setup: {cut_somewhere} fixtures to cut"
    );
}

/// The example cut at G2 (#754): in the second fragment, ACP2's label on
/// the line from G2 to Sn1 is clear of both of G2's lines, and the check
/// finds it where it was drawn before, above its square and centred on it,
/// across both.
#[test]
fn the_label_of_an_assurance_claim_point_where_a_fragments_lines_part_crosses_neither() {
    let view = view_of("assurance-forge-example.sacm.xmi", "en");
    let split = holds("assurance-forge-example.sacm.xmi", &view, &["G2"]);
    let (fragment, diagram) = &split[1];
    assert_eq!(fragment.cut.as_deref(), Some("G2"));
    let report = check(diagram);
    assert_eq!(report.acp_label_overlaps, [], "{report:?}");
    let edge = diagram
        .edges
        .iter()
        .find(|edge| edge.from == "G2" && edge.to == "Sn1")
        .unwrap_or_else(|| panic!("setup: no line from G2 to Sn1"));
    assert_eq!(edge.acps.len(), 1, "setup: ACP2 is on the line");

    let mut before = diagram.clone();
    let acp = before
        .edges
        .iter_mut()
        .find(|edge| edge.from == "G2" && edge.to == "Sn1")
        .and_then(|edge| edge.acps.first_mut())
        .unwrap_or_else(|| panic!("setup: no point"));
    acp.label.x = acp.square.centre().x - acp.label.width / 2.0;
    acp.label.baseline = acp.square.y - 4.0 - 0.25 * acp.label.size;
    let crossing: BTreeSet<String> = check(&before)
        .acp_label_overlaps
        .into_iter()
        .map(|overlap| overlap.other)
        .collect();
    assert_eq!(
        crossing,
        BTreeSet::from(["E1".to_owned(), "E2".to_owned()]),
        "{crossing:?}"
    );
}

#[test]
fn a_cut_at_a_goal_repeats_it_at_the_bottom_of_one_fragment_and_the_top_of_the_next() {
    // G1 supported through S1 by G2 and G3 (the gallery's shared support).
    let view = view_of("gallery-shared-support.sacm.xmi", "en");
    let split = holds("shared-support", &view, &["G2"]);
    let (first, top) = &split[0];
    let (second, bottom) = &split[1];
    assert_eq!(second.cut.as_deref(), Some("G2"));
    assert!(
        first.copies.contains(&"G2".to_owned()),
        "{:?}",
        first.copies
    );
    assert!(drawn_marks(top).contains(&("G2".to_owned(), false, "Diagram 2".to_owned())));
    assert!(drawn_marks(bottom).contains(&("G2".to_owned(), true, "Diagram 1".to_owned())));
    // The copy is the node, drawn the same: the same shape and text.
    let copy = top.nodes.iter().find(|node| node.id == "G2");
    let whole = bottom.nodes.iter().find(|node| node.id == "G2");
    let (Some(copy), Some(whole)) = (copy, whole) else {
        panic!("G2 not in both");
    };
    assert_eq!(copy.shape.rect.width, whole.shape.rect.width);
    assert_eq!(
        copy.text.iter().map(|line| &line.text).collect::<Vec<_>>(),
        whole.text.iter().map(|line| &line.text).collect::<Vec<_>>()
    );
    // At the right of the bottom edge, a third of it wide; at the left of
    // the top edge.
    let triangle = |node: &af_layout::DiagramNode| {
        node.decorators
            .iter()
            .find_map(|decorator| match decorator {
                Decorator::OffDiagram { triangle, .. } => Some(*triangle),
                _ => None,
            })
    };
    let (Some([down, a, b]), Some([up, c, d])) = (triangle(copy), triangle(whole)) else {
        panic!("no decorators");
    };
    let r = copy.shape.rect;
    assert!((b.x - r.right()).abs() < 0.01 && (b.x - a.x - r.width / 3.0).abs() < 0.01);
    assert!((a.y - r.bottom()).abs() < 0.01 && down.y > r.bottom());
    let r = whole.shape.rect;
    assert!((c.x - r.x).abs() < 0.01 && (d.x - c.x - r.width / 3.0).abs() < 0.01);
    assert!((c.y - r.y).abs() < 0.01 && up.y < r.y);
}

#[test]
fn a_second_parent_in_another_fragment_repeats_the_node_under_it() {
    // In the gallery's shared support, G4 is supported by both G2 and G3:
    // cut at both, it is drawn whole under its first parent, and repeated
    // with the decorator under the other.
    let view = view_of("gallery-shared-support.sacm.xmi", "en");
    let parents: Vec<&str> = view
        .edges
        .iter()
        .filter(|edge| edge.to == "G4" && edge.kind == af_gsn::view::EdgeKind::SupportedBy)
        .map(|edge| edge.from.as_str())
        .collect();
    assert_eq!(parents, ["G2", "G3"], "setup");
    let split = holds("shared-support", &view, &["G2", "G3"]);
    let homes: Vec<usize> = (0..split.len())
        .filter(|&n| {
            split[n].0.view.nodes.iter().any(|node| node.id == "G4")
                && !split[n].0.copies.contains(&"G4".to_owned())
        })
        .collect();
    let repeated: Vec<usize> = (0..split.len())
        .filter(|&n| split[n].0.copies.contains(&"G4".to_owned()))
        .collect();
    // Under G2, its first parent.
    assert_eq!(homes, [1]);
    assert_eq!(repeated.len(), 1, "{repeated:?}");
    let marks = drawn_marks(&split[repeated[0]].1);
    assert!(
        marks.contains(&("G4".to_owned(), false, name(homes[0]))),
        "{marks:?}"
    );
}

#[test]
fn the_context_of_a_cut_node_goes_with_it_and_a_challenge_with_what_it_challenges() {
    for (file, language) in FIXTURES {
        let view = view_of(file, language);
        for cut in candidates(&view) {
            let fragments = split(&view, &[&cut]).unwrap_or_else(|_| panic!("{file}: {cut}"));
            let home = |id: &str| {
                fragments
                    .iter()
                    .position(|fragment| {
                        fragment.view.nodes.iter().any(|node| node.id == id)
                            && !fragment.copies.iter().any(|copy| copy == id)
                    })
                    .unwrap_or_else(|| panic!("{file}: {id} nowhere"))
            };
            for edge in &view.edges {
                match edge.kind {
                    // A context of the cut node in the cut's fragment: whole
                    // there unless it is the context of a node of another
                    // fragment too, where it is then drawn whole.
                    af_gsn::view::EdgeKind::InContextOf if edge.from == cut => {
                        assert!(
                            fragments[1]
                                .view
                                .nodes
                                .iter()
                                .any(|node| node.id == edge.to),
                            "{file}: {edge:?}"
                        );
                        let shared = view.edges.iter().any(|other| {
                            other.to == edge.to && other.from != cut && other.kind == edge.kind
                        });
                        if !shared {
                            assert_eq!(home(&edge.to), 1, "{file}: {edge:?}");
                        }
                    }
                    // A challenge of a node beside it; of a relationship,
                    // with the node it leaves.
                    af_gsn::view::EdgeKind::Challenge if !edge.to_relationship => {
                        assert_eq!(home(&edge.from), home(&edge.to), "{file}: {edge:?}");
                    }
                    af_gsn::view::EdgeKind::Challenge => {
                        let line = view
                            .edges
                            .iter()
                            .find(|each| each.relationship == edge.to)
                            .unwrap_or_else(|| panic!("{file}: {edge:?}"));
                        if edge.from != cut {
                            assert_eq!(home(&edge.from), home(&line.from), "{file}: {edge:?}");
                        }
                    }
                    _ => {}
                }
            }
        }
    }
}

#[test]
fn only_a_goal_or_strategy_another_node_supports_is_cut_at() {
    let view = view_of("sacm_example_core_argument.sacm.xmi", "en");
    let all = candidates(&view);
    assert!(!all.is_empty(), "setup");
    for node in &view.nodes {
        let cut = can_cut(&view, &node.id);
        let supported = view
            .edges
            .iter()
            .any(|edge| edge.kind == af_gsn::view::EdgeKind::SupportedBy && edge.to == node.id);
        let kind = matches!(
            node.kind,
            af_gsn::view::NodeKind::Goal | af_gsn::view::NodeKind::Strategy
        );
        assert_eq!(cut, kind && supported, "{}", node.id);
        if !cut {
            assert_eq!(
                split(&view, &[&node.id]),
                Err(NotACut(node.id.clone())),
                "{}",
                node.id
            );
        }
    }
    assert_eq!(
        split(&view, &["no such node"]),
        Err(NotACut("no such node".to_owned()))
    );
    assert_eq!(
        split(&view, &[&all[0], &all[0]]),
        Err(NotACut(all[0].clone()))
    );
    // No cut: one fragment, the whole diagram, with no decorator.
    let whole = split(&view, &[]).unwrap_or_else(|_| panic!("no cuts"));
    assert_eq!(whole.len(), 1);
    assert_eq!(whole[0].view.nodes, view.nodes);
    assert!(whole[0].marks.is_empty() && whole[0].copies.is_empty());
}

#[test]
fn an_away_goal_is_not_cut_at() {
    let view = view_of("modular.sacm.xmi", "en");
    for node in view.nodes.iter().filter(|node| node.away.is_some()) {
        assert!(!can_cut(&view, &node.id), "{}", node.id);
    }
}

#[test]
fn the_svg_of_a_fragment_draws_the_shaded_triangle_and_names_the_other_fragment() {
    let view = view_of("gallery-shared-support.sacm.xmi", "en");
    let split = holds("shared-support", &view, &["G2"]);
    let engine = engine();
    let words = Words {
        title: "SharedSupport: Diagram 1",
        description: "d",
        language: "en",
        texts: None,
    };
    for (n, (_, diagram)) in split.iter().enumerate() {
        let picture = af_export::picture(&engine, diagram, Theme::Light, &words, "", |_| None)
            .unwrap_or_else(|refusal| panic!("{refusal:?}"));
        let unpacked = picture.unpacked();
        let svg = format!("{}{}", unpacked.before, unpacked.after);
        let document = roxmltree::Document::parse(&svg).unwrap_or_else(|error| panic!("{error}"));
        let triangles: Vec<_> = document
            .descendants()
            .filter(|element| element.attribute("class") == Some("af-off-diagram"))
            .collect();
        let on_g2: Vec<_> = triangles
            .iter()
            .filter(|triangle| {
                triangle
                    .ancestors()
                    .any(|element| element.attribute("id") == Some("af-G2"))
            })
            .collect();
        assert_eq!(on_g2.len(), 1, "{n}");
        assert_eq!(on_g2[0].tag_name().name(), "polygon");
        // The triangle and its label in the node's own group.
        let group = on_g2[0]
            .ancestors()
            .find(|element| element.attribute("id") == Some("af-G2"))
            .unwrap_or_else(|| panic!("{n}: not in G2's group"));
        let text: String = group
            .descendants()
            .filter(|element| element.has_tag_name("text"))
            .filter_map(|element| element.text())
            .collect::<Vec<_>>()
            .join("|");
        assert!(text.contains(&name(1 - n)), "{n}: {text}");
        assert!(svg.contains(".af-off-diagram{fill:"), "{n}");
        // The label's characters are in the faces the file embeds.
        let used = engine.text_use(diagram);
        let face = used.face(af_layout::FaceName::SansRegular);
        for c in name(1 - n).chars() {
            assert!(face.glyphs.contains_key(&c), "{n}: {c}");
        }
    }
}

#[test]
fn a_challenge_of_a_relationship_is_drawn_with_it_wherever_its_challenger_is() {
    // G1 supported by G2 and G3, G3 by Gc, and Gc challenging the line
    // from G1 to G2: the tree hangs Gc under G3 or beside the line, and
    // the diagram is cut at every set of the nodes it may be cut at, Gc
    // among them.
    let sample = view_of("assurance-forge-example.sacm.xmi", "en");
    let goal = sample
        .nodes
        .iter()
        .find(|node| node.kind == af_gsn::view::NodeKind::Goal)
        .expect("setup");
    let node = |id: &str| af_gsn::view::Node {
        id: id.to_owned(),
        identifier: id.to_owned(),
        away: None,
        ..goal.clone()
    };
    let edge =
        |relationship: &str, from: &str, to: &str, kind, to_relationship| af_gsn::view::Edge {
            from: from.to_owned(),
            to: to.to_owned(),
            to_relationship,
            kind,
            relationship: relationship.to_owned(),
            multiplicity: None,
            defeated: false,
        };
    use af_gsn::view::EdgeKind::{Challenge, SupportedBy};
    for supporting_first in [true, false] {
        let mut edges = vec![
            edge("r1", "G1", "G2", SupportedBy, false),
            edge("r2", "G1", "G3", SupportedBy, false),
            edge("r3", "G3", "Gc", SupportedBy, false),
            edge("c1", "Gc", "r1", Challenge, true),
        ];
        if !supporting_first {
            edges.reverse();
        }
        let view = View {
            nodes: ["G1", "G2", "G3", "Gc"].map(node).to_vec(),
            edges,
            ..sample.clone()
        };
        let offered = candidates(&view);
        assert!(offered.contains(&"Gc".to_owned()), "setup: {offered:?}");
        for chosen in 1..(1 << offered.len()) {
            let cuts: Vec<&str> = offered
                .iter()
                .enumerate()
                .filter(|(n, _)| chosen & (1 << n) != 0)
                .map(|(_, id)| id.as_str())
                .collect();
            let laid = holds("synthetic", &view, &cuts);
            let with = laid
                .iter()
                .filter(|(_, diagram)| diagram.edges.iter().any(|line| line.relationship == "c1"))
                .count();
            assert_eq!(with, 1, "{cuts:?}");
        }
    }
}

/// A counter goal with an argument of its own that challenges lines of two
/// fragments is drawn whole with the first, its argument under it, and where it
/// is repeated its decorator names that fragment: never bare, as if it were
/// undeveloped (#1773).
#[test]
fn a_challenger_repeated_in_another_fragment_says_where_its_argument_is() {
    let sample = view_of("assurance-forge-example.sacm.xmi", "en");
    let goal = sample
        .nodes
        .iter()
        .find(|node| node.kind == af_gsn::view::NodeKind::Goal)
        .expect("setup");
    let node = |id: &str| af_gsn::view::Node {
        id: id.to_owned(),
        identifier: id.to_owned(),
        away: None,
        ..goal.clone()
    };
    let edge =
        |relationship: &str, from: &str, to: &str, kind, to_relationship| af_gsn::view::Edge {
            from: from.to_owned(),
            to: to.to_owned(),
            to_relationship,
            kind,
            relationship: relationship.to_owned(),
            multiplicity: None,
            defeated: false,
        };
    use af_gsn::view::EdgeKind::{Challenge, SupportedBy};
    // G1 over G2 and G3, each over a goal; Gc, over G6, challenges the line
    // under G2 first and then the line under G3.
    let view = View {
        nodes: ["G1", "G2", "G3", "G4", "G5", "Gc", "G6"]
            .map(node)
            .to_vec(),
        edges: vec![
            edge("r1", "G1", "G2", SupportedBy, false),
            edge("r2", "G1", "G3", SupportedBy, false),
            edge("r3", "G2", "G4", SupportedBy, false),
            edge("r4", "G3", "G5", SupportedBy, false),
            edge("r5", "Gc", "G6", SupportedBy, false),
            edge("c1", "Gc", "r3", Challenge, true),
            edge("c2", "Gc", "r4", Challenge, true),
        ],
        ..sample.clone()
    };
    let laid = holds("synthetic", &view, &["G2", "G3"]);
    let has = |n: usize, id: &str| laid[n].0.view.nodes.iter().any(|node| node.id == id);
    assert!(has(1, "Gc") && has(1, "G6"), "whole with the first");
    assert!(!laid[1].0.copies.contains(&"Gc".to_owned()));
    assert!(laid[2].0.copies.contains(&"Gc".to_owned()) && !has(2, "G6"));
    let marks = drawn_marks(&laid[2].1);
    assert!(
        marks.contains(&("Gc".to_owned(), false, name(1))),
        "{marks:?}"
    );

    // Challenging the goals themselves: G3, drawn beside it as a copy, has its
    // argument in another fragment.
    let mut view = view;
    view.edges.retain(|edge| edge.kind == SupportedBy);
    view.edges.push(edge("c1", "Gc", "G4", Challenge, false));
    view.edges.push(edge("c2", "Gc", "G3", Challenge, false));
    let laid = holds("synthetic", &view, &["G2", "G3"]);
    let marks = drawn_marks(&laid[1].1);
    assert!(
        marks.contains(&("G3".to_owned(), false, name(2))),
        "{marks:?}"
    );
}

#[test]
fn where_a_loop_of_support_starts_the_tree_is_not_cut_at_though_supported() {
    // G1 and G2 support each other and nothing else does: the tree starts
    // at one of them, which the split cannot cut at; the other it can.
    let sample = view_of("assurance-forge-example.sacm.xmi", "en");
    let goal = sample
        .nodes
        .iter()
        .find(|node| node.kind == af_gsn::view::NodeKind::Goal)
        .expect("setup");
    let node = |id: &str| af_gsn::view::Node {
        id: id.to_owned(),
        identifier: id.to_owned(),
        away: None,
        ..goal.clone()
    };
    let edge = |relationship: &str, from: &str, to: &str| af_gsn::view::Edge {
        from: from.to_owned(),
        to: to.to_owned(),
        to_relationship: false,
        kind: af_gsn::view::EdgeKind::SupportedBy,
        relationship: relationship.to_owned(),
        multiplicity: None,
        defeated: false,
    };
    let view = View {
        nodes: ["G1", "G2"].map(node).to_vec(),
        edges: vec![edge("r1", "G1", "G2"), edge("r2", "G2", "G1")],
        ..sample.clone()
    };
    let offered = cuttable_ids(&view);
    assert_eq!(offered.len(), 1, "{offered:?}");
    for id in ["G1", "G2"] {
        assert_eq!(can_cut(&view, id), offered.contains(&id.to_owned()), "{id}");
        assert_eq!(split(&view, &[id]).is_ok(), can_cut(&view, id), "{id}");
    }
    holds("loop", &view, &[offered[0].as_str()]);
}
