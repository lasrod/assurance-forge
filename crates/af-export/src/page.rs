//! The interactive page (X3 of `docs/roadmap/diagram-export.md`): one HTML
//! file a reader opens from disk or a site serves, holding the viewer, its
//! style, the measured faces subset to the characters drawn, and the data:
//! the drawing of DX1 as an SVG tree (DX11 b), each node's details and the
//! argument as the Argument Navigator nests it (DX13), under the format of
//! DX22.
//!
//! The viewer is the interface's (`ui/src/viewer/`), handed in built: its
//! script and its style. Nothing here draws but `af-layout`, and the data
//! carries codes and the case's text, never sentences (DX23).
//!
//! The file carries its own Content-Security-Policy, which allows only the
//! SHA-256 of its one script and of its one style, fonts and images as
//! `data:` URLs, and nothing else: no request leaves the page (DX14). Its
//! data block is written with every `<`, `>` and `&` and U+2028 and U+2029
//! escaped, so no text of the case can end the block or open a comment in
//! it (DX14).

use std::fmt::Write as _;

use af_gsn::view::{EdgeKind, NodeKind, View};
use af_layout::svg::{self, Content, Element, Theme, Words};
use af_layout::{Diagram, Engine, TextRole};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use sha2::{Digest as _, Sha256};

use crate::{FAMILIES, Refusal, Used};

/// The data's format and the major version this crate writes (DX22). A
/// viewer reads every minor of its major and refuses another; a minor only
/// adds fields a viewer can do without, so it carries no number.
pub const FORMAT: &str = "af-diagram";
pub const VERSION: u32 = 1;

/// The `id` of the element the page's one diagram is mounted on, which a
/// link to a node names first (DX21: `#case.G1`).
pub const ELEMENT_ID: &str = "case";

/// The `id` of the data block.
pub const DATA_ID: &str = "af-data";

/// The viewer as the interface built it (`ui/src/viewer/`): a classic
/// script and a style sheet, put in the page as written.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Viewer {
    pub script: String,
    pub style: String,
}

/// An interactive page without its faces: what [`assemble`] writes once
/// [`crate::pack`] has subset them. It crosses to the browser's export
/// module as JSON, as an SVG file does (DX3).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Page {
    /// The page's `<title>`: the diagram's title in the interface's words.
    pub title: String,
    /// The language of the words and of the case's text, a BCP 47 tag.
    pub language: String,
    /// What the file says of the faces it carries, then their licence.
    pub licence: String,
    /// The data block's text: the data as JSON, escaped (DX14).
    pub data: String,
    /// The viewer's script.
    pub script: String,
    /// The page's style without the faces' rules: the colours, light and
    /// dark, as `--af-*` custom properties (DX20), the drawing's class
    /// rules, then the viewer's.
    pub style: String,
    /// What each face draws, in the order of [`FaceName::ALL`](af_layout::FaceName::ALL).
    pub faces: [Option<Used>; 5],
}

/// The kind of a node as the data names it: a code the viewer words
/// (DX23).
pub fn kind_code(kind: NodeKind) -> &'static str {
    match kind {
        NodeKind::Goal => "goal",
        NodeKind::Strategy => "strategy",
        NodeKind::Solution => "solution",
        NodeKind::Context => "context",
        NodeKind::Assumption => "assumption",
        NodeKind::Justification => "justification",
        NodeKind::ModuleReference => "moduleReference",
        NodeKind::ContractReference => "contractReference",
        NodeKind::Choice => "choice",
        NodeKind::Neutral => "neutral",
        NodeKind::Module => "module",
        NodeKind::Contract => "contract",
    }
}

/// A diagram the page shows: the diagram shown, or an argument package's
/// when the page carries every module as a view (X4, DX6).
pub struct Shown<'a> {
    pub view: &'a View,
    pub diagram: &'a Diagram,
    /// The diagram's title and description, in the interface's words.
    pub title: &'a str,
    /// `title` cut where it quotes the case's text, each text with its
    /// language (WCAG 3.1.2, #1190).
    pub title_parts: &'a [TitlePart],
    pub description: &'a str,
    /// The argument package it is the diagram of; `None` for the whole
    /// case.
    pub module: Option<Module>,
    /// Whether it is the architecture view of its module or of the whole
    /// case (contracts plan CA9), not an argument view.
    pub architecture: bool,
}

/// A location of a piece of evidence, as written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Location {
    pub text: String,
    /// The `lang` of the value read (WCAG 3.1.2, #1190): `None` for none,
    /// which the viewer marks English (#1307).
    pub language: Option<String>,
}

/// A piece of a diagram's title.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TitlePart {
    pub text: String,
    /// The `lang` of a text of the case, its `None` for one with none,
    /// which the viewer marks English (#1307); `None` for the interface's
    /// words, which are in the page's.
    pub language: Option<Option<String>>,
}

/// An argument package as a view of the page names it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Module {
    /// The SACM id.
    pub id: String,
    /// The module identifier (MX5), which an away element's compartment
    /// and a module reference draw.
    pub identifier: String,
    /// Its name (T2); `None` when it has none.
    pub name: Option<String>,
}

/// What readers can see (X4 of `docs/roadmap/diagram-export.md`, the
/// dialog's checkboxes), beyond the argument as drawn and the details and
/// the outline of X3. The data carries each only when it is chosen; a
/// viewer shows what the data carries. Modules are the views of
/// [`page`]'s `modules`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Reading {
    /// The language the case's texts are read and drawn in, where it is not
    /// the words' (#1690): [`svg::Words::texts`].
    pub texts: Option<String>,
    /// Each node's description: its statement, as T3 reads it in the
    /// export's language and Element Properties names it.
    pub descriptions: bool,
    /// The glossary's terms the diagrams use, and where (L5).
    pub glossary: Option<Glossary>,
    /// Each node's SACM class and assertion declaration, by its SACM id.
    pub sacm: Option<std::collections::HashMap<String, Sacm>>,
    /// Each piece of evidence's locations (X7, DX15), by its SACM id, as
    /// written: the viewer makes a link only of a web address.
    pub locations: Option<std::collections::HashMap<String, Vec<Location>>>,
    /// The problem list's errors and warnings at the revision exported (X7,
    /// DX16), each a code the viewer words.
    pub problems: Option<Vec<Problem>>,
    /// The review's open findings (X7, DX16), without who filed them.
    pub findings: Option<Vec<Finding>>,
}

/// A problem as the data carries it (X7, DX16): its code and arguments,
/// which the viewer words as the app does (DX23), and the elements it names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Problem {
    /// Such as `AF-GSN-010`.
    pub code: String,
    /// The requirement it enforces, a code: `GSN3-CORE-014`.
    pub requirement: Option<String>,
    pub severity: Severity,
    /// The values its words take, by name.
    pub arguments: Vec<(String, Argument)>,
    /// What it is about, the first the one to show.
    pub elements: Vec<Named>,
}

/// How much a problem matters: an export carries errors and warnings only.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Severity {
    Error,
    Warning,
}

impl Severity {
    /// The code the data writes.
    pub fn code(self) -> &'static str {
        match self {
            Severity::Error => "error",
            Severity::Warning => "warning",
        }
    }
}

