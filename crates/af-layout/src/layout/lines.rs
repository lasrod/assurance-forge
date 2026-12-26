//! The path of each line: in the tree's bands and lanes, or around the nodes.

use crate::layout::balls::BALL_RUN;
use crate::layout::measures::{
    ARROW_HALF_WIDTH, ARROW_LENGTH, ARROW_RUN, COLUMN, CURVE_STEPS, LANE_PAD, LOOP, V_GAP,
};
use crate::layout::tree::{Link, Side, Slot, Target, Tree};
use crate::model::{
    Arrowhead, Decorator, DiagramEdge, DiagramNode, LineStyle, Placement, Point, Rect,
};
use crate::route::{self, Dir, Port, Runs, Zones};
use crate::work::Work;
use af_gsn::view::{EdgeKind, View};
use std::collections::HashMap;

/// How a link's line runs.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Route {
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
pub(crate) fn placed(route: Route) -> bool {
    !matches!(route, Route::Straight)
}

pub(crate) fn route(view: &View, links: &[Link], tree: &Tree, i: usize) -> Route {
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
pub(crate) fn straight_path(from: &DiagramNode, aim: Point) -> Vec<Point> {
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
pub(crate) fn fallback_path(from: &DiagramNode, to: &DiagramNode) -> Vec<Point> {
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
pub(crate) fn paths(
    view: &View,
    links: &[Link],
    tree: &Tree,
    routes: &[Route],
    nodes: &[DiagramNode],
    band_top: &[f32],
    keep_off: &[(usize, Rect)],
    work: &Work<'_>,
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
        |from: usize, to: Option<usize>, starts: &[Port], ends: &[Port], runs: &mut Runs<'_>| {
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
    let mut runs = Runs::new(work);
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
    if !matches!(arrowhead, Arrowhead::Open | Arrowhead::None)
        && let Some(last) = path.last_mut()
    {
        *last = base;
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

/// The straight run a line ends with down into a node: its `x`, and where
/// the run starts and ends, top to bottom. None for a line that does not
/// end running down.
pub(crate) fn straight_end(points: &[Point]) -> Option<(f32, f32, f32)> {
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
pub(crate) fn along(points: &[Point], from_middle: f32) -> (Point, bool) {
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
