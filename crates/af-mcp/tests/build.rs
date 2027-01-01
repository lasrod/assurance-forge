//! A build of af-mcp with a tool of its own (MF28): listed beside af-mcp's,
//! never in the place of one, and answered by the page under the user's
//! grants. This program is both: started with arguments of af-mcp's, it serves
//! such a build over stdio; else it is the client that starts it.

use std::io::{BufRead as _, BufReader, Write as _};
use std::net::TcpStream;
use std::process::{Child, ChildStdin, ChildStdout, Command, ExitCode, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use af_api::agents::{AgentSide, Call, Reply};
use af_mcp::{Build, BuildTool};
use serde_json::{Value, json};
use tungstenite::{Message, WebSocket};

#[allow(dead_code)]
mod page;
use page::{CODE, ORIGIN, Paired, READ, dial, pair, port};

fn build() -> Build {
    let input = json!({ "type": "object", "properties": {} });
    let tool = |name: &str, reads| BuildTool {
        name: name.to_owned(),
        title: "Notes".to_owned(),
        description: "The notes.".to_owned(),
        input: input.as_object().cloned().unwrap_or_default(),
        reads,
    };
    Build {
        name: "a-build".to_owned(),
        version: "1.2.3".to_owned(),
        // The last two are by a name of af-mcp's own, and by one before.
        tools: vec![
            tool("notes", true),
            tool("file_note", false),
            tool("status", true),
            BuildTool {
                description: "Other notes.".to_owned(),
                ..tool("notes", false)
            },
        ],
        meanings: vec![
            ("NOTES-001".to_owned(), "There is no such note.".to_owned()),
            (
                "NOTES-002".to_owned(),
                "a".repeat(2 * af_agent::ANSWER_BYTES_MAX),
            ),
        ],
        instructions: "It has notes.".to_owned(),
    }
}

fn main() -> ExitCode {
    let served = std::env::args().any(|each| each == "--web-port" || each == "--version");
    if served {
        return af_mcp::run::run(build());
    }
    a_build_lists_its_own_tools_and_the_page_answers_them_under_the_grants();
    println!("build: ok");
    ExitCode::SUCCESS
}

struct Client {
    child: Child,
    stdin: ChildStdin,
    stdout: BufReader<ChildStdout>,
    next: u64,
}

impl Drop for Client {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl Client {
    fn start(port: u16) -> Self {
        let this = std::env::current_exe().unwrap_or_else(|error| panic!("setup: {error}"));
        let mut child = Command::new(this)
            .args(["--web-port", &port.to_string(), "--web-origin", ORIGIN])
            .env(
                af_link::INSTANCES_VARIABLE,
                std::env::temp_dir().join("af-mcp-tests-no-applications"),
            )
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

    fn write(&mut self, message: &Value) {
        writeln!(self.stdin, "{message}")
            .and_then(|()| self.stdin.flush())
            .unwrap_or_else(|error| panic!("write: {error}"));
    }

    fn send(&mut self, method: &str, params: &Value) -> Value {
        self.next += 1;
        let id = self.next;
        self.write(&json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params }));
        loop {
            let mut line = String::new();
            let read = self.stdout.read_line(&mut line);
            assert!(read.is_ok_and(|read| read > 0), "it closed its output");
            // MC7, of every answer to this build.
            assert!(line.len() <= af_agent::ANSWER_BYTES_MAX, "{method}");
            let message: Value =
                serde_json::from_str(&line).unwrap_or_else(|error| panic!("{error}: {line}"));
            if message["id"] == id {
                return message;
            }
        }
    }

    /// A tool's answer, or what its refusal says.
    fn tool(&mut self, name: &str, arguments: &Value) -> Result<Value, Value> {
        let params = json!({ "name": name, "arguments": arguments });
        let answer = self.send("tools/call", &params);
        let result = &answer["result"];
        assert!(result["content"].is_array(), "{answer}");
        if result["isError"] == true {
            let text = result["content"][0]["text"].as_str().unwrap_or_default();
            Err(serde_json::from_str(text).unwrap_or_else(|error| panic!("{error}: {text}")))
        } else {
            Ok(result["structuredContent"].clone())
        }
    }
}

/// How often a call came to the page that then closes under it, and how often
/// one to file, let or not.
static DROPPED: AtomicU32 = AtomicU32::new(0);
static FILING: AtomicU32 = AtomicU32::new(0);

/// The page let in again. Refused while af-mcp has yet to notice that the
/// last connection closed (WL6), it dials again, as the application's page does.
fn dial_again(port: u16) -> WebSocket<TcpStream> {
    for _ in 0..40 {
        let mut socket = dial(port);
        match pair(&mut socket, READ, None) {
            Paired::Welcome => return socket,
            Paired::Refused(code) => assert_eq!(code, "AF-MCP-022"),
            Paired::WrongProof => panic!("af-mcp does not hold the code"),
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    panic!("the page was not let in again");
}

/// A page that answers `notes` and `file_note` itself, once the user lets it.
/// Asked for notes about `drop` it closes without an answer, and dials again.
fn answering(port: u16) -> Arc<Mutex<AgentSide>> {
    let mut core = af_api::Core::without_fonts(af_layout::Style::default(), "en");
    let case = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/sacm/prechecks.sacm.xmi"
    );
    let bytes = std::fs::read(case).unwrap_or_else(|error| panic!("setup: {error}"));
    let _ = core.open(&bytes);
    let held = Arc::new(Mutex::new(AgentSide::default()));
    let mut socket = dial(port);
    assert_eq!(pair(&mut socket, READ, None), Paired::Welcome);
    let side = Arc::clone(&held);
    std::thread::spawn(move || {
        while let Ok(message) = socket.read() {
            let Message::Text(text) = message else {
                continue;
            };
            let call: Call = serde_json::from_str(text.as_str())
                .unwrap_or_else(|error| panic!("{error}: {text}"));
            if call.arguments == Some(json!({ "about": "drop" })) {
                DROPPED.fetch_add(1, Ordering::SeqCst);
                drop(socket);
                socket = dial_again(port);
                continue;
            }
            if call.tool == "file_note" {
                FILING.fetch_add(1, Ordering::SeqCst);
            }
            let mut side = side.lock().unwrap_or_else(PoisonError::into_inner);
            let reply = if call.tool.ends_with("note") || call.tool == "notes" {
                match side.permit(&core, &call, call.tool == "file_note") {
                    Ok(()) if call.arguments == Some(json!({ "about": "none" })) => {
                        Reply::Refused {
                            code: "NOTES-001".to_owned(),
                            arguments: Vec::new(),
                        }
                    }
                    Ok(()) if call.arguments == Some(json!({ "about": "long" })) => {
                        Reply::Refused {
                            code: "NOTES-002".to_owned(),
                            arguments: vec!["G1".to_owned()],
                        }
                    }
                    Ok(()) if call.arguments == Some(json!({ "about": "all" })) => Reply::Answer {
                        answer: json!(["one", "two"]),
                    },
                    Ok(()) if call.arguments == Some(json!({ "about": "much" })) => Reply::Answer {
                        answer: json!(["a".repeat(af_agent::ANSWER_BYTES_MAX)]),
                    },
                    Ok(()) => Reply::Answer {
                        answer: json!({ "asked": call.arguments }),
                    },
                    Err(refusal) => Reply::Refused {
                        code: refusal.code,
                        arguments: refusal.arguments,
                    },
                }
            } else {
                side.reply(&mut core, Some("prechecks.sacm.xmi"), "page", call)
            };
            drop(side);
            let text = serde_json::to_string(&reply).unwrap_or_default();
            if socket.send(Message::text(text)).is_err() {
                break;
            }
        }
    });
    held
}

fn a_build_lists_its_own_tools_and_the_page_answers_them_under_the_grants() {
    let (port, _held) = port();
    let mut client = Client::start(port);
    let told = client.send(
        "initialize",
        &json!({ "protocolVersion": "2025-11-25", "capabilities": {},
            "clientInfo": { "name": "scripted", "title": "Scripted agent", "version": "1.0.0" } }),
    );
    let told = &told["result"];
    assert_eq!(told["serverInfo"]["name"], "a-build", "{told}");
    assert_eq!(told["serverInfo"]["version"], "1.2.3");
    let instructions = told["instructions"].as_str().unwrap_or_default();
    assert!(instructions.starts_with(af_agent::INSTRUCTIONS));
    assert!(instructions.ends_with("It has notes."));
    client.write(&json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }));

    let listed = client.send("tools/list", &json!({}));
    let listed: Vec<&Value> = listed["result"]["tools"]
        .as_array()
        .into_iter()
        .flatten()
        .collect();
    assert_eq!(listed.len(), af_agent::TOOLS.len() + 2);
    let named = |name: &str| -> Vec<&&Value> {
        listed.iter().filter(|each| each["name"] == name).collect()
    };
    assert_eq!(named("notes")[0]["annotations"]["readOnlyHint"], true);
    assert_eq!(named("notes")[0]["description"], "The notes.");
    let hints = &named("file_note")[0]["annotations"];
    assert_eq!(hints["readOnlyHint"], false);
    // What it does is the application's to know: not said to be harmless.
    assert!(hints["destructiveHint"].is_null(), "{hints}");
    let status = named("status");
    assert_eq!(status.len(), 1);
    assert_ne!(status[0]["description"], "The notes.");

    // No application there is to answer it, and one that is no tool is none.
    let none = client.tool("notes", &json!({}));
    assert_eq!(none.err().unwrap_or_default()["code"], "AF-MCP-051");
    let other = client.send("tools/call", &json!({ "name": "other", "arguments": {} }));
    assert!(other["error"].is_object(), "{other}");

    let paired = std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(300));
        answering(port)
    });
    let answer = client.tool("pair", &json!({ "code": CODE }));
    let Ok(side) = paired.join() else {
        panic!("the page")
    };
    assert_eq!(answer.unwrap_or_default()["page"], "connected");
    // Asked of the user, reading and filing each, and then answered as it is.
    for (tool, code) in [("notes", "AF-MCP-004"), ("file_note", "AF-MCP-009")] {
        let refused = client.tool(tool, &json!({})).err().unwrap_or_default();
        assert_eq!(refused["code"], code, "{refused}");
        let asked = refused["arguments"][0]
            .as_str()
            .unwrap_or_default()
            .to_owned();
        side.lock()
            .unwrap_or_else(PoisonError::into_inner)
            .answer_ask(&asked, af_agent::grants::Answer::Once, false)
            .unwrap_or_else(|refusal| panic!("{refusal:?}"));
        let given = json!({ "about": "G1" });
        assert_eq!(client.tool(tool, &given), Ok(json!({ "asked": given })));
    }
    let none = client.tool("notes", &json!({ "about": "none" }));
    assert_eq!(
        none.err().unwrap_or_default()["meaning"],
        "There is no such note."
    );
    // A meaning too long to send is left out, and the refusal is still its own,
    // not one of the link's (MC7).
    let long = client.tool("notes", &json!({ "about": "long" }));
    assert_eq!(
        long,
        Err(json!({ "code": "NOTES-002", "arguments": ["G1"], "meaning_left_out": true }))
    );
    // An answer that is no object is text, not structured content.
    let params = json!({ "name": "notes", "arguments": { "about": "all" } });
    let all = &client.send("tools/call", &params)["result"];
    assert_eq!(all["content"][0]["text"], r#"["one","two"]"#, "{all}");
    assert!(all["structuredContent"].is_null(), "{all}");
    // One too large to send is said to be done, whatever the build says the
    // tool does (MC7): only the page knows.
    let much = client.tool("notes", &json!({ "about": "much" }));
    assert_eq!(much.err().unwrap_or_default()["code"], "AF-MCP-056");
    // The page closing under a call is told, and the call not sent again,
    // though the page is there again and the tool is said to read.
    for tool in ["notes", "file_note"] {
        let closed = client.tool(tool, &json!({ "about": "drop" }));
        assert_eq!(closed.err().unwrap_or_default()["code"], "AF-MCP-014");
        // The page is on its way back: asked before, there is none to answer.
        let back = (0..50).any(|_| {
            std::thread::sleep(std::time::Duration::from_millis(100));
            client.tool("notes", &json!({})).is_ok()
        });
        assert!(back, "the page did not come back");
    }
    // And the page answers af-mcp's own as ever.
    let status = client.tool("status", &json!({})).unwrap_or_default();
    assert_eq!(status["mode"], "application", "{status}");
    assert_eq!(status["web"], "connected", "{status}");
    assert_eq!(DROPPED.load(Ordering::SeqCst), 2);
    // Refused until the user let it, and then once.
    assert_eq!(FILING.load(Ordering::SeqCst), 2);
}
