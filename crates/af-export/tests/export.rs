//! The SVG export (X1 of `docs/roadmap/diagram-export.md`, and its "how it
//! is tested"): every fixture written and read back as XML, every node and
//! line in it once, its text where the layout put it, nothing that runs or
//! reaches outside the file, and the faces embedded, subset to what is
//! drawn, drawing every line as wide as the layout measured it.

use std::collections::{BTreeMap, BTreeSet};
use std::io::Read as _;

use af_export::subset::Face;
use af_layout::svg::{Theme, Words};
use af_layout::{Diagram, Engine, FaceName, Fonts, Style, TextLine};
use sacm::xmi::{self, Mode, ReadOptions};

const FIXTURES: [(&str, &str); 12] = [
    ("sacm_example_core_argument.sacm.xmi", "en"),
    ("assurance-forge-example.sacm.xmi", "en"),
    ("gallery-shared-support.sacm.xmi", "en"),
    ("gallery-attachments.sacm.xmi", "en"),
    ("gallery-long-text.sacm.xmi", "en"),
    ("gallery-japanese.sacm.xmi", "ja"),
    ("challenges.sacm.xmi", "en"),
    ("acps.sacm.xmi", "en"),
    ("pattern.sacm.xmi", "en"),
    ("modular.sacm.xmi", "en"),
    ("gallery-roots-and-cycle.sacm.xmi", "en"),
    ("oasc-ja.sacm.xmi", "ja"),
];

fn testdata(path: &str) -> Vec<u8> {
    let path = format!("{}/../../testdata/{path}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"))
}

/// The test faces, in the order of `FaceName::ALL`.
fn face_files() -> [Vec<u8>; 5] {
    [
        "IBMPlexSans-Regular.ttf",
        "IBMPlexSans-SemiBold.ttf",
        "AFTestSansJP-Regular.ttf",
        "AFTestSansJP-SemiBold.ttf",
        "IBMPlexMono-Regular.ttf",
    ]
    .map(|name| testdata(&format!("fonts/{name}")))
}

fn engine(faces: [Vec<u8>; 5]) -> Engine {
    let [a, b, c, d, e] = faces;
    match Fonts::new(a, b, c, d, e) {
        Ok(fonts) => Engine::new(fonts, Style::default()),
        Err(error) => panic!("setup: {error:?}"),
    }
}

fn laid_out(file: &str, language: &str) -> (Engine, af_gsn::view::View, Diagram) {
    let document = xmi::read(
        &testdata(&format!("sacm/{file}")),
        &ReadOptions::default().with_mode(Mode::Strict),
    )
    .unwrap_or_else(|error| panic!("setup: {file}: {}", error.code().as_str()));
    let view = af_gsn::view::view(document.document(), language);
    let mut engine = engine(face_files());
    let diagram = engine.layout(&view);
    (engine, view, diagram)
}

/// A case of one goal stating `statement`, laid out with the test faces.
fn stating(statement: &str) -> (Engine, Diagram) {
    let xmi = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case" />
  <argumentPackage xmi:id="pkg">
    <name content="Argument" />
    <argumentElement xmi:type="sacm:Claim" xmi:id="G1">
      <name content="G1" />
      <description xmi:id="d_G1"><content><value lang="en" content="{statement}" /></content></description>
    </argumentElement>
  </argumentPackage>
</sacm:AssuranceCasePackage>
"#
    );
    let document = xmi::read(
        xmi.as_bytes(),
        &ReadOptions::default().with_mode(Mode::Strict),
    )
    .unwrap_or_else(|error| panic!("setup: {}", error.code().as_str()));
    let view = af_gsn::view::view(document.document(), "en");
    let mut engine = engine(face_files());
    let diagram = engine.layout(&view);
    (engine, diagram)
}

#[test]
fn text_a_subset_cannot_shape_as_measured_is_refused() {
    let words = Words {
        title: "t",
        description: "d",
        language: "en",
        texts: None,
    };
    // Ligatures and kerning are carried.
    let (engine, diagram) = stating("The first office: AVATAR.");
    assert!(af_export::picture(&engine, &diagram, Theme::Light, &words, "", |_| None).is_ok());
    // An accent placed over a letter by the face is not.
    let (engine, diagram) = stating("Re\u{0301}sume\u{0301} of x\u{0301}.");
    assert!(
        engine
            .text_use(&diagram)
            .face(FaceName::SansRegular)
            .complex,
        "setup: placed marks"
    );
    assert_eq!(
        af_export::picture(&engine, &diagram, Theme::Light, &words, "", |_| None).err(),
        Some(af_export::Refusal::Shaping(FaceName::SansRegular))
    );
}

