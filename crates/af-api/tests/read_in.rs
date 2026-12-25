//! The language a case is read in (#1690), apart from the interface's: one
//! choice of its two, which the diagram, the outline, the details, the
//! registers and an export follow, at the same revision and with nothing to
//! undo; where it starts as a case opens (#1454); and what stays as it was
//! for an agent, whichever language the user reads.

use af_agent::{ElementRequest, PacketRequest, Request, TreeRequest};
use af_api::contract::{
    EditResult, ExportScope, ExportTheme, ExportWords, OpenResult, PacketResult, SvgExport,
    TextField,
};
use af_api::{AgentContext, Core};
use af_layout::{Fonts, Style};
use serde_json::Value;

const AT: f64 = 1_764_000_000_000.0;
const ENGLISH: &str = "The vehicle is safe to operate.";
const JAPANESE: &str = "車両は安全に運用できる。";
const BOTH: &str = "oasc-ja.sacm.xmi";

/// A case of one Goal, held in English alone.
const ENGLISH_CASE: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name lang="en" content="Case"/>
  <argumentPackage xmi:id="p"><name lang="en" content="P"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G1">
      <name lang="en" content="Safe"/>
      <description xmi:id="d1"><content><value lang="en" content="The system is safe"/></content></description>
    </argumentElement>
  </argumentPackage>
</sacm:AssuranceCasePackage>"#;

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

fn opened(bytes: &[u8], interface: &str) -> Core {
    let mut core = Core::new(fonts(), Style::default(), interface);
    assert!(
        matches!(core.open(bytes), OpenResult::Opened { .. }),
        "setup"
    );
    core
}

fn sample(name: &str, interface: &str) -> Core {
    opened(&testdata(&format!("sacm/{name}")), interface)
}

/// Each of the page's views quotes the Goal `id` as `statement`: the
/// diagram's lines, the outline's row and the details.
#[track_caller]
fn quotes(core: &mut Core, id: &str, statement: &str) {
    let close = |text: &str| text.replace(' ', "");
    let at = core.diagram().unwrap_or_else(|| panic!("a diagram"));
    let node = at
        .diagram
        .nodes
        .iter()
        .find(|node| node.id == id)
        .unwrap_or_else(|| panic!("{id} drawn"));
    let drawn = node
        .text
        .iter()
        .map(|line| line.text.as_str())
        .collect::<String>();
    assert!(close(&drawn).contains(&close(statement)), "{drawn}");
    let row = core
        .outline()
        .and_then(|outline| outline.rows.into_iter().find(|row| row.id == id))
        .and_then(|row| row.statement);
    assert_eq!(row.as_deref(), Some(statement), "the outline");
    let details = core.element(id).and_then(|element| element.statement);
    assert_eq!(details.as_deref(), Some(statement), "the details");
}

fn reads(core: &Core) -> String {
    core.edit_languages()
        .unwrap_or_else(|| panic!("open"))
        .reads
}

fn answer(core: &mut Core, request: Request) -> Value {
    let context = AgentContext {
        answerer: "file-1",
        case: BOTH,
        client: Some("Claude Code"),
        session: "s1",
        at: AT,
        mode: af_agent::modes::FILE,
    };
    core.answer(request, context)
        .unwrap_or_else(|refusal| panic!("{refusal:?}"))
        .to_value()
}

/// What an agent is told of G4 and round it, and of the case.
fn told(core: &mut Core) -> [Value; 5] {
    let node = "G4".to_owned();
    [
        Request::CaseOverview,
        Request::Element(ElementRequest { id: node.clone() }),
        Request::ArgumentTree(TreeRequest {
            from: Some(node.clone()),
            depth: Some(1),
            limit: None,
            cursor: None,
        }),
        Request::ReviewPacket(PacketRequest {
            node,
            intent: None,
            pass: None,
            passes_only: None,
        }),
        Request::Problems(af_agent::ProblemsRequest::default()),
    ]
    .map(|request| answer(core, request))
}

