//! The interactive page (X3 of `docs/roadmap/diagram-export.md`, and its "how
//! it is tested"): the data in its format and schema (DX22), the data block
//! escaped so no text of a case can end it or open a comment in it, the
//! page's policy naming the SHA-256 of its one script and its one style and
//! allowing nothing else but `data:` fonts and images (DX14), and a viewer
//! the page cannot hold refused. And what readers can see (X4): each
//! option in the data only when chosen, and in the schema; the glossary's
//! terms where the statements use them; every module a view, its
//! compartments opening the views the data holds; and the faces carrying
//! every view's characters. And evidence locations, problems and findings
//! (X7): in the schema, on the nodes they name, and escaped as any text.

use af_export::page::{self, Reading, Shown, Viewer};
use af_gsn::view::EdgeKind;
use af_layout::{Diagram, Engine, Fonts, Style};
use sacm::xmi::{self, Mode, ReadOptions};
use serde_json::Value;
use sha2::{Digest as _, Sha256};

const FIXTURES: [(&str, &str); 13] = [
    ("sacm_example_core_argument.sacm.xmi", "en"),
    ("assurance-forge-example.sacm.xmi", "en"),
    ("gallery-shared-support.sacm.xmi", "en"),
    ("gallery-attachments.sacm.xmi", "en"),
    ("gallery-japanese.sacm.xmi", "ja"),
    ("challenges.sacm.xmi", "en"),
    ("pattern.sacm.xmi", "en"),
    ("modular.sacm.xmi", "en"),
    ("modular-references.sacm.xmi", "en"),
    ("modular-contract.sacm.xmi", "ja"),
    ("terms.sacm.xmi", "en"),
    ("defeat.sacm.xmi", "en"),
    ("shared-leaves.sacm.xmi", "ja"),
];

fn testdata(path: &str) -> Vec<u8> {
    let path = format!("{}/../../testdata/{path}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"))
}

fn engine() -> Engine {
    let [a, b, c, d, e] = [
        "IBMPlexSans-Regular.ttf",
        "IBMPlexSans-SemiBold.ttf",
        "AFTestSansJP-Regular.ttf",
        "AFTestSansJP-SemiBold.ttf",
        "IBMPlexMono-Regular.ttf",
    ]
    .map(|name| testdata(&format!("fonts/{name}")));
    match Fonts::new(a, b, c, d, e) {
        Ok(fonts) => Engine::new(fonts, Style::default()),
        Err(error) => panic!("setup: {error:?}"),
    }
}

fn read(xmi_bytes: &[u8], language: &str) -> (Engine, af_gsn::view::View, Diagram) {
    let document = xmi::read(xmi_bytes, &ReadOptions::default().with_mode(Mode::Strict))
        .unwrap_or_else(|error| panic!("setup: {}", error.code().as_str()));
    let view = af_gsn::view::view(document.document(), language);
    let mut engine = engine();
    let diagram = engine.layout(&view);
    (engine, view, diagram)
}

/// The glossary of `document` as the core reads it for a page (X4), and
/// where the statements of `views` use its terms.
fn glossary_of(
    document: &sacm::model::Document,
    views: &[&af_gsn::view::View],
    language: &str,
) -> page::Glossary {
    let found = af_terms::glossary(document, language);
    let matcher = af_terms::Matcher::new(&found);
    let mut uses = std::collections::HashMap::new();
    for node in views.iter().flat_map(|view| &view.nodes) {
        if let Some(statement) = &node.statement {
            let found: Vec<(std::ops::Range<usize>, String)> = matcher
                .find(statement)
                .into_iter()
                .map(|each| (each.start..each.end, each.term.to_string()))
                .collect();
            if !found.is_empty() {
                uses.insert(node.id.clone(), found);
            }
        }
    }
    page::Glossary {
        terms: found
            .packages
            .into_iter()
            .flat_map(|package| package.terms)
            .map(|term| page::Term {
                id: term.id,
                kind: match term.kind {
                    af_terms::TermKind::Term => "term",
                    af_terms::TermKind::Expression => "expression",
                },
                name: term.name,
                name_language: None,
                value: term.value,
                definition: term.definition,
                definition_language: None,
            })
            .collect(),
        uses,
    }
}

/// A case laid out for a page with everything a reader can see (X4): the
/// whole case, then every argument package as a view, the terms marked as
/// the core marks them, and the reading with every option on.
struct Everything {
    engine: Engine,
    views: Vec<(Option<page::Module>, af_gsn::view::View, Diagram)>,
    reading: Reading,
}

fn everything(xmi_bytes: &[u8], language: &str) -> Everything {
    let read = xmi::read(xmi_bytes, &ReadOptions::default().with_mode(Mode::Strict))
        .unwrap_or_else(|error| panic!("setup: {}", error.code().as_str()));
    let document = read.document();
    let whole = af_gsn::view::view(document, language);
    let mut views = vec![(None, whole.clone())];
    for package in document
        .elements()
        .filter(|element| element.kind() == sacm::model::ElementKind::ArgumentPackage)
    {
        let id = package.id().as_str();
        if let Some(view) = af_gsn::view::of_package(document, &whole, id) {
            let module = page::Module {
                id: id.to_owned(),
                identifier: af_gsn::view::module_identifier(document, id).unwrap_or_default(),
                name: package
                    .name()
                    .and_then(|name| name.content())
                    .filter(|name| !name.is_empty())
                    .map(str::to_owned),
            };
            views.push((Some(module), view));
        }
    }
    let glossary = glossary_of(
        document,
        &views.iter().map(|(_, view)| view).collect::<Vec<_>>(),
        language,
    );
    let mut engine = engine();
    let views: Vec<(Option<page::Module>, af_gsn::view::View, Diagram)> = views
        .into_iter()
        .map(|(module, view)| {
            let mut diagram = engine.layout(&view);
            for node in &mut diagram.nodes {
                let statement = view
                    .nodes
                    .iter()
                    .find(|each| each.id == node.id)
                    .and_then(|each| each.statement.clone());
                if let (Some(statement), Some(uses)) = (statement, glossary.uses.get(&node.id)) {
                    node.terms = engine.term_marks(node, &statement, uses);
                }
            }
            (module, view, diagram)
        })
        .collect();
    let sacm = views
        .iter()
        .flat_map(|(_, view, _)| &view.nodes)
        .filter_map(|node| {
            let element = document.get(node.id.as_str())?;
            Some((
                node.id.clone(),
                page::Sacm {
                    class: element.kind().name().to_owned(),
                    declaration: element
                        .assertion_declaration()
                        .map(|declaration| declaration.as_str().to_owned()),
                },
            ))
        })
        .collect();
    Everything {
        engine,
        views,
        reading: Reading {
            descriptions: true,
            glossary: Some(glossary),
            sacm: Some(sacm),
            ..Reading::default()
        },
    }
}

impl Everything {
    /// The page of the whole case, with every module as a view when
    /// `modules`, as `reading` chooses.
    fn page(&self, language: &str, reading: &Reading, modules: bool) -> page::Page {
        let shown: Vec<Shown<'_>> = self
            .views
            .iter()
            .map(|(module, view, diagram)| Shown {
                view,
                diagram,
                title: "A view",
                title_parts: &[],
                description: "Goals: 3.",
                module: module.clone(),
                architecture: false,
            })
            .collect();
        let modules = if modules { &shown[1..] } else { &[] };
        page::page(
            &self.engine,
            &shown[0],
            modules,
            language,
            af_export::NOTICE,
            &viewer(),
            reading,
        )
        .unwrap_or_else(|refusal| panic!("refused: {refusal:?}"))
    }
}

/// A stand-in for the viewer the interface builds.
fn viewer() -> Viewer {
    Viewer {
        script: "document.title=document.title;".to_owned(),
        style: ".afv-stage{cursor:grab}".to_owned(),
    }
}

fn page_of(
    engine: &Engine,
    view: &af_gsn::view::View,
    diagram: &Diagram,
    language: &str,
) -> page::Page {
    let shown = Shown {
        view,
        diagram,
        title: "Case <one> & \"two\"",
        title_parts: &[],
        description: "Goals: 3.",
        module: None,
        architecture: false,
    };
    // As X3 made it: the descriptions in the details, nothing else.
    let reading = Reading {
        descriptions: true,
        ..Reading::default()
    };
    page::page(
        engine,
        &shown,
        &[],
        language,
        af_export::NOTICE,
        &viewer(),
        &reading,
    )
    .unwrap_or_else(|refusal| panic!("refused: {refusal:?}"))
}

/// The page's bytes, its faces embedded with the test faces, as text.
fn written(engine: &Engine, page: &page::Page) -> String {
    let export = af_export::Export::Html {
        name: "case.html".to_owned(),
        page: Box::new(page.clone()),
    };
    let bytes = af_export::pack(&export, |face| engine.fonts().bytes(face))
        .unwrap_or_else(|refusal| panic!("not packed: {refusal:?}"));
    String::from_utf8(bytes).unwrap_or_else(|_| panic!("not UTF-8"))
}

/// The text of each element `open` starts, up to the first `</tag` after it
/// in any case, as an HTML parser ends a script or style element: whatever
/// the text inside means.
fn raw_texts<'a>(html: &'a str, open: &str, tag: &str) -> Vec<&'a str> {
    let lower = html.to_ascii_lowercase();
    let close = format!("</{tag}");
    let mut found = Vec::new();
    let mut from = 0;
    while let Some(at) = html[from..].find(open) {
        let start = from + at + open.len();
        let end = start
            + lower[start..]
                .find(&close)
                .unwrap_or_else(|| panic!("{tag} never ends"));
        found.push(&html[start..end]);
        from = end;
    }
    found
}

/// The data block's text, as the HTML parser ends it.
fn data_block(html: &str) -> &str {
    let blocks = raw_texts(
        html,
        "<script type=\"application/json\" id=\"af-data\">",
        "script",
    );
    assert_eq!(blocks.len(), 1, "one data block");
    blocks[0]
}

