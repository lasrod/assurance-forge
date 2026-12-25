//! The website kit (X5 of `docs/roadmap/diagram-export.md`): the diagram
//! for a documentation site, as files a site serves beside its pages, with
//! no inline script or style (DX14), in one `.zip` (DX17):
//!
//! - `af-diagram-1.js`, the viewer as an ES module that defines the
//!   `<af-diagram>` element (DX12), named by its major version (DX22);
//! - `af-diagram-1.css`, its style, which it fetches beside itself and
//!   adopts in each element's shadow root: the colours as `--af-*` custom
//!   properties on the element, light and dark (DX20), the drawing's class
//!   rules and the viewer's;
//! - `<case>.diagram.json`, the data of the interactive page (DX22), naming
//!   the faces it is drawn with;
//! - the faces, subset to the characters every view draws and renamed as
//!   the page's are (DX3), each a WOFF2 file the viewer loads beside itself,
//!   and `OFL.txt`, their licence;
//! - `<case>.svg`, the diagram shown as a picture, light, for where scripts
//!   cannot run;
//! - `index.html`, a preview, which carries the kit's own policy, and says
//!   how to open it where the viewer cannot run, as from disk (#1226);
//! - `README.txt`, the interface's words with each system's snippet, and
//!   `layouts/shortcodes/af-diagram.html`, Hugo's shortcode (DX18 a).
//!
//! The viewer and the README are the interface's, handed in; nothing here
//! draws but `af-layout`.

use af_layout::svg::{self, Families, Theme, Words};
use af_layout::{Engine, FaceName};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::page::{self, Reading, Shown, Viewer};
use crate::{Refusal, Unpacked, Used};

/// The viewer's file: its major version in its name, as the data's (DX22).
pub const SCRIPT: &str = "af-diagram-1.js";
/// The viewer's style, beside it.
pub const STYLE: &str = "af-diagram-1.css";
pub const README: &str = "README.txt";
pub const INDEX: &str = "index.html";
/// The faces' licence (the SIL Open Font License, condition 2).
pub const LICENCE: &str = "OFL.txt";
/// Hugo's shortcode, where Hugo looks for it (DX18 a).
pub const SHORTCODE: &str = "layouts/shortcodes/af-diagram.html";
#[cfg(feature = "pack")]
const SHORTCODE_TEXT: &str = include_str!("../kit/af-diagram.html");

/// The families the kit's drawing names: custom properties each element
/// sets to the faces of its own data, so two diagrams on one page, each
/// with its own subsets, draw each with its own.
const FAMILIES: Families<'static> = Families {
    sans: "var(--afv-sans)",
    mono: "var(--afv-mono)",
};

/// What the preview says in the diagram's place until the viewer runs: a
/// page opened from disk cannot load it (#1226), nor one whose reader has
/// turned scripts off. The interface's words.
#[derive(Clone, Copy, Debug)]
pub struct Unopened<'a> {
    /// Why no diagram is shown.
    pub why: &'a str,
    /// How to see it on this computer, with the command after it.
    pub serve: &'a str,
    pub command: &'a str,
    /// What to open once the command runs.
    pub open: &'a str,
    /// The export to open from disk or send instead.
    pub instead: &'a str,
}

/// A kit without its faces: what [`files`] writes once they are subset.
/// It crosses to the browser's export module as JSON, as a page does (DX3).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Kit {
    /// The case's file name without its extension, which names the data,
    /// the picture and the faces.
    pub stem: String,
    /// The data, as JSON.
    pub data: String,
    pub script: String,
    pub style: String,
    /// `<stem>.svg`, the diagram shown.
    pub picture: Unpacked,
    pub index: String,
    pub readme: String,
    /// What the kit says of the faces it carries, then their licence.
    pub licence: String,
    /// What each face draws of every view, in the order of
    /// [`FaceName::ALL`].
    pub faces: [Option<Used>; 5],
}

/// The family code the data names a face by, and its weight.
fn family(face: FaceName) -> (&'static str, u16) {
    match face {
        FaceName::SansRegular => ("sans", 400),
        FaceName::SansSemiBold => ("sans", 600),
        FaceName::JapaneseRegular => ("sansJp", 400),
        FaceName::JapaneseSemiBold => ("sansJp", 600),
        FaceName::MonoRegular => ("mono", 400),
    }
}