/// A value of a problem's words.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Argument {
    Text(String),
    Count(u64),
}

/// An element a problem names: its SACM id, and its identifier and kind
/// where the diagram draws it, or a module's identifier (MX5).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Named {
    pub id: String,
    pub identifier: Option<String>,
    pub kind: Option<NodeKind>,
}

/// An open finding of the review (X7, DX16): what it says and the guidelines
/// it cites, never who filed it, when, or with what (names are personal
/// data; DL18).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finding {
    /// `F1`, `F2`, …
    pub id: String,
    /// The SACM id of its node.
    pub node: String,
    /// Each guideline it cites, with its title in the catalogue.
    pub guidelines: Vec<(String, Option<String>)>,
    pub problem: String,
    pub repair: Option<String>,
    /// Its node, or a guideline it cites, has changed since it was filed
    /// (FI4).
    pub stale: bool,
}

/// The case's glossary as an export reads it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Glossary {
    /// Every term of the case's glossary, in its order (L1).
    pub terms: Vec<Term>,
    /// Where each node's statement uses a term (L3), by the node's SACM id:
    /// the bytes of the statement and the term's SACM id, in text order,
    /// as the layout's term marks number them.
    pub uses: std::collections::HashMap<String, Vec<(std::ops::Range<usize>, String)>>,
}

/// A term of the glossary (L2): its definition in the export's language.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Term {
    /// The SACM id.
    pub id: String,
    /// `term` or `expression`: a code (§10.10, §10.11).
    pub kind: &'static str,
    pub name: Option<String>,
    /// The `lang` of its name (WCAG 3.1.2, #1190): `None` for none.
    pub name_language: Option<String>,
    /// The text matched in statements, in no language (LG7).
    pub value: String,
    pub definition: Option<String>,
    /// The `lang` of its definition: of the value read, which is another
    /// language's where the export's has none (LG5).
    pub definition_language: Option<String>,
}

/// A node's SACM element: its class as the metamodel spells it (`Claim`,
/// `ArgumentReasoning`, `ArtifactReference`) and its assertion declaration
/// (`asserted`, `needsSupport`, …) when it has one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sacm {
    pub class: String,
    pub declaration: Option<String>,
}

/// A box as the data carries it: x, y, width and height, to a hundredth.
fn area(x: f32, y: f32, width: f32, height: f32) -> Value {
    json!([round(x), round(y), round(width), round(height)])
}

/// The byte `at` of `text` as JavaScript counts: UTF-16 code units.
fn utf16(text: &str, at: usize) -> usize {
    text.get(..at)
        .map_or(0, |before| before.encode_utf16().count())
}

/// What the data says of each node's problems and findings (X7): the index
/// in the data's `problems` and `findings` of each that names it, by its
/// SACM id.
#[derive(Default)]
struct OnNodes {
    problems: std::collections::HashMap<String, Vec<usize>>,
    findings: std::collections::HashMap<String, Vec<usize>>,
}

/// Where a node's problem mark is centred (X7, as the canvas's PL4): the top
/// right corner of its shape; on an ellipse or a circle, the point of the
/// curve half way round to the right; on a dome, its right side where the
/// arch meets it. A public node's decorator is at its top right too (R26),
/// and the mark never covers it (#1022): where it would, the mark on an
/// ellipse or a circle goes down the curve until it is below the decorator,
/// while it stays above the middle of the side, where a line of context
/// arrives; on any other shape, or further down than that, it rises until
/// it is above the decorator. A defeated node's cross reaches its corners
/// too, and the mark gives way to it as well (#1035, `clear_of_cross`), and
/// to the diagram's `edges` that meet the node.
fn mark_point(drawn: &af_layout::DiagramNode, edges: &[af_layout::DiagramEdge]) -> Value {
    let r = drawn.shape.rect;
    let round_shape = matches!(
        drawn.shape.kind,
        af_layout::ShapeKind::Ellipse | af_layout::ShapeKind::Circle
    );
    let at = match drawn.shape.kind {
        _ if round_shape => af_layout::Point {
            x: r.x + r.width / 2.0 * (1.0 + std::f32::consts::FRAC_1_SQRT_2),
            y: r.y + r.height / 2.0 * (1.0 - std::f32::consts::FRAC_1_SQRT_2),
        },
        af_layout::ShapeKind::Dome { height } => af_layout::Point {
            x: r.x + r.width,
            y: r.y + height.min(r.height),
        },
        _ => af_layout::Point {
            x: r.x + r.width,
            y: r.y,
        },
    };
    let parts: Vec<af_layout::Rect> = drawn
        .decorators
        .iter()
        .flat_map(|decorator| match *decorator {
            af_layout::Decorator::Public { symbol, tab } => vec![tab, symbol],
            _ => Vec::new(),
        })
        .collect();
    let meets = |at: af_layout::Point| parts.iter().any(|part| mark_meets(at, part));
    let point = |at: af_layout::Point| json!([round(at.x), round(at.y)]);
    let strokes: Vec<[af_layout::Point; 2]> = drawn
        .decorators
        .iter()
        .flat_map(|decorator| match decorator {
            af_layout::Decorator::Defeated { cross } => cross.strokes.to_vec(),
            _ => Vec::new(),
        })
        .collect();
    if !strokes.is_empty() {
        return point(clear_of_cross(drawn, at, &strokes, &parts, edges));
    }
    if !meets(at) {
        return point(at);
    }
    if round_shape {
        let (a, b) = (r.width / 2.0, r.height / 2.0);
        let middle = r.y + b;
        let y = parts
            .iter()
            .map(af_layout::Rect::bottom)
            .fold(f32::MIN, f32::max)
            + MARK_HALF
            + MARK_CLEAR;
        // Below the decorator by the clearance, so clear of it by
        // construction: not measured again, which rounding could put a
        // hair inside.
        if y + MARK_HALF + MARK_CLEAR <= middle {
            let rise = (middle - y) / b;
            return point(af_layout::Point {
                x: r.x + a + a * (1.0 - rise * rise).max(0.0).sqrt(),
                y,
            });
        }
    }
    let top = parts.iter().map(|part| part.y).fold(f32::MAX, f32::min);
    point(af_layout::Point {
        x: at.x,
        y: top - MARK_HALF - MARK_CLEAR,
    })
}

