//! The architecture view laid out (GSN v3 §1:4.4, Tables 1:4-3 and 1:4-4;
//! contracts plan CA9 to CA11 and CA13): module and contract symbols in
//! rows, each link from the row above to the row below, and an interface
//! connector on a symbol's edge where a link goes through an interface.
//!
//! The rows are a layered drawing: each link runs down from the symbol it
//! leaves to the one it reaches, a link that would close a cycle runs the
//! other way, and a link across several rows passes through a place of its
//! own in each row between, so no line crosses a symbol. The order in each
//! row follows the rows next to it. A line leaves a symbol's bottom edge and
//! enters the next one's top edge, each end at a place of its own on that
//! edge, kept clear of the symbol's tabs; between rows it bends, and it ends
//! straight in its arrowheads. It is the one geometry the canvas and every
//! export draw.

use std::collections::HashMap;

use af_gsn::architecture::{Architecture, Connector, Relation};
use af_gsn::view::{EdgeKind, NodeKind};

use crate::layout::{
    ARROW_HALF_WIDTH, ARROW_LENGTH, GROUP_GAP, MARGIN, MIN_HEIGHT, NODE_WIDTH, PADDING,
    REFERENCE_TAB_HEIGHT, REFERENCE_TAB_WIDTH, baseline_in, bounds_of, content, curve, role_style,
};
use crate::model::{
    Arrowhead, Decorator, Diagram, DiagramEdge, DiagramNode, Head, LineStyle, Placement, Point,
    Rect, Shape, ShapeKind, TextLine, TextRole,
};
use crate::text::Shaper;
use crate::{Cache, Style};

/// Between two symbols, or a symbol and a line's place, in a row.
const H_GAP: f32 = 56.0;
/// Between the lowest edge of a row and the tabs of the row below.
const ROW_GAP: f32 = 88.0;
/// The straight run a line has below the row it leaves and above the row it
/// enters, where its arrowheads are.
const RUN: f32 = 20.0;
/// What a line passing through a row takes of it.
const PASSING: f32 = 24.0;
/// What an end with no connector takes of a symbol's edge.
const SLOT: f32 = 32.0;
/// Between two ends on one edge, and around a connector's label.
const SLOT_GAP: f32 = 12.0;
/// An interface connector's square (Table 1:4-3: "a small square").
const SQUARE: f32 = 8.0;
/// Between a connector's square and its label.
const LABEL_GAP: f32 = 4.0;
/// Above and below a connector's label, in its band inside the symbol.
const BAND_PAD: f32 = 4.0;
/// Between a composite relationship's two chevrons (Table 1:4-4).
const COMPOSITE_STEP: f32 = 6.0;

/// One thing in a row: a symbol, or a link passing through.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Item {
    Symbol(usize),
    Passing,
}

/// An end of a link on a symbol's edge.
struct End {
    /// The link's chain.
    chain: usize,
    /// The interfaces its relationships go through (CA11), named by the
    /// one connector drawn there.
    connectors: Vec<Connector>,
    /// What it takes of the edge.
    width: f32,
    /// Where the line meets the edge, once placed.
    x: f32,
}

