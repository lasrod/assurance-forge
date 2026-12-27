//! The legend of GSN's symbols (#1320): one small diagram for each symbol
//! the argument view draws, made from the render model's own pieces, so the
//! canvas paints them with `draw()` and the export writes them with
//! [`crate::svg`], as each draws a diagram. Each is placed with the
//! layout's own sizes and the same code that places a node's decorators,
//! an away element's compartment, an arrowhead and a ball.
//!
//! The core sends each symbol's code; the frontend words it. [`used`] says
//! which symbols a diagram draws: the legend's "In this case".
//!
//! The architecture view's symbols (Table 1:4-3, 1:4-4; #1683) are listed
//! under a heading of their own, since GSN names its relationships apart
//! from those between elements, and [`used_in_architecture`] reads them.

use af_gsn::architecture::{Link, Relation};
use af_gsn::view::{Away, EdgeKind, Multiplicity, MultiplicityKind, Node, NodeKind};

use crate::architecture;
use crate::layout::{
    ACP_GAP, ACP_HALF, BALL_GAP, BALL_RADIUS, CHOICE_HEIGHT, CHOICE_WIDTH, CONTEXT_RADIUS, PADDING,
    SEMICIRCLE_RATIO, SKEW, Sized, away_compartment, back_from_end, ball_circle, baseline_in,
    decorate, dome_arch, edge_geometry, public_inside, role_style, translate,
};
use crate::model::{
    AcpMark, Arrowhead, Decorator, Diagram, DiagramEdge, DiagramNode, MultiplicityMark, Placement,
    Point, Rect, Shape, ShapeKind, TextLine, TextRole,
};
use crate::text::Shaper;
use crate::{Cache, Style};

/// A part of the legend: the heading its symbols are listed under.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Group {
    Elements,
    Relationships,
    Decorators,
    Modules,
    /// The architecture view's own (#1683).
    Architecture,
    Confidence,
}

impl Group {
    /// The group's code, which the frontend words.
    pub fn code(self) -> &'static str {
        match self {
            Group::Elements => "elements",
            Group::Relationships => "relationships",
            Group::Decorators => "decorators",
            Group::Modules => "modules",
            Group::Architecture => "architecture",
            Group::Confidence => "confidence",
        }
    }
}

/// A symbol of the legend.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Symbol {
    Goal,
    Strategy,
    Solution,
    Context,
    Assumption,
    Justification,
    /// A node whose GSN type is unknown, or could not be drawn.
    Neutral,
    SupportedBy,
    InContextOf,
    /// A line that is none of GSN's relationships.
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
    /// The architecture view's module symbol (Table 1:4-3).
    Module,
    /// Its contract symbol, in the full form (CA9).
    ContractModule,
    InterfaceConnector,
    /// ModuleSupportedBy (Table 1:4-4), and those below.
    ModuleSupportedBy,
    ModuleInContextOf,
    ModuleComposite,
    /// Arrowheads at both ends: what runs each way.
    ModuleBothWays,
    AssuranceClaimPoint,
    Challenge,
    Defeated,
}

impl Symbol {
    /// Every symbol, in the legend's order: by group, as GSN v3 lists them.
    pub const ALL: [Symbol; 34] = [
        Symbol::Goal,
        Symbol::Strategy,
        Symbol::Solution,
        Symbol::Context,
        Symbol::Assumption,
        Symbol::Justification,
        Symbol::Neutral,
        Symbol::SupportedBy,
        Symbol::InContextOf,
        Symbol::NeutralRelationship,
        Symbol::Undeveloped,
        Symbol::Uninstantiated,
        Symbol::Multiplicity,
        Symbol::Optionality,
        Symbol::Choice,
        Symbol::AwayGoal,
        Symbol::AwaySolution,
        Symbol::AwayContext,
        Symbol::AwayAssumption,
        Symbol::AwayJustification,
        Symbol::ModuleReference,
        Symbol::ContractReference,
        Symbol::Public,
        Symbol::SupportedByContract,
        Symbol::Module,
        Symbol::ContractModule,
        Symbol::InterfaceConnector,
        Symbol::ModuleSupportedBy,
        Symbol::ModuleInContextOf,
        Symbol::ModuleComposite,
        Symbol::ModuleBothWays,
        Symbol::AssuranceClaimPoint,
        Symbol::Challenge,
        Symbol::Defeated,
    ];