/// Where a defeated node's mark is (#1035): GSN's cross spans the whole
/// shape, from corner to corner (DF3, Table 1:6-1), and is never shortened;
/// the mark, which is not notation, gives way. Its ink keeps `MARK_CLEAR`
/// from each stroke's ink, from a public decorator's `parts` as any mark
/// does, from an away element's letter, from the middle of the right side,
/// where a line of context arrives, and from each line of `edges` that
/// arrives at the node or leaves it, as the layout draws it (a node in the
/// context of several has their lines arriving beside the middle of its
/// side, at af-layout's ports): at `corner` if that is clear; else at the
/// first place down the
/// outline from there that is, the curve of an ellipse or a circle, the
/// right side of any other shape, above the middle of the side, where a
/// line of context arrives; else straight up from `corner` until it is
/// clear. The canvas's rule (`problemMarkCentre`), in the diagram's units,
/// in which the viewer's mark is drawn.
fn clear_of_cross(
    drawn: &af_layout::DiagramNode,
    corner: af_layout::Point,
    strokes: &[[af_layout::Point; 2]],
    parts: &[af_layout::Rect],
    edges: &[af_layout::DiagramEdge],
) -> af_layout::Point {
    let r = drawn.shape.rect;
    // The lines that meet the node: each piece of their line, and the sides
    // of an arrowhead whose tip is on it.
    let lines: Vec<[af_layout::Point; 2]> = edges
        .iter()
        .flat_map(|edge| {
            let arrives = !edge.to_relationship && edge.to == drawn.id;
            let mut pieces: Vec<[af_layout::Point; 2]> = Vec::new();
            if arrives || edge.from == drawn.id {
                pieces.extend(edge.points.windows(2).map(|pair| [pair[0], pair[1]]));
            }
            if arrives {
                pieces.extend((0..3).map(|index| [edge.head[index], edge.head[(index + 1) % 3]]));
            }
            pieces
        })
        .collect();
    let (a, b) = (r.width / 2.0, r.height / 2.0);
    let middle = r.y + b;
    // An away element's letter, in the box af-layout keeps for it, and the
    // middle of the right side, where a line of context arrives.
    let others: Vec<af_layout::Rect> = drawn
        .decorators
        .iter()
        .filter_map(|decorator| match *decorator {
            af_layout::Decorator::Letter {
                x, baseline, size, ..
            } => Some(af_layout::Rect {
                x,
                y: baseline - size,
                width: size,
                height: size * 1.25,
            }),
            _ => None,
        })
        .chain([af_layout::Rect {
            x: r.right(),
            y: middle,
            width: 0.0,
            height: 0.0,
        }])
        .collect();
    let reach = MARK_CLEAR + CROSS_WIDTH / 2.0;
    let line_reach = MARK_CLEAR + LINE_WIDTH / 2.0;
    let clear = |at: af_layout::Point| {
        strokes
            .iter()
            .all(|&[a, b]| stroke_to_mark(a, b, at) >= reach)
            && lines
                .iter()
                .all(|&[a, b]| stroke_to_mark(a, b, at) >= line_reach)
            && !parts.iter().chain(&others).any(|part| mark_meets(at, part))
    };
    if clear(corner) {
        return corner;
    }
    let round_shape = matches!(
        drawn.shape.kind,
        af_layout::ShapeKind::Ellipse | af_layout::ShapeKind::Circle
    );
    // Bounded, and ended by a value that is not a number as by one below
    // the middle.
    for step in 1..=MARK_SLIDE_STEPS {
        let y = corner.y + f32::from(step) * MARK_STEP;
        if matches!(
            (y + MARK_HALF + MARK_CLEAR).partial_cmp(&middle),
            None | Some(std::cmp::Ordering::Greater)
        ) {
            break;
        }
        let x = if round_shape {
            let rise = (middle - y) / b;
            r.x + a + a * (1.0 - rise * rise).max(0.0).sqrt()
        } else {
            r.right()
        };
        let at = af_layout::Point { x, y };
        if clear(at) {
            return at;
        }
    }
    (1..=MARK_RISE_STEPS)
        .map(|step| af_layout::Point {
            x: corner.x,
            y: corner.y - f32::from(step) * MARK_STEP,
        })
        .find(|&at| clear(at))
        .unwrap_or(corner)
}

/// How far `p` is from the segment `a`-`b`.
fn to_segment(p: af_layout::Point, a: af_layout::Point, b: af_layout::Point) -> f32 {
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    let length = dx * dx + dy * dy;
    let t = if length > 0.0 {
        (((p.x - a.x) * dx + (p.y - a.y) * dy) / length).clamp(0.0, 1.0)
    } else {
        0.0
    };
    (a.x + t * dx - p.x).hypot(a.y + t * dy - p.y)
}

/// Which side of `o`-`p` the point `q` is on: the sign of their cross product.
fn side(o: af_layout::Point, p: af_layout::Point, q: af_layout::Point) -> f32 {
    (p.x - o.x) * (q.y - o.y) - (p.y - o.y) * (q.x - o.x)
}

/// How far the segment `a`-`b` is from the segment `c`-`d`, 0 where they meet.
/// Two on one line meet only where an end of one is on the other, which the
/// distances of the ends say.
fn segments_apart(
    a: af_layout::Point,
    b: af_layout::Point,
    c: af_layout::Point,
    d: af_layout::Point,
) -> f32 {
    let (of_c, of_d) = (side(a, b, c), side(a, b, d));
    let (of_a, of_b) = (side(c, d, a), side(c, d, b));
    let on_one_line = [of_a, of_b, of_c, of_d].iter().all(|&each| each == 0.0);
    if !on_one_line && of_c * of_d <= 0.0 && of_a * of_b <= 0.0 {
        return 0.0;
    }
    to_segment(a, c, d)
        .min(to_segment(b, c, d))
        .min(to_segment(c, a, b))
        .min(to_segment(d, a, b))
}

/// How far the segment `a`-`b` is from the ink of the viewer's mark centred
/// at `at`, 0 where it crosses it: the nearer of an error's circle and a
/// warning's triangle, so that one place serves either.
fn stroke_to_mark(a: af_layout::Point, b: af_layout::Point, at: af_layout::Point) -> f32 {
    let circle = (to_segment(at, a, b) - MARK_HALF).max(0.0);
    let corners = [
        af_layout::Point {
            x: at.x,
            y: at.y - MARK_HALF,
        },
        af_layout::Point {
            x: at.x + MARK_HALF_WIDTH,
            y: at.y + MARK_DOWN,
        },
        af_layout::Point {
            x: at.x - MARK_HALF_WIDTH,
            y: at.y + MARK_DOWN,
        },
    ];
    let edges = [0, 1, 2].map(|index| (corners[index], corners[(index + 1) % 3]));
    let sides = edges.map(|(c, d)| side(c, d, a));
    if sides.iter().all(|&each| each >= 0.0) || sides.iter().all(|&each| each <= 0.0) {
        return 0.0;
    }
    let triangle = edges
        .iter()
        .map(|&(c, d)| segments_apart(a, b, c, d))
        .fold(f32::INFINITY, f32::min);
    circle.min(triangle)
}

/// Whether the viewer's problem mark centred at `at` comes within
/// `MARK_CLEAR` of `part`: its ink, an error's circle `MARK_HALF` in radius
/// or a warning's triangle `MARK_HALF_WIDTH` to each side, `MARK_HALF` up
/// and `MARK_DOWN` down, is within that circle and that box.
fn mark_meets(at: af_layout::Point, part: &af_layout::Rect) -> bool {
    let boxed = at.x - MARK_HALF_WIDTH - MARK_CLEAR < part.right()
        && at.x + MARK_HALF_WIDTH + MARK_CLEAR > part.x
        && at.y - MARK_HALF - MARK_CLEAR < part.bottom()
        && at.y + MARK_DOWN + MARK_CLEAR > part.y;
    let near =
        (at.x.clamp(part.x, part.right()) - at.x).hypot(at.y.clamp(part.y, part.bottom()) - at.y);
    boxed || near < MARK_HALF + MARK_CLEAR
}