pub(crate) fn layout(
    architecture: &Architecture,
    shaper: &Shaper<'_>,
    style: Style,
    cache: &mut Cache,
) -> Diagram {
    let view = architecture.as_view();
    let count = architecture.symbols.len();
    let index: HashMap<&str, usize> = architecture
        .symbols
        .iter()
        .enumerate()
        .map(|(at, symbol)| (symbol.id.as_str(), at))
        .collect();
    let joined: Vec<(usize, usize)> = architecture
        .links
        .iter()
        .filter_map(|link| {
            Some((
                *index.get(link.from.as_str())?,
                *index.get(link.to.as_str())?,
            ))
        })
        .collect();
    let links: Vec<&af_gsn::architecture::Link> = architecture
        .links
        .iter()
        .filter(|link| {
            index.contains_key(link.from.as_str()) && index.contains_key(link.to.as_str())
        })
        .collect();

    // Each link downwards: from the symbol it leaves, unless that closes a
    // cycle, and the rank of each symbol the longest way down to it.
    let downwards = acyclic(count, &joined);
    let rank = ranks(count, &downwards);
    let rows_count = rank.iter().copied().max().map_or(0, |most| most + 1);

    // The items of each row, and each link as the chain of items it passes,
    // from the upper symbol to the lower.
    let mut items: Vec<(Item, usize)> = (0..count).map(|at| (Item::Symbol(at), rank[at])).collect();
    let mut chains: Vec<Vec<usize>> = Vec::with_capacity(downwards.len());
    for &(upper, lower) in &downwards {
        let mut chain = vec![upper];
        for row in rank[upper] + 1..rank[lower] {
            items.push((Item::Passing, row));
            chain.push(items.len() - 1);
        }
        chain.push(lower);
        chains.push(chain);
    }
    let mut rows: Vec<Vec<usize>> = vec![Vec::new(); rows_count];
    for (at, (_, row)) in items.iter().enumerate() {
        rows[*row].push(at);
    }
    order(&mut rows, &chains, items.len());
    let mut place = vec![0usize; items.len()];
    for row in &rows {
        for (at, item) in row.iter().enumerate() {
            place[*item] = at;
        }
    }

    // The ends on each symbol's top and bottom edges, in the order of what
    // they lead to, and what each takes.
    let label_width =
        |label: &str| shaper.width(label, style.identifier_size, TextRole::Interface.font());
    let mut tops: Vec<Vec<End>> = (0..count).map(|_| Vec::new()).collect();
    let mut bottoms: Vec<Vec<End>> = (0..count).map(|_| Vec::new()).collect();
    for chain_at in 0..chains.len() {
        let link = links[chain_at];
        let (upper, lower) = downwards[chain_at];
        let at = |symbol: usize| {
            if architecture.symbols[symbol].id == link.from {
                link.at_from.clone()
            } else {
                link.at_to.clone()
            }
        };
        for (symbol, list) in [(upper, &mut bottoms), (lower, &mut tops)] {
            let connectors = at(symbol);
            let taken = if connectors.is_empty() {
                0.0
            } else {
                SQUARE + LABEL_GAP + label_width(&label_of(&connectors)) + SLOT_GAP
            };
            list[symbol].push(End {
                chain: chain_at,
                connectors,
                width: taken.max(SLOT),
                x: 0.0,
            });
        }
    }
    let neighbour = |end: &End, top: bool| {
        let chain = &chains[end.chain];
        let next = if top {
            chain[chain.len() - 2]
        } else {
            chain[1]
        };
        place[next]
    };
    for ends in &mut tops {
        ends.sort_by_key(|end| neighbour(end, true));
    }
    for ends in &mut bottoms {
        ends.sort_by_key(|end| neighbour(end, false));
    }

    // Each symbol sized: wide enough for its ends beside its tabs, tall
    // enough for its text and the bands its connectors' labels take.
    let (_, label_line, _) = role_style(TextRole::Interface, style);
    let band = label_line + 2.0 * BAND_PAD;
    let mut sized: Vec<Sized> = Vec::with_capacity(count);
    for (at, node) in view.nodes.iter().enumerate() {
        let contract = node.kind == NodeKind::Contract;
        let (lines, _, text_height) =
            content(node, NODE_WIDTH - 2.0 * PADDING, shaper, style, cache);
        let need =
            |ends: &[End], beside: f32| ends.iter().map(|end| end.width).sum::<f32>() + beside;
        let width = NODE_WIDTH
            .max(need(&tops[at], REFERENCE_TAB_WIDTH))
            .max(need(
                &bottoms[at],
                if contract { REFERENCE_TAB_WIDTH } else { 0.0 },
            ));
        let has = |ends: &[End]| ends.iter().any(|end| !end.connectors.is_empty());
        let band_top = if has(&tops[at]) { band } else { 0.0 };
        let band_bottom = if has(&bottoms[at]) { band } else { 0.0 };
        let body = (text_height + 2.0 * PADDING).max(MIN_HEIGHT);
        sized.push(Sized {
            contract,
            width,
            height: body + band_top + band_bottom,
            band_top,
            band_bottom,
            lines,
            text_height,
        });
    }

    // The rows placed: each centred, top to bottom.
    let width_of = |item: usize| match items[item].0 {
        Item::Symbol(symbol) => sized[symbol].width,
        Item::Passing => PASSING,
    };
    let mut left = vec![0.0f32; items.len()];
    for row in &rows {
        let total: f32 = row.iter().map(|&item| width_of(item)).sum::<f32>()
            + H_GAP * row.len().saturating_sub(1) as f32;
        let mut x = -total / 2.0;
        for &item in row {
            left[item] = x;
            x += width_of(item) + H_GAP;
        }
    }
    let mut row_top = vec![0.0f32; rows_count];
    let mut row_bottom = vec![0.0f32; rows_count];
    let mut y = 0.0;
    for (row, items_in) in rows.iter().enumerate() {
        row_top[row] = y;
        let mut bottom = y + REFERENCE_TAB_HEIGHT + MIN_HEIGHT;
        for &item in items_in {
            if let Item::Symbol(symbol) = items[item].0 {
                let s = &sized[symbol];
                let mut lowest = y + REFERENCE_TAB_HEIGHT + s.height;
                if s.contract {
                    lowest += REFERENCE_TAB_HEIGHT;
                }
                if s.band_bottom > 0.0 {
                    lowest = lowest.max(y + REFERENCE_TAB_HEIGHT + s.height + SQUARE / 2.0);
                }
                bottom = bottom.max(lowest);
            }
        }
        row_bottom[row] = bottom;
        y = bottom + ROW_GAP;
    }
    let rect_of = |symbol: usize| Rect {
        x: left[symbol],
        y: row_top[rank[symbol]] + REFERENCE_TAB_HEIGHT,
        width: sized[symbol].width,
        height: sized[symbol].height,
    };

    // Each end's place on its edge: the ends side by side, centred in the
    // stretch of the edge its tabs leave clear.
    for (symbol, ends) in tops.iter_mut().enumerate() {
        let r = rect_of(symbol);
        place_ends(ends, r.x + REFERENCE_TAB_WIDTH, r.right());
    }
    for (symbol, ends) in bottoms.iter_mut().enumerate() {
        let r = rect_of(symbol);
        let right = if sized[symbol].contract {
            r.right() - REFERENCE_TAB_WIDTH
        } else {
            r.right()
        };
        place_ends(ends, r.x, right);
    }
    let end_x = |list: &[Vec<End>], symbol: usize, chain: usize| {
        list[symbol]
            .iter()
            .find(|end| end.chain == chain)
            .map_or(0.0, |end| end.x)
    };
    let end_has = |list: &[Vec<End>], symbol: usize, chain: usize| {
        list[symbol]
            .iter()
            .any(|end| end.chain == chain && !end.connectors.is_empty())
    };

    // The symbols.
    let mut nodes: Vec<DiagramNode> = Vec::with_capacity(count);
    for (symbol, node) in view.nodes.iter().enumerate() {
        let s = &sized[symbol];
        let r = rect_of(symbol);
        let shape = Shape {
            kind: if s.contract {
                ShapeKind::ContractReference {
                    tab_width: REFERENCE_TAB_WIDTH,
                    tab_height: REFERENCE_TAB_HEIGHT,
                }
            } else {
                ShapeKind::ModuleReference {
                    tab_width: REFERENCE_TAB_WIDTH,
                    tab_height: REFERENCE_TAB_HEIGHT,
                }
            },
            rect: r,
        };
        let centre = r.centre().x;
        let body = r.height - s.band_top - s.band_bottom;
        let mut top = r.y + s.band_top + (body - s.text_height) / 2.0;
        let mut text = Vec::with_capacity(s.lines.len());
        let mut previous: Option<TextRole> = None;
        for (role, line) in &s.lines {
            if previous.is_some_and(|previous| previous != *role) {
                top += GROUP_GAP;
            }
            previous = Some(*role);
            let (size, line_height, font) = role_style(*role, style);
            text.push(TextLine {
                x: centre - line.width / 2.0,
                baseline: baseline_in(shaper, style, top, *role),
                width: line.width,
                text: line.text.clone(),
                role: *role,
                size,
                weight: font.weight(),
            });
            top += line_height;
        }
        let mut decorators = Vec::new();
        let mut bounds = shape.tabs().iter().fold(r, |bounds, tab| bounds.union(tab));
        for (ends, edge_y, band_y) in [
            (&tops[symbol], r.y, r.y),
            (&bottoms[symbol], r.bottom(), r.bottom() - s.band_bottom),
        ] {
            for end in ends.iter().filter(|end| !end.connectors.is_empty()) {
                let (decorator, square) = connector(
                    Point {
                        x: end.x,
                        y: edge_y,
                    },
                    band_y,
                    label_of(&end.connectors),
                    end.connectors
                        .iter()
                        .map(|connector| connector.interface.clone())
                        .collect(),
                    shaper,
                    style,
                );
                bounds = bounds.union(&square);
                decorators.push(decorator);
            }
        }
        nodes.push(DiagramNode {
            id: node.id.clone(),
            copy_under: None,
            package: None,
            kind: node.kind,
            shape,
            text,
            terms: Vec::new(),
            links: Vec::new(),
            decorators,
            away: None,
            opens_module: Some(node.id.clone()),
            opens_architecture: architecture.symbols[symbol].holds_modules,
            bounds,
        });
    }

    // The lines: down from the upper symbol through the rows between to
    // the lower, then drawn from the link's `from`.
    let mut edges = Vec::with_capacity(chains.len());
    for (chain_at, chain) in chains.iter().enumerate() {
        let link = links[chain_at];
        let (upper, lower) = downwards[chain_at];
        let upper_rect = rect_of(upper);
        let lower_rect = rect_of(lower);
        let lift = |has: bool| if has { SQUARE / 2.0 } else { 0.0 };
        let start = Point {
            x: end_x(&bottoms, upper, chain_at),
            y: upper_rect.bottom() + lift(end_has(&bottoms, upper, chain_at)),
        };
        let end = Point {
            x: end_x(&tops, lower, chain_at),
            y: lower_rect.y - lift(end_has(&tops, lower, chain_at)),
        };
        let mut points = vec![start];
        let mut at = Point {
            x: start.x,
            y: row_bottom[rank[upper]] + RUN,
        };
        points.push(at);
        for &item in &chain[1..chain.len() - 1] {
            let row = items[item].1;
            let x = left[item] + PASSING / 2.0;
            let into = Point {
                x,
                y: row_top[row] - RUN,
            };
            bend(at, into, &mut points);
            at = Point {
                x,
                y: row_bottom[row] + RUN,
            };
            points.push(at);
        }
        let into = Point {
            x: end.x,
            y: row_top[rank[lower]] - RUN,
        };
        bend(at, into, &mut points);
        points.push(end);
        // Drawn from `from`: up, for a link that runs against the rows.
        if architecture.symbols[upper].id != link.from {
            points.reverse();
        }
        edges.push(edge(link, points));
    }

    let bounds = nodes
        .iter()
        .map(|node| node.bounds)
        .chain(edges.iter().map(|edge: &DiagramEdge| edge.bounds))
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
        edges,
        bounds,
    }
}