    /// The symbol's code, which the frontend words.
    pub fn code(self) -> &'static str {
        match self {
            Symbol::Goal => "goal",
            Symbol::Strategy => "strategy",
            Symbol::Solution => "solution",
            Symbol::Context => "context",
            Symbol::Assumption => "assumption",
            Symbol::Justification => "justification",
            Symbol::Neutral => "neutral",
            Symbol::SupportedBy => "supportedBy",
            Symbol::InContextOf => "inContextOf",
            Symbol::NeutralRelationship => "neutralRelationship",
            Symbol::Undeveloped => "undeveloped",
            Symbol::Uninstantiated => "uninstantiated",
            Symbol::Multiplicity => "multiplicity",
            Symbol::Optionality => "optionality",
            Symbol::Choice => "choice",
            Symbol::AwayGoal => "awayGoal",
            Symbol::AwaySolution => "awaySolution",
            Symbol::AwayContext => "awayContext",
            Symbol::AwayAssumption => "awayAssumption",
            Symbol::AwayJustification => "awayJustification",
            Symbol::ModuleReference => "moduleReference",
            Symbol::ContractReference => "contractReference",
            Symbol::Public => "public",
            Symbol::SupportedByContract => "supportedByContract",
            Symbol::Module => "module",
            Symbol::ContractModule => "contractModule",
            Symbol::InterfaceConnector => "interfaceConnector",
            Symbol::ModuleSupportedBy => "moduleSupportedBy",
            Symbol::ModuleInContextOf => "moduleInContextOf",
            Symbol::ModuleComposite => "moduleComposite",
            Symbol::ModuleBothWays => "moduleBothWays",
            Symbol::AssuranceClaimPoint => "assuranceClaimPoint",
            Symbol::Challenge => "challenge",
            Symbol::Defeated => "defeated",
        }
    }

    pub fn group(self) -> Group {
        match self {
            Symbol::Goal
            | Symbol::Strategy
            | Symbol::Solution
            | Symbol::Context
            | Symbol::Assumption
            | Symbol::Justification
            | Symbol::Neutral => Group::Elements,
            Symbol::SupportedBy | Symbol::InContextOf | Symbol::NeutralRelationship => {
                Group::Relationships
            }
            Symbol::Undeveloped
            | Symbol::Uninstantiated
            | Symbol::Multiplicity
            | Symbol::Optionality
            | Symbol::Choice => Group::Decorators,
            Symbol::AwayGoal
            | Symbol::AwaySolution
            | Symbol::AwayContext
            | Symbol::AwayAssumption
            | Symbol::AwayJustification
            | Symbol::ModuleReference
            | Symbol::ContractReference
            | Symbol::Public
            | Symbol::SupportedByContract => Group::Modules,
            Symbol::Module
            | Symbol::ContractModule
            | Symbol::InterfaceConnector
            | Symbol::ModuleSupportedBy
            | Symbol::ModuleInContextOf
            | Symbol::ModuleComposite
            | Symbol::ModuleBothWays => Group::Architecture,
            Symbol::AssuranceClaimPoint | Symbol::Challenge | Symbol::Defeated => Group::Confidence,
        }
    }
}

/// A symbol and the diagram that draws it.
#[derive(Clone, Debug, PartialEq)]
pub struct Piece {
    pub symbol: Symbol,
    pub diagram: Diagram,
}

