//! The page's side of the web link, scripted: a port of a test's own, and the
//! WebSocket and pairing a page does.

use std::net::TcpStream;
use std::time::Duration;

use af_mcp::web::{MCP_PROOF, PAGE_PROOF, proof};
use serde_json::{Value, json};
use tungstenite::handshake::client::generate_key;
use tungstenite::{Message, WebSocket};

/// The origin the scripted page says it is: let in with `--web-origin`.
pub const ORIGIN: &str = "http://localhost:4199";
pub const CODE: &str = "K7QM-4TXD-9PWR-H2FB-3NCE-6V8G-JA";
pub const READ: &str = "K7QM4TXD9PWRH2FB3NCE6V8GJA";

/// The ports the tests listen on: below the ephemeral range of each system
/// as it is set by default (Linux's from 32768, Windows' and macOS's from
/// 49152), so no port the system gives, to a `bind` of port 0 or to a
/// connection, is one of them. A Linux host that widens it is checked by
/// `each_test_holds_a_port_no_other_test_or_run_is_given`.
pub const PORTS: std::ops::Range<u32> = 20_000..32_000;
/// Where each run starts in [`PORTS`], apart from another run's.
pub const STRIDE: u32 = 64;
/// A claim older than this is of a run that ended without removing it: the
/// web tests take seconds.
pub const STALE: Duration = Duration::from_secs(600);

/// A port held for one test, apart from the default and the browser tests'
/// (#978): while it is, no other test, of this run or of another (a second
/// checkout), is given it, as a file in the temporary folder names it, made
/// new. Removed as the test ends.
pub struct Port {
    pub claim: std::path::PathBuf,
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
pub fn port() -> (u16, Port) {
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

/// A page dialled in, its WebSocket open, nothing said yet.
pub fn dial(port: u16) -> WebSocket<TcpStream> {
    try_dial(port).unwrap_or_else(|error| panic!("dial: {error}"))
}

/// A page dialling in: its WebSocket, or why it was not opened.
pub fn try_dial(port: u16) -> Result<WebSocket<TcpStream>, String> {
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

pub fn read(socket: &mut WebSocket<TcpStream>) -> Option<Value> {
    loop {
        match socket.read() {
            Ok(Message::Text(text)) => return serde_json::from_str(text.as_str()).ok(),
            Ok(Message::Ping(_) | Message::Pong(_)) => {}
            _ => return None,
        }
    }
}

pub fn say(socket: &mut WebSocket<TcpStream>, value: &Value) {
    socket
        .send(Message::text(value.to_string()))
        .unwrap_or_else(|error| panic!("{error}"));
}

/// How the scripted page's pairing ended.
#[derive(Debug, PartialEq)]
pub enum Paired {
    Welcome,
    /// af-mcp refused with this code.
    Refused(String),
    /// af-mcp's proof was not of the page's code: the page closed.
    WrongProof,
}

/// Plays the page's side of the pairing, holding `code`; `proving` is the
/// proof the page sends, when not its own.
pub fn pair(socket: &mut WebSocket<TcpStream>, code: &str, proving: Option<&str>) -> Paired {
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
