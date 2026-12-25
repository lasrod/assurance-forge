//! The diagram as it is drawn, its outline, its packages and its legend.

use crate::contract::details::NodeKind;
use crate::contract::languages::LangText;
use crate::contract::registers::CseLine;
use serde::{Deserialize, Serialize};
#[cfg(feature = "typescript")]
use ts_rs::TS;

/// The diagram at a revision.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct DiagramAt {
    /// The document's revision.
    pub revision: u32,
    /// Which layout of it: it changes when the language or the text sizes
    /// do, or another package is shown, which change the diagram but not the
    /// document.
    pub layout: u32,
    /// The SACM id of the argument package the diagram is of, or null for
    /// the whole case.
    pub package: Option<String>,
    /// The diagram is the architecture view (contracts plan CA9) of
    /// `package`, a module that holds modules, or of the whole case when
    /// `package` is null; not an argument view. Nothing is edited in it
    /// (CA13).
    pub architecture: bool,
    pub diagram: Diagram,
}

/// [`DiagramAt`] with the diagram borrowed, for a shell to serialize without
/// copying it. It serializes exactly as `DiagramAt`, which a test checks.
#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DiagramAtRef<'a> {
    pub revision: u32,
    pub layout: u32,
    pub package: Option<&'a str>,
    pub architecture: bool,
    pub diagram: &'a Diagram,
}

/// The argument as a tree, for the Argument Navigator: the tree the diagram
/// is laid out from, depth first.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct Outline {
    /// The document's revision.
    pub revision: u32,
    pub rows: Vec<OutlineRow>,
    /// The ACPs' descriptions (R17), which have no row, in the order of
    /// their lines: each is reviewed as a node is (V14).
    pub descriptions: Vec<OutlineDescription>,
}

/// An ACP's description: a confidence argument written as text.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct OutlineDescription {
    /// Its SACM id.
    pub id: String,
    /// Its GSN identifier, as `ACP1`.
    pub identifier: String,
    /// The SACM ids of the nodes the lines it is on leave, each once: it is
    /// reviewed with the branch of each.
    pub from: Vec<String>,
    pub name: Option<String>,
    /// What it says, in the interface language where it has it.
    pub statement: Option<String>,
    /// The `lang` of `name`, as a row's.
    pub name_language: Option<String>,
    /// The `lang` of `statement`, as a row's.
    pub statement_language: Option<String>,
}

/// One node of the outline. A row's parent is the nearest row before it with
/// a smaller level.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct OutlineRow {
    /// The SACM id, as in the diagram.
    pub id: String,
    /// 1 for a root.
    pub level: u32,
    pub kind: NodeKind,
    pub undeveloped: bool,
    /// The identifier as it is shown: `[Module]G1` where the whole case
    /// shows another node of another module with the same identifier
    /// (GSN v3 §2:9.6.4; modular plan MX22), else the identifier (T1).
    pub identifier: String,
    /// The module identifier (MX5) `identifier` begins with, in brackets,
    /// when it is shown as `[Module]G1` (MX22); `None` otherwise.
    pub module: Option<String>,
    pub name: Option<String>,
    pub statement: Option<String>,
    /// The `lang` of `name` (LG6), which the Navigator's text takes (WCAG
    /// 3.1.2): the cited element's for an away element. Null when it has
    /// none, or no name.
    pub name_language: Option<String>,
    /// The `lang` of `statement`: of the value shown in the interface
    /// language (LG5). Null when it has none, or no statement.
    pub statement_language: Option<String>,
    /// The node again, under another of its parents than the one the
    /// diagram places it by (SP8): a leaf, whose children are under the
    /// node's own row. Every node has one row that is not a reference.
    pub reference: bool,
    /// GSN's defeated decorator is on the node (GSN v3 §1:6.2.4; challenges
    /// plan DF3, DF7): its own defeat, or, for an away element, the cited
    /// element's. The Navigator marks it (DF10).
    pub defeated: bool,
    /// The to-be-supported-by-contract decorator (R29), drawn instead of
    /// the undeveloped one, which it excludes.
    pub supported_by_contract: bool,
    /// The uninstantiated decorator (R13): the element is abstract.
    pub uninstantiated: bool,
    /// The public decorator (R26): an interface of its module cites it.
    pub public: bool,
    /// An away element (R19, R25): the module identifier its compartment
    /// draws (MX5). Null for any other node.
    pub away: Option<String>,
    /// A review can check it: SCCG has a role for it (SG3). Not an away
    /// element, reviewed where it belongs, nor a reference to a module or
    /// a contract, a choice, or a node GSN has no symbol for (#1490).
    pub reviewable: bool,
    /// The line that puts the row under the row above it, as the diagram
    /// draws it: what the row is to its parent. Null for a root. A row
    /// says it so that the Navigator, the diagram's text alternative,
    /// tells context from support (WCAG 1.3.1, #1294).
    pub relation: Option<OutlineRelation>,
    /// The line in `relation` is declared defeated (GSN v3 Table 1:6-2;
    /// DF4): the diagram draws its cross on it. False for a root.
    pub line_defeated: bool,
    /// The line in `relation`, as the diagram's edge names it: its
    /// relationship and its two ends. The canvas selects it from the row
    /// (Alt+Up, #1291); every line the diagram draws is one row's. Null for
    /// a root.
    pub line: Option<CseLine>,
}

