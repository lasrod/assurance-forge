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
//! Spacing and placement follow the C++ application's `gsn_layout.cpp` where
//! they fit; it is a reference, not code that was ported.

use std::borrow::Cow;
use std::cell::{Cell, OnceCell};
use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
use std::f32::consts::{FRAC_1_SQRT_2, SQRT_2};

use af_gsn::view::{EdgeKind, MultiplicityKind, Node, NodeKind, View};

use crate::copies::{self, SharedLeaves};
use crate::model::{
    AcpMark, Arrowhead, AwayMark, Cross, Decorator, Diagram, DiagramEdge, DiagramNode, LineStyle,
    MultiplicityMark, OffDiagram, Placement, Point, Rect, Shape, ShapeKind, TextLine, TextRole,
};
use crate::route::{self, Buckets, Dir, Port, Runs, Zones};
use crate::text::{Font, Line, Shaper};
use crate::{Cache, Style};

/// The width of a Goal, Strategy, Context or neutral node.
pub(crate) const NODE_WIDTH: f32 = 240.0;
/// Between a shape's edge and its text.
pub(crate) const PADDING: f32 = 10.0;
/// How far a Strategy's top and bottom edges are moved sideways.
pub(crate) const SKEW: f32 = 16.0;
/// A Context's corner radius, at most half its height: a short Context has
/// GSN's round ends, and a tall one keeps its width for text.
pub(crate) const CONTEXT_RADIUS: f32 = 24.0;
/// The widest an Assumption's or Justification's text is wrapped.
const ELLIPSE_TEXT_WIDTH: f32 = 180.0;
/// The text widths tried for a Solution; the one that gives the smallest
/// circle wins.
const SOLUTION_TEXT_WIDTHS: [f32; 7] = [100.0, 120.0, 140.0, 160.0, 180.0, 200.0, 220.0];
/// The smallest height of any shape, and diameter of a circle.
pub(crate) const MIN_HEIGHT: f32 = 48.0;
/// The smallest width of an ellipse.
const MIN_ELLIPSE_WIDTH: f32 = 96.0;
/// Between the identifier, the name and the statement.
pub(crate) const GROUP_GAP: f32 = 4.0;
/// Above and below an away element's compartment's content.
const COMPARTMENT_PAD: f32 = 4.0;
/// An away assumption's or justification's arch: its height to its width,
/// as Table 1:4-1 draws it.
pub(crate) const ARCH_RATIO: f32 = 0.25;
/// Between a dome's letter and its arch.
const LETTER_GAP: f32 = 2.0;
/// An away solution's arch: a semi-circle (Table 1:4-1).
pub(crate) const SEMICIRCLE_RATIO: f32 = 0.5;
/// The miniature module symbol's body (GSN v3 Table 1:4-1), and its tab.
const SYMBOL_WIDTH: f32 = 14.0;
const SYMBOL_HEIGHT: f32 = 8.0;
const TAB_WIDTH: f32 = 6.0;
const TAB_HEIGHT: f32 = 3.0;
/// Between the module symbol and the module identifier.
const SYMBOL_GAP: f32 = 5.0;
/// A module or contract reference's tab (GSN v3 Table 1:4-1): a third of
/// the rectangle's width, short enough that a line arriving at the middle of
/// the top meets the rectangle, not the tab.
pub(crate) const REFERENCE_TAB_WIDTH: f32 = NODE_WIDTH / 3.0;
pub(crate) const REFERENCE_TAB_HEIGHT: f32 = 12.0;
/// The public decorator inside a rectangle: from its top and right sides.
const PUBLIC_INSET: f32 = 6.0;
/// The public decorator outside a curved outline: from the outline, and,
/// inside a rectangle, between it and the text below.
const PUBLIC_GAP: f32 = 2.0;
/// Across a compartment, what is not the module identifier.
const COMPARTMENT_INSET: f32 = 2.0 * PADDING + SYMBOL_WIDTH + SYMBOL_GAP;
/// The to-be-supported-by-contract symbol (Table 1:4-1): as wide as the
/// undeveloped diamond, its body and its two tabs a third of its width, in
/// the table's proportions.
const CONTRACT_HEIGHT: f32 = 18.0;
const CONTRACT_TAB_HEIGHT: f32 = 4.0;
/// Half the diagonal of the undeveloped diamond. A quarter of the space
/// between rows on each side of its centre: the mark says the argument stops
/// here unfinished, so it is read at the zoom a whole branch is seen at.
pub(crate) const DIAMOND: f32 = 16.0;
/// A choice's diamond (E14): wider than tall, as GSN v3 Figure 1:3-1
/// draws it.
pub(crate) const CHOICE_WIDTH: f32 = 36.0;
pub(crate) const CHOICE_HEIGHT: f32 = 20.0;
/// Between a choice's diamond and its label.
const CHOICE_LABEL_GAP: f32 = 6.0;
/// Between sibling subtrees.
const H_GAP: f32 = 40.0;
/// Between rows.
const V_GAP: f32 = 64.0;
/// Between shelves of trees.
const SHELF_GAP: f32 = 2.0 * V_GAP;
/// A shelf of trees is never narrower than this, so a case of a few trees
/// keeps them in one row.
const SHELF_WIDTH: f32 = 3000.0;
/// The width to height a case of many trees is packed towards: a screen's.
const SHELF_ASPECT: f32 = 1.6;
/// Between a node and the lane beside it.
const SIDE_GAP: f32 = 40.0;
/// The same, when a line that crosses it is challenged: room for the
/// challenge's arrow to reach that line.
const CHALLENGED_GAP: f32 = 72.0;
/// Between the nodes of one lane.
const STACK_GAP: f32 = 24.0;
/// Between a node and what challenges the line into it.
const NECK_GAP: f32 = 24.0;
/// How far from a node's corner a line to its lane leaves its side.
const LANE_PAD: f32 = 12.0;
/// The straight run a bent line ends with: the arrowhead and a little more.
pub(crate) const ARROW_RUN: f32 = ARROW_LENGTH + 2.0;
/// Half the width of the column under and over a node's middle that a routed
/// line keeps out of.
const COLUMN: f32 = 24.0;
/// The segments a curve is drawn as.
const CURVE_STEPS: usize = 12;
/// Around the whole diagram.
pub(crate) const MARGIN: f32 = 20.0;
pub(crate) const ARROW_LENGTH: f32 = 10.0;
pub(crate) const ARROW_HALF_WIDTH: f32 = 5.0;
/// How far an edge from a node to itself loops out to the right.
const LOOP: f32 = 24.0;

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
            shaper,
            style,
        );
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
    place_crosses(view, links, &nodes, &mut diagram_edges);
    (nodes, diagram_edges, unplaced)
}

/// What the marks on one link's line need beside it and above its row
/// (#818).
#[derive(Clone, Copy, Default)]
struct LineMarks {
    /// How far the widest assurance claim point's label beside the line
    /// reaches from it, the square's half and the gap included; nothing for
    /// a line without one.
    acp_reach: f32,
    /// How far the ball's label beside the line reaches from it; nothing
    /// for a line without one.
    ball_reach: f32,
    /// The room above the row the line runs down into that its marks'
    /// labels need (`room_for_labels`).
    room: f32,
}

/// The marks on each link's line: the points counted once for every line
/// of their relationship, as `place_acps` counts them.
fn line_marks(view: &View, links: &[Link], shaper: &Shaper<'_>, style: Style) -> Vec<LineMarks> {
    let (acp_size, _, acp_font) = role_style(TextRole::Acp, style);
    let (ball_size, _, ball_font) = role_style(TextRole::Multiplicity, style);
    let mut on: HashMap<(&str, &str, &str), (usize, f32)> = HashMap::new();
    for acp in &view.acps {
        let line = on
            .entry((
                acp.relationship.as_str(),
                acp.from.as_str(),
                acp.to.as_str(),
            ))
            .or_default();
        line.0 += 1;
        line.1 = line
            .1
            .max(ACP_HALF + ACP_GAP + shaper.width(&acp.label, acp_size, acp_font));
    }
    links
        .iter()
        .map(|link| {
            let edge = &view.edges[link.edge];
            let (acps, acp_reach) = on
                .get(&(
                    edge.relationship.as_str(),
                    edge.from.as_str(),
                    edge.to.as_str(),
                ))
                .copied()
                .unwrap_or_default();
            let ball = ball_label(view, link.edge);
            let ball_reach = ball.as_ref().map_or(0.0, |text| {
                BALL_RADIUS + BALL_LABEL_GAP + shaper.width(text, ball_size, ball_font)
            });
            let room = room_for_labels(
                acps,
                edge.multiplicity.is_some(),
                ball.is_some(),
                shaper,
                style,
            );
            LineMarks {
                acp_reach,
                ball_reach,
                room,
            }
        })
        .collect()
}

/// An assurance claim point's label beside its square, as the check
/// measures it: how far it reaches above and below the square's centre,
/// at least the square's half.
fn acp_label_reach(shaper: &Shaper<'_>, style: Style) -> (f32, f32) {
    let (size, _, _) = role_style(TextRole::Acp, style);
    let (ascent, descent) = shaper.ascent_descent();
    // Its baseline puts the line's height centred on the square; its box is
    // from `size` above the baseline to a quarter of it below.
    let baseline = -(ascent + descent) * size / 2.0 + ascent * size;
    (
        (size - baseline).max(ACP_HALF),
        (baseline + 0.25 * size).max(ACP_HALF),
    )
}

/// Between the tops of two assurance claim points' squares on the straight
/// run of a line into a row: a label, clear of the next.
fn acp_slot(shaper: &Shaper<'_>, style: Style) -> f32 {
    let (up, down) = acp_label_reach(shaper, style);
    up + down + ACP_CLEAR
}

/// How far above the node a line points at a labelled ball's label reaches,
/// as the check measures it, on a line that runs down into the node.
fn ball_label_reach(shaper: &Shaper<'_>, style: Style) -> f32 {
    let (size, _, _) = role_style(TextRole::Multiplicity, style);
    let (ascent, descent) = shaper.ascent_descent();
    // The label is centred on the ball; its box starts `size` above its
    // baseline.
    let centre = ARROW_LENGTH + BALL_GAP + BALL_RADIUS;
    centre + (ascent + descent) * size / 2.0 - ascent * size + size
}

/// The room above the row a line runs down into that its marks' labels
/// need beside the straight run into its node, below the band where the
/// lines into the row bend (#818): its `acps` assurance claim points one
/// below the other, then its ball's label if `labelled`. Nothing for a
/// line with neither.
fn room_for_labels(
    acps: usize,
    multiplicity: bool,
    labelled: bool,
    shaper: &Shaper<'_>,
    style: Style,
) -> f32 {
    if acps == 0 && !labelled {
        return 0.0;
    }
    // What the marks need from the band's bottom to the node, all of it
    // the straight run into the node: the squares and their labels, then
    // the ball's label, the ball, or the arrowhead. Without the room, the
    // run takes the band's bottom; with it, the band is all curves.
    let below = if labelled {
        ball_label_reach(shaper, style)
    } else if multiplicity {
        ARROW_LENGTH + BALL_GAP + 2.0 * BALL_RADIUS + ACP_GAP
    } else {
        ARROW_LENGTH + ACP_GAP
    };
    (ACP_CLEAR + acps as f32 * acp_slot(shaper, style) + below).ceil()
}

/// Where each line down into a row ends, left to right, by the row's
/// centre: the straight runs room above the row would make longer.
fn straight_runs(
    routes: &[Route],
    placed: &Placed,
    edges: &[DiagramEdge],
) -> HashMap<u32, Vec<f32>> {
    let mut runs: HashMap<u32, Vec<f32>> = HashMap::new();
    for (route, edge) in routes.iter().zip(edges) {
        if let (
            Route::Vertical {
                bottom,
                tip_at_top: false,
                ..
            },
            Some(end),
        ) = (route, edge.points.last())
        {
            runs.entry(placed.centres[*bottom].y.to_bits())
                .or_default()
                .push(end.x);
        }
    }
    for ends in runs.values_mut() {
        ends.sort_by(f32::total_cmp);
    }
    runs
}

/// Whether the labels of the assurance claim points on `edge`, a line down
/// into `bottom`, fit beside its straight run, clear of the next line on
/// one side or the other: room above the row helps them only then. A
/// ball's label always does, as the row keeps room for it (E13).
fn fits(
    marks: &LineMarks,
    edge: &DiagramEdge,
    runs: &HashMap<u32, Vec<f32>>,
    placed: &Placed,
    bottom: usize,
) -> bool {
    if marks.acp_reach == 0.0 {
        return true;
    }
    let (Some(end), Some(ends)) = (
        edge.points.last(),
        runs.get(&placed.centres[bottom].y.to_bits()),
    ) else {
        return false;
    };
    let left = ends
        .iter()
        .filter(|&&x| x < end.x - 0.5)
        .fold(f32::NEG_INFINITY, |a, &b| a.max(b));
    let right = ends
        .iter()
        .filter(|&&x| x > end.x + 0.5)
        .fold(f32::INFINITY, |a, &b| a.min(b));
    let need = marks.acp_reach + ACP_CLEAR;
    end.x - left > need || right - end.x > need
}

/// Where room was made above a row for labels (#818), the stretch beside
/// each marked line's straight run into the row that its labels may take,
/// on both sides, with the node the line goes into: what a routed line
/// keeps off.
fn label_areas(
    routes: &[Route],
    nodes: &[DiagramNode],
    placed: &Placed,
    marks: &[LineMarks],
) -> Vec<(usize, Rect)> {
    if marks.is_empty() || placed.label_room.iter().all(|&room| room == 0.0) {
        return Vec::new();
    }
    routes
        .iter()
        .zip(marks)
        .filter_map(|(route, marks)| {
            let Route::Vertical {
                top,
                bottom,
                tip_at_top: false,
            } = *route
            else {
                return None;
            };
            if placed.label_room[bottom] == 0.0 {
                return None;
            }
            let reach = marks.acp_reach.max(marks.ball_reach);
            if reach == 0.0 {
                return None;
            }
            let node = nodes[bottom].shape.rect;
            let band_bottom = placed.band_top[top] + V_GAP;
            Some((
                bottom,
                Rect {
                    x: node.centre().x - reach,
                    y: band_bottom,
                    width: 2.0 * reach,
                    height: (node.y - band_bottom).max(0.0),
                },
            ))
        })
        .collect()
}

// ===== Sizing =====

/// The texts a node shows, in order: identifier, name, statement (T1 to T3),
/// and in a package's diagram the other package it belongs to. A name that
/// repeats the identifier, and a statement that repeats the name, are shown
/// once. The identifier is `[Module]G1` where the whole case tells two
/// modules' nodes apart by it (MX22).
fn texts(node: &Node) -> Vec<(TextRole, Cow<'_, str>)> {
    let identifier = match node.module_shown {
        Some(_) => Cow::from(node.shown_identifier()),
        None => Cow::from(node.identifier.as_str()),
    };
    let mut texts = vec![(TextRole::Identifier, identifier)];
    let name = node.name.as_deref().filter(|name| !name.trim().is_empty());
    if let Some(name) = name.filter(|name| name.trim() != node.identifier.trim()) {
        texts.push((TextRole::Name, Cow::from(name)));
    }
    if let Some(statement) = node.statement.as_deref() {
        if !statement.trim().is_empty() && Some(statement) != name {
            texts.push((TextRole::Statement, Cow::from(statement)));
        }
    }
    if let Some(elsewhere) = node.elsewhere.as_ref() {
        // GSN's module identifier, as §1:5.2.3 delimits it.
        texts.push((
            TextRole::Package,
            Cow::from(format!("[{}]", elsewhere.name)),
        ));
    }
    texts
}

pub(crate) fn role_style(role: TextRole, style: Style) -> (f32, f32, Font) {
    match role.font() {
        Font::Mono => (
            style.identifier_size,
            style.identifier_line_height,
            Font::Mono,
        ),
        font => (style.text_size, style.text_line_height, font),
    }
}

/// The lines kept for `key`, or those `wrap` makes, kept unless a face was
/// wanted while they were made (#1124): what is measured once a face not
/// handed in is wanted is not used, and the texts measured before it are
/// kept, so a layout that wanted a face throws away nothing it measured
/// right.
fn wrapped(
    cache: &mut Cache,
    shaper: &Shaper<'_>,
    key: (String, TextRole, u32),
    wrap: impl FnOnce() -> Vec<Line>,
) -> Vec<Line> {
    if let Some(lines) = cache.get(&key) {
        return lines.clone();
    }
    let lines = wrap();
    if !shaper.wants_faces() {
        cache.insert(key, lines.clone());
    }
    lines
}

/// The node's text wrapped to `width`: each line with its role, the widest
/// line and the block's height.
pub(crate) fn content(
    node: &Node,
    width: f32,
    shaper: &Shaper<'_>,
    style: Style,
    cache: &mut Cache,
) -> (Lines, f32, f32) {
    let mut lines = Vec::new();
    let mut height = 0.0;
    let texts = texts(node);
    for (role, text) in &texts {
        let (size, line_height, font) = role_style(*role, style);
        let wrapped = wrapped(
            cache,
            shaper,
            (text.to_string(), *role, width.to_bits()),
            || shaper.wrap(text, size, font, width),
        );
        // A gap between groups that have lines, as `size` places them.
        if wrapped.is_empty() {
            continue;
        }
        if !lines.is_empty() {
            height += GROUP_GAP;
        }
        height += line_height * wrapped.len() as f32;
        lines.extend(wrapped.into_iter().map(|line| (*role, line)));
    }
    let widest = lines.iter().map(|(_, line)| line.width).fold(0.0, f32::max);
    (lines, widest, height)
}

/// The arch of a dome `width` wide: its share of the width, or, on a
/// narrow dome, raised until the letter at the top right (`A` for an
/// Assumption, else `J`) fits its ascent between the node's top and the
/// curve.
pub(crate) fn dome_arch(kind: NodeKind, width: f32, shaper: &Shaper<'_>, style: Style) -> f32 {
    let (ascent, _) = shaper.ascent_descent();
    let size = style.identifier_size;
    let letter = if kind == NodeKind::Assumption {
        "A"
    } else {
        "J"
    };
    let left = letter_left(width, shaper.width(letter, size, Font::SemiBold));
    (width * ARCH_RATIO).max((ascent * size + LETTER_GAP) / arch_depth(width, left).max(0.1))
}

/// Where a dome's letter starts: its right edge `LETTER_GAP` inside the
/// shape's.
fn letter_left(width: f32, letter_width: f32) -> f32 {
    width - letter_width - LETTER_GAP
}

/// How far below a dome's top its arch is at `x`, as a share of the arch's
/// height: 0 at the middle, 1 at the ends.
fn arch_depth(width: f32, x: f32) -> f32 {
    let half = width / 2.0;
    let along = ((x - half) / half).clamp(-1.0, 1.0);
    1.0 - (1.0 - along * along).sqrt()
}

/// How far the text block of a dome `half` wide by `arch` high is raised
/// into its arch: each line as far as the arch is wide enough for it with
/// its padding at the line's top, and the block at most to `PADDING` below
/// the arch's top.
fn into_arch(lines: &Lines, half: f32, arch: f32, style: Style) -> f32 {
    let mut raised = (arch - PADDING).max(0.0);
    let mut offset = 0.0;
    let mut previous: Option<TextRole> = None;
    for (role, line) in lines {
        if previous.is_some_and(|previous| previous != *role) {
            offset += GROUP_GAP;
        }
        previous = Some(*role);
        let need = (line.width / 2.0 + PADDING) / half;
        // The height above the arch's base where the arch is `need` wide.
        let room = if need >= 1.0 {
            0.0
        } else {
            arch * (1.0 - need * need).sqrt()
        };
        raised = raised.min(room + offset);
        offset += role_style(*role, style).1;
    }
    raised.max(0.0)
}