/// A symbol sized, its rectangle at the origin.
struct Sized {
    contract: bool,
    width: f32,
    height: f32,
    /// The band at the top inside the rectangle that its top connectors'
    /// labels take, and the one at the bottom.
    band_top: f32,
    band_bottom: f32,
    lines: crate::layout::Lines,
    text_height: f32,
}

/// The links as pairs of symbols, each downwards: from the symbol it
/// leaves, unless a search from the symbols in order meets it closing a
/// cycle, when it runs from the other end.
fn acyclic(count: usize, joined: &[(usize, usize)]) -> Vec<(usize, usize)> {
    let mut out: Vec<Vec<(usize, usize)>> = vec![Vec::new(); count];
    for (at, &(from, to)) in joined.iter().enumerate() {
        out[from].push((at, to));
    }
    // 0: not met; 1: on the search's path; 2: done.
    let mut state = vec![0u8; count];
    let mut back = vec![false; joined.len()];
    for root in 0..count {
        if state[root] != 0 {
            continue;
        }
        let mut stack: Vec<(usize, usize)> = vec![(root, 0)];
        state[root] = 1;
        while let Some(&mut (symbol, ref mut next)) = stack.last_mut() {
            if let Some(&(link, to)) = out[symbol].get(*next) {
                *next += 1;
                match state[to] {
                    0 => {
                        state[to] = 1;
                        stack.push((to, 0));
                    }
                    1 => back[link] = true,
                    _ => {}
                }
            } else {
                state[symbol] = 2;
                stack.pop();
            }
        }
    }
    joined
        .iter()
        .zip(&back)
        .map(|(&(from, to), &back)| if back { (to, from) } else { (from, to) })
        .collect()
}

