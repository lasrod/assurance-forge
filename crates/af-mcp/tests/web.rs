//! The web link (milestone 5, step 3; WL1 to WL12): a scripted MCP client
//! drives af-mcp over stdio, and a scripted page dials it over the
//! WebSocket and answers its calls as the web page does, on a core with the
//! same `af_api::agents` the page's worker runs. Each security control is
//! held here: nothing listens before `pair`; an `Origin`, a `Host` or a path
//! not allowed is refused before anything is said; a wrong code, an expired
//! one and a second page are refused; nothing is read before the user's
//! grant; and nothing an agent files is accepted or applied.

use std::io::{BufRead as _, BufReader, Read as _, Write as _};
use std::net::TcpStream;
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use af_api::agents::{AgentEvent, AgentSide, Call, Reply};
use af_mcp::web::{MCP_PROOF, PAGE_PROOF, proof};
use serde_json::{Value, json};
use tungstenite::handshake::client::generate_key;
use tungstenite::{Message, WebSocket};

/// The origin the scripted page says it is: let in with `--web-origin`.
const ORIGIN: &str = "http://localhost:4199";
const CODE: &str = "K7QM-4TXD-9PWR-H2FB-3NCE-6V8G-JA";
const READ: &str = "K7QM4TXD9PWRH2FB3NCE6V8GJA";
/// A code of the 16 symbols (80 bits) pairing took before #920: the first
/// 16 of [`READ`].
const BEFORE: &str = "K7QM-4TXD-9PWR-H2FB";

/// The ports the tests listen on: below the ephemeral range of each system
/// as it is set by default (Linux's from 32768, Windows' and macOS's from
/// 49152), so no port the system gives, to a `bind` of port 0 or to a
/// connection, is one of them. A Linux host that widens it is checked by
/// `each_test_holds_a_port_no_other_test_or_run_is_given`.
const PORTS: std::ops::Range<u32> = 20_000..32_000;
/// Where each run starts in [`PORTS`], apart from another run's.
const STRIDE: u32 = 64;
/// A claim older than this is of a run that ended without removing it: the
/// web tests take seconds.
const STALE: Duration = Duration::from_secs(600);

/// A port held for one test, apart from the default and the browser tests'
/// (#978): while it is, no other test, of this run or of another (a second
/// checkout), is given it, as a file in the temporary folder names it, made
/// new. Removed as the test ends.
struct Port {
    claim: std::path::PathBuf,
}

impl Drop for Port {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.claim);
    }
}

/// A port of the test's own and the claim that holds it. A port the system
/// had just given and taken back could be given again, to another test or
/// process, before af-mcp bound it at `pair`, which then refused it
/// (AF-MCP-019). These are counted out from a place of the range of the
/// process's own, each claimed by a file made new, which only one test of
/// any run can make, and stepped over while another program listens on it
/// or holds it.
fn port() -> (u16, Port) {
    use std::sync::atomic::{AtomicU32, Ordering};
    static NEXT: AtomicU32 = AtomicU32::new(0);
    let claims = std::env::temp_dir().join("af-mcp-web-test-ports");
    std::fs::create_dir_all(&claims).unwrap_or_else(|error| panic!("setup: {error}"));
    // Where IPv6 is not there to bind on, it is not asked. Loopback only:
    // a bind on every address (`0.0.0.0`, `::`) makes Windows ask the user to
    // let the test through its firewall, as each new build of it is a new
    // program; a loopback bind never does.
    let ipv6 = std::net::TcpListener::bind(("::1", 0)).is_ok();
    let span = PORTS.end - PORTS.start;
    let start = std::process::id() % (span / STRIDE) * STRIDE;
    for _ in 0..span {
        let at = PORTS.start + (start + NEXT.fetch_add(1, Ordering::Relaxed)) % span;
        let port = u16::try_from(at).unwrap_or_else(|_| panic!("setup: {at}"));
        let claim = claims.join(port.to_string());
        let stale = std::fs::metadata(&claim)
            .and_then(|claimed| claimed.modified())
            .is_ok_and(|at| at.elapsed().is_ok_and(|age| age > STALE));
        if stale {
            let _ = std::fs::remove_file(&claim);
        }
        if std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&claim)
            .is_err()
        {
            continue;
        }
        let held = Port { claim };
        // Free: bound on neither loopback address. Bound to see, not
        // connected to: a connection to a port nothing listens on takes
        // seconds to be refused on Windows. Never on every address, which
        // would make Windows ask the user to let the test through its
        // firewall; a program listening on every address is then caught on
        // Windows and Linux, which refuse the loopback bind, but not on macOS,
        // where af-mcp's own bind at `pair` would say so (AF-MCP-019).
        let free = ["127.0.0.1", "::1"]
            .iter()
            .filter(|address| **address != "::1" || ipv6)
            .all(|address| std::net::TcpListener::bind((*address, port)).is_ok());
        if free {
            return (port, held);
        }
    }
    panic!("setup: no port free from {} to {}", PORTS.start, PORTS.end);
}

struct Client {
    child: Child,
    stdin: ChildStdin,
    stdout: BufReader<ChildStdout>,
    next: u64,
    /// af-mcp's standard error, its log (MF12), read whole on a thread of
    /// its own as it is written, so af-mcp never waits on a full pipe: kept,
    /// not thrown away, for a test to check that it holds no case's text.
    logging: Option<std::thread::JoinHandle<()>>,
    /// What it has written to its standard error so far.
    logged: Arc<Mutex<Vec<u8>>>,
}

impl Client {
    fn start(port: u16, lifetime: Option<u64>) -> Self {
        let shortened: Vec<(&str, u64)> = lifetime
            .map(|seconds| (af_mcp::web::LIFETIME_VARIABLE, seconds))
            .into_iter()
            .collect();
        Self::shortened(port, &shortened)
    }

    /// af-mcp with each variable's wait shortened to its seconds.
    fn shortened(port: u16, waits: &[(&str, u64)]) -> Self {
        Self::as_client(
            port,
            waits,
            json!({ "name": "scripted", "title": "Scripted agent", "version": "1.0.0" }),
        )
    }