fn size(node: &Node, shaper: &Shaper<'_>, style: Style, cache: &mut Cache) -> Sized {
    let away = node.away.as_ref();
    // The public decorator inside a rectangle's top right (R26): the text
    // starts below it. `reserve` is what that adds above the text.
    let inside = public_inside(node);
    let reserve = inside.map_or(0.0, |inset| {
        (inset + SYMBOL_HEIGHT + TAB_HEIGHT + PUBLIC_GAP - PADDING).max(0.0)
    });
    // `height` is the shape's above an away element's compartment.
    let (kind, width, height, lines, text_height) = match node.kind {
        NodeKind::Context if away.is_some() => {
            // A rectangle with its top corners rounded as a Context's are,
            // and its bottom square, on the compartment (Table 1:4-1).
            let (lines, _, text_height) = content(
                node,
                NODE_WIDTH - 2.0 * PADDING - CONTEXT_RADIUS,
                shaper,
                style,
                cache,
            );
            let height = (text_height + 2.0 * PADDING + reserve).max(MIN_HEIGHT);
            let kind = ShapeKind::RoundedTop {
                radius: CONTEXT_RADIUS.min(height / 2.0),
            };
            (kind, NODE_WIDTH, height, lines, text_height)
        }
        NodeKind::Solution if away.is_some() => {
            // A semi-circle on a rectangle (Table 1:4-1), its ends run
            // straight down to the compartment, as the standard allows. The
            // text is in the body below the arch, its first lines raised
            // into the arch as far as it is wide enough for them, as an away
            // assumption's are; of the widths tried, the one whose width and
            // height add up to least wins, as a Solution's smallest circle
            // does.
            let label = away.map_or(0.0, |away| {
                shaper.width(&away.module_name, style.identifier_size, Font::Mono)
            });
            let mut best: Option<(f32, f32, f32, Lines, f32)> = None;
            for text_width in SOLUTION_TEXT_WIDTHS {
                let (lines, widest, text_height) = content(node, text_width, shaper, style, cache);
                let width = (widest + 2.0 * PADDING)
                    .max(MIN_ELLIPSE_WIDTH)
                    .max((label + COMPARTMENT_INSET).min(NODE_WIDTH));
                let arch = width * SEMICIRCLE_RATIO;
                let raised = into_arch(&lines, width / 2.0, arch, style).min(text_height);
                let upper = arch + text_height - raised + PADDING;
                if best
                    .as_ref()
                    .is_none_or(|(w, u, _, _, _)| width + upper < w + u)
                {
                    best = Some((width, upper, arch, lines, text_height));
                }
            }
            let (width, upper, arch, lines, text_height) = best.unwrap_or((
                MIN_ELLIPSE_WIDTH,
                MIN_HEIGHT,
                MIN_ELLIPSE_WIDTH / 2.0,
                Vec::new(),
                0.0,
            ));
            (
                ShapeKind::Dome { height: arch },
                width,
                upper,
                lines,
                text_height,
            )
        }
        NodeKind::ModuleReference
        | NodeKind::ContractReference
        | NodeKind::Module
        | NodeKind::Contract => {
            // A rectangle, its tab or tabs outside it (Table 1:4-1; a
            // module or contract symbol, Table 1:4-3): the module
            // identifier, then the module description.
            let (lines, _, text_height) =
                content(node, NODE_WIDTH - 2.0 * PADDING, shaper, style, cache);
            let height = (text_height + 2.0 * PADDING).max(MIN_HEIGHT);
            let kind = if matches!(node.kind, NodeKind::ModuleReference | NodeKind::Module) {
                ShapeKind::ModuleReference {
                    tab_width: REFERENCE_TAB_WIDTH,
                    tab_height: REFERENCE_TAB_HEIGHT,
                }
            } else {
                ShapeKind::ContractReference {
                    tab_width: REFERENCE_TAB_WIDTH,
                    tab_height: REFERENCE_TAB_HEIGHT,
                }
            };
            (kind, NODE_WIDTH, height, lines, text_height)
        }
        NodeKind::Goal | NodeKind::Neutral | NodeKind::Strategy | NodeKind::Context => {
            let inset = match node.kind {
                NodeKind::Strategy => 2.0 * SKEW,
                NodeKind::Context => CONTEXT_RADIUS,
                _ => 0.0,
            };
            let (lines, _, text_height) = content(
                node,
                NODE_WIDTH - 2.0 * PADDING - inset,
                shaper,
                style,
                cache,
            );
            let height = (text_height + 2.0 * PADDING + reserve).max(MIN_HEIGHT);
            let kind = match node.kind {
                NodeKind::Strategy => ShapeKind::Parallelogram { skew: SKEW },
                NodeKind::Context => ShapeKind::RoundedRectangle {
                    radius: CONTEXT_RADIUS.min(height / 2.0),
                },
                NodeKind::Neutral => ShapeKind::Neutral,
                _ => ShapeKind::Rectangle,
            };
            (kind, NODE_WIDTH, height, lines, text_height)
        }
        // E14: a solid diamond, its label beside it as a decorator, below.
        NodeKind::Choice => (
            ShapeKind::Diamond,
            CHOICE_WIDTH,
            CHOICE_HEIGHT,
            Vec::new(),
            0.0,
        ),
        NodeKind::Assumption | NodeKind::Justification if away.is_some() => {
            // A semi-ellipse on a rectangle (Table 1:4-1), drawn as the
            // standard's figure: a shallow arch, a quarter as high as it is
            // wide, its ends run straight down to the compartment. The text
            // is in the body below the arch, its first lines raised into the
            // arch as far as the arch is wide enough for them; the
            // compartment holds the identifier on one line while a Goal's
            // width allows.
            let (lines, widest, text_height) =
                content(node, ELLIPSE_TEXT_WIDTH, shaper, style, cache);
            let label = away.map_or(0.0, |away| {
                shaper.width(&away.module_name, style.identifier_size, Font::Mono)
            });
            let width = (widest + 2.0 * PADDING)
                .max(MIN_ELLIPSE_WIDTH)
                .max((label + COMPARTMENT_INSET).min(NODE_WIDTH));
            let arch = dome_arch(node.kind, width, shaper, style);
            let raised = into_arch(&lines, width / 2.0, arch, style).min(text_height);
            // Above the compartment: the arch, then the text's body.
            let upper = arch + text_height - raised + PADDING;
            (
                ShapeKind::Dome { height: arch },
                width,
                upper,
                lines,
                text_height,
            )
        }
        NodeKind::Assumption | NodeKind::Justification => {
            // The text fills the rectangle inscribed in the ellipse.
            let (lines, widest, text_height) =
                content(node, ELLIPSE_TEXT_WIDTH, shaper, style, cache);
            let width = ((widest / 2.0 + PADDING) * 2.0 * SQRT_2).max(MIN_ELLIPSE_WIDTH);
            let height = ((text_height / 2.0 + PADDING) * 2.0 * SQRT_2).max(MIN_HEIGHT);
            (ShapeKind::Ellipse, width, height, lines, text_height)
        }
        NodeKind::Solution => {
            // The smallest circle around the text's rectangle.
            let mut best: Option<(f32, Lines, f32)> = None;
            for text_width in SOLUTION_TEXT_WIDTHS {
                let (lines, widest, text_height) = content(node, text_width, shaper, style, cache);
                let diameter =
                    (2.0 * ((widest / 2.0).hypot(text_height / 2.0) + PADDING)).max(MIN_HEIGHT);
                if best.as_ref().is_none_or(|(d, _, _)| diameter < *d) {
                    best = Some((diameter, lines, text_height));
                }
            }
            let (diameter, lines, text_height) = best.unwrap_or((MIN_HEIGHT, Vec::new(), 0.0));
            (ShapeKind::Circle, diameter, diameter, lines, text_height)
        }
    };

    let baseline_in = |top: f32, role: TextRole| baseline_in(shaper, style, top, role);

    // An away element's compartment: below the line at `height`, the
    // module symbol and the module identifier, the two centred together.
    let (away_mark, compartment) = match away {
        Some(away) => {
            let (mark, compartment) = away_compartment(away, width, height, shaper, style, cache);
            (Some(mark), compartment)
        }
        None => (None, 0.0),
    };
    let upper = height;
    let height = height + compartment;

    let rect = Rect {
        x: 0.0,
        y: 0.0,
        width,
        height,
    };
    let shape = Shape { kind, rect };
    let centre = rect.centre();

    // The text block, centred in the shape, or above an away element's
    // compartment: in a dome, raised into the arch as `into_arch` says.
    let mut text = Vec::with_capacity(lines.len());
    let mut top = match kind {
        ShapeKind::Dome { .. } => upper - PADDING - text_height,
        _ => reserve + (upper - reserve) / 2.0 - text_height / 2.0,
    };
    let mut previous: Option<TextRole> = None;
    for (role, line) in lines {
        if previous.is_some_and(|previous| previous != role) {
            top += GROUP_GAP;
        }
        previous = Some(role);
        let (size, line_height, font) = role_style(role, style);
        let baseline = baseline_in(top, role);
        text.push(TextLine {
            x: centre.x - line.width / 2.0,
            baseline,
            width: line.width,
            text: line.text,
            role,
            size,
            weight: font.weight(),
        });
        top += line_height;
    }

    let (decorators, footprint) = decorate(node, &shape, inside, shaper, style);

    Sized {
        shape,
        text,
        decorators,
        away: away_mark,
        footprint,
    }
}

/// What is drawn on and around `node`'s `shape`, placed at the origin
/// (GSN v3 Tables 1:2-1, 1:3-1, 1:4-1 and 1:6-1): its decorators, the
/// letter of an Assumption or Justification and a choice's label; and
/// everything drawn for it, the shape included. `inside` is how far inside
/// its top right the public decorator sits, if it is drawn inside
/// ([`public_inside`]).
pub(crate) fn decorate(
    node: &Node,
    shape: &Shape,
    inside: Option<f32>,
    shaper: &Shaper<'_>,
    style: Style,
) -> (Vec<Decorator>, Rect) {
    let rect = shape.rect;
    let kind = shape.kind;
    let (width, height) = (rect.width, rect.height);
    let centre = rect.centre();
    let (ascent, descent) = shaper.ascent_descent();
    let baseline_in = |top: f32, role: TextRole| baseline_in(shaper, style, top, role);
    let mut decorators = Vec::new();
    let mut footprint = rect;
    // A reference's tabs are drawn outside its rectangle (Table 1:4-1).
    for tab in shape.tabs() {
        footprint = footprint.union(&tab);
    }
    // Both marks sit at the bottom centre (GSN v3 Tables 1:2-1 and 1:3-2),
    // about one point: the triangle is the diamond's upper half, so the two
    // overlaid are the standard's combined mark, a diamond bisected by the
    // triangle's base.
    let mark = Point {
        x: centre.x,
        y: rect.bottom() + DIAMOND,
    };
    if node.undeveloped {
        decorators.push(Decorator::Undeveloped {
            centre: mark,
            half: DIAMOND,
        });
        footprint = footprint.union(&Rect {
            x: mark.x - DIAMOND,
            y: rect.bottom(),
            width: 2.0 * DIAMOND,
            height: 2.0 * DIAMOND,
        });
    }
    // Table 1:4-1: the contract symbol hangs from the goal's bottom centre,
    // as wide as the diamond, so the uninstantiated triangle about the same
    // point spans its body: the table's combined mark.
    if node.supported_by_contract {
        let (symbol, tabs) = contract_mark(mark);
        decorators.push(Decorator::Contract { symbol, tabs });
        footprint = footprint.union(&tabs[0]).union(&symbol).union(&tabs[1]);
    }
    // E14: none on a choice, a decorator of its lines (Table 1:3-1) that GSN
    // marks with nothing; its mark is its ball's in SACM (G5-Q1, PT6).
    if node.uninstantiated && node.kind != NodeKind::Choice {
        decorators.push(Decorator::Uninstantiated {
            centre: mark,
            half: DIAMOND,
        });
        footprint = footprint.union(&Rect {
            x: mark.x - DIAMOND,
            y: rect.bottom(),
            width: 2.0 * DIAMOND,
            height: DIAMOND,
        });
    }
    // The letter's box as the geometry check measures it, which the public
    // decorator keeps clear of.
    let mut letter_box: Option<Rect> = None;
    let letter = match node.kind {
        NodeKind::Assumption => Some('A'),
        NodeKind::Justification => Some('J'),
        _ => None,
    };
    if let Some(letter) = letter {
        let size = style.identifier_size;
        let letter_width = shaper.width(&letter.to_string(), size, Font::SemiBold);
        // Beside the ellipse at its lower right; at a dome's top right
        // (Table 1:4-1), its right edge on the shape's and just above the
        // arch where the letter starts.
        let (x, baseline) = match kind {
            ShapeKind::Dome { height: arch } => {
                let x = letter_left(width, letter_width);
                (x, arch * arch_depth(width, x) - LETTER_GAP)
            }
            _ => (
                centre.x + width / 2.0 * 0.72,
                centre.y + height / 2.0 * 0.72 + size,
            ),
        };
        decorators.push(Decorator::Letter {
            text: letter,
            x,
            baseline,
            size,
        });
        letter_box = Some(Rect {
            x,
            y: baseline - size,
            width: letter_width.max(size),
            height: size * 1.25,
        });
        footprint = footprint.union(&Rect {
            x,
            y: baseline - ascent * size,
            width: letter_width,
            height: (ascent + descent) * size,
        });
    }

    // E14: a choice's label, "m of n", to the right of its diamond, its
    // middle level with the diamond's (Table 1:3-1, Figure 1:3-1).
    if node.kind == NodeKind::Choice {
        if let Some(statement) = node
            .statement
            .as_deref()
            .map(str::trim)
            .filter(|statement| !statement.is_empty())
        {
            let (size, line_height, font) = role_style(TextRole::Choice, style);
            let width = shaper.width(statement, size, font);
            let top = centre.y - line_height / 2.0;
            let label = TextLine {
                text: statement.to_owned(),
                role: TextRole::Choice,
                x: rect.right() + CHOICE_LABEL_GAP,
                baseline: baseline_in(top, TextRole::Choice),
                width,
                size,
                weight: font.weight(),
            };
            footprint = footprint.union(&label.rough_box());
            decorators.push(Decorator::ChoiceLabel { label });
        }
    }

    // The public decorator (R26), at the top right.
    if node.public {
        let (mut symbol, mut tab) = public_mark(shape, inside);
        // An away assumption's or justification's letter is at its dome's
        // top right, where the decorator would go: it goes beyond the
        // letter, outside the shape, its foot on the letter's baseline.
        if let Some(letter) =
            letter_box.filter(|letter| letter.overlaps(&symbol) || letter.overlaps(&tab))
        {
            let left = letter.right() + PUBLIC_GAP;
            let bottom = letter.y + letter.height * 0.8;
            symbol.x = left;
            tab.x = left;
            symbol.y = bottom - SYMBOL_HEIGHT;
            tab.y = symbol.y - TAB_HEIGHT;
        }
        decorators.push(Decorator::Public { symbol, tab });
        footprint = footprint.union(&tab).union(&symbol);
    }

    // DF3, DF7: GSN's defeated decorator, "a cross ('X') superimposed on a
    // GSN element" (Table 1:6-1): from corner to corner of the shape, along
    // the diagonals of its box, each stroke as long on either side of the
    // centre and reaching the outline where it meets it nearer, so it stays
    // inside an ellipse, a circle or a dome, whose arch is nearer the centre
    // than its square corners, and the strokes cross at the centre.
    if node.defeated {
        let centre = shape.rect.centre();
        let stroke = |dx: f32, dy: f32| {
            let (dx, dy) = (dx * shape.rect.width, dy * shape.rect.height);
            let reach = |point: Point| (point.x - centre.x).hypot(point.y - centre.y);
            let r = reach(shape.outline_point(dx, dy)).min(reach(shape.outline_point(-dx, -dy)));
            let length = dx.hypot(dy);
            let (ux, uy) = (dx / length * r, dy / length * r);
            [
                Point {
                    x: centre.x - ux,
                    y: centre.y - uy,
                },
                Point {
                    x: centre.x + ux,
                    y: centre.y + uy,
                },
            ]
        };
        decorators.push(Decorator::Defeated {
            cross: Cross {
                strokes: [stroke(1.0, 1.0), stroke(-1.0, 1.0)],
            },
        });
    }

    (decorators, footprint)
}

/// An away element's compartment (GSN v3 Table 1:4-1, R19): below the line
/// at `height`, across a shape `width` wide, the module symbol and the
/// module identifier, the two centred together; and how high it is.
pub(crate) fn away_compartment(
    away: &af_gsn::view::Away,
    width: f32,
    height: f32,
    shaper: &Shaper<'_>,
    style: Style,
    cache: &mut Cache,
) -> (AwayMark, f32) {
    let baseline_in = |top: f32, role: TextRole| baseline_in(shaper, style, top, role);
    let (size, line_height, font) = role_style(TextRole::Module, style);
    let wrapped = wrapped(
        cache,
        shaper,
        (
            away.module_name.clone(),
            TextRole::Module,
            (width - COMPARTMENT_INSET).to_bits(),
        ),
        || shaper.wrap(&away.module_name, size, font, width - COMPARTMENT_INSET),
    );
    let symbol_height = SYMBOL_HEIGHT + TAB_HEIGHT;
    let content_height = (line_height * wrapped.len() as f32).max(symbol_height);
    let compartment = content_height + 2.0 * COMPARTMENT_PAD;
    let top = height + COMPARTMENT_PAD;
    let widest = wrapped.iter().map(|line| line.width).fold(0.0, f32::max);
    let left = (width - (SYMBOL_WIDTH + SYMBOL_GAP + widest)) / 2.0;
    let symbol_top = top + ((line_height - symbol_height) / 2.0).max(0.0);
    let label_x = left + SYMBOL_WIDTH + SYMBOL_GAP;
    let label = wrapped
        .into_iter()
        .enumerate()
        .map(|(index, line)| TextLine {
            x: label_x,
            baseline: baseline_in(top + line_height * index as f32, TextRole::Module),
            width: line.width,
            text: line.text,
            role: TextRole::Module,
            size,
            weight: font.weight(),
        })
        .collect();
    let mark = AwayMark {
        divider: height,
        tab: Rect {
            x: left,
            y: symbol_top,
            width: TAB_WIDTH,
            height: TAB_HEIGHT,
        },
        symbol: Rect {
            x: left,
            y: symbol_top + TAB_HEIGHT,
            width: SYMBOL_WIDTH,
            height: SYMBOL_HEIGHT,
        },
        label,
        cites: away.cites.clone(),
        package: away.package.clone(),
        file: away.file.clone(),
    };
    (mark, compartment)
}

/// Where the baseline of a line of `role` is, in a line box whose top is at
/// `top`: the text centred in its line height.
pub(crate) fn baseline_in(shaper: &Shaper<'_>, style: Style, top: f32, role: TextRole) -> f32 {
    let (ascent, descent) = shaper.ascent_descent();
    let (size, line_height, _) = role_style(role, style);
    top + (line_height - (ascent + descent) * size) / 2.0 + ascent * size
}

/// The to-be-supported-by-contract symbol's body and its two tabs (Table
/// 1:4-1) about `mark`, the bottom-centre marks' centre, `DIAMOND` below the
/// node: the first tab's top on the node's bottom edge, its left on the
/// body's; the second's right on the body's, below it.
fn contract_mark(mark: Point) -> (Rect, [Rect; 2]) {
    let width = 2.0 * DIAMOND;
    let left = mark.x - DIAMOND;
    let top = mark.y - DIAMOND;
    let symbol = Rect {
        x: left,
        y: top + CONTRACT_TAB_HEIGHT,
        width,
        height: CONTRACT_HEIGHT,
    };
    let tab = |x: f32, y: f32| Rect {
        x,
        y,
        width: width / 3.0,
        height: CONTRACT_TAB_HEIGHT,
    };
    (
        symbol,
        [
            tab(left, top),
            tab(symbol.right() - width / 3.0, symbol.bottom()),
        ],
    )
}

