//! Where a line's assurance claim points and its cross of defeat stand.

use crate::Style;
use crate::layout::balls::{BALL_RUN, BallPlaces};
use crate::layout::labels::{acp_label_reach, acp_slot};
use crate::layout::lines::{along, straight_end};
use crate::layout::measures::ARROW_LENGTH;
use crate::layout::near::{Around, Near, Nearby, SquareLines, Taken};
use crate::layout::size::role_style;
use crate::layout::tree::Link;
use crate::model::{
    AcpMark, Arrowhead, Cross, DiagramEdge, DiagramNode, Point, Rect, TextLine, TextRole,
};
use crate::text::Shaper;
use crate::work::Work;
use af_gsn::view::View;
use std::cell::OnceCell;
use std::collections::{HashMap, HashSet};

/// Half the side of an ACP's square.
pub(crate) const ACP_HALF: f32 = 7.0;

/// Between an ACP's square and its label.
pub(crate) const ACP_GAP: f32 = 4.0;

/// Around an ACP's label, kept clear of every line and node.
pub(crate) const ACP_CLEAR: f32 = 2.0;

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
/// other side, above or below it, at one of its corners, or below both of
/// two nodes side by side (#2021), then with the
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
/// of the lines. Once `work` is spent the points left are placed as before
/// #754, whatever they cover.
#[allow(clippy::too_many_arguments)]
pub(crate) fn place_acps(
    view: &View,
    nodes: &[DiagramNode],
    edges: &mut [DiagramEdge],
    around: &OnceCell<Around>,
    balls: &BallPlaces,
    stubs: bool,
    work: &Work<'_>,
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
        // Below both of two nodes side by side, where above them is taken.
        let mut under = None;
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
            if let (true, Some(a), Some(b)) = (side_by_side, shape(&edge.from), shape(&edge.to)) {
                let bottom = a.bottom().max(b.bottom());
                under = Some((middle.x - width / 2.0, bottom + ACP_GAP + ascent * size));
            }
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
                    // Each place tried, with all that was read for the last.
                    .take_while(|_| work.spend(1 + taken.near.read()))
                    .filter(|(step, placed)| taken.square_clear(placed, index, *step > 0, lines))
                    .find_map(|&(step, placed)| {
                        let drawn = (step == 0).then(|| (preferred.clone(), false));
                        drawn
                            .into_iter()
                            .chain(around(placed))
                            .chain(under.map(|(x, baseline)| (label_at(x, baseline), true)))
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
        // Nor is room asked for once the work is spent: the points left stay
        // where they are drawn first.
        let found = clear.is_some() || !work.spend(0);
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
            description: acp.description,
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
/// clear, at the middle; and there too once `work` is spent.
pub(crate) fn place_crosses(
    view: &View,
    links: &[Link],
    nodes: &[DiagramNode],
    edges: &mut [DiagramEdge],
    around: &OnceCell<Around>,
    work: &Work<'_>,
) {
    if !view.edges.iter().any(|edge| edge.defeated) {
        return;
    }
    // Everything by where it is: a case may have as many crosses as lines.
    let around = around.get_or_init(|| Around::new(nodes, edges));
    let mut marks = Marks::default();
    for edge in &*edges {
        for acp in &edge.acps {
            marks.placed(acp.square);
            marks.placed(acp.label.rough_box());
        }
        if let Some(ball) = &edge.multiplicity {
            marks.placed(Rect {
                x: ball.centre.x - ball.radius,
                y: ball.centre.y - ball.radius,
                width: 2.0 * ball.radius,
                height: 2.0 * ball.radius,
            });
            if let Some(label) = &ball.label {
                marks.placed(label.rough_box());
            }
        }
        if let Some(cross) = edge.cross {
            marks.placed(cross.bounds());
        }
    }
    let mut seen: HashSet<&str> = HashSet::new();
    for (index, link) in links.iter().enumerate() {
        let edge = &view.edges[link.edge];
        if !edge.defeated || !seen.insert(edge.relationship.as_str()) {
            continue;
        }
        let cross = cross_place(nodes, edges, around, &marks, work, index);
        marks.placed(cross.bounds());
        let edge = &mut edges[index];
        edge.bounds = edge.bounds.union(&cross.bounds());
        edge.cross = Some(cross);
    }
}

/// The boxes of the marks placed, by where they are.
#[derive(Default)]
struct Marks {
    near: Near,
    boxes: Vec<Rect>,
}

impl Marks {
    fn placed(&mut self, mark: Rect) {
        self.near.push(crate::route::corners(mark));
        self.boxes.push(mark);
    }
}

/// Where the cross on `edges[own]` goes, as [`place_crosses`] says.
fn cross_place(
    nodes: &[DiagramNode],
    edges: &[DiagramEdge],
    around: &Around,
    marks: &Marks,
    work: &Work<'_>,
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
    let clear = |cross: &Cross| {
        let drawn = cross.bounds();
        let area = Rect {
            x: drawn.x - CROSS_CLEAR,
            y: drawn.y - CROSS_CLEAR,
            width: drawn.width + 2.0 * CROSS_CLEAR,
            height: drawn.height + 2.0 * CROSS_CLEAR,
        };
        !around.nodes.any(&area, |at| nodes[at].covered_by(&area))
            && !marks.near.any(&area, |at| area.overlaps(&marks.boxes[at]))
            && !around.runs.any(&area, |at| {
                edges[at].relationship != *relationship
                    && crate::check::crosses(&around.lines[at], &area)
            })
    };
    std::iter::once(0.0)
        .chain((1..=CROSS_STEPS).flat_map(|step| {
            let by = step as f32 * CROSS_ARM;
            [by, -by]
        }))
        .filter(|at| *at <= on && *at >= -back)
        .take_while(|_| work.spend(1 + around.read() + marks.near.read()))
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
