//! The diagram as a file to give away (`docs/roadmap/diagram-export.md`):
//! an SVG drawn from the render model, with the measured faces subset to
//! the characters drawn and embedded (X1, DX1 to DX6), and several such
//! files as one `.zip` (DX17); the interactive page, one HTML file with
//! the viewer, its faces and the drawing as data (`page`, X3); and the
//! website kit, the same as files a site serves (`kit`, X5).
//!
//! It is pure: it builds for `wasm32-unknown-unknown` and does no I/O. The
//! shells write the bytes where the user chooses. The words it writes into
//! a file, the title and the description, are the interface's, handed in.

pub mod kit;
pub mod page;
pub mod split;
#[cfg(feature = "pack")]
pub mod subset;
#[cfg(feature = "pack")]
pub mod woff2;
#[cfg(feature = "pack")]
pub mod zip;

use af_gsn::view::NodeKind;
use af_layout::svg::{self, Content, Element, Families, Theme, Words};
use af_layout::{Decorator, Diagram, DiagramNode, Engine, FaceName, FaceUse};
use serde::{Deserialize, Serialize};

/// The family each face is embedded as: IBM Plex subset and renamed, since
/// "Plex" is a Reserved Font Name of the SIL Open Font License (DX3).
pub const SANS: &str = "AF Export Sans";
pub const SANS_JP: &str = "AF Export Sans JP";
pub const MONO: &str = "AF Export Mono";

/// The stacks the drawing names, in the order the layout takes a
/// character's face (D6 of the diagram plan).
pub(crate) const FAMILIES: Families<'static> = Families {
    sans: "'AF Export Sans','AF Export Sans JP',sans-serif",
    mono: "'AF Export Mono','AF Export Sans','AF Export Sans JP',monospace",
};

/// The licence of the faces, which a file holding a subset of them carries
/// (the SIL Open Font License, condition 2).
const LICENCE: &str = include_str!("../fonts/OFL.txt");

/// Why a picture could not be made.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// A face is not a TrueType face the subsetter reads.
    Face(FaceName),
    /// Text drawn with a face shapes beyond what a subset carries (a
    /// character map, ligatures and kerning pairs): marks placed on other
    /// glyphs, contextual substitutions, a pair kerned two ways. The file
    /// would draw it otherwise than the layout measured, so it is not made.
    Shaping(FaceName),
    /// The viewer handed in could end its own element or open a comment in
    /// it (`page`): a fault of the build that made it.
    Viewer,
}

impl Refusal {
    /// The code the interface words: `AF-EXPORT-003` for a face that
    /// cannot be subset, `AF-EXPORT-006` for text it cannot shape,
    /// `AF-EXPORT-011` for a viewer the page cannot hold.
    pub fn code(self) -> &'static str {
        match self {
            Refusal::Face(_) => "AF-EXPORT-003",
            Refusal::Shaping(_) => "AF-EXPORT-006",
            Refusal::Viewer => "AF-EXPORT-011",
        }
    }
}

/// The family and style a face is embedded as.
#[cfg(feature = "pack")]
fn naming(face: FaceName) -> (&'static str, &'static str) {
    match face {
        FaceName::SansRegular => (SANS, "Regular"),
        FaceName::SansSemiBold => (SANS, "SemiBold"),
        FaceName::JapaneseRegular => (SANS_JP, "Regular"),
        FaceName::JapaneseSemiBold => (SANS_JP, "SemiBold"),
        FaceName::MonoRegular => (MONO, "Regular"),
    }
}

/// What a face draws of a picture, as its subset holds it: what
/// [`af_layout::FaceUse`] says of it, in a form that crosses to the module
/// that packs it in the browser (DX3) as JSON.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Used {
    /// Each character and its glyph.
    pub glyphs: Vec<(char, u16)>,
    /// The glyphs of the characters a ligature is drawn for, and its glyph.
    pub ligatures: Vec<(Vec<u16>, u16)>,
    /// The kerning of each pair of glyphs drawn side by side.
    pub kerning: Vec<(u16, u16, i32)>,
}

