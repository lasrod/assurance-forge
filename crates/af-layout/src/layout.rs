//! Sizing nodes and placing them as a layered tree (plan decision D7), then
//! drawing a line for every relationship.
//!
//! The stages: size each node from its text; classify each relationship
//! (support below, context and challenges beside); break cycles and give each
//! node a level, the longest chain of support above it (`deepest_parents`);
//! build the spanning tree from those, each node under a parent a row above
//! it; place the tree; draw the lines the tree placed in their bands and
//! lanes, and route every other line around the nodes (`route.rs`). Nothing
//! is dropped or turned round: a relationship left out of the tree is still
//! drawn, from its source to its target.
//!
//! Each stage is a module: `size` and `marks` the nodes, `tree` their places,
//! `lines` the paths, `labels` the room beside them, `acps` and `balls` the
//! marks on them, found clear through `near`; `measures` the sizes and gaps
//! all of them use. This one runs them in order.
//!
//! Spacing and placement follow the C++ application's `gsn_layout.cpp` where
//! they fit; it is a reference, not code that was ported.

mod acps;
mod balls;
mod labels;
mod lines;
mod marks;
mod measures;
mod near;
mod size;
mod tree;

pub(crate) use acps::{ACP_GAP, ACP_HALF};
use acps::{place_acps, place_crosses};
pub(crate) use balls::{BALL_GAP, BALL_RADIUS, ball_circle};
use balls::{ball_places, ball_room, place_balls};
use labels::{LineMarks, fits, label_areas, line_marks, straight_runs};
use lines::{Route, paths};
pub(crate) use lines::{back_from_end, bounds_of, curve, edge_geometry, route};
use marks::off_diagram_mark;
pub(crate) use marks::{away_compartment, baseline_in, decorate, public_inside};
pub(crate) use measures::{
    ARROW_HALF_WIDTH, ARROW_LENGTH, ARROW_RUN, CHOICE_HEIGHT, CHOICE_WIDTH, CONTEXT_RADIUS,
    GROUP_GAP, MARGIN, MIN_HEIGHT, NODE_WIDTH, PADDING, REFERENCE_TAB_HEIGHT, REFERENCE_TAB_WIDTH,
    SEMICIRCLE_RATIO, SKEW,
};
pub(crate) use size::{content, dome_arch, role_style, size};
use std::cell::OnceCell;
use std::collections::{BTreeMap, HashMap};
pub(crate) use tree::{Link, links, place};
pub use tree::{OutlineRow, outline, repeated};
use tree::{Placed, Slot, Target, Tree};

use af_gsn::view::{EdgeKind, Node, NodeKind, View};

use crate::copies::{self, SharedLeaves};
use crate::model::{
    AwayMark, Decorator, Diagram, DiagramEdge, DiagramNode, OffDiagram, Placement, Point, Rect,
    Shape, TextLine, TextRole,
};
use crate::text::{Line, Shaper};
use crate::work::Work;
use crate::{Cache, Style};

/// A node's wrapped lines, each with its role.
pub(crate) type Lines = Vec<(TextRole, Line)>;

/// A node sized at the origin: its shape's rectangle starts at (0, 0).
pub(crate) struct Sized {
    pub(crate) shape: Shape,
    pub(crate) text: Vec<TextLine>,
    pub(crate) decorators: Vec<Decorator>,
    pub(crate) away: Option<AwayMark>,
    /// Everything drawn, relative to the shape's origin.
    pub(crate) footprint: Rect,
}

/// `view` laid out, each shared leaf drawn under each parent when `shared`
/// asks for it (#996, `copies`).
pub(crate) fn layout(
    view: &View,
    shaper: &Shaper<'_>,
    style: Style,
    cache: &mut Cache,
    off_diagram: &[OffDiagram],
    shared: SharedLeaves,
) -> Diagram {
    let expanded = match shared {
        SharedLeaves::Copied => copies::expand(view),
        SharedLeaves::Once => None,
    };
    let Some(expanded) = expanded else {
        return layout_with(view, shaper, style, cache, off_diagram, true);
    };
    let mut diagram = layout_with(&expanded, shaper, style, cache, off_diagram, true);
    copies::restore(&mut diagram.nodes, &mut diagram.edges);
    diagram
}

/// The answer of a layout given up.
fn nothing() -> Diagram {
    Diagram {
        nodes: Vec::new(),
        edges: Vec::new(),
        bounds: Rect {
            x: 0.0,
            y: 0.0,
            width: 0.0,
            height: 0.0,
        },
    }
}