/// Checks `value` against `schema` (JSON Schema 2020-12, the keywords
/// `docs/reference/af-diagram-1.schema.json` uses), and that every object
/// the schema describes holds no member it does not describe: the schema
/// documents all of the data.
fn validate(value: &Value, schema: &Value, root: &Value, at: &str) {
    if let Some(reference) = schema.get("$ref").and_then(Value::as_str) {
        let name = reference.trim_start_matches("#/$defs/");
        return validate(value, &root["$defs"][name], root, at);
    }
    if let Some(constant) = schema.get("const") {
        assert_eq!(value, constant, "{at}: const");
    }
    if let Some(choices) = schema.get("enum").and_then(Value::as_array) {
        assert!(choices.contains(value), "{at}: {value} not in the enum");
    }
    if let Some(any) = schema.get("anyOf").and_then(Value::as_array) {
        let fits = any
            .iter()
            .any(|each| std::panic::catch_unwind(|| validate(value, each, root, at)).is_ok());
        assert!(fits, "{at}: no anyOf fits");
    }
    match schema.get("type").and_then(Value::as_str) {
        Some("object") => {
            let object = value
                .as_object()
                .unwrap_or_else(|| panic!("{at}: not an object"));
            for name in schema["required"].as_array().into_iter().flatten() {
                let name = name.as_str().unwrap_or_default();
                assert!(object.contains_key(name), "{at}: {name} missing");
            }
            let properties = schema.get("properties").and_then(Value::as_object);
            for (name, member) in object {
                match (
                    properties.and_then(|each| each.get(name)),
                    schema.get("additionalProperties"),
                ) {
                    (Some(each), _) => validate(member, each, root, &format!("{at}.{name}")),
                    (None, Some(each)) => validate(member, each, root, &format!("{at}.{name}")),
                    (None, None) => panic!("{at}: {name} is not in the schema"),
                }
            }
        }
        Some("array") => {
            let items = value
                .as_array()
                .unwrap_or_else(|| panic!("{at}: not an array"));
            if let Some(min) = schema.get("minItems").and_then(Value::as_u64) {
                assert!(items.len() as u64 >= min, "{at}: too few");
            }
            if let Some(max) = schema.get("maxItems").and_then(Value::as_u64) {
                assert!(items.len() as u64 <= max, "{at}: too many");
            }
            if let Some(each) = schema.get("items") {
                for (n, item) in items.iter().enumerate() {
                    validate(item, each, root, &format!("{at}[{n}]"));
                }
            }
        }
        Some("string") => assert!(value.is_string(), "{at}: not a string"),
        Some("boolean") => assert!(value.is_boolean(), "{at}: not a boolean"),
        Some("number") => assert!(value.is_number(), "{at}: not a number"),
        Some("integer") => {
            assert!(value.is_u64() || value.is_i64(), "{at}: not an integer");
            if let Some(min) = schema.get("minimum").and_then(Value::as_i64) {
                assert!(
                    value.as_i64().unwrap_or(i64::MIN) >= min,
                    "{at}: below the minimum"
                );
            }
        }
        _ => {}
    }
}

fn schema() -> Value {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/reference/af-diagram-1.schema.json"
    );
    let text = std::fs::read_to_string(path).unwrap_or_else(|error| panic!("{path}: {error}"));
    serde_json::from_str(&text).unwrap_or_else(|error| panic!("{path}: {error}"))
}

/// Every element's `id` in the drawing.
fn ids(element: &Value, out: &mut Vec<String>) {
    if let Some(id) = element["attributes"]["id"].as_str() {
        out.push(id.to_owned());
    }
    for child in element["children"].as_array().into_iter().flatten() {
        if child.is_object() {
            ids(child, out);
        }
    }
}

#[test]
fn every_fixtures_data_is_of_its_format_and_schema_with_every_node_drawn_and_outlined() {
    let schema = schema();
    let mut kinds = std::collections::BTreeSet::new();
    let mut contract = 0;
    let mut defeated = 0;
    for (file, language) in FIXTURES {
        let (engine, view, diagram) = read(&testdata(&format!("sacm/{file}")), language);
        let page = page_of(&engine, &view, &diagram, language);
        let html = written(&engine, &page);
        let data: Value = serde_json::from_str(data_block(&html))
            .unwrap_or_else(|error| panic!("{file}: the data block reads as JSON: {error}"));
        validate(&data, &schema, &schema, file);
        assert_eq!(data["format"], "af-diagram");
        assert_eq!(data["version"], 1);
        assert_eq!(data["language"], language);
        let nodes = data["nodes"]
            .as_array()
            .unwrap_or_else(|| panic!("{file}: nodes"));
        assert_eq!(nodes.len(), diagram.nodes.len(), "{file}: every node drawn");
        kinds.extend(
            nodes
                .iter()
                .filter_map(|node| node["kind"].as_str().map(str::to_owned)),
        );
        // Each node's element is in the drawing, once.
        let mut drawn = Vec::new();
        ids(&data["drawing"], &mut drawn);
        for node in nodes {
            let element = node["element"].as_str().unwrap_or_default();
            assert_eq!(
                drawn.iter().filter(|id| *id == element).count(),
                1,
                "{file}: {element}"
            );
            let id = node["id"].as_str().unwrap_or_default();
            let viewed = view
                .nodes
                .iter()
                .find(|each| each.id == id)
                .unwrap_or_else(|| panic!("{file}: {id}"));
            assert_eq!(node["identifier"], viewed.identifier.as_str());
            assert_eq!(node["name"].as_str(), viewed.name.as_deref());
            assert_eq!(node["statement"].as_str(), viewed.statement.as_deref());
            assert_eq!(node["kind"], page::kind_code(viewed.kind));
            // The marks, the to-be-supported-by-contract one (M9) never with undeveloped.
            assert_eq!(node["undeveloped"], viewed.undeveloped);
            assert_eq!(node["supportedByContract"], viewed.supported_by_contract);
            contract += usize::from(viewed.supported_by_contract);
            // GSN's cross (DF10), written only when drawn.
            assert_eq!(
                node["defeated"].as_bool().unwrap_or(false),
                viewed.defeated,
                "{file}: {id}"
            );
            assert_ne!(node["defeated"], false, "{file}: {id}");
            defeated += usize::from(viewed.defeated);
        }
        // The outline lists every node, its rows nested a level at a time.
        let rows = data["outline"]
            .as_array()
            .unwrap_or_else(|| panic!("{file}: outline"));
        let mut listed = std::collections::BTreeSet::new();
        let mut level = 0;
        for row in rows {
            let node = row["node"].as_u64().unwrap_or(u64::MAX) as usize;
            assert!(node < nodes.len(), "{file}: a row's node");
            let next = row["level"].as_u64().unwrap_or(0);
            assert!(next >= 1 && next <= level + 1, "{file}: a row's level");
            level = next;
            if !row["reference"].as_bool().unwrap_or(true) {
                assert!(
                    listed.insert(node),
                    "{file}: a node listed twice not as a reference"
                );
            }
        }
        // A shared leaf's copies (#996) are one node: the outline names
        // the first.
        let elements: std::collections::BTreeSet<&str> = nodes
            .iter()
            .filter_map(|node| node["id"].as_str())
            .collect();
        assert_eq!(
            listed.len(),
            elements.len(),
            "{file}: every node in the outline"
        );
        for &node in &listed {
            let id = nodes[node]["id"].as_str();
            assert_eq!(
                nodes.iter().position(|each| each["id"].as_str() == id),
                Some(node),
                "{file}: the outline names a shared leaf's first copy"
            );
        }
        // Each copy says the node it is drawn under, which a page's `show`
        // reads; a node drawn once says none.
        for node in nodes {
            let id = node["id"].as_str();
            let copies: Vec<&Value> = nodes
                .iter()
                .filter(|each| each["id"].as_str() == id)
                .collect();
            let under: std::collections::BTreeSet<&str> = copies
                .iter()
                .filter_map(|each| each["copyUnder"].as_str())
                .collect();
            if copies.len() == 1 {
                assert!(node.get("copyUnder").is_none(), "{file}: {id:?} drawn once");
            } else {
                assert_eq!(under.len(), copies.len(), "{file}: {id:?}'s copies");
            }
        }
        // The drawing is the SVG export's (DX11): the same tree.
        assert_eq!(data["drawing"]["name"], "svg");
        assert_eq!(data["drawing"]["attributes"]["class"], "af-diagram");
    }
    // The fixtures between them hold every kind the schema names but the
    // neutral one, module and contract references (M8) among them.
    for kind in [
        "goal",
        "strategy",
        "solution",
        "context",
        "assumption",
        "justification",
        "moduleReference",
        "contractReference",
    ] {
        assert!(kinds.contains(kind), "a fixture holds a {kind}: {kinds:?}");
    }
    // And goals to be supported by contract (M9).
    assert!(
        contract >= 2,
        "the fixtures hold goals to be supported by contract"
    );
    // And defeated nodes, an away goal of one among them (DF7, DF10).
    assert!(
        defeated >= 6,
        "the fixtures hold defeated nodes: {defeated}"
    );
}

#[test]
fn a_cases_text_cannot_end_the_data_block_or_open_a_comment_in_it() {
    // In the case's XML: the statement as a reader typed it.
    let statement = "Ends </script> and </SCRIPT > early, <!-- opens -->, & \"quotes\", \u{2028}line\u{2029}para <b>bold</b>";
    let attribute = statement
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;");
    let xmi = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case" />
  <argumentPackage xmi:id="pkg">
    <name content="Argument" />
    <argumentElement xmi:type="sacm:Claim" xmi:id="G1">
      <name content="G1" />
      <description xmi:id="d_G1"><content><value lang="en" content="{attribute}" /></content></description>
    </argumentElement>
  </argumentPackage>
</sacm:AssuranceCasePackage>
"#
    );
    let (engine, view, diagram) = read(xmi.as_bytes(), "en");
    assert_eq!(
        view.nodes[0].statement.as_deref(),
        Some(statement),
        "setup: the statement reads"
    );
    let page = page_of(&engine, &view, &diagram, "en");
    let html = written(&engine, &page);
    // The parser ends the block at its own end tag, and nothing of the case
    // is left over for it to read as markup.
    let block = data_block(&html);
    for raw in ['<', '>', '&', '\u{2028}', '\u{2029}'] {
        assert!(!block.contains(raw), "the block holds a raw {raw:?}");
    }
    assert_eq!(
        html.to_ascii_lowercase().matches("</script").count(),
        2,
        "only the data block and the viewer end a script"
    );
    assert_eq!(
        html.matches("<!--").count(),
        1,
        "only the licence opens a comment"
    );
    // And it reads back as the case's text, exactly.
    let data: Value = serde_json::from_str(block).unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(data["nodes"][0]["statement"], statement);
    let mut texts = String::new();
    collect_text(&data["drawing"], &mut texts);
    assert!(
        texts.contains("</script>"),
        "the drawing's text keeps it as written"
    );
}

fn collect_text(element: &Value, out: &mut String) {
    for child in element["children"].as_array().into_iter().flatten() {
        match child {
            Value::String(text) => out.push_str(text),
            child => collect_text(child, out),
        }
    }
}

#[test]
fn data_block_escapes_exactly_what_dx14_names_and_reads_back_the_same() {
    let json = serde_json::json!({ "t": "</script><!--&\u{2028}\u{2029}é\"" }).to_string();
    let block = page::data_block(&json);
    assert_eq!(
        block,
        "{\"t\":\"\\u003c/script\\u003e\\u003c!--\\u0026\\u2028\\u2029é\\\"\"}",
    );
    let back: Value = serde_json::from_str(&block).unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(back.to_string(), json);
}

/// The sources a policy's directive names: `script-src 'sha256-…'` gives `['sha256-…']`.
fn directive(html: &str, name: &str) -> Vec<String> {
    let policy = html
        .split("http-equiv=\"Content-Security-Policy\" content=\"")
        .nth(1)
        .and_then(|rest| rest.split('"').next())
        .unwrap_or_else(|| panic!("no policy"));
    policy
        .split(';')
        .map(str::trim)
        .find_map(|each| each.strip_prefix(&format!("{name} ")))
        .map(|sources| {
            sources
                .split_whitespace()
                .map(|each| each.trim_matches('\'').to_owned())
                .collect()
        })
        .unwrap_or_default()
}

fn hash(text: &str) -> String {
    format!(
        "sha256-{}",
        af_export::base64(&Sha256::digest(text.as_bytes()))
    )
}