/// How far inside its top right a public node's decorator sits, for the
/// shapes it is drawn inside: a Goal's, a Context's and a neutral node's,
/// an away goal's and an away context's (Table 1:4-1, "the preferred
/// location … is within the element shape"); far enough from a rounded
/// corner to be inside it. `None` for a node not public, and for the
/// shapes it goes outside of.
pub(crate) fn public_inside(node: &Node) -> Option<f32> {
    if !node.public {
        return None;
    }
    match node.kind {
        NodeKind::Goal | NodeKind::Neutral => Some(PUBLIC_INSET),
        // The corner's circle: a point `d` in from both sides is inside it
        // when d ≥ r (1 − 1/√2).
        NodeKind::Context => Some(PUBLIC_INSET.max(CONTEXT_RADIUS * (1.0 - FRAC_1_SQRT_2) + 1.0)),
        _ => None,
    }
}

/// The public decorator's body and tab for `shape`: inside its top right,
/// `inset` from the sides, or, with no inset, just outside its outline
/// towards the top right corner of its rectangle, its lower left corner
/// `PUBLIC_GAP` beyond the outline. A convex outline holds nothing up and
/// to the right of a point outside it in that corner, so the symbol does
/// not touch it.
fn public_mark(shape: &Shape, inset: Option<f32>) -> (Rect, Rect) {
    let rect = shape.rect;
    let (left, top) = match inset {
        Some(inset) => (rect.right() - inset - SYMBOL_WIDTH, rect.y + inset),
        None => {
            let at = shape.outline_point(rect.width, -rect.height);
            (
                at.x + PUBLIC_GAP,
                at.y - PUBLIC_GAP - SYMBOL_HEIGHT - TAB_HEIGHT,
            )
        }
    };
    let tab = Rect {
        x: left,
        y: top,
        width: TAB_WIDTH,
        height: TAB_HEIGHT,
    };
    let symbol = Rect {
        x: left,
        y: top + TAB_HEIGHT,
        width: SYMBOL_WIDTH,
        height: SYMBOL_HEIGHT,
    };
    (symbol, tab)
}

/// The off-diagram triangle's height, at most: a flat triangle, as GSN's
/// Figure 1:2-12 draws it.
const OFF_DIAGRAM_HEIGHT: f32 = 14.0;
/// Between the triangle's tip and its label.
const OFF_DIAGRAM_GAP: f32 = 3.0;

/// Adds `mark` to a node sized at the origin (DX9 of the diagram export
/// plan): a shaded triangle a third of the edge wide, at the right of the
/// bottom edge pointing down, or at the left of the top edge pointing up,
/// as §1:2.2.20 and its Figure 1:2-12 place it; and the other diagram's
/// name beyond its tip, its near end in line with the triangle's outer
/// corner. A shape whose edge is curved takes the triangle at the middle of
/// its bottom, its base on the chord a third of its width wide.
fn off_diagram_mark(sized: &mut Sized, mark: &OffDiagram, shaper: &Shaper<'_>, style: Style) {
    let r = sized.shape.rect;
    // The straight stretch of the edge, left to right, and where it is.
    let (left, right, y) = match sized.shape.kind {
        ShapeKind::Parallelogram { skew } if mark.up => (r.x + skew, r.right(), r.y),
        ShapeKind::Parallelogram { skew } => (r.x, r.right() - skew, r.bottom()),
        ShapeKind::RoundedRectangle { radius } => (
            r.x + radius,
            r.right() - radius,
            if mark.up { r.y } else { r.bottom() },
        ),
        ShapeKind::RoundedTop { radius } if mark.up => (r.x + radius, r.right() - radius, r.y),
        ShapeKind::Dome { .. } if mark.up => {
            // The arch's top: its middle third, where it is nearly level.
            (r.x + r.width / 3.0, r.right() - r.width / 3.0, r.y)
        }
        ShapeKind::Ellipse | ShapeKind::Circle => {
            // The chord a third of the width wide, centred.
            let (hw, hh) = (r.width / 2.0, r.height / 2.0);
            let rise = hh * (1.0 - (1.0f32 / 9.0)).sqrt();
            let c = r.centre();
            let y = if mark.up { c.y - rise } else { c.y + rise };
            (c.x - hw / 3.0, c.x + hw / 3.0, y)
        }
        _ => (r.x, r.right(), if mark.up { r.y } else { r.bottom() }),
    };
    let third = (right - left) / 3.0;
    let curved = matches!(sized.shape.kind, ShapeKind::Ellipse | ShapeKind::Circle)
        || (mark.up && matches!(sized.shape.kind, ShapeKind::Dome { .. }));
    let (a, b) = if curved {
        (left, right)
    } else if mark.up {
        (left, left + third)
    } else {
        (right - third, right)
    };
    let height = ((b - a) / 3.0).min(OFF_DIAGRAM_HEIGHT);
    let tip_y = if mark.up { y - height } else { y + height };
    let triangle = [
        Point {
            x: (a + b) / 2.0,
            y: tip_y,
        },
        Point { x: a, y },
        Point { x: b, y },
    ];
    let size = style.identifier_size;
    let (ascent, descent) = shaper.ascent_descent();
    let width = shaper.width(&mark.label, size, Font::Regular);
    let (x, baseline) = if mark.up {
        (a, tip_y - OFF_DIAGRAM_GAP - descent * size)
    } else {
        (b - width, tip_y + OFF_DIAGRAM_GAP + ascent * size)
    };
    let label = TextLine {
        text: mark.label.clone(),
        role: TextRole::OffDiagram,
        x,
        baseline,
        width,
        size,
        weight: Font::Regular.weight(),
    };
    let drawn = Rect {
        x: a,
        y: y.min(tip_y),
        width: b - a,
        height,
    };
    sized.footprint = sized
        .footprint
        .union(&drawn)
        .union(&label.rough_box())
        .union(&Rect {
            x,
            y: baseline - ascent * size,
            width,
            height: (ascent + descent) * size,
        });
    sized.decorators.push(Decorator::OffDiagram {
        triangle,
        up: mark.up,
        label,
    });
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

// ===== The view's edges =====

/// What a link's arrow points at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Target {
    /// A node, by its index in [`View::nodes`].
    Node(usize),
    /// Another link, by its index among the links: a challenge of a
    /// relationship points at that relationship's first edge.
    Link(usize),
}

/// An edge of the view whose ends were found.
#[derive(Clone, Copy, Debug)]
struct Link {
    /// The edge's index in [`View::edges`].
    edge: usize,
    from: usize,
    to: Target,
}

/// The view's edges whose ends are found, in the view's order. The view
/// gives no other.
fn links(view: &View) -> Vec<Link> {
    let index: HashMap<&str, usize> = view
        .nodes
        .iter()
        .enumerate()
        .map(|(i, node)| (node.id.as_str(), i))
        .collect();
    // Each edge with its `from` node, and its `to` node unless it names a
    // relationship.
    let mut kept: Vec<(usize, usize, Option<usize>)> = view
        .edges
        .iter()
        .enumerate()
        .filter_map(|(e, edge)| {
            let from = *index.get(edge.from.as_str())?;
            if edge.to_relationship {
                Some((e, from, None))
            } else {
                Some((e, from, Some(*index.get(edge.to.as_str())?)))
            }
        })
        .collect();
    // A challenge of a relationship that has no link left goes too.
    loop {
        let drawn: HashSet<&str> = kept
            .iter()
            .map(|&(e, _, _)| view.edges[e].relationship.as_str())
            .collect();
        let before = kept.len();
        kept.retain(|&(e, _, to)| to.is_some() || drawn.contains(view.edges[e].to.as_str()));
        if kept.len() == before {
            break;
        }
    }
    let mut first: HashMap<&str, usize> = HashMap::new();
    for (i, &(e, _, _)) in kept.iter().enumerate() {
        first
            .entry(view.edges[e].relationship.as_str())
            .or_insert(i);
    }
    kept.iter()
        .map(|&(e, from, to)| Link {
            edge: e,
            from,
            to: match to {
                Some(node) => Target::Node(node),
                None => Target::Link(first[view.edges[e].to.as_str()]),
            },
        })
        .collect()
}

/// One row of the argument's outline: a node and how deep it sits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OutlineRow {
    /// The node's index in [`View::nodes`].
    pub node: usize,
    /// 1 for a root.
    pub level: usize,
    /// A reference: the node again, under another of its parents than the
    /// one the diagram places it by (SP8). A leaf: what is under the node is
    /// listed under its own row.
    pub reference: bool,
    /// The index in [`View::edges`] of the line that puts it under the row
    /// above: the line the diagram places it by, or, for a reference, the
    /// other line it is listed by. `None` for a root. Every line drawn is
    /// one row's (#1291).
    pub edge: Option<usize>,
}

/// For each of an outline's rows, given as its node, level and whether it is
/// a reference, whether it is a reference that lists nothing a reader of the
/// argument needs: a node under itself, or a node again under a parent that
/// lists it already. The outline has these so that every line drawn is a
/// row's (#1291); a list of the argument for a reader (an agent's tree, the
/// exported page) leaves them out, as the outline did before.
pub fn repeated<K: Eq + std::hash::Hash + Clone>(
    rows: impl IntoIterator<Item = (K, usize, bool)>,
) -> Vec<bool> {
    // Each row's node and the node of the row it is listed under.
    let mut stack: Vec<(usize, K)> = Vec::new();
    let mut listed: Vec<(K, Option<K>, bool)> = Vec::new();
    for (node, level, reference) in rows {
        while stack.last().is_some_and(|(above, _)| *above >= level) {
            stack.pop();
        }
        let under = stack.last().map(|(_, parent)| parent.clone());
        stack.push((level, node.clone()));
        listed.push((node, under, reference));
    }
    let mut pairs: HashSet<(K, K)> = listed
        .iter()
        .filter(|(_, _, reference)| !reference)
        .filter_map(|(node, under, _)| Some((node.clone(), under.clone()?)))
        .collect();
    listed
        .into_iter()
        .map(|(node, under, reference)| {
            reference && under.is_none_or(|under| under == node || !pairs.insert((node, under)))
        })
        .collect()
}

/// The argument as a tree, depth first: the tree the diagram is laid out
/// from, so the outline and the picture agree. Under each node come the
/// nodes placed beside it (its context, and what challenges it), then the
/// nodes below it, each in edge order. A node it is also joined to by a
/// line that did not place it is listed again as a reference (SP8): a second
/// parent's premise or context, a challenger's second target, a second line
/// between the same two nodes. One by context or challenge after what is
/// beside it, one by support after what is below it. Every node has exactly
/// one row that is not a reference, and every line drawn is exactly one
/// row's (#1291).
pub fn outline(view: &View) -> Vec<OutlineRow> {
    let links = links(view);
    let tree = Tree::new(view, &links, view.nodes.len());
    // Every line the diagram draws is one row's (#1291): the line that placed
    // a node is its own row's, and any other gives the node at its lower end
    // a reference row under the node at its upper end. For a support,
    // context or neutral line, its premise or context under the node it
    // leaves; for a challenge, the challenger under what it challenges, or,
    // for a challenge of a line, under the node that line places, beside
    // which the challenger is drawn. By context and by challenge after what
    // is beside the node, by support after what is below it; each in edge
    // order.
    let mut also: Vec<[Vec<(usize, usize)>; 2]> = vec![[Vec::new(), Vec::new()]; view.nodes.len()];
    for (index, link) in links.iter().enumerate() {
        let (child, parent, side) = match (view.edges[link.edge].kind, link.to) {
            (EdgeKind::InContextOf, Target::Node(to)) => (to, link.from, 0),
            (EdgeKind::SupportedBy | EdgeKind::Neutral, Target::Node(to)) => (to, link.from, 1),
            (EdgeKind::Challenge, Target::Node(to)) => (link.from, to, 0),
            (EdgeKind::Challenge, Target::Link(target)) => {
                let challenged = &links[target];
                let anchor = match (view.edges[challenged.edge].kind, challenged.to) {
                    (EdgeKind::Challenge, _) => challenged.from,
                    (_, Target::Node(node)) => node,
                    (_, Target::Link(_)) => continue,
                };
                (link.from, anchor, 0)
            }
            _ => continue,
        };
        if tree.parent[child].is_some_and(|(_, by, _)| by == index) {
            continue;
        }
        also[parent][side].push((child, link.edge));
    }
    // The line each node's own row is placed by.
    let placed =
        |node: usize| tree.parent[node].and_then(|(_, by, _)| links.get(by).map(|link| link.edge));
    let mut rows = Vec::with_capacity(view.nodes.len());
    let mut stack: Vec<(usize, usize, bool, Option<usize>)> = tree
        .roots
        .iter()
        .rev()
        .map(|&root| (root, 1, false, None))
        .collect();
    while let Some((node, level, reference, edge)) = stack.pop() {
        rows.push(OutlineRow {
            node,
            level,
            reference,
            edge,
        });
        if reference {
            continue;
        }
        let own = |list: &Vec<usize>| {
            list.iter()
                .map(|&child| (child, level + 1, false, placed(child)))
                .collect::<Vec<_>>()
        };
        let again = |list: &Vec<(usize, usize)>| {
            list.iter()
                .map(|&(child, edge)| (child, level + 1, true, Some(edge)))
                .collect::<Vec<_>>()
        };
        let [context, support] = &also[node];
        let children: Vec<(usize, usize, bool, Option<usize>)> = own(&tree.beside[node])
            .into_iter()
            .chain(again(context))
            .chain(own(&tree.below[node]))
            .chain(again(support))
            .collect();
        stack.extend(children.into_iter().rev());
    }
    rows
}

// ===== The tree =====

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Side {
    Left,
    Right,
}

impl Side {
    /// -1 for left, 1 for right.
    fn sign(self) -> f32 {
        match self {
            Side::Left => -1.0,
            Side::Right => 1.0,
        }
    }

    fn index(self) -> usize {
        match self {
            Side::Left => 0,
            Side::Right => 1,
        }
    }
}

/// Where a node sits against its tree parent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Slot {
    /// In the row below it.
    Below,
    /// In the lane on one side of it: its context, and a challenge of it.
    Lane(Side),
    /// Beside the line that comes down into it: a challenge of that
    /// relationship.
    Neck(Side),
}

/// What an edge asks of the tree, before the tree decides the slot.
#[derive(Clone, Copy, Debug)]
enum Want {
    Below,
    Beside,
    /// The child challenges the parent.
    ChallengeNode,
    /// The child challenges this link, which the parent hangs from.
    ChallengeLink(usize),
}

/// The spanning tree the diagram is placed from.
///
/// Placement follows the C++ application's (`core/gsn_layout.cpp` on the
/// `cpp` branch): support hangs below; context sits in a lane beside its
/// node, and so does a challenge of the node; and what is beside a node
/// pushes that node's children down, not sideways. A challenge of a
/// relationship sits beside that relationship's line, not beside one of its
/// ends.
struct Tree {
    /// For each node: its tree parent, the link that placed it, and where.
    parent: Vec<Option<(usize, usize, Slot)>>,
    /// The row below each node, in edge order.
    below: Vec<Vec<usize>>,
    /// The lanes left and right of each node, each from the node's row down.
    lanes: Vec<[Vec<usize>; 2]>,
    /// Left and right of the line into each node, each from the node up.
    necks: Vec<[Vec<usize>; 2]>,
    /// Everything in a node's lanes and necks, in edge order.
    beside: Vec<Vec<usize>>,
    /// The link that placed the node is challenged by a node placed for it.
    challenged: Vec<bool>,
    roots: Vec<usize>,
    /// The row of a node reached from a root through `Below` slots only. The
    /// rows of such nodes line up across the diagram.
    level: Vec<Option<usize>>,
}

impl Tree {
    fn new(view: &View, links: &[Link], count: usize) -> Self {
        let kind = |link: &Link| view.edges[link.edge].kind;
        let live = |link: &Link| {
            matches!(kind(link), EdgeKind::SupportedBy | EdgeKind::InContextOf)
                && link.to != Target::Node(link.from)
        };
        // GSN puts a Context, an Assumption and a Justification beside what
        // they belong to. A file may reach one by support instead of context;
        // it is still placed beside, and its line still drawn as the file
        // says.
        let side_kind = |n: usize| {
            matches!(
                view.nodes[n].kind,
                NodeKind::Context | NodeKind::Assumption | NodeKind::Justification
            )
        };
        let mut supported = vec![false; count];
        let mut context_parent: Vec<Option<usize>> = vec![None; count];
        let mut has_outgoing = vec![false; count];
        for link in links.iter().filter(|link| live(link)) {
            let Target::Node(to) = link.to else { continue };
            has_outgoing[link.from] = true;
            if kind(link) == EdgeKind::SupportedBy && !side_kind(to) {
                supported[to] = true;
            } else {
                context_parent[to].get_or_insert(link.from);
            }
        }
        // Beside its first parent: a node that supports nothing itself and
        // is one of those three kinds, or is reached only as context.
        // Anything else hangs below.
        let attached = |n: usize| !supported[n] && !has_outgoing[n] && context_parent[n].is_some();

        // Each node's candidate children, in edge order: live support and
        // context and the challenges first, then what is drawn neutral,
        // which places only what nothing else has.
        let mut candidates: Vec<Vec<(usize, usize, Want)>> = vec![Vec::new(); count];
        for (i, link) in links.iter().enumerate() {
            match (kind(link), link.to) {
                (EdgeKind::SupportedBy | EdgeKind::InContextOf, Target::Node(to))
                    if to != link.from =>
                {
                    if !attached(to) {
                        candidates[link.from].push((to, i, Want::Below));
                    } else if context_parent[to] == Some(link.from) {
                        candidates[link.from].push((to, i, Want::Beside));
                    }
                }
                (EdgeKind::Challenge, Target::Node(to)) if to != link.from => {
                    candidates[to].push((link.from, i, Want::ChallengeNode));
                }
                (EdgeKind::Challenge, Target::Link(target)) => {
                    // The end the challenged link places: what challenges
                    // for a challenge, the premise or context otherwise.
                    let challenged = &links[target];
                    let anchor = match (kind(challenged), challenged.to) {
                        (EdgeKind::Challenge, _) => challenged.from,
                        (_, Target::Node(node)) => node,
                        (_, Target::Link(_)) => continue,
                    };
                    if anchor != link.from {
                        candidates[anchor].push((link.from, i, Want::ChallengeLink(target)));
                    }
                }
                _ => {}
            }
        }
        for (i, link) in links.iter().enumerate() {
            if let (EdgeKind::Neutral, Target::Node(to)) = (kind(link), link.to) {
                if to != link.from {
                    candidates[link.from].push((to, i, Want::Below));
                }
            }
        }
        // A node supported from more than one parent hangs from one a row
        // above it, so it sits below every node it supports. The lines from
        // its other parents are drawn all the same, routed around the nodes.
        let neutral: Vec<bool> = links
            .iter()
            .map(|link| kind(link) == EdgeKind::Neutral)
            .collect();
        let preferred = deepest_parents(count, &candidates, &neutral);
        for list in &mut candidates {
            list.retain(|&(child, link, want)| {
                !matches!(want, Want::Below) || preferred[child] == Some(link)
            });
        }
        let mut has_incoming = vec![false; count];
        for (child, _, _) in candidates.iter().flatten() {
            has_incoming[*child] = true;
        }

        let mut tree = Tree {
            parent: vec![None; count],
            below: vec![Vec::new(); count],
            lanes: vec![[Vec::new(), Vec::new()]; count],
            necks: vec![[Vec::new(), Vec::new()]; count],
            beside: vec![Vec::new(); count],
            challenged: vec![false; count],
            roots: Vec::new(),
            level: vec![None; count],
        };
        // The side with fewer on it; the right when they are level.
        let fewer = |sides: &[Vec<usize>; 2]| {
            if sides[0].len() < sides[1].len() {
                Side::Left
            } else {
                Side::Right
            }
        };
        let mut placed = vec![false; count];
        // Roots: nothing reaches them, in document order; then, for a cycle
        // nothing outside reaches, its first node that is not merely attached
        // as context, which its parent's turn places beside it.
        let first_roots: Vec<usize> = (0..count).filter(|n| !has_incoming[*n]).collect();
        let cycles: Vec<usize> = (0..count).filter(|n| !attached(*n)).collect();
        let rest: Vec<usize> = (0..count).collect();
        for root in first_roots.into_iter().chain(cycles).chain(rest) {
            if placed[root] {
                continue;
            }
            placed[root] = true;
            tree.roots.push(root);
            tree.level[root] = Some(0);
            // Depth first, keeping edge order.
            let mut stack = vec![root];
            while let Some(node) = stack.pop() {
                let slot = tree.parent[node].map(|(_, _, slot)| slot);
                let incoming = tree.parent[node].map(|(_, link, _)| link);
                // A node beside another keeps what is beside it on its far
                // side, and what challenges it below, so the space between
                // the two stays clear for the line that joins them.
                let outward = match slot {
                    Some(Slot::Lane(side) | Slot::Neck(side)) => Some(side),
                    _ => None,
                };
                let mut next = Vec::new();
                for &(child, link, want) in &candidates[node] {
                    if placed[child] {
                        continue;
                    }
                    placed[child] = true;
                    let lane = outward.unwrap_or_else(|| fewer(&tree.lanes[node]));
                    let challenges_incoming =
                        matches!(want, Want::ChallengeLink(target) if incoming == Some(target));
                    let slot = match want {
                        Want::Below => Slot::Below,
                        Want::Beside => Slot::Lane(lane),
                        Want::ChallengeNode | Want::ChallengeLink(_) if outward.is_some() => {
                            Slot::Below
                        }
                        Want::ChallengeLink(_) if challenges_incoming => {
                            Slot::Neck(fewer(&tree.necks[node]))
                        }
                        Want::ChallengeNode | Want::ChallengeLink(_) => Slot::Lane(lane),
                    };
                    if challenges_incoming {
                        tree.challenged[node] = true;
                    }
                    tree.parent[child] = Some((node, link, slot));
                    match slot {
                        Slot::Below => {
                            // What challenges the line into a node in a
                            // right-hand lane goes first, nearest that line.
                            if challenges_incoming && outward == Some(Side::Right) {
                                tree.below[node].insert(0, child);
                            } else {
                                tree.below[node].push(child);
                            }
                            tree.level[child] = tree.level[node].map(|level| level + 1);
                        }
                        Slot::Lane(side) => {
                            tree.lanes[node][side.index()].push(child);
                            tree.beside[node].push(child);
                        }
                        Slot::Neck(side) => {
                            tree.necks[node][side.index()].push(child);
                            tree.beside[node].push(child);
                        }
                    }
                    next.push(child);
                }
                stack.extend(next.into_iter().rev());
            }
        }
        tree
    }
}

