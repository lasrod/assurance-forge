//! The marks on a line, the text of a dome, and a line with no way round.

use super::acps::ACP_CLEAR;
use super::balls::BallPlaces;
use super::lines::{fallback_path, straight_path};
use super::measures::{DIAMOND, GROUP_GAP, PADDING};
use super::near::{Around, Nearby, SquareLines, Taken};
use super::size::{into_arch, role_style};
use crate::Style;
use crate::model::{
    AcpMark, Arrowhead, Decorator, DiagramEdge, DiagramNode, LineStyle, Placement, Point, Rect,
    Shape, ShapeKind, TextLine, TextRole,
};
use crate::text::Line;
use af_gsn::view::{EdgeKind, NodeKind};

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
            description: false,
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
