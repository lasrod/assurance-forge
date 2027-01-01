//! The drawing of a render model as an SVG tree (DX1, DX2, DX4 and DX5 of
//! `docs/roadmap/diagram-export.md`): what the canvas draws of the argument,
//! from the same geometry, as elements with their attributes. The SVG export
//! writes it as XML with the faces embedded (`af-export`); the interactive
//! export will carry the same tree (DX11).
//!
//! It draws the shapes, texts, decorators, lines, arrowheads, assurance
//! claim points, balls and their labels, away elements' compartments, and
//! the underlines of the terms the statements use, in the canvas's order
//! and with its line widths and dashes. It draws no problem mark,
//! selection, hover, review request or proposal: the export is the
//! argument, not the editor's state (DX2).
//!
//! Each colour is a class whose rule reads a custom property with the
//! theme's value as its default ([`style`]), so a page that puts the SVG in
//! itself can set the colours. Nothing is drawn with `style=""`, a script,
//! an event attribute or a `foreignObject`, and nothing refers outside the
//! file.

use std::collections::HashSet;
use std::fmt::Write as _;

use af_gsn::view::{MultiplicityKind, NodeKind};

use crate::model::{
    Arrowhead, Cross, Decorator, Diagram, DiagramEdge, DiagramNode, LineStyle, Point, Rect,
    ShapeKind, TextLine, TextRole,
};
use crate::text::{Font, Weight};

/// An element of the tree, with its attributes in the order written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Element {
    pub name: String,
    pub attributes: Vec<(String, String)>,
    pub children: Vec<Content>,
}

/// What an element holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Content {
    Element(Element),
    Text(String),
}

impl Element {
    pub fn new(name: &str) -> Self {
        Self {
            name: name.to_owned(),
            attributes: Vec::new(),
            children: Vec::new(),
        }
    }

    /// The element with `name` set to `value`.
    pub fn with(mut self, name: &str, value: impl Into<String>) -> Self {
        self.set(name, value);
        self
    }

    /// Sets the attribute `name`, in its place if it is there, else last.
    pub fn set(&mut self, name: &str, value: impl Into<String>) {
        let value = value.into();
        match self.attributes.iter_mut().find(|(each, _)| each == name) {
            Some((_, old)) => *old = value,
            None => self.attributes.push((name.to_owned(), value)),
        }
    }

    pub fn attribute(&self, name: &str) -> Option<&str> {
        self.attributes
            .iter()
            .find(|(each, _)| each == name)
            .map(|(_, value)| value.as_str())
    }

    /// The element with `child` added last.
    pub fn child(mut self, child: Element) -> Self {
        self.children.push(Content::Element(child));
        self
    }

    /// The element with `text` added last.
    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.children.push(Content::Text(text.into()));
        self
    }

    /// The elements it holds, in order.
    pub fn elements(&self) -> impl Iterator<Item = &Element> {
        self.children.iter().filter_map(|child| match child {
            Content::Element(element) => Some(element),
            Content::Text(_) => None,
        })
    }

    pub fn elements_mut(&mut self) -> impl Iterator<Item = &mut Element> {
        self.children.iter_mut().filter_map(|child| match child {
            Content::Element(element) => Some(element),
            Content::Text(_) => None,
        })
    }

    /// Its text and its elements' text, in order.
    pub fn text_content(&self) -> String {
        let mut text = String::new();
        self.collect_text(&mut text);
        text
    }

    fn collect_text(&self, out: &mut String) {
        for child in &self.children {
            match child {
                Content::Text(text) => out.push_str(text),
                Content::Element(element) => element.collect_text(out),
            }
        }
    }

    /// The element and every element under it, depth first.
    pub fn descendants(&self) -> Vec<&Element> {
        let mut found = vec![self];
        let mut at = 0;
        while at < found.len() {
            let element = found[at];
            let children: Vec<&Element> = element.elements().collect();
            found.splice(at + 1..at + 1, children);
            at += 1;
        }
        found
    }

    /// The element as XML, with `&`, `<`, `>` and the quote escaped, and
    /// characters XML does not allow left out.
    pub fn write(&self, out: &mut String) {
        out.push('<');
        out.push_str(&self.name);
        for (name, value) in &self.attributes {
            let _ = write!(out, " {name}=\"");
            escape(value, out);
            out.push('"');
        }
        if self.children.is_empty() {
            out.push_str("/>");
            return;
        }
        out.push('>');
        for child in &self.children {
            match child {
                Content::Text(text) => escape(text, out),
                Content::Element(element) => element.write(out),
            }
        }
        let _ = write!(out, "</{}>", self.name);
    }
}

