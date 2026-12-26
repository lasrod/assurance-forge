//! An open's phases and its Cancel (RS7 to RS9 of
//! `docs/roadmap/responsiveness.md`): `open_watched` tells its watch each
//! phase as it starts, reading the file, checking the case and laying out
//! the diagram, and asks it between them, as a long layout goes, and after
//! the last, whether the user cancelled; a cancelled open is refused with AF-OPEN-004 and leaves
//! nothing open. The problem list is not made by the open (RS7).

use af_api::contract::{OPEN_CANCELLED, OpenPhase, OpenResult};
use af_api::{Core, OpenWatch};
use af_layout::{Fonts, Style};

fn testdata(path: &str) -> Vec<u8> {
    let path = format!("{}/../../testdata/{path}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"))
}

fn fonts() -> Fonts {
    Fonts::new(
        testdata("fonts/IBMPlexSans-Regular.ttf"),
        testdata("fonts/IBMPlexSans-SemiBold.ttf"),
        testdata("fonts/AFTestSansJP-Regular.ttf"),
        testdata("fonts/AFTestSansJP-SemiBold.ttf"),
        testdata("fonts/IBMPlexMono-Regular.ttf"),
    )
    .unwrap_or_else(|error| panic!("setup: {error:?}"))
}

fn sample() -> Vec<u8> {
    testdata("sacm/sacm_example_core_argument.sacm.xmi")
}

/// What an open told its watch, in order, and the user's Cancel as the
/// open meets it: cancelled from the `cancel_at`-th question on (counted
/// from 1), or never.
#[derive(Default)]
struct Watched {
    told: Vec<String>,
    asked: usize,
    cancel_at: Option<usize>,
}

impl OpenWatch for Watched {
    fn phase(&mut self, phase: OpenPhase) {
        self.told.push(phase.code().to_owned());
    }

    fn cancelled(&mut self) -> bool {
        self.asked += 1;
        let cancelled = self.cancel_at.is_some_and(|at| self.asked >= at);
        self.told.push(format!("asked:{cancelled}"));
        cancelled
    }
}

const READING: &str = "AF-OPEN-001";
const CHECKING: &str = "AF-OPEN-002";
const LAYING_OUT: &str = "AF-OPEN-003";

#[test]
fn the_phases_are_told_in_order_and_cancel_is_asked_between_them_and_after() {
    let mut core = Core::new(fonts(), Style::default(), "en");
    let mut watch = Watched::default();
    let opened = core.open_watched(&sample(), &mut watch);
    assert!(
        matches!(opened, OpenResult::Opened { nodes: 8, .. }),
        "{opened:?}"
    );
    assert_eq!(
        watch.told,
        [
            READING,
            "asked:false",
            CHECKING,
            "asked:false",
            LAYING_OUT,
            "asked:false"
        ]
    );
    // The codes are the phases' as they cross to the page.
    assert_eq!(
        serde_json::to_value(OpenPhase::LayingOut).ok(),
        Some(serde_json::json!(LAYING_OUT))
    );
    assert_eq!(OpenPhase::COUNT, 3);
}

#[test]
fn the_watched_open_answers_as_the_open_does_and_its_diagram_is_the_same() {
    let mut watched = Core::new(fonts(), Style::default(), "en");
    let mut plain = Core::new(fonts(), Style::default(), "en");
    let opened = watched.open_watched(&sample(), &mut Watched::default());
    assert_eq!(opened, plain.open(&sample()));
    assert_eq!(watched.diagram(), plain.diagram());
    assert_eq!(watched.problems(), plain.problems());
}

#[test]
fn without_the_fonts_there_is_nothing_to_lay_out() {
    // The desktop's file named on its command line opens before the page
    // has loaded the fonts: it is laid out when the diagram is asked for.
    let mut core = Core::without_fonts(Style::default(), "en");
    let mut watch = Watched::default();
    let opened = core.open_watched(&sample(), &mut watch);
    assert!(matches!(opened, OpenResult::Opened { .. }), "{opened:?}");
    assert_eq!(
        watch.told,
        [
            READING,
            "asked:false",
            CHECKING,
            "asked:false",
            "asked:false"
        ]
    );
    assert!(core.diagram().is_none());
}

#[test]
fn a_refused_file_ends_in_its_first_phase() {
    let mut core = Core::new(fonts(), Style::default(), "en");
    let mut watch = Watched::default();
    let opened = core.open_watched(b"<not sacm", &mut watch);
    let OpenResult::Refused(refusal) = opened else {
        panic!("opened: {opened:?}");
    };
    assert_ne!(refusal.code, OPEN_CANCELLED);
    assert_eq!(watch.told, [READING]);
}