/// An element's shape in the legend: a Goal's, a Strategy's, a Context's
/// and an Assumption's, as wide as a line is long.
const WIDTH: f32 = 64.0;
const HEIGHT: f32 = 32.0;
/// A Solution's diameter.
const CIRCLE: f32 = 36.0;
/// A Goal that carries a decorator below it, or a compartment.
const SHORT: f32 = 24.0;
/// A line's length.
const LINE: f32 = 64.0;
/// A module or contract reference's tab: a third of its width, as the
/// layout's (`REFERENCE_TAB_WIDTH`), and as high as it is in proportion.
const TAB_HEIGHT: f32 = 8.0;
/// An away solution's width: room for its compartment's identifier on one line.
const AWAY_SOLUTION: f32 = WIDTH;
/// An away assumption's or justification's width: wider than an element's, so its arch, raised for its letter as the layout raises it, stays shallow.
const AWAY_DOME: f32 = 88.0;
/// A choice's diamond below the top of the line into it; its two lines
/// out, as long, each end this far to a side.
const CHOICE_TOP: f32 = 16.0;
const CHOICE_SPREAD: f32 = 20.0;
/// Around each piece.
const MARGIN: f32 = 4.0;
/// The identifiers the pieces show: an ACP's and an away element's module.
/// They are identifiers, as a case writes them, not words.
const ACP_LABEL: &str = "ACP1";
const MODULE_LABEL: &str = "M1";
/// An interface connector's label: an interface's identifier.
const INTERFACE_LABEL: &str = "I1";

/// Every symbol's piece, in [`Symbol::ALL`]'s order.
pub(crate) fn pieces(shaper: &Shaper<'_>, style: Style, cache: &mut Cache) -> Vec<Piece> {
    Symbol::ALL
        .into_iter()
        .map(|symbol| Piece {
            symbol,
            diagram: piece(symbol, shaper, style, cache),
        })
        .collect()
}