/// `text` escaped for XML text and attribute values. A character XML 1.0
/// does not allow (most control characters, a lone surrogate cannot occur
/// in a `str`) is left out: it cannot be written, and is drawn as nothing.
fn escape(text: &str, out: &mut String) {
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\t' | '\n' | '\r' => {
                let _ = write!(out, "&#{};", c as u32);
            }
            c if (c as u32) < 0x20 || c == '\u{FFFE}' || c == '\u{FFFF}' => {}
            c => out.push(c),
        }
    }
}

/// The look of an export (DX5): light or dark.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Theme {
    Light,
    Dark,
}

/// The colours the diagram is drawn with: the canvas's own
/// (`--af-diagram-*` in `ui/src/app.css`), copied as values (DX20).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Colours {
    /// The ground the diagram is on.
    pub ground: &'static str,
    /// A node's fill.
    pub fill: &'static str,
    /// Outlines, lines, arrowheads, assurance claim points and balls.
    pub line: &'static str,
    /// A node's text.
    pub text: &'static str,
    /// Identifiers, labels and underlines.
    pub secondary: &'static str,
    /// The module symbol's shade (GSN v3 Table 1:4-1).
    pub module: &'static str,
}

impl Theme {
    pub fn colours(self) -> Colours {
        match self {
            Theme::Light => Colours {
                ground: "#e4e9ef",
                fill: "#ffffff",
                line: "#364250",
                text: "#161c23",
                secondary: "#4d5a69",
                module: "#e1e5d8",
            },
            Theme::Dark => Colours {
                ground: "#0a0d12",
                fill: "#1b232e",
                line: "#93a3b5",
                text: "#eef2f6",
                secondary: "#a7b4c2",
                module: "#313839",
            },
        }
    }
}

/// The font families a drawing names: the stack of names and statements,
/// and the identifiers' (`'AF Export Mono', 'AF Export Sans', …`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Families<'a> {
    pub sans: &'a str,
    pub mono: &'a str,
}

/// The rules of a drawing's classes in `theme`: each colour a custom
/// property (`--af-ground`, `--af-fill`, `--af-line`, `--af-text`,
/// `--af-secondary`, `--af-module`) with the theme's value as its default,
/// and the font families.
pub fn style(theme: Theme, families: Families<'_>) -> String {
    let c = theme.colours();
    let ground = format!("var(--af-ground,{})", c.ground);
    let fill = format!("var(--af-fill,{})", c.fill);
    let line = format!("var(--af-line,{})", c.line);
    let text = format!("var(--af-text,{})", c.text);
    let secondary = format!("var(--af-secondary,{})", c.secondary);
    let module = format!("var(--af-module,{})", c.module);
    let mut rules = String::new();
    let _ = write!(
        rules,
        ".af-diagram{{stroke-linejoin:round}}\
         .af-ground{{fill:{ground}}}\
         .af-shape{{fill:{fill};stroke:{line}}}\
         .af-neutral{{stroke-dasharray:4 3}}\
         .af-line{{fill:none;stroke:{line}}}\
         .af-dashed{{stroke-dasharray:6 4}}\
         .af-dotted{{stroke-dasharray:1.5 3.5;stroke-linecap:round}}\
         .af-head-filled,.af-ball-many,.af-choice{{fill:{line};stroke:{line}}}\
         .af-head-hollow,.af-ball-optional,.af-mark{{fill:{ground};stroke:{line}}}\
         .af-head-open{{fill:none;stroke:{line}}}\
         .af-acp{{fill:{line}}}\
         .af-cross{{fill:none;stroke:{line};stroke-width:1.5;stroke-linecap:round}}\
         .af-divider{{stroke:{line}}}\
         .af-module{{fill:{module};stroke:{secondary}}}\
         .af-off-diagram{{fill:{secondary};stroke:{line}}}\
         .af-text{{fill:{text}}}\
         .af-meta,.af-underline{{fill:{secondary}}}\
         .af-sans{{font-family:{}}}\
         .af-mono{{font-family:{}}}",
        families.sans, families.mono
    );
    rules
}