fn svg(core: &mut Core) -> String {
    let request = SvgExport {
        scope: ExportScope::Shown,
        theme: ExportTheme::Light,
        file: "case.svg".to_owned(),
        words: ExportWords {
            case_title: "Case {case}".to_owned(),
            module_title: "Module {module} of {case}".to_owned(),
            description: "{goals} {strategies} {solutions} {undeveloped}".to_owned(),
            unnamed_case: "Unnamed case".to_owned(),
            unnamed_module: "Unnamed module".to_owned(),
            case_architecture_title: "Architecture of {case}".to_owned(),
            module_architecture_title: "Architecture of {module} of {case}".to_owned(),
            architecture_description: "{modules} {contracts}".to_owned(),
            notice: "{version} {sans} {sansJp} {mono}".to_owned(),
            fragment_title: "{title} {fragment}".to_owned(),
            separator: " + ".to_owned(),
        },
        split: None,
    };
    let export = core
        .export_svg(&request)
        .unwrap_or_else(|code| panic!("{code}"));
    let bytes = af_export::pack(&export, |face| core.font_bytes(face).unwrap_or_default())
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    String::from_utf8(bytes).unwrap_or_else(|error| panic!("{error}"))
}

#[test]
fn every_view_reads_the_case_in_the_language_chosen() {
    let mut core = sample(BOTH, "en");
    assert_eq!(reads(&core), "en");
    quotes(&mut core, "G4", ENGLISH);
    let before = core.diagram().unwrap_or_else(|| panic!("a diagram"));

    assert!(core.read_in("ja"));
    assert_eq!(reads(&core), "ja");
    quotes(&mut core, "G4", JAPANESE);
    let after = core.diagram().unwrap_or_else(|| panic!("a diagram"));
    // A new layout of the same revision: nothing is edited or to be undone.
    assert_eq!(after.revision, before.revision);
    assert!(after.layout > before.layout);
    assert!(!core.history().can_undo);
    // The interface keeps its own language.
    assert_eq!(core.language(), "en");

    // Asked again it is no change, and the diagram is not laid out again.
    assert!(!core.read_in("ja"));
    assert_eq!(
        core.diagram().map(|at| at.layout),
        Some(after.layout),
        "laid out again"
    );
    assert!(core.read_in("en"));
    quotes(&mut core, "G4", ENGLISH);
}

#[test]
fn a_change_of_the_interface_language_leaves_the_one_chosen() {
    let mut core = sample(BOTH, "en");
    core.read_in("ja");
    core.set_language("en-GB");
    quotes(&mut core, "G4", JAPANESE);
    core.read_in("en");
    core.set_language("ja");
    quotes(&mut core, "G4", ENGLISH);
    assert_eq!(reads(&core), "en");
    // A choice belongs to the case it was made for.
    core.open(&testdata(&format!("sacm/{BOTH}")));
    assert_eq!(reads(&core), "ja");
}

#[test]
fn until_one_is_chosen_the_case_follows_where_the_switch_starts() {
    // Opened before the page has said its language, as a file named on the
    // command line is.
    let mut core = sample(BOTH, "en");
    core.set_language("ja");
    assert_eq!(reads(&core), "ja");
    quotes(&mut core, "G4", JAPANESE);
}

/// #1454's rule for the switch, which the diagram now starts by too.
#[test]
fn a_case_starts_in_the_interface_language_only_where_it_holds_it() {
    assert_eq!(reads(&sample(BOTH, "ja")), "ja");
    assert_eq!(reads(&sample(BOTH, "en")), "en");
    // Japanese is offered only because the interface is: nothing is in it.
    assert_eq!(reads(&opened(ENGLISH_CASE.as_bytes(), "ja")), "en");
    // Its second language is German.
    assert_eq!(reads(&sample("languages.sacm.xmi", "ja")), "en");
    // A new case holds no text yet.
    let mut new = Core::new(fonts(), Style::default(), "ja");
    new.new_case("Case", "Argument");
    assert_eq!(reads(&new), "ja");
}

