//! The marks of a node: its decorators, an away element's compartment, and the
//! marks of a contract, a public element and what is off the diagram.

use crate::layout::Sized;
use crate::layout::measures::{
    CHOICE_LABEL_GAP, COMPARTMENT_INSET, COMPARTMENT_PAD, CONTEXT_RADIUS, CONTRACT_HEIGHT,
    CONTRACT_TAB_HEIGHT, DIAMOND, LETTER_GAP, PUBLIC_GAP, PUBLIC_INSET, SYMBOL_GAP, SYMBOL_HEIGHT,
    SYMBOL_WIDTH, TAB_HEIGHT, TAB_WIDTH,
};
use crate::layout::size::{arch_depth, letter_left, role_style, wrapped};
use crate::model::{
    AwayMark, Cross, Decorator, OffDiagram, Point, Rect, Shape, ShapeKind, TextLine, TextRole,
};
use crate::text::{Font, Shaper};
use crate::{Cache, Style};
use af_gsn::view::{Node, NodeKind};
use std::f32::consts::FRAC_1_SQRT_2;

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
    if node.kind == NodeKind::Choice
        && let Some(statement) = node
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
pub(crate) fn off_diagram_mark(
    sized: &mut Sized,
    mark: &OffDiagram,
    shaper: &Shaper<'_>,
    style: Style,
) {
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