/// What the drawing says of itself (DX4), in the interface's words.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Words<'a> {
    /// `<title>`: the case's name and the view's.
    pub title: &'a str,
    /// `<desc>`: what the diagram holds.
    pub description: &'a str,
    /// The language of the words, a BCP 47 tag, and of the case's text drawn
    /// where `texts` names no other.
    pub language: &'a str,
    /// The language the case's text is drawn in, where it is not the
    /// words' (#1690): the drawing is then in it, and its `<title>` and
    /// `<desc>` in the words'.
    pub texts: Option<&'a str>,
}

/// The `id` of the drawing's `<title>` and `<desc>`.
pub const TITLE_ID: &str = "af-title";
pub const DESCRIPTION_ID: &str = "af-desc";

/// `diagram` drawn as an `<svg>` element: its `<title>` and `<desc>`, the
/// ground, the edges and then the nodes, as the canvas draws them. Each
/// node is a `<g>` with an `id` made from its SACM id (`af-` and the id)
/// and a `<title>` from `titles`, when it gives one. The caller adds the
/// `<style>` ([`style`]) and anything else after the `<desc>`.
pub fn drawing(
    diagram: &Diagram,
    words: &Words<'_>,
    titles: impl Fn(&DiagramNode) -> Option<String>,
) -> Element {
    let b = diagram.bounds;
    let language = words.texts.unwrap_or(words.language);
    let said = |name: &str, id: &str, text: &str| {
        let element = Element::new(name).with("id", id);
        if language == words.language {
            element.text(text)
        } else {
            element
                .with("lang", words.language)
                .with("xml:lang", words.language)
                .text(text)
        }
    };
    let mut svg = Element::new("svg")
        .with("xmlns", "http://www.w3.org/2000/svg")
        .with(
            "viewBox",
            format!(
                "{} {} {} {}",
                num(b.x),
                num(b.y),
                num(b.width),
                num(b.height)
            ),
        )
        .with("width", num(b.width))
        .with("height", num(b.height))
        .with("class", "af-diagram")
        .with("role", "img")
        .with("aria-labelledby", format!("{TITLE_ID} {DESCRIPTION_ID}"))
        .with("lang", language)
        .with("xml:lang", language)
        // A line's spaces are drawn as the layout measured them.
        .with("xml:space", "preserve")
        .child(said("title", TITLE_ID, words.title))
        .child(said("desc", DESCRIPTION_ID, words.description))
        .child(rect("af-ground", b));
    let mut edges = Element::new("g").with("class", "af-edges");
    for edge in &diagram.edges {
        edges = edges.child(draw_edge(edge));
    }
    let mut nodes = Element::new("g").with("class", "af-nodes");
    let mut ids = reserved_ids();
    for node in &diagram.nodes {
        let id = unique_id(&node.id, &mut ids);
        nodes = nodes.child(draw_node(node, id, titles(node)));
    }
    svg.children.push(Content::Element(edges));
    svg.children.push(Content::Element(nodes));
    svg
}

/// `af-` and the SACM id: an XML name, since an XMI id is one. A character
/// a name cannot hold becomes `_` and its code point in hex, and a second
/// node with the same name gets `-2`, `-3`, … after it.
pub fn node_id(id: &str) -> String {
    let mut name = String::from("af-");
    for c in id.chars() {
        if c.is_alphanumeric() || matches!(c, '-' | '_' | '.') {
            name.push(c);
        } else {
            let _ = write!(name, "_{:x}_", c as u32);
        }
    }
    name
}