    /// af-mcp, the client saying it is `info` (MCP's `clientInfo`).
    fn as_client(port: u16, waits: &[(&str, u64)], info: Value) -> Self {
        let mut command = Command::new(env!("CARGO_BIN_EXE_af-mcp"));
        command
            .args(["--web-port", &port.to_string(), "--web-origin", ORIGIN])
            .env(
                af_link::INSTANCES_VARIABLE,
                std::env::temp_dir().join("af-mcp-tests-no-applications"),
            );
        for (variable, seconds) in waits {
            command.env(variable, seconds.to_string());
        }
        let mut child = command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap_or_else(|error| panic!("setup: {error}"));
        let stdin = child.stdin.take().unwrap_or_else(|| panic!("stdin"));
        let stdout = BufReader::new(child.stdout.take().unwrap_or_else(|| panic!("stdout")));
        let mut stderr = child.stderr.take().unwrap_or_else(|| panic!("stderr"));
        let logged = Arc::new(Mutex::new(Vec::new()));
        let log = Arc::clone(&logged);
        let logging = std::thread::spawn(move || {
            let mut part = [0_u8; 4096];
            while let Ok(read @ 1..) = stderr.read(&mut part) {
                held(&log).extend_from_slice(&part[..read]);
            }
        });
        let mut client = Self {
            child,
            stdin,
            stdout,
            next: 0,
            logging: Some(logging),
            logged,
        };
        let answer = client.send(
            "initialize",
            json!({
                "protocolVersion": "2025-11-25",
                "capabilities": {},
                "clientInfo": info
            }),
        );
        assert!(answer["result"].is_object(), "{answer}");
        client.write(&json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }));
        client
    }

    fn write(&mut self, message: &Value) {
        let line = format!("{message}\n");
        self.stdin
            .write_all(line.as_bytes())
            .and_then(|()| self.stdin.flush())
            .unwrap_or_else(|error| panic!("write: {error}"));
    }

    fn send(&mut self, method: &str, params: Value) -> Value {
        self.next += 1;
        let id = self.next;
        self.write(&json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params }));
        loop {
            let mut line = String::new();
            let read = self
                .stdout
                .read_line(&mut line)
                .unwrap_or_else(|error| panic!("read: {error}"));
            assert!(read > 0, "af-mcp closed its output");
            let message: Value =
                serde_json::from_str(&line).unwrap_or_else(|error| panic!("{error}: {line}"));
            if message["id"] == id {
                return message;
            }
        }
    }

    /// A tool's answer, or its refusal's code and arguments.
    fn tool(&mut self, name: &str, arguments: Value) -> Result<Value, (String, Vec<String>)> {
        let answer = self.send(
            "tools/call",
            json!({ "name": name, "arguments": arguments }),
        );
        let result = &answer["result"];
        let text = result["content"][0]["text"].as_str().unwrap_or_default();
        let said: Value = serde_json::from_str(text).unwrap_or(Value::Null);
        if result["isError"] == true {
            let arguments = said["arguments"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|each| each.as_str().map(str::to_owned))
                .collect();
            Err((
                said["code"].as_str().unwrap_or_default().to_owned(),
                arguments,
            ))
        } else {
            Ok(result["structuredContent"].clone())
        }
    }

    fn answered(&mut self, name: &str, arguments: Value) -> Value {
        self.tool(name, arguments)
            .unwrap_or_else(|refused| panic!("{name} refused: {refused:?}"))
    }

    fn refused(&mut self, name: &str, arguments: Value) -> (String, Vec<String>) {
        match self.tool(name, arguments) {
            Ok(answer) => panic!("{name} answered: {answer}"),
            Err(refused) => refused,
        }
    }
}

impl Client {
    /// Ends af-mcp and gives its whole log: every line it wrote to its
    /// standard error (MF12).
    fn log(mut self) -> String {
        let _ = self.child.kill();
        let _ = self.child.wait();
        if let Some(logging) = self.logging.take() {
            let _ = logging.join();
        }
        self.so_far()
    }