impl Used {
    fn of(face_use: &FaceUse) -> Self {
        Used {
            glyphs: face_use.glyphs.iter().map(|(c, g)| (*c, *g)).collect(),
            ligatures: face_use
                .ligatures
                .iter()
                .map(|(from, to)| (from.clone(), *to))
                .collect(),
            kerning: face_use
                .kerning
                .iter()
                .map(|((a, b), k)| (*a, *b, *k))
                .collect(),
        }
    }

    #[cfg(feature = "pack")]
    fn face_use(&self) -> FaceUse {
        FaceUse {
            glyphs: self.glyphs.iter().copied().collect(),
            ligatures: self.ligatures.iter().cloned().collect(),
            kerning: self
                .kerning
                .iter()
                .map(|(a, b, k)| ((*a, *b), *k))
                .collect(),
            ..FaceUse::default()
        }
    }
}

/// An SVG file without its faces: its text before and after the place
/// in its `<style>` where their `@font-face` rules go, and what each face
/// draws, in the order of [`FaceName::ALL`]. [`pack`] embeds them.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Unpacked {
    pub before: String,
    pub after: String,
    pub faces: [Option<Used>; 5],
}

/// What an export makes, its faces not yet embedded: one SVG, or one in a
/// `.zip` for each argument package (DX6, DX17). The browser's core makes
/// it and a module of its own, loaded on the first export, packs it (DX3);
/// the desktop does both at once.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Export {
    Svg {
        name: String,
        file: Box<Unpacked>,
    },
    Zip {
        name: String,
        files: Vec<(String, Unpacked)>,
    },
    /// The interactive page (X3).
    Html {
        name: String,
        page: Box<page::Page>,
    },
    /// The website kit (X5), a `.zip`.
    Kit {
        name: String,
        kit: Box<kit::Kit>,
    },
}

impl Export {
    /// The file's name: `<case>.svg`, `<case>.zip` or `<case>.html`.
    pub fn name(&self) -> &str {
        match self {
            Export::Svg { name, .. }
            | Export::Zip { name, .. }
            | Export::Html { name, .. }
            | Export::Kit { name, .. } => name,
        }
    }
}

/// A picture drawn (DX1 to DX5): the tree, its `<style>` holding the class
/// rules and their colours only, and what each face draws of it, which
/// [`Picture::unpacked`] and [`pack`] embed.
#[derive(Clone, Debug, PartialEq)]
pub struct Picture {
    pub tree: Element,
    pub faces: [Option<Used>; 5],
}

impl Picture {
    /// The picture as an SVG file without its faces: UTF-8, with its XML
    /// declaration, the faces' rules to go first in its `<style>`.
    pub fn unpacked(&self) -> Unpacked {
        let mut text = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
        self.tree.write(&mut text);
        text.push('\n');
        // The first `<style>` is the picture's own: text and attributes are
        // escaped, so none can hold the tag.
        let at = text.find("<style>").map_or(0, |at| at + "<style>".len());
        let after = text.split_off(at);
        Unpacked {
            before: text,
            after,
            faces: self.faces.clone(),
        }
    }
}

/// The subset of `face` in `fonts` to what `used` draws, renamed, as
/// WOFF2.
///
/// # Errors
///
/// [`Refusal::Face`] when it cannot be subset.
#[cfg(feature = "pack")]
pub(crate) fn woff2_face<'a>(
    face: FaceName,
    used: &Used,
    fonts: &impl Fn(FaceName) -> &'a [u8],
) -> Result<Vec<u8>, Refusal> {
    let (family, style) = naming(face);
    let subset = subset::subset(
        fonts(face),
        &used.face_use(),
        subset::Naming { family, style },
    )
    .map_err(|_| Refusal::Face(face))?;
    Ok(woff2::encode(&subset))
}