/// The ids the drawing gives before its nodes': a node whose id is `title`
/// or `desc` is not given the title's or the description's.
fn reserved_ids() -> HashSet<String> {
    [TITLE_ID, DESCRIPTION_ID].map(str::to_owned).into()
}

fn unique_id(id: &str, taken: &mut HashSet<String>) -> String {
    let base = node_id(id);
    let mut name = base.clone();
    let mut n = 1;
    while !taken.insert(name.clone()) {
        n += 1;
        name = format!("{base}-{n}");
    }
    name
}

/// A number as the file writes it: to a hundredth of a pixel, without
/// trailing zeros.
pub fn num(value: f32) -> String {
    let rounded = (f64::from(value) * 100.0).round() / 100.0;
    let mut text = format!("{rounded:.2}");
    while text.ends_with('0') {
        text.pop();
    }
    if text.ends_with('.') {
        text.pop();
    }
    if text == "-0" {
        text = "0".to_owned();
    }
    text
}

fn points(points: &[Point]) -> String {
    points
        .iter()
        .map(|p| format!("{},{}", num(p.x), num(p.y)))
        .collect::<Vec<_>>()
        .join(" ")
}

fn rect(class: &str, r: Rect) -> Element {
    Element::new("rect")
        .with("class", class)
        .with("x", num(r.x))
        .with("y", num(r.y))
        .with("width", num(r.width))
        .with("height", num(r.height))
}

/// A line of text at its place, in its family, size and weight.
fn text_line(line: &TextLine, colour: &str) -> Element {
    let family = match line.role.font() {
        Font::Mono => "af-mono",
        Font::Regular | Font::SemiBold => "af-sans",
    };
    Element::new("text")
        .with("class", format!("{colour} {family}"))
        .with("x", num(line.x))
        .with("y", num(line.baseline))
        .with("font-size", num(line.size))
        .with("font-weight", weight(line.weight))
        .text(&line.text)
}

fn weight(weight: Weight) -> &'static str {
    match weight {
        Weight::Regular => "400",
        Weight::SemiBold => "600",
    }
}

/// The underline 2 px below a line's baseline, 1 px high, as the canvas
/// draws a link's; `class` says which it is.
fn underline(class: &'static str, x: f32, baseline: f32, width: f32) -> Element {
    rect(
        class,
        Rect {
            x,
            y: baseline + 2.0,
            width,
            height: 1.0,
        },
    )
}

/// An arrowhead: its tip, then its two other corners.
fn head(arrowhead: Arrowhead, [tip, left, right]: [Point; 3]) -> Element {
    match arrowhead {
        Arrowhead::Open => Element::new("polyline")
            .with("class", "af-head-open")
            .with("points", points(&[left, tip, right])),
        Arrowhead::Filled => Element::new("polygon")
            .with("class", "af-head-filled")
            .with("points", points(&[tip, left, right])),
        Arrowhead::Hollow => Element::new("polygon")
            .with("class", "af-head-hollow")
            .with("points", points(&[tip, left, right])),
        // E14: the line into a choice's diamond has none.
        Arrowhead::None => Element::new("g"),
    }
}

