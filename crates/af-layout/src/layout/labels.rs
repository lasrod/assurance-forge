//! Room for the labels beside a line: how far each reaches, and the rows and
//! columns moved apart where one would not fit.

use crate::Style;
use crate::layout::acps::{ACP_CLEAR, ACP_GAP, ACP_HALF};
use crate::layout::balls::{BALL_GAP, BALL_LABEL_GAP, BALL_RADIUS, ball_label};
use crate::layout::lines::Route;
use crate::layout::measures::{ARROW_LENGTH, V_GAP};
use crate::layout::size::role_style;
use crate::layout::tree::{Link, Placed};
use crate::model::{DiagramEdge, DiagramNode, Rect, TextRole};
use crate::text::Shaper;
use af_gsn::view::View;
use std::collections::HashMap;

/// What the marks on one link's line need beside it and above its row
/// (#818).
#[derive(Clone, Copy, Default)]
pub(crate) struct LineMarks {
    /// How far the widest assurance claim point's label beside the line
    /// reaches from it, the square's half and the gap included; nothing for
    /// a line without one.
    pub(crate) acp_reach: f32,
    /// How far the ball's label beside the line reaches from it; nothing
    /// for a line without one.
    pub(crate) ball_reach: f32,
    /// The room above the row the line runs down into that its marks'
    /// labels need (`room_for_labels`).
    pub(crate) room: f32,
}

/// The marks on each link's line: the points counted once for every line
/// of their relationship, as `place_acps` counts them.
pub(crate) fn line_marks(
    view: &View,
    links: &[Link],
    shaper: &Shaper<'_>,
    style: Style,
) -> Vec<LineMarks> {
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
pub(crate) fn acp_label_reach(shaper: &Shaper<'_>, style: Style) -> (f32, f32) {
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
pub(crate) fn acp_slot(shaper: &Shaper<'_>, style: Style) -> f32 {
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
pub(crate) fn straight_runs(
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
pub(crate) fn fits(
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
pub(crate) fn label_areas(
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