fn exported(engine: &Engine, view: &af_gsn::view::View, diagram: &Diagram, theme: Theme) -> String {
    let words = Words {
        title: "Case <one> & \"two\"",
        description: "Goals: 3.",
        language: "en",
        texts: None,
    };
    let titles = |node: &af_layout::DiagramNode| {
        view.nodes
            .iter()
            .find(|each| each.id == node.id)
            .and_then(af_export::node_title)
    };
    let picture =
        match af_export::picture(engine, diagram, theme, &words, af_export::NOTICE, titles) {
            Ok(picture) => picture,
            Err(refusal) => panic!("refused: {refusal:?}"),
        };
    let written = af_export::embed(&picture.unpacked(), &|face| engine.fonts().bytes(face))
        .unwrap_or_else(|refusal| panic!("not packed: {refusal:?}"));
    match String::from_utf8(written) {
        Ok(text) => text,
        Err(_) => panic!("not UTF-8"),
    }
}

fn attr(node: roxmltree::Node<'_, '_>, name: &str) -> f32 {
    node.attribute(name)
        .and_then(|value| value.parse().ok())
        .unwrap_or(f32::NAN)
}

/// Every line of text the diagram draws, with the font it is set in.
fn lines(diagram: &Diagram) -> Vec<&TextLine> {
    let mut lines = Vec::new();
    for node in &diagram.nodes {
        lines.extend(&node.text);
        lines.extend(node.away.iter().flat_map(|away| &away.label));
    }
    for edge in &diagram.edges {
        lines.extend(edge.acps.iter().map(|acp| &acp.label));
        lines.extend(
            edge.multiplicity
                .iter()
                .filter_map(|ball| ball.label.as_ref()),
        );
    }
    lines
}

#[test]
fn every_fixture_is_well_formed_with_every_node_line_and_text_in_place() {
    for (file, language) in FIXTURES {
        let (engine, view, diagram) = laid_out(file, language);
        assert!(
            af_layout::check(&diagram).is_valid(),
            "{file}: its geometry"
        );
        let svg = exported(&engine, &view, &diagram, Theme::Light);
        let document = roxmltree::Document::parse(&svg)
            .unwrap_or_else(|error| panic!("{file}: not well formed: {error}"));
        let root = document.root_element();
        assert_eq!(root.tag_name().name(), "svg", "{file}");
        assert_eq!(root.attribute("role"), Some("img"), "{file}");
        let b = diagram.bounds;
        assert_eq!(
            root.attribute("viewBox").map(str::to_owned),
            Some(format!(
                "{} {} {} {}",
                af_layout::svg::num(b.x),
                af_layout::svg::num(b.y),
                af_layout::svg::num(b.width),
                af_layout::svg::num(b.height)
            )),
            "{file}"
        );
        // The title and description it is labelled by.
        for (id, text) in [
            ("af-title", "Case <one> & \"two\""),
            ("af-desc", "Goals: 3."),
        ] {
            let found = document
                .descendants()
                .find(|node| node.attribute("id") == Some(id));
            assert_eq!(
                found.and_then(|node| node.text()),
                Some(text),
                "{file}: {id}"
            );
        }

        // Every node once, by its id, with its title; every edge.
        let groups: Vec<roxmltree::Node<'_, '_>> = document
            .descendants()
            .filter(|node| {
                node.attribute("class")
                    .is_some_and(|class| class.split(' ').any(|c| c == "af-node"))
            })
            .collect();
        assert_eq!(groups.len(), diagram.nodes.len(), "{file}: nodes");
        let ids: BTreeSet<&str> = groups.iter().filter_map(|g| g.attribute("id")).collect();
        assert_eq!(ids.len(), diagram.nodes.len(), "{file}: ids are unique");
        for node in &diagram.nodes {
            let id = af_layout::svg::node_id(&node.id);
            let group = groups
                .iter()
                .find(|g| g.attribute("id") == Some(id.as_str()))
                .unwrap_or_else(|| panic!("{file}: {} not drawn", node.id));
            let view_node = view.nodes.iter().find(|each| each.id == node.id);
            let title = group
                .children()
                .find(|child| child.has_tag_name("title"))
                .and_then(|title| title.text());
            assert_eq!(
                title.map(str::to_owned),
                view_node.and_then(af_export::node_title),
                "{file}: {}'s title",
                node.id
            );
        }
        let edges = document
            .descendants()
            .filter(|node| node.attribute("class") == Some("af-edge"))
            .count();
        assert_eq!(edges, diagram.edges.len(), "{file}: edges");

        // Every line of text, at its place, as it is.
        let texts: Vec<(f32, f32, String)> = document
            .descendants()
            .filter(|node| node.has_tag_name("text"))
            .map(|node| {
                (
                    attr(node, "x"),
                    attr(node, "y"),
                    node.text().unwrap_or("").to_owned(),
                )
            })
            .collect();
        for line in lines(&diagram) {
            let found = texts.iter().any(|(x, y, text)| {
                (*x - line.x).abs() < 0.006
                    && (*y - line.baseline).abs() < 0.006
                    && *text == line.text
            });
            assert!(
                found,
                "{file}: {:?} not drawn where the layout put it",
                line.text
            );
        }

        // Nothing that runs, nothing from outside the file.
        for node in document.descendants().filter(|node| node.is_element()) {
            let name = node.tag_name().name();
            assert!(
                !matches!(
                    name,
                    "script" | "foreignObject" | "iframe" | "image" | "use" | "a"
                ),
                "{file}: <{name}>"
            );
            for attribute in node.attributes() {
                assert!(
                    !attribute.name().starts_with("on"),
                    "{file}: {}",
                    attribute.name()
                );
                assert!(
                    !attribute.name().contains("href"),
                    "{file}: {}",
                    attribute.name()
                );
                assert_ne!(attribute.name(), "style", "{file}: style=\"\"");
            }
        }
        let style = document
            .descendants()
            .find(|node| node.has_tag_name("style"))
            .and_then(|node| node.text())
            .unwrap_or_default();
        assert_eq!(
            style.matches("url(").count(),
            style.matches("url(data:font/woff2;base64,").count(),
            "{file}: a url that is not an embedded face"
        );
        assert!(!style.contains("@import"), "{file}");
    }
}

