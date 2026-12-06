//! The interactive page (X3 of `docs/roadmap/diagram-export.md`, and its "how
//! it is tested"): the data in its format and schema (DX22), the data block
//! escaped so no text of a case can end it or open a comment in it, the
//! page's policy naming the SHA-256 of its one script and its one style and
//! allowing nothing else but `data:` fonts and images (DX14), and a viewer
//! the page cannot hold refused.

use af_export::page::{self, Viewer};
use af_layout::svg::Words;
use af_layout::{Diagram, Engine, Fonts, Style};
use sacm::xmi::{self, Mode, ReadOptions};
use serde_json::Value;
use sha2::{Digest as _, Sha256};

const FIXTURES: [(&str, &str); 10] = [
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
    let words = Words {
        title: "Case <one> & \"two\"",
        description: "Goals: 3.",
        language,
    };
    page::page(engine, view, diagram, &words, af_export::NOTICE, &viewer())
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
        assert_eq!(
            listed.len(),
            nodes.len(),
            "{file}: every node in the outline"
        );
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
    let words = Words {
        title: "t",
        description: "d",
        language: "en",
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
            page::page(&engine, &view, &diagram, &words, "", &viewer).err(),
            Some(af_export::Refusal::Viewer),
            "{script}{style}"
        );
    }
    assert_eq!(af_export::Refusal::Viewer.code(), "AF-EXPORT-011");
}

#[test]
fn the_licence_of_the_faces_is_in_a_comment_nothing_ends_early() {
    let (engine, view, diagram) = read(&testdata("sacm/sacm_example_core_argument.sacm.xmi"), "en");
    let words = Words {
        title: "t",
        description: "d",
        language: "en",
    };
    let page = page::page(
        &engine,
        &view,
        &diagram,
        &words,
        "Notice --> {sans} <!-- x --!>",
        &viewer(),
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