fn piece(symbol: Symbol, shaper: &Shaper<'_>, style: Style, cache: &mut Cache) -> Diagram {
    let id = symbol.code();
    let element = |kind: NodeKind, shape: ShapeKind, width: f32, height: f32| {
        Element::new(id, kind, shape, width, height)
    };
    let mut nodes: Vec<Element> = Vec::new();
    let mut edges: Vec<DiagramEdge> = Vec::new();
    match symbol {
        Symbol::Goal => nodes.push(element(NodeKind::Goal, ShapeKind::Rectangle, WIDTH, HEIGHT)),
        Symbol::Strategy => nodes.push(element(
            NodeKind::Strategy,
            ShapeKind::Parallelogram { skew: SKEW },
            WIDTH,
            HEIGHT,
        )),
        Symbol::Solution => {
            nodes.push(element(
                NodeKind::Solution,
                ShapeKind::Circle,
                CIRCLE,
                CIRCLE,
            ));
        }
        Symbol::Context => nodes.push(element(
            NodeKind::Context,
            ShapeKind::RoundedRectangle {
                radius: CONTEXT_RADIUS.min(HEIGHT / 2.0),
            },
            WIDTH,
            HEIGHT,
        )),
        Symbol::Assumption | Symbol::Justification => {
            let kind = if symbol == Symbol::Assumption {
                NodeKind::Assumption
            } else {
                NodeKind::Justification
            };
            nodes.push(element(kind, ShapeKind::Ellipse, WIDTH, HEIGHT));
        }
        Symbol::Neutral => nodes.push(element(
            NodeKind::Neutral,
            ShapeKind::Neutral,
            WIDTH,
            HEIGHT,
        )),
        Symbol::SupportedBy
        | Symbol::InContextOf
        | Symbol::NeutralRelationship
        | Symbol::Challenge => {
            let kind = match symbol {
                Symbol::SupportedBy => EdgeKind::SupportedBy,
                Symbol::InContextOf => EdgeKind::InContextOf,
                Symbol::NeutralRelationship => EdgeKind::Neutral,
                _ => EdgeKind::Challenge,
            };
            edges.push(line(id, kind, None, false, across(LINE)));
        }
        Symbol::Multiplicity | Symbol::Optionality => {
            let ball = if symbol == Symbol::Multiplicity {
                MultiplicityKind::Many
            } else {
                MultiplicityKind::Optional
            };
            edges.push(line(
                id,
                EdgeKind::SupportedBy,
                Some(ball),
                false,
                across(LINE),
            ));
        }
        Symbol::AssuranceClaimPoint => {
            let mut edge = line(id, EdgeKind::SupportedBy, None, false, across(LINE));
            acp(&mut edge, shaper, style);
            edges.push(edge);
        }
        Symbol::Undeveloped | Symbol::Uninstantiated | Symbol::SupportedByContract => {
            let mut goal = element(NodeKind::Goal, ShapeKind::Rectangle, WIDTH, SHORT);
            goal.node.undeveloped = symbol == Symbol::Undeveloped;
            goal.node.uninstantiated = symbol == Symbol::Uninstantiated;
            goal.node.supported_by_contract = symbol == Symbol::SupportedByContract;
            nodes.push(goal);
        }
        Symbol::Public | Symbol::Defeated => {
            let mut goal = element(NodeKind::Goal, ShapeKind::Rectangle, WIDTH, HEIGHT);
            goal.node.public = symbol == Symbol::Public;
            goal.node.defeated = symbol == Symbol::Defeated;
            nodes.push(goal);
        }
        Symbol::Choice => {
            // A line into the diamond's top, with no arrowhead (Figure
            // 1:3-1; E14), and a line from its bottom to each of two
            // alternatives below.
            let centre = WIDTH / 2.0;
            let mut choice = element(
                NodeKind::Choice,
                ShapeKind::Diamond,
                CHOICE_WIDTH,
                CHOICE_HEIGHT,
            );
            choice.origin = Point {
                x: centre - CHOICE_WIDTH / 2.0,
                y: CHOICE_TOP,
            };
            nodes.push(choice);
            let into = vec![
                Point { x: centre, y: 0.0 },
                Point {
                    x: centre,
                    y: CHOICE_TOP,
                },
            ];
            edges.push(line(id, EdgeKind::SupportedBy, None, true, into));
            let bottom = CHOICE_TOP + CHOICE_HEIGHT;
            for to in [centre - CHOICE_SPREAD, centre + CHOICE_SPREAD] {
                let out = vec![
                    Point {
                        x: centre,
                        y: bottom,
                    },
                    Point {
                        x: to,
                        y: bottom + CHOICE_TOP,
                    },
                ];
                edges.push(line(id, EdgeKind::SupportedBy, None, false, out));
            }
        }
        Symbol::AwayGoal => {
            nodes.push(element(NodeKind::Goal, ShapeKind::Rectangle, WIDTH, SHORT).away(id));
        }
        Symbol::AwaySolution => {
            let arch = AWAY_SOLUTION * SEMICIRCLE_RATIO;
            nodes.push(
                element(
                    NodeKind::Solution,
                    ShapeKind::Dome { height: arch },
                    AWAY_SOLUTION,
                    arch + PADDING / 2.0,
                )
                .away(id),
            );
        }
        Symbol::AwayContext => nodes.push(
            element(
                NodeKind::Context,
                ShapeKind::RoundedTop {
                    radius: CONTEXT_RADIUS.min(SHORT / 2.0),
                },
                WIDTH,
                SHORT,
            )
            .away(id),
        ),
        Symbol::AwayAssumption | Symbol::AwayJustification => {
            let kind = if symbol == Symbol::AwayAssumption {
                NodeKind::Assumption
            } else {
                NodeKind::Justification
            };
            // The layout's arch, raised as on any narrow dome until its letter fits under the top.
            let arch = dome_arch(kind, AWAY_DOME, shaper, style);
            nodes.push(
                element(
                    kind,
                    ShapeKind::Dome { height: arch },
                    AWAY_DOME,
                    arch + PADDING / 2.0,
                )
                .away(id),
            );
        }
        Symbol::ModuleReference
        | Symbol::ContractReference
        | Symbol::Module
        | Symbol::ContractModule
        | Symbol::InterfaceConnector => {
            let kind = match symbol {
                Symbol::ModuleReference => NodeKind::ModuleReference,
                Symbol::ContractReference => NodeKind::ContractReference,
                Symbol::ContractModule => NodeKind::Contract,
                _ => NodeKind::Module,
            };
            let (tab_width, tab_height) = (WIDTH / 3.0, TAB_HEIGHT);
            let shape = if matches!(kind, NodeKind::ContractReference | NodeKind::Contract) {
                ShapeKind::ContractReference {
                    tab_width,
                    tab_height,
                }
            } else {
                ShapeKind::ModuleReference {
                    tab_width,
                    tab_height,
                }
            };
            // The connector's label is inside the symbol.
            let height = if symbol == Symbol::InterfaceConnector {
                HEIGHT
            } else {
                SHORT
            };
            nodes.push(element(kind, shape, WIDTH, height));
        }
        Symbol::ModuleSupportedBy
        | Symbol::ModuleInContextOf
        | Symbol::ModuleComposite
        | Symbol::ModuleBothWays => {
            let support = symbol != Symbol::ModuleInContextOf;
            let context = matches!(symbol, Symbol::ModuleInContextOf | Symbol::ModuleComposite);
            let link = Link {
                id: format!("legend-{id}"),
                from: format!("legend-{id}-from"),
                to: format!("legend-{id}-to"),
                forward: Relation { support, context },
                // Another head than the one forward: each is read by itself.
                backward: Relation {
                    support: false,
                    context: symbol == Symbol::ModuleBothWays,
                },
                at_from: Vec::new(),
                at_to: Vec::new(),
            };
            edges.push(architecture::edge(&link, across(LINE)));
        }
    }
    // Each node drawn as the layout draws one: its compartment, then its
    // decorators and its letter.
    let mut nodes: Vec<DiagramNode> = nodes
        .iter()
        .map(|each| each.drawn(shaper, style, cache))
        .collect();
    if symbol == Symbol::InterfaceConnector {
        for node in &mut nodes {
            // On the top edge, where the tab leaves it clear.
            let rect = node.shape.rect;
            let (connector, square) = architecture::connector(
                Point {
                    x: rect.x + rect.width / 2.0,
                    y: rect.y,
                },
                rect.y,
                INTERFACE_LABEL.to_owned(),
                vec![format!("legend-{id}-interface")],
                shaper,
                style,
            );
            node.bounds = node.bounds.union(&square);
            node.decorators.push(connector);
        }
    }
    finish(nodes, edges)
}