/// A WOFF2 file's tables, decompressed, none transformed.
fn woff2_tables(woff2: &[u8]) -> Face {
    assert_eq!(&woff2[0..4], b"wOF2");
    let be16 = |at: usize| u16::from_be_bytes([woff2[at], woff2[at + 1]]);
    let be32 =
        |at: usize| u32::from_be_bytes([woff2[at], woff2[at + 1], woff2[at + 2], woff2[at + 3]]);
    assert_eq!(be32(8) as usize, woff2.len(), "its length");
    assert_eq!(woff2.len() % 4, 0);
    let count = usize::from(be16(12));
    let compressed = be32(20) as usize;
    let mut at = 48;
    let mut directory = Vec::new();
    for _ in 0..count {
        let flags = woff2[at];
        assert_eq!(flags & 0x3F, 0x3F, "an arbitrary tag");
        let tag: [u8; 4] = [woff2[at + 1], woff2[at + 2], woff2[at + 3], woff2[at + 4]];
        let transform = flags >> 6;
        if &tag == b"glyf" || &tag == b"loca" {
            assert_eq!(transform, 3, "not transformed");
        } else {
            assert_eq!(transform, 0, "not transformed");
        }
        at += 5;
        let mut length = 0u32;
        loop {
            let byte = woff2[at];
            at += 1;
            length = (length << 7) | u32::from(byte & 0x7F);
            if byte & 0x80 == 0 {
                break;
            }
        }
        directory.push((tag, length as usize));
    }
    let mut stream = Vec::new();
    let _ = brotli::Decompressor::new(&woff2[at..at + compressed], 4096).read_to_end(&mut stream);
    let mut tables = Vec::new();
    let mut offset = 0;
    for (tag, length) in directory {
        tables.push((tag, stream[offset..offset + length].to_vec()));
        offset += length;
    }
    assert_eq!(offset, stream.len());
    tables.sort_by_key(|(tag, _)| *tag);
    Face { tables }
}