    /// [`Client::log`] once it holds `count` lines of `code`, or after ten
    /// seconds without them: a connection's line is written by a thread of
    /// its own, a moment after the connection is seen to end, and ending
    /// af-mcp at once would lose it.
    fn log_holding(self, code: &str, count: usize) -> String {
        let code = format!(r#""code":"{code}""#);
        let started = std::time::Instant::now();
        while self.so_far().matches(&code).count() < count
            && started.elapsed() < Duration::from_secs(10)
        {
            std::thread::sleep(Duration::from_millis(20));
        }
        self.log()
    }

    fn so_far(&self) -> String {
        String::from_utf8_lossy(&held(&self.logged)).into_owned()
    }
}

/// The log read so far, whatever became of a thread that held it.
fn held(log: &Mutex<Vec<u8>>) -> std::sync::MutexGuard<'_, Vec<u8>> {
    log.lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// af-mcp's log `log`, each line read as the security event log's form
/// (SD13, changed on 14 December 2026): JSON, beginning with its UTC time
/// and a code, then the client and af-mcp's session.
fn lines(log: &str) -> Vec<Value> {
    log.lines()
        .map(|line| {
            let value: Value = serde_json::from_str(line)
                .unwrap_or_else(|error| panic!("not a line of JSON: {line:?}: {error}"));
            let time = value["time"].as_str().unwrap_or_default();
            let utc = time.len() == 20
                && time.bytes().enumerate().all(|(at, byte)| match at {
                    4 | 7 => byte == b'-',
                    10 => byte == b'T',
                    13 | 16 => byte == b':',
                    19 => byte == b'Z',
                    _ => byte.is_ascii_digit(),
                });
            assert!(utc, "{line}");
            assert!(
                line.starts_with(&format!(r#"{{"time":"{time}","code":"AF-SEC-"#)),
                "{line}"
            );
            assert!(value.get("client").is_some(), "{line}");
            assert!(value["session"].is_string(), "{line}");
            value
        })
        .collect()
}

/// The lines of `lines` with the code `code`.
fn coded<'a>(lines: &'a [Value], code: &str) -> Vec<&'a Value> {
    lines.iter().filter(|line| line["code"] == code).collect()
}

/// The texts of a case in `value`, an answer af-mcp passed on: each string
/// with a space in it (a name, a statement), as ids, codes and states have
/// none.
fn texts_in(value: &Value, found: &mut Vec<String>) {
    match value {
        Value::String(text) if text.contains(' ') => found.push(text.clone()),
        Value::Array(items) => items.iter().for_each(|item| texts_in(item, found)),
        Value::Object(fields) => fields.values().for_each(|field| texts_in(field, found)),
        _ => {}
    }
}

impl Drop for Client {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// The HTTP request that opens a WebSocket, from `origin` to `host`, at
/// `path`, written by hand: the status line af-mcp answers with.
fn upgrade(port: u16, origin: Option<&str>, host: &str, path: &str) -> String {
    let mut stream =
        TcpStream::connect(("127.0.0.1", port)).unwrap_or_else(|error| panic!("{error}"));
    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
    let origin = origin.map_or(String::new(), |origin| format!("Origin: {origin}\r\n"));
    let request = format!(
        "GET {path} HTTP/1.1\r\nHost: {host}\r\nConnection: Upgrade\r\nUpgrade: websocket\r\nSec-WebSocket-Version: 13\r\nSec-WebSocket-Key: {}\r\n{origin}\r\n",
        generate_key()
    );
    stream
        .write_all(request.as_bytes())
        .unwrap_or_else(|error| panic!("{error}"));
    let mut answer = Vec::new();
    let mut byte = [0_u8; 1];
    while !answer.ends_with(b"\r\n") {
        match stream.read(&mut byte) {
            Ok(1) => answer.push(byte[0]),
            _ => break,
        }
    }
    String::from_utf8_lossy(&answer).trim().to_owned()
}

/// A page dialled in, its WebSocket open, nothing said yet.
fn dial(port: u16) -> WebSocket<TcpStream> {
    try_dial(port).unwrap_or_else(|error| panic!("dial: {error}"))
}

/// A page dialling in: its WebSocket, or why it was not opened.
fn try_dial(port: u16) -> Result<WebSocket<TcpStream>, String> {
    let stream = TcpStream::connect(("127.0.0.1", port)).map_err(|error| error.to_string())?;
    let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
    let request = tungstenite::http::Request::builder()
        .uri(format!("ws://127.0.0.1:{port}/"))
        .header("Host", format!("127.0.0.1:{port}"))
        .header("Origin", ORIGIN)
        .header("Connection", "Upgrade")
        .header("Upgrade", "websocket")
        .header("Sec-WebSocket-Version", "13")
        .header("Sec-WebSocket-Key", generate_key())
        .body(())
        .unwrap_or_else(|error| panic!("{error}"));
    tungstenite::client(request, stream)
        .map(|(socket, _)| socket)
        .map_err(|error| error.to_string())
}

fn read(socket: &mut WebSocket<TcpStream>) -> Option<Value> {
    loop {
        match socket.read() {
            Ok(Message::Text(text)) => return serde_json::from_str(text.as_str()).ok(),
            Ok(Message::Ping(_) | Message::Pong(_)) => {}
            _ => return None,
        }
    }
}

fn say(socket: &mut WebSocket<TcpStream>, value: &Value) {
    socket
        .send(Message::text(value.to_string()))
        .unwrap_or_else(|error| panic!("{error}"));
}

/// How the scripted page's pairing ended.
#[derive(Debug, PartialEq)]
enum Paired {
    Welcome,
    /// af-mcp refused with this code.
    Refused(String),
    /// af-mcp's proof was not of the page's code: the page closed.
    WrongProof,
}

/// Plays the page's side of the pairing, holding `code`; `proving` is the
/// proof the page sends, when not its own.
fn pair(socket: &mut WebSocket<TcpStream>, code: &str, proving: Option<&str>) -> Paired {
    let page = "aa".repeat(32);
    say(socket, &json!({ "pair": { "page": page } }));
    let Some(answer) = read(socket) else {
        return Paired::Refused("closed".to_owned());
    };
    if let Some(code) = answer["refused"]["code"].as_str() {
        return Paired::Refused(code.to_owned());
    }
    let mcp = answer["challenge"]["mcp"]
        .as_str()
        .unwrap_or_default()
        .to_owned();
    let proven = answer["challenge"]["proof"].as_str().unwrap_or_default();
    if proven != proof(code, MCP_PROOF, &page, &mcp) && proving.is_none() {
        return Paired::WrongProof;
    }
    let ours = proof(code, PAGE_PROOF, &page, &mcp);
    say(socket, &json!({ "proof": proving.unwrap_or(&ours) }));
    match read(socket) {
        Some(answer) if answer["welcome"]["session"].is_string() => Paired::Welcome,
        Some(answer) => Paired::Refused(
            answer["refused"]["code"]
                .as_str()
                .unwrap_or_default()
                .to_owned(),
        ),
        None => Paired::Refused("closed".to_owned()),
    }
}

/// The page's core, as its worker holds it: a sample open, and what the
/// user let agents do.
struct PageCore {
    core: af_api::Core,
    side: AgentSide,
    events: Vec<AgentEvent>,
    /// The calls af-mcp sent it.
    calls: usize,
}

/// A page paired and answering af-mcp's calls on its own thread, as the
/// web page's worker answers them (`af_wasm::agent_reply`).
fn page_answering(port: u16, sample: &str) -> Arc<Mutex<PageCore>> {
    let bytes = std::fs::read(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join(format!("../../testdata/sacm/{sample}")),
    )
    .unwrap_or_else(|error| panic!("{error}"));
    let mut core = af_api::Core::without_fonts(af_layout::Style::default(), "en");
    assert!(matches!(
        core.open(&bytes),
        af_api::contract::OpenResult::Opened { .. }
    ));
    // As the page's worker makes its core: it saves by downloads.
    core.saves_by_download(true);
    let held = Arc::new(Mutex::new(PageCore {
        core,
        side: AgentSide::default(),
        events: Vec::new(),
        calls: 0,
    }));
    let mut socket = dial(port);
    assert_eq!(pair(&mut socket, READ, None), Paired::Welcome);
    let page = Arc::clone(&held);
    let case = sample.to_owned();
    std::thread::spawn(move || {
        while let Ok(message) = socket.read() {
            let Message::Text(text) = message else {
                continue;
            };
            let reply = {
                let mut page = page
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner);
                page.calls += 1;
                let PageCore {
                    core, side, events, ..
                } = &mut *page;
                let reply = match serde_json::from_str::<Call>(text.as_str()) {
                    Ok(call) => side.reply(core, Some(&case), "web-test", call),
                    Err(_) => Reply::Refused {
                        code: "AF-MCP-011".to_owned(),
                        arguments: Vec::new(),
                    },
                };
                events.extend(side.take_events());
                reply
            };
            if socket
                .send(Message::text(
                    serde_json::to_string(&reply).unwrap_or_default(),
                ))
                .is_err()
            {
                break;
            }
        }
    });
    held
}

fn listens(port: u16) -> bool {
    TcpStream::connect(("127.0.0.1", port)).is_ok()
}

#[test]
fn each_test_holds_a_port_no_other_test_or_run_is_given() {
    // #978: a port the system gave could be given again before af-mcp
    // bound it. Below the ephemeral range, and claimed, it is not.
    let held: Vec<(u16, Port)> = (0..8).map(|_| port()).collect();
    let mut given: Vec<u16> = held.iter().map(|(port, _)| *port).collect();
    assert!(
        given.iter().all(|port| PORTS.contains(&u32::from(*port))),
        "{given:?}"
    );
    given.sort_unstable();
    given.dedup();
    assert_eq!(given.len(), held.len(), "{given:?}");
    // Each is claimed while held, so no other run is given it; then let go.
    let (port, claim) = &held[0];
    assert!(claim.claim.exists(), "{port}");
    let gone = claim.claim.clone();
    drop(held);
    assert!(!gone.exists());
    // Where the system's own range is read (Linux), it is below it.
    if let Ok(range) = std::fs::read_to_string("/proc/sys/net/ipv4/ip_local_port_range") {
        let low: u32 = range
            .split_whitespace()
            .next()
            .and_then(|low| low.parse().ok())
            .unwrap_or_else(|| panic!("{range}"));
        assert!(PORTS.end <= low, "the system gives ports from {low}");
    }
}

#[test]
fn nothing_listens_before_pair_and_a_code_that_is_not_one_is_refused() {
    let (port, _held) = port();
    let mut client = Client::start(port, None);
    let status = client.answered("status", json!({}));
    assert_eq!(status["mode"], "none");
    assert!(status.get("web").is_none(), "{status}");
    assert!(!listens(port), "af-mcp listens before it is paired");
    assert_eq!(
        client.refused("pair", json!({ "code": "K7QM-4TXD" })),
        ("AF-MCP-011".to_owned(), vec!["code".to_owned()])
    );
    assert!(!listens(port), "a code that is not one starts nothing");
    // A code of the 16 symbols pairing took before is not one either.
    assert_eq!(
        client.refused("pair", json!({ "code": BEFORE })),
        ("AF-MCP-011".to_owned(), vec!["code".to_owned()])
    );
    assert!(!listens(port), "a code of before starts nothing");
    // Paired, with no page to dial: it listens, and waits for one.
    let paired = client.answered("pair", json!({ "code": CODE }));
    assert_eq!(paired, json!({ "page": "waiting", "port": port }));
    assert!(listens(port));
    assert_eq!(client.answered("status", json!({}))["web"], "waiting");
}

#[test]
fn the_port_taken_is_said() {
    let (port, _held) = port();
    let _taken =
        std::net::TcpListener::bind(("127.0.0.1", port)).unwrap_or_else(|error| panic!("{error}"));
    let mut client = Client::start(port, None);
    assert_eq!(
        client.refused("pair", json!({ "code": CODE })),
        ("AF-MCP-019".to_owned(), vec![port.to_string()])
    );
}

#[test]
fn only_an_allowed_origin_to_the_loopback_host_at_the_root_is_let_in() {
    let (port, _held) = port();
    let mut client = Client::start(port, None);
    client.answered("pair", json!({ "code": CODE }));
    let host = format!("127.0.0.1:{port}");
    assert!(
        upgrade(port, Some(ORIGIN), &host, "/").contains(" 101 "),
        "the allowed origin"
    );
    assert!(
        upgrade(port, Some(ORIGIN), &format!("localhost:{port}"), "/").contains(" 101 "),
        "localhost by name"
    );
    for (origin, host, path, what) in [
        (
            Some("https://evil.example"),
            host.as_str(),
            "/",
            "another site",
        ),
        (
            Some("http://localhost:4198"),
            host.as_str(),
            "/",
            "another port of localhost",
        ),
        (
            Some("null"),
            host.as_str(),
            "/",
            "a page with no origin (a file, a sandbox)",
        ),
        (None, host.as_str(), "/", "no origin: not a browser's page"),
        (
            Some(ORIGIN),
            "evil.example:47613",
            "/",
            "a name rebound to 127.0.0.1",
        ),
        (Some(ORIGIN), host.as_str(), "/other", "another path"),
    ] {
        let answer = upgrade(port, origin, host, path);
        assert!(answer.contains(" 403 "), "{what}: {answer}");
    }
    // The built-in origins are let in without `--web-origin`; the
    // development server's only by a debug build, as these tests run
    // (WL3, decided on 14 December 2026).
    assert!(upgrade(port, Some("https://app.assurance-forge.com"), &host, "/").contains(" 101 "));
    assert_eq!(
        upgrade(port, Some("http://localhost:5183"), &host, "/").contains(" 101 "),
        cfg!(debug_assertions)
    );
    // Each refusal is logged, with the origin it sent (SD13, V16.3.1).
    let lines = lines(&client.log_holding("AF-SEC-021", 6));
    let forbidden: Vec<Value> = coded(&lines, "AF-SEC-021")
        .into_iter()
        .map(|line| line["origin"].clone())
        .collect();
    assert_eq!(
        forbidden,
        [
            json!("https://evil.example"),
            json!("http://localhost:4198"),
            json!("null"),
            Value::Null,
            json!(ORIGIN),
            json!(ORIGIN)
        ]
    );
}

#[test]
fn a_wrong_code_is_refused_and_after_five_wrong_proofs_dropped() {
    let (port, _held) = port();
    let mut client = Client::start(port, None);
    client.answered("pair", json!({ "code": CODE }));
    // A page with another code finds af-mcp's proof wrong, and proves
    // nothing: leaving with af-mcp's proof counts as a wrong proof.
    let mut other = dial(port);
    assert_eq!(
        pair(&mut other, "ANOTHERC0DE000000000000000", None),
        Paired::WrongProof
    );
    drop(other);
    std::thread::sleep(Duration::from_millis(300));
    // A page of before, holding a code of 16 symbols (here the code's first
    // 16), finds af-mcp's proof wrong as for any other code: the socket
    // carries proofs keyed by a code, never the code, so its length is
    // checked only where the agent gives it to `pair`.
    let mut before = dial(port);
    assert_eq!(
        pair(&mut before, &BEFORE.replace('-', ""), None),
        Paired::WrongProof
    );
    drop(before);
    std::thread::sleep(Duration::from_millis(300));
    // One that sends a proof anyway is refused, three more times; then the
    // code is dropped, and the right one is refused too until paired again.
    for _ in 0..3 {
        let mut guessing = dial(port);
        assert_eq!(
            pair(
                &mut guessing,
                "ANOTHERC0DE000000000000000",
                Some(&"00".repeat(32))
            ),
            Paired::Refused("AF-MCP-021".to_owned())
        );
    }
    let mut right = dial(port);
    assert_eq!(
        pair(&mut right, READ, None),
        Paired::Refused("AF-MCP-020".to_owned())
    );
    assert_eq!(client.answered("status", json!({}))["web"], "expired");
    // Paired again: the page gets in.
    client.answered("pair", json!({ "code": CODE }));
    let mut right = dial(port);
    assert_eq!(pair(&mut right, READ, None), Paired::Welcome);
    drop(right);
    // The pairing and each refusal are logged (SD13, changed on 14 December
    // 2026; V16.3.1), never the code, as given or as read, nor a proof.
    let log = client.log();
    let forms = [
        CODE,
        READ,
        &READ.to_lowercase(),
        &BEFORE.replace('-', ""),
        &"00".repeat(32),
    ];
    // Which form was found is named by its place, not written out.
    let found: Vec<usize> = (0..forms.len())
        .filter(|&at| log.contains(forms[at]))
        .collect();
    assert!(found.is_empty(), "forms {found:?} of the code in the log");
    let lines = lines(&log);
    let refusals: Vec<&Value> = coded(&lines, "AF-SEC-022")
        .into_iter()
        .map(|line| &line["refusal"])
        .collect();
    assert_eq!(
        refusals,
        [
            "AF-MCP-021",
            "AF-MCP-021",
            "AF-MCP-021",
            "AF-MCP-021",
            "AF-MCP-021",
            "AF-MCP-020"
        ],
        "{log}"
    );
    assert_eq!(coded(&lines, "AF-SEC-024").len(), 1, "{log}");
    assert_eq!(coded(&lines, "AF-SEC-019")[0]["port"], port, "{log}");
    assert_eq!(coded(&lines, "AF-SEC-020").len(), 1, "{log}");
}

#[test]
fn a_code_no_page_used_in_time_expires() {
    let (port, _held) = port();
    let mut client = Client::start(port, Some(1));
    client.answered("pair", json!({ "code": CODE }));
    std::thread::sleep(Duration::from_millis(1500));
    let mut page = dial(port);
    assert_eq!(
        pair(&mut page, READ, None),
        Paired::Refused("AF-MCP-020".to_owned())
    );
    assert_eq!(client.answered("status", json!({}))["web"], "expired");
}

#[test]
fn one_page_at_a_time_and_the_page_dials_again_with_its_code() {
    let (port, _held) = port();
    let mut client = Client::start(port, Some(1));
    // The page dials while `pair` waits for it, within the code's second.
    let dialled = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(300));
        let mut first = dial(port);
        let paired = pair(&mut first, READ, None);
        (first, paired)
    });
    assert_eq!(
        client.answered("pair", json!({ "code": CODE }))["page"],
        "connected"
    );
    let (mut first, paired) = dialled.join().unwrap_or_else(|_| panic!("the page"));
    assert_eq!(paired, Paired::Welcome);
    let mut second = dial(port);
    assert_eq!(
        pair(&mut second, READ, None),
        Paired::Refused("AF-MCP-022".to_owned())
    );
    // The first closes, as a page reloaded does: past the code's lifetime,
    // a page that paired with it dials in again (WL8).
    let _ = first.close(None);
    let _ = first.flush();
    drop(first);
    std::thread::sleep(Duration::from_millis(1500));
    let mut again = dial(port);
    assert_eq!(pair(&mut again, READ, None), Paired::Welcome);
    // Each pairing, the second page's refusal and the first page gone are
    // logged (SD13, changed on 14 December 2026).
    let lines = lines(&client.log());
    let said: Vec<(&Value, &Value)> = lines
        .iter()
        .filter(|line| line["code"] != "AF-SEC-017")
        .map(|line| (&line["code"], line.get("refusal").unwrap_or(&line["page"])))
        .collect();
    assert_eq!(
        said,
        [
            (&json!("AF-SEC-019"), &Value::Null),
            (&json!("AF-SEC-020"), &json!(1)),
            (&json!("AF-SEC-022"), &json!("AF-MCP-022")),
            (&json!("AF-SEC-025"), &json!(1)),
            (&json!("AF-SEC-020"), &json!(2)),
        ]
    );
}

