//! The Japanese faces on demand (#1124): the web application's core starts
//! with the Latin and mono faces only. A case whose text needs the Japanese
//! faces opens, but its diagram, a pattern's preview and an export of it
//! say they want the faces rather than measure the text without them; once
//! they are handed in, each is what it always was.

use af_api::contract::{
    ExportScope, ExportTheme, ExportWords, FACES_WANTED, OpenResult, SvgExport,
};
use af_api::{Core, FacesWanted};
use af_layout::{FaceName, Fonts, Style};

fn testdata(path: &str) -> Vec<u8> {
    let path = format!("{}/../../testdata/{path}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"))
}

fn fonts(japanese: bool) -> Fonts {
    let sans_regular = testdata("fonts/IBMPlexSans-Regular.ttf");
    let sans_semibold = testdata("fonts/IBMPlexSans-SemiBold.ttf");
    let mono = testdata("fonts/IBMPlexMono-Regular.ttf");
    if japanese {
        Fonts::new(
            sans_regular,
            sans_semibold,
            testdata("fonts/AFTestSansJP-Regular.ttf"),
            testdata("fonts/AFTestSansJP-SemiBold.ttf"),
            mono,
        )
    } else {
        Fonts::japanese_later(sans_regular, sans_semibold, mono, None)
    }
    .unwrap_or_else(|error| panic!("setup: {error:?}"))
}

/// A core that opened `sample`, with the Japanese faces or without them.
fn opened(sample: &str, language: &str, japanese: bool) -> Core {
    let mut core = Core::new(fonts(japanese), Style::default(), language);
    let opened = core.open_watched(&testdata(&format!("sacm/{sample}")), &mut Unwatched);
    assert!(
        matches!(opened, OpenResult::Opened { .. }),
        "setup: {sample} opens"
    );
    core
}

struct Unwatched;

impl af_api::OpenWatch for Unwatched {
    fn phase(&mut self, _: af_api::contract::OpenPhase) {}

    fn cancelled(&mut self) -> bool {
        false
    }
}

/// The WOFF2 faces, as the web application fetches them.
fn add_woff2(core: &mut Core) {
    core.add_japanese(
        testdata("fonts/AFTestSansJP-Regular.woff2"),
        testdata("fonts/AFTestSansJP-SemiBold.woff2"),
    )
    .unwrap_or_else(|error| panic!("{error:?}"));
}

fn svg_request() -> SvgExport {
    SvgExport {
        scope: ExportScope::Shown,
        theme: ExportTheme::Light,
        file: "case.sacm.xmi".to_owned(),
        words: ExportWords {
            case_title: "Case {case}".to_owned(),
            module_title: "Module {module} of {case}".to_owned(),
            description: "{goals} goals".to_owned(),
            unnamed_case: "Unnamed case".to_owned(),
            unnamed_module: "Unnamed module".to_owned(),
            case_architecture_title: "Architecture of {case}".to_owned(),
            module_architecture_title: "Architecture of {module} of {case}".to_owned(),
            architecture_description: "{modules} modules".to_owned(),
            notice: "Drawn by {version}: {sans}, {sansJp}, {mono}.".to_owned(),
            fragment_title: "{title}, part {fragment}".to_owned(),
            separator: " + ".to_owned(),
        },
        split: None,
    }
}

#[test]
fn a_japanese_case_opens_and_its_diagram_waits_for_the_japanese_faces() {
    let whole = opened("gallery-japanese.sacm.xmi", "ja", true)
        .diagram()
        .unwrap_or_else(|| panic!("setup: a diagram"));

    let mut core = opened("gallery-japanese.sacm.xmi", "ja", false);
    assert!(!core.has_face(FaceName::JapaneseRegular));
    assert!(core.is_open(), "the case is open");
    assert_eq!(core.laid_out().err(), Some(FacesWanted));
    assert!(core.diagram().is_none(), "no diagram measured without them");
    // Asked again, it still wants them: nothing was kept.
    assert_eq!(core.laid_out().err(), Some(FacesWanted));
    assert_eq!(
        core.export_svg(&svg_request()).err(),
        Some(FACES_WANTED),
        "nor an export"
    );

    add_woff2(&mut core);
    assert!(core.has_face(FaceName::JapaneseSemiBold));
    let diagram = core
        .diagram()
        .unwrap_or_else(|| panic!("laid out once the faces are in"));
    assert_eq!(diagram.diagram, whole.diagram, "as it always was");
    assert_eq!(diagram.revision, whole.revision);
    assert!(core.export_svg(&svg_request()).is_ok());
}

#[test]
fn an_english_case_is_drawn_without_the_japanese_faces_and_the_same_once_they_come() {
    let whole = opened("sacm_example_core_argument.sacm.xmi", "en", true)
        .diagram()
        .unwrap_or_else(|| panic!("setup: a diagram"));
    let mut core = opened("sacm_example_core_argument.sacm.xmi", "en", false);
    let before = core
        .diagram()
        .unwrap_or_else(|| panic!("an English case needs no Japanese face"));
    assert_eq!(before.diagram, whole.diagram);
    assert!(core.export_svg(&svg_request()).is_ok());

    add_woff2(&mut core);
    let after = core.diagram().unwrap_or_else(|| panic!("a diagram"));
    // Not laid out again: the same layout, the same diagram.
    assert_eq!(after.layout, before.layout);
    assert_eq!(after.diagram, before.diagram);
}

#[test]
fn japanese_faces_that_cannot_be_read_are_named_and_leave_the_core_as_it_was() {
    let mut core = opened("gallery-japanese.sacm.xmi", "ja", false);
    let refused = core.add_japanese(
        b"not a font".to_vec(),
        testdata("fonts/AFTestSansJP-SemiBold.woff2"),
    );
    assert_eq!(
        refused.err().map(|error| error.face),
        Some(FaceName::JapaneseRegular)
    );
    assert!(!core.has_face(FaceName::JapaneseSemiBold));
    assert_eq!(core.laid_out().err(), Some(FacesWanted));
}

#[test]
fn a_diagram_known_to_want_the_japanese_faces_is_not_laid_out_again_until_they_come() {
    // The open lays the diagram out once and learns it wants the faces; the
    // page's ask after it, and every ask until the faces come, answers so
    // without laying it out again.
    let mut core = opened("gallery-japanese.sacm.xmi", "ja", false);
    assert_eq!(core.laid_out().err(), Some(FacesWanted));
    let learnt = core.layouts_run();
    assert!(learnt >= 1, "setup: laid out to learn it");
    for _ in 0..3 {
        assert_eq!(core.laid_out().err(), Some(FacesWanted));
    }
    assert!(core.diagram().is_none());
    assert_eq!(core.layouts_run(), learnt, "not laid out again");

    // What it lays out changing lays it out again: the text may have gone.
    let mut style = Style::default();
    style.text_size += 1.0;
    core.set_style(style);
    assert_eq!(core.laid_out().err(), Some(FacesWanted));
    assert_eq!(core.layouts_run(), learnt + 1);
    assert_eq!(core.laid_out().err(), Some(FacesWanted));
    assert_eq!(core.layouts_run(), learnt + 1);

    // The faces coming lay it out, once.
    add_woff2(&mut core);
    assert!(core.diagram().is_some());
    assert!(core.diagram().is_some());
    assert_eq!(core.layouts_run(), learnt + 2);
}