/// The viewer's problem mark about its centre, in the diagram's units: an
/// error's circle 8 in radius, a warning's triangle 8.5 to each side, 8 up
/// and 7 down.
const MARK_HALF: f32 = 8.0;
const MARK_HALF_WIDTH: f32 = 8.5;
const MARK_DOWN: f32 = 7.0;
/// Between the mark and the public decorator it keeps clear of: as far as
/// the decorator keeps from a round outline (af-layout's `PUBLIC_GAP`).
const MARK_CLEAR: f32 = 2.0;
/// The defeated cross's stroke width (`.af-cross` in af-diagram-1.css).
const CROSS_WIDTH: f32 = 1.5;
/// The widest a line is drawn, as the canvas keeps the mark from it: a
/// selected line's.
const LINE_WIDTH: f32 = 2.5;
/// How far a mark moves at a time while it looks for a clear place.
const MARK_STEP: f32 = 0.5;
/// The most steps it rises: far beyond any decorator, and an end with data
/// that is not a number.
const MARK_RISE_STEPS: u16 = 1000;
/// The most steps it slides down a side: past the middle of any node.
const MARK_SLIDE_STEPS: u16 = 20000;

/// The drawing, nodes and outline of `shown` drawn as `drawing` (DX11 b),
/// with what `reading` chooses; `glossary` gives each term's index in the
/// data's glossary, `on_nodes` each node's problems and findings (X7), and
/// `views` the argument packages the page shows, which an away element's
/// compartment, a module reference and another package's name open (X4),
/// each `true` for its architecture view (CA9), which a symbol of a module
/// of modules opens.
fn view_data(
    shown: &Shown<'_>,
    drawing: &Element,
    reading: &Reading,
    glossary: &std::collections::HashMap<&str, usize>,
    on_nodes: &OnNodes,
    views: &[(&str, bool)],
) -> Map<String, Value> {
    let (view, diagram) = (shown.view, shown.diagram);
    // The `<g>` of each node, in the drawing's order, which is the
    // diagram's.
    let elements: Vec<&str> = drawing
        .elements()
        .find(|element| element.attribute("class") == Some("af-nodes"))
        .map(|nodes| {
            nodes
                .elements()
                .map(|node| node.attribute("id").unwrap_or_default())
                .collect()
        })
        .unwrap_or_default();
    let mut nodes = Vec::new();
    let mut index = std::collections::HashMap::new();
    for (at, drawn) in diagram.nodes.iter().enumerate() {
        let Some(node) = view.nodes.iter().find(|node| node.id == drawn.id) else {
            continue;
        };
        // A shared leaf's copies (#996) are one node to the outline: its
        // first, as the canvas reveals the first.
        index.entry(node.id.as_str()).or_insert(nodes.len());
        let b = drawn.bounds;
        let mut entry = Map::new();
        entry.insert("id".into(), json!(node.id));
        // A copy of a shared leaf (#996): the node it is drawn under, which
        // a page showing a subset reads to show the copies under the nodes
        // shown.
        if let Some(under) = &drawn.copy_under {
            entry.insert("copyUnder".into(), json!(under));
        }
        entry.insert(
            "element".into(),
            json!(elements.get(at).copied().unwrap_or_default()),
        );
        entry.insert("kind".into(), json!(kind_code(node.kind)));
        entry.insert("identifier".into(), json!(node.identifier));
        // MX22: the module it is shown with, `[Module]G1`, where the whole
        // case tells two modules' nodes apart by it. A link (DX21) reads the
        // identifier itself.
        if let Some(module) = &node.module_shown {
            entry.insert("module".into(), json!(module));
        }
        if let Some(name) = &node.name {
            entry.insert("name".into(), json!(name));
            // Each case text with its language, null for none (#1190).
            entry.insert("nameLanguage".into(), json!(node.name_language));
        }
        let statement = node.statement.as_deref().filter(|_| reading.descriptions);
        if let Some(statement) = statement {
            entry.insert("statement".into(), json!(statement));
            entry.insert("statementLanguage".into(), json!(node.statement_language));
        }
        // The Argument Navigator's row, whatever is chosen: Descriptions is the details' (X4).
        if let Some(label) = row_label(
            &node.identifier,
            node.name.as_deref(),
            node.statement.as_deref(),
        ) {
            entry.insert("label".into(), json!(label));
            // Of the text it is: the name's, or the statement's.
            let language = if named(&node.identifier, node.name.as_deref()).is_some() {
                &node.name_language
            } else {
                &node.statement_language
            };
            entry.insert("labelLanguage".into(), json!(language));
        }
        entry.insert("undeveloped".into(), json!(node.undeveloped));
        entry.insert("uninstantiated".into(), json!(node.uninstantiated));
        entry.insert("public".into(), json!(node.public));
        entry.insert(
            "supportedByContract".into(),
            json!(node.supported_by_contract),
        );
        // GSN's defeated decorator (DF3, DF7): the Navigator says it (DF10).
        // Written only when true, so a page with no defeat is as before.
        if node.defeated {
            entry.insert("defeated".into(), json!(true));
        }
        if let Some(away) = &node.away {
            entry.insert("away".into(), json!({ "module": away.module_name }));
        }
        entry.insert(
            "bounds".into(),
            json!([round(b.x), round(b.y), round(b.width), round(b.height)]),
        );
        // The terms its statement uses (L5): where each is drawn, and, with
        // the description, where it is in the statement.
        if let Some(found) = reading.glossary.as_ref() {
            let uses = found.uses.get(&node.id);
            let terms: Vec<Value> = drawn
                .terms
                .iter()
                .filter_map(|mark| {
                    let term = *glossary.get(mark.term.as_str())?;
                    let mut used = Map::new();
                    used.insert("term".into(), json!(term));
                    used.insert(
                        "area".into(),
                        area(
                            mark.x,
                            mark.baseline - mark.size,
                            mark.width,
                            mark.size * 1.3,
                        ),
                    );
                    let range = uses
                        .and_then(|uses| uses.get(mark.occurrence as usize))
                        .filter(|(_, id)| *id == mark.term)
                        .map(|(range, _)| range);
                    if let (Some(statement), Some(range)) = (statement, range) {
                        used.insert("start".into(), json!(utf16(statement, range.start)));
                        used.insert("end".into(), json!(utf16(statement, range.end)));
                    }
                    Some(Value::Object(used))
                })
                .collect();
            if !terms.is_empty() {
                entry.insert("terms".into(), Value::Array(terms));
            }
        }
        if let Some(sacm) = reading.sacm.as_ref().and_then(|each| each.get(&node.id)) {
            let mut details = Map::new();
            details.insert("class".into(), json!(sacm.class));
            if let Some(declaration) = &sacm.declaration {
                details.insert("declaration".into(), json!(declaration));
            }
            entry.insert("sacm".into(), Value::Object(details));
        }
        if let Some(opens) = opens(drawn, views) {
            entry.insert("opens".into(), opens);
        }
        // X7: its evidence locations as written, and the problems and
        // findings on it, by their index in the data's lists, with where
        // the mark of the worst of them goes.
        if let Some(locations) = reading
            .locations
            .as_ref()
            .and_then(|each| each.get(&node.id))
            .filter(|locations| !locations.is_empty())
        {
            let texts: Vec<&str> = locations.iter().map(|each| each.text.as_str()).collect();
            let languages: Vec<_> = locations.iter().map(|each| &each.language).collect();
            entry.insert("locations".into(), json!(texts));
            entry.insert("locationLanguages".into(), json!(languages));
        }
        if let Some(found) = on_nodes.problems.get(&node.id) {
            entry.insert("problems".into(), json!(found));
        }
        if let Some(found) = on_nodes.findings.get(&node.id) {
            entry.insert("findings".into(), json!(found));
        }
        if on_nodes.problems.contains_key(&node.id) || on_nodes.findings.contains_key(&node.id) {
            entry.insert("mark".into(), mark_point(drawn, &diagram.edges));
        }
        nodes.push(Value::Object(entry));
    }
    // A challenger, a node joined by a neutral line, a node under itself
    // and a second line between the same two nodes are listed again only so
    // that the application's canvas reaches their lines (#1291): the page's
    // outline lists a second parent's premise or context again, as it did,
    // and these only where they are drawn. The challengers' and neutral
    // lines' rows are left out first, so that one of them does not take the
    // place of a context's or a premise's between the same two nodes; a
    // reference lists nothing under it, so leaving one out moves no other
    // row.
    let rows: Vec<_> = af_layout::outline(view)
        .into_iter()
        .filter(|row| {
            !row.reference
                || row.edge.is_some_and(|edge| {
                    matches!(
                        view.edges[edge].kind,
                        EdgeKind::SupportedBy | EdgeKind::InContextOf
                    )
                })
        })
        .collect();
    let repeated = af_layout::repeated(rows.iter().map(|row| (row.node, row.level, row.reference)));
    let outline: Vec<Value> = rows
        .into_iter()
        .zip(repeated)
        .filter(|(_, repeated)| !repeated)
        .map(|(row, _)| row)
        .filter_map(|row| {
            let at = *index.get(view.nodes[row.node].id.as_str())?;
            Some(json!({ "node": at, "level": row.level, "reference": row.reference }))
        })
        .collect();
    // Each line's ends, in the drawing's order (the `<g>`s of `af-edges`),
    // which the kit's `show` reads to draw the lines between the nodes it
    // shows (X5, DX12): a relationship's SACM id, and the SACM ids of the
    // node it is from and of the node, or the relationship, it points at.
    let edges: Vec<Value> = diagram
        .edges
        .iter()
        .map(|edge| {
            let mut entry = Map::new();
            entry.insert("relationship".into(), json!(edge.relationship));
            entry.insert("from".into(), json!(edge.from));
            entry.insert("to".into(), json!(edge.to));
            if edge.to_relationship {
                entry.insert("toRelationship".into(), json!(true));
            }
            Value::Object(entry)
        })
        .collect();
    let mut out = Map::new();
    out.insert("title".into(), json!(shown.title));
    if !shown.title_parts.is_empty() {
        let parts = shown.title_parts.iter().map(|part| match &part.language {
            Some(language) => json!({ "text": part.text, "language": language }),
            None => json!({ "text": part.text }),
        });
        out.insert("titleParts".into(), parts.collect());
    }
    if shown.architecture {
        out.insert("architecture".into(), json!(true));
    }
    out.insert("drawing".into(), tree(drawing));
    out.insert("nodes".into(), Value::Array(nodes));
    out.insert("outline".into(), Value::Array(outline));
    out.insert("edges".into(), Value::Array(edges));
    out
}

