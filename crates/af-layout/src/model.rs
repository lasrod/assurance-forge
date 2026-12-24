//! The render model: positioned geometry that the canvas, hit testing and the
//! SVG export all draw from. Coordinates are CSS pixels at 100% zoom, with y
//! growing downwards.

use af_gsn::view::{EdgeKind, MultiplicityKind, NodeKind};

use crate::text::{Font, Weight};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point {
    pub x: f32,
    pub y: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl Rect {
    pub fn right(&self) -> f32 {
        self.x + self.width
    }

    pub fn bottom(&self) -> f32 {
        self.y + self.height
    }

    pub fn centre(&self) -> Point {
        Point {
            x: self.x + self.width / 2.0,
            y: self.y + self.height / 2.0,
        }
    }

    /// Whether the two rectangles share any area.
    pub fn overlaps(&self, other: &Rect) -> bool {
        self.x < other.right()
            && other.x < self.right()
            && self.y < other.bottom()
            && other.y < self.bottom()
    }

    pub(crate) fn union(&self, other: &Rect) -> Rect {
        let x = self.x.min(other.x);
        let y = self.y.min(other.y);
        Rect {
            x,
            y,
            width: self.right().max(other.right()) - x,
            height: self.bottom().max(other.bottom()) - y,
        }
    }
}

/// A GSN shape, inside `Shape::rect`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ShapeKind {
    /// Goal.
    Rectangle,
    /// Strategy: the top edge is moved right by `skew`, the bottom edge left.
    Parallelogram { skew: f32 },
    /// Context.
    RoundedRectangle { radius: f32 },
    /// Assumption and Justification.
    Ellipse,
    /// Solution.
    Circle,
    /// A semi-ellipse `height` tall across the whole width, sitting on a
    /// rectangle: an away assumption or justification, and, `height` half
    /// the width, a semi-circle, an away solution (GSN v3 Table 1:4-1).
    Dome { height: f32 },
    /// A rectangle with its top corners rounded by `radius` and its bottom
    /// corners square: an away context, the compartment below its text
    /// (GSN v3 Table 1:4-1).
    RoundedTop { radius: f32 },
    /// A module reference (GSN v3 Table 1:4-1, R27): `rect` with a smaller
    /// rectangle, `tab_width` by `tab_height`, adjoining it above its top
    /// left corner. The tab is outside `rect`, inside the node's bounds.
    ModuleReference { tab_width: f32, tab_height: f32 },
    /// A contract reference (Table 1:4-1, R28): as a module reference, and a
    /// second tab of the same size adjoining `rect` below its bottom right
    /// corner.
    ContractReference { tab_width: f32, tab_height: f32 },
    /// A node the view drew neutral: a rectangle drawn so it reads as neither
    /// a Goal nor anything else (dashed).
    Neutral,
    /// A choice (GSN v3 Table 1:3-1, Figure 1:3-1; E14): a solid diamond,
    /// its corners at the middle of each side of `rect`, wider than tall as
    /// the figure draws it.
    Diamond,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shape {
    pub kind: ShapeKind,
    pub rect: Rect,
}

impl Shape {
    /// Where the ray from the shape's centre in direction `(dx, dy)` leaves the
    /// outline.
    pub fn outline_point(&self, dx: f32, dy: f32) -> Point {
        let c = self.rect.centre();
        let hw = self.rect.width / 2.0;
        let hh = self.rect.height / 2.0;
        let length = (dx * dx + dy * dy).sqrt();
        if length == 0.0 {
            return c;
        }
        let (ux, uy) = (dx / length, dy / length);
        let t = match self.kind {
            // A reference's lines meet its rectangle; its tabs are beside
            // the middle of each side, where none arrives.
            ShapeKind::Rectangle
            | ShapeKind::Neutral
            | ShapeKind::ModuleReference { .. }
            | ShapeKind::ContractReference { .. } => rect_t(hw, hh, ux, uy),
            ShapeKind::Ellipse => 1.0 / ((ux / hw).powi(2) + (uy / hh).powi(2)).sqrt(),
            ShapeKind::Diamond => 1.0 / (ux.abs() / hw + uy.abs() / hh).max(f32::EPSILON),
            ShapeKind::Circle => hw.min(hh),
            ShapeKind::Dome { height } => {
                let t = rect_t(hw, hh, ux, uy);
                // The dome's base, from the centre: above it the outline is
                // the upper half of the ellipse centred on the base.
                let base = height - hh;
                if uy * t < base && height > 0.0 {
                    let a = (ux / hw).powi(2) + (uy / height).powi(2);
                    let b = -2.0 * uy * base / (height * height);
                    let c = (base / height).powi(2) - 1.0;
                    (-b + (b * b - 4.0 * a * c).max(0.0).sqrt()) / (2.0 * a)
                } else {
                    t
                }
            }
            ShapeKind::RoundedRectangle { radius } | ShapeKind::RoundedTop { radius } => {
                let t = rect_t(hw, hh, ux, uy);
                let (px, py) = (ux * t, uy * t);
                let rounded = match self.kind {
                    ShapeKind::RoundedTop { .. } => py < 0.0,
                    _ => true,
                };
                if rounded && px.abs() > hw - radius && py.abs() > hh - radius {
                    // In a corner: the circle there.
                    let cx = (hw - radius) * ux.signum();
                    let cy = (hh - radius) * uy.signum();
                    // |t u - c| = r, the larger root.
                    let b = ux * cx + uy * cy;
                    let cc = cx * cx + cy * cy - radius * radius;
                    b + (b * b - cc).max(0.0).sqrt()
                } else {
                    t
                }
            }
            ShapeKind::Parallelogram { .. } => {
                let polygon = self.polygon();
                let mut best = f32::INFINITY;
                for i in 0..polygon.len() {
                    let a = polygon[i];
                    let b = polygon[(i + 1) % polygon.len()];
                    if let Some(t) = ray_segment(c, ux, uy, a, b) {
                        best = best.min(t);
                    }
                }
                if best.is_finite() { best } else { 0.0 }
            }
        };
        Point {
            x: c.x + ux * t,
            y: c.y + uy * t,
        }
    }

    /// A module or contract reference's tabs (Table 1:4-1): the one adjoining
    /// `rect` above its top left, and a contract reference's second one
    /// below its bottom right. None for any other shape.
    pub fn tabs(&self) -> Vec<Rect> {
        let r = self.rect;
        let (width, height, contract) = match self.kind {
            ShapeKind::ModuleReference {
                tab_width,
                tab_height,
            } => (tab_width, tab_height, false),
            ShapeKind::ContractReference {
                tab_width,
                tab_height,
            } => (tab_width, tab_height, true),
            _ => return Vec::new(),
        };
        let mut tabs = vec![Rect {
            x: r.x,
            y: r.y - height,
            width,
            height,
        }];
        if contract {
            tabs.push(Rect {
                x: r.right() - width,
                y: r.bottom(),
                width,
                height,
            });
        }
        tabs
    }

    /// The parallelogram's corners, clockwise from top left; the rectangle's
    /// for other shapes.
    pub fn polygon(&self) -> [Point; 4] {
        let r = self.rect;
        let skew = match self.kind {
            ShapeKind::Parallelogram { skew } => skew,
            _ => 0.0,
        };
        [
            Point {
                x: r.x + skew,
                y: r.y,
            },
            Point {
                x: r.right(),
                y: r.y,
            },
            Point {
                x: r.right() - skew,
                y: r.bottom(),
            },
            Point {
                x: r.x,
                y: r.bottom(),
            },
        ]
    }

    /// How far `point` is from the outline, in pixels: 0 on it. Exact for the
    /// rectangle, circle and parallelogram; along the ray from the centre for
    /// the others.
    pub fn outline_distance(&self, point: Point) -> f32 {
        let c = self.rect.centre();
        let (dx, dy) = (point.x - c.x, point.y - c.y);
        if dx == 0.0 && dy == 0.0 {
            // The centre: as far from the outline as the nearest side.
            return (self.rect.width / 2.0).min(self.rect.height / 2.0);
        }
        let on = self.outline_point(dx, dy);
        ((on.x - c.x).hypot(on.y - c.y) - dx.hypot(dy)).abs()
    }
}

fn rect_t(hw: f32, hh: f32, ux: f32, uy: f32) -> f32 {
    let tx = if ux == 0.0 {
        f32::INFINITY
    } else {
        hw / ux.abs()
    };
    let ty = if uy == 0.0 {
        f32::INFINITY
    } else {
        hh / uy.abs()
    };
    tx.min(ty)
}

/// The distance along the ray from `origin` in direction `(ux, uy)` at which
/// it crosses the segment `a`–`b`.
fn ray_segment(origin: Point, ux: f32, uy: f32, a: Point, b: Point) -> Option<f32> {
    let (ex, ey) = (b.x - a.x, b.y - a.y);
    let denominator = ux * ey - uy * ex;
    if denominator.abs() < 1e-9 {
        return None;
    }
    let (wx, wy) = (a.x - origin.x, a.y - origin.y);
    let t = (wx * ey - wy * ex) / denominator;
    let s = (wx * uy - wy * ux) / denominator;
    (t >= 0.0 && (-1e-4..=1.0 + 1e-4).contains(&s)).then_some(t)
}

/// What a line of a node's text is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TextRole {
    /// The GSN identifier, at metadata size.
    Identifier,
    /// The name, in semibold.
    Name,
    /// The statement.
    Statement,
    /// The other argument package the node belongs to, in a package's
    /// diagram, as `[name]` at metadata size.
    Package,
    /// An assurance claim point's label, beside its square, at metadata size.
    Acp,
    /// A solid ball's label, beside it, at metadata size (E13).
    Multiplicity,
    /// A choice's label, "m of n", beside its diamond, at metadata size
    /// (E14).
    Choice,
    /// The module identifier in an away element's compartment, at metadata
    /// size.
    Module,
    /// The name of the diagram an off-diagram decorator names, beside its
    /// triangle, at metadata size (DX9 of the diagram export plan).
    OffDiagram,
    /// An interface connector's interface identifier, beside its square, at
    /// metadata size (GSN v3 Table 1:4-3; contracts plan CA11).
    Interface,
}