fn draw_edge(edge: &DiagramEdge) -> Element {
    let class = match edge.style {
        LineStyle::Solid => "af-line",
        LineStyle::Dashed => "af-line af-dashed",
        LineStyle::Dotted => "af-line af-dotted",
    };
    let mut g = Element::new("g").with("class", "af-edge").child(
        Element::new("polyline")
            .with("class", class)
            .with("points", points(&edge.points)),
    );
    g = g.child(head(edge.arrowhead, edge.head));
    // The architecture view's further heads (Table 1:4-4).
    for more in &edge.heads {
        g = g.child(head(more.arrowhead, more.points));
    }
    // GSN's ball just before the arrowhead (E13).
    if let Some(ball) = &edge.multiplicity {
        let class = match ball.kind {
            MultiplicityKind::Many => "af-ball-many",
            MultiplicityKind::Optional => "af-ball-optional",
        };
        g = g.child(
            Element::new("circle")
                .with("class", class)
                .with("cx", num(ball.centre.x))
                .with("cy", num(ball.centre.y))
                .with("r", num(ball.radius)),
        );
    }
    // Assurance claim points: a solid square, its label beside it.
    for acp in &edge.acps {
        g = g
            .child(rect("af-acp", acp.square))
            .child(text_line(&acp.label, "af-meta"));
    }
    if let Some(label) = edge
        .multiplicity
        .as_ref()
        .and_then(|ball| ball.label.as_ref())
    {
        g = g.child(text_line(label, "af-meta"));
    }
    // GSN's defeated decorator on the relationship's first edge (DF4).
    if let Some(cross) = &edge.cross {
        g = g.child(draw_cross(cross));
    }
    g
}

/// The class of a node's kind.
fn kind_class(kind: NodeKind) -> &'static str {
    match kind {
        NodeKind::Goal => "af-goal",
        NodeKind::Strategy => "af-strategy",
        NodeKind::Solution => "af-solution",
        NodeKind::Context => "af-context",
        NodeKind::Assumption => "af-assumption",
        NodeKind::Justification => "af-justification",
        NodeKind::ModuleReference => "af-module-reference",
        NodeKind::ContractReference => "af-contract-reference",
        NodeKind::Choice => "af-choice-node",
        NodeKind::Neutral => "af-neutral-node",
        NodeKind::Module => "af-module-symbol",
        NodeKind::Contract => "af-contract-symbol",
    }
}

fn shape(node: &DiagramNode) -> Element {
    let r = node.shape.rect;
    match node.shape.kind {
        ShapeKind::Rectangle => rect("af-shape", r),
        // Table 1:4-1: the rectangle, and its tab or tabs adjoining it.
        ShapeKind::ModuleReference { .. } | ShapeKind::ContractReference { .. } => {
            let mut g = Element::new("g").child(rect("af-shape", r));
            for tab in node.shape.tabs() {
                g = g.child(rect("af-shape af-tab", tab));
            }
            g
        }
        ShapeKind::Neutral => rect("af-shape af-neutral", r),
        // E14: GSN's solid diamond (Table 1:3-1).
        ShapeKind::Diamond => {
            let c = r.centre();
            Element::new("polygon")
                .with("class", "af-shape af-choice")
                .with(
                    "points",
                    points(&[
                        Point { x: c.x, y: r.y },
                        Point {
                            x: r.right(),
                            y: c.y,
                        },
                        Point {
                            x: c.x,
                            y: r.bottom(),
                        },
                        Point { x: r.x, y: c.y },
                    ]),
                )
        }
        ShapeKind::RoundedRectangle { radius } => rect("af-shape", r)
            .with("rx", num(radius))
            .with("ry", num(radius)),
        ShapeKind::Ellipse | ShapeKind::Circle => {
            let c = r.centre();
            Element::new("ellipse")
                .with("class", "af-shape")
                .with("cx", num(c.x))
                .with("cy", num(c.y))
                .with("rx", num(r.width / 2.0))
                .with("ry", num(r.height / 2.0))
        }
        ShapeKind::Parallelogram { .. } => Element::new("polygon")
            .with("class", "af-shape")
            .with("points", points(&node.shape.polygon())),
        ShapeKind::RoundedTop { radius } => Element::new("path").with("class", "af-shape").with(
            "d",
            // Across the top with its corners rounded, then down the
            // sides and across the square bottom.
            format!(
                "M{},{}A{},{} 0 0 1 {},{}L{},{}A{},{} 0 0 1 {},{}L{},{}L{},{}Z",
                num(r.x),
                num(r.y + radius),
                num(radius),
                num(radius),
                num(r.x + radius),
                num(r.y),
                num(r.right() - radius),
                num(r.y),
                num(radius),
                num(radius),
                num(r.right()),
                num(r.y + radius),
                num(r.right()),
                num(r.bottom()),
                num(r.x),
                num(r.bottom())
            ),
        ),
        ShapeKind::Dome { height } => Element::new("path").with("class", "af-shape").with(
            "d",
            // The semi-ellipse, then down the sides and across the bottom.
            format!(
                "M{},{}A{},{} 0 0 1 {},{}L{},{}L{},{}Z",
                num(r.x),
                num(r.y + height),
                num(r.width / 2.0),
                num(height),
                num(r.right()),
                num(r.y + height),
                num(r.right()),
                num(r.bottom()),
                num(r.x),
                num(r.bottom())
            ),
        ),
    }
}