/// A node of the legend: its shape, `width` by `height` above an away
/// element's compartment, and where it is drawn.
struct Element {
    node: Node,
    shape: Shape,
    /// Where the shape's top left is drawn.
    origin: Point,
}

impl Element {
    fn new(id: &str, kind: NodeKind, shape: ShapeKind, width: f32, height: f32) -> Self {
        Self {
            node: Node {
                id: format!("legend-{id}"),
                kind,
                undeveloped: false,
                supported_by_contract: false,
                uninstantiated: false,
                defeated: false,
                identifier: String::new(),
                name: None,
                statement: None,
                name_language: None,
                statement_language: None,
                term: None,
                elsewhere: None,
                away: None,
                public: false,
                reference: None,
                contract: None,
                module: None,
                module_shown: None,
            },
            shape: Shape {
                kind: shape,
                rect: Rect {
                    x: 0.0,
                    y: 0.0,
                    width,
                    height,
                },
            },
            origin: Point { x: 0.0, y: 0.0 },
        }
    }

    /// The element as an away element of module `M1`.
    fn away(mut self, id: &str) -> Self {
        self.node.away = Some(Away {
            cites: format!("legend-{id}-cited"),
            module: format!("legend-{id}-module"),
            module_name: MODULE_LABEL.to_owned(),
            package: format!("legend-{id}-module"),
            file: None,
            differs: Vec::new(),
            unpublished: None,
        });
        self
    }

    /// The element drawn as the layout draws a node: its compartment below
    /// the shape, then what [`decorate`] places on and around it.
    fn drawn(&self, shaper: &Shaper<'_>, style: Style, cache: &mut Cache) -> DiagramNode {
        let mut shape = self.shape;
        let mut compartment = None;
        if let Some(away) = &self.node.away {
            let (mark, height) = away_compartment(
                away,
                shape.rect.width,
                shape.rect.height,
                shaper,
                style,
                cache,
            );
            shape.rect.height += height;
            compartment = Some(mark);
        }
        let (decorators, footprint) =
            decorate(&self.node, &shape, public_inside(&self.node), shaper, style);
        let sized = Sized {
            shape,
            text: Vec::new(),
            decorators,
            away: compartment,
            footprint,
        };
        translate(&self.node, &sized, self.origin)
    }
}

