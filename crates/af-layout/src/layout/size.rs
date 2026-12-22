//! The size of a node, from its kind and its text wrapped in its shape.

use crate::layout::marks::{away_compartment, baseline_in, decorate, public_inside};
use crate::layout::measures::{
    ARCH_RATIO, CHOICE_HEIGHT, CHOICE_WIDTH, COMPARTMENT_INSET, CONTEXT_RADIUS, ELLIPSE_TEXT_WIDTH,
    GROUP_GAP, LETTER_GAP, MIN_ELLIPSE_WIDTH, MIN_HEIGHT, NODE_WIDTH, PADDING, PUBLIC_GAP,
    REFERENCE_TAB_HEIGHT, REFERENCE_TAB_WIDTH, SEMICIRCLE_RATIO, SKEW, SOLUTION_TEXT_WIDTHS,
    SYMBOL_HEIGHT, TAB_HEIGHT,
};
use crate::layout::{Lines, Sized};
use crate::model::{Rect, Shape, ShapeKind, TextLine, TextRole};
use crate::text::{Font, Line, Shaper};
use crate::{Cache, Style};
use af_gsn::view::{Node, NodeKind};
use std::borrow::Cow;
use std::f32::consts::SQRT_2;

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
    if let Some(statement) = node.statement.as_deref()
        && !statement.trim().is_empty()
        && Some(statement) != name
    {
        texts.push((TextRole::Statement, Cow::from(statement)));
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
pub(crate) fn wrapped(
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
pub(crate) fn letter_left(width: f32, letter_width: f32) -> f32 {
    width - letter_width - LETTER_GAP
}

/// How far below a dome's top its arch is at `x`, as a share of the arch's
/// height: 0 at the middle, 1 at the ends.
pub(crate) fn arch_depth(width: f32, x: f32) -> f32 {
    let half = width / 2.0;
    let along = ((x - half) / half).clamp(-1.0, 1.0);
    1.0 - (1.0 - along * along).sqrt()
}

/// How far the text block of a dome `half` wide by `arch` high is raised
/// into its arch: each line as far as the arch is wide enough for it with
/// its padding at the line's top, and the block at most to `PADDING` below
/// the arch's top.
pub(crate) fn into_arch(lines: &Lines, half: f32, arch: f32, style: Style) -> f32 {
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

pub(crate) fn size(node: &Node, shaper: &Shaper<'_>, style: Style, cache: &mut Cache) -> Sized {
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