/// The embedded faces of an exported SVG, by family and weight.
fn embedded(svg: &str) -> BTreeMap<(String, u16), Vec<u8>> {
    let mut faces = BTreeMap::new();
    for rule in svg.split("@font-face{").skip(1) {
        let family = rule
            .split("font-family:'")
            .nth(1)
            .and_then(|rest| rest.split('\'').next())
            .unwrap_or_default()
            .to_owned();
        let weight: u16 = rule
            .split("font-weight:")
            .nth(1)
            .and_then(|rest| rest.split(';').next())
            .and_then(|weight| weight.parse().ok())
            .unwrap_or_default();
        let data = rule
            .split("base64,")
            .nth(1)
            .and_then(|rest| rest.split(')').next())
            .unwrap_or_default();
        faces.insert((family, weight), unbase64(data));
    }
    faces
}

fn unbase64(text: &str) -> Vec<u8> {
    let value = |c: u8| -> u32 {
        match c {
            b'A'..=b'Z' => u32::from(c - b'A'),
            b'a'..=b'z' => u32::from(c - b'a') + 26,
            b'0'..=b'9' => u32::from(c - b'0') + 52,
            b'+' => 62,
            _ => 63,
        }
    };
    let mut out = Vec::new();
    for chunk in text.as_bytes().chunks(4) {
        let pad = chunk.iter().filter(|c| **c == b'=').count();
        let n = chunk.iter().fold(0u32, |n, c| {
            (n << 6) | if *c == b'=' { 0 } else { value(*c) }
        });
        let bytes = [(n >> 16) as u8, (n >> 8) as u8, n as u8];
        out.extend_from_slice(&bytes[..3 - pad]);
    }
    out
}

/// The characters a face's character map holds: in any of its Unicode
/// subtables, to a glyph other than the missing glyph.
fn mapped(ttf: &[u8]) -> BTreeSet<char> {
    use read_fonts::TableProvider;
    use read_fonts::tables::cmap::PlatformId;
    let face = read_fonts::FontRef::new(ttf).unwrap_or_else(|error| panic!("{error:?}"));
    let mut chars = BTreeSet::new();
    if let Ok(cmap) = face.cmap() {
        for record in cmap.encoding_records() {
            let unicode = match record.platform_id() {
                PlatformId::Unicode => true,
                PlatformId::Windows => matches!(record.encoding_id(), 1 | 10),
                _ => false,
            };
            let Ok(subtable) = record.subtable(cmap.offset_data()) else {
                continue;
            };
            if unicode {
                chars.extend(
                    subtable
                        .iter()
                        .filter(|(_, glyph)| glyph.to_u32() != 0)
                        .filter_map(|(code, _)| char::from_u32(code)),
                );
            }
        }
    }
    chars
}

fn slot(family: &str, weight: u16) -> FaceName {
    match (family, weight) {
        (af_export::SANS, 400) => FaceName::SansRegular,
        (af_export::SANS, 600) => FaceName::SansSemiBold,
        (af_export::SANS_JP, 400) => FaceName::JapaneseRegular,
        (af_export::SANS_JP, 600) => FaceName::JapaneseSemiBold,
        (af_export::MONO, 400) => FaceName::MonoRegular,
        other => panic!("an unknown face {other:?}"),
    }
}