#[test]
fn the_page_answers_once_the_user_lets_the_agent_read_and_file_and_applies_nothing() {
    let (port, _held) = port();
    let mut client = Client::start(port, None);
    let paired = std::thread::spawn(move || {
        // The page dials while the agent's pair waits for it.
        std::thread::sleep(Duration::from_millis(300));
        page_answering(port, "prechecks.sacm.xmi")
    });
    let answer = client.answered("pair", json!({ "code": CODE }));
    let page = paired.join().unwrap_or_else(|_| panic!("the page"));
    assert_eq!(answer["page"], "connected", "{answer}");
    let lock = || {
        page.lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    };

    // The page answers: the application, the case not named before a grant.
    let status = client.answered("status", json!({}));
    assert_eq!(status["mode"], "application", "{status}");
    assert_eq!(status["web"], "connected");
    assert!(status["case"].is_null(), "{status}");
    // The user decides what is open, and the browser cannot save for an
    // agent (question 4 of the agent save plan): refused by the page with
    // a code of its own, before anything is asked of the user.
    assert_eq!(client.refused("cases", json!({})).0, "AF-MCP-013");
    for tool in ["save", "save_review"] {
        assert_eq!(client.refused(tool, json!({})).0, "AF-MCP-035", "{tool}");
    }
    // Nor can it reach the files a case cites (#1025): refused with a code
    // of its own, and nothing asked.
    assert_eq!(
        client.refused("cited_file", json!({ "node": "Sn1" })),
        ("AF-MCP-037".to_owned(), Vec::new())
    );
    assert!(lock().side.agents(true, true, None).asks.is_empty());

    // Nothing is read before the user lets it.
    let (code, asked) = client.refused("case_overview", json!({}));
    assert_eq!(code, "AF-MCP-004");
    assert_eq!(
        client.answered("outcome", json!({ "request": asked[0] }))["outcome"],
        "waiting"
    );
    lock()
        .side
        .answer_ask(&asked[0], af_agent::grants::Answer::Once, false)
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    assert_eq!(
        client.answered("outcome", json!({ "request": asked[0] }))["outcome"],
        "allowed"
    );
    let overview = client.answered("case_overview", json!({}));
    assert_eq!(overview["of"]["case"], "prechecks.sacm.xmi", "{overview}");
    assert_eq!(overview["of"]["mode"], "application");
    // Read allowed or not, the browser does not reach the files cited.
    assert_eq!(
        client.refused("cited_file", json!({ "node": "Sn1" })).0,
        "AF-MCP-037"
    );
    assert!(lock().side.agents(true, true, None).asks.is_empty());
    let mut case_text = Vec::new();
    texts_in(&overview, &mut case_text);

    // Filing is asked for apart, and arrives in the page as it is filed.
    // The page asked for a review of G3: what the agent does on it is
    // measured where it is answered, and given with the agents (step 2 of
    // docs/roadmap/review-progress.md).
    lock().side.tell(
        Some(&af_api::contract::ReviewAsk {
            id: "R1".to_owned(),
            scope: af_api::contract::ReviewScope::Element,
            nodes: vec!["G3".to_owned()],
            at: 0.0,
        }),
        None,
    );
    let packet = client.answered("review_packet", json!({ "node": "G3" }));
    let activity = lock().side.agents(true, true, None).activity;
    assert_eq!(
        activity.map(|read| (read.request, read.node)),
        Some(("R1".to_owned(), Some("G3".to_owned())))
    );
    let pass = &packet["packet"]["passes"][0];
    let finding = json!({
        "packet": packet["packet_ref"],
        "pass": pass["id"],
        "guidelines": [pass["guideline_ids"][0]],
        "problem": "Vague."
    });
    let (code, asked) = client.refused("file_finding", finding.clone());
    assert_eq!(code, "AF-MCP-009");
    lock()
        .side
        .answer_ask(&asked[0], af_agent::grants::Answer::Once, false)
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    let filed = client.answered("file_finding", finding);
    assert_eq!(filed["finding"], "F1", "{filed}");
    assert!(lock().events.iter().any(|event| matches!(
        event,
        AgentEvent::Filed(filed) if filed.kind == "finding" && filed.id.as_deref() == Some("F1") && filed.client == "Scripted agent"
    )));

    // A proposal waits for the user: the case is as it was.
    let revision = lock().core.history().revision;
    let element = client.answered("element", json!({ "id": "G3" }));
    texts_in(&element, &mut case_text);
    texts_in(&client.answered("argument_tree", json!({})), &mut case_text);
    let proposed = client.answered(
        "propose",
        json!({
            "commands": [{ "command": "setText", "element": "G3", "field": "Statement", "text": "Changed.", "language": "en" }],
            "state": element["of"]["state"]
        }),
    );
    assert!(proposed["proposal"].is_string(), "{proposed}");
    assert_eq!(
        lock().core.history().revision,
        revision,
        "a proposal changed the case"
    );
    // No tool accepts, rejects or applies.
    let listed = client.send("tools/list", json!({}));
    let names: Vec<String> = listed["result"]["tools"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|tool| tool["name"].as_str().map(str::to_owned))
        .collect();
    assert!(!names.is_empty());
    for name in &names {
        assert!(
            !["accept", "reject", "apply"]
                .iter()
                .any(|word| name.contains(word)),
            "{name}"
        );
    }
    // af-mcp's log says the page paired and each call, and none of the
    // case's text that came over the link (MF12, #903): neither a text an
    // answer carried nor any name or statement of the case file, one word
    // long or more.
    let file = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../testdata/sacm/prechecks.sacm.xmi"),
    )
    .unwrap_or_else(|error| panic!("{error}"));
    let in_file: Vec<String> = file
        .split("content=\"")
        .skip(1)
        .filter_map(|rest| rest.split('"').next())
        .filter(|text| text.chars().count() >= 4)
        .map(str::to_owned)
        .collect();
    assert!(in_file.len() > 10, "{in_file:?}");
    case_text.extend(in_file);
    let log = client.log();
    let read = lines(&log);
    assert_eq!(coded(&read, "AF-SEC-020").len(), 1, "{log}");
    // A call the page refused, a read before the user's grant among them,
    // is logged by af-mcp with its code: the browser keeps no log (V16.3.2).
    assert!(
        coded(&read, "AF-SEC-018")
            .iter()
            .any(|line| line["tool"] == "case_overview" && line["refusal"] == "AF-MCP-004"),
        "{log}"
    );
    assert!(
        coded(&read, "AF-SEC-017")
            .iter()
            .any(|line| line["tool"] == "element" && line["client"] == "scripted"),
        "{log}"
    );
    assert!(
        case_text
            .iter()
            .any(|text| text == "Unintended braking is mitigated."),
        "{case_text:?}"
    );
    let logged: Vec<&String> = case_text
        .iter()
        .filter(|text| log.contains(text.as_str()))
        .collect();
    assert!(
        logged.is_empty(),
        "a case's text in af-mcp's log (MF12): {logged:?}\n{log}"
    );
}