/// Each symbol's row: the most links down to it from a symbol with none
/// into it.
fn ranks(count: usize, downwards: &[(usize, usize)]) -> Vec<usize> {
    let mut into = vec![0usize; count];
    let mut out: Vec<Vec<usize>> = vec![Vec::new(); count];
    for &(upper, lower) in downwards {
        into[lower] += 1;
        out[upper].push(lower);
    }
    let mut rank = vec![0usize; count];
    let mut ready: Vec<usize> = (0..count).filter(|&at| into[at] == 0).rev().collect();
    while let Some(symbol) = ready.pop() {
        for &lower in &out[symbol] {
            rank[lower] = rank[lower].max(rank[symbol] + 1);
            into[lower] -= 1;
            if into[lower] == 0 {
                ready.push(lower);
            }
        }
    }
    rank
}

/// The order of each row: each item by the mean place of what it is joined
/// to in the row above, then in the row below, four times over; ties, and
/// an item joined to nothing there, keep their order.
fn order(rows: &mut [Vec<usize>], chains: &[Vec<usize>], items: usize) {
    let mut above: Vec<Vec<usize>> = vec![Vec::new(); items];
    let mut below: Vec<Vec<usize>> = vec![Vec::new(); items];
    for chain in chains {
        for pair in chain.windows(2) {
            below[pair[0]].push(pair[1]);
            above[pair[1]].push(pair[0]);
        }
    }
    let mut place = vec![0.0f32; items];
    for row in rows.iter() {
        for (at, item) in row.iter().enumerate() {
            place[*item] = at as f32;
        }
    }
    for _ in 0..4 {
        for downwards in [true, false] {
            let indices: Vec<usize> = if downwards {
                (1..rows.len()).collect()
            } else {
                (0..rows.len().saturating_sub(1)).rev().collect()
            };
            for r in indices {
                let joined = if downwards { &above } else { &below };
                let keys: HashMap<usize, f32> = rows[r]
                    .iter()
                    .map(|&item| {
                        let next = &joined[item];
                        let key = if next.is_empty() {
                            place[item]
                        } else {
                            next.iter().map(|&other| place[other]).sum::<f32>() / next.len() as f32
                        };
                        (item, key)
                    })
                    .collect();
                rows[r].sort_by(|a, b| keys[a].total_cmp(&keys[b]));
                for (at, item) in rows[r].iter().enumerate() {
                    place[*item] = at as f32;
                }
            }
        }
    }
}