/// What a click on part of `drawn` opens, when the page shows that view
/// (X4): an away element's compartment its cited element's argument package
/// with that element selected (MX14), a module reference's tab and module
/// identifier the module it names (R27), a contract reference's two tabs
/// and identifier its contract module (R30), the name of another package a
/// node of a package's diagram belongs to (A6) that package with the node
/// selected, and a symbol of an architecture view its module, or the
/// architecture view of a module of modules (CA13). `None` when it opens
/// none of `views`.
fn opens(drawn: &af_layout::DiagramNode, views: &[(&str, bool)]) -> Option<Value> {
    let r = drawn.shape.rect;
    let line_area = |role: TextRole| {
        drawn
            .text
            .iter()
            .filter(|line| line.role == role)
            .map(|line| {
                area(
                    line.x,
                    line.baseline - line.size,
                    line.width,
                    line.size * 1.3,
                )
            })
            .collect::<Vec<Value>>()
    };
    let (package, cites, areas) = if let Some(away) = &drawn.away {
        (
            away.package.as_str(),
            Some(away.cites.as_str()),
            vec![area(
                r.x,
                away.divider,
                r.width,
                r.y + r.height - away.divider,
            )],
        )
    } else if let (Some(package), NodeKind::Module | NodeKind::Contract) =
        (&drawn.opens_module, drawn.kind)
    {
        // A symbol of an architecture view, all of it.
        (
            package.as_str(),
            None,
            vec![area(r.x, r.y, r.width, r.height)],
        )
    } else if let Some(package) = &drawn.opens_module {
        // A module reference's tab, or a contract reference's two (R30),
        // then the identifier.
        let mut areas: Vec<Value> = drawn
            .shape
            .tabs()
            .iter()
            .map(|tab| area(tab.x, tab.y, tab.width, tab.height))
            .collect();
        areas.extend(line_area(TextRole::Identifier));
        (package.as_str(), None, areas)
    } else if let Some(package) = &drawn.package {
        (
            package.as_str(),
            Some(drawn.id.as_str()),
            line_area(TextRole::Package),
        )
    } else {
        return None;
    };
    // A module reference to a module of modules with no argument opens
    // its architecture view, the only view it has (MX21, CA9).
    let architecture =
        drawn.opens_architecture || (!views.contains(&(package, false)) && cites.is_none());
    if !views.contains(&(package, architecture)) || areas.is_empty() {
        return None;
    }
    let mut out = Map::new();
    out.insert("package".into(), json!(package));
    if architecture {
        out.insert("architecture".into(), json!(true));
    }
    if let Some(cites) = cites {
        out.insert("select".into(), json!(cites));
    }
    out.insert("areas".into(), Value::Array(areas));
    Some(Value::Object(out))
}

/// A module as the data names it.
fn module_data(module: &Module) -> Value {
    let mut out = Map::new();
    out.insert("id".into(), json!(module.id));
    out.insert("identifier".into(), json!(module.identifier));
    if let Some(name) = &module.name {
        out.insert("name".into(), json!(name));
    }
    Value::Object(out)
}

