//! What each tool does on a case file, with no application, as
//! `af_agent::access` records it and af-mcp's reference page says it: the
//! tools refused there and with what (DL9, DL16), and those that need a
//! case open. af-api's `tests/access.rs` holds the links. No link is
//! looked for and nothing listens: `pair`, af-mcp's own, is not called.

mod folder;

use std::path::PathBuf;

use af_agent::access::{ACCESS, Access, Mode};
use af_agent::codes;
use af_mcp::Server;
use folder::Folder;
use serde_json::{Value, json};

const AT: f64 = 1_764_000_000_000.0;

/// A folder of its own holding a sample, as `save_review` writes beside
/// the case.
fn folder() -> PathBuf {
    std::env::temp_dir().join(format!("af-mcp-access-{}", std::process::id()))
}

fn sample_in_folder() {
    let sample = format!(
        "{}/../../testdata/sacm/prechecks.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    std::fs::create_dir_all(folder()).unwrap_or_else(|error| panic!("setup: {error}"));
    std::fs::copy(&sample, folder().join("prechecks.sacm.xmi"))
        .unwrap_or_else(|error| panic!("setup: {sample}: {error}"));
}

/// Arguments each tool reads, so that a call of it gets past its reading:
/// what they name need not be there.
fn arguments(tool: &str) -> Value {
    match tool {
        "open_case" => json!({ "path": folder().join("prechecks.sacm.xmi") }),
        "element" => json!({ "id": "G1" }),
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
        "outcome" => json!({ "request": "A1" }),
        "suggest_decision" => {
            json!({ "report": "x", "question": "x", "verdict": "still_valid", "reason": "r" })
        }
        "propose" => json!({ "commands": [], "state": "x" }),
        _ => json!({}),
    }
}

fn refused(server: &mut Server, tool: &str) -> Option<String> {
    server
        .call(tool, Some(&arguments(tool)), None, AT)
        .err()
        .map(|refusal| refusal.code)
}

/// Every tool but af-mcp's own, which are answered before any mode.
fn on_file() -> impl Iterator<Item = &'static Access> {
    ACCESS.iter().filter(|access| !access.own)
}

#[test]
fn on_a_file_the_tools_refused_and_those_needing_a_case_are_those_recorded() {
    // The folder `folder` names, removed as the test ends.
    let _folder = Folder::new("access");
    sample_in_folder();
    let mut server = Server::new(&[folder()], "access");
    // Nothing open yet: `open_case` is called below, as it opens one.
    for access in on_file().filter(|access| access.tool != "open_case") {
        let code = refused(&mut server, access.tool);
        match access.file {
            Mode::Refused(expected) => {
                assert_eq!(code.as_deref(), Some(expected), "{}", access.tool);
            }
            Mode::Answered => assert_eq!(
                code.as_deref() == Some(codes::NO_CASE),
                access.case,
                "{}: {code:?}",
                access.tool
            ),
        }
    }
    // `pattern` by `path` is af-mcp's own: no case is needed, and it is
    // refused only with the codes its form names.
    let form = af_agent::access::access("pattern")
        .and_then(|access| access.own_form)
        .unwrap_or_else(|| panic!("pattern by path is recorded"));
    assert_eq!(form.argument, "path");
    for path in [
        folder().join("missing.sacm.xmi"),
        std::env::temp_dir().join("af-mcp-access-elsewhere.sacm.xmi"),
    ] {
        let code = server
            .call("pattern", Some(&json!({ "path": path })), None, AT)
            .err()
            .map(|refusal| refusal.code);
        assert!(
            code.as_deref()
                .is_some_and(|code| form.refusals.contains(&code)),
            "{code:?}"
        );
    }
    // A case open: none is refused for the mode or for want of a case.
    assert_eq!(refused(&mut server, "open_case"), None, "setup");
    for access in on_file() {
        let code = refused(&mut server, access.tool);
        match access.file {
            Mode::Refused(expected) => {
                assert_eq!(code.as_deref(), Some(expected), "{}", access.tool);
            }
            Mode::Answered => assert!(
                !matches!(
                    code.as_deref(),
                    Some(
                        codes::NO_CASE
                            | codes::NEEDS_APPLICATION
                            | codes::ONLY_IN_APPLICATION
                            | codes::APPLICATION_DECIDES
                    )
                ),
                "{}: {code:?}",
                access.tool
            ),
        }
    }
}
