//! What each tool needs over a link, as `af_agent::access` records it and
//! af-mcp's reference page says it, is what the application's side does
//! (`AgentSide`, which the desktop's link and the web page's worker both
//! answer with, WL1): the tools refused there (DL11), a case needed, and
//! the grant asked (DL6, DL7), the library apart (TP15). af-mcp's
//! `tests/access.rs` holds the file mode.

use af_agent::access::{ACCESS, Access, Grant, Mode};
use af_agent::codes;
use af_agent::grants::Answer;
use af_api::Core;
use af_api::agents::{AgentSide, Call, Reply};
use af_api::contract::OpenResult;
use af_layout::Style;
use serde_json::{Value, json};

const AT: f64 = 1_764_000_000_000.0;

/// Arguments each tool reads, so that a call of it gets as far as its
/// grant: what they name need not be there.
fn arguments(tool: &str) -> Value {
    match tool {
        "open_case" => json!({ "path": "prechecks.sacm.xmi" }),
        "element" => json!({ "id": "G1" }),
        // A Solution citing one file on this computer (#1025).
        "cited_file" => json!({ "node": "Sn1" }),
        "pattern" => json!({ "copy": "P1" }),
        "review_changes" => json!({ "since": "0" }),
        "review_packet" => json!({ "node": "G1" }),
        "review_packets" => json!({ "nodes": ["G1"] }),
        "record_reviews" => json!({ "reviews": [{ "packet": "x" }] }),
        "file_finding" => json!({ "packet": "x", "guideline": "", "problem": "p" }),
        "mark_nothing_found" => json!({ "packet": "x" }),
        "assess" => json!({ "packet": "x", "assessments": [] }),
        "cite_finding" => json!({ "packet": "x", "finding": "F1" }),
        "no_longer_applies" => json!({ "packet": "x", "finding": "F1", "reason": "r" }),
        "amend_finding" | "withdraw_finding" => json!({ "finding": "F1" }),
        "pair" => json!({ "code": "x" }),
        "outcome" => json!({ "request": "A99" }),
        "suggest_decision" => {
            json!({ "report": "x", "question": "x", "verdict": "still_valid", "reason": "r" })
        }
        "propose" => json!({ "commands": [], "state": "x" }),
        _ => json!({}),
    }
}

fn core(open: bool) -> Core {
    let mut core = Core::without_fonts(Style::default(), "en");
    if open {
        let path = format!(
            "{}/../../testdata/sacm/prechecks.sacm.xmi",
            env!("CARGO_MANIFEST_DIR")
        );
        let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"));
        assert!(
            matches!(core.open(&bytes), OpenResult::Opened { .. }),
            "setup"
        );
    }
    core
}

/// The refusal's code and arguments, or none when answered.
fn call(
    core: &mut Core,
    side: &mut AgentSide,
    tool: &str,
    arguments: Value,
) -> Option<(String, Vec<String>)> {
    let call = Call {
        tool: tool.to_owned(),
        arguments: Some(arguments),
        client: Some("client".to_owned()),
        title: None,
        session: Some("s1".to_owned()),
        at: AT,
    };
    match side.reply(core, Some("prechecks.sacm.xmi"), "app-1", call) {
        Reply::Answer { .. } => None,
        Reply::Refused { code, arguments } => Some((code, arguments)),
    }
}

fn code(refused: Option<&(String, Vec<String>)>) -> Option<&str> {
    refused.map(|(code, _)| code.as_str())
}

/// The tools the application answers: not af-mcp's own.
/// The application's side as the desktop has it, which writes an agent's
/// `save` and gives a cited file's folder; the web page refuses both
/// (AF-MCP-035, AF-MCP-037, in their `particular`).
fn desktop() -> AgentSide {
    let mut side = AgentSide::default();
    side.set_writes_files(true);
    side
}

fn sent() -> impl Iterator<Item = &'static Access> {
    ACCESS.iter().filter(|access| !access.own)
}

#[test]
fn the_tools_refused_over_a_link_are_those_recorded() {
    for open in [false, true] {
        let mut core = core(open);
        let mut side = desktop();
        for access in sent() {
            let refused = call(&mut core, &mut side, access.tool, arguments(access.tool));
            match access.link {
                Mode::Refused(expected) => {
                    assert_eq!(code(refused.as_ref()), Some(expected), "{}", access.tool);
                }
                Mode::Answered => assert_ne!(
                    code(refused.as_ref()),
                    Some(codes::APPLICATION_DECIDES),
                    "{}",
                    access.tool
                ),
            }
        }
    }
}