/// The data of a page (DX22): `{"format": "af-diagram", "version": 1,
/// …}`, its shape in `docs/reference/af-diagram-1.schema.json`.
///
/// - `drawing`: the SVG tree of `main`, each element `{"name",
///   "attributes", "children"}`, a child an element or a string of text;
/// - `nodes`: each node drawn, in the drawing's order, with the `id` of
///   its `<g>` (`element`), its kind as a code, its identifier and texts,
///   its marks, the module an away element names, and its bounds; and,
///   as `reading` chooses (X4), where its statement uses the glossary's
///   terms, its SACM class and declaration, and what a click on part of it
///   opens;
/// - `outline`: the argument as the Argument Navigator nests it, depth
///   first, each row a node's index in `nodes`, its level (1 for a root)
///   and whether it is a reference to a node listed under another parent
///   (SP8);
/// - `edges`: each line drawn, in the drawing's order, with the SACM ids
///   of its relationship, of the node it is from and of what it points at,
///   which the kit's `show` reads (X5);
/// - `module`: the argument package `main` is of, when it is one;
/// - `glossary`: with the glossary chosen, the terms the diagrams use;
/// - `modules`: with modules chosen, each other argument package as a view
///   of its own: its module, title, drawing, nodes and outline;
/// - `problems` and `findings`: with them chosen (X7, DX16), the problem
///   list's errors and warnings that name a node drawn, as codes, and the
///   review's open findings on a node drawn, without who filed them; each
///   node names those on it by index, with where its mark goes, and, with
///   evidence locations chosen (DX15), carries its locations as written.
///
/// Each of `drawings` is the drawing of the diagram at its place in `main`
/// then `modules`.
pub fn data(
    main: &Shown<'_>,
    modules: &[Shown<'_>],
    drawings: &[Element],
    language: &str,
    reading: &Reading,
) -> Value {
    let shown: Vec<&Shown<'_>> = std::iter::once(main).chain(modules).collect();
    // The terms the diagrams use, in the glossary's order.
    let mut used = std::collections::HashSet::new();
    for each in &shown {
        for node in &each.diagram.nodes {
            used.extend(node.terms.iter().map(|mark| mark.term.as_str()));
        }
    }
    let terms: Vec<&Term> = reading
        .glossary
        .iter()
        .flat_map(|glossary| &glossary.terms)
        .filter(|term| used.contains(term.id.as_str()))
        .collect();
    let index: std::collections::HashMap<&str, usize> = terms
        .iter()
        .enumerate()
        .map(|(at, term)| (term.id.as_str(), at))
        .collect();
    let views: Vec<(&str, bool)> = shown
        .iter()
        .filter_map(|each| {
            each.module
                .as_ref()
                .map(|module| (module.id.as_str(), each.architecture))
        })
        .collect();
    // X7: the problems and findings on a node some view draws, each listed
    // once, in the list's order, and on each node it names.
    let drawn: std::collections::HashSet<&str> = shown
        .iter()
        .flat_map(|each| &each.diagram.nodes)
        .map(|node| node.id.as_str())
        .collect();
    let problems: Vec<&Problem> = reading
        .problems
        .iter()
        .flatten()
        .filter(|problem| {
            problem
                .elements
                .iter()
                .any(|element| drawn.contains(element.id.as_str()))
        })
        .collect();
    let findings: Vec<&Finding> = reading
        .findings
        .iter()
        .flatten()
        .filter(|finding| drawn.contains(finding.node.as_str()))
        .collect();
    let mut on_nodes = OnNodes::default();
    for (at, problem) in problems.iter().enumerate() {
        let mut named = std::collections::HashSet::new();
        for element in &problem.elements {
            if drawn.contains(element.id.as_str()) && named.insert(element.id.as_str()) {
                on_nodes
                    .problems
                    .entry(element.id.clone())
                    .or_default()
                    .push(at);
            }
        }
    }
    for (at, finding) in findings.iter().enumerate() {
        on_nodes
            .findings
            .entry(finding.node.clone())
            .or_default()
            .push(at);
    }
    let mut out = Map::new();
    out.insert("format".into(), json!(FORMAT));
    out.insert("version".into(), json!(VERSION));
    out.insert(
        "generator".into(),
        json!(format!("Assurance Forge {}", env!("CARGO_PKG_VERSION"))),
    );
    out.insert("language".into(), json!(language));
    let empty = Element::new("svg");
    let drawing = |at: usize| drawings.get(at).unwrap_or(&empty);
    out.extend(view_data(
        main,
        drawing(0),
        reading,
        &index,
        &on_nodes,
        &views,
    ));
    if let Some(module) = &main.module {
        out.insert("module".into(), module_data(module));
    }
    if reading.glossary.is_some() {
        let terms: Vec<Value> = terms
            .iter()
            .map(|term| {
                let mut entry = Map::new();
                entry.insert("id".into(), json!(term.id));
                entry.insert("kind".into(), json!(term.kind));
                if let Some(name) = &term.name {
                    entry.insert("name".into(), json!(name));
                    entry.insert("nameLanguage".into(), json!(term.name_language));
                }
                entry.insert("value".into(), json!(term.value));
                if let Some(definition) = &term.definition {
                    entry.insert("definition".into(), json!(definition));
                    entry.insert("definitionLanguage".into(), json!(term.definition_language));
                }
                Value::Object(entry)
            })
            .collect();
        out.insert("glossary".into(), Value::Array(terms));
    }
    if reading.problems.is_some() {
        out.insert(
            "problems".into(),
            Value::Array(problems.iter().map(|each| problem_data(each)).collect()),
        );
    }
    if reading.findings.is_some() {
        out.insert(
            "findings".into(),
            Value::Array(findings.iter().map(|each| finding_data(each)).collect()),
        );
    }
    if !modules.is_empty() {
        let views: Vec<Value> = modules
            .iter()
            .enumerate()
            .map(|(at, shown)| {
                let mut entry =
                    view_data(shown, drawing(at + 1), reading, &index, &on_nodes, &views);
                if let Some(module) = &shown.module {
                    entry.insert("module".into(), module_data(module));
                }
                Value::Object(entry)
            })
            .collect();
        out.insert("modules".into(), Value::Array(views));
    }
    Value::Object(out)
}

/// A problem as the data carries it (X7): codes, the arguments its words
/// take and the elements it names, which the viewer words as the app does
/// (DX23).
fn problem_data(problem: &Problem) -> Value {
    let arguments: Vec<Value> = problem
        .arguments
        .iter()
        .map(|(name, value)| {
            let value = match value {
                Argument::Text(text) => json!({ "type": "text", "value": text }),
                Argument::Count(count) => json!({ "type": "count", "value": count }),
            };
            json!({ "name": name, "value": value })
        })
        .collect();
    let elements: Vec<Value> = problem
        .elements
        .iter()
        .map(|element| {
            let mut entry = Map::new();
            entry.insert("id".into(), json!(element.id));
            if let Some(identifier) = &element.identifier {
                entry.insert("identifier".into(), json!(identifier));
            }
            if let Some(kind) = element.kind {
                entry.insert("kind".into(), json!(kind_code(kind)));
            }
            Value::Object(entry)
        })
        .collect();
    let mut out = Map::new();
    out.insert("code".into(), json!(problem.code));
    out.insert("severity".into(), json!(problem.severity.code()));
    if let Some(requirement) = &problem.requirement {
        out.insert("requirement".into(), json!(requirement));
    }
    out.insert("arguments".into(), Value::Array(arguments));
    out.insert("elements".into(), Value::Array(elements));
    Value::Object(out)
}

/// An open finding as the data carries it (X7): its id, the guidelines it
/// cites with their titles, what is wrong and how to repair it, and
/// whether it has gone stale; never who filed it or when.
fn finding_data(finding: &Finding) -> Value {
    let guidelines: Vec<Value> = finding
        .guidelines
        .iter()
        .map(|(id, title)| {
            let mut entry = Map::new();
            entry.insert("id".into(), json!(id));
            if let Some(title) = title {
                entry.insert("title".into(), json!(title));
            }
            Value::Object(entry)
        })
        .collect();
    let mut out = Map::new();
    out.insert("id".into(), json!(finding.id));
    out.insert("node".into(), json!(finding.node));
    out.insert("guidelines".into(), Value::Array(guidelines));
    out.insert("problem".into(), json!(finding.problem));
    if let Some(repair) = &finding.repair {
        out.insert("repair".into(), json!(repair));
    }
    if finding.stale {
        out.insert("stale".into(), json!(true));
    }
    Value::Object(out)
}

/// A number as the drawing writes it, to a hundredth.
fn round(value: f32) -> f64 {
    (f64::from(value) * 100.0).round() / 100.0
}

/// `element` as the data carries it (DX11 b).
pub fn tree(element: &Element) -> Value {
    let attributes: Map<String, Value> = element
        .attributes
        .iter()
        .map(|(name, value)| (name.clone(), Value::String(value.clone())))
        .collect();
    let children: Vec<Value> = element
        .children
        .iter()
        .map(|child| match child {
            Content::Element(element) => tree(element),
            Content::Text(text) => Value::String(text.clone()),
        })
        .collect();
    json!({ "name": element.name, "attributes": attributes, "children": children })
}

/// `json` as a data block's text (DX14): every `<`, `>` and `&` and
/// U+2028 and U+2029 as a JSON escape, which `JSON.parse` reads back as
/// the same character. Outside strings JSON holds none of them, so the
/// data is the same; inside the block none can end it (`</script>`), open
/// a comment (`<!--`), or break a reader that takes it for script.
pub fn data_block(json: &str) -> String {
    let mut out = String::with_capacity(json.len());
    for c in json.chars() {
        match c {
            '<' => out.push_str("\\u003c"),
            '>' => out.push_str("\\u003e"),
            '&' => out.push_str("\\u0026"),
            '\u{2028}' => out.push_str("\\u2028"),
            '\u{2029}' => out.push_str("\\u2029"),
            c => out.push(c),
        }
    }
    out
}

/// The colours of light and dark as `--af-*` custom properties (DX20): the
/// reader's choice by default, the page's `data-theme` when the viewer sets
/// one, and the system's colours under `forced-colors` (DX13).
pub fn colours() -> String {
    themed_colours(":root", ":root[data-theme]", |theme| {
        format!(":root[data-theme={theme}]")
    })
}

/// The colours of [`colours`] on `root`, the selector of the element that
/// holds them, on `chosen(theme)`, the selector of that element with
/// `theme` chosen, and on `any`, with a theme chosen: the interactive
/// page's root, or the kit's element (X5).
pub(crate) fn themed_colours(root: &str, any: &str, chosen: impl Fn(&str) -> String) -> String {
    let properties = |theme: Theme| {
        let c = theme.colours();
        format!(
            "--af-ground:{};--af-fill:{};--af-line:{};--af-text:{};--af-secondary:{};--af-module:{};{}",
            c.ground,
            c.fill,
            c.line,
            c.text,
            c.secondary,
            c.module,
            status(theme)
        )
    };
    let light = properties(Theme::Light);
    let dark = properties(Theme::Dark);
    let (as_light, as_dark) = (chosen("light"), chosen("dark"));
    format!(
        "{root}{{color-scheme:light dark;{light}}}\
         @media (prefers-color-scheme:dark){{{root}{{{dark}}}}}\
         {as_light}{{color-scheme:light;{light}}}\
         {as_dark}{{color-scheme:dark;{dark}}}\
         @media (forced-colors:active){{{root},{any}{{--af-ground:Canvas;--af-fill:Canvas;--af-line:CanvasText;--af-text:CanvasText;--af-secondary:CanvasText;--af-module:Canvas;--af-error:Mark;--af-on-error:MarkText;--af-warning:Mark;--af-on-warning:MarkText}}}}"
    )
}

/// The problem marks' colours in `theme` (X7, as the canvas's PL4): the
/// status colours the app draws them in, copied as values (DX20), and a
/// glyph that reads on each.
fn status(theme: Theme) -> &'static str {
    match theme {
        Theme::Light => {
            "--af-error:#ad3328;--af-on-error:#ffffff;--af-warning:#79500a;--af-on-warning:#ffffff"
        }
        Theme::Dark => {
            "--af-error:#ffa394;--af-on-error:#0a0d12;--af-warning:#f4c56d;--af-on-warning:#0a0d12"
        }
    }
}

