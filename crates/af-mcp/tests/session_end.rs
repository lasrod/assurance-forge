//! What becomes of a question to the user, and of what was allowed for the
//! session, when the af-mcp that asked ends (#1761, #1815): the program itself, over the desktop's link, with
//! `AgentSide` answering as the desktop does. af-mcp opens a connection for
//! each call (DL3), so both stay while it lives, whatever its
//! calls do, and go when its process does.

mod folder;

use std::io::{BufRead as _, BufReader, Write as _};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use af_api::agents::AgentSide;
use folder::Folder;
use serde_json::{Value, json};

/// Each application has a folder of records of its own.
static STARTED: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

struct Application {
    _server: af_link::Server,
    side: Arc<Mutex<AgentSide>>,
    /// Last, so that it is removed once the server has ended.
    dir: Folder,
}

impl Application {
    fn start() -> Self {
        let case = format!(
            "{}/../../testdata/sacm/prechecks.sacm.xmi",
            env!("CARGO_MANIFEST_DIR")
        );
        let bytes = std::fs::read(&case).unwrap_or_else(|error| panic!("setup: {error}"));
        let mut core = af_api::Core::without_fonts(af_layout::Style::default(), "en");
        assert!(matches!(
            core.open(&bytes),
            af_api::contract::OpenResult::Opened { .. }
        ));
        let core = Mutex::new(core);
        let side = Arc::new(Mutex::new(AgentSide::default()));
        let (answering, hearing) = (Arc::clone(&side), Arc::clone(&side));
        let dir = Folder::new(&format!(
            "session-end-{}",
            STARTED.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        ));
        let server = af_link::Server::start_with(
            &dir,
            "0.0.0-test",
            Arc::new(move |instance: &str, call: af_link::Call| {
                let mut core = core.lock().unwrap_or_else(PoisonError::into_inner);
                answering
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .reply(&mut core, Some("prechecks.sacm.xmi"), instance, call)
            }),
            af_link::Limits::default(),
            None,
            Some(Arc::new(move |_: &str, session: &str| {
                hearing
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .session_ended(session);
            })),
        )
        .unwrap_or_else(|error| panic!("application: {error}"));
        Self {
            _server: server,
            side,
            dir,
        }
    }

    /// The questions waiting for the user.
    fn waiting(&self) -> Vec<String> {
        self.side
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .agents(true, true, None)
            .asks
            .into_iter()
            .map(|ask| ask.id)
            .collect()
    }
}

/// An af-mcp of its own, as an agent's client starts it.
struct Agent {
    child: Child,
    stdin: ChildStdin,
    stdout: BufReader<ChildStdout>,
    next: u64,
}

impl Agent {
    fn start(application: &Application) -> Self {
        let mut child = Command::new(env!("CARGO_BIN_EXE_af-mcp"))
            .env(af_link::INSTANCES_VARIABLE, application.dir.as_os_str())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .unwrap_or_else(|error| panic!("setup: {error}"));
        let stdin = child.stdin.take().unwrap_or_else(|| panic!("stdin"));
        let stdout = BufReader::new(child.stdout.take().unwrap_or_else(|| panic!("stdout")));
        Self {
            child,
            stdin,
            stdout,
            next: 0,
        }
    }

    /// The tool's answer, or its refusal, as the agent reads it.
    fn call(&mut self, tool: &str, arguments: &Value) -> Value {
        self.next += 1;
        let request = json!({
            "jsonrpc": "2.0",
            "id": self.next,
            "method": "tools/call",
            "params": {
                "name": tool,
                "arguments": arguments,
                "_meta": {
                    "io.modelcontextprotocol/protocolVersion": "2026-07-28",
                    "io.modelcontextprotocol/clientInfo": { "name": "scripted", "version": "1.0.0" },
                    "io.modelcontextprotocol/clientCapabilities": {}
                }
            }
        });
        writeln!(self.stdin, "{request}")
            .and_then(|()| self.stdin.flush())
            .unwrap_or_else(|error| panic!("write: {error}"));
        let mut line = String::new();
        self.stdout
            .read_line(&mut line)
            .unwrap_or_else(|error| panic!("read: {error}"));
        let answer: Value =
            serde_json::from_str(&line).unwrap_or_else(|error| panic!("{error}: {line}"));
        answer["result"]["content"][0]["text"]
            .as_str()
            .and_then(|text| serde_json::from_str(text).ok())
            .unwrap_or_else(|| panic!("{tool}: {answer}"))
    }