#[test]
fn a_tool_needs_a_case_open_as_recorded() {
    let mut core = core(false);
    let mut side = desktop();
    for access in sent().filter(|access| access.link == Mode::Answered) {
        let refused = call(&mut core, &mut side, access.tool, arguments(access.tool));
        // With no case open, af-mcp answers `patterns` with the pattern
        // files of its folders alone (af-mcp's tests hold it); the
        // application has none to give.
        let needs = access.case || access.tool == "patterns";
        assert_eq!(
            code(refused.as_ref()) == Some(codes::NO_CASE),
            needs,
            "{}: {refused:?}",
            access.tool
        );
    }
}

#[test]
fn a_tool_asks_for_the_grant_recorded_reading_first() {
    let mut core = core(true);
    let mut side = desktop();
    let answered = |side: &mut AgentSide, asked: Option<(String, Vec<String>)>| {
        if let Some((_, arguments)) = asked {
            side.answer_ask(&arguments[0], Answer::Once, false)
                .unwrap_or_else(|refusal| panic!("{refusal:?}"));
        }
    };
    // Nothing granted: a tool that needs a grant asks to read first.
    let mut read_ask = None;
    for access in sent().filter(|access| access.link == Mode::Answered) {
        let refused = call(&mut core, &mut side, access.tool, arguments(access.tool));
        let asks = code(refused.as_ref()) == Some(codes::ASKED_TO_READ);
        assert_eq!(
            asks,
            access.grant != Grant::None,
            "{}: {refused:?}",
            access.tool
        );
        assert_ne!(
            code(refused.as_ref()),
            Some(codes::ASKED_TO_FILE),
            "{}",
            access.tool
        );
        if asks {
            read_ask = refused;
        }
    }
    answered(&mut side, read_ask);
    // Reading granted: a tool that files asks to file; a preview does not.
    for access in sent().filter(|access| access.link == Mode::Answered) {
        let refused = call(&mut core, &mut side, access.tool, arguments(access.tool));
        assert!(
            !matches!(
                code(refused.as_ref()),
                Some(codes::ASKED_TO_READ | codes::NOT_NOW)
            ),
            "{}: {refused:?}",
            access.tool
        );
        let files = matches!(access.grant, Grant::File | Grant::FileUnlessPreview);
        assert_eq!(
            code(refused.as_ref()) == Some(codes::ASKED_TO_FILE),
            files,
            "{}: {refused:?}",
            access.tool
        );
        // A tool that saves asks to save, apart (SG7).
        assert_eq!(
            code(refused.as_ref()) == Some(codes::ASKED_TO_SAVE),
            access.grant == Grant::Save,
            "{}: {refused:?}",
            access.tool
        );
        // A tool that reads a cited file asks for that, apart (#1025).
        assert_eq!(
            code(refused.as_ref()) == Some(codes::ASKED_TO_READ_FILES),
            access.grant == Grant::CitedFiles,
            "{}: {refused:?}",
            access.tool
        );
        if access.grant == Grant::FileUnlessPreview {
            let mut preview = arguments(access.tool);
            preview["preview"] = Value::Bool(true);
            let refused = call(&mut core, &mut side, access.tool, preview);
            assert_ne!(
                code(refused.as_ref()),
                Some(codes::ASKED_TO_FILE),
                "{}",
                access.tool
            );
        }
    }
}

#[test]
fn the_library_is_refused_until_the_user_shares_it_as_recorded() {
    let mut core = core(true);
    let mut side = desktop();
    let asked = call(&mut core, &mut side, "status", json!({}));
    assert_eq!(asked, None);
    let Some((_, ask)) = call(&mut core, &mut side, "case_overview", json!({})) else {
        panic!("reading is asked");
    };
    side.answer_ask(&ask[0], Answer::Once, false)
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    for access in sent() {
        // A key of the library is refused, and said to be.
        if access.tool == "pattern" {
            let refused = call(&mut core, &mut side, "pattern", json!({ "library": "k" }));
            assert!(access.library);
            assert_eq!(code(refused.as_ref()), Some(codes::LIBRARY_NOT_SHARED));
            assert!(access.refusals().contains(&codes::LIBRARY_NOT_SHARED));
        }
        // The list is answered without it, and not said to be refused.
        if access.tool == "patterns" {
            assert!(access.library);
            assert_eq!(call(&mut core, &mut side, "patterns", json!({})), None);
            assert!(!access.refusals().contains(&codes::LIBRARY_NOT_SHARED));
        }
    }
}