/// For each node, the support link it hangs from: one from a parent a level
/// above it, the first in link order. A level is the longest chain of
/// support down from a node nothing supports. A cycle is broken where a
/// search depth first, from those nodes and then the rest in order, first
/// comes back to a node it is still inside: that link joins no level, and
/// places nothing, but it is still drawn.
///
/// A link drawn neutral (`neutral`, by link) counts only for a node that no
/// live support or context reaches: it places only what nothing else has,
/// so it neither sets a node's level nor takes it from its real parent.
fn deepest_parents(
    count: usize,
    candidates: &[Vec<(usize, usize, Want)>],
    neutral: &[bool],
) -> Vec<Option<usize>> {
    let mut live = vec![false; count];
    for &(child, link, want) in candidates.iter().flatten() {
        if matches!(want, Want::Below) && !neutral[link] {
            live[child] = true;
        }
    }
    let below: Vec<Vec<(usize, usize)>> = candidates
        .iter()
        .map(|list| {
            list.iter()
                .filter(|&&(child, link, want)| {
                    matches!(want, Want::Below) && !(neutral[link] && live[child])
                })
                .map(|&(child, link, _)| (child, link))
                .collect()
        })
        .collect();
    let mut supported = vec![false; count];
    for &(child, _) in below.iter().flatten() {
        supported[child] = true;
    }

    #[derive(Clone, Copy, PartialEq)]
    enum Seen {
        Not,
        Inside,
        Done,
    }
    let mut seen = vec![Seen::Not; count];
    let mut back = HashSet::new();
    let starts = (0..count).filter(|&n| !supported[n]).chain(0..count);
    for start in starts {
        if seen[start] != Seen::Not {
            continue;
        }
        seen[start] = Seen::Inside;
        let mut stack = vec![(start, 0usize)];
        while let Some(top) = stack.last_mut() {
            let node = top.0;
            let Some(&(child, link)) = below[node].get(top.1) else {
                seen[node] = Seen::Done;
                stack.pop();
                continue;
            };
            top.1 += 1;
            match seen[child] {
                Seen::Not => {
                    seen[child] = Seen::Inside;
                    stack.push((child, 0));
                }
                Seen::Inside => {
                    back.insert(link);
                }
                Seen::Done => {}
            }
        }
    }

    let mut waiting = vec![0usize; count];
    for &(child, link) in below.iter().flatten() {
        if !back.contains(&link) {
            waiting[child] += 1;
        }
    }
    let mut level = vec![0usize; count];
    let mut ready: VecDeque<usize> = (0..count).filter(|&n| waiting[n] == 0).collect();
    while let Some(node) = ready.pop_front() {
        for &(child, link) in &below[node] {
            if back.contains(&link) {
                continue;
            }
            level[child] = level[child].max(level[node] + 1);
            waiting[child] -= 1;
            if waiting[child] == 0 {
                ready.push_back(child);
            }
        }
    }

    let mut preferred: Vec<Option<usize>> = vec![None; count];
    for (parent, list) in below.iter().enumerate() {
        for &(child, link) in list {
            if back.contains(&link) || level[parent] + 1 != level[child] {
                continue;
            }
            if preferred[child].is_none_or(|first| link < first) {
                preferred[child] = Some(link);
            }
        }
    }
    preferred
}

// ===== Placing =====

/// How far something reaches from a node's centre.
#[derive(Clone, Copy, Debug, Default)]
struct Extent {
    left: f32,
    right: f32,
    up: f32,
    down: f32,
}

/// Where the nodes are.
struct Placed {
    /// The centre of each node's shape.
    centres: Vec<Point>,
    /// For each node, the top of the clear band between what is beside it
    /// and the row below it, which is `V_GAP` tall. The lines to that row
    /// bend inside it.
    band_top: Vec<f32>,
    /// For each node, the room for labels left above its row, below the
    /// band the lines into it bend in (#818): nothing for most.
    label_room: Vec<f32>,
    /// The trees on each shelf, by their roots' order.
    shelves: Vec<Vec<usize>>,
}

/// `room` is what the labels of the balls on the lines into the nodes need
/// (E13); nothing for most. `label_room` is, for each node, the room left
/// between the band under it and the row of its children, where the lines
/// into that row run straight down, for the labels of the marks on them
/// that found no clear place in the band (#818); nothing for most. Rows
/// line up across a shelf, so a row of the shelf takes the most any node a
/// row above it asks for. `shelves`, where given, are the trees on each
/// shelf as a layout without that room put them: the room moves no tree to
/// another shelf.
fn place(
    tree: &Tree,
    sized: &[Sized],
    room: &BallRoom,
    label_room: &[f32],
    shelves: Option<Vec<Vec<usize>>>,
) -> Placed {
    let count = sized.len();
    // What a node itself reaches, decorators included.
    let own = |n: usize| {
        let (rect, footprint) = (sized[n].shape.rect, sized[n].footprint);
        Extent {
            left: rect.width / 2.0 - footprint.x,
            right: footprint.right() - rect.width / 2.0,
            up: rect.height / 2.0 - footprint.y,
            down: footprint.bottom() - rect.height / 2.0,
        }
    };
    let children = |n: usize| {
        let sides = tree.necks[n].iter().chain(&tree.lanes[n]);
        sides.flatten().chain(&tree.below[n]).copied()
    };

    // Parents before children, and the root each node's tree grows from.
    let mut order = Vec::with_capacity(count);
    let mut tree_of = vec![0usize; count];
    for (t, &root) in tree.roots.iter().enumerate() {
        let mut stack = vec![root];
        while let Some(node) = stack.pop() {
            order.push(node);
            tree_of[node] = t;
            stack.extend(children(node));
        }
    }

    // Children first: what each node's subtree reaches, and where each child
    // sits from its parent's centre.
    let mut reach = vec![Extent::default(); count];
    let mut cluster_down = vec![0.0f32; count];
    let mut offset = vec![Point { x: 0.0, y: 0.0 }; count];
    for &node in order.iter().rev() {
        let me = own(node);
        // The node and its lanes. A lane's first node is level with it, and
        // the rest go down from there, their near sides in line.
        let mut cluster = me;
        for side in [Side::Left, Side::Right] {
            let lane = &tree.lanes[node][side.index()];
            let gap = if lane.iter().any(|&item| tree.challenged[item]) {
                CHALLENGED_GAP
            } else {
                SIDE_GAP
            };
            let gap = lane.iter().fold(gap, |gap, &item| gap.max(room.lane[item]));
            let edge = match side {
                Side::Left => me.left,
                Side::Right => me.right,
            };
            let mut y = 0.0;
            let mut previous: Option<usize> = None;
            for &item in lane {
                let inside = reach[item];
                if let Some(previous) = previous {
                    y += reach[previous].down + STACK_GAP + inside.up;
                }
                previous = Some(item);
                let (near, far) = match side {
                    Side::Left => (inside.right, inside.left),
                    Side::Right => (inside.left, inside.right),
                };
                offset[item] = Point {
                    x: side.sign() * (edge + gap + near),
                    y,
                };
                let out = edge + gap + near + far;
                match side {
                    Side::Left => cluster.left = cluster.left.max(out),
                    Side::Right => cluster.right = cluster.right.max(out),
                }
                cluster.up = cluster.up.max(inside.up - y);
                cluster.down = cluster.down.max(y + inside.down);
            }
        }
        cluster_down[node] = cluster.down;

        // Above them, what challenges the line into the node: beside that
        // line, from the node up.
        let mut all = cluster;
        for side in [Side::Left, Side::Right] {
            let neck = &tree.necks[node][side.index()];
            let gap = if neck.iter().any(|&item| tree.challenged[item]) {
                CHALLENGED_GAP
            } else {
                SIDE_GAP
            };
            let mut top = cluster.up + NECK_GAP - STACK_GAP;
            for &item in neck {
                let inside = reach[item];
                let (near, far) = match side {
                    Side::Left => (inside.right, inside.left),
                    Side::Right => (inside.left, inside.right),
                };
                top += STACK_GAP + inside.down;
                offset[item] = Point {
                    x: side.sign() * (gap + near),
                    y: -top,
                };
                top += inside.up;
                let out = gap + near + far;
                match side {
                    Side::Left => all.left = all.left.max(out),
                    Side::Right => all.right = all.right.max(out),
                }
                all.up = all.up.max(top);
            }
        }

        // Below them, the row of children, centred under the node. A ball's
        // label beside the line into a child lies on one side or the other
        // of it, by where the line comes from: the row keeps room for it on
        // both, so it reaches no neighbour.
        let row = &tree.below[node];
        if let (Some(&first), Some(&last)) = (row.first(), row.last()) {
            let left = |child: usize| reach[child].left.max(room.row[child]);
            let right = |child: usize| reach[child].right.max(room.row[child]);
            let mut xs = Vec::with_capacity(row.len());
            let mut x = 0.0;
            for (k, &child) in row.iter().enumerate() {
                if k > 0 {
                    x += right(row[k - 1]) + H_GAP + left(child);
                }
                xs.push(x);
            }
            let mut shift = -x / 2.0;
            // Under a node that is beside another, the row stays off the
            // space between the two.
            let row_left = shift - left(first);
            let row_right = x + shift + right(last);
            match tree.parent[node].map(|(_, _, slot)| slot) {
                Some(Slot::Lane(Side::Right) | Slot::Neck(Side::Right)) if row_left < -me.left => {
                    shift += -me.left - row_left;
                }
                Some(Slot::Lane(Side::Left) | Slot::Neck(Side::Left)) if row_right > me.right => {
                    shift -= row_right - me.right;
                }
                _ => {}
            }
            let row_up = row.iter().map(|&c| reach[c].up).fold(0.0, f32::max);
            let row_down = row.iter().map(|&c| reach[c].down).fold(0.0, f32::max);
            let y = cluster.down + V_GAP + label_room[node] + row_up;
            for (&child, x) in row.iter().zip(&xs) {
                offset[child] = Point { x: x + shift, y };
            }
            all.left = all.left.max(left(first) - shift);
            all.right = all.right.max(x + shift + right(last));
            all.down = all.down.max(y + row_down);
        }
        reach[node] = all;
    }

    // The roots' trees side by side, in shelves: a case of many trees would
    // otherwise be one strip, too wide to see whole. A shelf is about as wide
    // as the trees' area at a screen's proportions, never narrower than the
    // widest tree or than `SHELF_WIDTH`, so a few trees stay in one row. The
    // roots keep their order, left to right and then down.
    let widths: Vec<f32> = tree
        .roots
        .iter()
        .map(|&root| reach[root].left + reach[root].right)
        .collect();
    let shelves = shelves.unwrap_or_else(|| {
        let area: f32 = tree
            .roots
            .iter()
            .zip(&widths)
            .map(|(&root, width)| (width + H_GAP) * (reach[root].up + reach[root].down + V_GAP))
            .sum();
        let widest = widths.iter().copied().fold(0.0, f32::max);
        let limit = widest.max((area * SHELF_ASPECT).sqrt()).max(SHELF_WIDTH);
        let mut shelves: Vec<Vec<usize>> = Vec::new();
        let mut used = f32::INFINITY;
        for (t, width) in widths.iter().enumerate() {
            if used + H_GAP + width > limit {
                shelves.push(Vec::new());
                used = -H_GAP;
            }
            used += H_GAP + width;
            if let Some(shelf) = shelves.last_mut() {
                shelf.push(t);
            }
        }
        shelves
    });
    let mut shelf_of = vec![0usize; tree.roots.len()];
    for (s, shelf) in shelves.iter().enumerate() {
        for &t in shelf {
            shelf_of[t] = s;
        }
    }

    let mut centres = vec![Point { x: 0.0, y: 0.0 }; count];
    let mut band_top = vec![0.0f32; count];
    // The room above each node's row: its parent's, or its row's; none
    // above a node beside another.
    let mut room_above: Vec<f32> = (0..count)
        .map(|node| match tree.parent[node] {
            Some((parent, _, Slot::Below)) => label_room[parent],
            _ => 0.0,
        })
        .collect();
    let mut top = MARGIN;
    for (s, shelf) in shelves.iter().enumerate() {
        let mine = |node: &usize| shelf_of[tree_of[*node]] == s;
        // The rows that line up across the shelf: each as tall as its
        // tallest node with what is beside it.
        let rows = order
            .iter()
            .filter(|node| mine(node))
            .filter_map(|&node| tree.level[node])
            .max()
            .map_or(0, |level| level + 1);
        let mut row_up = vec![0.0f32; rows];
        let mut row_down = vec![0.0f32; rows];
        let mut row_room = vec![0.0f32; rows];
        for &node in order.iter().filter(|node| mine(node)) {
            if let Some(level) = tree.level[node] {
                row_up[level] = row_up[level].max(reach[node].up);
                row_down[level] = row_down[level].max(cluster_down[node]);
                row_room[level] = row_room[level].max(room_above[node]);
            }
        }
        let mut row_y = vec![0.0f32; rows];
        let mut y = top;
        for level in 0..rows {
            row_y[level] = y + row_room[level] + row_up[level];
            y = row_y[level] + row_down[level] + V_GAP;
        }

        let mut x = MARGIN;
        for &t in shelf {
            let root = tree.roots[t];
            centres[root] = Point {
                x: x + reach[root].left,
                y: 0.0,
            };
            x += widths[t] + H_GAP;
        }
        let mut bottom = top;
        for &node in order.iter().filter(|node| mine(node)) {
            if let Some((parent, _, _)) = tree.parent[node] {
                centres[node] = Point {
                    x: centres[parent].x + offset[node].x,
                    y: centres[parent].y + offset[node].y,
                };
            }
            match tree.level[node] {
                Some(level) => {
                    centres[node].y = row_y[level];
                    band_top[node] = row_y[level] + row_down[level];
                    room_above[node] = row_room[level];
                }
                None => band_top[node] = centres[node].y + cluster_down[node],
            }
            bottom = bottom.max(centres[node].y + own(node).down);
        }
        top = bottom + SHELF_GAP;
    }
    Placed {
        centres,
        band_top,
        label_room: room_above,
        shelves,
    }
}

// ===== Edges =====

/// How a link's line runs.
#[derive(Clone, Copy, Debug)]
enum Route {
    /// From a node to itself.
    Loop,
    /// Between a node and one in the row below it.
    Vertical {
        top: usize,
        bottom: usize,
        tip_at_top: bool,
    },
    /// Between a node and one in its lane.
    Lane {
        host: usize,
        item: usize,
        side: Side,
        tip_at_host: bool,
    },
    /// From a node in a neck to the line that comes down into `host`.
    Neck {
        from: usize,
        host: usize,
        side: Side,
    },
    /// From a node below `anchor` up to the line that joins `anchor` to what
    /// it is beside.
    Elbow { from: usize, anchor: usize },
    /// Straight, for an edge that placed nothing.
    Straight,
}

/// Whether the tree placed the line: everything but a line it left to route.
fn placed(route: Route) -> bool {
    !matches!(route, Route::Straight)
}

fn route(view: &View, links: &[Link], tree: &Tree, i: usize) -> Route {
    let link = &links[i];
    let placed_by_this = |node: usize| tree.parent[node].filter(|&(_, by, _)| by == i);
    match (view.edges[link.edge].kind, link.to) {
        (_, Target::Node(to)) if to == link.from => Route::Loop,
        (EdgeKind::Challenge, Target::Node(_)) => match placed_by_this(link.from) {
            Some((host, _, Slot::Lane(side))) => Route::Lane {
                host,
                item: link.from,
                side,
                tip_at_host: true,
            },
            Some((host, _, Slot::Below)) => Route::Vertical {
                top: host,
                bottom: link.from,
                tip_at_top: true,
            },
            _ => Route::Straight,
        },
        (EdgeKind::Challenge, Target::Link(target)) => match placed_by_this(link.from) {
            Some((host, _, slot)) if tree.parent[host].is_some_and(|(_, by, _)| by == target) => {
                match slot {
                    Slot::Neck(side) => Route::Neck {
                        from: link.from,
                        host,
                        side,
                    },
                    Slot::Below => Route::Elbow {
                        from: link.from,
                        anchor: host,
                    },
                    Slot::Lane(_) => Route::Straight,
                }
            }
            _ => Route::Straight,
        },
        (_, Target::Node(to)) => match placed_by_this(to) {
            Some((_, _, Slot::Below)) => Route::Vertical {
                top: link.from,
                bottom: to,
                tip_at_top: false,
            },
            Some((_, _, Slot::Lane(side))) => Route::Lane {
                host: link.from,
                item: to,
                side,
                tip_at_host: false,
            },
            _ => Route::Straight,
        },
        (_, Target::Link(_)) => Route::Straight,
    }
}