#[test]
fn a_text_missing_in_the_language_chosen_falls_back() {
    let mut core = opened(ENGLISH_CASE.as_bytes(), "ja");
    core.read_in("ja");
    quotes(&mut core, "G1", "The system is safe");
}

#[test]
fn an_edit_and_its_undo_keep_the_language() {
    let mut core = sample(BOTH, "en");
    core.read_in("ja");
    let edited = core.set_text_in("G4", TextField::Statement, "安全である。", "ja");
    assert!(matches!(edited, EditResult::Applied { .. }), "{edited:?}");
    quotes(&mut core, "G4", "安全である。");
    core.undo();
    quotes(&mut core, "G4", JAPANESE);
}

/// An export of the view shown holds the texts shown, each in the language
/// said of it, and the page's words in the interface's.
#[test]
fn an_export_holds_the_language_shown() {
    let mut core = sample(BOTH, "en");
    let tag = |svg: &str, name: &str| {
        let at = &svg[svg.find(name).unwrap_or(0)..];
        at[..at.find('>').unwrap_or(0)].to_owned()
    };
    let english = svg(&mut core);
    assert!(tag(&english, "<svg").contains(r#" lang="en""#));
    assert!(!tag(&english, "<title").contains("lang="));
    core.read_in("ja");
    let japanese = svg(&mut core);
    assert!(tag(&japanese, "<svg").contains(r#" lang="ja""#));
    assert!(tag(&japanese, "<title").contains(r#" lang="en""#));
    assert_ne!(english, japanese);
}

/// The problem list is kept through a swap: it says the same in each.
#[test]
fn the_problems_are_the_same_in_each_language() {
    for name in [
        BOTH,
        "terms.sacm.xmi",
        "prechecks.sacm.xmi",
        "languages.sacm.xmi",
    ] {
        let mut english = sample(name, "en");
        let second = english
            .edit_languages()
            .and_then(|two| two.second)
            .unwrap_or_else(|| "ja".to_owned());
        let mut other = sample(name, "en");
        other.read_in(&second);
        assert_eq!(
            format!("{:?}", english.problems()),
            format!("{:?}", other.problems()),
            "{name}"
        );
    }
}

/// What the user reads on the screen changes nothing an agent is told: it
/// reads in the interface language, as before the two were apart.
#[test]
fn an_agent_is_told_the_same_whichever_language_is_shown() {
    let mut core = sample(BOTH, "en");
    let before = told(&mut core);
    assert!(before[1].to_string().contains(ENGLISH));
    core.read_in("ja");
    assert_eq!(told(&mut core), before);
    // And its reading moves nothing the user sees.
    quotes(&mut core, "G4", JAPANESE);
    assert_eq!(reads(&core), "ja");

    // With a proposal open, the agent reads the case, in the same language.
    let started = core.start_proposal(None, Some("Test"), AT);
    assert!(
        !matches!(started, EditResult::Refused { .. }),
        "{started:?}"
    );
    core.set_text_in("G4", TextField::Statement, "提案。", "ja");
    assert_eq!(told(&mut core)[1]["statement"], before[1]["statement"]);
    quotes(&mut core, "G4", "提案。");

    // The interface turned to Japanese turns the agent's, as it did.
    core.read_in("en");
    core.set_language("ja");
    assert_eq!(told(&mut core)[1]["statement"], JAPANESE);
}

/// The packet the user opens to see what an agent is given is that packet,
/// in the interface language (PK2), whichever language is shown.
#[test]
fn the_users_packet_is_the_agents_whichever_language_is_shown() {
    fn json(core: &mut Core) -> String {
        match core.packet("G4", None) {
            PacketResult::Packet { packet, .. } => packet.json,
            PacketResult::Refused { code, .. } => panic!("refused {code}"),
        }
    }
    let mut core = sample(BOTH, "en");
    let before = json(&mut core);
    assert!(before.contains(ENGLISH));
    core.read_in("ja");
    assert_eq!(json(&mut core), before);
    // What is shown stays as it was.
    quotes(&mut core, "G4", JAPANESE);
    assert_eq!(reads(&core), "ja");
}