/// The file of `face` in a kit of `stem`: `<stem>.sans.woff2`,
/// `<stem>.sans-semibold.woff2`, and so on.
pub fn font_file(stem: &str, face: FaceName) -> String {
    let name = match face {
        FaceName::SansRegular => "sans",
        FaceName::SansSemiBold => "sans-semibold",
        FaceName::JapaneseRegular => "sans-jp",
        FaceName::JapaneseSemiBold => "sans-jp-semibold",
        FaceName::MonoRegular => "mono",
    };
    format!("{stem}.{name}.woff2")
}

/// The data's file in a kit of `stem`.
pub fn data_file(stem: &str) -> String {
    format!("{stem}.diagram.json")
}

/// `name` as one segment of a relative URL: every byte but the unreserved
/// ones (RFC 3986) percent-encoded, so a `#`, a `?`, a space or a letter
/// beyond ASCII in a case's name reaches the file.
pub fn url_segment(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    for byte in name.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~') {
            out.push(char::from(byte));
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

/// The kit's style: the colours on the element, the reader's light or dark
/// unless its `theme` chooses (DX12), the system's under `forced-colors`;
/// the drawing's class rules, the families its element sets; then
/// `viewer`'s.
pub fn style(viewer: &str) -> String {
    let mut style = page::themed_colours(":host", ":host([theme])", |theme| {
        format!(":host([theme={theme}])")
    });
    style.push_str(&svg::style(Theme::Light, FAMILIES));
    style.push_str(viewer);
    style
}

/// The preview: the element on a page of its own, under the policy the kit
/// needs and no more (DX14): its own script, its data and its faces, from
/// where it is served. A browser loads neither the module nor the data for
/// a page opened from disk, so the element is never defined there, and its
/// own content is shown: `unopened`, plain HTML, since the policy allows no
/// style. Where the viewer loads, its shadow root has no slot, so nothing of
/// that content is drawn or read; `blocking="render"` keeps the page from
/// being drawn before then. Firefox does not know it, and draws the text
/// until the viewer runs: for a frame or two from this computer, longer over
/// a slow connection.
pub fn index(title: &str, language: &str, stem: &str, unopened: &Unopened<'_>) -> String {
    format!(
        "<!DOCTYPE html>\n<html lang=\"{lang}\">\n<head>\n<meta charset=\"utf-8\">\n\
         <meta http-equiv=\"Content-Security-Policy\" content=\"default-src 'none'; script-src 'self'; connect-src 'self'; font-src 'self'\">\n\
         <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n\
         <meta name=\"generator\" content=\"Assurance Forge {version}\">\n\
         <title>{title}</title>\n\
         <script type=\"module\" blocking=\"render\" src=\"{SCRIPT}\"></script>\n</head>\n<body>\n\
         <af-diagram id=\"case\" src=\"{src}\">\n\
         <p>{why}</p>\n<p>{serve}</p>\n<pre><code>{command}</code></pre>\n<p>{open}</p>\n<p>{instead}</p>\n\
         </af-diagram>\n</body>\n</html>\n",
        lang = page::escape(language),
        version = env!("CARGO_PKG_VERSION"),
        title = page::escape(title),
        src = page::escape(&url_segment(&data_file(stem))),
        why = page::escape(unopened.why),
        serve = page::escape(unopened.serve),
        command = page::escape(unopened.command),
        open = page::escape(unopened.open),
        instead = page::escape(unopened.instead),
    )
}

/// The kit of `main`, its faces not yet embedded: the data of the
/// interactive page ([`page::data`]) with the faces it names, `modules`
/// and what else `reading` chooses as there; the viewer handed in, its
/// style after the colours and the drawing's rules; `<stem>.svg` of
/// `main`, light; the preview, which says `unopened` where the viewer
/// cannot run; `readme`, with `{title}`, `{stem}`,
/// `{data}` (the data's file as a URL), `{script}` and `{version}` filled;
/// and `notice` (a template as [`crate::NOTICE`]) with the faces' licence.
///
/// # Errors
///
/// [`Refusal::Shaping`] as [`crate::picture`].
#[allow(clippy::too_many_arguments)]
pub fn kit(
    engine: &Engine,
    main: &Shown<'_>,
    modules: &[Shown<'_>],
    language: &str,
    notice: &str,
    viewer: &Viewer,
    reading: &Reading,
    stem: &str,
    readme: &str,
    unopened: &Unopened<'_>,
) -> Result<Kit, Refusal> {
    let shown: Vec<&Shown<'_>> = std::iter::once(main).chain(modules).collect();
    let pieces = page::legend(engine, &shown);
    let faces = crate::faces_of(
        engine,
        &shown
            .iter()
            .map(|each| each.diagram)
            .chain(pieces.iter().map(|piece| &piece.diagram))
            .collect::<Vec<_>>(),
    )?;
    let drawings = page::drawings(&shown, language, reading.texts.as_deref());
    let mut data = page::data(main, modules, &drawings, language, reading);
    // The legend (#1320): the symbols the views draw.
    if let Value::Object(data) = &mut data
        && !pieces.is_empty()
    {
        data.insert("legend".into(), page::legend_data(&pieces, language));
    }
    // The faces it is drawn with, each a file beside the viewer (DX12).
    let fonts: Vec<Value> = FaceName::ALL
        .into_iter()
        .zip(&faces)
        .filter(|(_, used)| used.is_some())
        .map(|(face, _)| {
            let (family, weight) = family(face);
            json!({ "family": family, "weight": weight, "file": font_file(stem, face) })
        })
        .collect();
    if let Value::Object(data) = &mut data {
        data.insert("fonts".into(), Value::Array(fonts));
    }
    let titles = |drawn: &af_layout::DiagramNode| {
        main.view
            .nodes
            .iter()
            .find(|node| node.id == drawn.id)
            .and_then(crate::node_title)
    };
    let picture = crate::picture(
        engine,
        main.diagram,
        Theme::Light,
        &Words {
            title: main.title,
            description: main.description,
            language,
            texts: reading.texts.as_deref(),
        },
        notice,
        titles,
    )?;
    let readme = crate::fill(
        readme,
        &[
            ("title", main.title),
            ("stem", stem),
            ("data", &url_segment(&data_file(stem))),
            ("script", SCRIPT),
            ("version", env!("CARGO_PKG_VERSION")),
        ],
    );
    Ok(Kit {
        stem: stem.to_owned(),
        data: data.to_string(),
        script: viewer.script.clone(),
        style: style(&viewer.style),
        picture: picture.unpacked(),
        index: index(main.title, language, stem, unopened),
        readme,
        licence: crate::licence(notice),
        faces,
    })
}

/// The kit's files, its faces from `fonts` subset, in the order the
/// `.zip` holds them: the README and the preview first.
///
/// # Errors
///
/// [`Refusal::Face`] when a face drawn with cannot be subset.
#[cfg(feature = "pack")]
pub fn files<'a>(
    kit: &Kit,
    fonts: &impl Fn(FaceName) -> &'a [u8],
) -> Result<Vec<(String, Vec<u8>)>, Refusal> {
    let mut files = vec![
        (README.to_owned(), kit.readme.clone().into_bytes()),
        (INDEX.to_owned(), kit.index.clone().into_bytes()),
        (SCRIPT.to_owned(), kit.script.clone().into_bytes()),
        (STYLE.to_owned(), kit.style.clone().into_bytes()),
        (data_file(&kit.stem), kit.data.clone().into_bytes()),
        (
            format!("{}.svg", kit.stem),
            crate::embed(&kit.picture, fonts)?,
        ),
    ];
    for (face, used) in FaceName::ALL.into_iter().zip(&kit.faces) {
        let Some(used) = used else { continue };
        files.push((
            font_file(&kit.stem, face),
            crate::woff2_face(face, used, fonts)?,
        ));
    }
    files.push((LICENCE.to_owned(), kit.licence.clone().into_bytes()));
    files.push((SHORTCODE.to_owned(), SHORTCODE_TEXT.as_bytes().to_vec()));
    Ok(files)
}

#[cfg(test)]
mod tests {
    use super::{font_file, url_segment};
    use af_layout::FaceName;

    #[test]
    fn a_name_is_one_segment_of_a_url() {
        assert_eq!(
            url_segment("brake_v2.diagram.json"),
            "brake_v2.diagram.json"
        );
        assert_eq!(url_segment("a b#c?d/e"), "a%20b%23c%3Fd%2Fe");
        assert_eq!(url_segment("ブ"), "%E3%83%96");
    }

    #[test]
    fn each_face_is_a_file_of_its_own() {
        let names: Vec<String> = FaceName::ALL
            .into_iter()
            .map(|face| font_file("brake", face))
            .collect();
        let mut unique = names.clone();
        unique.sort();
        unique.dedup();
        assert_eq!(unique.len(), names.len());
        assert!(
            names
                .iter()
                .all(|name| name.starts_with("brake.") && name.ends_with(".woff2"))
        );
    }
}