/// A cubic curve from `a` to `b` as points after `a`, `b` included.
pub(crate) fn curve(a: Point, c1: Point, c2: Point, b: Point, out: &mut Vec<Point>) {
    for step in 1..=CURVE_STEPS {
        let t = step as f32 / CURVE_STEPS as f32;
        let u = 1.0 - t;
        let (w0, w1, w2, w3) = (u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t);
        out.push(Point {
            x: w0 * a.x + w1 * c1.x + w2 * c2.x + w3 * b.x,
            y: w0 * a.y + w1 * c1.y + w2 * c2.y + w3 * b.y,
        });
    }
}

/// The line from `top` down to `bottom`, in the row below it: straight down
/// to the band between the rows, across inside it, and straight down again,
/// for at least `run` into `bottom`.
fn vertical_path(top: &DiagramNode, bottom: &DiagramNode, band_top: f32, run: f32) -> Vec<Point> {
    let a = below_mark(top, top.shape.outline_point(0.0, 1.0));
    let b = bottom.shape.outline_point(0.0, -1.0);
    let y1 = band_top.max(a.y + ARROW_RUN);
    let y2 = (band_top + V_GAP).min(b.y - run);
    if (a.x - b.x).abs() < 0.5 || y2 - y1 < 1.0 {
        return vec![a, b];
    }
    let middle = (y1 + y2) / 2.0;
    let start = Point { x: a.x, y: y1 };
    let mut path = vec![a, start];
    curve(
        start,
        Point { x: a.x, y: middle },
        Point { x: b.x, y: middle },
        Point { x: b.x, y: y2 },
        &mut path,
    );
    path.push(b);
    path
}

/// The line from `host` out to `item` in its lane: level when the two are,
/// and otherwise leaving the host's side as near the item's height as the
/// side reaches.
fn lane_path(
    host: &DiagramNode,
    item: &DiagramNode,
    side: Side,
    tip_at_host: bool,
    run: f32,
) -> Vec<Point> {
    let rect = host.shape.rect;
    let pad = LANE_PAD.min(rect.height / 2.0);
    let y = item
        .shape
        .rect
        .centre()
        .y
        .clamp(rect.y + pad, rect.bottom() - pad);
    let on_host = host
        .shape
        .outline_point(side.sign() * rect.width / 2.0, y - rect.centre().y);
    let on_item = item.shape.outline_point(-side.sign(), 0.0);
    if (on_host.y - on_item.y).abs() < 0.5 {
        return vec![on_host, on_item];
    }
    // The arrowhead's end runs level.
    let (a, b) = if tip_at_host {
        let a = Point {
            x: on_host.x + side.sign() * run,
            y: on_host.y,
        };
        (a, on_item)
    } else {
        let b = Point {
            x: on_item.x - side.sign() * run,
            y: on_item.y,
        };
        (on_host, b)
    };
    let middle = (a.x + b.x) / 2.0;
    let mut path = vec![on_host];
    if tip_at_host {
        path.push(a);
    }
    curve(
        a,
        Point { x: middle, y: a.y },
        Point { x: middle, y: b.y },
        b,
        &mut path,
    );
    if !tip_at_host {
        path.push(on_item);
    }
    path
}

/// The point halfway along a line.
fn midpoint(path: &[Point]) -> Point {
    let length = |a: Point, b: Point| (b.x - a.x).hypot(b.y - a.y);
    let total: f32 = path.windows(2).map(|pair| length(pair[0], pair[1])).sum();
    let mut left = total / 2.0;
    for pair in path.windows(2) {
        let segment = length(pair[0], pair[1]);
        if segment >= left && segment > 0.0 {
            let t = left / segment;
            return Point {
                x: pair[0].x + (pair[1].x - pair[0].x) * t,
                y: pair[0].y + (pair[1].y - pair[0].y) * t,
            };
        }
        left -= segment;
    }
    path.last().copied().unwrap_or(Point { x: 0.0, y: 0.0 })
}

/// Straight from `from`'s outline to `aim`.
fn straight_path(from: &DiagramNode, aim: Point) -> Vec<Point> {
    let centre = from.shape.rect.centre();
    vec![
        off_mark(
            from,
            from.shape.outline_point(aim.x - centre.x, aim.y - centre.y),
        ),
        aim,
    ]
}

/// The straight line from `from` to `to`, for a line the router found no
/// way for: from outline to outline, each end on the lower half below a
/// mark moved to its lower edge.
fn fallback_path(from: &DiagramNode, to: &DiagramNode) -> Vec<Point> {
    let (a, b) = (from.shape.rect.centre(), to.shape.rect.centre());
    vec![
        off_mark(from, from.shape.outline_point(b.x - a.x, b.y - a.y)),
        off_mark(to, to.shape.outline_point(a.x - b.x, a.y - b.y)),
    ]
}

/// `at`, on `node`'s outline, moved to the lower edge of a mark at the
/// bottom centre when it is on the lower half of the shape and the mark
/// covers it: what [`below_mark`] does for a port that leaves downwards.
fn off_mark(node: &DiagramNode, at: Point) -> Point {
    if at.y > node.shape.rect.centre().y {
        below_mark(node, at)
    } else {
        at
    }
}

/// The ports a routed line may leave `from` by and enter `to` by, for an
/// edge of `kind`: support leaves below and enters above, context leaves and
/// enters a side, a challenge any side. Each port has a cost, so the router
/// takes the usual one unless it is blocked or much longer. A line that
/// enters the top of a node another line already enters there is moved
/// aside, and a context line into a node another context line already
/// enters is moved up or down its side (SP10), so the two arrowheads stay
/// apart. `used` counts, for each node, the lines into the left and the
/// right of its top, and the context lines into each of its sides
/// (`ENTERS`): those the caller counts once a route has chosen its side.
fn ports(
    kind: EdgeKind,
    from: &DiagramNode,
    to: &DiagramNode,
    used: &mut HashMap<String, Used>,
) -> (Vec<Port>, Vec<Port>) {
    let port = |node: &DiagramNode, out: Dir, offset: f32, cost: f32| {
        below_marks(
            node,
            route::port(&node.shape, node.bounds, out, offset, cost),
        )
    };
    let sides = |node: &DiagramNode, cost: f32| {
        [
            port(node, Dir::Left, 0.0, cost),
            port(node, Dir::Right, 0.0, cost),
        ]
    };
    match kind {
        EdgeKind::SupportedBy | EdgeKind::Neutral => {
            // Beside the middle of the top, on the side the line comes from.
            let right = from.shape.rect.centre().x >= to.shape.rect.centre().x;
            let used = used.entry(to.id.clone()).or_insert([0; 6]);
            let n = used[usize::from(right)];
            used[usize::from(right)] += 1;
            // Seven points on each side, the first three as before, so that
            // an arrowhead lands on another only past seven lines.
            let offset = [0.28, 0.4, 0.16, 0.46, 0.34, 0.22, 0.1][n % 7] * to.shape.rect.width;
            let offset = if right { offset } else { -offset };
            let mut starts = vec![port(from, Dir::Down, 0.0, 0.0)];
            starts.extend(sides(from, 160.0));
            let mut ends = vec![port(to, Dir::Up, offset, 0.0)];
            ends.extend(sides(to, 80.0));
            ends.push(port(to, Dir::Down, 0.0, 200.0));
            (starts, ends)
        }
        EdgeKind::InContextOf => {
            let mut starts = sides(from, 0.0).to_vec();
            starts.push(port(from, Dir::Down, 0.0, 60.0));
            // Each side's first line at its middle, as ever; a context of
            // several nodes takes the next points along that side, above or
            // left of the middle first: a step of a fifth of the side, at
            // least 14 px so two arrowheads stay apart on a short node, and
            // never past 42% of it, so a point stays on an ellipse's steep
            // part. Past five on one side they repeat.
            let used = *used.entry(to.id.clone()).or_insert([0; 6]);
            let along = |side: usize, length: f32| {
                let near = (0.2 * length).max(14.0).min(0.42 * length);
                let far = (1.7 * near).min(0.42 * length);
                [0.0, -near, near, -far, far][used[side] % 5]
            };
            let (h, w) = (to.shape.rect.height, to.shape.rect.width);
            let ends = vec![
                port(to, Dir::Left, along(ENTERS[0], h), 0.0),
                port(to, Dir::Right, along(ENTERS[1], h), 0.0),
                port(to, Dir::Up, along(ENTERS[2], w), 40.0),
                port(to, Dir::Down, along(ENTERS[3], w), 40.0),
            ];
            (starts, ends)
        }
        EdgeKind::Challenge => {
            let all = |node: &DiagramNode| {
                let mut all = sides(node, 0.0).to_vec();
                all.extend([
                    port(node, Dir::Up, 0.0, 20.0),
                    port(node, Dir::Down, 0.0, 20.0),
                ]);
                all
            };
            (all(from), all(to))
        }
    }
}

/// A port below `node` that a mark at its bottom centre covers moves to the
/// mark's lower edge, so that a line leaving or entering there meets the
/// mark and does not cross it: an uninstantiated Goal's support leaves from
/// the triangle's base, a supported Goal's to be supported by contract
/// (AF-GSN-020) from its symbol's bottom.
fn below_marks(node: &DiagramNode, mut port: route::Port) -> route::Port {
    if port.out == Dir::Down {
        port.at = below_mark(node, port.at);
    }
    port
}

/// `at`, on the bottom of `node`'s shape, moved down to the lower edge of a
/// mark at the bottom centre that covers it.
fn below_mark(node: &DiagramNode, mut at: Point) -> Point {
    for decorator in &node.decorators {
        let (centre, half, diamond) = match *decorator {
            Decorator::Undeveloped { centre, half } => (centre, half, true),
            Decorator::Uninstantiated { centre, half } => (centre, half, false),
            Decorator::Contract { symbol, tabs } => {
                for part in [symbol, tabs[1]] {
                    if at.x >= part.x && at.x <= part.right() {
                        at.y = at.y.max(part.bottom());
                    }
                }
                continue;
            }
            Decorator::Letter { .. }
            | Decorator::Defeated { .. }
            | Decorator::ChoiceLabel { .. }
            | Decorator::Public { .. }
            | Decorator::OffDiagram { .. }
            | Decorator::Connector { .. } => {
                continue;
            }
        };
        let across = (at.x - centre.x).abs();
        if across <= half {
            let lowest = if diamond {
                centre.y + half - across
            } else {
                centre.y
            };
            at.y = at.y.max(lowest);
        }
    }
    at
}

/// What `ports` counts for each node: the lines into the left and the right
/// of its top, then the context lines into its left, right, top and bottom.
type Used = [usize; 6];

/// Where in [`Used`] the context lines into a left, right, top and bottom
/// side are counted.
const ENTERS: [usize; 4] = [2, 3, 4, 5];

/// The side of a node a line enters, from its last run: `ENTERS`' order.
fn side_entered(path: &[Point]) -> Option<usize> {
    let [.., a, b] = path else {
        return None;
    };
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    Some(if dx.abs() >= dy.abs() {
        if dx > 0.0 { 0 } else { 1 }
    } else if dy > 0.0 {
        2
    } else {
        3
    })
}

/// Every link's line, from where it leaves its `from` node to its tip.
/// `routes` is how each link's line runs. `keep_off` is where labels go in
/// the room made for them above a row (#818), each with the node its line
/// goes into: a routed line goes around it too where it can, but for the
/// area above the node it ends at.
#[allow(clippy::too_many_arguments)]
fn paths(
    view: &View,
    links: &[Link],
    tree: &Tree,
    routes: &[Route],
    nodes: &[DiagramNode],
    band_top: &[f32],
    keep_off: &[(usize, Rect)],
) -> Vec<Vec<Point>> {
    let mut paths: Vec<Option<Vec<Point>>> = vec![None; links.len()];
    // What a routed line goes around, and the runs of those already routed.
    let bounds: Vec<Rect> = nodes.iter().map(|node| node.bounds).collect();
    let obstacles = route::Obstacles::new(&bounds);
    // The nodes and the labels' areas that `keep` keeps.
    let labelled = |keep: &dyn Fn(&(usize, Rect)) -> bool| {
        let mut both = bounds.clone();
        both.extend(
            keep_off
                .iter()
                .filter(|area| keep(area))
                .map(|(_, area)| *area),
        );
        route::Obstacles::new(&both)
    };
    let around_labels = (!keep_off.is_empty()).then(|| labelled(&|_| true));
    let area = bounds
        .iter()
        .copied()
        .reduce(|a, b| a.union(&b))
        .unwrap_or(Rect {
            x: 0.0,
            y: 0.0,
            width: 0.0,
            height: 0.0,
        });
    // The columns under and over each node's middle, where its lines into
    // the rows below and above run: a routed line that ran down one would
    // be taken for that node's.
    let column = |x: f32, y: f32, height: f32| Rect {
        x: x - COLUMN,
        y,
        width: 2.0 * COLUMN,
        height,
    };
    let below: Vec<Rect> = nodes
        .iter()
        .map(|node| {
            let r = node.shape.rect;
            column(r.centre().x, r.bottom(), V_GAP + route::CLEARANCE_Y)
        })
        .collect();
    let above: Vec<Rect> = nodes
        .iter()
        .map(|node| {
            let r = node.shape.rect;
            column(r.centre().x, r.y - V_GAP, V_GAP)
        })
        .collect();
    // A line from a node keeps out of every column but the one under that
    // node, where its own lines leave.
    let zones = Zones::new(below, above);
    // Around the labels first, where there is room for them: a line into a
    // node with labels above it comes down to it between them. Failing
    // that, around all but those over where the line starts or ends;
    // failing that too, around the nodes only, as everywhere else.
    let routed =
        |from: usize, to: Option<usize>, starts: &[Port], ends: &[Port], runs: &mut Runs| {
            let Some(around_labels) = around_labels.as_ref() else {
                return route::route(from, starts, ends, &obstacles, &zones, area, runs);
            };
            let into = |(node, _): &(usize, Rect)| Some(*node) == to;
            let own = keep_off
                .iter()
                .any(into)
                .then(|| labelled(&|area| !into(area)));
            let found = route::route(
                from,
                starts,
                ends,
                own.as_ref().unwrap_or(around_labels),
                &zones,
                area,
                runs,
            );
            if found.is_some() {
                return found;
            }
            let at_port = |(_, area): &(usize, Rect)| {
                starts.iter().chain(ends).any(|port| {
                    let at = port.at;
                    at.x >= area.x - 1.0
                        && at.x <= area.right() + 1.0
                        && at.y >= area.y - 1.0
                        && at.y <= area.bottom() + 1.0
                })
            };
            keep_off
                .iter()
                .any(at_port)
                .then(|| labelled(&|area| !into(area) && !at_port(area)))
                .and_then(|labelled| {
                    route::route(from, starts, ends, &labelled, &zones, area, runs)
                })
                .or_else(|| route::route(from, starts, ends, &obstacles, &zones, area, runs))
        };
    let mut runs = Runs::default();
    let mut tops: HashMap<String, Used> = HashMap::new();
    // A context placed in a lane beside its node is entered by its line at
    // the middle of the side that faces the node: counted before any line
    // is routed, so none lands on it (SP10).
    for (child, placed) in tree.parent.iter().enumerate() {
        let Some((_, by, Slot::Lane(side))) = placed else {
            continue;
        };
        if view.edges[links[*by].edge].kind != EdgeKind::InContextOf {
            continue;
        }
        // In the lane on the right of its node, it is entered from the left.
        let enters = ENTERS[if *side == Side::Right { 0 } else { 1 }];
        tops.entry(nodes[child].id.clone()).or_insert([0; 6])[enters] += 1;
    }
    // A challenge of a relationship needs that relationship's line first.
    // Challenges that point at each other in a ring never get one, and the
    // last pass draws them at the node the other leaves.
    for last in [false, true] {
        loop {
            let mut progress = false;
            // The lines the tree placed first, so that every routed line
            // knows them and keeps off running along one.
            let order = (0..links.len())
                .filter(|&i| placed(routes[i]))
                .chain((0..links.len()).filter(|&i| !placed(routes[i])));
            for i in order {
                let link = &links[i];
                if paths[i].is_some() {
                    continue;
                }
                let from = &nodes[link.from];
                let target_middle = match link.to {
                    Target::Node(_) => None,
                    Target::Link(target) => match &paths[target] {
                        Some(path) => Some(midpoint(path)),
                        None if last => Some(nodes[links[target].from].shape.rect.centre()),
                        None => continue,
                    },
                };
                let path = match (routes[i], link.to, target_middle) {
                    (Route::Loop, _, _) => {
                        // Out to the right and back.
                        let shape = from.shape;
                        let start = shape.outline_point(1.0, -0.5);
                        let end = shape.outline_point(1.0, 0.5);
                        let out = shape.rect.right().max(start.x) + LOOP;
                        vec![
                            start,
                            Point { x: out, y: start.y },
                            Point { x: out, y: end.y },
                            end,
                        ]
                    }
                    (
                        Route::Vertical {
                            top,
                            bottom,
                            tip_at_top,
                        },
                        _,
                        _,
                    ) => {
                        // A ball sits on the straight run into the lower
                        // node (E13).
                        let run = if !tip_at_top && view.edges[link.edge].multiplicity.is_some() {
                            BALL_RUN
                        } else {
                            ARROW_RUN
                        };
                        let mut path =
                            vertical_path(&nodes[top], &nodes[bottom], band_top[top], run);
                        if tip_at_top {
                            path.reverse();
                        }
                        path
                    }
                    (
                        Route::Lane {
                            host,
                            item,
                            side,
                            tip_at_host,
                        },
                        _,
                        _,
                    ) => {
                        let run = if view.edges[link.edge].multiplicity.is_some() {
                            BALL_RUN
                        } else {
                            ARROW_RUN
                        };
                        let mut path =
                            lane_path(&nodes[host], &nodes[item], side, tip_at_host, run);
                        if tip_at_host {
                            path.reverse();
                        }
                        path
                    }
                    (Route::Neck { from, host, side }, _, _) => {
                        let start = nodes[from].shape.outline_point(-side.sign(), 0.0);
                        let tip = Point {
                            x: nodes[host].shape.rect.centre().x,
                            y: start.y,
                        };
                        vec![start, tip]
                    }
                    (Route::Elbow { from, anchor }, _, Some(middle)) => {
                        // Up into the band under the anchor, across it, and
                        // up between the anchor and what it is beside.
                        let start = nodes[from].shape.outline_point(0.0, -1.0);
                        let y = band_top[anchor] + V_GAP / 2.0;
                        vec![
                            start,
                            Point { x: start.x, y },
                            Point { x: middle.x, y },
                            middle,
                        ]
                    }
                    (_, _, Some(middle)) => {
                        // A challenge of a line, placed by nothing: to the
                        // middle of that line, from whichever side is open.
                        let (starts, _) = ports(EdgeKind::Challenge, from, from, &mut tops);
                        let ends: Vec<Port> = [Dir::Up, Dir::Down, Dir::Left, Dir::Right]
                            .into_iter()
                            .map(|out| route::point_port(middle, out, 0.0))
                            .collect();
                        routed(link.from, None, &starts, &ends, &mut runs)
                            .unwrap_or_else(|| straight_path(from, middle))
                    }
                    (_, Target::Node(to), None) => {
                        // Placed nothing: a second parent, the line that
                        // closes a cycle, a context of two nodes. Routed
                        // around every node.
                        let kind = view.edges[link.edge].kind;
                        let (starts, ends) = ports(kind, from, &nodes[to], &mut tops);
                        let path = routed(link.from, Some(to), &starts, &ends, &mut runs)
                            .unwrap_or_else(|| fallback_path(from, &nodes[to]));
                        // The side it entered is taken: the next context
                        // line into it goes beside this one.
                        if let (EdgeKind::InContextOf, Some(side)) = (kind, side_entered(&path)) {
                            tops.entry(nodes[to].id.clone()).or_insert([0; 6])[ENTERS[side]] += 1;
                        }
                        path
                    }
                    (_, Target::Link(_), None) => continue,
                };
                if placed(routes[i]) {
                    runs.extend(&path, link.from);
                }
                paths[i] = Some(path);
                progress = true;
            }
            if !progress {
                break;
            }
        }
    }
    paths.into_iter().map(Option::unwrap_or_default).collect()
}