#[test]
fn over_the_web_link_a_client_with_no_name_files_as_an_agent() {
    // #965: a client whose clientInfo name is empty files a finding, a mark
    // and a proposal on the page as an agent's, and its why stays its own.
    let (port, _held) = port();
    let mut client = Client::as_client(port, &[], json!({ "name": "", "version": "1.0.0" }));
    let paired = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(300));
        page_answering(port, "prechecks.sacm.xmi")
    });
    let answer = client.answered("pair", json!({ "code": CODE }));
    let page = paired.join().unwrap_or_else(|_| panic!("the page"));
    assert_eq!(answer["page"], "connected", "{answer}");
    let lock = || {
        page.lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    };
    // The user lets it read, then file.
    let allowed = |client: &mut Client, tool: &str, arguments: Value| match client
        .tool(tool, arguments.clone())
    {
        Ok(answer) => answer,
        Err((code, asked)) => {
            assert!(
                code == "AF-MCP-004" || code == "AF-MCP-009",
                "{tool}: {code}"
            );
            lock()
                .side
                .answer_ask(&asked[0], af_agent::grants::Answer::Once, false)
                .unwrap_or_else(|refusal| panic!("{refusal:?}"));
            client.answered(tool, arguments)
        }
    };
    let packet = allowed(&mut client, "review_packet", json!({ "node": "G3" }));
    let passes = packet["packet"]["passes"].clone();
    allowed(
        &mut client,
        "file_finding",
        json!({
            "packet": packet["packet_ref"],
            "pass": passes[0]["id"],
            "guidelines": [passes[0]["guideline_ids"][0]],
            "problem": "Vague."
        }),
    );
    allowed(
        &mut client,
        "mark_nothing_found",
        json!({ "packet": packet["packet_ref"], "pass": passes[1]["id"] }),
    );
    let overview = allowed(&mut client, "case_overview", json!({}));
    allowed(
        &mut client,
        "propose",
        json!({
            "commands": [{ "command": "setText", "element": "G3", "field": "Statement",
                           "text": "Changed.", "language": "en" }],
            "state": overview["of"]["state"],
            "why": "The agent's reason."
        }),
    );
    let mut page = lock();
    let review = page.core.review().unwrap_or_else(|| panic!("review"));
    let unnamed = Some(af_review::UNNAMED_CLIENT.to_owned());
    assert_eq!(review.findings[0].client, unnamed);
    assert_eq!(review.marks[0].client, unnamed);
    assert_eq!(review.proposals[0].client, unnamed);
    let id = review.proposals[0].id.clone();
    assert!(matches!(
        page.core.set_proposal_why(&id, Some("Mine.")),
        af_api::contract::ReviewResult::Refused { ref code, .. } if code == "AF-REVIEW-043"
    ));
}

