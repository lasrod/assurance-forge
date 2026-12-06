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
use af_layout::{Diagram, Engine};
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
    }
}

/// The data of a diagram (DX22): `{"format": "af-diagram", "version": 1,
/// …}`, its shape in `docs/reference/af-diagram-1.schema.json`.
///
/// - `drawing`: the SVG tree, each element `{"name", "attributes",
///   "children"}`, a child an element or a string of text;
/// - `nodes`: each node drawn, in the drawing's order, with the `id` of
///   its `<g>` (`element`), its kind as a code, its identifier and texts,
///   its marks, the module an away element names, and its bounds;
/// - `outline`: the argument as the Argument Navigator nests it, depth
///   first, each row a node's index in `nodes`, its level (1 for a root)
///   and whether it is a reference to a node listed under another parent
///   (SP8).
pub fn data(
    view: &View,
    diagram: &Diagram,
    drawing: &Element,
    title: &str,
    language: &str,
) -> Value {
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
        if let Some(name) = &node.name {
            entry.insert("name".into(), json!(name));
        }
        if let Some(statement) = &node.statement {
            entry.insert("statement".into(), json!(statement));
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
        nodes.push(Value::Object(entry));
    }
    let outline: Vec<Value> = af_layout::outline(view)
        .into_iter()
        .filter_map(|row| {
            let at = *index.get(view.nodes[row.node].id.as_str())?;
            Some(json!({ "node": at, "level": row.level, "reference": row.reference }))
        })
        .collect();
    json!({
        "format": FORMAT,
        "version": VERSION,
        "generator": format!("Assurance Forge {}", env!("CARGO_PKG_VERSION")),
        "language": language,
        "title": title,
        "drawing": tree(drawing),
        "nodes": nodes,
        "outline": outline,
    })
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
    let properties = |theme: Theme| {
        let c = theme.colours();
        format!(
            "--af-ground:{};--af-fill:{};--af-line:{};--af-text:{};--af-secondary:{};--af-module:{}",
            c.ground, c.fill, c.line, c.text, c.secondary, c.module
        )
    };
    let light = properties(Theme::Light);
    let dark = properties(Theme::Dark);
    format!(
        ":root{{color-scheme:light dark;{light}}}\
         @media (prefers-color-scheme:dark){{:root{{{dark}}}}}\
         :root[data-theme=light]{{color-scheme:light;{light}}}\
         :root[data-theme=dark]{{color-scheme:dark;{dark}}}\
         @media (forced-colors:active){{:root,:root[data-theme]{{--af-ground:Canvas;--af-fill:Canvas;--af-line:CanvasText;--af-text:CanvasText;--af-secondary:CanvasText;--af-module:Canvas}}}}"
    )
}

/// Whether `text` holds `needle`, ignoring ASCII case.
fn holds(text: &str, needle: &str) -> bool {
    text.to_ascii_lowercase().contains(needle)
}

/// The interactive page of `diagram`, its faces not yet embedded: the data
/// of [`data`] with the drawing of [`svg::drawing`] titled by `words`, the
/// viewer handed in, and `notice` (a template as [`crate::NOTICE`]) with
/// the faces' licence.
///
/// # Errors
///
/// [`Refusal::Shaping`] as [`crate::picture`]; [`Refusal::Viewer`] when the
/// viewer's script could end its element or open a comment in it, or its
/// style could end its own.
pub fn page(
    engine: &Engine,
    view: &View,
    diagram: &Diagram,
    words: &Words<'_>,
    notice: &str,
    viewer: &Viewer,
) -> Result<Page, Refusal> {
    if holds(&viewer.script, "</script")
        || viewer.script.contains("<!--")
        || holds(&viewer.style, "</style")
    {
        return Err(Refusal::Viewer);
    }
    let faces = crate::faces(engine, diagram)?;
    let titles = |drawn: &af_layout::DiagramNode| {
        view.nodes
            .iter()
            .find(|node| node.id == drawn.id)
            .and_then(crate::node_title)
    };
    let drawing = svg::drawing(diagram, words, titles);
    let data = data(view, diagram, &drawing, words.title, words.language);
    let mut style = colours();
    style.push_str(&svg::style(Theme::Light, FAMILIES));
    style.push_str(&viewer.style);
    Ok(Page {
        title: words.title.to_owned(),
        language: words.language.to_owned(),
        licence: crate::licence(notice),
        data: data_block(&data.to_string()),
        script: viewer.script.clone(),
        style,
        faces,
    })
}

/// The SHA-256 of `text` in Base64, as a CSP source names it.
pub fn sha256(text: &str) -> String {
    crate::base64(&Sha256::digest(text.as_bytes()))
}

/// `text` escaped for HTML text and attribute values.
fn escape(text: &str) -> String {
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
