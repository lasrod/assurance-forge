//! The seeds the targets start from that the repository does not already
//! hold: well-formed calls, lines, reports and copies against [`CASE`],
//! made by the core itself so they stay in its format.
//! `cargo run --example seeds` writes them to `seeds/`; `seed.sh` adds the
//! samples and af-review's report fixtures.

use af_api::contract::{RecoveryCopy, ReviewWrite, TextField};
use af_api::{AgentContext, Core};
use af_link::Call;
use serde_json::{Value, json};

use crate::{CASE, CASE_NAME, CLIENT, INSTANCE, SESSION, TOKEN, with_case};

/// A seed: its target, its file name, its bytes.
pub struct Seed {
    pub target: &'static str,
    pub name: String,
    pub bytes: Vec<u8>,
}

/// Every seed made here.
pub fn all() -> Vec<Seed> {
    let calls = calls(&mut crate::with_review());
    let mut seeds = Vec::new();
    for (index, (tool, arguments)) in calls.iter().enumerate() {
        if tool != "propose" {
            seeds.push(Seed {
                target: "mcp_arguments",
                name: format!("{index:02}-{tool}.json"),
                bytes: json!({ "name": tool, "arguments": arguments })
                    .to_string()
                    .into_bytes(),
            });
        }
    }
    seeds.push(Seed {
        target: "link_lines",
        name: "session.jsonl".to_owned(),
        bytes: lines(&calls),
    });
    seeds.push(Seed {
        target: "xmi_open",
        name: CASE_NAME.to_owned(),
        bytes: CASE.to_vec(),
    });
    seeds.push(Seed {
        target: "review_report",
        name: "brake.review.json".to_owned(),
        bytes: report(),
    });
    for (name, reviewed) in [("edited.json", false), ("edited-reviewed.json", true)] {
        seeds.push(Seed {
            target: "recovery_copy",
            name: name.to_owned(),
            bytes: copy(reviewed),
        });
    }
    seeds
}

fn context() -> AgentContext<'static> {
    AgentContext {
        answerer: INSTANCE,
        case: CASE_NAME,
        client: Some(CLIENT),
        session: SESSION,
        at: 1.0,
        mode: af_agent::modes::FILE,
    }
}

/// `tool` with `arguments` answered on `core` as af-mcp answers on a file.
fn asked(core: &mut Core, tool: &str, arguments: &Value) -> Value {
    let request = match af_agent::call(tool, Some(arguments)) {
        Ok(af_agent::Call::Ask(request)) => request,
        other => panic!("seeds: {tool} is not a request: {other:?}"),
    };
    match core.answer(request, context()) {
        Ok(answer) => answer.to_value(),
        Err(refusal) => panic!("seeds: {tool} refused: {refusal:?}"),
    }
}

/// A call of each tool, with arguments that are answered on `core`, with
/// [`CASE`] open: the packet's reference and the case's state as it gives
/// them. What is filed names a packet `core` sent, as one it did not send is
/// refused.
fn calls(core: &mut Core) -> Vec<(String, Value)> {
    let overview = asked(core, "case_overview", &json!({}));
    let state = overview["of"]["state"].clone();
    let packet = asked(core, "review_packet", &json!({ "node": "G2" }));
    let reference = packet["packet_ref"].clone();
    let pass = packet["packet"]["passes"][0]["id"].clone();
    let other_pass = packet["packet"]["passes"][1]["id"].clone();
    let guideline = packet["packet"]["passes"][0]["guideline_ids"][0].clone();
    [
        ("status", json!({})),
        ("case_overview", json!({})),
        ("element", json!({ "id": "G1" })),
        ("argument_tree", json!({ "depth": 6, "limit": 200 })),
        (
            "find",
            json!({ "text": "brake safe", "kind": ["goal"], "under": ["G1"], "limit": 5 }),
        ),
        ("problems", json!({ "source": ["sacm", "gsn"] })),
        ("guidelines", json!({ "ids": [guideline] })),
        ("review_packet", json!({ "node": "G2" })),
        (
            "file_finding",
            json!({ "packet": reference, "pass": pass, "guideline": guideline,
                    "problem": "Vague.", "repair": "Say which hazard." }),
        ),
        (
            "mark_nothing_found",
            json!({ "packet": reference, "pass": other_pass }),
        ),
        (
            "cite_finding",
            json!({ "packet": reference, "pass": pass, "finding": "F1" }),
        ),
        ("review", json!({})),
        ("patterns", json!({})),
        ("review_request", json!({})),
        ("outcome", json!({ "request": "A1" })),
        (
            "propose",
            json!({ "state": state, "commands": [
                { "command": "setText", "element": "G1", "field": "Statement",
                  "text": "The brake is safe enough.", "language": "en" },
                { "command": "remove", "element": "Sn1" }
            ] }),
        ),
    ]
    .into_iter()
    .map(|(tool, arguments)| (tool.to_owned(), arguments))
    .collect()
}

/// A connection's lines: the greeting, then each call by [`CLIENT`].
fn lines(calls: &[(String, Value)]) -> Vec<u8> {
    let mut lines = json!({ "token": TOKEN }).to_string();
    lines.push('\n');
    for (at, (tool, arguments)) in calls.iter().enumerate() {
        let call = Call {
            tool: tool.clone(),
            arguments: Some(arguments.clone()),
            client: Some(CLIENT.to_owned()),
            title: Some("Fuzz".to_owned()),
            session: Some(SESSION.to_owned()),
            at: f64::from(u32::try_from(at).unwrap_or(0)),
        };
        lines.push_str(&serde_json::to_string(&call).unwrap_or_default());
        lines.push('\n');
    }
    lines.into_bytes()
}

/// A finding and a mark filed on `core`, as an agent files them.
fn reviewed(core: &mut Core) {
    for (tool, arguments) in calls(core) {
        if matches!(tool.as_str(), "file_finding" | "mark_nothing_found") {
            asked(core, &tool, &arguments);
        }
    }
}

/// The review report of a finding and a mark, as Save Review writes it.
pub(crate) fn report() -> Vec<u8> {
    let mut core = with_case();
    reviewed(&mut core);
    match core.write_review(CASE_NAME, 2.0) {
        ReviewWrite::Written { json, .. } => json.into_bytes(),
        refused @ ReviewWrite::Refused { .. } => panic!("seeds: no report: {refused:?}"),
    }
}

/// The recovery copy of the case with G1's statement changed, and with a
/// review when `with_review`.
fn copy(with_review: bool) -> Vec<u8> {
    let mut core = with_case();
    if with_review {
        reviewed(&mut core);
    }
    let _ = core.set_text("G1", TextField::Statement, "The brake is safe enough.");
    match core.recovery_copy(CASE_NAME, 3.0) {
        RecoveryCopy::Keep { copy, .. } => copy.into_bytes(),
        other => panic!("seeds: no recovery copy: {other:?}"),
    }
}