/// Whether `text` holds `needle`, ignoring ASCII case.
fn holds(text: &str, needle: &str) -> bool {
    text.to_ascii_lowercase().contains(needle)
}

/// The interactive page of `main`, its faces not yet embedded: the data
/// of [`data`], each diagram drawn by [`svg::drawing`] with its title and
/// description, in `language`; `modules`, each argument package as a view
/// of its own when the reader is to see them (X4); what else `reading`
/// chooses; the viewer handed in; and `notice` (a template as
/// [`crate::NOTICE`]) with the faces' licence. The faces carry what every
/// diagram draws.
///
/// # Errors
///
/// [`Refusal::Shaping`] as [`crate::picture`]; [`Refusal::Viewer`] when the
/// viewer's script could end its element or open a comment in it, or its
/// style could end its own.
pub fn page(
    engine: &Engine,
    main: &Shown<'_>,
    modules: &[Shown<'_>],
    language: &str,
    notice: &str,
    viewer: &Viewer,
    reading: &Reading,
) -> Result<Page, Refusal> {
    if holds(&viewer.script, "</script")
        || viewer.script.contains("<!--")
        || holds(&viewer.style, "</style")
    {
        return Err(Refusal::Viewer);
    }
    let shown: Vec<&Shown<'_>> = std::iter::once(main).chain(modules).collect();
    let pieces = legend(engine, &shown);
    let faces = crate::faces_of(
        engine,
        &shown
            .iter()
            .map(|each| each.diagram)
            .chain(pieces.iter().map(|piece| &piece.diagram))
            .collect::<Vec<_>>(),
    )?;
    let drawings = drawings(&shown, language, reading.texts.as_deref());
    let mut data = data(main, modules, &drawings, language, reading);
    if let Value::Object(data) = &mut data
        && !pieces.is_empty()
    {
        data.insert("legend".into(), legend_data(&pieces, language));
    }
    let mut style = colours();
    style.push_str(&svg::style(Theme::Light, FAMILIES));
    style.push_str(&viewer.style);
    Ok(Page {
        title: main.title.to_owned(),
        language: language.to_owned(),
        licence: crate::licence(notice),
        data: data_block(&data.to_string()),
        script: viewer.script.clone(),
        style,
        faces,
    })
}

/// The legend's pieces (#1320, #1683) for the symbols the views of `shown`
/// draw, the architecture views' among them, in the legend's order: what
/// the viewer's Legend lists.
pub(crate) fn legend(engine: &Engine, shown: &[&Shown<'_>]) -> Vec<af_layout::legend::Piece> {
    let used: std::collections::BTreeSet<af_layout::legend::Symbol> = shown
        .iter()
        .flat_map(|each| {
            if each.architecture {
                af_layout::legend::used_in_architecture(each.diagram)
            } else {
                af_layout::legend::used(each.diagram)
            }
        })
        .collect();
    if used.is_empty() {
        return Vec::new();
    }
    engine
        .legend()
        .into_iter()
        .filter(|piece| used.contains(&piece.symbol))
        .collect()
}

/// The legend as the data carries it (#1320): each symbol's code, its
/// group's code, which the viewer words, and its drawing by
/// [`svg::drawing`], as the diagram's is. A drawing is beside the symbol's
/// name, so it is hidden from assistive technology, and holds no `id`, so
/// that none is the page's twice.
pub(crate) fn legend_data(pieces: &[af_layout::legend::Piece], language: &str) -> Value {
    let words = Words {
        title: "",
        description: "",
        language,
        texts: None,
    };
    Value::Array(
        pieces
            .iter()
            .map(|piece| {
                let mut drawing = svg::drawing(&piece.diagram, &words, |_| None);
                drawing.children.retain(|child| {
                    !matches!(child, Content::Element(element) if element.name == "title" || element.name == "desc")
                });
                drawing
                    .attributes
                    .retain(|(name, _)| name != "role" && name != "aria-labelledby");
                drawing.set("aria-hidden", "true");
                drawing.set("focusable", "false");
                // Not the page's drawing: no id, and none of the classes that name it or its groups of nodes and
                // lines, so what finds the drawing, by the viewer or by a page, never finds a symbol of the legend.
                drawing.set("class", "af-legend-drawing");
                without_ids(&mut drawing);
                renamed_groups(&mut drawing);
                json!({
                    "symbol": piece.symbol.code(),
                    "group": piece.symbol.group().code(),
                    "drawing": tree(&drawing),
                })
            })
            .collect(),
    )
}

fn without_ids(element: &mut Element) {
    element.attributes.retain(|(name, _)| name != "id");
    for child in element.elements_mut() {
        without_ids(child);
    }
}

/// `element` with its groups of nodes and of lines classed as the legend's
/// (`af-legend-nodes`, `af-legend-edges`), not as a diagram's.
fn renamed_groups(element: &mut Element) {
    for (name, value) in &mut element.attributes {
        if name == "class" && (value == "af-nodes" || value == "af-edges") {
            *value = value.replacen("af-", "af-legend-", 1);
        }
    }
    for child in element.elements_mut() {
        renamed_groups(child);
    }
}

/// Each of `shown` drawn by [`svg::drawing`] with its title and
/// description in `language`, its text in `texts` where that is another,
/// each node titled as [`crate::node_title`] says.
pub(crate) fn drawings(shown: &[&Shown<'_>], language: &str, texts: Option<&str>) -> Vec<Element> {
    shown
        .iter()
        .map(|each| {
            let titles = |drawn: &af_layout::DiagramNode| {
                each.view
                    .nodes
                    .iter()
                    .find(|node| node.id == drawn.id)
                    .and_then(crate::node_title)
            };
            let words = Words {
                title: each.title,
                description: each.description,
                language,
                texts,
            };
            svg::drawing(each.diagram, &words, titles)
        })
        .collect()
}

/// The SHA-256 of `text` in Base64, as a CSP source names it.
pub fn sha256(text: &str) -> String {
    crate::base64(&Sha256::digest(text.as_bytes()))
}

/// `text` escaped for HTML text and attribute values.
pub(crate) fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            c => out.push(c),
        }
    }
    out
}