pub(crate) fn bounds_of(points: &[Point], head: &[Point; 3]) -> Rect {
    let points = points.iter().chain(head);
    let (mut x0, mut y0, mut x1, mut y1) = (
        f32::INFINITY,
        f32::INFINITY,
        f32::NEG_INFINITY,
        f32::NEG_INFINITY,
    );
    for point in points {
        x0 = x0.min(point.x);
        y0 = y0.min(point.y);
        x1 = x1.max(point.x);
        y1 = y1.max(point.y);
    }
    Rect {
        x: x0,
        y: y0,
        width: x1 - x0,
        height: y1 - y0,
    }
}

/// The edge drawn along `path`, which runs from the `from` node to the tip.
pub(crate) fn edge_geometry(
    edge: &af_gsn::view::Edge,
    mut path: Vec<Point>,
    placement: Placement,
    into_choice: bool,
) -> DiagramEdge {
    let (style, arrowhead) = match edge.kind {
        EdgeKind::SupportedBy if into_choice => (LineStyle::Solid, Arrowhead::None),
        EdgeKind::SupportedBy => (LineStyle::Solid, Arrowhead::Filled),
        EdgeKind::InContextOf => (LineStyle::Solid, Arrowhead::Hollow),
        EdgeKind::Challenge => (LineStyle::Dashed, Arrowhead::Open),
        EdgeKind::Neutral => (LineStyle::Dotted, Arrowhead::Open),
    };
    let origin = Point { x: 0.0, y: 0.0 };
    let tip = path.last().copied().unwrap_or(origin);
    let before = path.iter().rev().nth(1).copied().unwrap_or(tip);
    let (dx, dy) = (tip.x - before.x, tip.y - before.y);
    let length = dx.hypot(dy).max(f32::EPSILON);
    let direction = (dx / length, dy / length);
    let base = Point {
        x: tip.x - direction.0 * ARROW_LENGTH,
        y: tip.y - direction.1 * ARROW_LENGTH,
    };
    let (px, py) = (-direction.1, direction.0);
    let head = if arrowhead == Arrowhead::None {
        [tip, tip, tip]
    } else {
        [
            tip,
            Point {
                x: base.x + px * ARROW_HALF_WIDTH,
                y: base.y + py * ARROW_HALF_WIDTH,
            },
            Point {
                x: base.x - px * ARROW_HALF_WIDTH,
                y: base.y - py * ARROW_HALF_WIDTH,
            },
        ]
    };
    // The line stops at a closed arrowhead's base, so it does not show
    // through a hollow one; with none, it runs to the tip.
    if !matches!(arrowhead, Arrowhead::Open | Arrowhead::None) {
        if let Some(last) = path.last_mut() {
            *last = base;
        }
    }
    let bounds = bounds_of(&path, &head);
    DiagramEdge {
        relationship: edge.relationship.clone(),
        from: edge.from.clone(),
        to: edge.to.clone(),
        to_relationship: edge.to_relationship,
        kind: edge.kind,
        style,
        points: path,
        arrowhead,
        head,
        placement,
        acps: Vec::new(),
        multiplicity: None,
        cross: None,
        heads: Vec::new(),
        bounds,
    }
}

/// Half the side of an ACP's square.
pub(crate) const ACP_HALF: f32 = 5.0;
/// Between an ACP's square and its label.
pub(crate) const ACP_GAP: f32 = 4.0;

/// Around an ACP's label, kept clear of every line and node.
const ACP_CLEAR: f32 = 2.0;

/// How many steps along its line an ACP's square is moved each way, at
/// most, to find its label a clear place.
const ACP_STEPS: usize = 8;

/// How many steps along its line an ACP's square that another
/// relationship's line crosses where it is drawn is moved each way, at
/// most, to find a place on its own relationship's lines only (#809).
const ACP_ALONE_STEPS: usize = 24;

/// E11: each ACP on its relationship's first edge, halfway along its line,
/// with its label to the right; a second ACP of the same relationship below
/// the first. A label that would cross a line, or cover a node, a ball or
/// another ACP, goes where it does not (#754): beside the square on its
/// other side, above or below it, or at one of its corners, then with the
/// square moved along its line, a step at a time, towards the arrowhead
/// first. A square that another relationship's line crosses, as where lines
/// from one node share a stem, is moved along its line the same way, but
/// further (#809); where no place on its own relationship's lines only has
/// a clear label, it takes one whose label a line crosses, and only where
/// there is none either is it placed as before. After every place along
/// its line, a square goes on the straight run of its line down into a
/// node, below the band where the lines into a row bend, where the layout
/// makes room for its label when no other place is clear (#818). Returns
/// the indexes of the edges with a point whose label found no place clear
/// of the lines.
#[allow(clippy::too_many_arguments)]
fn place_acps(
    view: &View,
    nodes: &[DiagramNode],
    edges: &mut [DiagramEdge],
    around: &OnceCell<Around>,
    balls: &BallPlaces,
    stubs: bool,
    shaper: &Shaper<'_>,
    style: Style,
) -> Vec<usize> {
    let mut unplaced = Vec::new();
    if view.acps.is_empty() {
        return unplaced;
    }
    let (reach_up, _) = acp_label_reach(shaper, style);
    let slot = acp_slot(shaper, style);
    // Every line, as the check measures it: placing an ACP does not move
    // one. What each place is tested against, by where it is (#858).
    let around = around.get_or_init(|| Around::new(nodes, edges));
    let lines = &around.lines;
    let mut near = Nearby::new(around, edges, balls);
    // Each node by its id: the first drawn with it.
    let mut by_id: HashMap<&str, usize> = HashMap::new();
    for (at, node) in nodes.iter().enumerate() {
        by_id.entry(node.id.as_str()).or_insert(at);
    }
    let (size, line_height, font) = role_style(TextRole::Acp, style);
    let (ascent, descent) = shaper.ascent_descent();
    // How many ACPs each line carries: they are centred on its midpoint.
    let mut carried: HashMap<(&str, &str, &str), usize> = HashMap::new();
    for acp in &view.acps {
        *carried
            .entry((
                acp.relationship.as_str(),
                acp.from.as_str(),
                acp.to.as_str(),
            ))
            .or_default() += 1;
    }
    // The first edge of each relationship's line, by the line.
    let mut first: HashMap<(String, String, String), usize> = HashMap::new();
    for (index, edge) in edges.iter().enumerate() {
        first
            .entry((
                edge.relationship.clone(),
                edge.from.clone(),
                edge.to.clone(),
            ))
            .or_insert(index);
    }
    for acp in &view.acps {
        let count = carried
            .get(&(
                acp.relationship.as_str(),
                acp.from.as_str(),
                acp.to.as_str(),
            ))
            .copied()
            .unwrap_or(1) as f32;
        // On the relationship's first edge only (GSN v3 §1:5.3.3).
        let Some(&index) = first.get(&(acp.relationship.clone(), acp.from.clone(), acp.to.clone()))
        else {
            continue;
        };
        let edge = &edges[index];
        let row = edge.acps.len() as f32;
        // Beside a line that runs down, above one that runs across, so the
        // label never lies along the line; several are spaced along the
        // line around its midpoint, each on it.
        let offset = row - (count - 1.0) / 2.0;
        // Closer together on a line too short for them, kept off its ends.
        let length: f32 = edge
            .points
            .windows(2)
            .map(|pair| (pair[1].x - pair[0].x).hypot(pair[1].y - pair[0].y))
            .sum();
        let spacing = line_height.min(length / (count + 1.0));
        let (middle, across) = along(&edge.points, offset * spacing);
        let (middle_of_all, _) = along(&edge.points, 0.0);
        let centre = middle;
        let square = Rect {
            x: centre.x - ACP_HALF,
            y: centre.y - ACP_HALF,
            width: 2.0 * ACP_HALF,
            height: 2.0 * ACP_HALF,
        };
        let width = shaper.width(&acp.label, size, font);
        let (x, baseline) = if across {
            // Above the square, centred on it; a second ACP's label further
            // up. Between two nodes side by side, which a short line joins,
            // above both, which would cover it otherwise.
            let shape = |id: &str| by_id.get(id).map(|&at| nodes[at].shape.rect);
            let side_by_side = match (shape(&edge.from), shape(&edge.to)) {
                (Some(a), Some(b)) => a.y < b.y + b.height && b.y < a.y + a.height,
                _ => false,
            };
            let top = match (side_by_side, shape(&edge.from), shape(&edge.to)) {
                (true, Some(a), Some(b)) => a.y.min(b.y).min(middle.y - ACP_HALF),
                _ => middle.y - ACP_HALF,
            };
            (
                middle.x - width / 2.0,
                top - ACP_GAP - descent * size - row * line_height,
            )
        } else {
            // Centred on the square, as a line of a node is in its line
            // height; on a line too short for them, a line height apart.
            let label_y = middle_of_all.y + offset * line_height.max(spacing);
            let at = if spacing < line_height {
                label_y
            } else {
                centre.y
            };
            (
                square.x + square.width + ACP_GAP,
                at - (ascent + descent) * size / 2.0 + ascent * size,
            )
        };

        let label_at = |x: f32, baseline: f32| TextLine {
            text: acp.label.clone(),
            role: TextRole::Acp,
            x,
            baseline,
            width,
            size,
            weight: font.weight(),
        };
        // Beside a square, centred on it; above it, below it; and at its
        // corners: in this order.
        let around = |square: Rect| {
            let centre = square.centre();
            let beside = centre.y - (ascent + descent) * size / 2.0 + ascent * size;
            let above = square.y - ACP_GAP - descent * size;
            let below = square.bottom() + ACP_GAP + ascent * size;
            let right = square.right() + ACP_GAP;
            let left = square.x - ACP_GAP - width;
            let middle = centre.x - width / 2.0;
            [
                (right, beside),
                (left, beside),
                (middle, above),
                (middle, below),
                (right, above),
                (left, above),
                (right, below),
                (left, below),
            ]
            .map(|(x, baseline)| (label_at(x, baseline), true))
        };
        // Along the line, a step at a time each way, kept off the node it
        // leaves and off the arrowhead and ball at its end.
        let from_middle = offset * spacing;
        let reach = (
            length / 2.0 - ACP_HALF - ACP_GAP,
            length / 2.0 - BALL_RUN - ACP_HALF,
        );
        let points = &edge.points;
        // An open arrowhead's line runs on to its tip.
        let head = if edge.arrowhead == Arrowhead::Open {
            ARROW_LENGTH
        } else {
            0.0
        };
        // Each square with how many steps it is moved: where it is drawn,
        // then along its line.
        let squares: Vec<(usize, Rect)> = std::iter::once((0, square))
            .chain(
                (1..=ACP_ALONE_STEPS)
                    .flat_map(|step| {
                        let by = step as f32 * line_height;
                        [(step, from_middle + by), (step, from_middle - by)]
                    })
                    .filter(|(_, at)| *at <= reach.1 && *at >= -reach.0)
                    .map(|(step, at)| {
                        let (centre, _) = along(points, at);
                        let moved = Rect {
                            x: centre.x - ACP_HALF,
                            y: centre.y - ACP_HALF,
                            width: 2.0 * ACP_HALF,
                            height: 2.0 * ACP_HALF,
                        };
                        (step, moved)
                    }),
            )
            .collect();
        // Then on the straight run of the line down into its node, which
        // room above its row makes long enough for a label (#818): one slot
        // below another, down from where the run starts, the square above
        // the arrowhead. Tried only where no place along the line is clear.
        let run_squares: Vec<(usize, Rect)> = straight_end(points)
            .filter(|_| stubs)
            .into_iter()
            .flat_map(|(x, from, to)| {
                (0..)
                    .map(move |k| from + ACP_CLEAR + reach_up + k as f32 * slot)
                    .take_while(move |y| *y + ACP_HALF + ACP_GAP <= to - head)
                    .map(move |y| {
                        let moved = Rect {
                            x: x - ACP_HALF,
                            y: y - ACP_HALF,
                            width: 2.0 * ACP_HALF,
                            height: 2.0 * ACP_HALF,
                        };
                        (1, moved)
                    })
            })
            .collect();
        let preferred = label_at(x, baseline);
        let taken = Taken {
            nodes,
            edges,
            lines,
            balls,
            near: &near,
        };
        // A square another relationship's line crosses where it is drawn
        // is moved further than one moved only for its label (#809).
        let margin = Rect {
            x: square.x - ACP_CLEAR,
            y: square.y - ACP_CLEAR,
            width: square.width + 2.0 * ACP_CLEAR,
            height: square.height + 2.0 * ACP_CLEAR,
        };
        let steps = if taken.crossed_by_others(&margin, index) {
            ACP_ALONE_STEPS
        } else {
            ACP_STEPS
        };
        // The first square on its own relationship's lines only, with
        // [`ACP_CLEAR`] around it and then without, with a clear place for
        // its label. Failing that, the first on them only with a place for
        // its label that a line may cross but that covers no node or mark:
        // a square on lines it is not about would say it is about them, a
        // line under its label says nothing (#809). Failing that, as before
        // #809, the first square, crossed or not, a few steps at most from
        // where it is drawn, with a clear place for its label. Where it is
        // drawn, the label first where it is drawn too. Only where no place
        // along the line is clear, the straight run into its node, which
        // room above its row makes (#818).
        let place =
            |squares: &[(usize, Rect)], lines: SquareLines, steps: usize, clear_of_lines: bool| {
                squares
                    .iter()
                    .filter(|(step, _)| *step <= steps)
                    .filter(|(step, placed)| taken.square_clear(placed, index, *step > 0, lines))
                    .find_map(|&(step, placed)| {
                        let drawn = (step == 0).then(|| (preferred.clone(), false));
                        drawn
                            .into_iter()
                            .chain(around(placed))
                            .find(|(label, elsewhere)| {
                                taken.label_clear(label, *elsewhere, clear_of_lines)
                            })
                            .map(|(label, _)| (placed, label))
                    })
            };
        let clear = place(&squares, SquareLines::Alone(ACP_CLEAR), steps, true)
            .or_else(|| place(&squares, SquareLines::Alone(0.0), steps, true))
            .or_else(|| place(&run_squares, SquareLines::Alone(ACP_CLEAR), steps, true))
            .or_else(|| place(&run_squares, SquareLines::Alone(0.0), steps, true));
        let found = clear.is_some();
        let (square, label) = clear
            .or_else(|| place(&squares, SquareLines::Alone(0.0), steps, false))
            .or_else(|| place(&squares, SquareLines::Moved, ACP_STEPS, true))
            .unwrap_or((square, preferred));
        // Where no place was clear, room is asked for if a line crosses the
        // label, or another relationship's line the square, or the label is
        // over a node or a mark, as the check measures them: without the
        // margin kept around them here.
        let rough = label.rough_box();
        if !found
            && (taken.crossed(&rough, None)
                || taken.crossed_by_others(&square, index)
                || taken.covers_node(&rough)
                || taken.over_mark(&rough, false))
        {
            unplaced.push(index);
        }
        let drawn = Rect {
            x: label.x,
            y: label.baseline - ascent * size,
            width,
            height: (ascent + descent) * size,
        };
        let mark = AcpMark {
            claim: acp.claim.clone(),
            package: acp.package.clone(),
            square,
            label,
        };
        near.placed(&mark);
        let edge = &mut edges[index];
        edge.bounds = edge.bounds.union(&square).union(&drawn);
        edge.acps.push(mark);
    }
    unplaced
}

/// How far each arm of a defeated line's cross reaches from its centre,
/// along the line and across it: each stroke is `2√2` times this long, at
/// 45° to the line (DF4).
const CROSS_ARM: f32 = 5.0;
/// Around a line's cross, kept clear of every node, point, ball, other
/// cross and another relationship's line.
const CROSS_CLEAR: f32 = 2.0;
/// How many steps of [`CROSS_ARM`] along its line a cross is moved each
/// way, at most, to find a clear place.
const CROSS_STEPS: usize = 16;

/// DF4: GSN's defeated decorator on each defeated relationship's first
/// edge (Table 1:6-2), "a cross ('X') superimposed on a GSN relationship":
/// at the middle of its line, where a challenge of it points and its ACP
/// sits (E5, E11), or, where that is taken, the nearest place along the
/// line, a step at a time, towards the arrowhead first, that is clear of
/// every node, ACP's square and label, ball and its label, cross placed
/// before it and another relationship's line. Kept off the node the line
/// leaves and off the arrowhead and ball at its end. Where no place is
/// clear, at the middle.
fn place_crosses(view: &View, links: &[Link], nodes: &[DiagramNode], edges: &mut [DiagramEdge]) {
    if !view.edges.iter().any(|edge| edge.defeated) {
        return;
    }
    let lines: Vec<Vec<Point>> = edges.iter().map(crate::check::line).collect();
    let mut seen: HashSet<&str> = HashSet::new();
    for (index, link) in links.iter().enumerate() {
        let edge = &view.edges[link.edge];
        if !edge.defeated || !seen.insert(edge.relationship.as_str()) {
            continue;
        }
        let cross = cross_place(nodes, edges, &lines, index);
        let edge = &mut edges[index];
        edge.bounds = edge.bounds.union(&cross.bounds());
        edge.cross = Some(cross);
    }
}

/// Where the cross on `edges[own]` goes, as [`place_crosses`] says.
fn cross_place(
    nodes: &[DiagramNode],
    edges: &[DiagramEdge],
    lines: &[Vec<Point>],
    own: usize,
) -> Cross {
    let points = &edges[own].points;
    let length: f32 = points
        .windows(2)
        .map(|pair| (pair[1].x - pair[0].x).hypot(pair[1].y - pair[0].y))
        .sum();
    let back = length / 2.0 - CROSS_ARM - ACP_GAP;
    let on = length / 2.0 - BALL_RUN - CROSS_ARM;
    let relationship = &edges[own].relationship;
    let clear =
        |cross: &Cross| {
            let drawn = cross.bounds();
            let area = Rect {
                x: drawn.x - CROSS_CLEAR,
                y: drawn.y - CROSS_CLEAR,
                width: drawn.width + 2.0 * CROSS_CLEAR,
                height: drawn.height + 2.0 * CROSS_CLEAR,
            };
            !nodes.iter().any(|node| node.covered_by(&area))
                && !edges.iter().any(|edge| {
                    edge.acps.iter().any(|acp| {
                        area.overlaps(&acp.square) || area.overlaps(&acp.label.rough_box())
                    }) || edge.multiplicity.as_ref().is_some_and(|ball| {
                        area.overlaps(&Rect {
                            x: ball.centre.x - ball.radius,
                            y: ball.centre.y - ball.radius,
                            width: 2.0 * ball.radius,
                            height: 2.0 * ball.radius,
                        }) || ball
                            .label
                            .as_ref()
                            .is_some_and(|label| area.overlaps(&label.rough_box()))
                    }) || edge
                        .cross
                        .is_some_and(|other| area.overlaps(&other.bounds()))
                })
                && !edges.iter().zip(lines).any(|(edge, line)| {
                    edge.relationship != *relationship
                        && edge.bounds.overlaps(&area)
                        && crate::check::crosses(line, &area)
                })
        };
    std::iter::once(0.0)
        .chain((1..=CROSS_STEPS).flat_map(|step| {
            let by = step as f32 * CROSS_ARM;
            [by, -by]
        }))
        .filter(|at| *at <= on && *at >= -back)
        .map(|at| cross_at(points, at))
        .find(clear)
        .unwrap_or_else(|| cross_at(points, 0.0))
}