#[test]
fn a_read_the_connection_closed_during_goes_on_once_the_page_dials_again() {
    let (port, _held) = port();
    let mut client = Client::start(port, None);
    let paired = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(300));
        // A page that closes as the first call arrives, as a reload does.
        let mut socket = dial(port);
        assert_eq!(pair(&mut socket, READ, None), Paired::Welcome);
        let _ = socket.read();
        drop(socket);
        std::thread::sleep(Duration::from_millis(500));
        page_answering(port, "prechecks.sacm.xmi")
    });
    client.answered("pair", json!({ "code": CODE }));
    let status = client.answered("status", json!({}));
    assert_eq!(status["mode"], "application", "{status}");
    let _page = paired.join().unwrap_or_else(|_| panic!("the page"));
}

#[test]
fn a_change_the_connection_closed_during_is_never_sent_again() {
    let (port, _held) = port();
    let mut client = Client::start(port, None);
    let paired = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(300));
        // A page that closes as the first call arrives, as a reload does.
        let mut socket = dial(port);
        assert_eq!(pair(&mut socket, READ, None), Paired::Welcome);
        let _ = socket.read();
        drop(socket);
        std::thread::sleep(Duration::from_millis(300));
        page_answering(port, "prechecks.sacm.xmi")
    });
    client.answered("pair", json!({ "code": CODE }));
    let finding =
        json!({ "packet": "G3", "pass": "p", "guidelines": ["CL.1"], "problem": "Vague." });
    assert_eq!(
        client.refused("file_finding", finding),
        ("AF-MCP-014".to_owned(), Vec::new())
    );
    let page = paired.join().unwrap_or_else(|_| panic!("the page"));
    // The page that dialled again was sent nothing: the change is not replayed.
    std::thread::sleep(Duration::from_millis(500));
    assert_eq!(
        page.lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .calls,
        0
    );
    // A read after it goes to the page.
    assert_eq!(client.answered("status", json!({}))["web"], "connected");
    assert_eq!(
        page.lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .calls,
        1
    );
}

#[test]
fn a_new_code_lets_the_page_paired_with_the_last_go() {
    let (port, _held) = port();
    let mut client = Client::start(port, None);
    let paired = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(300));
        let mut first = dial(port);
        let paired = pair(&mut first, READ, None);
        (first, paired)
    });
    assert_eq!(
        client.answered("pair", json!({ "code": CODE }))["page"],
        "connected"
    );
    let (mut first, paired) = paired.join().unwrap_or_else(|_| panic!("the page"));
    assert_eq!(paired, Paired::Welcome);
    // Another tab's code: the first page is let go, and no page is said to
    // be connected until one proves the new code.
    assert_eq!(
        client.answered(
            "pair",
            json!({ "code": "ZZZZ-4TXD-9PWR-H2FB-3NCE-6V8G-JA" })
        )["page"],
        "waiting"
    );
    assert!(
        read(&mut first).is_none(),
        "the page paired with the last code is still connected"
    );
    let mut second = dial(port);
    assert_eq!(
        pair(&mut second, "ZZZZ4TXD9PWRH2FB3NCE6V8GJA", None),
        Paired::Welcome
    );
}

#[test]
fn a_connection_that_never_finishes_its_handshake_is_shut_in_time() {
    let (port, _held) = port();
    let mut client = Client::start(port, None);
    client.answered("pair", json!({ "code": CODE }));
    // A request written a byte a second, never finished.
    let mut slow =
        TcpStream::connect(("127.0.0.1", port)).unwrap_or_else(|error| panic!("{error}"));
    let _ = slow.set_read_timeout(Some(Duration::from_millis(900)));
    let started = std::time::Instant::now();
    let mut shut = false;
    for byte in b"GET / HTTP/1.1 Host 127.0.0.1 X-Slow aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa" {
        let mut rest = [0_u8; 64];
        // Shut: a write fails, or a read ends at once.
        if slow.write_all(&[*byte]).is_err() || matches!(slow.read(&mut rest), Ok(0)) {
            shut = true;
            break;
        }
        std::thread::sleep(Duration::from_millis(100));
        if started.elapsed() > Duration::from_secs(12) {
            break;
        }
    }
    assert!(shut, "the connection was not shut");
    assert!(
        started.elapsed() < Duration::from_secs(8),
        "shut late: {:?}",
        started.elapsed()
    );
}

/// Whether the other end of `stream` closed it within `wait`: a read that
/// ends or fails, not one that waits.
fn closed_within(stream: &mut TcpStream, wait: Duration) -> bool {
    let _ = stream.set_read_timeout(Some(wait));
    let mut rest = [0_u8; 64];
    match stream.read(&mut rest) {
        Ok(0) => true,
        Ok(_) => false,
        Err(error) => !matches!(
            error.kind(),
            std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
        ),
    }
}

#[test]
fn four_handshakes_are_held_at_once_and_a_fifth_closed_unread() {
    // #905: four connections in their handshake, saying nothing; the fifth
    // is closed at once, and the four are not.
    let (port, _held) = port();
    let mut client = Client::start(port, None);
    client.answered("pair", json!({ "code": CODE }));
    let connect =
        || TcpStream::connect(("127.0.0.1", port)).unwrap_or_else(|error| panic!("{error}"));
    let mut held: Vec<TcpStream> = (0..4).map(|_| connect()).collect();
    let mut fifth = connect();
    assert!(
        closed_within(&mut fifth, Duration::from_secs(2)),
        "the fifth was let in"
    );
    // More closed unread while the four are held: logged once, not once
    // each, so that a flood of connections does not flood the log.
    for _ in 0..20 {
        let mut more = connect();
        assert!(closed_within(&mut more, Duration::from_secs(2)));
    }
    for (index, stream) in held.iter_mut().enumerate() {
        assert!(
            !closed_within(stream, Duration::from_millis(200)),
            "handshake {index} was closed"
        );
    }
    // Each held is shut at its handshake's end, and a page dials in again
    // once their threads have let them go (a moment after each is shut).
    for stream in &mut held {
        assert!(closed_within(stream, Duration::from_secs(8)));
    }
    let started = std::time::Instant::now();
    let mut page = loop {
        match try_dial(port) {
            Ok(page) => break page,
            Err(error) if started.elapsed() > Duration::from_secs(5) => panic!("dial: {error}"),
            Err(_) => std::thread::sleep(Duration::from_millis(100)),
        }
    };
    assert_eq!(pair(&mut page, READ, None), Paired::Welcome);
    drop(page);
    // The four held said nothing in time.
    let lines = lines(&client.log_holding("AF-SEC-023", 4));
    assert_eq!(coded(&lines, "AF-SEC-027").len(), 1);
    assert_eq!(coded(&lines, "AF-SEC-023").len(), 4);
}