#[test]
fn an_open_cancelled_at_any_phase_is_refused_and_leaves_nothing_open() {
    // A case open before, which the user gave up by opening another: after
    // the Cancel nothing is open, as after a refused file (RS8).
    for cancel_at in 1..=3 {
        let mut core = Core::new(fonts(), Style::default(), "en");
        assert!(matches!(core.open(&sample()), OpenResult::Opened { .. }));
        let before = core.revision();
        let mut watch = Watched {
            cancel_at: Some(cancel_at),
            ..Watched::default()
        };
        let opened = core.open_watched(&sample(), &mut watch);
        let OpenResult::Refused(refusal) = opened else {
            panic!("cancelled at {cancel_at}: opened {opened:?}");
        };
        assert_eq!(refusal.code, OPEN_CANCELLED, "cancelled at {cancel_at}");
        assert_eq!(refusal.line, None);
        // No phase starts after the Cancel is seen.
        let expected: &[&str] = match cancel_at {
            1 => &[READING, "asked:true"],
            2 => &[READING, "asked:false", CHECKING, "asked:true"],
            _ => &[
                READING,
                "asked:false",
                CHECKING,
                "asked:false",
                LAYING_OUT,
                "asked:true",
            ],
        };
        assert_eq!(watch.told, expected, "cancelled at {cancel_at}");
        assert!(core.diagram().is_none(), "cancelled at {cancel_at}");
        assert!(core.outline().is_none(), "cancelled at {cancel_at}");
        assert!(core.problems().is_none(), "cancelled at {cancel_at}");
        assert!(core.counts().is_none(), "cancelled at {cancel_at}");
        // A revision of its own, as a refused file has: an answer of the
        // case before is not taken for one after.
        assert!(core.revision() > before);
        // And the next open opens.
        let again = core.open_watched(&sample(), &mut Watched::default());
        assert!(matches!(again, OpenResult::Opened { .. }), "{again:?}");
        assert!(core.diagram().is_some());
    }
}

/// A case that is slow to lay out for its words, and one for its lines: a
/// Cancel is seen while the diagram is laid out, not only once it is (#1681).
#[test]
fn a_cancel_ends_a_long_layout_as_it_goes() {
    let element = |kind: &str, id: &str, rest: &str, text: &str| {
        format!(
            r#"<argumentElement xmi:type="sacm:{kind}" xmi:id="{id}"{rest}><name content="{id}"/>{text}</argumentElement>"#
        )
    };
    let case = |body: String| {
        format!(
            r#"<?xml version="1.0" encoding="UTF-8"?><sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case"><name content="C"/><argumentPackage xmi:id="p"><name content="P"/>{body}</argumentPackage></sacm:AssuranceCasePackage>"#
        )
    };
    let word = format!(
        r#"<description xmi:id="d"><content><value lang="en" content="{}"/></content></description>"#,
        "b".repeat(4_000_000)
    );
    let words = case(element("Claim", "g", "", &word));
    // Each goal under every one before it.
    let goals = 60;
    let mut dense = String::new();
    for goal in 0..goals {
        dense += &element("Claim", &format!("g{goal}"), "", "");
        if goal > 0 {
            let under: Vec<String> = (0..goal).map(|at| format!("g{at}")).collect();
            for (at, target) in under.iter().enumerate() {
                let ends = format!(r#" source="g{goal}" target="{target}""#);
                dense += &element("AssertedInference", &format!("i{goal}_{at}"), &ends, "");
            }
        }
    }
    for (name, bytes) in [("words", words), ("lines", case(dense))] {
        let mut core = Core::new(fonts(), Style::default(), "en");
        // Two questions are asked before the layout and one after it: the
        // fifth is asked only if the layout asks.
        let mut watch = Watched {
            cancel_at: Some(5),
            ..Watched::default()
        };
        let opened = core.open_watched(bytes.as_bytes(), &mut watch);
        let OpenResult::Refused(refusal) = opened else {
            panic!("{name}: opened {opened:?}");
        };
        assert_eq!(refusal.code, OPEN_CANCELLED, "{name}: {refusal:?}");
        assert_eq!(watch.asked, 5, "{name}: asked no more once told");
        assert!(core.counts().is_none(), "{name}");
    }
}