/// The `@font-face` rules of `faces`, each the subset of its face in
/// `fonts` to the characters drawn, as WOFF2 in a `data:` URL.
///
/// # Errors
///
/// [`Refusal::Face`] when a face drawn with cannot be subset.
#[cfg(feature = "pack")]
fn font_faces<'a>(
    faces: &[Option<Used>; 5],
    fonts: &impl Fn(FaceName) -> &'a [u8],
) -> Result<String, Refusal> {
    let mut rules = String::new();
    for (face, used) in FaceName::ALL.into_iter().zip(faces) {
        let Some(used) = used else { continue };
        let (family, _) = naming(face);
        let woff2 = woff2_face(face, used, fonts)?;
        let weight = match face.weight() {
            af_layout::Weight::Regular => 400,
            af_layout::Weight::SemiBold => 600,
        };
        // Nothing in it is escaped in XML text, so it goes in as written.
        rules.push_str(&format!(
            "@font-face{{font-family:'{family}';font-style:normal;font-weight:{weight};src:url(data:font/woff2;base64,{}) format('woff2')}}",
            base64(&woff2)
        ));
    }
    Ok(rules)
}

/// The bytes of `file` with its faces, from `fonts`, subset and embedded.
///
/// # Errors
///
/// [`Refusal::Face`] when a face drawn with cannot be subset.
#[cfg(feature = "pack")]
pub fn embed<'a>(
    file: &Unpacked,
    fonts: &impl Fn(FaceName) -> &'a [u8],
) -> Result<Vec<u8>, Refusal> {
    let rules = font_faces(&file.faces, fonts)?;
    let mut out = String::with_capacity(file.before.len() + rules.len() + file.after.len());
    out.push_str(&file.before);
    out.push_str(&rules);
    out.push_str(&file.after);
    Ok(out.into_bytes())
}

/// The bytes of what `export` makes, each file's faces from `fonts` subset
/// and embedded: the `.svg`, or the `.zip` of them.
///
/// # Errors
///
/// As [`embed`].
#[cfg(feature = "pack")]
pub fn pack<'a>(export: &Export, fonts: impl Fn(FaceName) -> &'a [u8]) -> Result<Vec<u8>, Refusal> {
    match export {
        Export::Svg { file, .. } => embed(file, &fonts),
        Export::Zip { files, .. } => {
            let files = files
                .iter()
                .map(|(name, file)| Ok((name.as_str(), embed(file, &fonts)?)))
                .collect::<Result<Vec<_>, Refusal>>()?;
            let entries: Vec<zip::Entry<'_>> = files
                .iter()
                .map(|(name, bytes)| zip::Entry { name, bytes })
                .collect();
            Ok(zip::zip(&entries))
        }
        Export::Html { page, .. } => {
            let faces = font_faces(&page.faces, &fonts)?;
            Ok(page::assemble(page, &faces).into_bytes())
        }
        Export::Kit { kit, .. } => {
            let files = kit::files(kit, &fonts)?;
            let entries: Vec<zip::Entry<'_>> = files
                .iter()
                .map(|(name, bytes)| zip::Entry { name, bytes })
                .collect();
            Ok(zip::zip(&entries))
        }
    }
}

/// The notice an English picture gives of the faces it embeds: what the
/// gallery and the preview write. The application hands in its own words.
pub const NOTICE: &str = "Drawn by Assurance Forge {version}. The faces {sans}, {sansJp} and {mono} in this file are subsets of IBM Plex Sans, IBM Plex Sans JP and IBM Plex Mono, renamed as the licence below asks of a modified version.";

/// What a picture says of the faces it embeds, `notice` with its names
/// filled, then their licence as written.
pub(crate) fn licence(notice: &str) -> String {
    let notice = fill(
        notice,
        &[
            ("version", env!("CARGO_PKG_VERSION")),
            ("sans", SANS),
            ("sansJp", SANS_JP),
            ("mono", MONO),
        ],
    );
    format!("{notice}\n\n{LICENCE}")
}