/// A connector's label: the identifiers of the interfaces an end goes
/// through, in order.
fn label_of(connectors: &[Connector]) -> String {
    connectors
        .iter()
        .map(|connector| connector.identifier.as_str())
        .collect::<Vec<_>>()
        .join(", ")
}

/// An interface connector (Table 1:4-3): its square centred at `at` on a
/// symbol's edge, its label beside the square in the band inside the symbol
/// whose top is `band`; and the square.
pub(crate) fn connector(
    at: Point,
    band: f32,
    text: String,
    interfaces: Vec<String>,
    shaper: &Shaper<'_>,
    style: Style,
) -> (Decorator, Rect) {
    let square = Rect {
        x: at.x - SQUARE / 2.0,
        y: at.y - SQUARE / 2.0,
        width: SQUARE,
        height: SQUARE,
    };
    let (size, _, font) = role_style(TextRole::Interface, style);
    let label = TextLine {
        x: square.right() + LABEL_GAP,
        baseline: baseline_in(shaper, style, band + BAND_PAD, TextRole::Interface),
        width: shaper.width(&text, size, font),
        text,
        role: TextRole::Interface,
        size,
        weight: font.weight(),
    };
    let decorator = Decorator::Connector {
        square,
        label,
        interfaces,
    };
    (decorator, square)
}

/// The ends on one edge, side by side and centred between `from` and `to`;
/// each line meets the edge at its first connector's square, or at the
/// middle of its place.
fn place_ends(ends: &mut [End], from: f32, to: f32) {
    let total: f32 = ends.iter().map(|end| end.width).sum();
    let mut x = from + ((to - from) - total).max(0.0) / 2.0;
    for end in ends {
        end.x = if end.connectors.is_empty() {
            x + end.width / 2.0
        } else {
            x + SLOT_GAP / 2.0 + SQUARE / 2.0
        };
        x += end.width;
    }
}