#[test]
fn the_policy_names_the_hash_of_the_one_script_and_the_one_style_and_nothing_else() {
    let (engine, view, diagram) = read(&testdata("sacm/sacm_example_core_argument.sacm.xmi"), "en");
    let page = page_of(&engine, &view, &diagram, "en");
    let html = written(&engine, &page);
    let scripts = raw_texts(&html, "<script>", "script");
    let styles = raw_texts(&html, "<style>", "style");
    assert_eq!(
        (scripts.len(), styles.len()),
        (1, 1),
        "one script and one style"
    );
    assert_eq!(scripts[0], viewer().script, "the viewer as handed in");
    assert_eq!(directive(&html, "script-src"), [hash(scripts[0])]);
    assert_eq!(directive(&html, "style-src"), [hash(styles[0])]);
    assert_eq!(directive(&html, "default-src"), ["none"]);
    assert_eq!(directive(&html, "font-src"), ["data:"]);
    assert_eq!(directive(&html, "img-src"), ["data:"]);
    // The policy comes before anything it governs.
    let policy = html.find("Content-Security-Policy").unwrap_or(usize::MAX);
    assert!(policy < html.find("<style>").unwrap_or(0));
    // The faces are in the style, as data: the page asks for nothing.
    let faces = styles[0].matches("@font-face").count();
    assert!(faces > 0, "faces embedded");
    assert_eq!(styles[0].matches("url(").count(), faces);
    assert_eq!(
        styles[0].matches("url(data:font/woff2;base64,").count(),
        faces
    );
    // Outside the data (whose drawing names SVG's namespace) and the
    // licence (which names its own address), nothing names another place.
    let licence_end = html.find("-->").unwrap_or(0);
    let outside = html[licence_end..].replace(data_block(&html), "");
    for reference in [" src=", " href=", "@import", "http://", "https://"] {
        assert!(!outside.contains(reference), "the page names {reference}");
    }
    // Light and dark, as custom properties the drawing's classes read (DX20).
    assert!(styles[0].contains("--af-ground:#e4e9ef"));
    assert!(styles[0].contains("--af-ground:#0a0d12"));
    assert!(styles[0].contains(".af-ground{fill:var(--af-ground"));
    assert!(styles[0].contains("@media (forced-colors:active)"));
    // Its words: the title escaped, the language the page's.
    assert!(html.contains("<title>Case &lt;one&gt; &amp; &quot;two&quot;</title>"));
    assert!(html.contains("<html lang=\"en\">"));
}

#[test]
fn a_hash_follows_the_text_it_names() {
    // Another script, another hash: the policy is made from what the page holds.
    let (engine, view, diagram) = read(&testdata("sacm/sacm_example_core_argument.sacm.xmi"), "en");
    let mut page = page_of(&engine, &view, &diagram, "en");
    let before = page::assemble(&page, "");
    page.script.push(';');
    let after = page::assemble(&page, "");
    assert_ne!(
        directive(&before, "script-src"),
        directive(&after, "script-src")
    );
    assert_eq!(directive(&after, "script-src"), [hash(&page.script)]);
    assert_eq!(
        directive(&before, "style-src"),
        directive(&after, "style-src")
    );
    // The faces' rules are part of the style it names.
    let faced = page::assemble(&page, "@font-face{font-family:x}");
    assert_eq!(
        directive(&faced, "style-src"),
        [hash(&format!("@font-face{{font-family:x}}{}", page.style))]
    );
}

#[test]
fn a_viewer_that_could_end_its_element_or_open_a_comment_is_refused() {
    let (engine, view, diagram) = read(&testdata("sacm/sacm_example_core_argument.sacm.xmi"), "en");
    let shown = Shown {
        view: &view,
        diagram: &diagram,
        title: "t",
        title_parts: &[],
        description: "d",
        module: None,
        architecture: false,
    };
    for (script, style) in [
        ("a='</script>'", ""),
        ("a='</SCRIPT'", ""),
        ("a='<!--'", ""),
        ("", "a{content:'</style>'}"),
        ("", "a{content:'</Style'}"),
    ] {
        let viewer = Viewer {
            script: script.to_owned(),
            style: style.to_owned(),
        };
        assert_eq!(
            page::page(&engine, &shown, &[], "en", "", &viewer, &Reading::default()).err(),
            Some(af_export::Refusal::Viewer),
            "{script}{style}"
        );
    }
    assert_eq!(af_export::Refusal::Viewer.code(), "AF-EXPORT-011");
}

#[test]
fn the_licence_of_the_faces_is_in_a_comment_nothing_ends_early() {
    let (engine, view, diagram) = read(&testdata("sacm/sacm_example_core_argument.sacm.xmi"), "en");
    let shown = Shown {
        view: &view,
        diagram: &diagram,
        title: "t",
        title_parts: &[],
        description: "d",
        module: None,
        architecture: false,
    };
    let page = page::page(
        &engine,
        &shown,
        &[],
        "en",
        "Notice --> {sans} <!-- x --!>",
        &viewer(),
        &Reading::default(),
    )
    .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    let html = page::assemble(&page, "");
    let open = html.find("<!--").unwrap_or(0);
    let close = open + html[open..].find("-->").unwrap_or(0);
    let comment = &html[open + 4..close];
    assert!(
        comment.contains("SIL OPEN FONT LICENSE"),
        "the licence is in the comment"
    );
    assert!(comment.contains("AF Export Sans"));
    assert!(!comment.contains("--!>") && !comment.contains("<!--"));
    assert!(
        html[close..].starts_with("-->\n<style>"),
        "the comment ends where it was written to"
    );
}

/// The data of `page`, packed and read back from its block.
fn data_of(engine: &Engine, page: &page::Page) -> Value {
    let html = written(engine, page);
    serde_json::from_str(data_block(&html)).unwrap_or_else(|error| panic!("{error}"))
}

/// Every view of `data`: its own, then each module's.
fn views_of(data: &Value) -> Vec<&Value> {
    std::iter::once(data)
        .chain(data["modules"].as_array().into_iter().flatten())
        .collect()
}

/// The text `element` draws: that of its `<text>` elements, not of its
/// `<title>` and `<desc>`, which no face draws.
fn drawn_text(element: &Value, drawn: bool, out: &mut String) {
    let drawn = drawn || element["name"] == "text";
    for child in element["children"].as_array().into_iter().flatten() {
        match child {
            Value::String(text) if drawn => out.push_str(text),
            Value::String(_) => {}
            child => drawn_text(child, drawn, out),
        }
    }
}

fn utf16_slice(text: &str, start: usize, end: usize) -> String {
    let units: Vec<u16> = text.encode_utf16().collect();
    String::from_utf16_lossy(&units[start..end])
}

#[test]
fn x4_every_fixtures_data_with_everything_a_reader_can_see_is_in_the_schema() {
    let schema = schema();
    let mut opened = 0;
    let mut terms_used = 0;
    for (file, language) in FIXTURES {
        let case = everything(&testdata(&format!("sacm/{file}")), language);
        let page = case.page(language, &case.reading, true);
        let data = data_of(&case.engine, &page);
        validate(&data, &schema, &schema, file);
        // Every argument package is a view, and the whole case the first.
        assert!(data.get("module").is_none(), "{file}: the whole case");
        let modules = data["modules"].as_array().map_or(0, Vec::len);
        assert_eq!(modules, case.views.len() - 1, "{file}: a view per module");
        let glossary = data["glossary"]
            .as_array()
            .unwrap_or_else(|| panic!("{file}: the glossary chosen is there"));
        let ids: std::collections::HashSet<&str> = views_of(&data)
            .iter()
            .filter_map(|view| view["module"]["id"].as_str())
            .collect();
        let mut used = std::collections::BTreeSet::new();
        for (at, view) in views_of(&data).into_iter().enumerate() {
            let (_, viewed, _) = &case.views[at];
            for node in view["nodes"].as_array().into_iter().flatten() {
                let id = node["id"].as_str().unwrap_or_default();
                let each = viewed
                    .nodes
                    .iter()
                    .find(|each| each.id == id)
                    .unwrap_or_else(|| panic!("{file}: {id}"));
                assert_eq!(node["statement"].as_str(), each.statement.as_deref());
                assert!(node["sacm"]["class"].is_string(), "{file}: {id}'s class");
                // Each use names a term of the list, and with the statement
                // is where the statement says the term's text.
                for term in node["terms"].as_array().into_iter().flatten() {
                    let index = term["term"].as_u64().unwrap_or(u64::MAX) as usize;
                    assert!(index < glossary.len(), "{file}: a term of the list");
                    used.insert(index);
                    terms_used += 1;
                    let (start, end) = (
                        term["start"].as_u64().unwrap_or_default() as usize,
                        term["end"].as_u64().unwrap_or_default() as usize,
                    );
                    assert_eq!(
                        utf16_slice(each.statement.as_deref().unwrap_or_default(), start, end),
                        glossary[index]["value"].as_str().unwrap_or("?"),
                        "{file}: {id}'s term"
                    );
                }
                // What it opens is a view of the data, the node selected there
                // one of its nodes.
                if let Some(opens) = node.get("opens") {
                    opened += 1;
                    let package = opens["package"].as_str().unwrap_or_default();
                    assert!(ids.contains(package), "{file}: {id} opens a view");
                    if let Some(select) = opens["select"].as_str() {
                        let there = views_of(&data)
                            .into_iter()
                            .find(|view| view["module"]["id"] == package)
                            .unwrap_or_else(|| panic!("{file}: the view"));
                        assert!(
                            there["nodes"]
                                .as_array()
                                .into_iter()
                                .flatten()
                                .any(|each| each["id"] == select),
                            "{file}: {id} selects {select} in {package}"
                        );
                    }
                }
            }
        }
        assert_eq!(
            used.len(),
            glossary.len(),
            "{file}: only terms used are listed"
        );
        // The faces carry what every view draws, not only the first.
        let mut drawn = String::new();
        for view in views_of(&data) {
            drawn_text(&view["drawing"], false, &mut drawn);
        }
        let glyphs: std::collections::HashSet<char> = page
            .faces
            .iter()
            .flatten()
            .flat_map(|used| used.glyphs.iter().map(|(c, _)| *c))
            .collect();
        // But for those no face has, which the test subsets lack.
        let missing: std::collections::HashSet<char> = case
            .views
            .iter()
            .flat_map(|(_, _, diagram)| {
                let used = case.engine.text_use(diagram);
                af_layout::FaceName::ALL
                    .into_iter()
                    .flat_map(|face| used.face(face).missing.clone())
                    .collect::<Vec<char>>()
            })
            .collect();
        for c in drawn
            .chars()
            .filter(|c| !c.is_whitespace() && !missing.contains(c))
        {
            assert!(glyphs.contains(&c), "{file}: {c:?} is in a face");
        }
    }
    assert!(opened > 0, "the fixtures have nodes that open a module");
    assert!(terms_used > 0, "the fixtures use terms");
}