fn draw_node(node: &DiagramNode, id: String, title: Option<String>) -> Element {
    let mut g = Element::new("g")
        .with("id", id)
        .with("class", format!("af-node {}", kind_class(node.kind)));
    if let Some(title) = title {
        g = g.child(Element::new("title").text(title));
    }
    g = g.child(shape(node));
    // The cross is drawn over everything else of the node (DF3).
    let mut crosses: Vec<Cross> = Vec::new();
    for decorator in &node.decorators {
        let drawn = match decorator {
            Decorator::Defeated { cross } => {
                crosses.push(*cross);
                continue;
            }
            Decorator::Undeveloped { centre, half } => {
                Element::new("polygon").with("class", "af-mark").with(
                    "points",
                    points(&[
                        Point {
                            x: centre.x,
                            y: centre.y - half,
                        },
                        Point {
                            x: centre.x + half,
                            y: centre.y,
                        },
                        Point {
                            x: centre.x,
                            y: centre.y + half,
                        },
                        Point {
                            x: centre.x - half,
                            y: centre.y,
                        },
                    ]),
                )
            }
            // The diamond's upper half: over a diamond about the same
            // centre, GSN's combined mark (Table 1:3-2).
            Decorator::Uninstantiated { centre, half } => {
                Element::new("polygon").with("class", "af-mark").with(
                    "points",
                    points(&[
                        Point {
                            x: centre.x,
                            y: centre.y - half,
                        },
                        Point {
                            x: centre.x + half,
                            y: centre.y,
                        },
                        Point {
                            x: centre.x - half,
                            y: centre.y,
                        },
                    ]),
                )
            }
            // E14: "the optional label next to the diamond".
            Decorator::ChoiceLabel { label } => text_line(label, "af-meta"),
            Decorator::Letter {
                text,
                x,
                baseline,
                size,
            } => Element::new("text")
                .with("class", "af-text af-sans")
                .with("x", num(*x))
                .with("y", num(*baseline))
                .with("font-size", num(*size))
                .with("font-weight", weight(Weight::SemiBold))
                .text(text.to_string()),
            // Table 1:4-1's miniature module symbol (R26), outlined as the
            // other marks are, not shaded as an away element's is.
            Decorator::Public { symbol, tab } => Element::new("g")
                .with("class", "af-public")
                .child(rect("af-mark", *tab))
                .child(rect("af-mark", *symbol)),
            // Table 1:4-1's miniature contract module symbol (R29), outlined
            // as the other marks are.
            Decorator::Contract { symbol, tabs } => Element::new("g")
                .with("class", "af-contract")
                .child(rect("af-mark", tabs[0]))
                .child(rect("af-mark", tabs[1]))
                .child(rect("af-mark", *symbol)),
            // GSN's off-diagram decorator (§1:2.2.20, DX9): the shaded
            // triangle and the other diagram's name.
            Decorator::OffDiagram {
                triangle, label, ..
            } => Element::new("g")
                .with("class", "af-off")
                .child(
                    Element::new("polygon")
                        .with("class", "af-off-diagram")
                        .with("points", points(triangle)),
                )
                .child(text_line(label, "af-meta")),
            // An interface connector (Table 1:4-3, CA11): the small square
            // on the symbol's edge, and the interface identifier.
            Decorator::Connector { square, label, .. } => Element::new("g")
                .with("class", "af-connector")
                .child(rect("af-mark", *square))
                .child(text_line(label, "af-meta")),
        };
        g = g.child(drawn);
    }
    if let Some(away) = &node.away {
        // The compartment's line, the shaded module symbol and the module
        // identifier, underlined as a link is drawn.
        let r = node.shape.rect;
        g = g.child(
            Element::new("line")
                .with("class", "af-divider")
                .with("x1", num(r.x))
                .with("y1", num(away.divider))
                .with("x2", num(r.right()))
                .with("y2", num(away.divider)),
        );
        g = g
            .child(rect("af-module", away.tab))
            .child(rect("af-module", away.symbol));
        for line in &away.label {
            g = g.child(text_line(line, "af-meta")).child(underline(
                "af-underline",
                line.x,
                line.baseline,
                line.width,
            ));
        }
    }
    // The terms the statement uses (L5): each inset 1 unit at both ends, so
    // two side by side read as two.
    for mark in &node.terms {
        let inset = (mark.width / 4.0).min(1.0);
        g = g.child(underline(
            "af-underline af-term",
            mark.x + inset,
            mark.baseline,
            mark.width - 2.0 * inset,
        ));
    }
    for line in &node.text {
        let metadata = matches!(line.role, TextRole::Identifier | TextRole::Package);
        g = g.child(text_line(
            line,
            if metadata { "af-meta" } else { "af-text" },
        ));
        // The other package's name, which opens it in the application.
        if line.role == TextRole::Package {
            g = g.child(underline("af-underline", line.x, line.baseline, line.width));
        }
    }
    for cross in &crosses {
        g = g.child(draw_cross(cross));
    }
    g
}