/// A cross centred `from_middle` along a line from its midpoint, each
/// stroke at 45° to the line there.
fn cross_at(points: &[Point], from_middle: f32) -> Cross {
    let (centre, _) = along(points, from_middle);
    let (before, _) = along(points, from_middle - 0.5);
    let (after, _) = along(points, from_middle + 0.5);
    let (dx, dy) = (after.x - before.x, after.y - before.y);
    let length = dx.hypot(dy);
    let (dx, dy) = if length > f32::EPSILON {
        (dx / length, dy / length)
    } else {
        (0.0, 1.0)
    };
    // Along plus across, and along minus across.
    let arms =
        [(dx - dy, dy + dx), (dx + dy, dy - dx)].map(|(x, y)| (x * CROSS_ARM, y * CROSS_ARM));
    Cross {
        strokes: arms.map(|(x, y)| {
            [
                Point {
                    x: centre.x - x,
                    y: centre.y - y,
                },
                Point {
                    x: centre.x + x,
                    y: centre.y + y,
                },
            ]
        }),
    }
}

/// The straight run a line ends with down into a node: its `x`, and where
/// the run starts and ends, top to bottom. None for a line that does not
/// end running down.
fn straight_end(points: &[Point]) -> Option<(f32, f32, f32)> {
    let end = *points.last()?;
    let mut from = end;
    for point in points.iter().rev().skip(1) {
        if (point.x - end.x).abs() > 0.01 || point.y > from.y {
            break;
        }
        from = *point;
    }
    (from.y < end.y).then_some((end.x, from.y, end.y))
}

/// Where the balls go, placed after the assurance claim points: each
/// circle, and both places of each label.
#[derive(Default)]
struct BallPlaces {
    circles: Vec<Rect>,
    labels: Vec<Rect>,
}

/// The places of the balls `place_balls` draws.
fn ball_places(
    view: &View,
    links: &[Link],
    nodes: &[DiagramNode],
    edges: &[DiagramEdge],
    shaper: &Shaper<'_>,
    style: Style,
) -> BallPlaces {
    let mut places = BallPlaces::default();
    if view.acps.is_empty() {
        return places;
    }
    let (size, _, font) = role_style(TextRole::Multiplicity, style);
    let (ascent, descent) = shaper.ascent_descent();
    for (link, edge) in links.iter().zip(edges) {
        if view.edges[link.edge].multiplicity.is_none() || edge.points.is_empty() {
            continue;
        }
        let line = ball_line(edge);
        places.circles.push(ball_circle(&line));
        if let Some(text) = ball_label(view, link.edge) {
            let width = shaper.width(&text, size, font);
            let sides = ball_label_sides(&line, width, (ascent + descent) * size);
            // And where it starts with a choice's label (#1193).
            let aligned: Vec<Rect> = choice_label_start(nodes, link.to)
                .map(|start| {
                    sides
                        .iter()
                        .filter_map(|side| aligned_with_choice(&line, side, start))
                        .collect()
                })
                .unwrap_or_default();
            // Each with the box the check measures, from its baseline.
            places
                .labels
                .extend(sides.into_iter().chain(aligned).map(|side| {
                    let baseline = side.y + ascent * size;
                    side.union(&Rect {
                        x: side.x,
                        y: baseline - size,
                        width: side.width,
                        height: size * 1.25,
                    })
                }));
        }
    }
    places
}

/// How an ACP's square is measured against the lines.
#[derive(Clone, Copy)]
enum SquareLines {
    /// On its own relationship's lines only, with this much around it clear
    /// of every other relationship's line, moved or not (#809).
    Alone(f32),
    /// As before #809: moved along its line, clear of every other line.
    Moved,
}

/// What an ACP's square and label keep clear of: the nodes, the lines
/// (`lines`, each edge's as [`crate::check`] measures it), the ACPs placed
/// before it and the balls placed after it.
struct Taken<'a> {
    nodes: &'a [DiagramNode],
    edges: &'a [DiagramEdge],
    lines: &'a [Vec<Point>],
    balls: &'a BallPlaces,
    /// All of them by where they are, the ACPs placed so far included.
    near: &'a Nearby<'a>,
}

impl Taken<'_> {
    /// Whether `area` covers an ACP placed before or a ball; `elsewhere`
    /// than where it is drawn, also either place of a ball's label.
    fn over_mark(&self, area: &Rect, elsewhere: bool) -> bool {
        #[cfg(test)]
        if scan::on() {
            return self.balls.circles.iter().any(|ball| area.overlaps(ball))
                || (elsewhere && self.balls.labels.iter().any(|label| area.overlaps(label)))
                || self.edges.iter().flat_map(|edge| &edge.acps).any(|acp| {
                    area.overlaps(&acp.square) || area.overlaps(&acp.label.rough_box())
                });
        }
        let near = self.near;
        near.circles
            .any(area, |at| area.overlaps(&self.balls.circles[at]))
            || (elsewhere
                && near
                    .labels
                    .any(area, |at| area.overlaps(&self.balls.labels[at])))
            || near.acps.any(area, |at| area.overlaps(&near.acp_boxes[at]))
    }

    /// Whether `area` covers a node.
    fn covers_node(&self, area: &Rect) -> bool {
        self.near
            .nodes
            .any(area, |at| self.nodes[at].covered_by(area))
    }

    /// Whether a line runs inside `area`: of every edge but `except`.
    fn crossed(&self, area: &Rect, except: Option<usize>) -> bool {
        self.near.lines.any(area, |index| {
            Some(index) != except
                && self.edges[index].bounds.overlaps(area)
                && crate::check::crosses(&self.lines[index], area)
        })
    }

    /// Whether a line runs inside `area` of another relationship than the
    /// one `edges[own]` draws, whose lines a point's square marks together
    /// where they share a stem (#809).
    fn crossed_by_others(&self, area: &Rect, own: usize) -> bool {
        let relationship = &self.edges[own].relationship;
        self.near.lines.any(area, |index| {
            let edge = &self.edges[index];
            edge.relationship != *relationship
                && edge.bounds.overlaps(area)
                && crate::check::crosses(&self.lines[index], area)
        })
    }

    /// Whether an ACP's label, with [`ACP_CLEAR`] around it, crosses no
    /// line, its own included, unless `clear_of_lines` is false, and covers
    /// no node; and, without it, no ACP or ball; put `elsewhere` than where
    /// it is drawn, nor where a ball's label may go.
    fn label_clear(&self, label: &TextLine, elsewhere: bool, clear_of_lines: bool) -> bool {
        let rough = label.rough_box();
        let area = Rect {
            x: rough.x - ACP_CLEAR,
            y: rough.y - ACP_CLEAR,
            width: rough.width + 2.0 * ACP_CLEAR,
            height: rough.height + 2.0 * ACP_CLEAR,
        };
        // The points placed before on the label's own box: a second
        // point's label a line height below the first's is clear of it.
        !self.covers_node(&area)
            && !self.over_mark(&rough, elsewhere)
            && !(clear_of_lines && self.crossed(&area, None))
    }

    /// Whether an ACP's square on the line of `edges[own]` covers no ACP
    /// placed before it or ball; `moved` along its line from where it is
    /// drawn, no node and no place of a ball's label either; and is clear
    /// of the lines as `lines` measures it. Where lines from one node share
    /// a stem, a square on it would mark them all (#809).
    fn square_clear(&self, square: &Rect, own: usize, moved: bool, lines: SquareLines) -> bool {
        !self.over_mark(square, moved)
            && (!moved || !self.covers_node(square))
            && match lines {
                SquareLines::Alone(margin) => {
                    let area = Rect {
                        x: square.x - margin,
                        y: square.y - margin,
                        width: square.width + 2.0 * margin,
                        height: square.height + 2.0 * margin,
                    };
                    !self.crossed_by_others(&area, own)
                }
                SquareLines::Moved => !moved || !self.crossed(square, Some(own)),
            }
    }
}

/// Boxes filed by where they are, so that a test of an area reads only the
/// items near it (#858). An item it does not give has a box that does not
/// meet the area, and a test that holds only where its item's box meets the
/// area does not hold for it: so a test over the items it gives answers as
/// one over every item, and every mark is placed where it was.
#[derive(Default)]
struct Near {
    index: Buckets,
    /// How many items were filed: their ids are `0..count`.
    count: usize,
    /// The ids a query gives, kept for the next.
    found: Cell<Vec<u32>>,
}

impl Near {
    fn of(boxes: impl IntoIterator<Item = Rect>) -> Self {
        let mut near = Near::default();
        for rect in boxes {
            near.push(route::corners(rect));
        }
        near
    }

    /// The next item, by its least and greatest corners.
    fn push(&mut self, corners: (Point, Point)) {
        self.index.insert(self.count, corners);
        self.count += 1;
    }

    /// Whether `test` holds for an item, by its id, of those whose boxes
    /// may meet `area`; in [`scan`], of every item.
    fn any(&self, area: &Rect, test: impl FnMut(usize) -> bool) -> bool {
        #[cfg(test)]
        if scan::on() {
            return (0..self.count).any(test);
        }
        let mut found = self.found.take();
        self.index.query(route::corners(*area), &mut found);
        let any = found.iter().map(|&id| id as usize).any(test);
        self.found.set(found);
        any
    }
}

/// The nodes, each by a box holding all that [`DiagramNode::covered_by`]
/// measures.
fn near_nodes(nodes: &[DiagramNode]) -> Near {
    Near::of(nodes.iter().map(|node| {
        node.shape
            .tabs()
            .iter()
            .fold(node.bounds.union(&node.shape.rect), |all, tab| {
                all.union(tab)
            })
    }))
}

/// The lines, each straight run filed by its box: a line runs inside an
/// area ([`crate::check::crosses`]) only where one of its runs' boxes meets
/// it.
struct NearLines {
    runs: Near,
    /// The line each run is of, in order.
    line: Vec<usize>,
    /// How many lines.
    count: usize,
}

impl NearLines {
    fn of<'p>(lines: impl IntoIterator<Item = &'p [Point]>) -> Self {
        let mut near = NearLines {
            runs: Near::default(),
            line: Vec::new(),
            count: 0,
        };
        for (index, line) in lines.into_iter().enumerate() {
            for pair in line.windows(2) {
                near.runs.push(route::bounds(pair[0], pair[1]));
                near.line.push(index);
            }
            near.count = index + 1;
        }
        near
    }

    /// Whether `test` holds for a line, by its index, of those with a run
    /// whose box may meet `area`, each once; in [`scan`], of every line.
    fn any(&self, area: &Rect, mut test: impl FnMut(usize) -> bool) -> bool {
        #[cfg(test)]
        if scan::on() {
            return (0..self.count).any(test);
        }
        // The runs come in order, so a line's are together.
        let mut last = None;
        self.runs.any(area, |run| {
            let line = self.line[run];
            last != Some(line) && {
                last = Some(line);
                test(line)
            }
        })
    }
}

/// Every line, as [`crate::check`] measures it, and the lines and the
/// nodes by where each is: what the marks are placed clear of (#858).
struct Around {
    lines: Vec<Vec<Point>>,
    nodes: Near,
    runs: NearLines,
}

impl Around {
    fn new(nodes: &[DiagramNode], edges: &[DiagramEdge]) -> Self {
        let lines: Vec<Vec<Point>> = edges.iter().map(crate::check::line).collect();
        let runs = NearLines::of(lines.iter().map(Vec::as_slice));
        Around {
            lines,
            nodes: near_nodes(nodes),
            runs,
        }
    }
}

/// What an ACP's square and label are tested against ([`Taken`]), by where
/// each is (#858).
struct Nearby<'a> {
    nodes: &'a Near,
    lines: &'a NearLines,
    circles: Near,
    labels: Near,
    /// The square and the label of each ACP placed.
    acps: Near,
    acp_boxes: Vec<Rect>,
}

impl<'a> Nearby<'a> {
    fn new(around: &'a Around, edges: &[DiagramEdge], balls: &BallPlaces) -> Self {
        let mut near = Nearby {
            nodes: &around.nodes,
            lines: &around.runs,
            circles: Near::of(balls.circles.iter().copied()),
            labels: Near::of(balls.labels.iter().copied()),
            acps: Near::default(),
            acp_boxes: Vec::new(),
        };
        for acp in edges.iter().flat_map(|edge| &edge.acps) {
            near.placed(acp);
        }
        near
    }

    /// An ACP placed, which those placed after it keep clear of.
    fn placed(&mut self, acp: &AcpMark) {
        for rect in [acp.square, acp.label.rough_box()] {
            self.acps.push(route::corners(rect));
            self.acp_boxes.push(rect);
        }
    }
}

/// The marks placed as before #858, every item read for every place
/// tried: the reference the index is compared with, the whole layout laid
/// out both ways.
#[cfg(test)]
pub(crate) mod scan {
    use std::cell::Cell;

    thread_local! {
        static ON: Cell<bool> = const { Cell::new(false) };
    }

    /// Whether every item is read.
    pub(super) fn on() -> bool {
        ON.with(Cell::get)
    }

    /// Runs `f` with every item read.
    pub(crate) fn with<T>(f: impl FnOnce() -> T) -> T {
        struct Off;
        impl Drop for Off {
            fn drop(&mut self) {
                ON.with(|on| on.set(false));
            }
        }
        ON.with(|on| on.set(true));
        let _off = Off;
        f()
    }
}

/// The radius of a ball of multiplicity or optionality.
pub(crate) const BALL_RADIUS: f32 = 4.0;
/// Between a ball and the base of the arrowhead after it.
pub(crate) const BALL_GAP: f32 = 3.0;
/// The straight run at the end of a line that carries a ball: the
/// arrowhead's, then the ball with a gap on each side, so the ball is never
/// on a bend.
const BALL_RUN: f32 = ARROW_RUN + BALL_GAP + 2.0 * BALL_RADIUS + BALL_GAP;
/// Between a ball and its label.
const BALL_LABEL_GAP: f32 = 4.0;
/// Between a ball's label and the node a line across leaves.
const BALL_LABEL_MARGIN: f32 = 8.0;

/// A ball's label as it is drawn: one line, its spaces collapsed.
fn ball_label(view: &View, edge: usize) -> Option<String> {
    let ball = view.edges[edge].multiplicity.as_ref()?;
    let text = ball.label.as_deref()?;
    (ball.kind == MultiplicityKind::Many)
        .then(|| text.split_whitespace().collect::<Vec<_>>().join(" "))
}

/// What the label of the ball on the line into each node needs (E13).
struct BallRoom {
    /// How far a node in a lane stands from the node it is beside: room
    /// for the ball beside an assurance claim point at the line's middle,
    /// and for a label the arrowhead, the ball, the label and a margin. A
    /// line into a lane runs across, and its label lies along it, between
    /// the two.
    lane: Vec<f32>,
    /// How far a node in a row reaches to each side of its centre, where
    /// the line into it ends: the ball and the label beside it.
    row: Vec<f32>,
}

fn ball_room(
    view: &View,
    links: &[Link],
    count: usize,
    shaper: &Shaper<'_>,
    style: Style,
) -> BallRoom {
    let (size, _, font) = role_style(TextRole::Multiplicity, style);
    let mut room = BallRoom {
        lane: vec![0.0; count],
        row: vec![0.0; count],
    };
    for link in links {
        let Target::Node(to) = link.to else {
            continue;
        };
        if view.edges[link.edge].multiplicity.is_none() {
            continue;
        }
        // Any ball: the lane's usual gap and the ball's own run, so an
        // assurance claim point at the line's midpoint stays clear of it.
        room.lane[to] = room.lane[to].max(SIDE_GAP + BALL_GAP + 2.0 * BALL_RADIUS);
        let Some(text) = ball_label(view, link.edge) else {
            continue;
        };
        let width = shaper.width(&text, size, font);
        room.lane[to] = room.lane[to]
            .max(ARROW_LENGTH + BALL_GAP + 2.0 * BALL_RADIUS + width + BALL_LABEL_MARGIN);
        room.row[to] = room.row[to].max(BALL_RADIUS + BALL_LABEL_GAP + width);
        // Into a choice with a label, it starts where that label does (#1193).
        let choice = &view.nodes[to];
        if choice.kind == NodeKind::Choice
            && choice
                .statement
                .as_deref()
                .is_some_and(|statement| !statement.trim().is_empty())
        {
            room.row[to] = room.row[to].max(CHOICE_WIDTH / 2.0 + CHOICE_LABEL_GAP + width);
        }
    }
    room
}

/// Where the label of the choice a line points at starts, for a line into
/// a choice that has one.
fn choice_label_start(nodes: &[DiagramNode], to: Target) -> Option<f32> {
    let Target::Node(to) = to else {
        return None;
    };
    let node = nodes.get(to).filter(|node| node.kind == NodeKind::Choice)?;
    node.decorators
        .iter()
        .find_map(|decorator| match decorator {
            Decorator::ChoiceLabel { label } => Some(label.x),
            _ => None,
        })
}

/// #1193: a ball's label `rect`, beside the line through `points` into a
/// choice, moved to start at `start`, where the choice's label starts:
/// only to the right of a ball whose line runs down or up, which the
/// choice's label is beside, and only further from the ball, so it stays
/// clear of it.
fn aligned_with_choice(points: &[Point], rect: &Rect, start: f32) -> Option<Rect> {
    let (centre, (dx, dy)) = back_from_end(points, BALL_GAP + BALL_RADIUS);
    (dy.abs() >= dx.abs() && rect.x > centre.x && start > rect.x)
        .then_some(Rect { x: start, ..*rect })
}