/// `make_room` false lays out as before #818: once, no room made for
/// labels, and no point's square on the straight run into its node. The
/// tests compare the two.
fn layout_with(
    view: &View,
    shaper: &Shaper<'_>,
    style: Style,
    cache: &mut Cache,
    off_diagram: &[OffDiagram],
    make_room: bool,
) -> Diagram {
    let works = Work::parts(view.nodes.len(), shaper.stop());
    layout_within(view, shaper, style, cache, off_diagram, make_room, &works)
}

/// `works` is what routing the lines and placing their points may still do,
/// over all the passes.
fn layout_within(
    view: &View,
    shaper: &Shaper<'_>,
    style: Style,
    cache: &mut Cache,
    off_diagram: &[OffDiagram],
    make_room: bool,
    works: &[Work<'_>; 2],
) -> Diagram {
    let sized: Vec<Sized> = view
        .nodes
        .iter()
        .map(|node| {
            let mut sized = size(node, shaper, style, cache);
            // A split's mark on a shared leaf is on each of its copies.
            let id = copies::element(&node.id);
            for mark in off_diagram.iter().filter(|mark| mark.node == id) {
                off_diagram_mark(&mut sized, mark, shaper, style);
            }
            sized
        })
        .collect();
    // Given up: what is laid out is not used.
    if shaper.stopped() {
        return nothing();
    }
    let links = links(view);
    let room = ball_room(view, &links, sized.len(), shaper, style);

    let tree = Tree::new(view, &links, sized.len());
    let routes: Vec<Route> = (0..links.len())
        .map(|i| route(view, &links, &tree, i))
        .collect();

    // Laid out, and laid out again with room above each row where a mark's
    // label on a line into it found no clear place (#818), until no more
    // room is asked for or `LABEL_PASSES` are made. A diagram whose labels
    // all find a place, and one with no marks, is laid out once. The trees
    // keep the shelves the first layout put them on.
    let passes = if make_room { LABEL_PASSES } else { 1 };
    let mut label_room = vec![0.0f32; sized.len()];
    let mut shelves = None;
    let mut marks: Option<Vec<LineMarks>> = None;
    // The lines down into the row below each node, each with the node it
    // goes into: made when room is first asked for.
    let mut into_rows: Option<HashMap<usize, Vec<(usize, usize)>>> = None;
    let mut pass = 0;
    let (nodes, diagram_edges) = loop {
        pass += 1;
        let placed = place(&tree, &sized, &room, &label_room, shelves.take());
        let (nodes, edges, unplaced) = draw(
            view,
            &links,
            &tree,
            &routes,
            &sized,
            &placed,
            marks.as_deref().unwrap_or_default(),
            make_room,
            works,
            shaper,
            style,
        );
        if shaper.stopped() {
            return nothing();
        }
        // The rows above which a label asked for room, each once, with the
        // lines into them that asked.
        let mut rows: BTreeMap<usize, Vec<(usize, usize)>> = BTreeMap::new();
        for &edge in unplaced.iter().filter(|_| pass < passes) {
            if let Route::Vertical {
                top,
                bottom,
                tip_at_top: false,
            } = routes[edge]
            {
                rows.entry(top).or_default().push((edge, bottom));
            }
        }
        let mut more = false;
        if !rows.is_empty() {
            let marks = marks.get_or_insert_with(|| line_marks(view, &links, shaper, style));
            let into_rows = into_rows.get_or_insert_with(|| {
                let mut rows: HashMap<usize, Vec<(usize, usize)>> = HashMap::new();
                for (i, route) in routes.iter().enumerate() {
                    if let Route::Vertical {
                        top,
                        bottom,
                        tip_at_top: false,
                    } = *route
                    {
                        rows.entry(top).or_default().push((i, bottom));
                    }
                }
                rows
            });
            let runs = straight_runs(&routes, &placed, &edges);
            let fit =
                |&(i, bottom): &(usize, usize)| fits(&marks[i], &edges[i], &runs, &placed, bottom);
            for (top, asked) in rows {
                // Room helps a label only if it fits beside its line,
                // between the next lines on one side or the other.
                if !asked.iter().any(fit) {
                    continue;
                }
                // Room for every marked line into the row whose labels fit,
                // not only the lines that asked; laid out again only if the
                // row gets more than it has, from this node or another a
                // row above it.
                let into = into_rows.get(&top).map_or(&[][..], Vec::as_slice);
                let need = into
                    .iter()
                    .filter(|line| fit(line))
                    .map(|&(i, _)| marks[i].room)
                    .fold(0.0, f32::max);
                let had = into
                    .first()
                    .map_or(0.0, |&(_, bottom)| placed.label_room[bottom]);
                if need > label_room[top] && need > had {
                    label_room[top] = need;
                    more = true;
                }
            }
        }
        if !more {
            break (nodes, edges);
        }
        shelves = Some(placed.shelves);
    };

    // Everything drawn: the nodes, and the edges, which a loop takes outside
    // its node.
    let bounds = nodes
        .iter()
        .map(|node| node.bounds)
        .chain(diagram_edges.iter().map(|edge| edge.bounds))
        .reduce(|a, b| a.union(&b))
        .map_or(
            Rect {
                x: 0.0,
                y: 0.0,
                width: 2.0 * MARGIN,
                height: 2.0 * MARGIN,
            },
            |all| Rect {
                x: all.x - MARGIN,
                y: all.y - MARGIN,
                width: all.width + 2.0 * MARGIN,
                height: all.height + 2.0 * MARGIN,
            },
        );

    Diagram {
        nodes,
        edges: diagram_edges,
        bounds,
    }
}

/// How many times a diagram is laid out at most: once, and again with room
/// for the labels that found no place (#818), and once more for those that
/// the room moved.
const LABEL_PASSES: usize = 3;

/// The nodes placed and every line drawn, with its marks; and the indexes of
/// the lines whose assurance claim point's or ball's label found no place
/// clear of every line.
#[allow(clippy::too_many_arguments)]
fn draw(
    view: &View,
    links: &[Link],
    tree: &Tree,
    routes: &[Route],
    sized: &[Sized],
    placed: &Placed,
    marks: &[LineMarks],
    stubs: bool,
    [routing, placing]: &[Work<'_>; 2],
    shaper: &Shaper<'_>,
    style: Style,
) -> (Vec<DiagramNode>, Vec<DiagramEdge>, Vec<usize>) {
    let nodes: Vec<DiagramNode> = view
        .nodes
        .iter()
        .zip(sized)
        .zip(&placed.centres)
        .map(|((node, sized), centre)| {
            let rect = sized.shape.rect;
            let origin = Point {
                x: centre.x - rect.width / 2.0,
                y: centre.y - rect.height / 2.0,
            };
            translate(node, sized, origin)
        })
        .collect();

    // Where room was made for labels, the routed lines keep off them.
    let keep_off = label_areas(routes, &nodes, placed, marks);
    let mut diagram_edges: Vec<DiagramEdge> = links
        .iter()
        .zip(paths(
            view,
            links,
            tree,
            routes,
            &nodes,
            &placed.band_top,
            &keep_off,
            routing,
        ))
        .enumerate()
        .map(|(i, (link, path))| {
            // The node the link placed: what challenges, for a challenge;
            // the node it points at otherwise.
            let edge = &view.edges[link.edge];
            let placed = match (edge.kind, link.to) {
                (EdgeKind::Challenge, _) => Some(link.from),
                (_, Target::Node(to)) => Some(to),
                (_, Target::Link(_)) => None,
            };
            let slot = placed
                .and_then(|node| tree.parent[node])
                .filter(|&(_, by, _)| by == i)
                .map(|(_, _, slot)| slot);
            let placement = match (edge.kind, slot) {
                (_, None) => Placement::None,
                (EdgeKind::Challenge, Some(_)) => Placement::Challenger,
                (_, Some(Slot::Below)) => Placement::Below,
                (_, Some(Slot::Lane(_) | Slot::Neck(_))) => Placement::Beside,
            };
            // E14: no arrowhead into a choice's diamond.
            let into_choice = edge.kind == EdgeKind::SupportedBy
                && matches!(link.to, Target::Node(to) if nodes[to].kind == NodeKind::Choice);
            edge_geometry(edge, path, placement, into_choice)
        })
        .collect();

    // The balls, placed after the assurance claim points: an ACP keeps
    // clear of a ball, and one moved for a clear place of where its label
    // may go, on either side.
    let balls = ball_places(view, links, &nodes, &diagram_edges, shaper, style);
    // The lines and the nodes by where each is (#858), made for the first
    // mark placed, the same for the points and the balls.
    let around = OnceCell::new();
    let mut unplaced = place_acps(
        view,
        &nodes,
        &mut diagram_edges,
        &around,
        &balls,
        stubs,
        placing,
        shaper,
        style,
    );
    unplaced.extend(place_balls(
        view,
        links,
        &nodes,
        &mut diagram_edges,
        &around,
        shaper,
        style,
    ));
    // DF4: the crosses, last, clear of every point and ball.
    place_crosses(view, links, &nodes, &mut diagram_edges, &around, placing);
    (nodes, diagram_edges, unplaced)
}

pub(crate) fn translate(node: &Node, sized: &Sized, origin: Point) -> DiagramNode {
    let move_rect = |rect: Rect| Rect {
        x: rect.x + origin.x,
        y: rect.y + origin.y,
        ..rect
    };
    DiagramNode {
        id: node.id.clone(),
        copy_under: None,
        terms: Vec::new(),
        links: Vec::new(),
        package: node
            .elsewhere
            .as_ref()
            .map(|elsewhere| elsewhere.package.clone()),
        kind: node.kind,
        opens_module: node
            .reference
            .as_ref()
            .filter(|reference| reference.opens)
            .map(|reference| reference.names.clone()),
        opens_architecture: false,
        shape: Shape {
            kind: sized.shape.kind,
            rect: move_rect(sized.shape.rect),
        },
        text: sized
            .text
            .iter()
            .map(|line| TextLine {
                x: line.x + origin.x,
                baseline: line.baseline + origin.y,
                ..line.clone()
            })
            .collect(),
        decorators: sized
            .decorators
            .iter()
            .map(|decorator| match decorator.clone() {
                Decorator::Undeveloped { centre, half } => Decorator::Undeveloped {
                    centre: Point {
                        x: centre.x + origin.x,
                        y: centre.y + origin.y,
                    },
                    half,
                },
                Decorator::Uninstantiated { centre, half } => Decorator::Uninstantiated {
                    centre: Point {
                        x: centre.x + origin.x,
                        y: centre.y + origin.y,
                    },
                    half,
                },
                Decorator::Defeated { cross } => Decorator::Defeated {
                    cross: cross.moved(origin),
                },
                Decorator::Letter {
                    text,
                    x,
                    baseline,
                    size,
                } => Decorator::Letter {
                    text,
                    x: x + origin.x,
                    baseline: baseline + origin.y,
                    size,
                },
                Decorator::Public { symbol, tab } => Decorator::Public {
                    symbol: move_rect(symbol),
                    tab: move_rect(tab),
                },
                Decorator::ChoiceLabel { label } => Decorator::ChoiceLabel {
                    label: TextLine {
                        x: label.x + origin.x,
                        baseline: label.baseline + origin.y,
                        ..label
                    },
                },
                Decorator::Contract { symbol, tabs } => Decorator::Contract {
                    symbol: move_rect(symbol),
                    tabs: tabs.map(&move_rect),
                },
                Decorator::OffDiagram {
                    triangle,
                    up,
                    label,
                } => Decorator::OffDiagram {
                    triangle: triangle.map(|p| Point {
                        x: p.x + origin.x,
                        y: p.y + origin.y,
                    }),
                    up,
                    label: TextLine {
                        x: label.x + origin.x,
                        baseline: label.baseline + origin.y,
                        ..label
                    },
                },
                Decorator::Connector {
                    square,
                    label,
                    interfaces,
                } => Decorator::Connector {
                    square: move_rect(square),
                    label: TextLine {
                        x: label.x + origin.x,
                        baseline: label.baseline + origin.y,
                        ..label
                    },
                    interfaces,
                },
            })
            .collect(),
        away: sized.away.as_ref().map(|away| AwayMark {
            divider: away.divider + origin.y,
            symbol: move_rect(away.symbol),
            tab: move_rect(away.tab),
            label: away
                .label
                .iter()
                .map(|line| TextLine {
                    x: line.x + origin.x,
                    baseline: line.baseline + origin.y,
                    ..line.clone()
                })
                .collect(),
            cites: away.cites.clone(),
            package: away.package.clone(),
            file: away.file.clone(),
        }),
        bounds: move_rect(sized.footprint),
    }
}

#[cfg(test)]
mod label_room_tests;
#[cfg(test)]
mod marks_index_tests;
#[cfg(test)]
mod tests;