#[test]
fn the_faces_embedded_hold_only_what_is_drawn_and_draw_every_line_as_wide_as_measured() {
    for (file, language) in FIXTURES {
        let (engine, view, diagram) = laid_out(file, language);
        let svg = exported(&engine, &view, &diagram, Theme::Light);
        let used = engine.text_use(&diagram);
        let faces = embedded(&svg);
        assert!(!faces.is_empty(), "{file}");
        // Each face embedded once its subset is used, under its own name.
        let mut slots = face_files();
        for ((family, weight), woff2) in &faces {
            let face = slot(family, *weight);
            let tables = woff2_tables(woff2);
            let ttf = tables.to_ttf();
            // The tables are the subset's, as made.
            let made = af_export::subset::subset(
                engine.fonts().bytes(face),
                used.face(face),
                af_export::subset::Naming {
                    family,
                    style: if *weight == 600 {
                        "SemiBold"
                    } else {
                        "Regular"
                    },
                },
            )
            .unwrap_or_else(|_| panic!("{file}: {face:?}"));
            assert_eq!(tables, made, "{file}: {face:?} round trip");
            // Every character drawn with the face, and no other.
            let drawn: BTreeSet<char> = used.face(face).glyphs.keys().copied().collect();
            assert_eq!(mapped(&ttf), drawn, "{file}: {face:?}'s characters");
            // Its names are its own: no "Plex", which the licence reserves.
            let parsed = read_fonts::FontRef::new(&ttf).unwrap_or_else(|e| panic!("{e:?}"));
            let names = read_fonts::TableProvider::name(&parsed)
                .unwrap_or_else(|e| panic!("{file}: {face:?}'s names: {e:?}"));
            for record in names.name_record() {
                // The copyright notice names the original, as it must.
                if record.name_id().to_u16() == 0 {
                    continue;
                }
                let text: String = record
                    .string(names.string_data())
                    .unwrap_or_else(|e| panic!("{file}: {face:?}'s names: {e:?}"))
                    .chars()
                    .collect();
                assert!(!text.contains("Plex"), "{file}: {text}");
            }
            let index = FaceName::ALL
                .iter()
                .position(|each| *each == face)
                .unwrap_or(0);
            slots[index] = ttf;
        }
        for face in FaceName::ALL {
            let is_used = !used.face(face).is_empty();
            let named = naming_of(face);
            assert_eq!(faces.contains_key(&named), is_used, "{file}: {face:?}");
            assert!(
                !used.face(face).complex,
                "{file}: {face:?} shaped beyond what a subset says"
            );
        }
        // Measured with the subsets, every line is as wide as with the
        // whole faces: every glyph, ligature and kerning pair is there.
        let subsets = engine_from(slots);
        for line in lines(&diagram) {
            let font = line.role.font();
            let whole = engine.measure(&line.text, line.size, font);
            let subset = subsets.measure(&line.text, line.size, font);
            assert!(
                (whole - subset).abs() < 0.001,
                "{file}: {:?} is {whole} wide with the faces and {subset} with the subsets",
                line.text
            );
        }
    }
}

fn naming_of(face: FaceName) -> (String, u16) {
    match face {
        FaceName::SansRegular => (af_export::SANS.to_owned(), 400),
        FaceName::SansSemiBold => (af_export::SANS.to_owned(), 600),
        FaceName::JapaneseRegular => (af_export::SANS_JP.to_owned(), 400),
        FaceName::JapaneseSemiBold => (af_export::SANS_JP.to_owned(), 600),
        FaceName::MonoRegular => (af_export::MONO.to_owned(), 400),
    }
}

fn engine_from(faces: [Vec<u8>; 5]) -> Engine {
    engine(faces)
}

#[test]
fn a_japanese_case_embeds_the_japanese_face_with_every_character_drawn() {
    let (engine, view, diagram) = laid_out("gallery-japanese.sacm.xmi", "ja");
    let svg = exported(&engine, &view, &diagram, Theme::Light);
    let faces = embedded(&svg);
    let japanese: BTreeSet<char> = faces
        .iter()
        .filter(|((family, _), _)| family == af_export::SANS_JP)
        .flat_map(|(_, woff2)| mapped(&woff2_tables(woff2).to_ttf()))
        .collect();
    // The test faces' Japanese is a subset itself: what it has.
    let whole = mapped(engine.fonts().bytes(FaceName::JapaneseRegular));
    let drawn: BTreeSet<char> = lines(&diagram)
        .iter()
        .filter(|line| line.weight == af_layout::Weight::Regular)
        .flat_map(|line| line.text.chars())
        .filter(|c| ('\u{3000}'..='\u{9FFF}').contains(c) && whole.contains(c))
        .collect();
    assert!(drawn.len() > 20, "the sample draws Japanese");
    let missing: Vec<&char> = drawn.difference(&japanese).collect();
    assert!(
        missing.is_empty(),
        "not in the Japanese subset: {missing:?}"
    );
}

#[test]
fn light_and_dark_draw_the_same_with_their_own_colours() {
    let (engine, view, diagram) = laid_out("sacm_example_core_argument.sacm.xmi", "en");
    let light = exported(&engine, &view, &diagram, Theme::Light);
    let dark = exported(&engine, &view, &diagram, Theme::Dark);
    for (svg, theme) in [(&light, Theme::Light), (&dark, Theme::Dark)] {
        let colours = theme.colours();
        for (property, value) in [
            ("ground", colours.ground),
            ("fill", colours.fill),
            ("line", colours.line),
            ("text", colours.text),
            ("secondary", colours.secondary),
        ] {
            assert!(
                svg.contains(&format!("var(--af-{property},{value})")),
                "{theme:?}: --af-{property}"
            );
        }
    }
    assert_ne!(light, dark);
    // Only the colours differ.
    let without_style = |svg: &str| {
        let start = svg.find("<style>").unwrap_or(0);
        let end = svg.find("</style>").unwrap_or(0);
        format!("{}{}", &svg[..start], &svg[end..])
    };
    assert_eq!(without_style(&light), without_style(&dark));
}

