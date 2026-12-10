//! A case read in the language its core is given (#806): on the sample
//! written in English and Japanese, `case_overview` names the language its
//! texts are read in and the languages the case holds; `element`,
//! `argument_tree` and `review_packet` read in English or in Japanese as
//! the core is set; and a finding written in Japanese is kept as written,
//! in the review and in the report.

use af_agent::{FileFinding, PacketRequest, Request, TreeRequest};
use af_api::contract::{OpenResult, ReviewWrite};
use af_api::{AgentContext, Core};
use af_layout::Style;
use serde_json::Value;

const AT: f64 = 1_764_000_000_000.0;
const ENGLISH: &str = "The vehicle is safe to operate.";
const JAPANESE: &str = "車両は安全に運用できる。";

fn context() -> AgentContext<'static> {
    AgentContext {
        answerer: "file-1",
        case: "oasc-ja.sacm.xmi",
        client: Some("Claude Code"),
        session: "s1",
        at: AT,
        mode: af_agent::modes::FILE,
    }
}

/// The bilingual sample, opened by a core in `language`.
fn opened(language: &str) -> Core {
    let path = format!(
        "{}/../../testdata/sacm/oasc-ja.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"));
    let mut core = Core::without_fonts(Style::default(), language);
    assert!(
        matches!(core.open(&bytes), OpenResult::Opened { .. }),
        "setup"
    );
    core
}

fn answer(core: &mut Core, request: Request) -> Value {
    core.answer(request, context())
        .unwrap_or_else(|refusal| panic!("{refusal:?}"))
        .to_value()
}

fn element(core: &mut Core, id: &str) -> Value {
    answer(
        core,
        Request::Element(af_agent::ElementRequest { id: id.to_owned() }),
    )
}

fn packet(core: &mut Core, node: &str) -> Value {
    answer(
        core,
        Request::ReviewPacket(PacketRequest {
            node: node.to_owned(),
            intent: None,
            pass: None,
            passes_only: None,
        }),
    )
}

fn tree_from(core: &mut Core, node: &str) -> Value {
    answer(
        core,
        Request::ArgumentTree(TreeRequest {
            from: Some(node.to_owned()),
            depth: Some(1),
            limit: None,
            cursor: None,
        }),
    )
}

#[test]
fn the_overview_names_the_language_read_and_the_languages_the_case_holds() {
    let mut core = opened("en");
    let overview = answer(&mut core, Request::CaseOverview);
    assert_eq!(overview["language"], "en", "{overview}");
    assert_eq!(overview["languages"], serde_json::json!(["en", "ja"]));
    assert_eq!(core.case_languages(), ["en", "ja"]);

    // The page's core in Japanese, as the interface sets it: what the
    // person sees is what the agent reads over the link.
    core.set_language("ja");
    let overview = answer(&mut core, Request::CaseOverview);
    assert_eq!(overview["language"], "ja", "{overview}");
    assert_eq!(overview["languages"], serde_json::json!(["en", "ja"]));

    // An interface language the case holds no text in: each text is read
    // in its first language, the case's own, and that is the one named.
    core.set_language("sv");
    let overview = answer(&mut core, Request::CaseOverview);
    assert_eq!(overview["language"], "en", "{overview}");
    assert_eq!(element(&mut core, "G4")["statement"], ENGLISH);
}

#[test]
fn element_tree_and_packet_read_in_the_language_of_the_core() {
    let mut core = opened("en");
    let english = element(&mut core, "G4");
    assert_eq!(english["statement"], ENGLISH, "{english}");
    let tree = tree_from(&mut core, "G4");
    assert_eq!(tree["rows"][0]["statement"], ENGLISH, "{tree}");
    let read = packet(&mut core, "G4").to_string();
    assert!(read.contains(ENGLISH), "{read}");
    assert!(!read.contains(JAPANESE), "{read}");

    core.set_language("ja");
    let japanese = element(&mut core, "G4");
    assert_eq!(japanese["statement"], JAPANESE, "{japanese}");
    let tree = tree_from(&mut core, "G4");
    assert_eq!(tree["rows"][0]["statement"], JAPANESE, "{tree}");
    let read = packet(&mut core, "G4").to_string();
    assert!(read.contains(JAPANESE), "{read}");
    assert!(!read.contains(ENGLISH), "{read}");
}

/// S33, one of the 56 statements the sample held in English only until
/// #1008 gave them Japanese: it read in English in a Japanese core.
#[test]
fn a_statement_once_held_in_english_only_reads_in_japanese() {
    let mut core = opened("en");
    assert_eq!(
        element(&mut core, "S33")["statement"],
        "Appeal to safety hazard analysis standards."
    );
    core.set_language("ja");
    assert_eq!(
        element(&mut core, "S33")["statement"],
        "安全ハザード分析規格への訴え。"
    );
}

#[test]
fn a_finding_written_in_japanese_is_kept_as_written() {
    let mut core = opened("ja");
    let read = packet(&mut core, "G4");
    let pass = &read["packet"]["passes"][0];
    let problem = "主張が曖昧で、どの運用条件で安全かが示されていない。";
    let repair = "運用設計領域を明記する。";
    let filed = answer(
        &mut core,
        Request::FileFinding(FileFinding {
            packet: read["packet_ref"].as_str().unwrap_or_default().to_owned(),
            pass: pass["id"].as_str().map(str::to_owned),
            guidelines: vec![
                pass["guideline_ids"][0]
                    .as_str()
                    .unwrap_or_default()
                    .to_owned(),
            ],
            problem: problem.to_owned(),
            repair: Some(repair.to_owned()),
            reviewer: None,
            doubt: None,
        }),
    );
    assert!(filed["finding"].is_string(), "{filed}");
    let review = answer(
        &mut core,
        Request::Review(af_agent::ReviewRequest {
            limit: None,
            cursor: None,
        }),
    );
    let found = review.to_string();
    assert!(found.contains(problem), "{review}");
    assert!(found.contains(repair), "{review}");

    // The report keeps it as written, and both languages of the statement
    // it was filed against.
    let ReviewWrite::Written { json, .. } = core.write_review("oasc-ja.sacm.xmi", AT) else {
        panic!("written");
    };
    assert!(json.contains(problem), "{json}");
    assert!(json.contains(repair), "{json}");
    assert!(json.contains(JAPANESE) && json.contains(ENGLISH), "{json}");
}