/// One line of text, drawn with the measured faces in their order.
#[derive(Clone, Debug, PartialEq)]
pub struct TextLine {
    pub text: String,
    pub role: TextRole,
    /// Left of the line.
    pub x: f32,
    pub baseline: f32,
    /// The measured width, which the browser's `measureText` should match.
    pub width: f32,
    pub size: f32,
    pub weight: Weight,
}

impl TextRole {
    /// What a line of this role is set in.
    pub fn font(self) -> Font {
        match self {
            TextRole::Identifier
            | TextRole::Package
            | TextRole::Acp
            | TextRole::Multiplicity
            | TextRole::Choice
            | TextRole::Module
            | TextRole::Interface => Font::Mono,
            TextRole::Name => Font::SemiBold,
            TextRole::Statement | TextRole::OffDiagram => Font::Regular,
        }
    }
}

impl TextLine {
    /// The line's box: from a little above the cap height to below the
    /// baseline, as the geometry check measures it.
    pub(crate) fn rough_box(&self) -> Rect {
        Rect {
            x: self.x,
            y: self.baseline - self.size,
            width: self.width,
            height: self.size * 1.25,
        }
    }
}

/// A stretch of a node's statement that uses a term, on one of its lines
/// (L5): where its underline is drawn, and where the pointer finds it. A use
/// that wraps is one mark on each line, with the same `occurrence`.
#[derive(Clone, Debug, PartialEq)]
pub struct TermMark {
    /// The term's SACM id.
    pub term: String,
    /// Which use of the node's statement, from 0 in text order.
    pub occurrence: u32,
    /// Left of the stretch.
    pub x: f32,
    /// The line's baseline.
    pub baseline: f32,
    pub width: f32,
    /// The line's text size.
    pub size: f32,
}