/// `diagram` as an SVG in `theme` (DX1 to DX5), its faces not yet
/// embedded: the drawing, its title and description from `words`, each
/// node's title from `titles`, `notice` (a template as [`NOTICE`]) and the
/// licence of the faces, then a `<style>` with the class rules and their
/// colours, and what each face draws.
///
/// # Errors
///
/// [`Refusal::Shaping`] when text drawn with a face shapes beyond what a
/// subset of it carries.
pub fn picture(
    engine: &Engine,
    diagram: &Diagram,
    theme: Theme,
    words: &Words<'_>,
    notice: &str,
    titles: impl Fn(&DiagramNode) -> Option<String>,
) -> Result<Picture, Refusal> {
    let faces = faces(engine, diagram)?;
    let mut tree = svg::drawing(diagram, words, titles);
    // After the title and the description.
    tree.children.insert(
        2,
        Content::Element(Element::new("metadata").text(licence(notice))),
    );
    tree.children.insert(
        3,
        Content::Element(Element::new("style").text(svg::style(theme, FAMILIES))),
    );
    Ok(Picture { tree, faces })
}

/// What each face draws of `diagram`, in the order of [`FaceName::ALL`].
///
/// # Errors
///
/// [`Refusal::Shaping`] when text drawn with a face shapes beyond what a
/// subset of it carries.
pub(crate) fn faces(engine: &Engine, diagram: &Diagram) -> Result<[Option<Used>; 5], Refusal> {
    faces_of(engine, &[diagram])
}

/// What each face draws of all of `diagrams`, as [`faces`]: what one file
/// showing them all must carry (the interactive page's views, X4).
pub(crate) fn faces_of(
    engine: &Engine,
    diagrams: &[&Diagram],
) -> Result<[Option<Used>; 5], Refusal> {
    let uses: Vec<af_layout::TextUse> = diagrams
        .iter()
        .map(|diagram| engine.text_use(diagram))
        .collect();
    let mut faces: [Option<Used>; 5] = Default::default();
    for (face, slot) in FaceName::ALL.into_iter().zip(&mut faces) {
        let mut merged = FaceUse::default();
        for used in &uses {
            let face_use = used.face(face);
            if face_use.is_empty() {
                continue;
            }
            if face_use.complex {
                return Err(Refusal::Shaping(face));
            }
            merged.glyphs.extend(&face_use.glyphs);
            merged.ligatures.extend(
                face_use
                    .ligatures
                    .iter()
                    .map(|(from, to)| (from.clone(), *to)),
            );
            merged.kerning.extend(&face_use.kerning);
            merged.missing.extend(&face_use.missing);
        }
        if merged.is_empty() {
            continue;
        }
        *slot = Some(Used::of(&merged));
    }
    Ok(faces)
}

/// A node's title (DX4): its identifier as it is shown (`[Module]G1` where
/// MX22 says), and its name, or its statement when it has no name.
pub fn node_title(node: &af_gsn::view::Node) -> Option<String> {
    let identifier = node.shown_identifier();
    let text = node
        .name
        .as_deref()
        .filter(|name| !name.trim().is_empty())
        .or(node.statement.as_deref())
        .map(str::trim)
        .filter(|text| !text.is_empty());
    let parts: Vec<&str> = [Some(identifier.trim()), text]
        .into_iter()
        .flatten()
        .filter(|part| !part.is_empty())
        .collect();
    (!parts.is_empty()).then(|| parts.join(" "))
}

/// What a picture's description counts (DX4): the goals, strategies and
/// solutions drawn, away elements left out, a shared leaf's copies (#996)
/// counted once, and the goals among them marked undeveloped; in an
/// architecture view (contracts plan CA9), the
/// module symbols and contract symbols.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Counts {
    pub goals: u32,
    pub strategies: u32,
    pub solutions: u32,
    pub undeveloped: u32,
    pub modules: u32,
    pub contracts: u32,
}

pub fn counts(diagram: &Diagram) -> Counts {
    let mut counts = Counts::default();
    // A shared leaf's copies (#996) are one element: counted once, at its
    // first.
    let mut copied = std::collections::HashSet::new();
    let firsts = diagram
        .nodes
        .iter()
        .filter(|node| node.copy_under.is_none() || copied.insert(node.id.as_str()));
    for node in firsts.filter(|node| node.away.is_none()) {
        match node.kind {
            NodeKind::Goal => {
                counts.goals += 1;
                if node
                    .decorators
                    .iter()
                    .any(|decorator| matches!(decorator, Decorator::Undeveloped { .. }))
                {
                    counts.undeveloped += 1;
                }
            }
            NodeKind::Strategy => counts.strategies += 1,
            NodeKind::Solution => counts.solutions += 1,
            NodeKind::Module => counts.modules += 1,
            NodeKind::Contract => counts.contracts += 1,
            _ => {}
        }
    }
    counts
}

