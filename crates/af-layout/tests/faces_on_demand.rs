//! The Japanese faces on demand (#1124): the web application starts with
//! the Latin and mono faces only, and fetches the two Japanese faces, as
//! WOFF2, once a text needs them. A text is never measured without the face
//! it is drawn with, and once the faces are in the layout is the one the
//! whole faces always gave.

use af_gsn::view::{View, view};
use af_layout::woff2::{Woff2Error, decode};
use af_layout::{Coverage, Engine, FaceName, Font, FontError, Fonts, Style};
use sacm::xmi::{self, Mode, ReadOptions};
use std::collections::BTreeMap;

fn testdata(path: &str) -> Vec<u8> {
    let path = format!("{}/../../testdata/{path}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"))
}

fn sans_regular() -> Vec<u8> {
    testdata("fonts/IBMPlexSans-Regular.ttf")
}

fn sans_semibold() -> Vec<u8> {
    testdata("fonts/IBMPlexSans-SemiBold.ttf")
}

fn mono() -> Vec<u8> {
    testdata("fonts/IBMPlexMono-Regular.ttf")
}

/// The five faces, the Japanese ones as `japanese` names their files.
fn fonts(japanese: [&str; 2]) -> Fonts {
    Fonts::new(
        sans_regular(),
        sans_semibold(),
        testdata(&format!("fonts/{}", japanese[0])),
        testdata(&format!("fonts/{}", japanese[1])),
        mono(),
    )
    .unwrap_or_else(|error| panic!("setup: {error:?}"))
}

const TTF: [&str; 2] = ["AFTestSansJP-Regular.ttf", "AFTestSansJP-SemiBold.ttf"];
/// The same faces as the build makes them (`ui/scripts/woff2.mjs`).
const WOFF2: [&str; 2] = ["AFTestSansJP-Regular.woff2", "AFTestSansJP-SemiBold.woff2"];

/// The Latin and mono faces alone, with nothing known of the Japanese
/// ones: any character the Latin faces lack wants them.
fn latin() -> Fonts {
    Fonts::japanese_later(sans_regular(), sans_semibold(), mono(), None)
        .unwrap_or_else(|error| panic!("setup: {error:?}"))
}

/// What the test's Japanese faces have, as the build says it of DATUM's.
fn coverage() -> Coverage {
    Coverage::of(&[
        (
            FaceName::JapaneseRegular,
            testdata(&format!("fonts/{}", TTF[0])),
        ),
        (
            FaceName::JapaneseSemiBold,
            testdata(&format!("fonts/{}", TTF[1])),
        ),
    ])
    .unwrap_or_else(|error| panic!("setup: {error:?}"))
}

/// The Latin and mono faces alone, as the web application starts: told what
/// the Japanese faces have.
fn covered() -> Fonts {
    Fonts::japanese_later(sans_regular(), sans_semibold(), mono(), Some(coverage()))
        .unwrap_or_else(|error| panic!("setup: {error:?}"))
}

/// The sample's view with `extra` put into its top claim's statement.
fn english_with(extra: &str) -> View {
    let name = "sacm_example_core_argument.sacm.xmi";
    let text = String::from_utf8(testdata(&format!("sacm/{name}")))
        .unwrap_or_else(|error| panic!("setup: {error}"));
    let from = "The braking function is acceptably safe";
    assert!(text.contains(from), "setup: the statement");
    let bytes = text.replacen(
        from,
        &format!("The braking{extra}function is acceptably safe"),
        1,
    );
    match xmi::read(
        bytes.as_bytes(),
        &ReadOptions::default().with_mode(Mode::Strict),
    ) {
        Ok(output) => view(output.document(), "en"),
        Err(error) => panic!("setup: {error:?}"),
    }
}

fn sample_view(name: &str, language: &str) -> View {
    let bytes = testdata(&format!("sacm/{name}"));
    match xmi::read(&bytes, &ReadOptions::default().with_mode(Mode::Strict)) {
        Ok(output) => view(output.document(), language),
        Err(error) => panic!("setup: {name}: {error:?}"),
    }
}