/// `text` as an HTML comment's: nothing in it can end the comment or open
/// another.
fn comment(text: &str) -> String {
    text.replace("<!--", "<!- -")
        .replace("--!>", "- -!>")
        .replace("-->", "- ->")
}

/// The page's bytes, `faces` (the `@font-face` rules of its faces) first
/// in its style: the Content-Security-Policy allowing the SHA-256 of its
/// script and of its style and nothing else but `data:` fonts and images
/// (DX14), the licence of the faces, the style, the element the viewer
/// mounts on, the data block and the script.
pub fn assemble(page: &Page, faces: &str) -> String {
    let style = format!("{faces}{}", page.style);
    let mut out = String::with_capacity(page.data.len() + page.script.len() + style.len() + 4096);
    let _ = write!(
        out,
        "<!DOCTYPE html>\n<html lang=\"{lang}\">\n<head>\n<meta charset=\"utf-8\">\n\
         <meta http-equiv=\"Content-Security-Policy\" content=\"default-src 'none'; script-src 'sha256-{script}'; style-src 'sha256-{style_hash}'; font-src data:; img-src data:\">\n\
         <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n\
         <meta name=\"generator\" content=\"Assurance Forge {version}\">\n\
         <title>{title}</title>\n<!--\n{licence}\n-->\n<style>{style}</style>\n</head>\n<body>\n\
         <div id=\"{ELEMENT_ID}\" class=\"af-viewer\"></div>\n\
         <script type=\"application/json\" id=\"{DATA_ID}\">{data}</script>\n\
         <script>{code}</script>\n</body>\n</html>\n",
        lang = escape(&page.language),
        script = sha256(&page.script),
        style_hash = sha256(&style),
        version = env!("CARGO_PKG_VERSION"),
        title = escape(&page.title),
        licence = comment(&page.licence),
        data = page.data,
        code = page.script,
    );
    out
}

/// A node's `name` where it says more than its `identifier` does.
fn named<'a>(identifier: &str, name: Option<&'a str>) -> Option<&'a str> {
    name.filter(|name| !name.trim().is_empty() && name.trim() != identifier.trim())
}

/// What the Argument Navigator says beside a node's identifier, as the app's
/// does: its name, else its statement as the view draws it (T3); none where
/// that is blank or only the identifier again. A name that is the
/// identifier again, or blank, says nothing more, so the statement is said.
pub fn row_label<'a>(
    identifier: &str,
    name: Option<&'a str>,
    statement: Option<&'a str>,
) -> Option<&'a str> {
    let text = named(identifier, name).or(statement.filter(|statement| !statement.is_empty()))?;
    (!text.trim().is_empty() && text.trim() != identifier.trim()).then_some(text)
}

#[cfg(test)]
mod distance_tests {
    use super::segments_apart;

    #[test]
    fn two_segments_on_one_line_are_as_far_apart_as_their_ends() {
        let at = |x: f32, y: f32| af_layout::Point { x, y };
        let apart = |c, d| segments_apart(at(0.0, 0.0), at(1.0, 0.0), c, d);
        assert!((apart(at(10.0, 0.0), at(11.0, 0.0)) - 9.0).abs() < f32::EPSILON);
        assert!(apart(at(0.5, 0.0), at(11.0, 0.0)).abs() < f32::EPSILON);
        assert!(apart(at(0.5, -1.0), at(0.5, 1.0)).abs() < f32::EPSILON);
        assert!((apart(at(0.0, 2.0), at(1.0, 2.0)) - 2.0).abs() < f32::EPSILON);
    }
}