/// The page's first message, `{"pair":{"page":...}}`, padded with spaces to
/// `length` bytes: JSON as the page could send it.
fn hello_of(length: usize) -> String {
    let hello = json!({ "pair": { "page": "aa".repeat(32) } }).to_string();
    format!("{hello}{}", " ".repeat(length - hello.len()))
}

#[test]
fn a_message_of_the_limit_is_read_and_one_longer_closes_the_connection() {
    // #905: 16 MiB, af-link's line.
    const MESSAGE_MAX: usize = 16 * 1024 * 1024;
    let (port, _held) = port();
    let mut client = Client::start(port, None);
    client.answered("pair", json!({ "code": CODE }));
    let mut over = dial(port);
    // af-mcp may close it from the frame's header, before all is written:
    // the write fails then, as the read would.
    let sent = over.send(Message::text(hello_of(MESSAGE_MAX + 1)));
    assert!(
        sent.is_err() || read(&mut over).is_none(),
        "a message over the limit was read"
    );
    let mut fits = dial(port);
    fits.send(Message::text(hello_of(MESSAGE_MAX)))
        .unwrap_or_else(|error| panic!("{error}"));
    let answer = read(&mut fits).unwrap_or_else(|| panic!("the limit was not read"));
    assert!(answer["challenge"]["mcp"].is_string(), "{answer}");
}

#[test]
fn a_page_silent_past_the_limit_is_taken_as_gone_and_one_that_pings_is_not() {
    // #905: 45 seconds, shortened here to 2 (SILENCE_VARIABLE): a page put
    // to sleep does not hold the link; a page that pings stays.
    let (port, _held) = port();
    let mut client = Client::shortened(port, &[(af_mcp::web::SILENCE_VARIABLE, 2)]);
    client.answered("pair", json!({ "code": CODE }));
    let mut pinging = dial(port);
    assert_eq!(pair(&mut pinging, READ, None), Paired::Welcome);
    let _ = pinging
        .get_ref()
        .set_read_timeout(Some(Duration::from_millis(250)));
    let started = std::time::Instant::now();
    while started.elapsed() < Duration::from_secs(4) {
        pinging
            .send(Message::Ping(Vec::new().into()))
            .unwrap_or_else(|error| panic!("dropped while pinging: {error}"));
        match pinging.read() {
            Ok(Message::Close(_)) => panic!("dropped while pinging"),
            Ok(_) => {}
            Err(tungstenite::Error::Io(error))
                if matches!(
                    error.kind(),
                    std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
                ) => {}
            Err(error) => panic!("dropped while pinging: {error}"),
        }
    }
    let _ = pinging.close(None);
    let _ = pinging.flush();
    drop(pinging);
    // Let the page that pinged go, then one that says nothing.
    std::thread::sleep(Duration::from_millis(500));
    let mut silent = dial(port);
    assert_eq!(pair(&mut silent, READ, None), Paired::Welcome);
    let started = std::time::Instant::now();
    let _ = silent
        .get_ref()
        .set_read_timeout(Some(Duration::from_secs(8)));
    // Read only now: what the page hears is af-mcp closing it.
    loop {
        match silent.read() {
            Ok(Message::Close(_)) | Err(_) => break,
            Ok(_) => {}
        }
    }
    let after = started.elapsed();
    assert!(
        after >= Duration::from_millis(1900) && after < Duration::from_secs(6),
        "closed after {after:?}"
    );
}

#[test]
fn over_the_web_link_an_agent_reads_the_library_the_page_told() {
    let (port, _held) = port();
    let mut client = Client::start(port, None);
    let paired = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(300));
        page_answering(port, "prechecks.sacm.xmi")
    });
    assert_eq!(
        client.answered("pair", json!({ "code": CODE }))["page"],
        "connected"
    );
    let page = paired.join().unwrap_or_else(|_| panic!("the page"));
    let lock = || {
        page.lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    };
    // The page tells its core the library it read, by source and file name
    // (TP15, #900), as `tellAgentsPatterns` does in its worker.
    let text = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../ui/src/patterns/argument-over-each-item.sacm"),
    )
    .unwrap_or_else(|error| panic!("{error}"));
    lock()
        .core
        .set_pattern_library(vec![af_api::contract::LibraryPattern {
            source: "shipped".to_owned(),
            name: "argument-over-each-item.sacm".to_owned(),
            text: text.clone(),
        }]);
    // Read only once the user lets the agent read the case, and only when
    // they include their library: here they do not. The library is not
    // listed, and a key of it is refused as not shared.
    let (code, asked) = client.refused("patterns", json!({}));
    assert_eq!(code, "AF-MCP-004");
    lock()
        .side
        .answer_ask(&asked[0], af_agent::grants::Answer::Once, false)
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    let unshared = client.answered("patterns", json!({}));
    assert!(unshared.get("library").is_none(), "{unshared}");
    let (code, arguments) = client.refused(
        "pattern",
        json!({ "library": "shipped/argument-over-each-item.sacm@000000000000" }),
    );
    assert_eq!(
        (code.as_str(), arguments),
        (
            "AF-MCP-026",
            vec!["shipped/argument-over-each-item.sacm@000000000000".to_owned()]
        )
    );
    // The case opened again asks again; this time the user includes it.
    lock().side.case_changed();
    let (code, asked) = client.refused("patterns", json!({}));
    assert_eq!(code, "AF-MCP-004");
    lock()
        .side
        .answer_ask(&asked[0], af_agent::grants::Answer::Once, true)
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    let patterns = client.answered("patterns", json!({}));
    assert_eq!(patterns["of"]["mode"], "application", "{patterns}");
    let key = patterns["library"][0]["library"]
        .as_str()
        .unwrap_or_default()
        .to_owned();
    assert!(
        key.strip_prefix("shipped/argument-over-each-item.sacm@")
            .is_some_and(|digest| digest.len() == 12),
        "{key}"
    );
    assert_eq!(
        patterns["library"],
        json!([{
            "library": key,
            "source": "shipped",
            "name": "Argument over each item",
            "identifier": "argument-over-each-item",
            "version": "1.0",
            "intent": patterns["library"][0]["intent"]
        }]),
        "{patterns}"
    );
    assert!(patterns["library"][0]["intent"].is_string());
    let read = client.answered("pattern", json!({ "library": key }));
    assert_eq!(read["library"], key.as_str());
    assert_eq!(read["text"].as_str(), Some(text.as_str()));
    assert!(
        read["balls"]
            .as_array()
            .is_some_and(|balls| !balls.is_empty())
    );
    // The user stops sharing it: hidden again, while the case is read.
    let client_name = lock()
        .side
        .agents(true, true, None)
        .clients
        .iter()
        .find(|shown| shown.library)
        .map(|shown| shown.name.clone())
        .unwrap_or_else(|| panic!("a client shown sharing the library"));
    assert!(lock().side.withdraw_library(&client_name));
    let patterns = client.answered("patterns", json!({}));
    assert!(patterns.get("library").is_none(), "{patterns}");
    assert_eq!(
        client.refused("pattern", json!({ "library": key })).0,
        "AF-MCP-026"
    );
}