/// `template` with each `{name}` of `values` put in, in one pass: a value
/// is not read again for names, and a name `values` does not give is left
/// as written.
pub fn fill(template: &str, values: &[(&str, &str)]) -> String {
    let parts = fill_parts(template, values);
    parts.into_iter().map(|(text, _)| text).collect()
}

/// `template` as [`fill`] fills it, cut where a value begins and ends: each
/// text in turn, with the place in `values` of the one it is.
pub fn fill_parts<'a>(
    template: &'a str,
    values: &[(&str, &'a str)],
) -> Vec<(&'a str, Option<usize>)> {
    let mut out = Vec::new();
    // Where the template's own words not yet in `out` begin, and where the
    // next name is looked for.
    let (mut from, mut at) = (0, 0);
    while let Some(open) = template[at..].find('{').map(|open| at + open) {
        let after = &template[open + 1..];
        let given = after.find('}').and_then(|close| {
            let name = &after[..close];
            let value = values.iter().position(|(each, _)| *each == name)?;
            Some((open + close + 2, value))
        });
        at = open + 1;
        if let Some((end, value)) = given {
            out.push((&template[from..open], None));
            out.push((values[value].1, Some(value)));
            (from, at) = (end, end);
        }
    }
    out.push((&template[from..], None));
    out.retain(|(text, _)| !text.is_empty());
    out
}

/// `name` as the start of a file name that every system takes: without
/// the characters a system forbids, without spaces and dots at its ends,
/// at most 80 characters and 160 bytes of UTF-8 (a file name is 255 bytes
/// on most systems, and an extension and a number may follow), and never a
/// name Windows keeps for a device. `None` when nothing is left.
pub fn file_stem(name: &str) -> Option<String> {
    let cleaned: String = name
        .chars()
        .map(|c| {
            if c.is_control() || matches!(c, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*') {
                ' '
            } else {
                c
            }
        })
        .collect();
    let words: Vec<&str> = cleaned.split_whitespace().collect();
    let mut stem = String::new();
    for c in words.join(" ").chars().take(80) {
        if stem.len() + c.len_utf8() > 160 {
            break;
        }
        stem.push(c);
    }
    stem = stem.trim_matches(|c: char| c == '.' || c == ' ').to_owned();
    if stem.is_empty() {
        return None;
    }
    // Windows reads the name before the first dot, without the spaces that
    // end it, as the device's.
    let before_dot = stem.split('.').next().unwrap_or("");
    let device = before_dot.trim_end().to_ascii_uppercase();
    let numbered = |prefix: &str| {
        device.strip_prefix(prefix).is_some_and(|number| {
            let mut chars = number.chars();
            matches!(
                (chars.next(), chars.next()),
                (Some('0'..='9' | '¹' | '²' | '³'), None)
            )
        })
    };
    let reserved = matches!(
        device.as_str(),
        "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$"
    ) || numbered("COM")
        || numbered("LPT");
    if reserved {
        stem.insert(before_dot.trim_end().len(), '_');
    }
    Some(stem)
}

/// The start of an export's file name, from the case's file name `file`:
/// `brake` for `brake.sacm.xmi`, as the review's report is named beside the
/// case; `diagram` when nothing is left of it.
pub fn case_stem(file: &str) -> String {
    let lower = file.to_ascii_lowercase();
    let stem = [".sacm.xmi", ".sacm.xml", ".xmi", ".sacm", ".xml"]
        .iter()
        .find(|suffix| lower.ends_with(*suffix))
        .map_or(file, |suffix| &file[..file.len() - suffix.len()]);
    file_stem(stem).unwrap_or_else(|| "diagram".to_owned())
}

/// `<stem>.<extension>`, or `<stem> (2).<extension>` and on when `taken`
/// has it already, with names compared as Windows and macOS compare them,
/// regardless of case.
pub fn unique_name<'a>(
    stem: &str,
    extension: &str,
    taken: impl Iterator<Item = &'a str> + Clone,
) -> String {
    let free = |name: &str| {
        !taken
            .clone()
            .any(|each| each.to_lowercase() == name.to_lowercase())
    };
    let mut name = format!("{stem}.{extension}");
    let mut n = 2;
    while !free(&name) {
        name = format!("{stem} ({n}).{extension}");
        n += 1;
    }
    name
}

