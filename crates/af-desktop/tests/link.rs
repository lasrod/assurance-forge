//! The desktop's side of the link (milestone 5, step 2, DL2, DL5 to DL11):
//! af-mcp's calls answered by the desktop's own core over a real pipe or
//! socket, once the user has let the client read and file.

use std::sync::{Arc, Mutex, PoisonError};

use af_agent::grants::Answer;
use af_api::contract::OpenResult;
use af_desktop::link::AgentEvent;
use af_desktop::{Args, Desktop};
use af_link::{Call, Found, Reply, Server, find};
use serde_json::{Value, json};

fn call(link: &mut af_link::Link, session: &str, tool: &str, arguments: Value) -> Reply {
    link.call(&Call {
        tool: tool.to_owned(),
        arguments: Some(arguments),
        client: Some("scripted".to_owned()),
        title: Some("Scripted client".to_owned()),
        session: Some(session.to_owned()),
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

fn refused(reply: Reply) -> (String, Vec<String>) {
    match reply {
        Reply::Refused { code, arguments } => (code, arguments),
        Reply::Answer { answer } => panic!("answered: {answer}"),
    }
}

struct Open {
    desktop: Arc<Mutex<Desktop>>,
    server: Server,
    dir: std::path::PathBuf,
}

/// The desktop with the sample open and the link listening in a folder of
/// its own.
fn open(test: &str) -> Open {
    let sample = format!(
        "{}/../../testdata/sacm/prechecks.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    let (desktop, _) = Desktop::start(&Args {
        file: Some(sample.into()),
        smoke: false,
    });
    let desktop = Arc::new(Mutex::new(desktop));
    let dir = std::env::temp_dir().join(format!("af-desktop-{test}-{}", std::process::id()));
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
    Open {
        desktop,
        server,
        dir,
    }
}

impl Open {
    fn link(&self) -> af_link::Link {
        match find(&self.dir) {
            Found::One(link) => link,
            _ => panic!("one application"),
        }
    }

    fn answer(&self, id: &str, given: Answer) {
        self.desktop
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .answer_ask(id, given)
            .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    }

    fn events(&self) -> Vec<AgentEvent> {
        self.desktop
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take_agent_events()
    }
}

impl Drop for Open {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

#[test]
fn an_agent_reads_and_files_only_as_the_user_lets_it() {
    let open = open("grants");
    let mut link = open.link();
    // Before reading is granted: the mode and whether a case is open, never
    // its name (DL6).
    let status = answer(call(&mut link, "s1", "status", json!({})));
    assert_eq!(status["mode"], "application");
    assert_eq!(status["case_open"], true);
    assert_eq!(status["case"], Value::Null, "{status}");
    // The catalogue needs no grant.
    assert!(matches!(
        call(&mut link, "s1", "guidelines", json!({ "ids": ["CL.1"] })),
        Reply::Answer { .. }
    ));
    // A case tool asks the user, and says so with the ask's id.
    let (code, asked) = refused(call(&mut link, "s1", "case_overview", json!({})));
    assert_eq!(code, "AF-MCP-004");
    let id = asked[0].clone();
    let agents = open
        .desktop
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .agents();
    assert_eq!(agents.asks.len(), 1);
    // Asked by its name, which grants are kept by, and shown by its title.
    assert_eq!(agents.asks[0].client, "scripted");
    assert_eq!(agents.asks[0].title.as_deref(), Some("Scripted client"));
    assert!(open.events().contains(&AgentEvent::Changed));
    let outcome = answer(call(&mut link, "s1", "outcome", json!({ "request": id })));
    assert_eq!(outcome["outcome"], "waiting");

    // Once: this session reads; the status names the case for it.
    open.answer(&id, Answer::Once);
    assert_eq!(
        answer(call(&mut link, "s1", "outcome", json!({ "request": id })))["outcome"],
        "allowed"
    );
    let overview = answer(call(&mut link, "s1", "case_overview", json!({})));
    assert_eq!(overview["of"]["case"], "prechecks.sacm.xmi");
    assert_eq!(overview["of"]["mode"], "application");
    assert!(
        overview["of"]["state"]
            .as_str()
            .is_some_and(|state| state.starts_with(&open.server.record().instance)),
        "{overview}"
    );
    let status = answer(call(&mut link, "s1", "status", json!({})));
    assert_eq!(status["case"], "prechecks.sacm.xmi");
    // Another session of the client is asked again.
    assert_eq!(
        refused(call(&mut link, "s2", "case_overview", json!({}))).0,
        "AF-MCP-004"
    );

    // What is open and saved is the user's (DL11), granted or not.
    for tool in ["cases", "save_review"] {
        assert_eq!(
            refused(call(&mut link, "s1", tool, json!({}))).0,
            "AF-MCP-013"
        );
    }
    // Read strictly, as on a file.
    assert_eq!(
        refused(call(
            &mut link,
            "s1",
            "element",
            json!({ "id": "G3", "extra": 1 })
        ))
        .0,
        "AF-MCP-011"
    );

    // Filing is asked apart, the first time (DL7).
    let packet = answer(call(
        &mut link,
        "s1",
        "review_packet",
        json!({ "node": "G3" }),
    ));
    let pass = &packet["packet"]["passes"][0];
    let finding = json!({
        "packet": packet["packet_ref"],
        "pass": pass["id"],
        "guidelines": [pass["guideline_ids"][0]],
        "problem": "Vague."
    });
    let (code, asked) = refused(call(&mut link, "s1", "file_finding", finding.clone()));
    assert_eq!(code, "AF-MCP-009");
    open.answer(&asked[0], Answer::Always);
    let _ = open.events();
    let filed = answer(call(&mut link, "s1", "file_finding", finding));
    assert_eq!(filed["finding"], "F1", "{filed}");
    // The page is told what was filed, by whom, on what (DL8).
    let told: Vec<AgentEvent> = open.events();
    assert!(
        told.iter().any(|event| matches!(
            event,
            AgentEvent::Filed(filed)
                if filed.client == "Scripted client"
                    && filed.kind == "finding"
                    && filed.id.as_deref() == Some("F1")
                    && filed.node.as_deref() == Some("G3")
        )),
        "{told:?}"
    );
    // Stamped as people are shown it.
    let review = answer(call(&mut link, "s1", "review", json!({})));
    assert_eq!(
        review["findings"][0]["client"], "Scripted client",
        "{review}"
    );

    // The application lists the client, its grants and its requests (DL10),
    // and keeps the client always allowed to file.
    let agents = open
        .desktop
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .agents();
    let client = &agents.clients[0];
    assert_eq!(client.name, "scripted");
    assert_eq!(client.title.as_deref(), Some("Scripted client"));
    assert!(client.reads && client.files);
    assert!(
        client
            .requests
            .iter()
            .any(|request| request.tool == "file_finding"
                && request.code.as_deref() == Some("AF-MCP-009"))
    );
    assert_eq!(agents.always, vec!["scripted"]);
}

#[test]
fn not_now_refuses_until_the_case_is_opened_again() {
    let open = open("not-now");
    let mut link = open.link();
    let (_, asked) = refused(call(&mut link, "s1", "review", json!({})));
    open.answer(&asked[0], Answer::NotNow);
    assert_eq!(
        refused(call(&mut link, "s1", "review", json!({}))),
        ("AF-MCP-005".to_owned(), Vec::new())
    );
    // The case opened again: asked again.
    let sample = format!(
        "{}/../../testdata/sacm/prechecks.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    let _ = open
        .desktop
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .open_path(std::path::Path::new(&sample));
    assert_eq!(
        refused(call(&mut link, "s1", "review", json!({}))).0,
        "AF-MCP-004"
    );
}

#[test]
fn turned_off_the_link_stops_and_what_was_granted_goes() {
    let open = open("off");
    let mut link = open.link();
    let (_, asked) = refused(call(&mut link, "s1", "review", json!({})));
    open.answer(&asked[0], Answer::WhileOpen);
    assert!(matches!(
        call(&mut link, "s1", "review", json!({})),
        Reply::Answer { .. }
    ));
    let mut desktop = open.desktop.lock().unwrap_or_else(PoisonError::into_inner);
    // On with a link that starts: it listens; off: it does not, and the
    // grant is gone; the clients always allowed to file are the page's.
    let dir = open.dir.join("own");
    desktop.set_agents(true, vec!["Codex".to_owned()], || {
        Server::start(
            &dir,
            "0.0.0-test",
            Arc::new(|_: &str, _: Call| Reply::Answer {
                answer: Value::Null,
            }),
        )
    });
    assert!(desktop.agents().listening);
    assert_eq!(desktop.agents().always, vec!["Codex"]);
    desktop.set_agents(false, vec!["Codex".to_owned()], || {
        Err(std::io::Error::other("not started when off"))
    });
    let agents = desktop.agents();
    assert!(!agents.on && !agents.listening);
    assert!(!agents.clients[0].reads, "{agents:?}");
    // A link that cannot start says so.
    desktop.set_agents(true, Vec::new(), || Err(std::io::Error::other("no")));
    assert_eq!(desktop.agents().failed.as_deref(), Some("link-failed"));
}

#[test]
fn a_preview_is_a_read_and_files_nothing() {
    let open = open("preview");
    let mut link = open.link();
    let (_, asked) = refused(call(&mut link, "s1", "case_overview", json!({})));
    open.answer(&asked[0], Answer::Once);
    let overview = answer(call(&mut link, "s1", "case_overview", json!({})));
    let _ = open.events();
    // Previewed with reading allowed, filing not: answered, nothing asked,
    // and the page told of no filing.
    let preview = answer(call(
        &mut link,
        "s1",
        "propose",
        json!({
            "commands": [{ "command": "setText", "element": "G3", "field": "Statement",
                           "text": "The brake stops the car.", "language": "en" }],
            "state": overview["of"]["state"], "preview": true
        }),
    ));
    assert_eq!(preview["proposal"], Value::Null, "{preview}");
    assert!(
        !open
            .events()
            .iter()
            .any(|event| matches!(event, AgentEvent::Filed(_)))
    );
    let agents = open
        .desktop
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .agents();
    assert!(agents.asks.is_empty(), "{agents:?}");
}

#[test]
fn with_no_case_open_nothing_is_asked_and_polls_are_not_listed() {
    let open = open("closed");
    open.desktop
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .close();
    let mut link = open.link();
    assert_eq!(
        refused(call(&mut link, "s1", "review", json!({}))),
        ("AF-MCP-001".to_owned(), Vec::new())
    );
    let status = answer(call(&mut link, "s1", "status", json!({})));
    assert_eq!(status["case_open"], false);
    for _ in 0..3 {
        let _ = call(&mut link, "s1", "outcome", json!({ "request": "A1" }));
    }
    let agents = open
        .desktop
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .agents();
    assert!(agents.asks.is_empty());
    // The review call is listed; status and outcome, polls, are not.
    let tools: Vec<&str> = agents.clients[0]
        .requests
        .iter()
        .map(|request| request.tool.as_str())
        .collect();
    assert_eq!(tools, vec!["review"]);
    // A call without a session is not af-mcp's.
    let reply = link
        .call(&Call {
            tool: "review".to_owned(),
            arguments: None,
            client: Some("scripted".to_owned()),
            title: None,
            session: None,
            at: 1.0,
        })
        .unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(
        refused(reply),
        ("AF-MCP-011".to_owned(), vec!["session".to_owned()])
    );
}

#[test]
fn a_dropped_case_is_named_as_the_page_read_it() {
    let open = open("dropped");
    let sample = format!(
        "{}/../../testdata/sacm/prechecks.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    let bytes = std::fs::read(&sample).unwrap_or_else(|error| panic!("{error}"));
    let _ = open
        .desktop
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .open_unplaced_named(&bytes, Some("ブレーキ.sacm.xmi".to_owned()));
    let mut link = open.link();
    let (_, asked) = refused(call(&mut link, "s1", "review", json!({})));
    open.answer(&asked[0], Answer::Once);
    assert_eq!(
        answer(call(&mut link, "s1", "review", json!({})))["of"]["case"],
        "ブレーキ.sacm.xmi"
    );
    // As the page sends it, percent-encoded.
    assert_eq!(
        af_desktop::percent_decoded("%E3%83%96%E3%83%AC%E3%83%BC%E3%82%AD.sacm.xmi").as_deref(),
        Some("ブレーキ.sacm.xmi")
    );
    assert_eq!(af_desktop::percent_decoded("%E3%8"), None);
}

#[test]
fn a_new_case_is_the_open_case_an_agent_sees() {
    let open = open("new-case");
    let mut link = open.link();
    // Granted on the sample first: a new case is another case (DL6).
    let (_, asked) = refused(call(&mut link, "s1", "case_overview", json!({})));
    open.answer(&asked[0], Answer::WhileOpen);
    assert_eq!(
        answer(call(&mut link, "s1", "status", json!({})))["case"],
        "prechecks.sacm.xmi"
    );
    let result = open
        .desktop
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .new_case(
            "New case.sacm.xmi".to_owned(),
            "New assurance case",
            "Argument",
        );
    assert!(matches!(result, OpenResult::Opened { .. }), "{result:?}");
    {
        let desktop = open.desktop.lock().unwrap_or_else(PoisonError::into_inner);
        // No file: Save is Save As… (S6), and nothing is lost yet.
        assert_eq!(desktop.save_path(), None);
        assert!(!desktop.is_modified());
    }
    assert!(open.events().contains(&AgentEvent::Changed));
    // Open, and not named until the user lets the agent read it again.
    let status = answer(call(&mut link, "s1", "status", json!({})));
    assert_eq!(status["case_open"], true);
    assert_eq!(status["case"], Value::Null, "{status}");
    let (code, asked) = refused(call(&mut link, "s1", "case_overview", json!({})));
    assert_eq!(code, "AF-MCP-004");
    open.answer(&asked[0], Answer::Once);
    let status = answer(call(&mut link, "s1", "status", json!({})));
    assert_eq!(status["case"], "New case.sacm.xmi");
    let overview = answer(call(&mut link, "s1", "case_overview", json!({})));
    assert_eq!(overview["of"]["case"], "New case.sacm.xmi", "{overview}");
    let goals: Vec<&Value> = overview["nodes"]
        .as_array()
        .map(|counts| {
            counts
                .iter()
                .filter(|count| count["name"] == "goal")
                .collect()
        })
        .unwrap_or_default();
    assert_eq!(goals.len(), 1, "{overview}");
    assert_eq!(goals[0]["count"], 1, "{overview}");
    let tree = answer(call(&mut link, "s1", "argument_tree", json!({})));
    assert_eq!(tree["rows"][0]["node"]["identifier"], "G1", "{tree}");
    assert_eq!(tree["rows"].as_array().map(Vec::len), Some(1), "{tree}");
}

#[test]
fn review_request_reads_what_the_user_asked_and_the_selection_once_granted() {
    let open = open("review-request");
    let mut link = open.link();
    // Of the case: read only once the user lets the client read (DL6).
    let (code, asked) = refused(call(&mut link, "s1", "review_request", json!({})));
    assert_eq!(code, "AF-MCP-004");
    open.answer(&asked[0], Answer::Once);
    // Nothing asked yet, nothing selected.
    let none = answer(call(&mut link, "s1", "review_request", json!({})));
    assert_eq!(none["of"]["mode"], "application", "{none}");
    assert_eq!(none["request"], Value::Null, "{none}");
    assert_eq!(none["selected"], Value::Null, "{none}");
    // The page tells the shell the user's request and selection (DL16).
    let request = af_api::contract::ReviewAsk {
        id: "R1".to_owned(),
        scope: af_api::contract::ReviewScope::Branch,
        nodes: vec!["G2".to_owned(), "G4".to_owned(), "Sn1".to_owned()],
        at: 1_764_000_000_000.0,
    };
    open.desktop
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .tell_agents(Some(&request), Some("G3".to_owned()));
    let read = answer(call(&mut link, "s1", "review_request", json!({})));
    assert_eq!(read["request"]["id"], "R1", "{read}");
    assert_eq!(read["request"]["scope"], "branch", "{read}");
    assert_eq!(read["request"]["at"], 1_764_000_000_000_u64, "{read}");
    let nodes: Vec<(&str, &str)> = read["request"]["nodes"]
        .as_array()
        .map(|nodes| {
            nodes
                .iter()
                .map(|node| {
                    (
                        node["identifier"].as_str().unwrap_or_default(),
                        node["kind"].as_str().unwrap_or_default(),
                    )
                })
                .collect()
        })
        .unwrap_or_default();
    assert_eq!(
        nodes,
        [("G2", "goal"), ("G4", "goal"), ("Sn1", "solution")],
        "{read}"
    );
    // Each with the profile its packet is of.
    assert_eq!(read["request"]["nodes"][0]["profile"], "claim_review");
    assert_eq!(read["selected"]["id"], "G3", "{read}");
    assert_eq!(read["selected"]["identifier"], "G3", "{read}");
    assert_eq!(read["selected"]["kind"], "goal", "{read}");
    // Named, as the user may name it: the active one is answered, and one
    // the user has asked again since is refused (DL17).
    let named = answer(call(
        &mut link,
        "s1",
        "review_request",
        json!({ "request": "R1" }),
    ));
    assert_eq!(named["request"]["id"], "R1", "{named}");
    let again = af_api::contract::ReviewAsk {
        id: "R2".to_owned(),
        scope: af_api::contract::ReviewScope::Element,
        nodes: vec!["G2".to_owned()],
        at: 1_764_000_000_001.0,
    };
    open.desktop
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .tell_agents(Some(&again), Some("G2".to_owned()));
    let (code, arguments) = refused(call(
        &mut link,
        "s1",
        "review_request",
        json!({ "request": "R1" }),
    ));
    assert_eq!(
        (code.as_str(), arguments),
        ("AF-MCP-018", vec!["R1".to_owned(), "R2".to_owned()])
    );
    open.desktop
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .tell_agents(Some(&request), Some("G3".to_owned()));
    // Withdrawn in the Review tab: the page tells none, and none is given.
    open.desktop
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .tell_agents(None, Some("G3".to_owned()));
    let withdrawn = answer(call(&mut link, "s1", "review_request", json!({})));
    assert_eq!(withdrawn["request"], Value::Null, "{withdrawn}");
    assert_eq!(withdrawn["selected"]["id"], "G3", "{withdrawn}");
    let (code, arguments) = refused(call(
        &mut link,
        "s1",
        "review_request",
        json!({ "request": "R1" }),
    ));
    assert_eq!(
        (code.as_str(), arguments),
        ("AF-MCP-018", vec!["R1".to_owned()])
    );
    open.desktop
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .tell_agents(Some(&request), Some("G3".to_owned()));
    // A read: the page is told of no filing.
    assert!(
        !open
            .events()
            .iter()
            .any(|event| matches!(event, AgentEvent::Filed(_)))
    );
    // Another case opened: the request and the selection go with the old one.
    let sample = format!(
        "{}/../../testdata/sacm/prechecks.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    let _ = open
        .desktop
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .open_path(std::path::Path::new(&sample));
    let (_, asked) = refused(call(&mut link, "s1", "review_request", json!({})));
    open.answer(&asked[0], Answer::Once);
    let gone = answer(call(&mut link, "s1", "review_request", json!({})));
    assert_eq!(gone["request"], Value::Null, "{gone}");
    assert_eq!(gone["selected"], Value::Null, "{gone}");
}

#[test]
fn an_agent_files_while_the_user_looks_at_a_proposal() {
    let open = open("while-open");
    let mut link = open.link();
    let (_, asked) = refused(call(&mut link, "s1", "case_overview", json!({})));
    open.answer(&asked[0], Answer::Always);
    let state = answer(call(&mut link, "s1", "case_overview", json!({})))["of"]["state"].clone();
    // The user opens a proposal in the window (PP3).
    {
        let mut desktop = open.desktop.lock().unwrap_or_else(PoisonError::into_inner);
        assert!(!matches!(
            desktop.core_mut().start_proposal(None, None, 0.0),
            af_api::contract::EditResult::Refused { .. }
        ));
    }
    let _ = open.events();
    // The agent's finding and proposal are taken, against the case (AU5),
    // and the page is told of each (DL8).
    let packet = answer(call(
        &mut link,
        "s1",
        "review_packet",
        json!({ "node": "G3" }),
    ));
    let pass = &packet["packet"]["passes"][0];
    let finding = json!({
        "packet": packet["packet_ref"],
        "pass": pass["id"],
        "guidelines": [pass["guideline_ids"][0]],
        "problem": "Vague."
    });
    let (code, asked) = refused(call(&mut link, "s1", "file_finding", finding.clone()));
    assert_eq!(code, "AF-MCP-009");
    open.answer(&asked[0], Answer::Always);
    // The user types in the proposal after the agent read its packet and
    // state: the case did not change, so neither did they.
    {
        let mut desktop = open.desktop.lock().unwrap_or_else(PoisonError::into_inner);
        assert!(matches!(
            desktop.core_mut().set_text(
                "G3",
                af_api::contract::TextField::Statement,
                "Typed in the proposal."
            ),
            af_api::contract::EditResult::Applied { .. }
        ));
    }
    let _ = open.events();
    let filed = answer(call(&mut link, "s1", "file_finding", finding));
    assert_eq!(filed["finding"], "F1", "{filed}");
    let proposed = answer(call(
        &mut link,
        "s1",
        "propose",
        json!({
            "state": state,
            "commands": [{ "command": "setText", "element": "G1", "field": "Statement",
                "text": "Proposed while the user looks.", "language": "en" }]
        }),
    ));
    assert_eq!(proposed["proposal"], "P2", "{proposed}");
    let told: Vec<(String, Option<String>)> = open
        .events()
        .into_iter()
        .filter_map(|event| match event {
            AgentEvent::Filed(filed) => Some((filed.kind, filed.id)),
            _ => None,
        })
        .collect();
    assert_eq!(
        told,
        [
            ("finding".to_owned(), Some("F1".to_owned())),
            ("proposal".to_owned(), Some("P2".to_owned()))
        ]
    );
    // The user's proposal is still open.
    let mut desktop = open.desktop.lock().unwrap_or_else(PoisonError::into_inner);
    let review = desktop
        .core_mut()
        .review()
        .unwrap_or_else(|| panic!("review"));
    assert_eq!(review.open.as_deref(), Some("P1"));
    // And still holds what the user typed.
    assert_eq!(
        desktop
            .core_mut()
            .proposing()
            .map(|shown| shown.changed.len()),
        Some(1)
    );
}

#[test]
fn an_agent_builds_a_proposal_on_another_over_the_link() {
    let open = open("chain");
    let mut link = open.link();
    let (_, asked) = refused(call(&mut link, "s1", "case_overview", json!({})));
    open.answer(&asked[0], Answer::Always);
    let state = answer(call(&mut link, "s1", "case_overview", json!({})))["of"]["state"].clone();
    let add = json!({ "command": "add", "parent": "G3", "kind": "Goal", "package": null });
    let preview = answer(call(
        &mut link,
        "s1",
        "propose",
        json!({ "state": state, "commands": [add], "preview": true }),
    ));
    let goal = preview["created"][0][0].clone();
    let (code, asked) = refused(call(
        &mut link,
        "s1",
        "propose",
        json!({ "state": state, "commands": [add] }),
    ));
    assert_eq!(code, "AF-MCP-009");
    open.answer(&asked[0], Answer::Always);
    let first = answer(call(
        &mut link,
        "s1",
        "propose",
        json!({ "state": state, "commands": [add] }),
    ));
    assert_eq!(first["proposal"], "P1", "{first}");
    // A Solution under the Goal P1 proposes, built on P1 (AU4).
    let solution = json!({ "command": "add", "parent": goal, "kind": "Solution", "package": null });
    let second = answer(call(
        &mut link,
        "s1",
        "propose",
        json!({ "state": state, "commands": [solution], "after": "P1" }),
    ));
    assert_eq!(second["proposal"], "P2", "{second}");
    let review = answer(call(&mut link, "s1", "review", json!({})));
    let after: Vec<Value> = review["proposals"]
        .as_array()
        .map(|all| all.iter().map(|each| each["after"].clone()).collect())
        .unwrap_or_default();
    assert_eq!(after, [Value::Null, json!("P1")], "{review}");
    // Not on the proposal the user has open, which may change as they look.
    {
        let mut desktop = open.desktop.lock().unwrap_or_else(PoisonError::into_inner);
        assert!(matches!(
            desktop.core_mut().open_proposal("P1"),
            af_api::contract::EditResult::Shown { .. }
        ));
    }
    let (code, arguments) = refused(call(
        &mut link,
        "s1",
        "propose",
        json!({ "state": state, "commands": [solution], "after": "P1" }),
    ));
    assert_eq!(
        (code.as_str(), arguments),
        ("AF-MCP-015", vec!["P1".to_owned()])
    );
}

#[test]
fn an_agent_proposes_from_a_state_before_the_users_change_over_the_link() {
    let open = open("older-state");
    let mut link = open.link();
    let (_, asked) = refused(call(&mut link, "s1", "case_overview", json!({})));
    open.answer(&asked[0], Answer::Always);
    let then = answer(call(&mut link, "s1", "case_overview", json!({})))["of"]["state"].clone();
    let rename = json!({ "command": "setText", "element": "G1", "field": "Name",
        "text": "Top", "language": "en" });
    let (code, asked) = refused(call(
        &mut link,
        "s1",
        "propose",
        json!({ "state": then, "commands": [rename] }),
    ));
    assert_eq!(code, "AF-MCP-009");
    open.answer(&asked[0], Answer::Always);
    // The user changes G3 in the window after the agent read the case.
    {
        let mut desktop = open.desktop.lock().unwrap_or_else(PoisonError::into_inner);
        assert!(matches!(
            desktop
                .core_mut()
                .set_text("G3", af_api::contract::TextField::Name, "Braking"),
            af_api::contract::EditResult::Applied { .. }
        ));
    }
    let now = answer(call(&mut link, "s1", "case_overview", json!({})))["of"]["state"].clone();
    assert_ne!(now, then);
    // From the earlier state: G1 is taken against the case now (AU6), a
    // Solution under G3 refused with why.
    let proposed = answer(call(
        &mut link,
        "s1",
        "propose",
        json!({ "state": then, "commands": [rename] }),
    ));
    assert_eq!(proposed["proposal"], "P1", "{proposed}");
    assert_eq!(proposed["of"]["state"], now, "{proposed}");
    let solution = json!({ "command": "add", "parent": "G3", "kind": "Solution", "package": null });
    let (code, arguments) = refused(call(
        &mut link,
        "s1",
        "propose",
        json!({ "state": then, "commands": [solution] }),
    ));
    assert_eq!(code, "AF-MCP-006");
    assert_eq!(
        arguments[2..],
        ["conflict".to_owned(), "G3".to_owned(), "G3".to_owned()],
        "{arguments:?}"
    );
}
