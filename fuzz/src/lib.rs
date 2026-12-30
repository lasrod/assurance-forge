//! The fuzz targets' bodies (SR9, SD12): each reads untrusted input as
//! Assurance Forge reads it, on a core of its own, so that an input that
//! fails fails again alone. The targets in `fuzz_targets/` call these;
//! `cargo test` here runs every seed through them.

#![forbid(unsafe_code)]

use std::io::Cursor;
use std::sync::OnceLock;

use af_agent::grants::Answer;
use af_api::agents::AgentSide;
use af_api::{AgentContext, Core};
use af_layout::{Fonts, Style};
use af_link::{Call, Hello, Reply, Welcome};

pub mod seeds;

/// The case the review report, the recovery copy and the agents' calls are
/// read against: af-review's tests' brake case, whose reports are seeds.
pub const CASE: &[u8] = include_bytes!("../cases/brake.sacm.xmi");

/// Its file name, as the shells name it.
pub const CASE_NAME: &str = "brake.sacm.xmi";

/// The client the link's calls are granted to: a seed names it.
pub const CLIENT: &str = "fuzz";

/// The session the grant is first asked in.
pub const SESSION: &str = "fuzz-session";

/// The application's instance, as the link names it.
pub const INSTANCE: &str = "fuzz-instance";

/// The token the greeting is checked against.
pub const TOKEN: &str = "0000000000000000000000000000000000000000000000000000000000000000";

/// The test faces, read once: a clone shares them.
fn fonts() -> Fonts {
    static FONTS: OnceLock<Fonts> = OnceLock::new();
    FONTS
        .get_or_init(|| {
            Fonts::new(
                include_bytes!("../../testdata/fonts/IBMPlexSans-Regular.ttf").to_vec(),
                include_bytes!("../../testdata/fonts/IBMPlexSans-SemiBold.ttf").to_vec(),
                include_bytes!("../../testdata/fonts/AFTestSansJP-Regular.ttf").to_vec(),
                include_bytes!("../../testdata/fonts/AFTestSansJP-SemiBold.ttf").to_vec(),
                include_bytes!("../../testdata/fonts/IBMPlexMono-Regular.ttf").to_vec(),
            )
            .unwrap_or_else(|error| panic!("setup: the test faces: {error:?}"))
        })
        .clone()
}

/// A core with [`CASE`] open, as the shells have one.
pub(crate) fn with_case() -> Core {
    let mut core = Core::without_fonts(Style::default(), "en");
    match core.open(CASE) {
        af_api::contract::OpenResult::Opened { .. } => core,
        refused => panic!("setup: the case did not open: {refused:?}"),
    }
}

/// A core with [`CASE`] open and a review of it, a finding F1 and a
/// mark, taken in from its report: what the agents' calls are answered on.
fn with_review() -> Core {
    static REPORT: OnceLock<Vec<u8>> = OnceLock::new();
    let mut core = with_case();
    let report = REPORT.get_or_init(seeds::report);
    match core.open_review(report, 0.5) {
        af_api::contract::ReviewOpened::Opened { .. } => core,
        refused => panic!("setup: the review did not open: {refused:?}"),
    }
}

/// A case file, as a shell opens it: libSACM's strict read through
/// [`Core::open`], then what follows an open: the diagram laid out (the
/// shaper on the case's text), the problem list, and the checked write a
/// save makes. Whether it opened.
pub fn xmi_open(data: &[u8]) -> bool {
    let mut core = Core::new(fonts(), Style::default(), "en");
    if !matches!(core.open(data), af_api::contract::OpenResult::Opened { .. }) {
        return false;
    }
    let _ = core.diagram();
    let _ = core.problems();
    let _ = core.write();
    true
}

/// A review report, as the shells open one beside its case:
/// [`Core::open_review`], then the review it gave and its report written.
/// Whether it was taken in.
pub fn review_report(data: &[u8]) -> bool {
    let mut core = with_case();
    let opened = matches!(
        core.open_review(data, 1.0),
        af_api::contract::ReviewOpened::Opened { .. }
    );
    let _ = core.review();
    let _ = core.write_review(CASE_NAME, 2.0);
    opened
}

/// A recovery copy found for the case just opened: read to be offered
/// ([`Core::read_recovery`]), then restored ([`Core::restore`]) and taken
/// back. Whether it was restored.
pub fn recovery_copy(data: &[u8]) -> bool {
    let mut core = with_case();
    let _ = core.read_recovery(data);
    let restored = !matches!(
        core.restore(data),
        af_api::contract::EditResult::Refused { .. }
    );
    let _ = core.undo();
    restored
}

/// A tool call as af-mcp is handed it, `{"name": ..., "arguments": ...}`:
/// its arguments read strictly (`af_agent::call`, MF9), then a request
/// answered on the case and its review as af-mcp answers one on a file, and the answer
/// given its codes' meanings (MF15). The calls af-mcp answers with the file
/// system (`open_case`, `cases`, `save_review`, `pair`, a pattern file)
/// stop once read: their paths are af-mcp's, held by its own tests.
/// Whether it was answered.
pub fn mcp_arguments(data: &[u8]) -> bool {
    let Ok(params) = serde_json::from_slice::<serde_json::Value>(data) else {
        return false;
    };
    let Some(name) = params.get("name").and_then(serde_json::Value::as_str) else {
        return false;
    };
    let Ok(call) = af_agent::call(name, params.get("arguments")) else {
        return false;
    };
    let af_agent::Call::Ask(request) = call else {
        return false;
    };
    if matches!(&request, af_agent::Request::Pattern(asked) if asked.path.is_some()) {
        return false;
    }
    let mut core = with_review();
    let context = AgentContext {
        answerer: INSTANCE,
        case: CASE_NAME,
        client: Some(CLIENT),
        session: SESSION,
        at: 1.0,
        mode: af_agent::modes::FILE,
    };
    // What is filed is filed from a packet sent before: of the node the
    // seeds file on.
    if params.pointer("/arguments/packet").is_some() {
        let read = af_agent::call("review_packet", Some(&serde_json::json!({ "node": "G2" })));
        if let Ok(af_agent::Call::Ask(read)) = read {
            let _ = core.answer(read, context);
        }
    }
    let Ok(answer) = core.answer(request, context) else {
        return false;
    };
    let mut value = answer.to_value();
    af_agent::explain_with(&mut value, &|id| {
        af_mcp::sacm_template(id).map(str::to_owned)
    });
    true
}