#[test]
fn several_files_zip_with_their_names_and_bytes() {
    let files = [
        ("a.svg", b"<svg/>".as_slice()),
        ("ブレーキ.svg", b"two".as_slice()),
    ];
    let entries: Vec<af_export::zip::Entry<'_>> = files
        .iter()
        .map(|(name, bytes)| af_export::zip::Entry { name, bytes })
        .collect();
    let archive = af_export::zip::zip(&entries);
    let read = read_zip(&archive);
    assert_eq!(read.len(), 2);
    for ((name, bytes), (read_name, read_bytes)) in files.iter().zip(&read) {
        assert_eq!(name, read_name);
        assert_eq!(bytes, read_bytes);
    }
}

/// The files of a stored ZIP archive, read from its central directory, each
/// checked against its CRC.
pub fn read_zip(archive: &[u8]) -> Vec<(String, Vec<u8>)> {
    let le16 = |at: usize| u16::from_le_bytes([archive[at], archive[at + 1]]) as usize;
    let le32 = |at: usize| {
        u32::from_le_bytes([
            archive[at],
            archive[at + 1],
            archive[at + 2],
            archive[at + 3],
        ]) as usize
    };
    let end = archive.len() - 22;
    assert_eq!(le32(end), 0x0605_4b50);
    let count = le16(end + 10);
    let mut at = le32(end + 16);
    let mut files = Vec::new();
    for _ in 0..count {
        assert_eq!(le32(at), 0x0201_4b50);
        let crc = le32(at + 16) as u32;
        let size = le32(at + 24);
        let name_length = le16(at + 28);
        let local = le32(at + 42);
        let name =
            String::from_utf8(archive[at + 46..at + 46 + name_length].to_vec()).unwrap_or_default();
        assert_eq!(le32(local), 0x0403_4b50);
        let data_at = local + 30 + le16(local + 26) + le16(local + 28);
        let bytes = archive[data_at..data_at + size].to_vec();
        assert_eq!(af_export::zip::crc32(&bytes), crc, "{name}");
        files.push((name, bytes));
        at += 46 + name_length;
    }
    files
}

#[test]
fn a_public_node_is_drawn_with_the_miniature_module_symbol_where_the_layout_put_it() {
    // R26 (modular plan M7): the decorator the canvas draws, in the one
    // renderer, outlined as the other marks are.
    let (engine, view, diagram) = laid_out("modular.sacm.xmi", "en");
    let svg = exported(&engine, &view, &diagram, Theme::Light);
    let document = roxmltree::Document::parse(&svg).expect("well formed");
    let mut drawn = 0;
    for node in &diagram.nodes {
        for decorator in &node.decorators {
            let af_layout::Decorator::Public { symbol, tab } = decorator else {
                continue;
            };
            let id = af_layout::svg::node_id(&node.id);
            let group = document
                .descendants()
                .find(|each| each.attribute("id") == Some(id.as_str()))
                .unwrap_or_else(|| panic!("{} not drawn", node.id));
            let public = group
                .children()
                .find(|child| child.attribute("class") == Some("af-public"))
                .unwrap_or_else(|| panic!("{}: no public decorator", node.id));
            let rects: Vec<(f32, f32, f32, f32)> = public
                .children()
                .filter(|child| child.has_tag_name("rect"))
                .map(|rect| {
                    assert_eq!(rect.attribute("class"), Some("af-mark"));
                    (
                        attr(rect, "x"),
                        attr(rect, "y"),
                        attr(rect, "width"),
                        attr(rect, "height"),
                    )
                })
                .collect();
            let near = |a: (f32, f32, f32, f32), r: af_layout::Rect| {
                (a.0 - r.x).abs() < 0.01
                    && (a.1 - r.y).abs() < 0.01
                    && (a.2 - r.width).abs() < 0.01
                    && (a.3 - r.height).abs() < 0.01
            };
            assert_eq!(rects.len(), 2, "{}", node.id);
            assert!(
                near(rects[0], *tab) && near(rects[1], *symbol),
                "{}",
                node.id
            );
            drawn += 1;
        }
    }
    assert!(drawn > 0, "the fixture has public nodes");
}