/// A line across, from the origin to `(length, 0)`.
fn across(length: f32) -> Vec<Point> {
    vec![Point { x: 0.0, y: 0.0 }, Point { x: length, y: 0.0 }]
}

/// The line along `path` of a relationship of `kind`, as the layout draws
/// one ([`edge_geometry`]), with a ball of `ball` where the layout places
/// it (E13): on the line, a gap before the arrowhead's base. `into_choice`,
/// it has no arrowhead (E14).
fn line(
    id: &str,
    kind: EdgeKind,
    ball: Option<MultiplicityKind>,
    into_choice: bool,
    path: Vec<Point>,
) -> DiagramEdge {
    let relationship = af_gsn::view::Edge {
        from: format!("legend-{id}-from"),
        to: format!("legend-{id}-to"),
        to_relationship: false,
        kind,
        relationship: format!("legend-{id}"),
        multiplicity: ball.map(|kind| Multiplicity { kind, label: None }),
        defeated: false,
    };
    let mut edge = edge_geometry(&relationship, path, Placement::None, into_choice);
    if let Some(kind) = ball {
        let (centre, _) = back_from_end(&edge.points, BALL_GAP + BALL_RADIUS);
        edge.bounds = edge.bounds.union(&ball_circle(&edge.points));
        edge.multiplicity = Some(MultiplicityMark {
            kind,
            centre,
            radius: BALL_RADIUS,
            label: None,
        });
    }
    edge
}

/// An assurance claim point at the middle of `edge`'s line (E11): its
/// square on the line, its label above the line beside the square.
fn acp(edge: &mut DiagramEdge, shaper: &Shaper<'_>, style: Style) {
    let (Some(first), Some(last)) = (edge.points.first(), edge.points.last()) else {
        return;
    };
    let middle = Point {
        x: (first.x + last.x) / 2.0,
        y: (first.y + last.y) / 2.0,
    };
    let square = Rect {
        x: middle.x - ACP_HALF,
        y: middle.y - ACP_HALF,
        width: 2.0 * ACP_HALF,
        height: 2.0 * ACP_HALF,
    };
    let (size, line_height, font) = role_style(TextRole::Acp, style);
    let label = TextLine {
        text: ACP_LABEL.to_owned(),
        role: TextRole::Acp,
        x: square.right() + ACP_GAP,
        baseline: baseline_in(shaper, style, square.y - line_height, TextRole::Acp),
        width: shaper.width(ACP_LABEL, size, font),
        size,
        weight: font.weight(),
    };
    edge.bounds = edge.bounds.union(&square).union(&label.rough_box());
    edge.acps.push(AcpMark {
        claim: format!("{}-claim", edge.relationship),
        package: None,
        description: false,
        square,
        label,
    });
}

/// The diagram of `nodes` and `edges`, its bounds everything drawn with
/// `MARGIN` around it.
fn finish(nodes: Vec<DiagramNode>, edges: Vec<DiagramEdge>) -> Diagram {
    let drawn = nodes
        .iter()
        .map(|node| node.bounds)
        .chain(edges.iter().map(|edge| edge.bounds))
        .reduce(|all, rect| all.union(&rect))
        .unwrap_or(Rect {
            x: 0.0,
            y: 0.0,
            width: 0.0,
            height: 0.0,
        });
    Diagram {
        nodes,
        edges,
        bounds: Rect {
            x: drawn.x - MARGIN,
            y: drawn.y - MARGIN,
            width: drawn.width + 2.0 * MARGIN,
            height: drawn.height + 2.0 * MARGIN,
        },
    }
}