#[test]
fn au7_over_the_web_link_review_changes_waits_for_the_page() {
    let (port, _held) = port();
    let mut client = Client::start(port, None);
    let paired = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(300));
        page_answering(port, "prechecks.sacm.xmi")
    });
    client.answered("pair", json!({ "code": CODE }));
    let page = paired.join().unwrap_or_else(|_| panic!("the page"));
    let (_, asked) = client.refused("case_overview", json!({}));
    page.lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .side
        .answer_ask(&asked[0], af_agent::grants::Answer::WhileOpen, false)
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    let state = client.answered("case_overview", json!({}))["of"]["state"].clone();
    let since = client.answered("review", json!({}))["since"].clone();
    let proposal = json!({
        "commands": [{ "command": "setText", "element": "G3", "field": "Statement", "text": "Changed.", "language": "en" }],
        "state": state
    });
    let (code, filing) = client.refused("propose", proposal.clone());
    assert_eq!(code, "AF-MCP-009");
    // The user allows filing while af-mcp waits: told then.
    let user = Arc::clone(&page);
    let ask = filing[0].clone();
    let answering = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(1500));
        user.lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .side
            .answer_ask(&ask, af_agent::grants::Answer::Once, false)
    });
    let started = std::time::Instant::now();
    let told = client.answered("review_changes", json!({ "since": since, "wait": 40 }));
    let took = started.elapsed();
    assert!(answering.join().is_ok_and(|answered| answered.is_ok()));
    assert!(
        took >= Duration::from_secs(1) && took < Duration::from_secs(20),
        "{took:?}"
    );
    assert_eq!(told["changed"], true, "{told}");
    assert_eq!(told["answered"][0]["request"], filing[0].as_str(), "{told}");
    assert_eq!(told["answered"][0]["outcome"], "allowed", "{told}");
    // Filed now; the user rejects it, and the next wait tells so.
    let filed = client.answered("propose", proposal);
    let id = filed["proposal"].as_str().unwrap_or_default().to_owned();
    let rejected = page
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .core
        .reject_proposal(&id, None, Some("Not that."), 1.0);
    assert!(matches!(
        rejected,
        af_api::contract::ReviewResult::Done { .. }
    ));
    let decided = client.answered(
        "review_changes",
        json!({ "since": told["since"], "wait": 40 }),
    );
    assert_eq!(decided["rejected"][0]["id"], id.as_str(), "{decided}");
    assert_eq!(decided["rejected"][0]["note"], "Not that.", "{decided}");
}

#[test]
fn over_the_web_link_the_agent_is_told_what_is_unsaved_and_hears_the_save() {
    // #1045, option 4: the page's save is a download, and the wait answers
    // when the user saves.
    let (port, _held) = port();
    let mut client = Client::start(port, None);
    let paired = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(300));
        page_answering(port, "prechecks.sacm.xmi")
    });
    client.answered("pair", json!({ "code": CODE }));
    let page = paired.join().unwrap_or_else(|_| panic!("the page"));
    let before = client.answered("status", json!({}));
    assert!(before.get("save_state").is_none(), "{before}");
    let (_, asked) = client.refused("case_overview", json!({}));
    page.lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .side
        .answer_ask(&asked[0], af_agent::grants::Answer::WhileOpen, false)
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    let since = client.answered("review", json!({}))["since"].clone();
    let status = client.answered("status", json!({}));
    assert_eq!(
        status["save_state"],
        json!({ "case_unsaved": false, "review_unsaved": false, "saved_by": "download" }),
        "{status}"
    );
    // While af-mcp waits, the user edits, which is no news, then saves,
    // which is: told then, with nothing else changed.
    let user = Arc::clone(&page);
    let saving = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(1000));
        let edited = matches!(
            user.lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .core
                .set_text(
                    "G3",
                    af_api::contract::TextField::Statement,
                    "Detected within 50 ms."
                ),
            af_api::contract::EditResult::Applied { .. }
        );
        std::thread::sleep(Duration::from_millis(2000));
        let mut held = user
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let revision = held.core.revision();
        edited
            && matches!(
                held.core.write(),
                af_api::contract::WriteResult::Written { .. }
            )
            && held.core.mark_saved(revision, 1_764_000_042_000.0)
    });
    let started = std::time::Instant::now();
    let told = client.answered("review_changes", json!({ "since": since, "wait": 40 }));
    let took = started.elapsed();
    assert!(saving.join().unwrap_or(false), "saved");
    assert!(
        took >= Duration::from_millis(2500) && took < Duration::from_secs(20),
        "{took:?}"
    );
    assert_eq!(told["changed"], false, "{told}");
    assert_eq!(
        told["save_state"],
        json!({
            "case_unsaved": false,
            "case_saved_at": 1_764_000_042_000_u64,
            "review_unsaved": false,
            "saved_by": "download"
        }),
        "{told}"
    );
}

#[test]
fn a_save_made_before_the_wait_is_told_at_once() {
    // #1057: the user saved after the agent's last answer and before its
    // wait reached af-mcp. The save state the agent was told rides in
    // `since`, so the wait answers at once rather than after the whole wait.
    let (port, _held) = port();
    let mut client = Client::start(port, None);
    let paired = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(300));
        page_answering(port, "prechecks.sacm.xmi")
    });
    client.answered("pair", json!({ "code": CODE }));
    let page = paired.join().unwrap_or_else(|_| panic!("the page"));
    let (_, asked) = client.refused("case_overview", json!({}));
    page.lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .side
        .answer_ask(&asked[0], af_agent::grants::Answer::WhileOpen, false)
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    let since = client.answered("review", json!({}))["since"].clone();
    let edit = |text: &str| {
        assert!(matches!(
            page.lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .core
                .set_text("G3", af_api::contract::TextField::Statement, text),
            af_api::contract::EditResult::Applied { .. }
        ));
    };
    let save = |at: f64| {
        let mut held = page
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let revision = held.core.revision();
        assert!(matches!(
            held.core.write(),
            af_api::contract::WriteResult::Written { .. }
        ));
        assert!(held.core.mark_saved(revision, at));
    };
    // The agent is told the case is unsaved.
    edit("Detected within 50 ms.");
    let told = client.answered("review_changes", json!({ "since": since }));
    assert_eq!(told["save_state"]["case_unsaved"], true, "{told}");
    // The user saves before the agent waits: told at once.
    save(1_764_000_042_000.0);
    let started = std::time::Instant::now();
    let saved = client.answered(
        "review_changes",
        json!({ "since": told["since"], "wait": 40 }),
    );
    let took = started.elapsed();
    assert!(took < Duration::from_secs(5), "{took:?}");
    assert_eq!(saved["save_state"]["case_unsaved"], false, "{saved}");
    assert_eq!(
        saved["save_state"]["case_saved_at"], 1_764_000_042_000_u64,
        "{saved}"
    );
    // An edit since the agent was told is no news: the wait runs on.
    edit("Detected within 40 ms.");
    let started = std::time::Instant::now();
    let waited = client.answered(
        "review_changes",
        json!({ "since": saved["since"], "wait": 3 }),
    );
    assert!(started.elapsed() >= Duration::from_millis(2500), "{waited}");
    assert_eq!(waited["save_state"]["case_unsaved"], true, "{waited}");
}
