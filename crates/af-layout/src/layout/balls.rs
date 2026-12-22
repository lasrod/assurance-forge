//! Where the ball of a line's multiplicity stands, and its label.

use crate::Style;
use crate::layout::lines::back_from_end;
use crate::layout::measures::{ARROW_LENGTH, ARROW_RUN, CHOICE_LABEL_GAP, CHOICE_WIDTH, SIDE_GAP};
use crate::layout::near::{Around, Near};
use crate::layout::size::role_style;
use crate::layout::tree::{Link, Target};
use crate::model::{
    Arrowhead, Decorator, DiagramEdge, DiagramNode, MultiplicityMark, Point, Rect, TextLine,
    TextRole,
};
use crate::text::Shaper;
use af_gsn::view::{MultiplicityKind, NodeKind, View};
use std::cell::OnceCell;

/// Where the balls go, placed after the assurance claim points: each
/// circle, and both places of each label.
#[derive(Default)]
pub(crate) struct BallPlaces {
    pub(crate) circles: Vec<Rect>,
    pub(crate) labels: Vec<Rect>,
}

/// The places of the balls `place_balls` draws.
pub(crate) fn ball_places(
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

/// The radius of a ball of multiplicity or optionality.
pub(crate) const BALL_RADIUS: f32 = 4.0;

/// Between a ball and the base of the arrowhead after it.
pub(crate) const BALL_GAP: f32 = 3.0;

/// The straight run at the end of a line that carries a ball: the
/// arrowhead's, then the ball with a gap on each side, so the ball is never
/// on a bend.
pub(crate) const BALL_RUN: f32 = ARROW_RUN + BALL_GAP + 2.0 * BALL_RADIUS + BALL_GAP;

/// Between a ball and its label.
pub(crate) const BALL_LABEL_GAP: f32 = 4.0;

/// Between a ball's label and the node a line across leaves.
const BALL_LABEL_MARGIN: f32 = 8.0;

/// A ball's label as it is drawn: one line, its spaces collapsed.
pub(crate) fn ball_label(view: &View, edge: usize) -> Option<String> {
    let ball = view.edges[edge].multiplicity.as_ref()?;
    let text = ball.label.as_deref()?;
    (ball.kind == MultiplicityKind::Many)
        .then(|| text.split_whitespace().collect::<Vec<_>>().join(" "))
}

/// What the label of the ball on the line into each node needs (E13).
pub(crate) struct BallRoom {
    /// How far a node in a lane stands from the node it is beside: room
    /// for the ball beside an assurance claim point at the line's middle,
    /// and for a label the arrowhead, the ball, the label and a margin. A
    /// line into a lane runs across, and its label lies along it, between
    /// the two.
    pub(crate) lane: Vec<f32>,
    /// How far a node in a row reaches to each side of its centre, where
    /// the line into it ends: the ball and the label beside it.
    pub(crate) row: Vec<f32>,
}

pub(crate) fn ball_room(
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
pub(crate) fn place_balls(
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