/// The symbols `diagram` draws, in [`Symbol::ALL`]'s order: the legend's
/// "In this case". An argument view's diagram; the architecture view's is
/// read by [`used_in_architecture`].
pub fn used(diagram: &Diagram) -> Vec<Symbol> {
    let mut found = std::collections::BTreeSet::new();
    for node in &diagram.nodes {
        let away = node.away.is_some();
        let symbol = match node.kind {
            NodeKind::Goal if away => Some(Symbol::AwayGoal),
            NodeKind::Solution if away => Some(Symbol::AwaySolution),
            NodeKind::Context if away => Some(Symbol::AwayContext),
            NodeKind::Assumption if away => Some(Symbol::AwayAssumption),
            NodeKind::Justification if away => Some(Symbol::AwayJustification),
            NodeKind::Goal => Some(Symbol::Goal),
            NodeKind::Strategy => Some(Symbol::Strategy),
            NodeKind::Solution => Some(Symbol::Solution),
            NodeKind::Context => Some(Symbol::Context),
            NodeKind::Assumption => Some(Symbol::Assumption),
            NodeKind::Justification => Some(Symbol::Justification),
            NodeKind::ModuleReference => Some(Symbol::ModuleReference),
            NodeKind::ContractReference => Some(Symbol::ContractReference),
            NodeKind::Choice => Some(Symbol::Choice),
            NodeKind::Neutral => Some(Symbol::Neutral),
            // The architecture view's alone.
            NodeKind::Module | NodeKind::Contract => None,
        };
        found.extend(symbol);
        for decorator in &node.decorators {
            found.extend(match decorator {
                Decorator::Undeveloped { .. } => Some(Symbol::Undeveloped),
                Decorator::Uninstantiated { .. } => Some(Symbol::Uninstantiated),
                Decorator::Public { .. } => Some(Symbol::Public),
                Decorator::Contract { .. } => Some(Symbol::SupportedByContract),
                Decorator::Defeated { .. } => Some(Symbol::Defeated),
                Decorator::ChoiceLabel { .. }
                | Decorator::Letter { .. }
                | Decorator::OffDiagram { .. }
                | Decorator::Connector { .. } => None,
            });
        }
    }
    for edge in &diagram.edges {
        found.extend(match edge.kind {
            EdgeKind::SupportedBy => Some(Symbol::SupportedBy),
            EdgeKind::InContextOf => Some(Symbol::InContextOf),
            EdgeKind::Challenge => Some(Symbol::Challenge),
            EdgeKind::Neutral => Some(Symbol::NeutralRelationship),
        });
        if let Some(ball) = &edge.multiplicity {
            found.insert(match ball.kind {
                MultiplicityKind::Many => Symbol::Multiplicity,
                MultiplicityKind::Optional => Symbol::Optionality,
            });
        }
        if !edge.acps.is_empty() {
            found.insert(Symbol::AssuranceClaimPoint);
        }
        if edge.cross.is_some() {
            found.insert(Symbol::Defeated);
        }
    }
    found.into_iter().collect()
}

/// The symbols the architecture view's `diagram` draws, in
/// [`Symbol::ALL`]'s order (#1683): its module and contract symbols, their
/// interface connectors, what each arrowhead says, and a line with
/// arrowheads at both ends.
pub fn used_in_architecture(diagram: &Diagram) -> Vec<Symbol> {
    let mut found = std::collections::BTreeSet::new();
    for node in &diagram.nodes {
        found.insert(if node.kind == NodeKind::Contract {
            Symbol::ContractModule
        } else {
            Symbol::Module
        });
        if node
            .decorators
            .iter()
            .any(|decorator| matches!(decorator, Decorator::Connector { .. }))
        {
            found.insert(Symbol::InterfaceConnector);
        }
    }
    for edge in &diagram.edges {
        let relation = |arrowhead: Arrowhead| match arrowhead {
            Arrowhead::Filled => Some(Symbol::ModuleSupportedBy),
            Arrowhead::Hollow => Some(Symbol::ModuleInContextOf),
            Arrowhead::Open => Some(Symbol::ModuleComposite),
            Arrowhead::None => None,
        };
        found.extend(relation(edge.arrowhead));
        // The composite's second chevron, then what runs back.
        let forward = usize::from(edge.arrowhead == Arrowhead::Open);
        if let Some(back) = edge.heads.get(forward) {
            found.extend(relation(back.arrowhead));
            found.insert(Symbol::ModuleBothWays);
        }
    }
    found.into_iter().collect()
}