/// What a row of the outline is to the row above it, by the line that puts
/// it there.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub enum OutlineRelation {
    /// It supports its parent: a SupportedBy line.
    Supports,
    /// Its parent is read in its context: an InContextOf line.
    InContextOf,
    /// It challenges its parent: a challenge pointing at the node.
    Challenges,
    /// It challenges the line to its parent: a challenge pointing at a
    /// relationship, placed by the line's premise or context.
    ChallengesLine,
    /// A cited relationship, drawn as none of GSN's (E9).
    Neutral,
}

/// A package of the open file, for the Case Explorer. The packages come
/// depth first; a package's parent is the nearest one before it with a
/// smaller level.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct Package {
    /// The SACM id.
    pub id: String,
    /// 1 for a package at the top of the file.
    pub level: u32,
    /// The SACM class, such as `ArgumentPackage`: the frontend words it.
    pub kind: String,
    pub name: Option<String>,
    /// The `lang` of its name (LG6), which the Case Explorer's text takes
    /// (WCAG 3.1.2). Null when it has none, or no name.
    pub name_language: Option<String>,
    /// How many elements it holds directly, utility elements (descriptions,
    /// notes, tagged values) aside.
    pub elements: u32,
    /// For an argument package or a contract module the view draws, why it
    /// cannot be removed (W59, W73): `AF-EDIT-061` when it holds elements,
    /// `AF-EDIT-062` when something outside it refers to it or into it,
    /// `AF-EDIT-063` when it is all the file holds; null when it can be.
    /// For a pattern package of the case, why it cannot be removed whole
    /// (W82): `AF-EDIT-106` while an instance names one of its elements,
    /// `AF-EDIT-062` when anything else outside it refers into it,
    /// `AF-EDIT-108` when it holds a link to another file or content not
    /// read, `AF-EDIT-089` when XMI metadata names it; null when it can be. Null
    /// for every other package, which is not removed from the Case
    /// Explorer.
    pub removal_refusal: Option<String>,
    /// Whether its row opens a diagram (`show_package`): an argument
    /// package with an argument view, which one that holds modules and no
    /// argument has not (MX21 a), a contract module the view draws (R30),
    /// or a pattern package of the case, whose row opens the pattern's
    /// diagram, read only (TP14).
    pub opens: bool,
    /// Whether it has an architecture view (`show_architecture`; contracts
    /// plan CA9): an argument package that holds modules, mixed or not
    /// (MX21), or an assurance case package, whose view is the whole
    /// case's.
    pub architecture: bool,
    /// Whether it is an argument package that holds argument packages: a
    /// module of modules (MX21 a). New Module… on its row adds one inside
    /// it.
    pub holds_modules: bool,
    /// Whether it is a confidence module: an argument package whose top
    /// goals all are confidence arguments, Claims an ACP names (A11 of the
    /// ACP plan, derived; nothing in the file says so).
    pub confidence: bool,
    /// For an argument package, why no module can be added inside it:
    /// `AF-EDIT-087` when it holds an argument (MX21 a); null when one can.
    /// Null for every other package.
    pub inside_refusal: Option<String>,
    /// Whether it is a pattern package of the case, the copy of a pattern a
    /// use made, or inside one (TP14): read only, so nothing is added to,
    /// renamed in or removed from it (`AF-EDIT-103`). Only the pattern
    /// package itself opens a diagram: the pattern's, read only.
    pub pattern: bool,
    /// For a pattern package of the case, the version of the pattern it is
    /// a copy of (TP14), which tells two copies of one pattern apart; null
    /// for every other package.
    pub pattern_version: Option<String>,
    /// Whether it is the case's own package, whose name is the case's and
    /// is set from its row (`set_case_name`, W93): at the top of the file,
    /// and no pattern's.
    pub the_case: bool,
    /// For a module, a contract module or the case's own package, its
    /// description in each language it holds (W102, #1358), which Element
    /// Properties shows and sets with nothing selected: empty when it has
    /// none. Null for every other package, an interface, a pattern's copy
    /// and what it holds, and every package of a pattern file, whose
    /// root's description is the pattern's (W77).
    pub description: Option<LangText>,
    /// Whether the whole case's architecture view draws it (CA9): a module
    /// or contract module held in no module, no pattern's. With more than
    /// one such, the file's row and a file opened show that view (#1304).
    pub case_module: bool,
    /// For an argument interface (`ArgumentPackageInterface`), the argument
    /// package it implements, the module it belongs to (SACM 2.3 §11.6),
    /// whose diagram its row shows (#1309); null for every other package,
    /// for an interface that names none or a module with no argument view,
    /// and for one in a pattern's copy (TP14).
    pub implements: Option<String>,
    /// For an argument interface, the SACM ids of the elements it publishes
    /// (R26): its public elements, which its row marks in its module's
    /// diagram (#1309). Empty for every other package.
    pub publishes: Vec<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