/// A stretch of a node's drawn name or statement that is a web address
/// (#1038, CS4 of `docs/roadmap/clickable-solutions.md`), on one of its
/// lines: where its underline is drawn, and where the pointer finds it. An
/// address that wraps is one mark on each line, with the same `occurrence`.
/// It is a candidate (`af_weblink::candidates`): the page links it only if
/// its parser reads it as an address.
#[derive(Clone, Debug, PartialEq)]
pub struct LinkMark {
    /// The whole address, as the text writes it.
    pub address: String,
    /// Which address of the node, from 0: the name's, then the statement's,
    /// in text order.
    pub occurrence: u32,
    /// Left of the stretch.
    pub x: f32,
    /// The line's baseline.
    pub baseline: f32,
    pub width: f32,
    /// The line's text size.
    pub size: f32,
}

/// GSN's defeated decorator (GSN v3 §1:6.2.4, Tables 1:6-1 and 1:6-2): a
/// cross, two strokes, each drawn from its first point to its second. Over
/// a node, from corner to corner of its shape, each end on the outline;
/// on a line, on its relationship's first edge, each stroke at 45° to the
/// line, clear of an ACP's square and a ball.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cross {
    pub strokes: [[Point; 2]; 2],
}

impl Cross {
    /// The box the two strokes span.
    pub fn bounds(&self) -> Rect {
        let points = self.strokes.iter().flatten();
        let (mut left, mut top) = (f32::INFINITY, f32::INFINITY);
        let (mut right, mut bottom) = (f32::NEG_INFINITY, f32::NEG_INFINITY);
        for point in points {
            left = left.min(point.x);
            top = top.min(point.y);
            right = right.max(point.x);
            bottom = bottom.max(point.y);
        }
        Rect {
            x: left,
            y: top,
            width: right - left,
            height: bottom - top,
        }
    }