/// `bytes` in Base64, with padding (RFC 4648).
pub fn base64(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let n = (u32::from(chunk[0]) << 16)
            | (u32::from(*chunk.get(1).unwrap_or(&0)) << 8)
            | u32::from(*chunk.get(2).unwrap_or(&0));
        for i in 0..4 {
            if i <= chunk.len() {
                out.push(ALPHABET[((n >> (18 - 6 * i)) & 63) as usize] as char);
            } else {
                out.push('=');
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{case_stem, file_stem, fill, unique_name};

    #[test]
    fn base64_is_rfc_4648s() {
        use super::base64;
        assert_eq!(base64(b""), "");
        assert_eq!(base64(b"f"), "Zg==");
        assert_eq!(base64(b"fo"), "Zm8=");
        assert_eq!(base64(b"foo"), "Zm9v");
        assert_eq!(base64(b"foob"), "Zm9vYg==");
    }

    #[test]
    fn a_template_is_filled_once_and_unknown_names_stay() {
        let filled = fill(
            "{case}: {module} {other} {",
            &[("case", "A {module}"), ("module", "B")],
        );
        assert_eq!(filled, "A {module}: B {other} {");
        assert_eq!(
            super::fill_parts(
                "{other} of {module}",
                &[("case", "A"), ("module", "B {case}")]
            ),
            [("{other} of ", None), ("B {case}", Some(1))]
        );
    }

    #[test]
    fn a_file_stem_is_one_every_system_takes() {
        assert_eq!(
            file_stem("Brake: system / v2?").as_deref(),
            Some("Brake system v2")
        );
        assert_eq!(file_stem("  ..case..  ").as_deref(), Some("case"));
        assert_eq!(file_stem("con").as_deref(), Some("con_"));
        assert_eq!(file_stem("COM1.case").as_deref(), Some("COM1_.case"));
        assert_eq!(file_stem("lpt9").as_deref(), Some("lpt9_"));
        assert_eq!(file_stem("COM¹").as_deref(), Some("COM¹_"));
        assert_eq!(file_stem("conout$").as_deref(), Some("conout$_"));
        assert_eq!(file_stem("CON .v2").as_deref(), Some("CON_ .v2"));
        assert_eq!(file_stem("COM10").as_deref(), Some("COM10"));
        assert_eq!(file_stem("Console").as_deref(), Some("Console"));
        // Bounded in bytes: 80 characters of four bytes each would be 320.
        let wide = file_stem(&"\u{1F600}".repeat(80)).unwrap_or_default();
        assert_eq!((wide.chars().count(), wide.len()), (40, 160));
        assert_eq!(file_stem("ブレーキ").as_deref(), Some("ブレーキ"));
        assert_eq!(file_stem(" / "), None);
    }

    #[test]
    fn a_case_stem_is_its_file_name_without_the_extension() {
        assert_eq!(case_stem("brake.sacm.xmi"), "brake");
        assert_eq!(case_stem("Brake.XMI"), "Brake");
        assert_eq!(case_stem("notes.txt"), "notes.txt");
        assert_eq!(case_stem(".sacm.xmi"), "diagram");
    }

    #[test]
    fn a_name_taken_is_numbered() {
        let taken = ["Braking.svg", "braking (2).svg"];
        assert_eq!(
            unique_name("Other", "svg", taken.iter().copied()),
            "Other.svg"
        );
        assert_eq!(
            unique_name("BRAKING", "svg", taken.iter().copied()),
            "BRAKING (3).svg"
        );
    }
}