/// The tables of a TrueType file by tag.
fn tables(ttf: &[u8]) -> BTreeMap<[u8; 4], Vec<u8>> {
    let be16 = |at: usize| usize::from(u16::from_be_bytes([ttf[at], ttf[at + 1]]));
    let be32 =
        |at: usize| u32::from_be_bytes([ttf[at], ttf[at + 1], ttf[at + 2], ttf[at + 3]]) as usize;
    (0..be16(4))
        .map(|index| {
            let at = 12 + 16 * index;
            let tag = [ttf[at], ttf[at + 1], ttf[at + 2], ttf[at + 3]];
            let (offset, length) = (be32(at + 8), be32(at + 12));
            (tag, ttf[offset..offset + length].to_vec())
        })
        .collect()
}

/// Whether two TrueType files hold the same tables, byte for byte, but
/// `head`'s checksum adjustment, which is made for the file a table is in.
fn same_tables(want: &[u8], got: &[u8], what: &str) {
    let (want, got) = (tables(want), tables(got));
    assert_eq!(
        want.keys().collect::<Vec<_>>(),
        got.keys().collect::<Vec<_>>(),
        "{what}: its tables"
    );
    for (tag, data) in &want {
        let (mut a, mut b) = (data.clone(), got[tag].clone());
        if tag == b"head" {
            a[8..12].fill(0);
            b[8..12].fill(0);
        }
        assert!(a == b, "{what}: {}", String::from_utf8_lossy(tag));
    }
}

#[test]
fn a_woff2_face_decodes_to_every_table_of_its_truetype_file() {
    for (ttf, woff2) in TTF.iter().zip(WOFF2) {
        let original = testdata(&format!("fonts/{ttf}"));
        let decoded = decode(&testdata(&format!("fonts/{woff2}")))
            .unwrap_or_else(|error| panic!("{woff2}: {error:?}"));
        same_tables(&original, &decoded, woff2);
        // The file it makes sums as a TrueType file does.
        let sum = decoded.chunks(4).fold(0u32, |sum, chunk| {
            let mut word = [0u8; 4];
            word[..chunk.len()].copy_from_slice(chunk);
            sum.wrapping_add(u32::from_be_bytes(word))
        });
        assert_eq!(sum, 0xB1B0_AFBA, "{woff2}: its checksum adjustment");
    }
}

#[test]
fn a_woff2_face_that_does_not_read_is_named() {
    let mut cut = testdata(&format!("fonts/{}", WOFF2[0]));
    cut.truncate(cut.len() / 2);
    assert_eq!(decode(&cut), Err(Woff2Error::Malformed));
    let error = Fonts::new(
        sans_regular(),
        sans_semibold(),
        cut,
        testdata(&format!("fonts/{}", WOFF2[1])),
        mono(),
    )
    .err();
    assert_eq!(
        error,
        Some(FontError {
            face: FaceName::JapaneseRegular
        })
    );
}

#[test]
fn the_woff2_faces_measure_a_japanese_case_as_the_truetype_faces_do() {
    let view = sample_view("gallery-japanese.sacm.xmi", "ja");
    let mut ttf = Engine::new(fonts(TTF), Style::default());
    let mut woff2 = Engine::new(fonts(WOFF2), Style::default());
    let diagram = ttf.layout(&view);
    assert_eq!(woff2.layout(&view), diagram);
    assert!(
        diagram
            .nodes
            .iter()
            .flat_map(|node| &node.text)
            .any(|line| line
                .text
                .chars()
                .any(|c| ('\u{3040}'..='\u{9FFF}').contains(&c))),
        "setup: the sample draws Japanese"
    );
    for text in ["自動運転システムは安全である。", "G自動", "いい。す。"] {
        for font in [Font::Regular, Font::SemiBold, Font::Mono] {
            assert_eq!(
                woff2.measure(text, 14.0, font),
                ttf.measure(text, 14.0, font),
                "{text}"
            );
        }
    }
    // The export's subsets are made from the TrueType file the WOFF2 holds.
    for face in [FaceName::JapaneseRegular, FaceName::JapaneseSemiBold] {
        same_tables(
            ttf.fonts().bytes(face),
            woff2.fonts().bytes(face),
            "the face handed in",
        );
    }
}