pub struct Point {
    pub x: f32,
    pub y: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

/// A GSN shape inside `rect`.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Shape {
    Rectangle {
        rect: Rect,
    },
    /// The top edge moved right by `skew`, the bottom edge left.
    Parallelogram {
        rect: Rect,
        skew: f32,
    },
    RoundedRectangle {
        rect: Rect,
        radius: f32,
    },
    Ellipse {
        rect: Rect,
    },
    Circle {
        rect: Rect,
    },
    /// A semi-ellipse `dome` tall across the whole width, on a rectangle:
    /// an away assumption or justification, and, `dome` half the width, a
    /// semi-circle, an away solution (GSN v3 Table 1:4-1).
    Dome {
        rect: Rect,
        dome: f32,
    },
    /// A rectangle with its top corners rounded by `radius` and its bottom
    /// corners square: an away context (GSN v3 Table 1:4-1).
    RoundedTop {
        rect: Rect,
        radius: f32,
    },
    /// A rectangle with a smaller one, `tab`, adjoining it at the top left:
    /// a module reference (GSN v3 Table 1:4-1).
    ModuleReference {
        rect: Rect,
        tab: Rect,
    },
    /// A rectangle with two smaller ones of equal size adjoining it, `tab`
    /// at the top left and `bottomTab` at the bottom right: a contract
    /// reference (GSN v3 Table 1:4-1).
    ContractReference {
        rect: Rect,
        tab: Rect,
        #[serde(rename = "bottomTab")]
        bottom_tab: Rect,
    },
    /// Drawn so it reads as no GSN element: dashed.
    Neutral {
        rect: Rect,
    },
    /// A choice (E14): a solid diamond, its corners at the middle of each
    /// side of `rect`.
    Diamond {
        rect: Rect,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub enum TextRole {
    Identifier,
    Name,
    Statement,
    /// In a package's diagram, `[name]` of the other package a node belongs
    /// to.
    Package,
    /// An assurance claim point's label.
    Acp,
    /// A solid ball's label: multiplicity (E13).
    Multiplicity,
    /// A choice's label beside its diamond, "m of n" (E14).
    Choice,
    /// The module identifier in an away element's compartment.
    Module,
    /// The name an off-diagram decorator gives, in a split export only
    /// (DX9): never in the canvas's diagram.
    OffDiagram,
    /// An interface connector's interface identifier (CA11).
    Interface,
}

/// One line of text, drawn with the measured faces in their order:
/// `'DATUM Measured Sans', 'DATUM Measured Sans JP'`.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct TextLine {
    pub text: String,
    pub role: TextRole,
    pub x: f32,
    pub baseline: f32,
    /// The measured width, which `measureText` should match.
    pub width: f32,
    pub size: f32,
    /// 400 or 600.
    pub weight: u16,
}

/// A stretch of a node's statement that uses a term, on one line (L5): its
/// underline, and where the pointer finds it. A use that wraps is a mark on
/// each line, with the same `occurrence`.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct TermMark {
    /// The term's SACM id.
    pub term: String,
    /// Which use of the statement, from 0 in text order.
    pub occurrence: u32,
    pub x: f32,
    pub baseline: f32,
    pub width: f32,
    pub size: f32,
}