/// E13: each ball on its line, just before the arrowhead, and a solid
/// ball's label beside it, on the side the line does not come from: beside
/// a line that runs down or up there, above or below one that runs across,
/// reaching back along it, away from the node the arrow points at. On the
/// other side when that one covers no node or assurance claim point and no
/// line crosses it (#809), and the first does not keep clear of all three;
/// failing that, when the first covers a node or a point and the other
/// does not. Returns the indexes of the edges whose ball's label has
/// neither side clear (#818).
fn place_balls(
    view: &View,
    links: &[Link],
    nodes: &[DiagramNode],
    edges: &mut [DiagramEdge],
    around: &OnceCell<Around>,
    shaper: &Shaper<'_>,
    style: Style,
) -> Vec<usize> {
    let mut unplaced = Vec::new();
    let (size, _, font) = role_style(TextRole::Multiplicity, style);
    let (ascent, descent) = shaper.ascent_descent();
    if links
        .iter()
        .all(|link| view.edges[link.edge].multiplicity.is_none())
    {
        return unplaced;
    }
    // Every assurance claim point's square and label, on every line; and
    // every line, as the check measures it.
    let acps: Vec<Rect> = edges
        .iter()
        .flat_map(|edge| &edge.acps)
        .flat_map(|acp| [acp.square, acp.label.rough_box()])
        .collect();
    let around = around.get_or_init(|| Around::new(nodes, edges));
    let bounds: Vec<Rect> = edges.iter().map(|edge| edge.bounds).collect();
    // Each by where it is (#858).
    let near_acps = Near::of(acps.iter().copied());
    for (index, (link, edge)) in links.iter().zip(edges.iter_mut()).enumerate() {
        let Some(ball) = &view.edges[link.edge].multiplicity else {
            continue;
        };
        if edge.points.is_empty() {
            continue;
        }
        let line = ball_line(edge).into_owned();
        let (centre, _) = back_from_end(&line, BALL_GAP + BALL_RADIUS);
        let circle = ball_circle(&line);
        edge.bounds = edge.bounds.union(&circle);
        let label = ball_label(view, link.edge).map(|text| {
            let width = shaper.width(&text, size, font);
            let height = (ascent + descent) * size;
            // Where the label goes, and where it would go on the other side.
            let sides = ball_label_sides(&line, width, height);
            let label_at = |rect: &Rect| TextLine {
                text: text.clone(),
                role: TextRole::Multiplicity,
                x: rect.x,
                baseline: rect.y + ascent * size,
                width,
                size,
                weight: font.weight(),
            };
            // Over no node and no assurance claim point on any line (placed
            // before the balls), measured on the box the check measures.
            let clear = |rect: &Rect| {
                let rough = label_at(rect).rough_box();
                !around.nodes.any(&rough, |at| nodes[at].covered_by(&rough))
                    && !near_acps.any(&rough, |at| rough.overlaps(&acps[at]))
            };
            // And under no line, its own included (#809).
            let uncrossed = |rect: &Rect| {
                let rough = label_at(rect).rough_box();
                !around.runs.any(&rough, |at| {
                    bounds[at].overlaps(&rough) && crate::check::crosses(&around.lines[at], &rough)
                })
            };
            // #1193: on the line into a choice, a side beside the choice's
            // label is tried first started where that label starts, so the
            // two read as one block.
            let start = choice_label_start(nodes, link.to);
            let tried: Vec<Rect> = sides
                .iter()
                .flat_map(|side| {
                    start
                        .and_then(|start| aligned_with_choice(&line, side, start))
                        .into_iter()
                        .chain([*side])
                })
                .collect();
            // The first side clear and under no line; failing that, the
            // first clear, crossed or not; failing that, the first.
            let rect = match tried.iter().find(|rect| clear(rect) && uncrossed(rect)) {
                Some(rect) => *rect,
                None => {
                    // A line across it, or a node or point under it, asks
                    // for room above its row (#818).
                    unplaced.push(index);
                    *tried.iter().find(|rect| clear(rect)).unwrap_or(&sides[0])
                }
            };
            edge.bounds = edge.bounds.union(&rect);
            label_at(&rect)
        });
        edge.multiplicity = Some(MultiplicityMark {
            kind: ball.kind,
            centre,
            radius: BALL_RADIUS,
            label,
        });
    }
    unplaced
}

/// The line a ball is placed on, ending where its arrowhead's base is: a
/// line into a choice, which has none (E14), as though it had one, so the
/// ball stands as far off the diamond as off any node.
fn ball_line(edge: &DiagramEdge) -> std::borrow::Cow<'_, [Point]> {
    if edge.arrowhead != Arrowhead::None || edge.points.len() < 2 {
        return std::borrow::Cow::Borrowed(&edge.points);
    }
    let (base, _) = back_from_end(&edge.points, ARROW_LENGTH);
    let mut points = edge.points.clone();
    if let Some(last) = points.last_mut() {
        *last = base;
    }
    std::borrow::Cow::Owned(points)
}

/// The circle of a ball on the line through `points`: just before its
/// arrowhead.
pub(crate) fn ball_circle(points: &[Point]) -> Rect {
    let (centre, _) = back_from_end(points, BALL_GAP + BALL_RADIUS);
    Rect {
        x: centre.x - BALL_RADIUS,
        y: centre.y - BALL_RADIUS,
        width: 2.0 * BALL_RADIUS,
        height: 2.0 * BALL_RADIUS,
    }
}

/// Where the label of a ball on the line through `points` goes, `width` by
/// `height`, and where it would go on the other side: beside a line that
/// runs down or up, to the side the line does not come from; above a line
/// that runs across, or below one that comes from above.
fn ball_label_sides(points: &[Point], width: f32, height: f32) -> [Rect; 2] {
    let start = points.first().copied().unwrap_or(Point { x: 0.0, y: 0.0 });
    let (centre, (dx, dy)) = back_from_end(points, BALL_GAP + BALL_RADIUS);
    if dy.abs() >= dx.abs() {
        // Down or up: to the side the line does not come from.
        let top = centre.y - height / 2.0;
        let left = Rect {
            x: centre.x - BALL_RADIUS - BALL_LABEL_GAP - width,
            y: top,
            width,
            height,
        };
        let right = Rect {
            x: centre.x + BALL_RADIUS + BALL_LABEL_GAP,
            ..left
        };
        if start.x > centre.x + BALL_RADIUS {
            [left, right]
        } else {
            [right, left]
        }
    } else {
        // Across: above, or below a line that comes from above,
        // reaching back from the ball.
        let x = if dx > 0.0 {
            centre.x + BALL_RADIUS - width
        } else {
            centre.x - BALL_RADIUS
        };
        let below = Rect {
            x,
            y: centre.y + BALL_RADIUS + BALL_LABEL_GAP,
            width,
            height,
        };
        let above = Rect {
            y: centre.y - BALL_RADIUS - BALL_LABEL_GAP - height,
            ..below
        };
        if start.y < centre.y - BALL_RADIUS {
            [below, above]
        } else {
            [above, below]
        }
    }
}

/// The point `distance` back along a line from its end, kept on the line,
/// and the line's direction there, towards its end, as a unit vector.
pub(crate) fn back_from_end(points: &[Point], distance: f32) -> (Point, (f32, f32)) {
    let mut left = distance;
    let mut direction = (0.0, 1.0);
    for pair in points.windows(2).rev() {
        let (a, b) = (pair[0], pair[1]);
        let step = (b.x - a.x).hypot(b.y - a.y);
        if step <= 0.0 {
            continue;
        }
        direction = ((b.x - a.x) / step, (b.y - a.y) / step);
        if step >= left {
            let t = left / step;
            return (
                Point {
                    x: b.x - (b.x - a.x) * t,
                    y: b.y - (b.y - a.y) * t,
                },
                direction,
            );
        }
        left -= step;
    }
    (
        points.first().copied().unwrap_or(Point { x: 0.0, y: 0.0 }),
        direction,
    )
}

/// The point `from_middle` along a line from its midpoint, by its length,
/// kept on the line, and whether the line runs more across than down there.
fn along(points: &[Point], from_middle: f32) -> (Point, bool) {
    let length: f32 = points
        .windows(2)
        .map(|pair| (pair[1].x - pair[0].x).hypot(pair[1].y - pair[0].y))
        .sum();
    let mut left = (length / 2.0 + from_middle).clamp(0.0, length);
    let last = points.len().saturating_sub(2);
    for (index, pair) in points.windows(2).enumerate() {
        let step = (pair[1].x - pair[0].x).hypot(pair[1].y - pair[0].y);
        // The last segment takes what rounding leaves past its end.
        if step > 0.0 && (step >= left || index == last) {
            let t = (left / step).min(1.0);
            let across = (pair[1].x - pair[0].x).abs() > (pair[1].y - pair[0].y).abs();
            return (
                Point {
                    x: pair[0].x + (pair[1].x - pair[0].x) * t,
                    y: pair[0].y + (pair[1].y - pair[0].y) * t,
                },
                across,
            );
        }
        left -= step;
    }
    (
        points.last().copied().unwrap_or(Point { x: 0.0, y: 0.0 }),
        false,
    )
}

#[cfg(test)]
mod label_room_tests;

#[cfg(test)]
mod marks_index_tests;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Shape, ShapeKind};

    /// What an ACP keeps clear of (#754): a square placed before it, even
    /// where it is drawn and not moved; a ball placed after it, and away from
    /// where it is drawn either place of the ball's label; and, for its
    /// label, its own line.
    #[test]
    fn an_acp_keeps_clear_of_a_point_placed_before_it_of_a_ball_and_of_its_own_line() {
        let square = Rect {
            x: 0.0,
            y: 0.0,
            width: 10.0,
            height: 10.0,
        };
        let label = |x: f32, baseline: f32| TextLine {
            text: "ACP1".to_owned(),
            role: TextRole::Acp,
            x,
            baseline,
            width: 30.0,
            size: 12.0,
            weight: crate::text::Weight::Regular,
        };
        let points = vec![Point { x: 5.0, y: -50.0 }, Point { x: 5.0, y: 50.0 }];
        let edge = DiagramEdge {
            relationship: "R1".to_owned(),
            from: "G1".to_owned(),
            to: "G2".to_owned(),
            to_relationship: false,
            kind: EdgeKind::SupportedBy,
            style: LineStyle::Solid,
            points: points.clone(),
            arrowhead: Arrowhead::Filled,
            head: [Point { x: 5.0, y: 50.0 }; 3],
            placement: Placement::Below,
            acps: vec![AcpMark {
                claim: "C1".to_owned(),
                package: None,
                square,
                label: label(14.0, 9.0),
            }],
            multiplicity: None,
            cross: None,
            heads: Vec::new(),
            bounds: Rect {
                x: 0.0,
                y: -50.0,
                width: 48.0,
                height: 100.0,
            },
        };
        let ball = Rect {
            x: 100.0,
            y: 100.0,
            width: 8.0,
            height: 8.0,
        };
        let edges = [edge];
        let balls = BallPlaces {
            circles: vec![ball],
            labels: vec![Rect {
                x: 60.0,
                y: 60.0,
                width: 30.0,
                height: 15.0,
            }],
        };
        let around = Around::new(&[], &edges);
        assert_eq!(around.lines, [points], "setup");
        let near = Nearby::new(&around, &edges, &balls);
        let taken = Taken {
            nodes: &[],
            edges: &edges,
            lines: &around.lines,
            balls: &balls,
            near: &near,
        };
        // A second square where it is drawn, on the first: taken.
        assert!(!taken.square_clear(&square, 0, false, SquareLines::Alone(ACP_CLEAR)));
        assert!(taken.square_clear(
            &Rect { y: 30.0, ..square },
            0,
            false,
            SquareLines::Alone(ACP_CLEAR)
        ));
        // On the ball: taken, moved or not.
        let on_ball = Rect {
            x: 99.0,
            y: 99.0,
            ..square
        };
        assert!(!taken.square_clear(&on_ball, 0, false, SquareLines::Alone(ACP_CLEAR)));
        assert!(!taken.square_clear(&on_ball, 0, true, SquareLines::Alone(ACP_CLEAR)));
        // A label over the ball, or across its own line: not clear.
        assert!(!taken.label_clear(&label(90.0, 110.0), false, true));
        assert!(!taken.label_clear(&label(-10.0, 39.0), false, true));
        assert!(taken.label_clear(&label(14.0, 39.0), false, true));
        // Where a ball's label may go: clear where it is drawn, not
        // elsewhere; for a moved square, not either.
        assert!(taken.label_clear(&label(60.0, 72.0), false, true));
        assert!(!taken.label_clear(&label(60.0, 72.0), true, true));
        let on_label = Rect {
            x: 65.0,
            y: 62.0,
            ..square
        };
        assert!(taken.square_clear(&on_label, 0, false, SquareLines::Alone(ACP_CLEAR)));
        assert!(!taken.square_clear(&on_label, 0, true, SquareLines::Alone(ACP_CLEAR)));
    }

    /// How a square is measured against other lines (#809): another
    /// relationship's line through it, or within [`ACP_CLEAR`] of it, takes
    /// its place, without the margin only the first, and as before #809 a
    /// square where it is drawn neither; another line of its own
    /// relationship does not.
    #[test]
    fn an_acp_square_keeps_off_other_relationships_lines_only() {
        let edge = |relationship: &str, x: f32| {
            let points = vec![Point { x, y: -50.0 }, Point { x, y: 50.0 }];
            let line = points.clone();
            let edge = DiagramEdge {
                relationship: relationship.to_owned(),
                from: "G1".to_owned(),
                to: format!("G{x}"),
                to_relationship: false,
                kind: EdgeKind::SupportedBy,
                style: LineStyle::Solid,
                points,
                arrowhead: Arrowhead::Filled,
                head: [Point { x, y: 50.0 }; 3],
                placement: Placement::Below,
                acps: Vec::new(),
                multiplicity: None,
                cross: None,
                heads: Vec::new(),
                bounds: Rect {
                    x: x - 1.0,
                    y: -50.0,
                    width: 2.0,
                    height: 100.0,
                },
            };
            (edge, line)
        };
        // The square's own line at x 5; another relationship's 6 px from
        // it, inside the margin only, and one through it; and another line
        // of its own relationship through it.
        let (own, own_line) = edge("R1", 5.0);
        let (near, near_line) = edge("R2", 11.5);
        let (through, through_line) = edge("R3", 7.0);
        let (sibling, sibling_line) = edge("R1", 6.0);
        let square = Rect {
            x: 0.0,
            y: 0.0,
            width: 10.0,
            height: 10.0,
        };
        let balls = BallPlaces::default();
        let clear = |edges: &[DiagramEdge], lines: &[Vec<Point>], measured: SquareLines| {
            let around = Around::new(&[], edges);
            assert_eq!(around.lines, lines, "setup");
            Taken {
                nodes: &[],
                edges,
                lines,
                balls: &balls,
                near: &Nearby::new(&around, edges, &balls),
            }
            .square_clear(&square, 0, false, measured)
        };
        let alone = SquareLines::Alone(ACP_CLEAR);
        let bare = SquareLines::Alone(0.0);
        let edges = [own.clone(), near];
        let lines = [own_line.clone(), near_line];
        assert!(!clear(&edges, &lines, alone));
        assert!(clear(&edges, &lines, bare));
        let edges = [own.clone(), through];
        let lines = [own_line.clone(), through_line];
        assert!(!clear(&edges, &lines, bare));
        assert!(clear(&edges, &lines, SquareLines::Moved));
        let edges = [own, sibling];
        let lines = [own_line, sibling_line];
        assert!(clear(&edges, &lines, alone));
    }

    fn line(role: TextRole, width: f32) -> (TextRole, Line) {
        (
            role,
            Line {
                text: String::new(),
                width,
            },
        )
    }

    #[test]
    fn a_dome_s_text_rises_into_its_arch_only_where_the_arch_is_wide_enough() {
        let style = Style::default();
        // A dome 200 wide: its arch 50 high.
        let (half, arch) = (100.0, 50.0);
        // A short identifier rises to `PADDING` below the arch's top.
        let short = vec![line(TextRole::Identifier, 20.0)];
        assert!((into_arch(&short, half, arch, style) - (arch - PADDING)).abs() < 0.01);
        // A line as wide as the dome, with its padding, stays below the arch.
        let wide = vec![line(TextRole::Statement, 2.0 * half - 2.0 * PADDING)];
        assert!(into_arch(&wide, half, arch, style).abs() < 0.01);
        // A wide line under a short one holds the block down: it may rise
        // only by the short line's height.
        let both = vec![
            line(TextRole::Identifier, 20.0),
            line(TextRole::Statement, 2.0 * half - 2.0 * PADDING),
        ];
        let first = role_style(TextRole::Identifier, style).1;
        assert!((into_arch(&both, half, arch, style) - (first + GROUP_GAP)).abs() < 0.01);
        // In between, the line's top is where the arch is as wide as it.
        let middle = vec![line(TextRole::Statement, 100.0)];
        let raised = into_arch(&middle, half, arch, style);
        let chord = half * (1.0 - (raised / arch).powi(2)).sqrt();
        assert!((chord - (50.0 + PADDING)).abs() < 0.01, "{raised} {chord}");
    }

    /// A Goal at `(x, y)`, 100 by 50, with the marks given.
    fn goal(id: &str, x: f32, y: f32, undeveloped: bool, uninstantiated: bool) -> DiagramNode {
        let rect = Rect {
            x,
            y,
            width: 100.0,
            height: 50.0,
        };
        let mark = Point {
            x: x + 50.0,
            y: rect.bottom() + DIAMOND,
        };
        let mut decorators = Vec::new();
        if undeveloped {
            decorators.push(Decorator::Undeveloped {
                centre: mark,
                half: DIAMOND,
            });
        }
        if uninstantiated {
            decorators.push(Decorator::Uninstantiated {
                centre: mark,
                half: DIAMOND,
            });
        }
        DiagramNode {
            id: id.to_owned(),
            copy_under: None,
            package: None,
            opens_architecture: false,
            kind: NodeKind::Goal,
            shape: Shape {
                kind: ShapeKind::Rectangle,
                rect,
            },
            text: Vec::new(),
            terms: Vec::new(),
            links: Vec::new(),
            decorators,
            away: None,
            opens_module: None,
            bounds: rect,
        }
    }

    #[test]
    fn a_line_the_router_found_no_way_for_meets_the_mark_and_does_not_cross_it() {
        // Straight below: the fallback leaves from the triangle's base and
        // enters the lower node's top, which has no mark.
        let top = goal("top", 0.0, 0.0, false, true);
        let below = goal("below", 0.0, 300.0, false, true);
        let path = fallback_path(&top, &below);
        assert_eq!(path[0], Point { x: 50.0, y: 66.0 });
        assert_eq!(path[1], Point { x: 50.0, y: 300.0 });
        // Back up: the line enters at the triangle's base.
        let path = fallback_path(&below, &top);
        assert_eq!(path[1], Point { x: 50.0, y: 66.0 });
        // The combined mark: the diamond's lower vertex.
        let both = goal("both", 0.0, 0.0, true, true);
        assert_eq!(
            straight_path(&both, Point { x: 50.0, y: 400.0 })[0],
            Point { x: 50.0, y: 82.0 }
        );
        // A line that leaves by the top or a side is not moved.
        assert_eq!(
            straight_path(&top, Point { x: 50.0, y: -200.0 })[0],
            Point { x: 50.0, y: 0.0 }
        );
        assert_eq!(
            straight_path(&top, Point { x: 400.0, y: 25.0 })[0],
            Point { x: 100.0, y: 25.0 }
        );
        // With no mark, the outline.
        let plain = goal("plain", 0.0, 0.0, false, false);
        assert_eq!(
            straight_path(&plain, Point { x: 50.0, y: 400.0 })[0],
            Point { x: 50.0, y: 50.0 }
        );
    }
}

#[cfg(test)]
mod aligned_with_choice_tests {
    //! #1193: where a ball's label beside the line into a choice may move to
    //! start with the choice's label, and where it stays.

    use super::{BALL_LABEL_GAP, BALL_RADIUS, aligned_with_choice, ball_label_sides};
    use crate::model::Point;

    const DOWN: [Point; 2] = [Point { x: 280.0, y: 100.0 }, Point { x: 280.0, y: 170.0 }];

    #[test]
    fn a_label_right_of_a_ball_on_a_line_running_down_moves_to_the_choice_labels_start() {
        let [right, left] = ball_label_sides(&DOWN, 80.0, 15.0);
        assert!((right.x - (280.0 + BALL_RADIUS + BALL_LABEL_GAP)).abs() < 0.01);
        let moved = aligned_with_choice(&DOWN, &right, 304.0).expect("moved");
        assert_eq!(
            (moved.x, moved.y, moved.width),
            (304.0, right.y, right.width)
        );
        // Left of the ball, the choice's label is on the other side: it stays.
        assert!(aligned_with_choice(&DOWN, &left, 304.0).is_none());
        // Never nearer the ball than beside it.
        assert!(aligned_with_choice(&DOWN, &right, right.x - 1.0).is_none());
    }

    #[test]
    fn a_label_on_a_line_running_across_stays() {
        let across = [Point { x: 100.0, y: 200.0 }, Point { x: 280.0, y: 200.0 }];
        let [above, _] = ball_label_sides(&across, 80.0, 15.0);
        assert!(aligned_with_choice(&across, &above, 400.0).is_none());
    }
}