#[test]
fn a_japanese_text_is_not_laid_out_before_the_japanese_faces_arrive() {
    let view = sample_view("gallery-japanese.sacm.xmi", "ja");
    let mut whole = Engine::new(fonts(TTF), Style::default());
    let today = whole.layout(&view);
    assert!(!whole.wants_faces());

    let mut engine = Engine::new(latin(), Style::default());
    assert!(!engine.fonts().has(FaceName::JapaneseRegular));
    let _ = engine.layout(&view);
    assert!(
        engine.wants_faces(),
        "a Japanese text wants the Japanese faces"
    );
    // Nothing measured without them is kept: fewer texts than the whole
    // case's, and what is kept measures as it always has (below).
    assert!(engine.cached_texts() < whole.cached_texts());
    engine.measure("自動", 14.0, Font::Regular);
    assert!(engine.wants_faces());

    engine
        .add_japanese(
            testdata(&format!("fonts/{}", WOFF2[0])),
            testdata(&format!("fonts/{}", WOFF2[1])),
        )
        .unwrap_or_else(|error| panic!("{error:?}"));
    assert!(!engine.wants_faces());
    assert_eq!(engine.layout(&view), today, "laid out as it always was");
    assert!(!engine.wants_faces());
}

#[test]
fn a_case_without_japanese_is_laid_out_without_the_japanese_faces_as_with_them() {
    for name in [
        "sacm_example_core_argument.sacm.xmi",
        "gallery-long-text.sacm.xmi",
        "challenges.sacm.xmi",
    ] {
        let view = sample_view(name, "en");
        let mut engine = Engine::new(latin(), Style::default());
        let diagram = engine.layout(&view);
        assert!(!engine.wants_faces(), "{name} wants no Japanese face");
        assert_eq!(
            diagram,
            Engine::new(fonts(TTF), Style::default()).layout(&view),
            "{name}"
        );
        // What it kept measures the same once the faces come.
        engine
            .add_japanese(
                testdata(&format!("fonts/{}", TTF[0])),
                testdata(&format!("fonts/{}", TTF[1])),
            )
            .unwrap_or_else(|error| panic!("{error:?}"));
        assert!(engine.cached_texts() > 0);
        assert_eq!(engine.layout(&view), diagram, "{name}, the faces in");
    }
}

#[test]
fn a_character_no_latin_face_has_wants_the_japanese_faces_whatever_its_script() {
    let engine = Engine::new(latin(), Style::default());
    engine.measure("Safe", 14.0, Font::Regular);
    assert!(!engine.wants_faces());
    // An identifier in mono falls back to the sans before the Japanese face.
    engine.measure("G1 — Ü", 14.0, Font::Mono);
    assert!(!engine.wants_faces());
    // Japanese, and a character neither Latin face has, which the Japanese
    // face might: measured once it is there, never with a face in its place.
    engine.measure("自", 14.0, Font::Regular);
    assert!(engine.wants_faces());
    engine.measure("Safe", 14.0, Font::SemiBold);
    assert!(!engine.wants_faces(), "each measure says its own");
    engine.measure("\u{1F600}", 14.0, Font::Mono);
    assert!(engine.wants_faces());
}

#[test]
fn a_layout_that_wants_the_japanese_faces_keeps_what_was_measured_right() {
    // An English case laid out, then a Japanese one before the faces come,
    // as an edit that adds Japanese text lays out again: the English texts
    // stay measured, so the layout once the faces come is not a cold one.
    let english = sample_view("sacm_example_core_argument.sacm.xmi", "en");
    let japanese = sample_view("gallery-japanese.sacm.xmi", "ja");
    let mut engine = Engine::new(latin(), Style::default());
    let drawn = engine.layout(&english);
    let measured = engine.cached_texts();
    assert!(measured > 0, "setup: the English case keeps its texts");
    let _ = engine.layout(&japanese);
    assert!(engine.wants_faces(), "setup: the Japanese case wants them");
    assert!(
        engine.cached_texts() >= measured,
        "the English texts are kept: {} of {measured}",
        engine.cached_texts()
    );
    assert_eq!(engine.layout(&english), drawn);
    assert!(!engine.wants_faces());
}

