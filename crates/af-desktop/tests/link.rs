//! The desktop's side of the link (milestone 5, step 2, DL2, DL11): af-mcp's
//! calls answered by the desktop's own core over a real pipe or socket.

use std::sync::{Arc, Mutex, PoisonError};

use af_desktop::{Args, Desktop};
use af_link::{Call, Found, Reply, Server, find};
use serde_json::{Value, json};

fn call(link: &mut af_link::Link, tool: &str, arguments: Value) -> Reply {
    link.call(&Call {
        tool: tool.to_owned(),
        arguments: Some(arguments),
        client: Some("scripted".to_owned()),
        at: 1_764_000_000_000.0,
    })
    .unwrap_or_else(|error| panic!("{tool}: {error}"))
}

fn answer(reply: Reply) -> Value {
    match reply {
        Reply::Answer { answer } => answer,
        Reply::Refused { code, arguments } => panic!("refused: {code} {arguments:?}"),
    }
}

fn code(reply: Reply) -> String {
    match reply {
        Reply::Refused { code, .. } => code,
        Reply::Answer { answer } => panic!("answered: {answer}"),
    }
}

#[test]
fn the_desktop_answers_an_agent_on_the_case_it_has_open() {
    let sample = format!(
        "{}/../../testdata/sacm/prechecks.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    let (desktop, _) = Desktop::start(&Args {
        file: Some(sample.into()),
        smoke: false,
    });
    let desktop = Arc::new(Mutex::new(desktop));
    let dir = std::env::temp_dir().join(format!("af-desktop-link-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let shared = Arc::clone(&desktop);
    let server = Server::start(
        &dir,
        "0.0.0-test",
        Arc::new(move |instance: &str, call: Call| {
            shared
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .link_reply(instance, call)
        }),
    )
    .unwrap_or_else(|error| panic!("start: {error}"));
    let Found::One(mut link) = find(&dir) else {
        panic!("one application");
    };

    // Before any grant, status never names the case (DL6).
    let status = answer(call(&mut link, "status", json!({})));
    assert_eq!(status["mode"], "application");
    assert_eq!(status["case"], Value::Null, "{status}");
    // The case open, by its file name, answered by this instance.
    let overview = answer(call(&mut link, "case_overview", json!({})));
    assert_eq!(overview["of"]["case"], "prechecks.sacm.xmi");
    assert_eq!(overview["of"]["mode"], "application");
    assert!(
        overview["of"]["state"]
            .as_str()
            .is_some_and(|state| state.starts_with(&server.record().instance)),
        "{overview}"
    );
    // What is open and saved is the user's (DL11).
    for tool in ["cases", "save_review"] {
        assert_eq!(code(call(&mut link, tool, json!({}))), "AF-MCP-013");
    }
    assert_eq!(
        code(call(
            &mut link,
            "open_case",
            json!({ "path": "x.sacm.xmi" })
        )),
        "AF-MCP-013"
    );
    // Read strictly, as on a file.
    assert_eq!(
        code(call(
            &mut link,
            "element",
            json!({ "id": "G3", "extra": 1 })
        )),
        "AF-MCP-011"
    );
    // A finding filed from its packet lands in the desktop's review, with
    // its client.
    let packet = answer(call(&mut link, "review_packet", json!({ "node": "G3" })));
    let pass = &packet["packet"]["passes"][0];
    let filed = answer(call(
        &mut link,
        "file_finding",
        json!({
            "packet": packet["packet_ref"],
            "pass": pass["id"],
            "guidelines": [pass["guideline_ids"][0]],
            "problem": "Vague."
        }),
    ));
    assert_eq!(filed["finding"], "F1", "{filed}");
    let review = answer(call(&mut link, "review", json!({})));
    assert_eq!(review["findings"][0]["client"], "scripted", "{review}");
    drop(link);
    server.stop();
    let _ = std::fs::remove_dir_all(&dir);
}