/// What a connection to the application carries, as af-link reads it: one
/// JSON line at a time ([`af_link::read_line`]), the first a greeting, each
/// after it a call answered as the desktop answers one
/// ([`AgentSide::reply`]) on the case, by a client granted reading and
/// filing. Each line is also read as af-mcp reads the application's side:
/// a welcome, or a reply. The greeting's token is checked but, unlike the
/// link, a wrong one does not end the input: the calls after it are what
/// is fuzzed. How many calls were answered.
pub fn link_lines(data: &[u8]) -> usize {
    let mut core = with_review();
    let mut side = granted(&mut core);
    let mut reader = Cursor::new(data);
    let mut first = true;
    let mut answered = 0;
    while let Ok(Some(line)) = af_link::read_line(&mut reader) {
        let _ = serde_json::from_str::<Welcome>(&line);
        let _ = serde_json::from_str::<Reply>(&line);
        if std::mem::take(&mut first) {
            if let Ok(hello) = serde_json::from_str::<Hello>(&line) {
                let _ = af_link::same(&hello.token, TOKEN);
            }
            continue;
        }
        if let Ok(call) = serde_json::from_str::<Call>(&line)
            && let Reply::Answer { .. } = side.reply(&mut core, Some(CASE_NAME), INSTANCE, call)
        {
            answered += 1;
        }
    }
    answered
}

/// The desktop's agents with [`CLIENT`] let read while the case is open
/// and always let file, as the user would answer.
fn granted(core: &mut Core) -> AgentSide {
    let mut side = AgentSide::default();
    side.set_always(vec![CLIENT.to_owned()]);
    let _ = side.reply(
        core,
        Some(CASE_NAME),
        INSTANCE,
        Call {
            tool: "case_overview".to_owned(),
            arguments: None,
            client: Some(CLIENT.to_owned()),
            title: None,
            session: Some(SESSION.to_owned()),
            at: 0.0,
        },
    );
    for ask in side.agents(true, true, None).asks {
        // With the pattern library, so its paths are fuzzed too (#900).
        let _ = side.answer_ask(&ask.id, Answer::WhileOpen, true);
    }
    side
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each seed made here runs through its target and reaches what the
    /// target is for: a seed that is refused at the door fuzzes little.
    #[test]
    fn each_seed_reaches_what_its_target_fuzzes() {
        let seeds = seeds::all();
        for seed in &seeds {
            let reached = match seed.target {
                "xmi_open" => xmi_open(&seed.bytes),
                "review_report" => review_report(&seed.bytes),
                "recovery_copy" => recovery_copy(&seed.bytes),
                // Not requests of the case: af-mcp answers them itself.
                "mcp_arguments" => {
                    mcp_arguments(&seed.bytes)
                        || ["status", "review_request", "outcome"]
                            .iter()
                            .any(|tool| seed.name.ends_with(&format!("-{tool}.json")))
                }
                "link_lines" => {
                    let calls = seed.bytes.iter().filter(|&&byte| byte == b'\n').count() - 1;
                    // Each answered: `outcome` of the ask the grant made.
                    assert_eq!(link_lines(&seed.bytes), calls, "{}", seed.name);
                    true
                }
                other => panic!("no target {other}"),
            };
            assert!(reached, "{} {}", seed.target, seed.name);
        }
        assert_eq!(
            seeds
                .iter()
                .filter(|seed| seed.target == "mcp_arguments")
                .count(),
            15
        );
    }

    /// The seeds kept in `seeds/`, which the fuzzer starts from, are those
    /// the core makes now: a seed made by an older core may be refused at
    /// the door. `cargo run --example seeds` makes them again.
    #[test]
    fn the_seeds_kept_are_those_the_core_makes() {
        for seed in seeds::all() {
            let path = format!("seeds/{}/{}", seed.target, seed.name);
            let kept = std::fs::read(&path).unwrap_or_default();
            assert!(
                kept == seed.bytes,
                "{path} is not what the core makes: run `cargo run --example seeds`"
            );
        }
    }

    /// The seeds `seed.sh` takes from the repository open too.
    #[test]
    fn the_samples_and_the_report_fixtures_are_read() {
        for entry in std::fs::read_dir("../testdata/sacm")
            .into_iter()
            .flatten()
            .flatten()
        {
            let bytes = std::fs::read(entry.path()).unwrap_or_default();
            let _ = xmi_open(&bytes);
        }
        assert!(xmi_open(include_bytes!(
            "../../testdata/sacm/sample.sacm.xmi"
        )));
        for version in [4, 5, 10, 11, 12, 13] {
            let path = format!("../crates/af-review/tests/fixtures/report-v{version}.json");
            let bytes = std::fs::read(&path).unwrap_or_default();
            assert!(review_report(&bytes), "{path}");
        }
    }
}