#[test]
fn x4_each_thing_a_reader_can_see_is_in_the_data_only_when_chosen() {
    let fields = |data: &Value| {
        let mut found = std::collections::BTreeSet::new();
        for key in ["glossary", "modules", "module"] {
            if data.get(key).is_some() {
                found.insert(key);
            }
        }
        for view in views_of(data) {
            for node in view["nodes"].as_array().into_iter().flatten() {
                for key in ["statement", "terms", "sacm", "opens"] {
                    if node.get(key).is_some() {
                        found.insert(key);
                    }
                }
                for term in node["terms"].as_array().into_iter().flatten() {
                    if term.get("start").is_some() {
                        found.insert("start");
                    }
                }
            }
        }
        found.into_iter().collect::<Vec<_>>()
    };
    for file in ["terms.sacm.xmi", "modular.sacm.xmi"] {
        let case = everything(&testdata(&format!("sacm/{file}")), "en");
        let all = case.reading.clone();
        let none = Reading::default();
        let only = |change: &dyn Fn(&mut Reading)| {
            let mut reading = Reading::default();
            change(&mut reading);
            reading
        };
        let cases: [(&str, Reading, bool, &[&str]); 6] = [
            ("nothing", none.clone(), false, &[]),
            (
                "descriptions",
                only(&|reading| reading.descriptions = true),
                false,
                &["statement"],
            ),
            (
                "glossary",
                only(&|reading| reading.glossary = all.glossary.clone()),
                false,
                &["glossary", "terms"],
            ),
            (
                "SACM details",
                only(&|reading| reading.sacm = all.sacm.clone()),
                false,
                &["sacm"],
            ),
            ("modules", none.clone(), true, &["modules", "opens"]),
            (
                "everything",
                all.clone(),
                true,
                &[
                    "glossary",
                    "modules",
                    "opens",
                    "sacm",
                    "start",
                    "statement",
                    "terms",
                ],
            ),
        ];
        for (what, reading, modules, expected) in cases {
            let data = data_of(&case.engine, &case.page("en", &reading, modules));
            let mut expected: Vec<&str> = expected.to_vec();
            // A case without terms used has none to list or mark; a case of
            // one package has nothing for a compartment to open.
            if file == "modular.sacm.xmi" {
                expected.retain(|key| !["terms", "start"].contains(key));
            }
            if file == "terms.sacm.xmi" {
                expected.retain(|key| *key != "opens");
            }
            expected.sort_unstable();
            assert_eq!(fields(&data), expected, "{file}: {what}");
        }
    }
}

#[test]
fn x4_the_navigators_row_says_what_the_apps_does_with_descriptions_off() {
    // Descriptions is the details' (X4): the Navigator's row is the name, or
    // the statement where the name says nothing more, as the app's is.
    let mut by_statement = 0;
    for (file, language) in FIXTURES {
        let case = everything(&testdata(&format!("sacm/{file}")), language);
        let page = case.page(language, &Reading::default(), false);
        let data = data_of(&case.engine, &page);
        let view = &case.views[0].1;
        for node in data["nodes"].as_array().expect("nodes") {
            let id = node["id"].as_str().expect("id");
            let viewed = view
                .nodes
                .iter()
                .find(|each| each.id == id)
                .unwrap_or_else(|| panic!("{file}: {id} is a node of the view"));
            assert!(node.get("statement").is_none(), "{file}: {id}");
            let identifier = viewed.identifier.trim();
            let name = viewed
                .name
                .as_deref()
                .filter(|name| !name.trim().is_empty() && name.trim() != identifier);
            let expected = name
                .or(viewed.statement.as_deref())
                .filter(|text| !text.trim().is_empty() && text.trim() != identifier);
            assert_eq!(node["label"].as_str(), expected, "{file}: {id}");
            if name.is_none() && expected.is_some() {
                by_statement += 1;
            }
        }
    }
    assert!(
        by_statement > 0,
        "a fixture has a node whose row says its statement"
    );
}

#[test]
fn x4_a_terms_and_a_descriptions_text_cannot_end_the_data_block_or_open_a_comment() {
    let term = "</script>";
    let definition = "Ends </SCRIPT > early, <!-- opens -->, & \u{2028}line\u{2029}para";
    let name = "<img src=x onerror=alert(1)>";
    let statement = "The <!-- case --> holds </script> & more";
    let attribute = |text: &str| {
        text.replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
            .replace('"', "&quot;")
    };
    let xmi = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case" />
  <terminologyPackage xmi:id="tp">
    <name content="Terms" />
    <terminologyElement xmi:type="sacm:Term" xmi:id="t1" value="{value}">
      <name content="{name}" />
      <description xmi:id="d_t1"><content><value lang="en" content="{definition}" /></content></description>
    </terminologyElement>
  </terminologyPackage>
  <argumentPackage xmi:id="pkg">
    <name content="Argument" />
    <argumentElement xmi:type="sacm:Claim" xmi:id="G1">
      <name content="G1" />
      <description xmi:id="d_G1"><content><value lang="en" content="{statement}" /></content></description>
    </argumentElement>
  </argumentPackage>
</sacm:AssuranceCasePackage>
"#,
        value = attribute(term),
        name = attribute(name),
        definition = attribute(definition),
        statement = attribute(statement),
    );
    let case = everything(xmi.as_bytes(), "en");
    let page = case.page("en", &case.reading, true);
    let html = written(&case.engine, &page);
    let block = data_block(&html);
    for raw in ['<', '>', '&', '\u{2028}', '\u{2029}'] {
        assert!(!block.contains(raw), "the block holds a raw {raw:?}");
    }
    assert_eq!(
        html.to_ascii_lowercase().matches("</script").count(),
        2,
        "only the data block and the viewer end a script"
    );
    assert_eq!(
        html.matches("<!--").count(),
        1,
        "only the licence opens a comment"
    );
    // And each reads back exactly as written.
    let data: Value = serde_json::from_str(block).unwrap_or_else(|error| panic!("{error}"));
    let listed = &data["glossary"][0];
    assert_eq!(listed["value"], term);
    assert_eq!(listed["name"], name);
    assert_eq!(listed["definition"], definition);
    let node = &data["nodes"][0];
    assert_eq!(node["statement"], statement);
    let used = &node["terms"][0];
    assert_eq!(
        utf16_slice(
            statement,
            used["start"].as_u64().unwrap_or_default() as usize,
            used["end"].as_u64().unwrap_or_default() as usize
        ),
        term
    );
}

