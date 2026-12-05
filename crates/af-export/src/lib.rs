//! The diagram as a file to give away (`docs/roadmap/diagram-export.md`):
//! an SVG drawn from the render model, with the measured faces subset to
//! the characters drawn and embedded (X1, DX1 to DX6), and several such
//! files as one `.zip` (DX17).
//!
//! It is pure: it builds for `wasm32-unknown-unknown` and does no I/O. The
//! shells write the bytes where the user chooses. The words it writes into
//! a file, the title and the description, are the interface's, handed in.

pub mod subset;
pub mod woff2;
pub mod zip;

use af_gsn::view::NodeKind;
use af_layout::svg::{self, Content, Element, Families, Theme, Words};
use af_layout::{Decorator, Diagram, DiagramNode, Engine, FaceName};

/// The family each face is embedded as: IBM Plex subset and renamed, since
/// "Plex" is a Reserved Font Name of the SIL Open Font License (DX3).
pub const SANS: &str = "AF Export Sans";
pub const SANS_JP: &str = "AF Export Sans JP";
pub const MONO: &str = "AF Export Mono";

/// The stacks the drawing names, in the order the layout takes a
/// character's face (D6 of the diagram plan).
const FAMILIES: Families<'static> = Families {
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
}

/// The family and style a face is embedded as.
fn naming(face: FaceName) -> (&'static str, &'static str) {
    match face {
        FaceName::SansRegular => (SANS, "Regular"),
        FaceName::SansSemiBold => (SANS, "SemiBold"),
        FaceName::JapaneseRegular => (SANS_JP, "Regular"),
        FaceName::JapaneseSemiBold => (SANS_JP, "SemiBold"),
        FaceName::MonoRegular => (MONO, "Regular"),
    }
}

/// The `@font-face` rules of the faces `diagram` draws with, each the
/// subset of its face to the characters drawn, as WOFF2 in a `data:` URL.
///
/// # Errors
///
/// [`Refusal::Face`] when a face drawn with cannot be subset, and
/// [`Refusal::Shaping`] when its text shapes beyond what a subset carries.
pub fn font_faces(engine: &Engine, diagram: &Diagram) -> Result<String, Refusal> {
    let used = engine.text_use(diagram);
    let mut rules = String::new();
    for face in FaceName::ALL {
        let face_use = used.face(face);
        if face_use.is_empty() {
            continue;
        }
        if face_use.complex {
            return Err(Refusal::Shaping(face));
        }
        let (family, style) = naming(face);
        let subset = subset::subset(
            engine.fonts().bytes(face),
            face_use,
            subset::Naming { family, style },
        )
        .map_err(|_| Refusal::Face(face))?;
        let weight = match face.weight() {
            af_layout::Weight::Regular => 400,
            af_layout::Weight::SemiBold => 600,
        };
        rules.push_str(&format!(
            "@font-face{{font-family:'{family}';font-style:normal;font-weight:{weight};src:url(data:font/woff2;base64,{}) format('woff2')}}",
            base64(&woff2::encode(&subset))
        ));
    }
    Ok(rules)
}

/// The notice an English picture gives of the faces it embeds: what the
/// gallery and the preview write. The application hands in its own words.
pub const NOTICE: &str = "Drawn by Assurance Forge {version}. The faces {sans}, {sansJp} and {mono} in this file are subsets of IBM Plex Sans, IBM Plex Sans JP and IBM Plex Mono, renamed as the licence below asks of a modified version.";

/// What a picture says of the faces it embeds, `notice` with its names
/// filled, then their licence as written.
fn licence(notice: &str) -> String {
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

/// `diagram` as an SVG in `theme` (DX1 to DX5), as a tree: the drawing,
/// its title and description from `words`, each node's title from
/// `titles`, `notice` (a template as [`NOTICE`]) and the licence of the
/// faces, then a `<style>` with the faces it draws with, subset and
/// embedded, and the class rules with their colours. [`write`] makes it a
/// file.
///
/// # Errors
///
/// As [`font_faces`].
pub fn picture(
    engine: &Engine,
    diagram: &Diagram,
    theme: Theme,
    words: &Words<'_>,
    notice: &str,
    titles: impl Fn(&DiagramNode) -> Option<String>,
) -> Result<Element, Refusal> {
    let mut drawing = svg::drawing(diagram, words, titles);
    let style = format!(
        "{}{}",
        font_faces(engine, diagram)?,
        svg::style(theme, FAMILIES)
    );
    // After the title and the description.
    drawing.children.insert(
        2,
        Content::Element(Element::new("metadata").text(licence(notice))),
    );
    drawing
        .children
        .insert(3, Content::Element(Element::new("style").text(style)));
    Ok(drawing)
}

/// A picture as the bytes of an SVG file: UTF-8, with its XML declaration.
pub fn write(picture: &Element) -> Vec<u8> {
    let mut out = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    picture.write(&mut out);
    out.push('\n');
    out.into_bytes()
}

/// A node's title (DX4): its identifier and its name, or its statement
/// when it has no name.
pub fn node_title(node: &af_gsn::view::Node) -> Option<String> {
    let text = node
        .name
        .as_deref()
        .filter(|name| !name.trim().is_empty())
        .or(node.statement.as_deref())
        .map(str::trim)
        .filter(|text| !text.is_empty());
    let parts: Vec<&str> = [Some(node.identifier.trim()), text]
        .into_iter()
        .flatten()
        .filter(|part| !part.is_empty())
        .collect();
    (!parts.is_empty()).then(|| parts.join(" "))
}

/// What a picture's description counts (DX4): the goals, strategies and
/// solutions drawn, away elements left out, and the goals among them
/// marked undeveloped.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Counts {
    pub goals: u32,
    pub strategies: u32,
    pub solutions: u32,
    pub undeveloped: u32,
}

pub fn counts(diagram: &Diagram) -> Counts {
    let mut counts = Counts::default();
    for node in diagram.nodes.iter().filter(|node| node.away.is_none()) {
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
            _ => {}
        }
    }
    counts
}

/// `template` with each `{name}` of `values` put in, in one pass: a value
/// is not read again for names, and a name `values` does not give is left
/// as written.
pub fn fill(template: &str, values: &[(&str, &str)]) -> String {
    let mut out = String::new();
    let mut rest = template;
    while let Some(open) = rest.find('{') {
        out.push_str(&rest[..open]);
        let after = &rest[open + 1..];
        let given = after.find('}').and_then(|close| {
            let name = &after[..close];
            values
                .iter()
                .find(|(each, _)| *each == name)
                .map(|(_, value)| (close, *value))
        });
        match given {
            Some((close, value)) => {
                out.push_str(value);
                rest = &after[close + 1..];
            }
            None => {
                out.push('{');
                rest = after;
            }
        }
    }
    out.push_str(rest);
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
    let device = stem.split('.').next().unwrap_or("").to_ascii_uppercase();
    let reserved = matches!(device.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        || ((device.starts_with("COM") || device.starts_with("LPT"))
            && device.len() == 4
            && device.as_bytes()[3].is_ascii_digit());
    // Windows reads the name before the first dot as the device's.
    if reserved {
        stem.insert(device.len(), '_');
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
    use super::{base64, case_stem, file_stem, fill, unique_name};

    #[test]
    fn base64_is_rfc_4648s() {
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