    /// Stopped with no warning, as when its client is closed or crashes.
    fn kill(mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

#[test]
fn a_question_waits_while_its_agent_lives_and_goes_with_it() {
    let application = Application::start();
    let mut gone = Agent::start(&application);
    let mut alive = Agent::start(&application);
    let asked = |agent: &mut Agent| {
        let refused = agent.call("review", &json!({}));
        assert_eq!(refused["code"], "AF-MCP-004", "{refused}");
        refused["arguments"][0]
            .as_str()
            .map(str::to_owned)
            .unwrap_or_default()
    };
    let first = asked(&mut gone);
    let second = asked(&mut alive);
    // Calls after it, each over a connection of its own, end nothing: the
    // same question waits.
    for agent in [&mut gone, &mut alive] {
        assert_eq!(agent.call("status", &json!({}))["mode"], "application");
    }
    assert_eq!(asked(&mut gone), first);
    std::thread::sleep(Duration::from_millis(300));
    assert_eq!(application.waiting(), [first.clone(), second.clone()]);

    gone.kill();
    let until = Instant::now() + Duration::from_secs(10);
    while application.waiting().len() > 1 && Instant::now() < until {
        std::thread::sleep(Duration::from_millis(20));
    }
    assert_eq!(application.waiting(), std::slice::from_ref(&second));
    let outcome = alive.call("outcome", &json!({ "request": second }));
    assert_eq!(outcome["outcome"], "waiting", "{outcome}");
    alive.kill();
}

#[test]
fn what_was_allowed_for_a_session_lasts_as_long_as_its_agent() {
    // #1815.
    let application = Application::start();
    let mut agent = Agent::start(&application);
    assert_eq!(agent.call("review", &json!({}))["code"], "AF-MCP-004");
    let side = || {
        application
            .side
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    };
    let answered = side().answer_ask("A1", af_agent::grants::Answer::Once, false);
    assert!(answered.is_ok());
    let reads = || {
        let agents = side().agents(true, true, None);
        agents.clients.iter().any(|client| client.reads)
    };
    // Calls after it, each over a connection of its own, and a pause.
    for _ in 0..2 {
        let review = agent.call("review", &json!({}));
        assert_eq!(review["of"]["mode"], "application", "{review}");
        assert_eq!(review["of"]["case"], "prechecks.sacm.xmi", "{review}");
        assert_eq!(review["findings"], json!([]), "{review}");
        std::thread::sleep(Duration::from_millis(200));
    }
    assert!(reads());
    agent.kill();
    let until = Instant::now() + Duration::from_secs(10);
    while reads() && Instant::now() < until {
        std::thread::sleep(Duration::from_millis(20));
    }
    assert!(!reads());
}

#[test]
fn a_question_asked_for_one_node_of_several_goes_with_its_agent() {
    // #1924: the call is answered, and one node in it waits on the user.
    let application = Application::start();
    let side = || {
        application
            .side
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    };
    side().set_findings_cap(1);
    // Let read and file by what the user allowed another session, so that
    // this one has asked nothing before.
    let mut other = Agent::start(&application);
    for (tool, arguments) in [
        ("review", json!({})),
        ("record_reviews", json!({ "reviews": [{ "packet": "{}" }] })),
    ] {
        let refused = other.call(tool, &arguments);
        let ask = refused["arguments"][0].as_str().unwrap_or_default();
        let answered = side().answer_ask(ask, af_agent::grants::Answer::WhileOpen, false);
        assert!(answered.is_ok(), "{refused}");
    }
    let mut agent = Agent::start(&application);
    let packets = agent.call("review_packets", &json!({ "nodes": ["G3", "G4"] }));
    let pass = &packets["catalogue"]["profiles"]["claim_review"]["passes"][0];
    let reviews: Vec<Value> = packets["nodes"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|node| {
            json!({ "packet": node["packet_ref"], "findings": [{
                "pass": pass["id"], "guideline": pass["guideline_ids"][0], "problem": "Vague."
            }] })
        })
        .collect();
    let recorded = agent.call("record_reviews", &json!({ "reviews": reviews }));
    let refused = &recorded["reviews"][1]["refused"];
    assert_eq!(refused["code"], "AF-MCP-048", "{recorded}");
    assert!(refused["meaning"].is_string(), "{recorded}");
    assert_eq!(agent.call("status", &json!({}))["mode"], "application");
    std::thread::sleep(Duration::from_millis(300));
    assert_eq!(application.waiting().len(), 1);
    // And it goes with the agent that asked.
    agent.kill();
    let until = Instant::now() + Duration::from_secs(10);
    while !application.waiting().is_empty() && Instant::now() < until {
        std::thread::sleep(Duration::from_millis(20));
    }
    assert!(application.waiting().is_empty());
    other.kill();
}