    /// Where the two strokes cross.
    pub fn centre(&self) -> Point {
        let [[a, b], _] = self.strokes;
        Point {
            x: (a.x + b.x) / 2.0,
            y: (a.y + b.y) / 2.0,
        }
    }

    pub(crate) fn moved(self, by: Point) -> Cross {
        Cross {
            strokes: self.strokes.map(|stroke| {
                stroke.map(|p| Point {
                    x: p.x + by.x,
                    y: p.y + by.y,
                })
            }),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Decorator {
    /// A hollow diamond, centred below the node.
    Undeveloped { centre: Point, half: f32 },
    /// A hollow triangle below the node, apex up: the upper half of the
    /// undeveloped diamond about the same `centre`, its base through
    /// `centre`. With [`Decorator::Undeveloped`] it is the combined mark.
    Uninstantiated { centre: Point, half: f32 },
    /// GSN's defeated decorator over the node (Table 1:6-1; DF3, DF7): drawn
    /// over its shape and its text, after both.
    Defeated { cross: Cross },
    /// A choice's label (E14; GSN v3 Table 1:3-1: "the optional label next
    /// to the diamond"), to the right of the diamond, its middle level with
    /// the diamond's.
    ChoiceLabel { label: TextLine },
    /// The `A` or `J` beside an Assumption or Justification.
    Letter {
        text: char,
        x: f32,
        baseline: f32,
        size: f32,
    },
    /// The public decorator (GSN v3 Table 1:4-1, R26): a miniature module
    /// symbol at the top right, its `tab` on the top left of its `symbol`.
    /// Inside a Goal's, a Context's or a neutral node's rectangle, above
    /// the text; just outside the outline of the other shapes, where the
    /// standard draws it for a Solution, an Assumption and a Justification
    /// ("where this is not practical … as long as the association with the
    /// element is clear").
    Public { symbol: Rect, tab: Rect },
    /// The to-be-supported-by-contract decorator (GSN v3 Table 1:4-1, R29):
    /// a miniature contract module symbol "attached centrally immediately
    /// below the goal": its `symbol`, with `tabs` of equal size adjoining
    /// it, the first above its top left, its top on the goal's bottom edge,
    /// the second below its bottom right. Drawn instead of
    /// [`Decorator::Undeveloped`], which it excludes; with
    /// [`Decorator::Uninstantiated`] about the same centre, the triangle's
    /// apex on the first tab's top and its base across the symbol, it is
    /// the table's combined mark.
    Contract { symbol: Rect, tabs: [Rect; 2] },
    /// GSN's off-diagram decorator (§1:2.2.20, Figure 1:2-12), only in a
    /// split export (DX9 of the diagram export plan): a shaded triangle a
    /// third of the node's bottom edge wide, at its right, pointing down, on
    /// a node whose argument continues in another diagram; or a third of its
    /// top edge wide, at its left, pointing up, on the node a diagram
    /// continues from. The canvas never asks for it.
    OffDiagram {
        /// The tip, then the two corners on the edge.
        triangle: [Point; 3],
        /// It points up: the diagram continues from the one it names.
        up: bool,
        /// The name of the other diagram, below the triangle (or above it,
        /// pointing up).
        label: TextLine,
    },
    /// A module interface connector (GSN v3 Table 1:4-3; contracts plan
    /// CA11), only in the architecture view: a small `square` centred on
    /// the module symbol's top or bottom edge where a line whose
    /// relationships go through the interface meets it, and the interface
    /// identifier beside it, inside the symbol. When they go through
    /// several of the symbol's interfaces, one square names them all, in
    /// order, so that the line meets it.
    Connector {
        square: Rect,
        label: TextLine,
        /// The SACM ids of the `ArgumentPackageInterface`s, in the order
        /// the label names them.
        interfaces: Vec<String>,
    },
}

/// An off-diagram decorator to lay out on a node ([`Decorator::OffDiagram`]):
/// what a split export asks of [`crate::Engine::layout_split`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OffDiagram {
    /// The node's SACM id.
    pub node: String,
    /// On its top edge, pointing up; else on its bottom edge, pointing down.
    pub up: bool,
    /// The other diagram's name, as the interface gave it.
    pub label: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DiagramNode {
    /// The SACM id.
    pub id: String,
    /// A copy of a shared leaf (#996): the SACM id of the node it is drawn
    /// under. Each copy has the element's `id`; together they key the node
    /// drawn. `None` for a node drawn once.
    pub copy_under: Option<String>,
    /// In a package's diagram, the SACM id of the other argument package the
    /// node belongs to, whose name its `Package` line shows.
    pub package: Option<String>,
    pub kind: NodeKind,
    pub shape: Shape,
    pub text: Vec<TextLine>,
    /// Where its statement uses terms, in text order: none until
    /// [`crate::Engine::term_marks`] is asked.
    pub terms: Vec<TermMark>,
    /// The web addresses its drawn name and statement hold, in text order:
    /// none until [`crate::Engine::link_marks`] is asked.
    pub links: Vec<LinkMark>,
    pub decorators: Vec<Decorator>,
    /// An away element's module compartment (GSN v3 Table 1:4-1): `None`
    /// for any other node.
    pub away: Option<AwayMark>,
    /// A module reference (R27): the SACM id of the argument package it
    /// names, which a click on it opens; a contract reference (R28): the
    /// SACM id of its contract module (R30), unless that is not drawn
    /// (AF-VIEW-022); a module or contract symbol of the architecture view
    /// (CA13): the SACM id of its module or contract module. `None` for any
    /// other node.
    pub opens_module: Option<String>,
    /// A module symbol of the architecture view whose module holds modules
    /// (MX21): a click opens its architecture view, not its argument view
    /// (CA13). `false` for any other node.
    pub opens_architecture: bool,
    /// Everything drawn for the node, decorators included. No two nodes'
    /// bounds overlap.
    pub bounds: Rect,
}

impl DiagramNode {
    /// Whether `edge` starts or ends at this node as drawn: for a copy of a
    /// shared leaf, only the line from the node it is drawn under (#996).
    pub fn is_end_of(&self, edge: &DiagramEdge) -> bool {
        if self.id == edge.from {
            return true;
        }
        !edge.to_relationship
            && self.id == edge.to
            && self
                .copy_under
                .as_ref()
                .is_none_or(|parent| *parent == edge.from)
    }

    /// Whether `rect` is drawn over the node: over its bounds, or, for a
    /// module or contract reference, over its rectangle or a tab, so a ball
    /// on the line into the top beside the tab is clear of it.
    pub fn covered_by(&self, rect: &Rect) -> bool {
        let tabs = self.shape.tabs();
        if tabs.is_empty() {
            rect.overlaps(&self.bounds)
        } else {
            rect.overlaps(&self.shape.rect) || tabs.iter().any(|tab| rect.overlaps(tab))
        }
    }
}

/// The lower compartment of an away element (R19 of the mapping record,
/// MX14 of the modular plan): a line across the shape, and below it the
/// miniature module symbol and the module identifier.
#[derive(Clone, Debug, PartialEq)]
pub struct AwayMark {
    /// Where the line across the shape is, from its left side to its right:
    /// the compartment is between it and the shape's bottom.
    pub divider: f32,
    /// The module symbol's body, which is shaded.
    pub symbol: Rect,
    /// The tab on the symbol's top left.
    pub tab: Rect,
    /// The module identifier, wrapped; a click on it opens `package`.
    pub label: Vec<TextLine>,
    /// The SACM id of the element repeated, selected when it opens.
    pub cites: String,
    /// The SACM id of the argument package that holds it.
    pub package: String,
    /// The linked file that holds it (module files plan SF3), which is not
    /// shown: then nothing opens from the mark.
    pub file: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LineStyle {
    /// SupportedBy and InContextOf.
    Solid,
    /// A challenge.
    Dashed,
    /// A neutral edge, so it reads as none of GSN's relationships.
    Dotted,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Arrowhead {
    /// SupportedBy.
    Filled,
    /// None: the line into a choice's diamond, which GSN draws with no
    /// arrowhead (Figure 1:3-1; E14). `head` is then three times the tip,
    /// where the line ends, on the diamond's top corner.
    None,
    /// InContextOf.
    Hollow,
    /// A challenge, and a neutral edge: two strokes.
    Open,
}

/// How the layout used an edge to place its end.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Placement {
    /// The `to` node sits in the row below the `from` node.
    Below,
    /// The `to` node sits in a lane beside the `from` node: level with it
    /// when it is the lane's first, lower otherwise.
    Beside,
    /// The `from` node, which challenges, sits by what it challenges: in a
    /// lane beside that node (below it, when that node is itself in a lane),
    /// or beside that relationship's line.
    Challenger,
    /// The edge did not place a node.
    None,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DiagramEdge {
    /// The SACM id of the relationship.
    pub relationship: String,
    pub from: String,
    /// The SACM id of what the arrow points at: a node, or a relationship
    /// when `to_relationship` is set.
    pub to: String,
    /// A challenge of a relationship: the tip is on that relationship's
    /// first edge.
    pub to_relationship: bool,
    pub kind: EdgeKind,
    pub style: LineStyle,
    /// The line, from the `from` node's outline to the arrowhead's base (or
    /// to its tip for an open arrowhead). Two points for a straight edge; a
    /// curve is given as the points along it.
    pub points: Vec<Point>,
    pub arrowhead: Arrowhead,
    /// The arrowhead's tip, on the `to` node's outline or the relationship's
    /// line, then its two other corners.
    pub head: [Point; 3],
    pub placement: Placement,
    /// The assurance claim points on the line (E11): on a relationship's
    /// first edge only.
    pub acps: Vec<AcpMark>,
    /// GSN's ball of multiplicity or optionality on the line, near its
    /// arrowhead (E13).
    pub multiplicity: Option<MultiplicityMark>,
    /// GSN's defeated decorator (Table 1:6-2; DF4): on a defeated
    /// relationship's first edge only, clear of its ACPs' squares and of a
    /// ball. `None` on any other edge.
    pub cross: Option<Cross>,
    /// The arrowheads drawn besides `head`, only in the architecture view
    /// (GSN v3 Table 1:4-4): the second chevron of a composite
    /// relationship, and the heads at the `from` end of a link with a
    /// relationship running back. Empty in an argument view.
    pub heads: Vec<Head>,
    /// Everything drawn for the edge: its line, arrowheads, ACPs, ball and
    /// cross.
    pub bounds: Rect,
}

/// An arrowhead of [`DiagramEdge::heads`]: its tip, then its two other
/// corners, as `DiagramEdge::head`.
#[derive(Clone, Debug, PartialEq)]
pub struct Head {
    pub arrowhead: Arrowhead,
    pub points: [Point; 3],
}

/// A ball on an edge (GSN v3 Table 1:3-1): a circle on the line just before
/// the arrowhead, solid for multiplicity and hollow for optionality, and a
/// solid ball's label beside it (E13).
#[derive(Clone, Debug, PartialEq)]
pub struct MultiplicityMark {
    pub kind: MultiplicityKind,
    /// The circle's centre, on the line.
    pub centre: Point,
    pub radius: f32,
    /// Beside a solid ball, when it has one; never on a hollow ball.
    pub label: Option<TextLine>,
}

/// An assurance claim point on an edge (GSN v3 Table 1:5-1): a solid square
/// on its line, with its label beside it.
#[derive(Clone, Debug, PartialEq)]
pub struct AcpMark {
    /// The SACM id of the confidence `Claim`.
    pub claim: String,
    /// Its argument package, when another than the edge's: what it opens.
    pub package: Option<String>,
    /// Whether the Claim is the ACP's own description, drawn as no node (R17).
    pub description: bool,
    /// The square, centred on the line.
    pub square: Rect,
    pub label: TextLine,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Diagram {
    pub nodes: Vec<DiagramNode>,
    pub edges: Vec<DiagramEdge>,
    /// Everything drawn, with the margin.
    pub bounds: Rect,
}