/// A stretch of a node's drawn name or statement that is a web address, on
/// one line (#1038, CS4): its underline, and where the pointer finds it. An
/// address that wraps is a mark on each line, with the same `occurrence`.
/// The page links it only if its parser reads `address` as one (CS3).
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct LinkMark {
    /// The whole address, as the text writes it.
    pub address: String,
    /// Which address of the node, from 0: the name's, then the statement's.
    pub occurrence: u32,
    pub x: f32,
    pub baseline: f32,
    pub width: f32,
    pub size: f32,
}

/// GSN's defeated decorator (Tables 1:6-1 and 1:6-2): two strokes, each
/// drawn from its first point to its second, in the line's colour.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct Cross {
    pub strokes: [[Point; 2]; 2],
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Decorator {
    /// A hollow diamond.
    Undeveloped { centre: Point, half: f32 },
    /// GSN's defeated decorator over the node, from corner to corner of
    /// its shape (DF3, DF7): drawn after the node's text, over it.
    Defeated { cross: Cross },
    /// A hollow triangle, apex up: the upper half of the diamond about the
    /// same centre. Drawn after a diamond, the two are the combined mark.
    Uninstantiated { centre: Point, half: f32 },
    /// A choice's label, to the right of its diamond (E14).
    ChoiceLabel { label: TextLine },
    /// The `A` or `J` of an Assumption or Justification.
    Letter {
        text: String,
        x: f32,
        baseline: f32,
        size: f32,
    },
    /// The public decorator (R26): a miniature module symbol at the top
    /// right, its `tab` on the top left of its `symbol`, outlined and not
    /// shaded (GSN v3 Table 1:4-1).
    Public { symbol: Rect, tab: Rect },
    /// The to-be-supported-by-contract decorator (R29): a miniature
    /// contract module symbol centred immediately below a Goal, `tabs` of
    /// equal size adjoining its `symbol` at the top left and the bottom
    /// right, outlined (GSN v3 Table 1:4-1). Drawn before a triangle about
    /// the same centre, the two are the table's combined mark.
    Contract { symbol: Rect, tabs: [Rect; 2] },
    /// An interface connector of the architecture view (GSN v3 Table 1:4-3;
    /// contracts plan CA11): a small `square` centred on the module
    /// symbol's edge, outlined, and the interface identifier beside it.
    Connector {
        square: Rect,
        label: TextLine,
        /// The SACM ids of the interfaces, in the order the label names
        /// them.
        interfaces: Vec<String>,
    },
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct DiagramNode {
    /// The SACM id.
    pub id: String,
    /// A copy of a shared leaf (#996): the SACM id of the node it is drawn
    /// under. Every copy has the element's `id`, and selecting, editing and
    /// marking act on the id, so on every copy; the id and this key the node
    /// drawn. Null for a node drawn once.
    pub copy_under: Option<String>,
    /// In a package's diagram, the SACM id of the other argument package the
    /// node belongs to, whose name its `package` lines show; null otherwise.
    pub package: Option<String>,
    pub kind: NodeKind,
    pub shape: Shape,
    pub text: Vec<TextLine>,
    /// Where its statement uses terms, in text order.
    pub terms: Vec<TermMark>,
    /// The web addresses its drawn name and statement hold, in text order
    /// (#1038).
    pub links: Vec<LinkMark>,
    pub decorators: Vec<Decorator>,
    /// An away element's module compartment, or null (R19, MX14).
    pub away: Option<AwayMark>,
    /// A module reference (R27): the SACM id of the argument package it
    /// names, whose diagram a click on its tab opens; a contract reference
    /// (R28): its contract module's, unless that is not drawn
    /// (`AF-VIEW-022`); a symbol of the architecture view (CA13): its
    /// module's or contract module's, which a click anywhere on it opens.
    /// Null for any other node.
    pub opens_module: Option<String>,
    /// A module symbol of the architecture view whose module holds modules
    /// (MX21): a click opens its architecture view rather than its
    /// argument view (CA13).
    pub opens_architecture: bool,
    /// Everything drawn for the node. No two nodes' bounds overlap.
    pub bounds: Rect,
}

/// The lower compartment of an away goal, assumption, justification,
/// solution or context (GSN v3 Table 1:4-1): a line across the shape at `divider`, and below it
/// the module symbol and the module identifier.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct AwayMark {
    /// The line across the shape, from its left side to its right.
    pub divider: f32,
    /// The module symbol's body, shaded, and the tab on its top left.
    pub symbol: Rect,
    pub tab: Rect,
    /// The module identifier, wrapped: a click on it opens `package` with
    /// `cites` selected.
    pub label: Vec<TextLine>,
    /// The SACM id of the element repeated.
    pub cites: String,
    /// The SACM id of the argument package that holds it.
    pub package: String,
    /// The linked file that holds it, by the `href`'s document part
    /// (module files plan SF3): read-only and not shown, so nothing opens
    /// from the mark. Null for an element of this file.
    pub file: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub enum EdgeKind {
    SupportedBy,
    InContextOf,
    /// A counter relationship: it points at what it challenges.
    Challenge,
    /// A cited relationship, drawn as none of GSN's (E9).
    Neutral,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub enum LineStyle {
    /// SupportedBy and InContextOf.
    Solid,
    /// A challenge.
    Dashed,
    /// A neutral edge.
    Dotted,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub enum Arrowhead {
    Filled,
    Hollow,
    /// Two strokes.
    Open,
    /// None: the line into a choice's diamond (E14). `head` is the tip
    /// three times.
    None,
}

/// A further arrowhead of an architecture view's line (GSN v3 Table 1:4-4).
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct Head {
    pub arrowhead: Arrowhead,
    /// The tip, then the other two corners.
    pub points: Vec<Point>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct DiagramEdge {
    /// The SACM id of the relationship.
    pub relationship: String,
    pub from: String,
    /// The SACM id of what the arrow points at: a node, or a relationship
    /// when `to_relationship` is set.
    pub to: String,
    /// A challenge of a relationship: the tip is on that relationship's line.
    pub to_relationship: bool,
    pub kind: EdgeKind,
    pub line: LineStyle,
    /// From the `from` node's outline to the arrowhead. A curve is given as
    /// the points along it.
    pub points: Vec<Point>,
    pub arrowhead: Arrowhead,
    /// The tip, on what the arrow points at, then the other two corners.
    pub head: Vec<Point>,
    /// The assurance claim points on the line, each a solid square with its
    /// label beside it; on a relationship's first edge only.
    pub acps: Vec<AcpMark>,
    /// GSN's ball of multiplicity or optionality on the line, just before
    /// the arrowhead, or null (E13).
    pub multiplicity: Option<MultiplicityMark>,
    /// GSN's defeated decorator on a defeated relationship's first edge,
    /// clear of its ACPs and its ball (Table 1:6-2; DF4), or null.
    pub cross: Option<Cross>,
    /// The architecture view's further arrowheads (Table 1:4-4): a
    /// composite relationship's second chevron, and the heads at the
    /// `from` end of a link with a relationship running back. Empty in an
    /// argument view.
    pub heads: Vec<Head>,
    /// Everything drawn for the edge, for culling.
    pub bounds: Rect,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct Diagram {
    pub nodes: Vec<DiagramNode>,
    pub edges: Vec<DiagramEdge>,
    pub bounds: Rect,
}

/// The legend of GSN's symbols (#1320): a small diagram for each symbol,
/// drawn as the diagram is, which the frontend words by its code; and the
/// symbols the diagram shown draws, the legend's "In this case".
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct Legend {
    /// Every symbol, in the legend's order: by group, as GSN v3 lists them.
    pub entries: Vec<LegendEntry>,
    /// The symbols the diagram shown draws, in the legend's order: none
    /// while nothing is open.
    pub used: Vec<LegendSymbol>,
}

/// A symbol of the legend and the diagram that draws it.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct LegendEntry {
    pub symbol: LegendSymbol,
    /// The heading it is listed under.
    pub group: LegendGroup,
    pub diagram: Diagram,
}

/// A symbol of the legend: `af_layout::legend::Symbol`, as its code.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub enum LegendSymbol {
    Goal,
    Strategy,
    Solution,
    Context,
    Assumption,
    Justification,
    Neutral,
    SupportedBy,
    InContextOf,
    NeutralRelationship,
    Undeveloped,
    Uninstantiated,
    Multiplicity,
    Optionality,
    Choice,
    AwayGoal,
    AwaySolution,
    AwayContext,
    AwayAssumption,
    AwayJustification,
    ModuleReference,
    ContractReference,
    Public,
    SupportedByContract,
    Module,
    ContractModule,
    InterfaceConnector,
    ModuleSupportedBy,
    ModuleInContextOf,
    ModuleComposite,
    ModuleBothWays,
    AssuranceClaimPoint,
    Challenge,
    Defeated,
}

/// A heading of the legend: `af_layout::legend::Group`, as its code.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub enum LegendGroup {
    Elements,
    Relationships,
    Decorators,
    Modules,
    Architecture,
    Confidence,
}

/// An assurance claim point on an edge (GSN v3 Table 1:5-1).
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct AcpMark {
    /// The SACM id of the confidence Claim.
    pub claim: String,
    /// The SACM id of its argument package when another than the edge's:
    /// what a click opens. Null for a description.
    pub package: Option<String>,
    /// Whether the Claim is the ACP's own description, drawn as no node
    /// (R17): what is said of it is said at the square. False for a goal,
    /// whether this diagram draws it or not.
    pub description: bool,
    /// The square, centred on the line.
    pub square: Rect,
    pub label: TextLine,
}

/// Which ball (GSN v3 Table 1:3-1).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub enum MultiplicityKind {
    /// A solid ball: multiple instantiations.
    Many,
    /// A hollow ball: optional instantiation.
    Optional,
}

/// A ball on an edge (E13): a circle on the line just before the arrowhead,
/// solid for multiplicity and hollow for optionality, and a solid ball's
/// label beside it.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct MultiplicityMark {
    pub kind: MultiplicityKind,
    /// The circle's centre, on the line.
    pub centre: Point,
    pub radius: f32,
    /// Beside a solid ball, when it has one; null on a hollow ball.
    pub label: Option<TextLine>,
}