#[test]
fn a_character_the_japanese_faces_lack_does_not_want_them() {
    // An emoji, a tab and a zero-width space, which neither Plex Sans nor
    // the Japanese faces have: measured with the Latin face's missing glyph
    // with the Japanese faces in or not, so they are not fetched for them.
    let coverage = coverage();
    for c in ['\u{1F600}', '\t', '\u{200B}'] {
        assert!(
            !coverage.contains(c),
            "setup: the Japanese faces lack {c:?}"
        );
    }
    assert!(coverage.contains('自'), "setup: the Japanese faces have 自");
    let whole = Engine::new(fonts(TTF), Style::default());
    let engine = Engine::new(covered(), Style::default());
    for text in ["Safe \u{1F600}", "a\tb", "zero\u{200B}width"] {
        for font in [Font::Regular, Font::SemiBold, Font::Mono] {
            assert_eq!(
                engine.measure(text, 14.0, font),
                whole.measure(text, 14.0, font),
                "{text:?}"
            );
            assert!(!engine.wants_faces(), "{text:?} wants no Japanese face");
        }
    }
    // A case with them is laid out without the faces as with them.
    let view = english_with(" &#128512;&#9;&#8203; ");
    let mut engine = Engine::new(covered(), Style::default());
    let diagram = engine.layout(&view);
    assert!(!engine.wants_faces(), "the case wants no Japanese face");
    assert_eq!(
        diagram,
        Engine::new(fonts(TTF), Style::default()).layout(&view)
    );
    // A Japanese character still wants them.
    engine.measure("自", 14.0, Font::Regular);
    assert!(engine.wants_faces());
}

#[test]
fn the_coverage_is_the_same_of_the_woff2_files_and_survives_the_page() {
    let woff2 = Coverage::of(&[
        (
            FaceName::JapaneseRegular,
            testdata(&format!("fonts/{}", WOFF2[0])),
        ),
        (
            FaceName::JapaneseSemiBold,
            testdata(&format!("fonts/{}", WOFF2[1])),
        ),
    ])
    .unwrap_or_else(|error| panic!("{error:?}"));
    let ttf = coverage();
    assert_eq!(woff2, ttf);
    assert!(ttf.len() > 100, "setup: a face of many characters");
    assert_eq!(Coverage::from_flat(&ttf.to_flat()), Some(ttf));
    // Not ranges in order: not a coverage.
    assert_eq!(Coverage::from_flat(&[5, 4]), None);
    assert_eq!(Coverage::from_flat(&[1, 4, 5, 6]), None, "touching");
    assert_eq!(Coverage::from_flat(&[1]), None);
    // Past Unicode: not a coverage, and no length overflows.
    assert_eq!(Coverage::from_flat(&[0, 0x11_0000]), None);
    assert_eq!(Coverage::from_flat(&[0x11_0000, u32::MAX]), None);
    let all = Coverage::from_flat(&[0, 0x10_FFFF]).unwrap_or_else(|| panic!("all of Unicode"));
    assert_eq!(all.len(), 0x11_0000);
    assert!(all.contains('\u{10FFFF}'));
}

#[test]
fn the_desktop_s_five_faces_are_all_needed() {
    // Only a shell that asks for the Japanese faces later starts without
    // them (Fonts::japanese_later): the desktop would draw a blank canvas.
    let error = Fonts::new(
        sans_regular(),
        sans_semibold(),
        Vec::new(),
        Vec::new(),
        mono(),
    )
    .err();
    assert_eq!(
        error,
        Some(FontError {
            face: FaceName::JapaneseRegular
        })
    );
}

#[test]
fn a_measure_after_a_layout_does_not_hide_its_want() {
    let view = sample_view("gallery-japanese.sacm.xmi", "ja");
    let mut engine = Engine::new(covered(), Style::default());
    let _ = engine.layout(&view);
    assert!(engine.wants_faces(), "setup: the case wants them");
    // An English measure between the layout and its check.
    assert!(engine.measure("Safe", 14.0, Font::Regular) > 0.0);
    assert!(engine.wants_faces(), "the layout still wants them");
    // The next layout says its own.
    let english = sample_view("sacm_example_core_argument.sacm.xmi", "en");
    let _ = engine.layout(&english);
    assert!(!engine.wants_faces());
}