#[test]
fn x4_a_compartment_and_a_module_reference_open_the_module_they_name() {
    // modular.sacm.xmi: away elements citing the braking module's goals.
    let case = everything(&testdata("sacm/modular.sacm.xmi"), "en");
    let data = data_of(&case.engine, &case.page("en", &case.reading, true));
    let away: Vec<&Value> = data["nodes"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|node| node.get("away").is_some() && node.get("opens").is_some())
        .collect();
    assert!(!away.is_empty(), "setup: away elements that open");
    for node in away {
        let opens = &node["opens"];
        let package = opens["package"].as_str().unwrap_or_default();
        let view = views_of(&data)
            .into_iter()
            .find(|view| view["module"]["id"] == package)
            .unwrap_or_else(|| panic!("the view of {package}"));
        // The compartment, below the divider, inside the node.
        let area = &opens["areas"][0];
        let bounds = &node["bounds"];
        let (y, height) = (
            area[1].as_f64().unwrap_or_default(),
            area[3].as_f64().unwrap_or_default(),
        );
        let (top, bottom) = (
            bounds[1].as_f64().unwrap_or_default(),
            bounds[1].as_f64().unwrap_or_default() + bounds[3].as_f64().unwrap_or_default(),
        );
        assert!(
            y > top && y + height <= bottom + 0.01,
            "the compartment is in the node"
        );
        // The element it repeats is there, under the same identifier.
        let select = opens["select"].as_str().unwrap_or_default();
        let cited = view["nodes"]
            .as_array()
            .into_iter()
            .flatten()
            .find(|each| each["id"] == select)
            .unwrap_or_else(|| panic!("{select} in {package}"));
        assert_eq!(cited["identifier"], node["identifier"]);
    }
    // modular-references.sacm.xmi: a module reference opens its module; a
    // contract reference, whose binding is not drawn, opens none (R15).
    let case = everything(&testdata("sacm/modular-references.sacm.xmi"), "en");
    let data = data_of(&case.engine, &case.page("en", &case.reading, true));
    let mut references = 0;
    for node in data["nodes"].as_array().into_iter().flatten() {
        match node["kind"].as_str() {
            Some("moduleReference") => {
                references += 1;
                let opens = &node["opens"];
                let package = opens["package"].as_str().unwrap_or_default();
                assert!(
                    data["modules"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .any(|view| view["module"]["id"] == package
                            && view["module"]["identifier"] == node["identifier"]),
                    "{} opens its module",
                    node["id"]
                );
                assert!(
                    opens.get("select").is_none(),
                    "a module opens with nothing selected"
                );
                assert_eq!(
                    opens["areas"].as_array().map_or(0, Vec::len),
                    2,
                    "the tab and the identifier"
                );
            }
            Some("contractReference") => assert!(node.get("opens").is_none()),
            _ => {}
        }
    }
    assert!(references > 0, "setup: module references");
}

/// Contracts plan K3 (CA9, CA13): the whole case's architecture view, with
/// the platform's as a view of its own, is data of the format and schema,
/// a symbol opening its module's view, a module of modules' its
/// architecture view.
#[test]
fn k3_an_architecture_view_is_data_of_the_schema_its_symbols_opening_their_views() {
    let bytes = testdata("sacm/architecture.sacm.xmi");
    let read = xmi::read(&bytes, &ReadOptions::default().with_mode(Mode::Strict))
        .unwrap_or_else(|error| panic!("setup: {}", error.code().as_str()));
    let document = read.document();
    let view = af_gsn::view::view(document, "en");
    let mut engine = engine();
    let whole = af_gsn::architecture::architecture(document, &view, None, "en").expect("a view");
    let platform = af_gsn::architecture::architecture(document, &view, Some("pkg_platform"), "en")
        .expect("a view");
    let (whole_view, platform_view) = (whole.as_view(), platform.as_view());
    let (whole_laid, platform_laid) = (
        engine.layout_architecture(&whole),
        engine.layout_architecture(&platform),
    );
    let main = Shown {
        view: &whole_view,
        diagram: &whole_laid,
        title: "Architecture",
        title_parts: &[],
        description: "Modules: 6.",
        module: None,
        architecture: true,
    };
    let modules = [Shown {
        view: &platform_view,
        diagram: &platform_laid,
        title: "Platform",
        title_parts: &[],
        description: "Modules: 2.",
        module: Some(page::Module {
            id: "pkg_platform".to_owned(),
            identifier: "Platform".to_owned(),
            name: Some("Platform".to_owned()),
        }),
        architecture: true,
    }];
    let page = page::page(
        &engine,
        &main,
        &modules,
        "en",
        af_export::NOTICE,
        &viewer(),
        &Reading::default(),
    )
    .unwrap_or_else(|refusal| panic!("refused: {refusal:?}"));
    let html = written(&engine, &page);
    let data: Value = serde_json::from_str(data_block(&html)).expect("JSON");
    let schema = schema();
    validate(&data, &schema, &schema, "architecture");
    assert_eq!(data["architecture"], true);
    assert_eq!(data["modules"][0]["architecture"], true);
    let node = |id: &str| {
        data["nodes"]
            .as_array()
            .into_iter()
            .flatten()
            .find(|node| node["id"] == id)
            .unwrap_or_else(|| panic!("{id}"))
            .clone()
    };
    assert_eq!(node("pkg_vehicle")["kind"], "module");
    assert_eq!(node("contract_braking")["kind"], "contract");
    // Only the platform's view is on the page: its symbol opens it, and
    // the vehicle's, whose view is not, opens nothing.
    assert_eq!(node("pkg_platform")["opens"]["package"], "pkg_platform");
    assert_eq!(node("pkg_platform")["opens"]["architecture"], true);
    assert!(node("pkg_vehicle").get("opens").is_none());
}

impl Everything {
    /// The website kit of the whole case (X5), with every module as a view,
    /// as `reading` chooses.
    fn kit(&self, language: &str, stem: &str) -> af_export::kit::Kit {
        let shown: Vec<Shown<'_>> = self
            .views
            .iter()
            .map(|(module, view, diagram)| Shown {
                view,
                diagram,
                title: "A <view> & \"one\"",
                title_parts: &[],
                description: "Goals: 3.",
                module: module.clone(),
                architecture: false,
            })
            .collect();
        af_export::kit::kit(
            &self.engine,
            &shown[0],
            &shown[1..],
            language,
            af_export::NOTICE,
            &Viewer {
                script: "export {};".to_owned(),
                style: ".afv-stage{cursor:grab}".to_owned(),
            },
            &self.reading,
            stem,
            "{title} {data}",
            &af_export::kit::Unopened {
                why: "Not from <disk>.",
                serve: "Serve & open:",
                command: "serve <here>",
                open: "Then > that.",
                instead: "Or \"another\" export.",
            },
        )
        .unwrap_or_else(|refusal| panic!("refused: {refusal:?}"))
    }
}

/// The `<g>` of each line in `drawing`, in its order.
fn edge_groups(drawing: &Value) -> usize {
    drawing["children"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|child| child["attributes"]["class"] == "af-edges")
        .and_then(|edges| edges["children"].as_array())
        .map_or(0, Vec::len)
}

#[test]
fn x5_every_fixtures_kit_data_is_in_the_schema_naming_its_faces_and_each_lines_ends() {
    let schema = schema();
    let mut challenges = 0;
    for (file, language) in FIXTURES {
        let case = everything(&testdata(&format!("sacm/{file}")), language);
        let kit = case.kit(language, "brake #2");
        let data: Value = serde_json::from_str(&kit.data)
            .unwrap_or_else(|error| panic!("{file}: the data reads as JSON: {error}"));
        validate(&data, &schema, &schema, file);
        // Every view says the ends of each line it draws, in the drawing's order (show, DX12).
        for (at, view) in views_of(&data).into_iter().enumerate() {
            let edges = view["edges"]
                .as_array()
                .unwrap_or_else(|| panic!("{file}: edges"));
            assert_eq!(
                edges.len(),
                edge_groups(&view["drawing"]),
                "{file}: a line each"
            );
            let (_, _, diagram) = &case.views[at];
            let nodes: std::collections::HashSet<&str> =
                diagram.nodes.iter().map(|node| node.id.as_str()).collect();
            let relationships: std::collections::HashSet<&str> = diagram
                .edges
                .iter()
                .map(|edge| edge.relationship.as_str())
                .collect();
            for edge in edges {
                assert!(
                    nodes.contains(edge["from"].as_str().unwrap_or_default()),
                    "{file}: from"
                );
                let to = edge["to"].as_str().unwrap_or_default();
                if edge["toRelationship"] == true {
                    challenges += 1;
                    assert!(relationships.contains(to), "{file}: a challenge's line");
                } else {
                    assert!(nodes.contains(to), "{file}: to");
                }
            }
        }
        // It names the faces of every view, each a file of its own, beside the viewer.
        let fonts = data["fonts"]
            .as_array()
            .unwrap_or_else(|| panic!("{file}: fonts"));
        let used = kit.faces.iter().filter(|used| used.is_some()).count();
        assert_eq!(fonts.len(), used, "{file}: a file for each face drawn with");
        let files = af_export::kit::files(&kit, &|face| case.engine.fonts().bytes(face))
            .unwrap_or_else(|refusal| panic!("{file}: {refusal:?}"));
        for font in fonts {
            let name = font["file"].as_str().unwrap_or_default();
            assert!(
                name.starts_with("brake #2.") && !name.contains('/'),
                "{file}: {name}"
            );
            let (_, bytes) = files
                .iter()
                .find(|(each, _)| each == name)
                .unwrap_or_else(|| panic!("{file}: {name} in the kit"));
            assert_eq!(&bytes[..4], b"wOF2", "{file}: {name}");
        }
        // Its data is JSON as written: a file, not a block in a page.
        assert!(
            !kit.data.contains("\\u003c"),
            "{file}: not escaped for a page"
        );
    }
    assert!(challenges > 0, "a challenge of a line among the fixtures");
}

#[test]
fn x5_the_kits_preview_and_style_need_nothing_inline_and_nothing_outside_it() {
    let case = everything(&testdata("sacm/sacm_example_core_argument.sacm.xmi"), "en");
    let kit = case.kit("en", "brake");
    // The preview: the kit's policy and no more, the module, the element; no inline script or style.
    let index = &kit.index;
    assert_eq!(
        directive(index, "script-src"),
        ["self"],
        "the preview's own policy"
    );
    for (name, allowed) in [
        ("default-src", "none"),
        ("connect-src", "self"),
        ("font-src", "self"),
    ] {
        assert_eq!(directive(index, name), [allowed], "{name}");
    }
    assert!(directive(index, "style-src").is_empty());
    assert_eq!(index.matches("<script").count(), 1);
    // Nothing is drawn before the viewer has run, so its place is not seen empty or with the text.
    assert!(
        index.contains(
            "<script type=\"module\" blocking=\"render\" src=\"af-diagram-1.js\"></script>"
        )
    );
    // What it says where the viewer cannot run, as from disk: in the element, escaped (#1226).
    assert!(index.contains(
        "<af-diagram id=\"case\" src=\"brake.diagram.json\">\n<p>Not from &lt;disk&gt;.</p>\n\
         <p>Serve &amp; open:</p>\n<pre><code>serve &lt;here&gt;</code></pre>\n\
         <p>Then &gt; that.</p>\n<p>Or &quot;another&quot; export.</p>\n</af-diagram>"
    ));
    assert!(!index.contains("<style") && !index.contains(" style="));
    assert!(index.contains("<title>A &lt;view&gt; &amp; &quot;one&quot;</title>"));
    // The style: the colours on the element, light and dark, its theme, forced colours.
    let style = &kit.style;
    assert!(style.starts_with(":host{color-scheme:light dark;--af-ground:"));
    assert!(style.contains("@media (prefers-color-scheme:dark){:host{--af-ground:"));
    assert!(style.contains(":host([theme=light]){color-scheme:light;"));
    assert!(style.contains(":host([theme=dark]){color-scheme:dark;"));
    assert!(style.contains("@media (forced-colors:active){:host,:host([theme]){"));
    assert!(!style.contains(":root"), "nothing of the page's root");
    assert!(!style.contains("url("), "it loads nothing");
    assert!(style.contains(".af-mono{font-family:var(--afv-mono)}"));
    assert!(style.ends_with(".afv-stage{cursor:grab}"));
    // The README filled, the title as given (a text file, not HTML).
    assert_eq!(kit.readme, "A <view> & \"one\" brake.diagram.json");
}

#[test]
fn x7_locations_problems_and_findings_are_in_the_schema_on_their_nodes_and_escaped() {
    let case = everything(&testdata("sacm/export-reading.sacm.xmi"), "en");
    let hostile = "</script><!-- \u{2028}<a href=\"javascript:alert(1)\">x</a>";
    let named = |id: &str| page::Named {
        id: id.to_owned(),
        identifier: Some(id.to_owned()),
        kind: Some(af_gsn::view::NodeKind::Goal),
    };
    let reading = Reading {
        locations: Some(
            [(
                "Sn1".to_owned(),
                vec![
                    page::Location {
                        text: "https://example.org/a.pdf".to_owned(),
                        language: None,
                    },
                    page::Location {
                        text: hostile.to_owned(),
                        language: Some("de".to_owned()),
                    },
                ],
            )]
            .into_iter()
            .collect(),
        ),
        problems: Some(vec![
            page::Problem {
                code: "AF-GSN-005".to_owned(),
                requirement: Some("GSN3-CORE-015".to_owned()),
                severity: page::Severity::Error,
                arguments: vec![
                    ("text".to_owned(), page::Argument::Text(hostile.to_owned())),
                    ("count".to_owned(), page::Argument::Count(2)),
                ],
                elements: vec![named("G3"), named("G4")],
            },
            // Naming nothing drawn: not carried, and the next takes its place.
            page::Problem {
                code: "AF-REG-003".to_owned(),
                requirement: None,
                severity: page::Severity::Warning,
                arguments: Vec::new(),
                elements: vec![page::Named {
                    id: "RES_web".to_owned(),
                    identifier: None,
                    kind: None,
                }],
            },
            page::Problem {
                code: "AF-GSN-010".to_owned(),
                requirement: None,
                severity: page::Severity::Warning,
                arguments: Vec::new(),
                elements: vec![named("G2"), named("G2")],
            },
        ]),
        findings: Some(vec![
            page::Finding {
                id: "F1".to_owned(),
                node: "G1".to_owned(),
                guidelines: vec![("CL.1".to_owned(), Some("Atomic claim".to_owned()))],
                problem: hostile.to_owned(),
                repair: Some(hostile.to_owned()),
                stale: true,
            },
            page::Finding {
                id: "F2".to_owned(),
                node: "gone".to_owned(),
                guidelines: Vec::new(),
                problem: "On no node drawn.".to_owned(),
                repair: None,
                stale: false,
            },
        ]),
        ..Reading::default()
    };
    let page = case.page("en", &reading, false);
    let html = written(&case.engine, &page);
    // Nothing of the case's text ends the block or opens a comment in it.
    let block = data_block(&html);
    for raw in ['<', '>', '&', '\u{2028}'] {
        assert!(!block.contains(raw), "the block holds a raw {raw:?}");
    }
    assert_eq!(html.to_ascii_lowercase().matches("</script").count(), 2);
    assert_eq!(html.matches("<!--").count(), 1);
    let data: Value = serde_json::from_str(block).unwrap_or_else(|error| panic!("{error}"));
    let schema = schema();
    validate(&data, &schema, &schema, "export-reading");
    let node = |id: &str| {
        data["nodes"]
            .as_array()
            .into_iter()
            .flatten()
            .find(|node| node["id"] == id)
            .unwrap_or_else(|| panic!("{id}"))
            .clone()
    };
    // Each reads back as written.
    assert_eq!(
        node("Sn1")["locations"],
        serde_json::json!(["https://example.org/a.pdf", hostile])
    );
    assert_eq!(
        node("Sn1")["locationLanguages"],
        serde_json::json!([null, "de"])
    );
    let problems = data["problems"].as_array().cloned().unwrap_or_default();
    assert_eq!(problems.len(), 2, "only problems on a node drawn");
    assert_eq!(problems[0]["arguments"][0]["value"]["value"], hostile);
    assert_eq!(
        problems[0]["arguments"][1]["value"],
        serde_json::json!({"type": "count", "value": 2})
    );
    assert_eq!(problems[1]["code"], "AF-GSN-010");
    assert_eq!(node("G3")["problems"], serde_json::json!([0]));
    assert_eq!(node("G4")["problems"], serde_json::json!([0]));
    // A node named twice is on it once.
    assert_eq!(node("G2")["problems"], serde_json::json!([1]));
    let findings = data["findings"].as_array().cloned().unwrap_or_default();
    assert_eq!(findings.len(), 1, "only findings on a node drawn");
    assert_eq!(findings[0]["problem"], hostile);
    assert_eq!(findings[0]["stale"], true);
    assert_eq!(findings[0]["guidelines"][0]["title"], "Atomic claim");
    assert_eq!(node("G1")["findings"], serde_json::json!([0]));
    // The mark on each node with either, and on none other.
    for id in ["G1", "G2", "G3", "G4"] {
        assert!(node(id)["mark"].is_array(), "{id}'s mark");
    }
    for id in ["S1", "Sn1", "Sn2"] {
        assert!(node(id).get("mark").is_none(), "{id} has no mark");
    }
    // A goal's at its box's top right corner; a circle's on its curve.
    let g1 = node("G1");
    let (x, y, w) = (
        g1["bounds"][0].as_f64().unwrap_or_default(),
        g1["bounds"][1].as_f64().unwrap_or_default(),
        g1["bounds"][2].as_f64().unwrap_or_default(),
    );
    assert_eq!(g1["mark"], serde_json::json!([x + w, y]));
}

#[test]
fn x7_a_public_nodes_mark_keeps_clear_of_its_public_decorator() {
    // Each node public and named by a problem (#1022): the goal's decorator
    // inside its box, the solution's, the assumption's and the
    // justification's outside their curve, where the mark would be.
    let bytes = testdata("sacm/public-problems.sacm.xmi");
    let read = xmi::read(&bytes, &ReadOptions::default())
        .unwrap_or_else(|error| panic!("setup: {}", error.code().as_str()));
    let view = af_gsn::view::view(read.document(), "en");
    let mut engine = engine();
    let diagram = engine.layout(&view);
    let ids = ["G1", "Sn1", "A1", "J1"];
    let named = |id: &str| page::Named {
        id: id.to_owned(),
        identifier: Some(id.to_owned()),
        kind: None,
    };
    let shown = Shown {
        view: &view,
        diagram: &diagram,
        title: "Public",
        title_parts: &[],
        description: "Goals: 1.",
        module: None,
        architecture: false,
    };
    let mut kinds = std::collections::BTreeSet::new();
    let reading = Reading {
        problems: Some(vec![page::Problem {
            code: "SACM-ID-003".to_owned(),
            requirement: None,
            severity: page::Severity::Error,
            arguments: Vec::new(),
            elements: ids.iter().map(|id| named(id)).collect(),
        }]),
        ..Reading::default()
    };
    let page = page::page(
        &engine,
        &shown,
        &[],
        "en",
        af_export::NOTICE,
        &viewer(),
        &reading,
    )
    .unwrap_or_else(|refusal| panic!("refused: {refusal:?}"));
    let data = data_of(&engine, &page);
    for id in ids {
        let drawn = diagram
            .nodes
            .iter()
            .find(|node| node.id == id)
            .unwrap_or_else(|| panic!("setup: {id} drawn"));
        kinds.insert(format!("{:?}", drawn.shape.kind));
        let Some((symbol, tab)) = drawn
            .decorators
            .iter()
            .find_map(|decorator| match decorator {
                af_layout::Decorator::Public { symbol, tab } => Some((*symbol, *tab)),
                _ => None,
            })
        else {
            panic!("setup: {id} is drawn public");
        };
        let node = data["nodes"]
            .as_array()
            .into_iter()
            .flatten()
            .find(|node| node["id"] == id)
            .unwrap_or_else(|| panic!("{id}"));
        let [x, y] = [0, 1].map(|at| node["mark"][at].as_f64().unwrap_or(f64::NAN) as f32);
        // The viewer's mark, an error's circle 8 in radius and a warning's
        // triangle 8.5 to each side, 8 up and 7 down, and the decorator's
        // symbol and tab: apart by 2 at least.
        let apart = |part: af_layout::Rect| {
            let near =
                (x.clamp(part.x, part.right()) - x).hypot(y.clamp(part.y, part.bottom()) - y);
            let boxed = x - 8.5 - 2.0 >= part.right() - 0.01
                || x + 8.5 + 2.0 <= part.x + 0.01
                || y - 8.0 - 2.0 >= part.bottom() - 0.01
                || y + 7.0 + 2.0 <= part.y + 0.01;
            near >= 10.0 - 0.01 && boxed
        };
        assert!(
            apart(symbol) && apart(tab),
            "{id}: {x}, {y} on {symbol:?} {tab:?}"
        );
        // The goal's on its corner, clear of the decorator inside it; the
        // others' down their curve, below the decorator, above the middle
        // of the side.
        let r = drawn.shape.rect;
        if id == "G1" {
            assert_eq!((x, y), (round(r.right()), round(r.y)), "{id}");
        } else {
            let (a, b) = (r.width / 2.0, r.height / 2.0);
            let on = ((x - r.x - a) / a).powi(2) + ((y - r.y - b) / b).powi(2);
            assert!((on - 1.0).abs() < 0.01, "{id}: {x}, {y} on the curve");
            assert!(
                y >= symbol.bottom() + 10.0 - 0.01,
                "{id}: below the decorator"
            );
            assert!(y + 10.0 <= r.y + b + 0.01, "{id}: above the middle");
        }
    }
    assert_eq!(
        kinds.len(),
        3,
        "setup: a box, an ellipse and a circle: {kinds:?}"
    );
}

#[test]
fn issue_1035_a_defeated_nodes_mark_keeps_clear_of_its_cross() {
    // Each node defeated and named by a problem: a goal, an assumption and
    // a justification, and a public goal and assumption (#1022), each with
    // GSN's cross from corner to corner, where the mark would be.
    let bytes = testdata("sacm/defeated-problems.sacm.xmi");
    let read = xmi::read(&bytes, &ReadOptions::default())
        .unwrap_or_else(|error| panic!("setup: {}", error.code().as_str()));
    let view = af_gsn::view::view(read.document(), "en");
    let mut engine = engine();
    let diagram = engine.layout(&view);
    let ids = ["G2", "G3", "G4", "A1", "A2", "J1"];
    let named = |id: &str| page::Named {
        id: id.to_owned(),
        identifier: Some(id.to_owned()),
        kind: None,
    };
    let shown = Shown {
        view: &view,
        diagram: &diagram,
        title: "Defeated",
        title_parts: &[],
        description: "Goals: 4.",
        module: None,
        architecture: false,
    };
    let reading = Reading {
        problems: Some(vec![page::Problem {
            code: "AF-GSN-034".to_owned(),
            requirement: None,
            severity: page::Severity::Warning,
            arguments: Vec::new(),
            elements: ids.iter().map(|id| named(id)).collect(),
        }]),
        ..Reading::default()
    };
    let page = page::page(
        &engine,
        &shown,
        &[],
        "en",
        af_export::NOTICE,
        &viewer(),
        &reading,
    )
    .unwrap_or_else(|refusal| panic!("refused: {refusal:?}"));
    let data = data_of(&engine, &page);
    let mut moves = std::collections::BTreeSet::new();
    let mut publics = 0;
    for id in ids {
        let drawn = diagram
            .nodes
            .iter()
            .find(|node| node.id == id)
            .unwrap_or_else(|| panic!("setup: {id} drawn"));
        let Some(cross) = drawn
            .decorators
            .iter()
            .find_map(|decorator| match decorator {
                af_layout::Decorator::Defeated { cross } => Some(*cross),
                _ => None,
            })
        else {
            panic!("setup: {id} is drawn defeated");
        };
        let node = data["nodes"]
            .as_array()
            .into_iter()
            .flatten()
            .find(|node| node["id"] == id)
            .unwrap_or_else(|| panic!("{id}"));
        let [x, y] = [0, 1].map(|at| node["mark"][at].as_f64().unwrap_or(f64::NAN) as f32);
        // The viewer's mark, an error's circle 8 in radius and a warning's
        // triangle 8.5 to each side, 8 up and 7 down, and the cross's
        // strokes, 1.5 wide: their ink apart by 2 at least, every twentieth
        // of a unit along each stroke.
        let to_ink = |px: f32, py: f32| {
            let circle = (px - x).hypot(py - y) - 8.0;
            let inside = py <= y + 7.0 && (px - x).abs() <= (py - (y - 8.0)) / 15.0 * 8.5;
            let edge = |(cx, cy): (f32, f32), (dx, dy): (f32, f32)| {
                let t = (((px - cx) * (dx - cx) + (py - cy) * (dy - cy))
                    / ((dx - cx).powi(2) + (dy - cy).powi(2)))
                .clamp(0.0, 1.0);
                (cx + t * (dx - cx) - px).hypot(cy + t * (dy - cy) - py)
            };
            let (top, right, left) = ((x, y - 8.0), (x + 8.5, y + 7.0), (x - 8.5, y + 7.0));
            let triangle = if inside {
                0.0
            } else {
                edge(top, right).min(edge(right, left)).min(edge(left, top))
            };
            circle.min(triangle)
        };
        for [a, b] in cross.strokes {
            let steps = ((b.x - a.x).hypot(b.y - a.y) / 0.05).ceil() as u32;
            let nearest = (0..=steps)
                .map(|step| {
                    let t = step as f32 / steps as f32;
                    to_ink(a.x + (b.x - a.x) * t, a.y + (b.y - a.y) * t)
                })
                .fold(f32::INFINITY, f32::min);
            assert!(
                nearest >= 2.0 + 0.75 - 0.01,
                "{id}: {x}, {y} is {nearest} from the stroke {a:?} {b:?}"
            );
        }
        // Clear of a public decorator, as #1022 keeps it.
        for decorator in &drawn.decorators {
            if let af_layout::Decorator::Public { symbol, tab } = decorator {
                publics += 1;
                for part in [symbol, tab] {
                    let near = (x.clamp(part.x, part.right()) - x)
                        .hypot(y.clamp(part.y, part.bottom()) - y);
                    let boxed = x - 8.5 - 2.0 >= part.right() - 0.01
                        || x + 8.5 + 2.0 <= part.x + 0.01
                        || y - 8.0 - 2.0 >= part.bottom() - 0.01
                        || y + 7.0 + 2.0 <= part.y + 0.01;
                    assert!(near >= 10.0 - 0.01 && boxed, "{id}: on its decorator");
                }
            }
        }
        // On the outline below its corner, above the middle of the side,
        // where a line of context arrives; or straight above the corner.
        let r = drawn.shape.rect;
        let (a, b) = (r.width / 2.0, r.height / 2.0);
        let round_shape = matches!(
            drawn.shape.kind,
            af_layout::ShapeKind::Ellipse | af_layout::ShapeKind::Circle
        );
        let corner = if round_shape {
            (
                round(r.x + a * (1.0 + std::f32::consts::FRAC_1_SQRT_2)),
                round(r.y + b * (1.0 - std::f32::consts::FRAC_1_SQRT_2)),
            )
        } else {
            (round(r.right()), round(r.y))
        };
        let on_outline = if round_shape {
            (((x - r.x - a) / a).powi(2) + ((y - r.y - b) / b).powi(2) - 1.0).abs() < 0.01
        } else {
            (x - r.right()).abs() < 0.01
        };
        let slid = on_outline && y > corner.1 && y + 10.0 <= r.y + b + 0.01;
        let rose = x == corner.0 && y < corner.1;
        assert!(slid || rose, "{id}: {x}, {y} from {corner:?}");
        moves.insert(format!(
            "{:?} {}",
            drawn.shape.kind,
            if slid { "slides" } else { "rises" }
        ));
    }
    assert_eq!(publics, 2, "setup: two public nodes");
    // At the export's scale, a box's mark and an ellipse's go down their
    // outline.
    assert!(moves.contains("Rectangle slides"), "{moves:?}");
    assert!(moves.contains("Ellipse slides"), "{moves:?}");
}

/// The fixture of #1035 laid out, each shared leaf `once` or copied under
/// each node that uses it, with `change` made to its diagram, and the
/// page's data with a warning on each of `ids`.
fn defeated_page_data(
    ids: &[&str],
    once: bool,
    change: impl FnOnce(&mut Diagram),
) -> (Diagram, Result<Value, String>) {
    let bytes = testdata("sacm/defeated-problems.sacm.xmi");
    let read = xmi::read(&bytes, &ReadOptions::default())
        .unwrap_or_else(|error| panic!("setup: {}", error.code().as_str()));
    let view = af_gsn::view::view(read.document(), "en");
    let mut engine = engine();
    if once {
        engine.set_shared_leaves(af_layout::SharedLeaves::Once);
    }
    let mut diagram = engine.layout(&view);
    change(&mut diagram);
    let shown = Shown {
        view: &view,
        diagram: &diagram,
        title: "Defeated",
        title_parts: &[],
        description: "Goals: 4.",
        module: None,
        architecture: false,
    };
    let reading = Reading {
        problems: Some(vec![page::Problem {
            code: "AF-GSN-034".to_owned(),
            requirement: None,
            severity: page::Severity::Warning,
            arguments: Vec::new(),
            elements: ids
                .iter()
                .map(|id| page::Named {
                    id: (*id).to_owned(),
                    identifier: Some((*id).to_owned()),
                    kind: None,
                })
                .collect(),
        }]),
        ..Reading::default()
    };
    let data = page::page(
        &engine,
        &shown,
        &[],
        "en",
        af_export::NOTICE,
        &viewer(),
        &reading,
    )
    .map(|page| data_of(&engine, &page))
    .map_err(|refusal| format!("{refusal:?}"));
    (diagram, data)
}

#[test]
fn issue_1035_a_mark_on_a_node_that_is_not_a_number_is_placed_without_end() {
    // A node whose place is not a number: the mark's search ends (it once
    // slid down the side for ever, never past a middle that is no number).
    let (_, data) = defeated_page_data(&["G2"], false, |diagram| {
        let node = diagram
            .nodes
            .iter_mut()
            .find(|node| node.id == "G2")
            .unwrap_or_else(|| panic!("setup: G2 drawn"));
        node.shape.rect.y = f32::NAN;
    });
    // Placed or refused; either way, an answer.
    drop(data);
}

#[test]
fn issue_1035_a_defeated_away_elements_mark_keeps_clear_of_its_letter_and_its_context_line() {
    // A defeated away assumption: a dome, 96 by 80 with an arch of 24, and
    // its letter at its top right, at every size from far out to near, as
    // the viewer's mark, 8 to each side, makes it. Where the arch's foot
    // meets a stroke and there is no room below, the mark rises: clear of
    // the letter, and of the middle of the right side, where a line of
    // context arrives; and so where the arch's foot is near that middle,
    // an arch of 36.
    for (size, arch) in [0.1_f32, 0.15, 0.2, 0.25, 0.3, 0.4, 0.5, 0.75, 1.0, 1.5, 2.0]
        .into_iter()
        .flat_map(|size| [(size, 24.0_f32), (size, 36.0)])
    {
        let shape = af_layout::Shape {
            kind: af_layout::ShapeKind::Dome {
                height: arch * size,
            },
            rect: af_layout::Rect {
                x: 0.0,
                y: 0.0,
                width: 96.0 * size,
                height: 80.0 * size,
            },
        };
        let letter = af_layout::Rect {
            x: 86.0 * size,
            y: (9.0 - 12.0) * size,
            width: 12.0 * size,
            height: 15.0 * size,
        };
        let cross = cross_of(shape);
        let (_, data) = defeated_page_data(&["A1"], false, |diagram| {
            let node = diagram
                .nodes
                .iter_mut()
                .find(|node| node.id == "A1")
                .unwrap_or_else(|| panic!("setup: A1 drawn"));
            node.shape = shape;
            node.decorators = vec![
                af_layout::Decorator::Letter {
                    text: 'A',
                    x: letter.x,
                    baseline: 9.0 * size,
                    size: 12.0 * size,
                },
                af_layout::Decorator::Defeated { cross },
            ];
        });
        let data = data.unwrap_or_else(|refusal| panic!("refused: {refusal}"));
        let node = data["nodes"]
            .as_array()
            .into_iter()
            .flatten()
            .find(|node| node["id"] == "A1")
            .unwrap_or_else(|| panic!("A1"));
        let [x, y] = [0, 1].map(|at| node["mark"][at].as_f64().unwrap_or(f64::NAN) as f32);
        let label = format!("at {size}, arch {arch}: {x}, {y}");
        let apart = |part: af_layout::Rect| {
            let near =
                (x.clamp(part.x, part.right()) - x).hypot(y.clamp(part.y, part.bottom()) - y);
            let boxed = x - 8.5 - 2.0 >= part.right() - 0.01
                || x + 8.5 + 2.0 <= part.x + 0.01
                || y - 8.0 - 2.0 >= part.bottom() - 0.01
                || y + 7.0 + 2.0 <= part.y + 0.01;
            near >= 10.0 - 0.01 && boxed
        };
        assert!(apart(letter), "the letter {label}");
        let arrival = af_layout::Rect {
            x: shape.rect.right(),
            y: shape.rect.y + shape.rect.height / 2.0,
            width: 0.0,
            height: 0.0,
        };
        assert!(apart(arrival), "the context line's arrival {label}");
        // And the ink of the strokes, 1.5 wide, apart from it by 2 at
        // least, every twentieth of a unit along each.
        for [a, b] in cross.strokes {
            let steps = ((b.x - a.x).hypot(b.y - a.y) / 0.05).ceil() as u32;
            let nearest = (0..=steps)
                .map(|step| {
                    let t = step as f32 / steps as f32;
                    viewer_mark_to(x, y, a.x + (b.x - a.x) * t, a.y + (b.y - a.y) * t)
                })
                .fold(f32::INFINITY, f32::min);
            assert!(nearest >= 2.75 - 0.01, "the stroke {label}: {nearest}");
        }
    }
}

#[test]
fn issue_1035_a_defeated_context_of_two_keeps_its_mark_off_each_line_that_arrives() {
    // A3 is in the context of G1 and G3: drawn once, both lines arrive at
    // it. Its ink keeps 2 from every piece of each line that meets it and
    // from the sides of each arrowhead, the line as wide as a selected one,
    // 2.5, and from its cross.
    let (diagram, data) = defeated_page_data(&["A3"], true, |_| {});
    let data = data.unwrap_or_else(|refusal| panic!("refused: {refusal}"));
    let drawn: Vec<&af_layout::DiagramNode> = diagram
        .nodes
        .iter()
        .filter(|node| node.id == "A3")
        .collect();
    assert_eq!(drawn.len(), 1, "setup: A3 drawn once");
    let arriving = diagram
        .edges
        .iter()
        .filter(|edge| edge.to == "A3" && !edge.to_relationship)
        .count();
    assert_eq!(arriving, 2, "setup: two lines arrive at A3");
    let (x, y) = mark_of(&data, "A3");
    for (relationship, [a, b]) in lines_meeting(&diagram, "A3") {
        let nearest = mark_to_segment(x, y, a, b);
        assert!(
            nearest >= 2.0 + 1.25 - 0.01,
            "A3's mark at {x}, {y} is {nearest} from {relationship}'s line {a:?} {b:?}"
        );
    }
    let Some(cross) = drawn[0]
        .decorators
        .iter()
        .find_map(|decorator| match decorator {
            af_layout::Decorator::Defeated { cross } => Some(*cross),
            _ => None,
        })
    else {
        panic!("setup: A3 drawn defeated");
    };
    for [a, b] in cross.strokes {
        assert!(mark_to_segment(x, y, a, b) >= 2.75 - 0.01, "A3's cross");
    }
}

#[test]
fn issue_1035_a_defeated_context_keeps_its_mark_off_a_line_beside_the_middle_of_its_side() {
    // A defeated assumption, an ellipse 120 by 60, in the context of two
    // goals to its right: the second line arrives at af-layout's next port
    // up its right side (`ports`: a fifth of the side, at least 14 and at
    // most 42% of it, above the middle), where the mark would slide to.
    let (diagram, data) = defeated_page_data(&["A3"], true, |diagram| {
        let place = diagram
            .nodes
            .iter()
            .find(|node| node.id == "A3")
            .unwrap_or_else(|| panic!("setup: A3 drawn"))
            .shape
            .rect;
        let shape = af_layout::Shape {
            kind: af_layout::ShapeKind::Ellipse,
            rect: af_layout::Rect {
                x: place.x,
                y: place.y,
                width: 120.0,
                height: 60.0,
            },
        };
        let near = (0.2_f32 * 60.0).clamp(14.0, 0.42 * 60.0);
        let centre = shape.rect.centre();
        let arrive = |offset: f32| {
            let y = centre.y + offset;
            let tip = af_layout::Point {
                x: centre.x + 60.0 * (1.0 - (offset / 30.0).powi(2)).sqrt(),
                y,
            };
            let base = af_layout::Point { x: tip.x + 10.0, y };
            (
                vec![af_layout::Point { x: tip.x + 80.0, y }, base],
                [
                    tip,
                    af_layout::Point {
                        x: base.x,
                        y: y - 4.0,
                    },
                    af_layout::Point {
                        x: base.x,
                        y: y + 4.0,
                    },
                ],
            )
        };
        for node in diagram.nodes.iter_mut().filter(|node| node.id == "A3") {
            node.shape = shape;
            node.decorators = vec![af_layout::Decorator::Defeated {
                cross: cross_of(shape),
            }];
        }
        let mut arriving = diagram
            .edges
            .iter_mut()
            .filter(|edge| edge.to == "A3" && !edge.to_relationship);
        for offset in [0.0, -near] {
            let edge = arriving
                .next()
                .unwrap_or_else(|| panic!("setup: two lines arrive at A3"));
            (edge.points, edge.head) = arrive(offset);
        }
    });
    let data = data.unwrap_or_else(|refusal| panic!("refused: {refusal}"));
    let (x, y) = mark_of(&data, "A3");
    for (relationship, [a, b]) in lines_meeting(&diagram, "A3") {
        let nearest = mark_to_segment(x, y, a, b);
        assert!(
            nearest >= 2.0 + 1.25 - 0.01,
            "A3's mark at {x}, {y} is {nearest} from {relationship}'s line {a:?} {b:?}"
        );
    }
}

/// GSN's cross over `shape` as af-layout draws it: along the diagonals of
/// its box, each stroke as long either side of the centre, ending on the
/// outline where it meets it nearer.
fn cross_of(shape: af_layout::Shape) -> af_layout::Cross {
    let centre = shape.rect.centre();
    let stroke = |dx: f32, dy: f32| {
        let (dx, dy) = (dx * shape.rect.width, dy * shape.rect.height);
        let reach = |point: af_layout::Point| (point.x - centre.x).hypot(point.y - centre.y);
        let r = reach(shape.outline_point(dx, dy)).min(reach(shape.outline_point(-dx, -dy)));
        let (ux, uy) = (dx / dx.hypot(dy) * r, dy / dx.hypot(dy) * r);
        [
            af_layout::Point {
                x: centre.x - ux,
                y: centre.y - uy,
            },
            af_layout::Point {
                x: centre.x + ux,
                y: centre.y + uy,
            },
        ]
    };
    af_layout::Cross {
        strokes: [stroke(1.0, 1.0), stroke(-1.0, 1.0)],
    }
}

/// The nearest the viewer's mark at `x`, `y` comes to the segment `a`-`b`,
/// every twentieth of a unit along it.
fn mark_to_segment(x: f32, y: f32, a: af_layout::Point, b: af_layout::Point) -> f32 {
    let steps = ((b.x - a.x).hypot(b.y - a.y) / 0.05).ceil().max(1.0) as u32;
    (0..=steps)
        .map(|step| {
            let t = step as f32 / steps as f32;
            viewer_mark_to(x, y, a.x + (b.x - a.x) * t, a.y + (b.y - a.y) * t)
        })
        .fold(f32::INFINITY, f32::min)
}

/// The pieces of each line that meets `id` in `diagram`, and the sides of
/// each arrowhead whose tip is on it.
fn lines_meeting(diagram: &Diagram, id: &str) -> Vec<(String, [af_layout::Point; 2])> {
    diagram
        .edges
        .iter()
        .filter(|edge| edge.from == id || (edge.to == id && !edge.to_relationship))
        .flat_map(|edge| {
            let mut pieces: Vec<[af_layout::Point; 2]> = edge
                .points
                .windows(2)
                .map(|pair| [pair[0], pair[1]])
                .collect();
            if edge.to == id {
                pieces.extend((0..3).map(|index| [edge.head[index], edge.head[(index + 1) % 3]]));
            }
            pieces
                .into_iter()
                .map(|piece| (edge.relationship.clone(), piece))
        })
        .collect()
}

/// The mark of `id` in the page's `data`.
fn mark_of(data: &Value, id: &str) -> (f32, f32) {
    let node = data["nodes"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|node| node["id"] == id)
        .unwrap_or_else(|| panic!("{id}"));
    let [x, y] = [0, 1].map(|at| node["mark"][at].as_f64().unwrap_or(f64::NAN) as f32);
    (x, y)
}

/// How far the point `px`, `py` is from the ink of the viewer's mark at
/// `x`, `y`: an error's circle 8 in radius, or a warning's triangle 8.5 to
/// each side, 8 up and 7 down, whichever is nearer.
fn viewer_mark_to(x: f32, y: f32, px: f32, py: f32) -> f32 {
    let circle = (px - x).hypot(py - y) - 8.0;
    let inside = py <= y + 7.0 && (px - x).abs() <= (py - (y - 8.0)) / 15.0 * 8.5;
    let edge = |(cx, cy): (f32, f32), (dx, dy): (f32, f32)| {
        let t = (((px - cx) * (dx - cx) + (py - cy) * (dy - cy))
            / ((dx - cx).powi(2) + (dy - cy).powi(2)))
        .clamp(0.0, 1.0);
        (cx + t * (dx - cx) - px).hypot(cy + t * (dy - cy) - py)
    };
    let (top, right, left) = ((x, y - 8.0), (x + 8.5, y + 7.0), (x - 8.5, y + 7.0));
    let triangle = if inside {
        0.0
    } else {
        edge(top, right).min(edge(right, left)).min(edge(left, top))
    };
    circle.min(triangle)
}

/// A mark's coordinate as the data rounds it.
fn round(value: f32) -> f32 {
    ((f64::from(value) * 100.0).round() / 100.0) as f32
}

/// #1291: the outline the layout makes lists a challenger again under each
/// other node it challenges, so that the application's canvas reaches the
/// line; the page's outline lists it only where it is drawn, and a second
/// parent's premise under both parents, as before.
#[test]
fn issue_1291_the_pages_outline_lists_a_challenger_only_where_it_is_drawn() {
    let text = r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="p"><name content="P"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="top"><name content="top"/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="m"><name content="m"/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="n"><name content="n"/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="s"><name content="s"/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="x"><name content="x"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="i1" source="m" target="top"><name content="i1"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="i2" source="n" target="top"><name content="i2"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="i3" source="s" target="m"><name content="i3"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="i4" source="s" target="n"><name content="i4"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="k1" source="x" target="m" isCounter="true"><name content="k1"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="k2" source="x" target="n" isCounter="true"><name content="k2"/></argumentElement>
  </argumentPackage>
</sacm:AssuranceCasePackage>"#;
    let (engine, view, diagram) = read(text.as_bytes(), "en");
    let laid = |id: &str| -> Vec<bool> {
        af_layout::outline(&view)
            .iter()
            .filter(|row| view.nodes[row.node].id == id)
            .map(|row| row.reference)
            .collect()
    };
    assert_eq!(laid("x"), vec![false, true], "setup");
    assert_eq!(laid("s"), vec![false, true], "setup");
    let page = page_of(&engine, &view, &diagram, "en");
    let data = data_of(&engine, &page);
    let nodes = data["nodes"].as_array().unwrap_or_else(|| panic!("nodes"));
    let rows = data["outline"]
        .as_array()
        .unwrap_or_else(|| panic!("outline"));
    let listed = |id: &str| -> Vec<bool> {
        rows.iter()
            .filter(|row| {
                let at = row["node"].as_u64().unwrap_or(u64::MAX) as usize;
                nodes.get(at).and_then(|node| node["id"].as_str()) == Some(id)
            })
            .map(|row| row["reference"].as_bool().unwrap_or(false))
            .collect()
    };
    assert_eq!(listed("x"), vec![false]);
    assert_eq!(listed("s"), vec![false, true]);
}

/// #1291: the outline lists a second line between the same two nodes, and a
/// node under itself, again, so that the canvas reaches each line; the
/// page's outline lists neither, as before.
#[test]
fn issue_1291_the_pages_outline_lists_no_node_again_under_itself_or_the_same_parent() {
    let text = r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="p"><name content="P"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="top"><name content="top"/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="m"><name content="m"/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="n"><name content="n"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="i1" source="m" target="top"><name content="i1"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="i2" source="m" target="top"><name content="i2"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="i3" source="n" target="top"><name content="i3"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="i4" source="n" target="n"><name content="i4"/></argumentElement>
  </argumentPackage>
</sacm:AssuranceCasePackage>"#;
    let (engine, view, diagram) = read(text.as_bytes(), "en");
    let laid = |id: &str| -> Vec<bool> {
        af_layout::outline(&view)
            .iter()
            .filter(|row| view.nodes[row.node].id == id)
            .map(|row| row.reference)
            .collect()
    };
    assert_eq!(laid("m"), vec![false, true], "setup");
    assert_eq!(laid("n"), vec![false, true], "setup");
    let page = page_of(&engine, &view, &diagram, "en");
    let data = data_of(&engine, &page);
    let nodes = data["nodes"].as_array().unwrap_or_else(|| panic!("nodes"));
    let rows = data["outline"]
        .as_array()
        .unwrap_or_else(|| panic!("outline"));
    let listed = |id: &str| -> Vec<bool> {
        rows.iter()
            .filter(|row| {
                let at = row["node"].as_u64().unwrap_or(u64::MAX) as usize;
                nodes.get(at).and_then(|node| node["id"].as_str()) == Some(id)
            })
            .map(|row| row["reference"].as_bool().unwrap_or(false))
            .collect()
    };
    assert_eq!(listed("m"), vec![false]);
    assert_eq!(listed("n"), vec![false]);
}

/// #1291, review of #1368: a node that challenges another and is also its
/// context, the challenge first in the document, is listed under it by its
/// context, as before: the challenge's row, left out, does not take the
/// place of the context's.
#[test]
fn issue_1291_the_pages_outline_lists_a_context_that_also_challenges_under_its_node() {
    let text = r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="p"><name content="P"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="top"><name content="top"/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="m"><name content="m"/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="n"><name content="n"/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="x"><name content="x"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="i1" source="m" target="top"><name content="i1"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="i2" source="n" target="top"><name content="i2"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedContext" xmi:id="c1" source="x" target="m"><name content="c1"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="k" source="x" target="n" isCounter="true"><name content="k"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedContext" xmi:id="c2" source="x" target="n"><name content="c2"/></argumentElement>
  </argumentPackage>
</sacm:AssuranceCasePackage>"#;
    let (engine, view, diagram) = read(text.as_bytes(), "en");
    // X under M by its context, then under N by the challenge first and by
    // its context after it.
    let laid: Vec<(&str, usize, bool, Option<EdgeKind>)> = af_layout::outline(&view)
        .iter()
        .map(|row| {
            (
                view.nodes[row.node].id.as_str(),
                row.level,
                row.reference,
                row.edge.map(|edge| view.edges[edge].kind),
            )
        })
        .collect();
    assert_eq!(
        laid,
        vec![
            ("top", 1, false, None),
            ("m", 2, false, Some(EdgeKind::SupportedBy)),
            ("x", 3, false, Some(EdgeKind::InContextOf)),
            ("n", 2, false, Some(EdgeKind::SupportedBy)),
            ("x", 3, true, Some(EdgeKind::Challenge)),
            ("x", 3, true, Some(EdgeKind::InContextOf)),
        ],
        "setup"
    );
    let page = page_of(&engine, &view, &diagram, "en");
    let data = data_of(&engine, &page);
    let nodes = data["nodes"].as_array().unwrap_or_else(|| panic!("nodes"));
    let rows: Vec<(&str, u64, bool)> = data["outline"]
        .as_array()
        .unwrap_or_else(|| panic!("outline"))
        .iter()
        .map(|row| {
            let at = row["node"].as_u64().unwrap_or(u64::MAX) as usize;
            (
                nodes
                    .get(at)
                    .and_then(|node| node["id"].as_str())
                    .unwrap_or(""),
                row["level"].as_u64().unwrap_or(0),
                row["reference"].as_bool().unwrap_or(false),
            )
        })
        .collect();
    assert_eq!(
        rows,
        vec![
            ("top", 1, false),
            ("m", 2, false),
            ("x", 3, false),
            ("n", 2, false),
            ("x", 3, true),
        ]
    );
}