/// GSN's defeated decorator (Tables 1:6-1 and 1:6-2): its two strokes.
fn draw_cross(cross: &Cross) -> Element {
    let [[a, b], [c, d]] = cross.strokes;
    Element::new("path").with("class", "af-cross").with(
        "d",
        format!(
            "M{},{}L{},{}M{},{}L{},{}",
            num(a.x),
            num(a.y),
            num(b.x),
            num(b.y),
            num(c.x),
            num(c.y),
            num(d.x),
            num(d.y)
        ),
    )
}

#[cfg(test)]
mod tests {
    use super::{Element, node_id, num, reserved_ids, unique_id};

    #[test]
    fn a_node_is_never_given_the_title_s_or_the_description_s_id() {
        let mut ids = reserved_ids();
        assert_eq!(unique_id("title", &mut ids), "af-title-2");
        assert_eq!(unique_id("desc", &mut ids), "af-desc-2");
        assert_eq!(unique_id("G1", &mut ids), "af-G1");
        assert_eq!(unique_id("G1", &mut ids), "af-G1-2");
    }

    #[test]
    fn numbers_are_written_to_a_hundredth_without_trailing_zeros() {
        assert_eq!(num(12.0), "12");
        assert_eq!(num(12.5), "12.5");
        assert_eq!(num(12.345_67), "12.35");
        assert_eq!(num(-0.001), "0");
        assert_eq!(num(-3.1), "-3.1");
    }

    #[test]
    fn text_and_attributes_are_escaped_and_characters_xml_forbids_left_out() {
        let mut out = String::new();
        Element::new("text")
            .with("class", "a\"b<c>&")
            .text("<script>&\u{1}\tx")
            .write(&mut out);
        assert_eq!(
            out,
            "<text class=\"a&quot;b&lt;c&gt;&amp;\">&lt;script&gt;&amp;&#9;x</text>"
        );
    }

    #[test]
    fn a_node_id_is_an_xml_name() {
        assert_eq!(node_id("_G1.a-b"), "af-_G1.a-b");
        assert_eq!(node_id("a b:c"), "af-a_20_b_3a_c");
    }
}
