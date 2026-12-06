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

use af_gsn::view::{NodeKind, View};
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
    /// What each face draws, in the order of [`FaceName::ALL`].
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
    pub description: &'a str,
    /// The argument package it is the diagram of; `None` for the whole
    /// case.
    pub module: Option<Module>,
    /// Whether it is the architecture view of its module or of the whole
    /// case (contracts plan CA9), not an argument view.
    pub architecture: bool,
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
    /// Each node's description: its statement, as T3 reads it in the
    /// export's language and Element Properties names it.
    pub descriptions: bool,
    /// The glossary's terms the diagrams use, and where (L5).
    pub glossary: Option<Glossary>,
    /// Each node's SACM class and assertion declaration, by its SACM id.
    pub sacm: Option<std::collections::HashMap<String, Sacm>>,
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
    /// The text matched in statements.
    pub value: String,
    pub definition: Option<String>,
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

/// The drawing, nodes and outline of `shown` drawn as `drawing` (DX11 b),
/// with what `reading` chooses; `glossary` gives each term's index in the
/// data's glossary, and `views` the argument packages the page shows, which
/// an away element's compartment, a module reference and another package's
/// name open (X4), each `true` for its architecture view (CA9), which a
/// symbol of a module of modules opens.
fn view_data(
    shown: &Shown<'_>,
    drawing: &Element,
    reading: &Reading,
    glossary: &std::collections::HashMap<&str, usize>,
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
        index.insert(node.id.as_str(), nodes.len());
        let b = drawn.bounds;
        let mut entry = Map::new();
        entry.insert("id".into(), json!(node.id));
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
        }
        let statement = node.statement.as_deref().filter(|_| reading.descriptions);
        if let Some(statement) = statement {
            entry.insert("statement".into(), json!(statement));
        }
        // The Argument Navigator's row, whatever is chosen: Descriptions is the details' (X4).
        if let Some(label) = row_label(
            &node.identifier,
            node.name.as_deref(),
            node.statement.as_deref(),
        ) {
            entry.insert("label".into(), json!(label));
        }
        entry.insert("undeveloped".into(), json!(node.undeveloped));
        entry.insert("uninstantiated".into(), json!(node.uninstantiated));
        entry.insert("public".into(), json!(node.public));
        entry.insert(
            "supportedByContract".into(),
            json!(node.supported_by_contract),
        );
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
        nodes.push(Value::Object(entry));
    }
    let outline: Vec<Value> = af_layout::outline(view)
        .into_iter()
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
///   of its own: its module, title, drawing, nodes and outline.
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
    out.extend(view_data(main, drawing(0), reading, &index, &views));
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
                }
                entry.insert("value".into(), json!(term.value));
                if let Some(definition) = &term.definition {
                    entry.insert("definition".into(), json!(definition));
                }
                Value::Object(entry)
            })
            .collect();
        out.insert("glossary".into(), Value::Array(terms));
    }
    if !modules.is_empty() {
        let views: Vec<Value> = modules
            .iter()
            .enumerate()
            .map(|(at, shown)| {
                let mut entry = view_data(shown, drawing(at + 1), reading, &index, &views);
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
            "--af-ground:{};--af-fill:{};--af-line:{};--af-text:{};--af-secondary:{};--af-module:{}",
            c.ground, c.fill, c.line, c.text, c.secondary, c.module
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
         @media (forced-colors:active){{{root},{any}{{--af-ground:Canvas;--af-fill:Canvas;--af-line:CanvasText;--af-text:CanvasText;--af-secondary:CanvasText;--af-module:Canvas}}}}"
    )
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
    let faces = crate::faces_of(
        engine,
        &shown.iter().map(|each| each.diagram).collect::<Vec<_>>(),
    )?;
    let drawings = drawings(&shown, language);
    let data = data(main, modules, &drawings, language, reading);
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

/// Each of `shown` drawn by [`svg::drawing`] with its title and
/// description in `language`, each node titled as [`crate::node_title`]
/// says.
pub(crate) fn drawings(shown: &[&Shown<'_>], language: &str) -> Vec<Element> {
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

/// What the Argument Navigator says beside a node's identifier, as the app's
/// does: its name, else its statement as the view draws it (T3); none where
/// that is blank or only the identifier again. A name that is the
/// identifier again, or blank, says nothing more, so the statement is said.
pub fn row_label<'a>(
    identifier: &str,
    name: Option<&'a str>,
    statement: Option<&'a str>,
) -> Option<&'a str> {
    let named = name.filter(|name| !name.trim().is_empty() && name.trim() != identifier.trim());
    let text = named.or(statement.filter(|statement| !statement.is_empty()))?;
    (!text.trim().is_empty() && text.trim() != identifier.trim()).then_some(text)
}