/// From `a`, running down, to `b`, below it: straight when they are level,
/// a curve leaving and arriving upright otherwise.
fn bend(a: Point, b: Point, out: &mut Vec<Point>) {
    if (a.x - b.x).abs() < 0.5 {
        out.push(b);
        return;
    }
    let middle = (a.y + b.y) / 2.0;
    curve(
        a,
        Point { x: a.x, y: middle },
        Point { x: b.x, y: middle },
        b,
        out,
    );
}

/// The arrowhead whose tip is `tip`, pointing along `(dx, dy)`.
fn head_points(tip: Point, (dx, dy): (f32, f32)) -> [Point; 3] {
    let base = Point {
        x: tip.x - dx * ARROW_LENGTH,
        y: tip.y - dy * ARROW_LENGTH,
    };
    let (px, py) = (-dy, dx);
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
}

/// The heads of `relation` at the tip `tip`, pointing along `direction`
/// (Table 1:4-4): a filled one for support, a hollow one for context, two
/// open chevrons for both.
fn heads(relation: Relation, tip: Point, direction: (f32, f32)) -> Vec<Head> {
    if relation.composite() {
        let behind = Point {
            x: tip.x - direction.0 * COMPOSITE_STEP,
            y: tip.y - direction.1 * COMPOSITE_STEP,
        };
        return vec![
            Head {
                arrowhead: Arrowhead::Open,
                points: head_points(tip, direction),
            },
            Head {
                arrowhead: Arrowhead::Open,
                points: head_points(behind, direction),
            },
        ];
    }
    let arrowhead = if relation.support {
        Arrowhead::Filled
    } else if relation.context {
        Arrowhead::Hollow
    } else {
        return Vec::new();
    };
    vec![Head {
        arrowhead,
        points: head_points(tip, direction),
    }]
}

/// The unit direction from `a` to `b`, or down when they are one point.
fn direction(a: Point, b: Point) -> (f32, f32) {
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    let length = dx.hypot(dy);
    if length < f32::EPSILON {
        (0.0, 1.0)
    } else {
        (dx / length, dy / length)
    }
}

/// The link's edge along `points`, from its `from` symbol to its `to`: the
/// heads of what runs forward at the end, of what runs back at the start,
/// and the line stopping at the base of a closed head.
pub(crate) fn edge(link: &af_gsn::architecture::Link, mut points: Vec<Point>) -> DiagramEdge {
    let n = points.len();
    let tip = points[n - 1];
    let forward = heads(link.forward, tip, direction(points[n - 2], tip));
    let start = points[0];
    let backward = heads(link.backward, start, direction(points[1], start));
    // A closed head hides the line under it, so the line stops at its base.
    let base = |head: &Head| Point {
        x: (head.points[1].x + head.points[2].x) / 2.0,
        y: (head.points[1].y + head.points[2].y) / 2.0,
    };
    if let [only] = forward.as_slice()
        && only.arrowhead != Arrowhead::Open
    {
        points[n - 1] = base(only);
    }
    if let [only] = backward.as_slice()
        && only.arrowhead != Arrowhead::Open
    {
        points[0] = base(only);
    }
    let mut forward = forward.into_iter();
    let main = forward.next().unwrap_or(Head {
        arrowhead: Arrowhead::Open,
        points: [tip; 3],
    });
    let more: Vec<Head> = forward.chain(backward).collect();
    let bounds = more
        .iter()
        .fold(bounds_of(&points, &main.points), |bounds, head| {
            bounds.union(&bounds_of(&head.points, &head.points))
        });
    DiagramEdge {
        relationship: link.id.clone(),
        from: link.from.clone(),
        to: link.to.clone(),
        to_relationship: false,
        kind: if link.forward.support {
            EdgeKind::SupportedBy
        } else {
            EdgeKind::InContextOf
        },
        style: LineStyle::Solid,
        points,
        arrowhead: main.arrowhead,
        head: main.points,
        placement: Placement::Below,
        acps: Vec::new(),
        multiplicity: None,
        cross: None,
        heads: more,
        bounds,
    }
}
