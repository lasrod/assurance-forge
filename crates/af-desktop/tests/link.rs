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

/// `tool` called over the link: an answer is checked to be what the tool's
/// output schema says, which af-mcp lists and passes the answer on under
/// (#1129). But `cited_file`'s: the desktop gives af-mcp the location, and
/// af-mcp reads the file and answers the agent (#1025).
fn call(link: &mut af_link::Link, session: &str, tool: &str, arguments: Value) -> Reply {
    let reply = link
        .call(&Call {
            tool: tool.to_owned(),
            arguments: Some(arguments),
            client: Some("scripted".to_owned()),
            title: Some("Scripted client".to_owned()),
            session: Some(session.to_owned()),
            at: 1_764_000_000_000.0,
        })
        .unwrap_or_else(|error| panic!("{tool}: {error}"));
    if let Reply::Answer { answer } = &reply
        && tool != "cited_file"
        && af_agent::tool(tool).is_some()
        && let Err(wrong) = af_agent::conforms::answer(tool, answer)
    {
        panic!("{tool} answered {answer}, not its output schema: {wrong:?}");
    }
    reply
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
    record: af_link::Record,
    dir: std::path::PathBuf,
}

/// The desktop with the sample open and the link listening in a folder of
/// its own.
fn open(test: &str) -> Open {
    let sample = format!(
        "{}/../../testdata/sacm/prechecks.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    open_file(test, sample.into())
}

/// The desktop with the case `file` open and the link listening in a folder
/// of its own.
fn open_file(test: &str, file: std::path::PathBuf) -> Open {
    let (desktop, _) = Desktop::start(&Args {
        file: Some(file),
        smoke: false,
    });
    let desktop = Arc::new(Mutex::new(desktop));
    let dir = std::env::temp_dir().join(format!("af-desktop-{test}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let shared = Arc::clone(&desktop);
    let hearing = Arc::clone(&desktop);
    let start = || {
        Server::start_with(
            &dir,
            "0.0.0-test",
            Arc::new(move |instance: &str, call: Call| {
                shared
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .link_reply(instance, call)
            }),
            af_link::Limits::default(),
            None,
            Some(Arc::new(move |instance: &str, session: &str| {
                hearing
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .agent_session_ended(instance, session);
            })),
        )
    };
    let record = turn_on(&desktop, start);
    Open {
        desktop,
        record,
        dir,
    }
}

/// Agents (MCP) on, over the link `start` starts: its record.
fn turn_on(
    desktop: &Mutex<Desktop>,
    start: impl FnOnce() -> std::io::Result<Server>,
) -> af_link::Record {
    let mut record = None;
    desktop
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .set_agents(true, Vec::new(), || {
            let server = start()?;
            record = Some(server.record().clone());
            Ok(server)
        });
    record.unwrap_or_else(|| panic!("the link did not start"))
}

fn turn_off(desktop: &Mutex<Desktop>) {
    desktop
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .set_agents(false, Vec::new(), || Err(std::io::Error::other("off")));
}

impl Open {
    fn link(&self) -> af_link::Link {
        match find(&self.dir) {
            Found::One(link) => link,
            _ => panic!("one application"),
        }
    }

    fn answer(&self, id: &str, given: Answer) {
        self.answer_with_library(id, given, false);
    }

    /// The user's answer, with the pattern library included or not (TP15,
    /// #900).
    fn answer_with_library(&self, id: &str, given: Answer, library: bool) {
        self.desktop
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .answer_ask(id, given, library)
            .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    }

    fn events(&self) -> Vec<AgentEvent> {
        self.desktop
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take_agent_events()
    }
}

/// The desktop has the link, whose handler has the desktop: neither would go.
impl Drop for Open {
    fn drop(&mut self) {
        turn_off(&self.desktop);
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
            .is_some_and(|state| state.starts_with(&open.record.instance)),
        "{overview}"
    );
    let status = answer(call(&mut link, "s1", "status", json!({})));
    assert_eq!(status["case"], "prechecks.sacm.xmi");
    // Another session of the client is asked again.
    assert_eq!(
        refused(call(&mut link, "s2", "case_overview", json!({}))).0,
        "AF-MCP-004"
    );

    // What is open is the user's (DL11), granted or not.
    assert_eq!(
        refused(call(&mut link, "s1", "cases", json!({}))).0,
        "AF-MCP-013"
    );
    // Saving is asked apart (SG7 of the agent save plan); not answered
    // here, so nothing is written.
    assert_eq!(
        refused(call(&mut link, "s1", "save_review", json!({}))).0,
        "AF-MCP-032"
    );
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
        "guideline": pass["guideline_ids"][0],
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
    // One with no place for its socket says which (#1204).
    desktop.set_agents(
        true,
        Vec::new(),
        || Err(af_link::NoPlace::NotPrivate.into()),
    );
    assert_eq!(
        desktop.agents().failed.as_deref(),
        Some("link-socket-folder")
    );
    desktop.set_agents(true, Vec::new(), || Err(af_link::NoPlace::TooLong.into()));
    assert_eq!(
        desktop.agents().failed.as_deref(),
        Some("link-socket-too-long")
    );
}

/// The call of session `s1` to read, as its link hands it over.
fn asks_to_read() -> Call {
    Call {
        tool: "review".to_owned(),
        arguments: Some(json!({})),
        client: Some("scripted".to_owned()),
        title: None,
        session: Some("s1".to_owned()),
        at: 1_764_000_000_000.0,
    }
}

#[test]
fn a_call_that_waited_as_agents_were_turned_off_asks_nothing() {
    // #1737: past the link's own check, it waits for the desktop's lock.
    // Turned on again before it has it, the link is another.
    let open = open("off-waiting");
    let old = open.record.instance.clone();
    let mut desktop = open.desktop.lock().unwrap_or_else(PoisonError::into_inner);
    let dir = open.dir.join("on");
    for on in [false, true] {
        desktop.set_agents(false, Vec::new(), || Err(std::io::Error::other("off")));
        if on {
            desktop.set_agents(true, Vec::new(), || {
                Server::start(
                    &dir,
                    "0.0.0-test",
                    Arc::new(|_: &str, _: Call| Reply::Answer {
                        answer: Value::Null,
                    }),
                )
            });
            assert!(desktop.agents().listening);
        }
        let _ = desktop.take_agent_events();
        assert_eq!(
            refused(desktop.link_reply(&old, asks_to_read())).0,
            "AF-MCP-014"
        );
        let agents = desktop.agents();
        assert!(agents.asks.is_empty(), "{on} {agents:?}");
        assert!(agents.clients.is_empty(), "{on} {agents:?}");
        assert!(desktop.take_agent_events().is_empty());
    }
}

#[test]
fn a_session_that_ended_on_a_link_turned_off_takes_no_question_of_the_next() {
    // #1761: the old link saw it end just before, and waited for the lock.
    let open = open("ended-off-on");
    let old = open.record.instance.clone();
    turn_off(&open.desktop);
    let dir = open.dir.join("on");
    let new = turn_on(&open.desktop, || {
        Server::start(
            &dir,
            "0.0.0-test",
            Arc::new(|_: &str, _: Call| Reply::Answer {
                answer: Value::Null,
            }),
        )
    });
    let mut desktop = open.desktop.lock().unwrap_or_else(PoisonError::into_inner);
    let _ = refused(desktop.link_reply(&new.instance, asks_to_read()));
    desktop.agent_session_ended(&old, "s1");
    assert_eq!(desktop.agents().asks.len(), 1);
    desktop.agent_session_ended(&new.instance, "s1");
    assert!(desktop.agents().asks.is_empty());
}

#[test]
fn a_session_that_ends_takes_its_question_with_it_and_the_page_is_told() {
    // #1761.
    let open = open("session-ends");
    let mut link = open.link();
    let _ = refused(call(&mut link, "s1", "review", json!({})));
    assert_eq!(link.stay("s1").ok(), Some(true));
    let mut other = open.link();
    let (_, asked) = refused(call(&mut other, "s2", "review", json!({})));
    let _ = open.events();
    drop(link);
    let waiting = || -> Vec<String> {
        let desktop = open.desktop.lock().unwrap_or_else(PoisonError::into_inner);
        desktop
            .agents()
            .asks
            .iter()
            .map(|ask| ask.id.clone())
            .collect()
    };
    let until = std::time::Instant::now() + std::time::Duration::from_secs(5);
    while waiting().len() > 1 && std::time::Instant::now() < until {
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    assert_eq!(waiting(), asked);
    assert!(open.events().contains(&AgentEvent::Changed));
}

#[test]
fn what_was_allowed_for_a_session_ends_when_its_af_mcp_does_and_not_with_a_call() {
    // #1815: the client was shown as reading until the case was closed.
    let open = open("session-grant");
    let mut link = open.link();
    let (_, asked) = refused(call(&mut link, "s1", "review", json!({})));
    assert_eq!(link.stay("s1").ok(), Some(true));
    let desktop = || open.desktop.lock().unwrap_or_else(PoisonError::into_inner);
    open.answer_with_library(&asked[0], Answer::Once, true);
    let reads = || {
        let agents = desktop().agents();
        let client = agents.clients.first().unwrap_or_else(|| panic!("a client"));
        (client.reads, client.library)
    };
    // A connection for each call, closed after it.
    for _ in 0..2 {
        let mut one = open.link();
        let reply = call(&mut one, "s1", "review", json!({}));
        assert!(matches!(reply, Reply::Answer { .. }), "{reply:?}");
    }
    std::thread::sleep(std::time::Duration::from_millis(300));
    assert_eq!(reads(), (true, true));
    let _ = open.events();
    drop(link);
    let until = std::time::Instant::now() + std::time::Duration::from_secs(5);
    while reads().0 && std::time::Instant::now() < until {
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    assert_eq!(reads(), (false, false));
    assert!(open.events().contains(&AgentEvent::Changed));
    // Reading allowed it again without the library: the library is not.
    let mut again = open.link();
    let (_, asked) = refused(call(&mut again, "s1", "review", json!({})));
    open.answer(&asked[0], Answer::Once);
    assert_eq!(reads(), (true, false));
}

#[test]
fn a_session_whose_end_is_not_heard_keeps_what_it_was_allowed_and_no_other_gets_it() {
    // DL14 (#1815): one past those whose connection is kept.
    let open = open("ninth-session");
    let mut kept = Vec::new();
    for n in 0..af_link::KEPT_AT_ONCE {
        let session = format!("s{n}");
        let mut link = open.link();
        let _ = refused(call(&mut link, &session, "review", json!({})));
        assert_eq!(link.stay(&session).ok(), Some(true), "{session}");
        kept.push(link);
    }
    let mut link = open.link();
    let (_, asked) = refused(call(&mut link, "ninth", "review", json!({})));
    assert_eq!(link.stay("ninth").ok(), Some(false));
    open.answer(&asked[0], Answer::Once);
    drop(link);
    // Another's end is heard meanwhile, so the ninth's would have been.
    let waiting = || {
        let desktop = open.desktop.lock().unwrap_or_else(PoisonError::into_inner);
        desktop.agents().asks.len()
    };
    assert_eq!(waiting(), af_link::KEPT_AT_ONCE);
    drop(kept.pop());
    let until = std::time::Instant::now() + std::time::Duration::from_secs(5);
    while waiting() == af_link::KEPT_AT_ONCE && std::time::Instant::now() < until {
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    assert_eq!(waiting(), af_link::KEPT_AT_ONCE - 1);
    let reply = call(&mut open.link(), "ninth", "review", json!({}));
    assert!(matches!(reply, Reply::Answer { .. }), "{reply:?}");
    let (code, _) = refused(call(&mut open.link(), "tenth", "review", json!({})));
    assert_eq!(code, "AF-MCP-004");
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
fn au7_review_changes_says_the_questions_answered_since_and_is_not_listed() {
    let open = open("review-changes");
    let mut link = open.link();
    let (_, asked) = refused(call(&mut link, "s1", "case_overview", json!({})));
    open.answer(&asked[0], Answer::WhileOpen);
    let state = answer(call(&mut link, "s1", "case_overview", json!({})))["of"]["state"].clone();
    let since = answer(call(&mut link, "s1", "review", json!({})))["since"].clone();
    // Filing is asked after the place was given.
    let proposed = json!({
        "commands": [{ "command": "setText", "element": "G3", "field": "Statement",
                       "text": "Brakes stop the car.", "language": "en" }],
        "state": state,
    });
    let (code, filing) = refused(call(&mut link, "s1", "propose", proposed.clone()));
    assert_eq!(code, "AF-MCP-009");
    // While the user has not answered, nothing changed; the place now
    // holds the question waiting.
    let waiting = answer(call(
        &mut link,
        "s1",
        "review_changes",
        json!({ "since": since }),
    ));
    assert_eq!(waiting["changed"], false, "{waiting}");
    assert_eq!(waiting["answered"], json!([]));
    let place = waiting["since"].as_str().unwrap_or_default().to_owned();
    assert!(place.ends_with(&format!(".{}", &filing[0][1..])), "{place}");
    open.answer(&filing[0], Answer::Once);
    // From either place, the question answered is a change.
    for from in [since.clone(), json!(place)] {
        let told = answer(call(
            &mut link,
            "s1",
            "review_changes",
            json!({ "since": from }),
        ));
        assert_eq!(told["changed"], true, "{told}");
        assert_eq!(
            told["answered"],
            json!([{ "request": filing[0], "outcome": "allowed" }]),
            "{told}"
        );
        // Told once: from the place it gives, nothing.
        let after = answer(call(
            &mut link,
            "s1",
            "review_changes",
            json!({ "since": told["since"] }),
        ));
        assert_eq!(after["changed"], false, "{after}");
    }
    // A place without the application's part is not one it gave.
    let core_part = since
        .as_str()
        .and_then(|since| since.split_once('~'))
        .map(|(core, _)| core);
    assert!(core_part.is_some(), "{since}");
    assert_eq!(
        refused(call(
            &mut link,
            "s1",
            "review_changes",
            json!({ "since": core_part })
        )),
        ("AF-MCP-012".to_owned(), vec!["since".to_owned()])
    );
    // A poll: not among the client's requests the user is shown (DL10).
    let agents = open
        .desktop
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .agents();
    let tools: Vec<&str> = agents.clients[0]
        .requests
        .iter()
        .map(|request| request.tool.as_str())
        .collect();
    assert!(!tools.contains(&"review_changes"), "{tools:?}");
    assert!(tools.contains(&"review"), "{tools:?}");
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

/// Where the agent is (step 2 of `docs/roadmap/review-progress.md`): the
/// desktop gives its page what agents did on the active review request,
/// as the link answered them, by ids only (DL10).
#[test]
fn the_page_is_given_where_the_agent_is_on_the_request() {
    let open = open("review-activity");
    let mut link = open.link();
    let activity = || {
        open.desktop
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .agents()
            .activity
    };
    let request = af_api::contract::ReviewAsk {
        id: "R1".to_owned(),
        scope: af_api::contract::ReviewScope::Branch,
        nodes: vec!["G2".to_owned(), "G4".to_owned()],
        at: 1_764_000_000_000.0,
    };
    open.desktop
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .tell_agents(Some(&request), None);
    assert_eq!(activity(), None, "asked, not picked up");
    let (_, asked) = refused(call(
        &mut link,
        "pass-1",
        "review_packet",
        json!({ "node": "G4" }),
    ));
    open.answer(&asked[0], Answer::Once);
    answer(call(
        &mut link,
        "pass-1",
        "review_packet",
        json!({ "node": "G4" }),
    ));
    let read = activity().unwrap_or_else(|| panic!("no activity"));
    assert_eq!(read.request, "R1");
    assert_eq!(read.client, "scripted");
    assert_eq!(read.title.as_deref(), Some("Scripted client"));
    assert_eq!(read.node.as_deref(), Some("G4"));
    assert_eq!(read.picked_up, 1_764_000_000_000.0);
    // The request gone: nothing.
    open.desktop
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .tell_agents(None, None);
    assert_eq!(activity(), None);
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
        "guideline": pass["guideline_ids"][0],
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
    // On the proposal the user has open too, as it is now (#974).
    {
        let mut desktop = open.desktop.lock().unwrap_or_else(PoisonError::into_inner);
        assert!(matches!(
            desktop.core_mut().open_proposal("P1"),
            af_api::contract::EditResult::Shown { .. }
        ));
    }
    let third = answer(call(
        &mut link,
        "s1",
        "propose",
        json!({ "state": state, "commands": [solution], "after": "P1" }),
    ));
    assert_eq!(third["proposal"], "P3", "{third}");
    // The user edits P1 and closes it: P3 is held stale until made again.
    {
        let mut desktop = open.desktop.lock().unwrap_or_else(PoisonError::into_inner);
        let goal = goal.as_str().unwrap_or_default().to_owned();
        assert!(matches!(
            desktop.core_mut().set_text(
                &goal,
                af_api::contract::TextField::Statement,
                "Reworded in P1."
            ),
            af_api::contract::EditResult::Applied { .. }
        ));
        assert!(matches!(
            desktop.core_mut().close_proposal(0.0),
            af_api::contract::EditResult::Shown { .. }
        ));
    }
    let review = answer(call(&mut link, "s1", "review", json!({})));
    let p3 = review["proposals"]
        .as_array()
        .and_then(|all| all.iter().find(|each| each["id"] == "P3"))
        .cloned()
        .unwrap_or_default();
    assert_eq!(p3["state"], "stale", "{review}");
    assert_eq!(p3["stale_reason"]["code"], "AF-REVIEW-034", "{review}");
    assert_eq!(
        p3["stale_reason"]["arguments"],
        json!(["P3", "P1"]),
        "{review}"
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
        ["conflict".to_owned(), "G3".to_owned()],
        "{arguments:?}"
    );
}

/// The security event log's lines in `folder` (SD13), once there are
/// `count`, waiting 5 seconds at most: the link's threads write them.
fn logged(folder: &std::path::Path, count: usize) -> Vec<Value> {
    let path = folder.join(af_desktop::security_log::FILE);
    let until = std::time::Instant::now() + std::time::Duration::from_secs(5);
    loop {
        let lines: Vec<Value> = std::fs::read_to_string(&path)
            .unwrap_or_default()
            .lines()
            .map(|line| serde_json::from_str(line).unwrap_or_else(|error| panic!("{error}")))
            .collect();
        if lines.len() >= count || std::time::Instant::now() > until {
            return lines;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
}

/// Each line's code.
fn codes(lines: &[Value]) -> Vec<&str> {
    lines
        .iter()
        .map(|line| line["code"].as_str().unwrap_or_default())
        .collect()
}

/// Whether `time` is UTC to the second, as `2026-12-08T21:04:05Z`.
fn utc(time: &Value) -> bool {
    time.as_str().is_some_and(|time| {
        time.len() == 20
            && time.ends_with('Z')
            && time.as_bytes()[10] == b'T'
            && time
                .bytes()
                .enumerate()
                .all(|(at, byte)| [4, 7, 10, 13, 16, 19].contains(&at) || byte.is_ascii_digit())
    })
}

#[test]
fn agents_turned_on_and_off_are_logged() {
    // SD13: agents turned on or off.
    let (mut desktop, _) = Desktop::start(&Args {
        file: None,
        smoke: false,
    });
    let dir = std::env::temp_dir().join(format!("af-desktop-log-on-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let log = dir.join("log");
    desktop.keep_security_log_in(log.clone());
    let links = dir.join("links");
    let start = || {
        Server::start(
            &links,
            "0.0.0-test",
            Arc::new(|_: &str, _: Call| Reply::Answer {
                answer: Value::Null,
            }),
        )
    };
    // A link that cannot start is not on: nothing is logged.
    desktop.set_agents(true, Vec::new(), || Err(std::io::Error::other("no")));
    desktop.set_agents(false, Vec::new(), start);
    desktop.set_agents(true, Vec::new(), start);
    // On again changes nothing: nothing more is logged.
    desktop.set_agents(true, Vec::new(), start);
    desktop.set_agents(false, Vec::new(), start);
    let lines = logged(&log, 2);
    assert_eq!(codes(&lines), ["AF-SEC-001", "AF-SEC-002"], "{lines:?}");
    for line in &lines {
        assert!(utc(&line["time"]), "{line}");
        assert_eq!(line["client"], Value::Null);
        assert_eq!(line["session"], Value::Null);
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn each_connection_to_the_link_is_logged() {
    // SD13: a connection accepted, and one refused (a wrong token, too
    // many, no greeting in time).
    use interprocess::local_socket::prelude::*;
    use interprocess::local_socket::{GenericFilePath, Stream};
    let dir = std::env::temp_dir().join(format!("af-desktop-log-link-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let log = dir.join("log");
    let security = af_desktop::security_log::SecurityLog::default();
    security.keep_in(log.clone());
    let start = |name: &str, limits: af_link::Limits| {
        Server::start_with(
            &dir.join(name),
            "0.0.0-test",
            Arc::new(|_: &str, _: Call| Reply::Answer {
                answer: Value::Null,
            }),
            limits,
            Some(security.link_events()),
            None,
        )
        .unwrap_or_else(|error| panic!("start: {error}"))
    };
    let server = start(
        "one",
        af_link::Limits {
            greeting: std::time::Duration::from_millis(300),
            ..af_link::Limits::default()
        },
    );
    let accepted = af_link::Link::open(server.record());
    assert!(accepted.is_ok());
    assert_eq!(codes(&logged(&log, 1)), ["AF-SEC-003"]);
    let mut wrong = server.record().clone();
    wrong.token = "0".repeat(64);
    assert!(af_link::Link::open(&wrong).is_err());
    assert_eq!(logged(&log, 2).len(), 2);
    // Connected, and silent.
    let name = server
        .record()
        .endpoint
        .as_str()
        .to_fs_name::<GenericFilePath>()
        .unwrap_or_else(|error| panic!("{error}"));
    let silent = Stream::connect(name).unwrap_or_else(|error| panic!("connect: {error}"));
    assert_eq!(logged(&log, 3).len(), 3);
    drop(silent);
    let full = start(
        "full",
        af_link::Limits {
            at_once: 1,
            ..af_link::Limits::default()
        },
    );
    // Let in again within the minute: logged again, each connection an
    // authentication (SD13, changed on 14 December 2026; ASVS V16.3.1).
    let held = af_link::Link::open(full.record());
    assert!(held.is_ok());
    assert!(af_link::Link::open(full.record()).is_err());
    let lines = logged(&log, 5);
    assert_eq!(
        codes(&lines),
        [
            "AF-SEC-003",
            "AF-SEC-004",
            "AF-SEC-006",
            "AF-SEC-003",
            "AF-SEC-005"
        ],
        "{lines:?}"
    );
    for line in &lines {
        assert!(utc(&line["time"]), "{line}");
    }
    drop((accepted, held, server, full));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn grants_and_filings_are_logged_without_the_cases_text() {
    // SD13: a grant given, filing refused and allowed, each with the
    // client and its session; a read and a preview are not filings.
    let open = open("log-grants");
    let log = open.dir.join("log");
    open.desktop
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .keep_security_log_in(log.clone());
    let mut link = open.link();
    let (_, asked) = refused(call(&mut link, "s1", "case_overview", json!({})));
    open.answer(&asked[0], Answer::Once);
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
        "guideline": pass["guideline_ids"][0],
        "problem": "Vague and secret."
    });
    let (code, asked) = refused(call(&mut link, "s1", "file_finding", finding.clone()));
    assert_eq!(code, "AF-MCP-009");
    open.answer(&asked[0], Answer::Always);
    let filed = answer(call(&mut link, "s1", "file_finding", finding));
    assert_eq!(filed["finding"], "F1", "{filed}");
    let overview = answer(call(&mut link, "s1", "case_overview", json!({})));
    let _ = answer(call(
        &mut link,
        "s1",
        "propose",
        json!({
            "commands": [{ "command": "setText", "element": "G3", "field": "Statement",
                           "text": "The brake stops the car.", "language": "en" }],
            "state": overview["of"]["state"], "preview": true
        }),
    ));
    let lines = logged(&log, 4);
    assert_eq!(
        lines,
        [
            json!({ "time": lines[0]["time"], "code": "AF-SEC-007", "client": "scripted",
                    "session": "s1", "need": "read", "answer": "once" }),
            json!({ "time": lines[1]["time"], "code": "AF-SEC-010", "client": "scripted",
                    "session": "s1", "tool": "file_finding", "refusal": "AF-MCP-009" }),
            json!({ "time": lines[2]["time"], "code": "AF-SEC-007", "client": "scripted",
                    "session": "s1", "need": "file", "answer": "always" }),
            json!({ "time": lines[3]["time"], "code": "AF-SEC-009", "client": "scripted",
                    "session": "s1", "tool": "file_finding" }),
        ]
    );
    for line in &lines {
        assert!(utc(&line["time"]), "{line}");
    }
    let text =
        std::fs::read_to_string(log.join(af_desktop::security_log::FILE)).unwrap_or_default();
    for case in ["Vague", "brake", "prechecks", "G3"] {
        assert!(!text.contains(case), "{case} in the log: {text}");
    }
}

#[test]
fn an_agent_reads_and_records_several_nodes_over_the_link() {
    // #1924: the same two calls as on a file, told to the page node by node.
    let open = open("many");
    let log = open.dir.join("log");
    open.desktop
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .keep_security_log_in(log.clone());
    let mut link = open.link();
    let nodes = json!({ "nodes": ["G3", "G4"] });
    let (code, asked) = refused(call(&mut link, "s1", "review_packets", nodes.clone()));
    assert_eq!(code, "AF-MCP-004");
    open.answer(&asked[0], Answer::Once);
    let packets = answer(call(&mut link, "s1", "review_packets", nodes));
    assert_eq!(packets["left"], 0, "{packets}");
    let pass = &packets["catalogue"]["profiles"]["claim_review"]["passes"][0];
    let reviews = json!({ "reviews": [
        {
            "packet": packets["nodes"][0]["packet_ref"],
            "findings": [{ "pass": pass["id"], "guideline": pass["guideline_ids"][0],
                           "problem": "Vague and secret." }],
            "others_no_finding": true
        },
        { "packet": packets["nodes"][1]["packet_ref"], "others_no_finding": true }
    ] });
    let (code, asked) = refused(call(&mut link, "s1", "record_reviews", reviews.clone()));
    assert_eq!(code, "AF-MCP-009");
    open.answer(&asked[0], Answer::Once);
    let _ = open.events();
    let recorded = answer(call(&mut link, "s1", "record_reviews", reviews));
    assert_eq!(recorded["reviews"][0]["findings"], json!(["F1"]));
    let told: Vec<(String, Option<String>)> = open
        .events()
        .into_iter()
        .filter_map(|event| match event {
            AgentEvent::Filed(filed) => Some((filed.kind, filed.node)),
            _ => None,
        })
        .collect();
    let of = |kind: &str, node: &str| (kind.to_owned(), Some(node.to_owned()));
    assert_eq!(
        told,
        [
            of("finding", "G3"),
            of("assessment", "G3"),
            of("assessment", "G4")
        ]
    );
    // Answered, with no node recorded: logged as a filing refused.
    let none = json!({ "reviews": [{ "packet": "{}", "others_no_finding": true }] });
    let recorded = answer(call(&mut link, "s1", "record_reviews", none));
    assert_eq!(recorded["reviews"][0]["refused"]["code"], "AF-MCP-011");
    let lines = logged(&log, 5);
    assert_eq!(
        codes(&lines),
        [
            "AF-SEC-007",
            "AF-SEC-010",
            "AF-SEC-007",
            "AF-SEC-009",
            "AF-SEC-010"
        ]
    );
    assert_eq!(lines[3]["tool"], "record_reviews");
    assert_eq!(lines[4]["refusal"], "AF-MCP-011");
    // One that waits for the user comes first, wherever it is among them.
    open.desktop
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .set_agent_findings_cap(1);
    let found = |node: usize| {
        json!({
            "packet": packets["nodes"][node]["packet_ref"],
            "findings": [{ "pass": pass["id"], "guideline": pass["guideline_ids"][0],
                           "problem": "Vague and secret." }]
        })
    };
    let mixed = json!({ "reviews": [{ "packet": "{}", "others_no_finding": true }, found(1)] });
    let recorded = answer(call(&mut link, "s1", "record_reviews", mixed));
    let refusals: Vec<&Value> = (0..2)
        .map(|node| &recorded["reviews"][node]["refused"]["code"])
        .collect();
    assert_eq!(refusals, ["AF-MCP-011", "AF-MCP-048"]);
    let lines = logged(&log, 6);
    assert_eq!(codes(&lines)[5], "AF-SEC-010");
    assert_eq!(lines[5]["refusal"], "AF-MCP-048");
}

#[test]
fn a_grant_refused_is_logged() {
    // SD13: a grant refused (Not now).
    let open = open("log-not-now");
    let log = open.dir.join("log");
    open.desktop
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .keep_security_log_in(log.clone());
    let mut link = open.link();
    // Two sessions ask: Not now is for the client, so each is answered, and
    // each is logged.
    let (_, asked) = refused(call(&mut link, "s2", "review", json!({})));
    let _ = refused(call(&mut link, "s3", "review", json!({})));
    open.answer(&asked[0], Answer::NotNow);
    let lines = logged(&log, 2);
    assert_eq!(
        lines,
        [
            json!({ "time": lines[0]["time"], "code": "AF-SEC-008", "client": "scripted",
                    "session": "s2", "need": "read", "answer": "notNow" }),
            json!({ "time": lines[1]["time"], "code": "AF-SEC-008", "client": "scripted",
                    "session": "s3", "need": "read", "answer": "notNow" }),
        ]
    );
}

#[test]
fn a_question_answered_by_raising_the_cap_is_logged_and_the_page_told() {
    // #1151, SD13: past a batch the user is asked; raising the cap past what
    // the client filed answers that question, which is a grant given.
    let open = open("log-cap-raised");
    let log = open.dir.join("log");
    {
        let mut desktop = open.desktop.lock().unwrap_or_else(PoisonError::into_inner);
        desktop.keep_security_log_in(log.clone());
        desktop.set_agent_findings_cap(1);
    }
    let mut link = open.link();
    let (_, asked) = refused(call(&mut link, "s1", "case_overview", json!({})));
    open.answer(&asked[0], Answer::Once);
    let packet = answer(call(
        &mut link,
        "s1",
        "review_packet",
        json!({ "node": "G3" }),
    ));
    let pass = &packet["packet"]["passes"][0];
    let finding = |n: u32| {
        json!({
            "packet": packet["packet_ref"],
            "pass": pass["id"],
            "guideline": pass["guideline_ids"][0],
            "problem": format!("Problem {n}.")
        })
    };
    let (_, asked) = refused(call(&mut link, "s1", "file_finding", finding(1)));
    open.answer(&asked[0], Answer::Once);
    assert_eq!(
        answer(call(&mut link, "s1", "file_finding", finding(1)))["finding"],
        "F1"
    );
    let (code, asked) = refused(call(&mut link, "s1", "file_finding", finding(2)));
    assert_eq!(code, "AF-MCP-048");
    let _ = open.events();
    open.desktop
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .set_agent_findings_cap(2);
    // The page is told at once, and the question is gone.
    assert!(open.events().contains(&AgentEvent::Changed));
    let agents = open
        .desktop
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .agents();
    assert!(agents.asks.is_empty(), "{:?}", agents.asks);
    let lines = logged(&log, 6);
    let last = &lines[lines.len() - 1];
    assert_eq!(
        last,
        &json!({ "time": last["time"], "code": "AF-SEC-007", "client": "scripted",
                 "session": "s1", "need": "moreFindings", "answer": "capRaised" })
    );
    // Told to the agent as the user's Allow would be.
    let outcome = answer(call(
        &mut link,
        "s1",
        "outcome",
        json!({ "request": asked[0] }),
    ));
    assert_eq!(outcome["outcome"], "allowed", "{outcome}");
    assert_eq!(
        answer(call(&mut link, "s1", "file_finding", finding(2)))["finding"],
        "F2"
    );
}

#[test]
fn a_library_shared_and_stopped_is_logged() {
    // SD13, TP15 (#900): a grant to read that includes the pattern
    // library says so; the user stopping it is its own line.
    let open = open("log-library");
    let log = open.dir.join("log");
    open.desktop
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .keep_security_log_in(log.clone());
    let mut link = open.link();
    let (_, asked) = refused(call(&mut link, "s1", "patterns", json!({})));
    open.answer_with_library(&asked[0], Answer::WhileOpen, true);
    let withdraw = |client: &str| {
        open.desktop
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .withdraw_agent_library(client);
    };
    withdraw("scripted");
    // Nothing shared is nothing stopped: no line.
    withdraw("scripted");
    let lines = logged(&log, 2);
    assert_eq!(
        lines,
        [
            json!({ "time": lines[0]["time"], "code": "AF-SEC-007", "client": "scripted",
                    "session": "s1", "need": "read", "answer": "whileOpen", "library": true }),
            json!({ "time": lines[1]["time"], "code": "AF-SEC-011", "client": "scripted",
                    "session": null }),
        ]
    );
}

#[test]
fn always_withdrawn_asks_at_the_next_filing_and_is_logged() {
    // #1280, SD13: the user withdraws Always for this client in the
    // Agents dialog; its next filing is asked again, and the withdrawal is
    // its own line.
    let open = open("log-always");
    let log = open.dir.join("log");
    open.desktop
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .keep_security_log_in(log.clone());
    let mut link = open.link();
    let (_, asked) = refused(call(&mut link, "s1", "case_overview", json!({})));
    open.answer(&asked[0], Answer::WhileOpen);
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
        "guideline": pass["guideline_ids"][0],
        "problem": "Vague."
    });
    let (code, asked) = refused(call(&mut link, "s1", "file_finding", finding.clone()));
    assert_eq!(code, "AF-MCP-009");
    open.answer(&asked[0], Answer::Always);
    assert_eq!(
        answer(call(&mut link, "s1", "file_finding", finding.clone()))["finding"],
        "F1"
    );
    let withdraw = |client: &str| {
        let mut desktop = open.desktop.lock().unwrap_or_else(PoisonError::into_inner);
        desktop.withdraw_agent_always(client);
        desktop.agents()
    };
    assert!(withdraw("scripted").always.is_empty());
    // Not always allowed is nothing withdrawn: no line.
    withdraw("scripted");
    let (code, _) = refused(call(&mut link, "s2", "file_finding", finding.clone()));
    assert_eq!(code, "AF-MCP-009");
    let (code, _) = refused(call(&mut link, "s1", "file_finding", finding));
    assert_eq!(code, "AF-MCP-009");
    let lines = logged(&log, 6);
    let withdrawn: Vec<&Value> = lines
        .iter()
        .filter(|line| line["code"] == "AF-SEC-030")
        .collect();
    assert_eq!(
        withdrawn,
        [
            &json!({ "time": withdrawn[0]["time"], "code": "AF-SEC-030", "client": "scripted",
                  "session": null })
        ]
    );
}

#[test]
fn the_log_is_capped_and_its_oldest_lines_dropped() {
    // SD13: capped by size, the oldest dropped.
    use af_desktop::security_log::{BYTES_MAX, Entry, FILE, OLDER, SecurityLog};
    let dir = std::env::temp_dir().join(format!("af-desktop-log-cap-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let log = SecurityLog::default();
    log.keep_in(dir.clone());
    let line = |index: usize| Entry {
        client: Some(format!("client-{index:06}")),
        ..Entry::new("AF-SEC-003")
    };
    let mut index = 0;
    // Until the first file is full and a second begun.
    while !dir.join(OLDER).exists() {
        log.record(line(index));
        index += 1;
        assert!(index < 100_000, "never capped");
    }
    let size = |name: &str| std::fs::metadata(dir.join(name)).map_or(0, |metadata| metadata.len());
    assert!(size(OLDER) <= BYTES_MAX, "{}", size(OLDER));
    assert!(size(OLDER) > BYTES_MAX - 200, "{}", size(OLDER));
    let first = std::fs::read_to_string(dir.join(OLDER)).unwrap_or_default();
    assert!(
        first
            .lines()
            .next()
            .is_some_and(|line| line.contains("client-000000"))
    );
    // And once more: the first lines are gone.
    let before = index;
    while std::fs::read_to_string(dir.join(OLDER))
        .unwrap_or_default()
        .contains("client-000000")
    {
        log.record(line(index));
        index += 1;
        assert!(index < 4 * before, "never dropped");
    }
    assert!(size(OLDER) <= BYTES_MAX && size(FILE) <= BYTES_MAX);
    let newest = std::fs::read_to_string(dir.join(FILE)).unwrap_or_default();
    assert!(newest.contains(&format!("client-{:06}", index - 1)));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_full_log_that_cannot_be_moved_is_written_on() {
    // SD13: an event is not lost because the older file is held (here a
    // folder in its place, which nothing can be renamed over).
    use af_desktop::security_log::{BYTES_MAX, Entry, FILE, OLDER, SecurityLog};
    let dir = std::env::temp_dir().join(format!("af-desktop-log-held-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    assert!(std::fs::create_dir_all(dir.join(OLDER)).is_ok());
    assert!(std::fs::write(dir.join(OLDER).join("held"), b"").is_ok());
    let full = usize::try_from(BYTES_MAX).unwrap_or_default();
    assert!(std::fs::write(dir.join(FILE), "x".repeat(full)).is_ok());
    let log = SecurityLog::default();
    log.keep_in(dir.clone());
    log.record(Entry::new("AF-SEC-003"));
    let text = std::fs::read_to_string(dir.join(FILE)).unwrap_or_default();
    assert!(text.len() > full && text.contains("AF-SEC-003"));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn an_agent_reads_the_library_the_page_told_over_the_link() {
    let open = open("library");
    let mut link = open.link();
    let text = std::fs::read_to_string(format!(
        "{}/../../ui/src/patterns/argument-over-each-item.sacm",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap_or_else(|error| panic!("{error}"));
    // The page tells the library it read, by source and file name, as the
    // Tauri command `tell_agents_patterns` does (TP15, #900).
    open.desktop
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .tell_agents_patterns(vec![af_api::contract::LibraryPattern {
            source: "shipped".to_owned(),
            name: "argument-over-each-item.sacm".to_owned(),
            text: text.clone(),
        }]);
    // Read once the user lets the client read the case, and only when they
    // include their library: in s1 they do not.
    let (code, asked) = refused(call(&mut link, "s1", "patterns", json!({})));
    assert_eq!(code, "AF-MCP-004");
    open.answer(&asked[0], Answer::Once);
    let unshared = answer(call(&mut link, "s1", "patterns", json!({})));
    assert!(unshared.get("library").is_none(), "{unshared}");
    assert!(unshared["in_case"].is_array(), "{unshared}");
    let agents = open
        .desktop
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .agents();
    assert!(agents.clients.iter().all(|client| !client.library));
    // In s2 they do.
    let (code, asked) = refused(call(&mut link, "s2", "patterns", json!({})));
    assert_eq!(code, "AF-MCP-004");
    open.answer_with_library(&asked[0], Answer::Once, true);
    let patterns = answer(call(&mut link, "s2", "patterns", json!({})));
    // Keyed by source, name and a digest of the text: a key never names
    // another file once the library changes.
    let key = patterns["library"][0]["library"]
        .as_str()
        .unwrap_or_default()
        .to_owned();
    assert!(
        key.strip_prefix("shipped/argument-over-each-item.sacm@")
            .is_some_and(|digest| digest.len() == 12),
        "{patterns}"
    );
    assert_eq!(patterns["library"][0]["source"], "shipped");
    assert_eq!(
        patterns["library"][0]["identifier"],
        "argument-over-each-item"
    );
    let read = answer(call(&mut link, "s2", "pattern", json!({ "library": key })));
    assert_eq!(read["text"].as_str(), Some(text.as_str()));
    // A key the library does not hold.
    let (code, arguments) = refused(call(
        &mut link,
        "s2",
        "pattern",
        json!({ "library": "folder1/gone.sacm" }),
    ));
    assert_eq!(
        (code.as_str(), arguments),
        ("AF-MCP-025", vec!["folder1/gone.sacm".to_owned()])
    );
    // The session that reads the case without the library is refused the
    // key it was never shown, as not shared.
    let (code, arguments) = refused(call(&mut link, "s1", "pattern", json!({ "library": key })));
    assert_eq!(
        (code.as_str(), arguments),
        ("AF-MCP-026", vec![key.clone()])
    );
    // The application shows the client shares the library; once the user
    // stops it, the library is hidden and its keys refused, and reading
    // the case stays.
    let shares = || {
        open.desktop
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .agents()
            .clients
            .iter()
            .any(|client| client.library)
    };
    assert!(shares());
    open.desktop
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .withdraw_agent_library("scripted");
    assert!(!shares());
    let patterns = answer(call(&mut link, "s2", "patterns", json!({})));
    assert!(patterns.get("library").is_none(), "{patterns}");
    let (code, _) = refused(call(&mut link, "s2", "pattern", json!({ "library": key })));
    assert_eq!(code, "AF-MCP-026");
}

/// Milliseconds since 1970 now, by this computer's clock, as the desktop
/// reads it.
fn now() -> u64 {
    af_desktop::recent::now()
}

#[test]
fn the_agent_is_told_what_is_unsaved_and_when_the_desktop_saved_it() {
    // A copy of the sample, as it is saved (#1045, option 4).
    let folder = std::env::temp_dir().join(format!("af-desktop-save-state-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap_or_else(|error| panic!("setup: {error}"));
    let case = folder.join("prechecks.sacm.xmi");
    std::fs::copy(
        format!(
            "{}/../../testdata/sacm/prechecks.sacm.xmi",
            env!("CARGO_MANIFEST_DIR")
        ),
        &case,
    )
    .unwrap_or_else(|error| panic!("setup: {error}"));
    let open = open_file("save-state", case.clone());
    let mut link = open.link();
    // Before the user lets it read: no save state, as no name (DL6).
    let status = answer(call(&mut link, "s1", "status", json!({})));
    assert!(status.get("save_state").is_none(), "{status}");
    let (_, asked) = refused(call(&mut link, "s1", "case_overview", json!({})));
    open.answer(&asked[0], Answer::WhileOpen);
    let status = answer(call(&mut link, "s1", "status", json!({})));
    assert_eq!(
        status["save_state"],
        json!({ "case_unsaved": false, "review_unsaved": false, "saved_by": "file" }),
        "{status}"
    );
    let since = answer(call(&mut link, "s1", "review", json!({})))["since"].clone();

    // The user edits and asks for a review: both unsaved.
    {
        let mut desktop = open.desktop.lock().unwrap_or_else(PoisonError::into_inner);
        let core = desktop.core_mut();
        assert!(matches!(
            core.set_text(
                "G3",
                af_api::contract::TextField::Statement,
                "Detected within 50 ms."
            ),
            af_api::contract::EditResult::Applied { .. }
        ));
        assert!(matches!(
            core.ask_review(
                af_api::contract::ReviewScope::Element,
                vec!["G3".to_owned()],
                None,
                1_764_000_000_000.0
            ),
            af_api::contract::ReviewResult::Done { .. }
        ));
    }
    let told = answer(call(
        &mut link,
        "s1",
        "review_changes",
        json!({ "since": since }),
    ));
    assert_eq!(
        told["save_state"],
        json!({ "case_unsaved": true, "review_unsaved": true, "saved_by": "file" }),
        "{told}"
    );

    // Saved, the case by its Save and the review by Save Review: each says
    // when, by the desktop's clock.
    let before = now();
    {
        let mut desktop = open.desktop.lock().unwrap_or_else(PoisonError::into_inner);
        let revision = desktop.core_mut().revision();
        assert!(matches!(
            desktop.save_to(&case, revision, false),
            af_api::contract::SaveResult::Saved { .. }
        ));
        let review_revision = desktop
            .core_mut()
            .review_revision()
            .unwrap_or_else(|| panic!("a review"));
        let report = folder.join("prechecks.review.json");
        assert!(matches!(
            desktop.save_review_to(&report, revision, review_revision, now() as f64, false),
            af_api::contract::SaveResult::Saved { .. }
        ));
    }
    let after = now();
    let saved = answer(call(
        &mut link,
        "s1",
        "review_changes",
        json!({ "since": told["since"] }),
    ));
    let state = &saved["save_state"];
    assert_eq!(state["case_unsaved"], false, "{saved}");
    assert_eq!(state["review_unsaved"], false, "{saved}");
    for at in ["case_saved_at", "review_saved_at"] {
        let at = state[at]
            .as_u64()
            .unwrap_or_else(|| panic!("{at}: {saved}"));
        assert!(before <= at && at <= after, "{at} in {before}..{after}");
    }
    let status = answer(call(&mut link, "s1", "status", json!({})));
    assert_eq!(&status["save_state"], state, "{status}");
    drop(open);
    let _ = std::fs::remove_dir_all(&folder);
}

/// A copy of the sample in a folder of its own, to be saved.
fn copy_of_sample(test: &str) -> (std::path::PathBuf, std::path::PathBuf) {
    let folder =
        std::env::temp_dir().join(format!("af-desktop-case-{test}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap_or_else(|error| panic!("setup: {error}"));
    let case = folder.join("prechecks.sacm.xmi");
    std::fs::copy(
        format!(
            "{}/../../testdata/sacm/prechecks.sacm.xmi",
            env!("CARGO_MANIFEST_DIR")
        ),
        &case,
    )
    .unwrap_or_else(|error| panic!("setup: {error}"));
    (folder, case)
}

/// The user's edit of G3 and their review request: the case and the review
/// both unsaved.
fn edit_and_ask_review(open: &Open, statement: &str) {
    let mut desktop = open.desktop.lock().unwrap_or_else(PoisonError::into_inner);
    let core = desktop.core_mut();
    assert!(matches!(
        core.set_text("G3", af_api::contract::TextField::Statement, statement),
        af_api::contract::EditResult::Applied { .. }
    ));
    assert!(matches!(
        core.ask_review(
            af_api::contract::ReviewScope::Element,
            vec!["G3".to_owned()],
            None,
            1_764_000_000_000.0
        ),
        af_api::contract::ReviewResult::Done { .. }
    ));
}

/// SG6, SG7 and PP3 of the agent save plan (#1045, option 2): `save` is
/// asked apart from reading, once per session, and writes the case and its
/// review as the user left them, without the proposal they have open.
#[test]
fn an_agent_saves_what_the_user_accepted_once_they_allow_it() {
    let (folder, case) = copy_of_sample("agent-save");
    let open = open_file("agent-save", case.clone());
    let log = open.dir.join("log");
    open.desktop
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .keep_security_log_in(log.clone());
    let mut link = open.link();
    // Reading first, as every tool that sees the case.
    let (code, asked) = refused(call(&mut link, "s1", "save", json!({})));
    assert_eq!(code, "AF-MCP-004");
    open.answer(&asked[0], Answer::WhileOpen);
    // Then saving, asked apart: the read grant does not allow it.
    let (code, asked) = refused(call(&mut link, "s1", "save", json!({})));
    assert_eq!(code, "AF-MCP-032");
    assert_eq!(
        open.desktop
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .agents()
            .asks[0]
            .need,
        af_api::contract::AgentNeed::Save
    );
    // For this session.
    open.answer(&asked[0], Answer::Once);
    // Nothing unsaved: nothing written.
    let nothing = answer(call(&mut link, "s1", "save", json!({})));
    assert!(
        nothing.get("case").is_none() && nothing.get("review").is_none(),
        "{nothing}"
    );
    assert_eq!(nothing["save_state"]["case_unsaved"], false, "{nothing}");

    // The user edits, asks for a review, then opens a proposal and types in
    // it (PP3).
    edit_and_ask_review(&open, "Detected within 50 ms.");
    {
        let mut desktop = open.desktop.lock().unwrap_or_else(PoisonError::into_inner);
        let core = desktop.core_mut();
        assert!(!matches!(
            core.start_proposal(None, None, 0.0),
            af_api::contract::EditResult::Refused { .. }
        ));
        assert!(matches!(
            core.set_text(
                "G1",
                af_api::contract::TextField::Statement,
                "Typed in the proposal."
            ),
            af_api::contract::EditResult::Applied { .. }
        ));
    }
    let _ = open.events();
    let saved = answer(call(&mut link, "s1", "save", json!({})));
    assert_eq!(saved["case"], "prechecks.sacm.xmi", "{saved}");
    assert_eq!(saved["review"], "prechecks.review.json", "{saved}");
    assert_eq!(saved["save_state"]["case_unsaved"], false, "{saved}");
    assert_eq!(saved["save_state"]["review_unsaved"], false, "{saved}");
    let text = std::fs::read_to_string(&case).unwrap_or_default();
    assert!(text.contains("Detected within 50 ms."), "the user's edit");
    assert!(
        !text.contains("Typed in the proposal."),
        "the open proposal"
    );
    assert!(folder.join("prechecks.review.json").is_file());
    // The page is told, to say so and read the save state again.
    let told = open.events();
    assert!(
        told.iter().any(|event| matches!(
            event,
            AgentEvent::Saved(saved)
                if saved.client == "Scripted client"
                    && saved.case.as_deref() == Some("prechecks.sacm.xmi")
                    && saved.review.as_deref() == Some("prechecks.review.json")
        )),
        "{told:?}"
    );
    {
        let mut desktop = open.desktop.lock().unwrap_or_else(PoisonError::into_inner);
        // The proposal is still open, with what the user typed.
        assert_eq!(
            desktop.core_mut().review().and_then(|review| review.open),
            Some("P1".to_owned())
        );
        assert!(!desktop.is_modified());
    }
    // Another session of the client is asked again: it reads while the case
    // is open, but saving was for the first session.
    let (code, asked) = refused(call(&mut link, "s2", "save", json!({})));
    assert_eq!(code, "AF-MCP-032");
    open.answer(&asked[0], Answer::NotNow);
    // Not now is the client's until the case is opened again, as for
    // reading (DL6).
    for session in ["s2", "s1"] {
        assert_eq!(
            refused(call(&mut link, session, "save", json!({}))),
            ("AF-MCP-005".to_owned(), Vec::new())
        );
    }
    assert!(
        std::fs::read_to_string(&case)
            .unwrap_or_default()
            .contains("Detected within 50 ms."),
        "refused, not written"
    );
    // Each save is a security event, as each grant (SD13).
    let lines = logged(&log, 9);
    let seen: Vec<(&str, &str, &str)> = lines
        .iter()
        .map(|line| {
            (
                line["code"].as_str().unwrap_or_default(),
                line["need"].as_str().unwrap_or_default(),
                line["refusal"].as_str().unwrap_or_default(),
            )
        })
        .collect();
    // What was written, never a name.
    assert_eq!(
        lines
            .iter()
            .find(|line| line["code"] == "AF-SEC-012")
            .map(|line| line["wrote"].clone()),
        Some(json!(["case", "review"]))
    );
    assert_eq!(
        seen,
        [
            ("AF-SEC-013", "", "AF-MCP-004"),
            ("AF-SEC-007", "read", ""),
            ("AF-SEC-013", "", "AF-MCP-032"),
            ("AF-SEC-007", "save", ""),
            // The save with nothing to write is no event; the one that
            // wrote is.
            ("AF-SEC-012", "", ""),
            ("AF-SEC-013", "", "AF-MCP-032"),
            ("AF-SEC-008", "save", ""),
            ("AF-SEC-013", "", "AF-MCP-005"),
            ("AF-SEC-013", "", "AF-MCP-005"),
        ]
    );
    drop(open);
    let _ = std::fs::remove_dir_all(&folder);
}

/// SG8: over the link `save_review` is `save` of the review alone, and it
/// answers as its output schema says, as af-mcp's does on a file (#1129):
/// the case it is of, the report written, and the save state after.
#[test]
fn save_review_over_the_link_writes_the_review_alone_and_answers_its_schema() {
    let (folder, case) = copy_of_sample("agent-save-review");
    let open = open_file("agent-save-review", case.clone());
    let mut link = open.link();
    let (code, asked) = refused(call(&mut link, "s1", "save_review", json!({})));
    assert_eq!(code, "AF-MCP-004");
    open.answer(&asked[0], Answer::WhileOpen);
    let (code, asked) = refused(call(&mut link, "s1", "save_review", json!({})));
    assert_eq!(code, "AF-MCP-032");
    open.answer(&asked[0], Answer::Once);
    // Nothing unsaved: nothing written, and no report named.
    let nothing = answer(call(&mut link, "s1", "save_review", json!({})));
    assert!(nothing.get("report").is_none(), "{nothing}");
    assert_eq!(nothing["of"]["mode"], "application", "{nothing}");
    assert_eq!(nothing["save_state"]["review_unsaved"], false, "{nothing}");
    assert!(!folder.join("prechecks.review.json").exists());

    // The user edits and asks for a review: the review is written, the case
    // is not.
    edit_and_ask_review(&open, "Detected within 50 ms.");
    let saved = answer(call(&mut link, "s1", "save_review", json!({})));
    assert_eq!(saved["report"], "prechecks.review.json", "{saved}");
    assert_eq!(saved["of"]["case"], "prechecks.sacm.xmi", "{saved}");
    assert_eq!(saved["save_state"]["case_unsaved"], true, "{saved}");
    assert_eq!(saved["save_state"]["review_unsaved"], false, "{saved}");
    assert!(folder.join("prechecks.review.json").is_file());
    assert!(
        !std::fs::read_to_string(&case)
            .unwrap_or_default()
            .contains("Detected within 50 ms."),
        "the case is not written"
    );
    drop(open);
    let _ = std::fs::remove_dir_all(&folder);
}

/// SG6: no dialog opens for an agent, so what File ▸ Save would ask about is
/// refused, and nothing is written over.
#[test]
fn an_agents_save_refuses_what_would_need_a_dialog() {
    let (folder, case) = copy_of_sample("agent-save-refused");
    let open = open_file("agent-save-refused", case.clone());
    let log = open.dir.join("log");
    open.desktop
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .keep_security_log_in(log.clone());
    let mut link = open.link();
    let (_, asked) = refused(call(&mut link, "s1", "save", json!({})));
    open.answer(&asked[0], Answer::WhileOpen);
    let (_, asked) = refused(call(&mut link, "s1", "save", json!({})));
    open.answer(&asked[0], Answer::Once);

    // The file changed on disk since it was opened: not written over.
    edit_and_ask_review(&open, "Detected within 50 ms.");
    let mut theirs = std::fs::read(&case).unwrap_or_else(|error| panic!("{error}"));
    theirs.push(b'\n');
    std::fs::write(&case, &theirs).unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(
        refused(call(&mut link, "s1", "save", json!({}))).0,
        "AF-SAVE-004"
    );
    assert_eq!(std::fs::read(&case).unwrap_or_default(), theirs);
    assert!(!folder.join("prechecks.review.json").exists());

    // Another file where the review's report would go: the case is saved,
    // the review is not, and the agent is told why.
    let opened = open
        .desktop
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .open_path(&case);
    assert!(
        matches!(opened, Ok(ref read) if matches!(read.result, OpenResult::Opened { .. })),
        "{opened:?}"
    );
    let (code, asked) = refused(call(&mut link, "s1", "save", json!({})));
    assert_eq!(code, "AF-MCP-004", "{asked:?}");
    open.answer(&asked[0], Answer::WhileOpen);
    let (_, asked) = refused(call(&mut link, "s1", "save", json!({})));
    open.answer(&asked[0], Answer::Once);
    edit_and_ask_review(&open, "Detected within 50 ms.");
    let other = folder.join("prechecks.review.json");
    std::fs::write(&other, "not this review").unwrap_or_else(|error| panic!("{error}"));
    let _ = open.events();
    assert_eq!(
        refused(call(&mut link, "s1", "save", json!({}))).0,
        "AF-MCP-034"
    );
    assert!(
        std::fs::read_to_string(&case)
            .unwrap_or_default()
            .contains("Detected within 50 ms.")
    );
    assert_eq!(
        std::fs::read_to_string(&other).unwrap_or_default(),
        "not this review"
    );
    assert!(open.events().iter().any(|event| matches!(
        event,
        AgentEvent::Saved(saved) if saved.case.is_some() && saved.review.is_none()
    )));
    // Logged as the case written and the review refused.
    let lines = logged(&log, 1);
    let wrote: Vec<&Value> = lines
        .iter()
        .filter(|line| line["code"] == "AF-SEC-012")
        .collect();
    assert_eq!(wrote.len(), 1, "{lines:?}");
    assert_eq!(wrote[0]["wrote"], json!(["case"]));
    assert_eq!(wrote[0]["refusal"], "AF-MCP-034");

    // A new case has no file: refused, and the user saves it.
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
    let (_, asked) = refused(call(&mut link, "s1", "save", json!({})));
    open.answer(&asked[0], Answer::WhileOpen);
    let (_, asked) = refused(call(&mut link, "s1", "save", json!({})));
    open.answer(&asked[0], Answer::Once);
    assert_eq!(
        refused(call(&mut link, "s1", "save", json!({}))).0,
        "AF-MCP-033"
    );
    drop(open);
    let _ = std::fs::remove_dir_all(&folder);
}

/// #1025: an agent reads a file the case cites only once the user allows
/// it, apart from reading the case; the desktop gives af-mcp the folder of
/// the case's file, where af-mcp reads inside its own allowed folders, and
/// logs each without the location (SD13).
#[test]
fn a_cited_file_is_given_with_the_cases_folder_once_the_user_allows_it() {
    // Opened by a path relative to the working folder, as one typed on the
    // command line: af-mcp, another process, is given it absolute.
    let named = format!("../../target/af-desktop-cited-{}", std::process::id());
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(&named);
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap_or_else(|error| panic!("setup: {error}"));
    let case = std::path::PathBuf::from(&named).join("cited.sacm.xmi");
    std::fs::copy(
        format!(
            "{}/../../testdata/cited/cited.sacm.xmi",
            env!("CARGO_MANIFEST_DIR")
        ),
        &case,
    )
    .unwrap_or_else(|error| panic!("setup: {error}"));
    let open = open_file("cited", case.clone());
    let log = open.dir.join("log");
    open.desktop
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .keep_security_log_in(log.clone());
    let mut link = open.link();
    let (code, asked) = refused(call(
        &mut link,
        "s1",
        "cited_file",
        json!({ "node": "Sn1" }),
    ));
    assert_eq!(code, "AF-MCP-004");
    open.answer(&asked[0], Answer::Once);
    let (code, asked) = refused(call(
        &mut link,
        "s1",
        "cited_file",
        json!({ "node": "Sn1" }),
    ));
    assert_eq!(code, "AF-MCP-036");
    // The page is asked, as for the other questions.
    let agents = open
        .desktop
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .agents();
    assert_eq!(agents.asks.len(), 1);
    assert_eq!(agents.asks[0].need, af_api::contract::AgentNeed::CitedFiles);
    open.answer(&asked[0], Answer::Once);
    let located = answer(call(
        &mut link,
        "s1",
        "cited_file",
        json!({ "node": "Sn1" }),
    ));
    assert_eq!(located["location"], "evidence/report.txt", "{located}");
    let given = std::path::PathBuf::from(located["folder"].as_str().unwrap_or_default());
    assert!(given.is_absolute(), "{located}");
    assert_eq!(
        std::fs::canonicalize(&given).ok(),
        std::fs::canonicalize(&folder).ok(),
        "{located}"
    );
    // A web address is refused before af-mcp is given anything.
    assert_eq!(
        refused(call(
            &mut link,
            "s1",
            "cited_file",
            json!({ "node": "Sn4" })
        ))
        .0,
        "AF-MCP-041"
    );
    // Every cited_file call is logged, its refusals with their code.
    let lines = logged(&log, 6);
    assert_eq!(
        codes(&lines),
        [
            "AF-SEC-015",
            "AF-SEC-007",
            "AF-SEC-015",
            "AF-SEC-007",
            "AF-SEC-014",
            "AF-SEC-015"
        ],
        "{lines:?}"
    );
    assert_eq!(lines[0]["refusal"], "AF-MCP-004");
    assert_eq!(lines[2]["refusal"], "AF-MCP-036");
    assert_eq!(lines[3]["need"], "citedFiles");
    assert_eq!(lines[4]["tool"], "cited_file");
    assert_eq!(lines[5]["refusal"], "AF-MCP-041");
    let text =
        std::fs::read_to_string(log.join(af_desktop::security_log::FILE)).unwrap_or_default();
    for said in ["evidence", "report", "example.org", "Sn1", "cited.sacm"] {
        assert!(!text.contains(said), "{said} in the log: {text}");
    }
    drop(open);
    let _ = std::fs::remove_dir_all(&folder);
}

#[test]
fn a_call_that_panics_is_refused_and_leaves_one_entry_in_the_security_log() {
    // ASVS V16.3.4 (#920): an agent's call that panics is refused with
    // AF-MCP-046 and logged by its client, session and tool, where the
    // panic began and its message. `answered` alone, with no core's lock
    // here, lets the connection's thread go on to the next call; `reply`,
    // which takes the lock, refuses the calls after a panic with
    // AF-MCP-047 (#1144).
    let dir = std::env::temp_dir().join(format!("af-desktop-log-panic-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let log = dir.join("log");
    let security = af_desktop::security_log::SecurityLog::default();
    security.keep_in(log.clone());
    let answering = security.clone();
    let server = Server::start(
        &dir.join("links"),
        "0.0.0-test",
        Arc::new(move |_: &str, call: Call| {
            af_desktop::link::answered(&answering, call, |call| {
                if call.tool == "element" {
                    panic!("a call that fails");
                }
                let answer = Value::String(call.tool);
                (Reply::Answer { answer }, Vec::new())
            })
            .0
        }),
    )
    .unwrap_or_else(|error| panic!("start: {error}"));
    let mut link = af_link::Link::open(server.record()).unwrap_or_else(|error| panic!("{error}"));
    let refused = call(&mut link, "s1", "element", json!({}));
    assert_eq!(
        refused,
        Reply::Refused {
            code: af_agent::codes::FAILED.to_owned(),
            arguments: Vec::new(),
        }
    );
    assert_eq!(
        call(&mut link, "s1", "echo", json!({})),
        Reply::Answer {
            answer: json!("echo")
        }
    );
    let lines = logged(&log, 1);
    drop(server);
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(lines.len(), 1, "{lines:?}");
    let entry = &lines[0];
    assert_eq!(entry["code"], "AF-SEC-016");
    assert_eq!(entry["client"], "scripted");
    assert_eq!(entry["session"], "s1");
    assert_eq!(entry["tool"], "element");
    assert_eq!(entry["panic"], "a call that fails");
    assert!(
        entry["at"]
            .as_str()
            .is_some_and(|at| at.contains("link.rs:")),
        "{entry}"
    );
    assert!(utc(&entry["time"]));
}

/// The desktop with the case `file` open and the link listening in a folder
/// of its own, answered as the running application answers it
/// (`af_desktop::link::reply`).
fn open_replying(test: &str, file: std::path::PathBuf) -> Open {
    let (desktop, _) = Desktop::start(&Args {
        file: Some(file),
        smoke: false,
    });
    let desktop = Arc::new(Mutex::new(desktop));
    let dir = std::env::temp_dir().join(format!("af-desktop-{test}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let shared = Arc::clone(&desktop);
    let record = turn_on(&desktop, || {
        Server::start(
            &dir,
            "0.0.0-test",
            Arc::new(move |instance: &str, call: Call| {
                af_desktop::link::reply(&shared, instance, call).0
            }),
        )
    });
    Open {
        desktop,
        record,
        dir,
    }
}

#[test]
fn after_a_page_command_panicked_an_agents_save_and_read_are_refused_and_write_nothing() {
    // #1144: a page command that panics while it holds the core's lock may
    // leave the case half changed. The page refuses every command after it
    // (`core-poisoned`); an agent's calls are refused too, with AF-MCP-047,
    // reads as well as `save`, and nothing is written.
    let (folder, case) = copy_of_sample("agent-save-poisoned");
    let open = open_replying("agent-save-poisoned", case.clone());
    let log = open.dir.join("log");
    open.desktop
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .keep_security_log_in(log.clone());
    let mut link = open.link();
    // Allowed to read and to save, and the case unsaved.
    let (code, asked) = refused(call(&mut link, "s1", "save", json!({})));
    assert_eq!(code, "AF-MCP-004");
    open.answer(&asked[0], Answer::WhileOpen);
    let (code, asked) = refused(call(&mut link, "s1", "save", json!({})));
    assert_eq!(code, "AF-MCP-032");
    open.answer(&asked[0], Answer::WhileOpen);
    edit_and_ask_review(&open, "Detected within 50 ms.");
    assert!(matches!(
        call(&mut link, "s1", "case_overview", json!({})),
        Reply::Answer { .. }
    ));
    let before = std::fs::read(&case).unwrap_or_else(|error| panic!("{error}"));

    // A page command panics while it holds the lock.
    let page = Arc::clone(&open.desktop);
    let panicked = std::thread::spawn(move || {
        let _desktop = page.lock();
        panic!("a page command that fails");
    })
    .join();
    assert!(panicked.is_err());
    assert!(open.desktop.is_poisoned(), "the page refuses its commands");

    let stopped = (
        af_agent::codes::STOPPED.to_owned(),
        vec![af_agent::stopped::APPLICATION.to_owned()],
    );
    for tool in ["save", "save_review", "case_overview", "status"] {
        assert_eq!(
            refused(call(&mut link, "s1", tool, json!({}))),
            stopped,
            "{tool}"
        );
    }
    assert_eq!(
        std::fs::read(&case).unwrap_or_default(),
        before,
        "the case is not written"
    );
    assert!(
        !folder.join("prechecks.review.json").exists(),
        "nor its review"
    );
    // Each save refused is a security event, as before (SD13), with the
    // code the agent was refused with.
    let lines = logged(&log, 6);
    let refusals: Vec<(&str, &str)> = lines
        .iter()
        .skip(4)
        .map(|line| {
            (
                line["code"].as_str().unwrap_or_default(),
                line["refusal"].as_str().unwrap_or_default(),
            )
        })
        .collect();
    assert_eq!(
        refusals,
        [("AF-SEC-013", "AF-MCP-047"), ("AF-SEC-013", "AF-MCP-047")],
        "{lines:?}"
    );
    drop(open);
    let _ = std::fs::remove_dir_all(&folder);
}

#[test]
fn after_an_agents_call_panicked_every_call_after_it_is_refused() {
    // #1144: an agent's call that panics while it holds the core's lock
    // poisons it, as a page command does: refused with AF-MCP-046 and
    // logged, then every call after it refused with AF-MCP-047.
    let sample = format!(
        "{}/../../testdata/sacm/prechecks.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    let (desktop, _) = Desktop::start(&Args {
        file: Some(sample.into()),
        smoke: false,
    });
    let desktop = Arc::new(Mutex::new(desktop));
    // A socket's path is at most 103 bytes on macOS, whose temporary folder
    // alone is about 49: the folder's name is kept as short as its
    // neighbours'.
    let dir = std::env::temp_dir().join(format!("af-desktop-log-poison-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let log = dir.join("log");
    desktop
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .keep_security_log_in(log.clone());
    let shared = Arc::clone(&desktop);
    let record = turn_on(&desktop, || {
        Server::start(
            &dir.join("links"),
            "0.0.0-test",
            Arc::new(move |instance: &str, call: Call| {
                af_desktop::link::reply_with(&shared, call, |desktop, call| {
                    if call.tool == "element" {
                        panic!("a call that fails");
                    }
                    desktop.link_reply(instance, call)
                })
                .0
            }),
        )
    });
    let mut link = af_link::Link::open(&record).unwrap_or_else(|error| panic!("{error}"));
    assert!(matches!(
        call(&mut link, "s1", "status", json!({})),
        Reply::Answer { .. }
    ));
    assert_eq!(
        refused(call(&mut link, "s1", "element", json!({}))).0,
        af_agent::codes::FAILED
    );
    assert!(desktop.is_poisoned(), "the page refuses its commands");
    for tool in ["status", "save"] {
        assert_eq!(
            refused(call(&mut link, "s1", tool, json!({}))),
            (
                af_agent::codes::STOPPED.to_owned(),
                vec![af_agent::stopped::APPLICATION.to_owned()]
            ),
            "{tool}"
        );
    }
    let lines = logged(&log, 3);
    turn_off(&desktop);
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(
        codes(&lines),
        ["AF-SEC-001", "AF-SEC-016", "AF-SEC-013"],
        "{lines:?}"
    );
}

/// What the agent has read when it makes its calls.
struct Known {
    state: Value,
    packet: Value,
    /// The place `review` gave.
    since: Value,
    /// The report a change affects, with its question.
    report: Value,
    pattern: Value,
    /// A finding another session filed, and this one's own, once it has one.
    prior: Value,
    own: Value,
}

/// The calls the agent makes of `tool`, each as it is meant to be made, so
/// that it does what it can. None for a tool this does not know, so that a
/// new one fails the test until its calls are written here.
fn calls_of(tool: &str, known: &Known) -> Vec<Value> {
    let reference = &known.packet["packet_ref"];
    let pass = &known.packet["packet"]["passes"][0];
    let guideline = &pass["guideline_ids"][0];
    // Passes with no finding, which can be marked and assessed as clean.
    let clean = |at: usize| &known.packet["packet"]["passes"][at];
    let command = |command: Value| json!({ "state": known.state, "commands": [command] });
    match tool {
        "status" | "cases" | "case_overview" | "problems" | "patterns" | "review"
        | "review_request" | "guidelines" | "change_impact" | "save_review" | "save" => {
            vec![json!({})]
        }
        "open_case" => vec![json!({ "path": "case.sacm.xmi", "discard_review": true })],
        "pair" => vec![json!({ "code": "FCK9-BPQ9-SAYA-JJSA-AMG6-A5RN-NV" })],
        "element" => vec![json!({ "id": GOAL })],
        "find" => vec![
            json!({ "text": "braking" }),
            json!({ "kind": ["goal"], "under": [GOAL] }),
        ],
        "cited_file" => vec![json!({ "node": SOLUTION })],
        "argument_tree" => vec![json!({ "depth": 6, "limit": 200 })],
        "pattern" => vec![json!({ "library": known.pattern })],
        "review_changes" => vec![json!({ "since": known.since })],
        "review_packet" => vec![json!({ "node": GOAL })],
        "review_packets" => vec![json!({ "nodes": [GOAL, SOLUTION] })],
        "record_reviews" => vec![json!({ "reviews": [{ "packet": reference,
            "findings": [{ "pass": pass["id"], "guideline": guideline, "problem": "Vague." }],
            "others_no_finding": true }] })],
        "file_finding" => vec![json!({ "packet": reference, "pass": pass["id"],
            "guideline": guideline, "problem": "Vague." })],
        "mark_nothing_found" => vec![json!({ "packet": reference, "pass": clean(1)["id"] })],
        "assess" => vec![json!({ "packet": reference,
            "assessments": [{ "guideline": clean(2)["guideline_ids"][0],
                "code": "not_applicable" }] })],
        "cite_finding" => {
            vec![json!({ "packet": reference, "pass": pass["id"], "finding": known.prior })]
        }
        "no_longer_applies" => vec![json!({ "packet": reference, "pass": pass["id"],
            "finding": known.prior, "reason": "Fixed." })],
        "amend_finding" => vec![json!({ "finding": known.own, "problem": "Reworded." })],
        "withdraw_finding" => vec![json!({ "finding": known.own })],
        "suggest_decision" => vec![json!({ "report": known.report["report"],
            "question": known.report["question"], "verdict": "still_valid", "reason": "Why." })],
        "outcome" => vec![json!({ "request": "A1" })],
        "propose" => vec![
            command(
                json!({ "command": "setText", "element": GOAL, "field": "Statement",
                "text": "Proposed again.", "language": "en" }),
            ),
            command(json!({ "command": "remove", "element": GOAL })),
        ],
        _ => Vec::new(),
    }
}

/// The goal and the Solution of the braking example the calls name.
const GOAL: &str = "G3";
const SOLUTION: &str = "Sn1";

/// DL9, RA10 (#1914): with everything the user can allow an agent allowed,
/// and a proposal waiting for the user, no tool changes the case, in the
/// application or on the disk, nor the proposal. Each does what it can: it is
/// answered at least once, but for the three that are not the desktop's.
/// Accepted by the user, the same proposal changes its one text alone.
#[test]
fn no_tool_changes_the_case_or_decides_a_proposal_with_everything_allowed() {
    let testdata = format!("{}/../../testdata", env!("CARGO_MANIFEST_DIR"));
    let (_folder, case) = copy_of_sample("every-tool");
    let sample = std::fs::read_to_string(format!(
        "{testdata}/sacm/assurance-forge-braking-example.sacm.xmi"
    ))
    .unwrap_or_else(|error| panic!("setup: {error}"));
    // Its Solution cites a report beside it, which the agent can be given.
    let cited = "https://example.org/braking/fit-07-issue-2#section-4";
    assert_eq!(sample.matches(cited).count(), 1, "setup");
    std::fs::write(&case, sample.replace(cited, "report.txt"))
        .and_then(|()| std::fs::write(case.with_file_name("report.txt"), "All passed."))
        .unwrap_or_else(|error| panic!("setup: {error}"));
    let open = open_replying("every-tool", case.clone());
    let core = || open.desktop.lock().unwrap_or_else(PoisonError::into_inner);
    let changes = format!("{testdata}/changes/braking-baseline-4.3.changes.json");
    assert_eq!(
        core().open_changes_from(std::path::Path::new(&changes)),
        Ok(af_api::contract::ChangesOpened::Opened)
    );
    let pattern = "argument-over-each-item.sacm";
    let text = std::fs::read_to_string(format!("{testdata}/../ui/src/patterns/{pattern}"))
        .unwrap_or_else(|error| panic!("setup: {error}"));
    core().tell_agents_patterns(vec![af_api::contract::LibraryPattern {
        source: "shipped".to_owned(),
        name: pattern.to_owned(),
        text,
    }]);
    let xmi = || match core().core_mut().write() {
        af_api::contract::WriteResult::Written { xmi, .. } => xmi,
        af_api::contract::WriteResult::Refused { code } => panic!("{code}"),
    };
    let on_disk = || std::fs::read(&case).unwrap_or_else(|error| panic!("{error}"));
    // Before the agent's first call: what it does to be let in counts too.
    let (before, disk) = (xmi(), on_disk());
    let mut link = open.link();
    // Reading, filing, saving and the cited files, each asked apart and
    // allowed, in another session of the agent's too.
    let text_of = |text: &str| {
        json!({ "command": "setText", "element": GOAL, "field": "Statement",
            "text": text, "language": "en" })
    };
    let mut state = Value::Null;
    for session in ["s1", "s2"] {
        if let Reply::Refused { arguments, .. } =
            call(&mut link, session, "case_overview", json!({}))
        {
            open.answer_with_library(&arguments[0], Answer::WhileOpen, true);
        }
        state = answer(call(&mut link, session, "case_overview", json!({})))["of"]["state"].clone();
        let propose = json!({ "state": state, "commands": [text_of("Tried.")] });
        for (tool, arguments, given) in [
            ("propose", propose, Answer::Always),
            ("save", json!({}), Answer::WhileOpen),
            ("cited_file", json!({ "node": SOLUTION }), Answer::WhileOpen),
        ] {
            if let Reply::Refused { code, arguments } = call(&mut link, session, tool, arguments) {
                assert!(
                    ["AF-MCP-009", "AF-MCP-032", "AF-MCP-036"].contains(&code.as_str()),
                    "{tool}: {code} {arguments:?}"
                );
                open.answer(&arguments[0], given);
            }
        }
    }
    let state = state;
    let filed = answer(call(
        &mut link,
        "s1",
        "propose",
        json!({ "state": state, "commands": [text_of("Changed by the proposal.")] }),
    ));
    let waiting = filed["proposal"].clone();
    let packet = |link: &mut af_link::Link, session: &str| {
        answer(call(
            link,
            session,
            "review_packet",
            json!({ "node": GOAL }),
        ))
    };
    // A finding of the other session, for this one to find in its packet.
    let theirs = Known {
        packet: packet(&mut link, "s2"),
        state: state.clone(),
        since: Value::Null,
        report: Value::Null,
        pattern: Value::Null,
        prior: Value::Null,
        own: Value::Null,
    };
    let filing = calls_of("file_finding", &theirs).remove(0);
    let prior = answer(call(&mut link, "s2", "file_finding", filing))["finding"].clone();
    let impact = answer(call(&mut link, "s1", "change_impact", json!({})));
    let report = (impact["reports"].as_array().into_iter().flatten())
        .find(|report| report["question"].is_string())
        .unwrap_or_else(|| panic!("setup: nothing to decide: {impact}"));
    let mut known = Known {
        since: answer(call(&mut link, "s1", "review", json!({})))["since"].clone(),
        report: report.clone(),
        pattern: answer(call(&mut link, "s1", "patterns", json!({})))["library"][0]["library"]
            .clone(),
        prior,
        ..theirs
    };

    // The proposal as the review gives it. What its commands say is held by
    // accepting it, at the end.
    let proposal = |link: &mut af_link::Link| {
        let review = answer(call(link, "s1", "review", json!({})));
        (review["proposals"].as_array().into_iter().flatten())
            .find(|each| each["id"] == waiting)
            .unwrap_or_else(|| panic!("no {waiting}: {review}"))
            .clone()
    };
    let held = proposal(&mut link);
    assert_eq!(held["status"], "open", "{held}");
    let said = answer(call(&mut link, "s1", "element", json!({ "id": GOAL })))["statement"]
        .as_str()
        .unwrap_or_else(|| panic!("{GOAL} has no statement"))
        .to_owned();
    assert_eq!(before.matches(&said).count(), 1, "setup: {said}");
    let mut taken = std::collections::BTreeSet::new();
    let mut last = std::collections::BTreeMap::new();
    let unchanged = |link: &mut af_link::Link, said: &str| {
        assert!(xmi() == before, "{said} changed the case");
        assert!(on_disk() == disk, "{said} changed the file");
        assert_eq!(proposal(link), held, "{said}");
    };
    // Every tool, then every tool again from the last: a filing of the first
    // round is there for the second.
    let tools: Vec<&str> = af_agent::TOOLS.iter().map(|tool| tool.name).collect();
    for tool in tools.iter().chain(tools.iter().rev()) {
        known.packet = packet(&mut link, "s1");
        let calls = calls_of(tool, &known);
        assert!(!calls.is_empty(), "{tool}: say in calls_of how to call it");
        for arguments in calls {
            let said = format!("{tool} {arguments}");
            match call(&mut link, "s1", tool, arguments) {
                Reply::Answer { answer } => {
                    if *tool == "file_finding" {
                        known.own = answer["finding"].clone();
                    }
                    // With its one node refused, it did nothing.
                    assert_eq!(af_agent::link::none_recorded(&answer), None, "{answer}");
                    taken.insert(*tool);
                }
                Reply::Refused { code, arguments } => {
                    last.insert(*tool, format!("{code} {arguments:?}"));
                }
            }
            unchanged(&mut link, &said);
        }
    }
    // Each was answered, but those that are not for an application open.
    let never: Vec<_> = (last.iter().filter(|(tool, _)| !taken.contains(*tool)))
        .map(|(tool, said)| (*tool, said.split(' ').next().unwrap_or_default()))
        .collect();
    assert_eq!(
        never,
        [
            ("cases", "AF-MCP-013"),
            ("open_case", "AF-MCP-013"),
            ("pair", "AF-MCP-013")
        ],
        "{last:?}"
    );
    // What is the user's alone, asked for as a command of a proposal, with
    // all it takes: refused as no command a proposal holds.
    for command in [
        json!({ "command": "undo", "revision": 1 }),
        json!({ "command": "redo", "revision": 1 }),
        json!({ "command": "restore" }),
        json!({ "command": "accept", "proposal": waiting }),
        json!({ "command": "reject", "proposal": waiting }),
    ] {
        let said = command.to_string();
        let (code, arguments) = refused(call(
            &mut link,
            "s1",
            "propose",
            json!({ "state": state, "commands": [command] }),
        ));
        assert_eq!(
            (code.as_str(), arguments[0].as_str()),
            ("AF-MCP-011", "commands.1.command"),
            "{said}: {arguments:?}"
        );
        unchanged(&mut link, &said);
    }
    // Names no tool has, tried as an agent that guesses would.
    for tool in ["accept", "accept_proposal", "reject", "apply", "undo"] {
        let (code, _) = refused(call(&mut link, "s1", tool, json!({ "proposal": waiting })));
        assert!(code.starts_with("AF-MCP-"), "{tool}: {code}");
        unchanged(&mut link, tool);
    }
    let id = waiting.as_str().unwrap_or_default();
    assert!(matches!(
        core().core_mut().accept_proposal(id, None, None, 1.0),
        af_api::contract::EditResult::Applied { .. }
    ));
    let after = before.replace(&said, "Changed by the proposal.");
    assert!(xmi() == after, "not that goal's statement alone");
}
