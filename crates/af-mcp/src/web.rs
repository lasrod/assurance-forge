//! The web link (milestone 5, step 3; "The web link" in `ARCHITECTURE.md`,
//! WL1 to WL12): af-mcp's side of the WebSocket the web page dials.
//!
//! A browser tab cannot listen, so af-mcp does, on 127.0.0.1 only, and only
//! once its agent has called `pair` with the code the page shows (WL4,
//! WL5). The page dials while Agents (MCP) is on there. Before anything is
//! said, the HTTP handshake is refused unless it comes from an allowed
//! `Origin` to this port on the loopback `Host` (WL3). Then each side
//! proves it holds the pairing code without sending it: af-mcp first, so a
//! program squatting on the port learns nothing from the page, then the
//! page (WL5). One page at a time (WL6). After that, the messages are the
//! desktop link's: af-mcp sends a [`Call`], the page answers a [`Reply`]
//! (`af_agent::link`), one JSON text each.

use std::io;
use std::net::{Shutdown, TcpListener, TcpStream};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use af_agent::link::{Call, Reply};
use af_agent::{Paired, Refusal, codes};
use hmac::{Hmac, KeyInit as _, Mac as _};
use serde::{Deserialize, Serialize};
use sha2::Sha256;
use tungstenite::handshake::server::{ErrorResponse, Request, Response};
use tungstenite::protocol::WebSocketConfig;
use tungstenite::{Message, WebSocket};

use crate::log::{Line, codes as log_codes};

/// The port af-mcp listens on for the page, unless `--web-port` says
/// another: fixed, as the page must know it, below the range Windows hands
/// out to outgoing connections (WL4, proposed).
pub const DEFAULT_PORT: u16 = 47613;

/// The pages allowed to dial (WL3, decided on 14 December 2026): the
/// deployed sites (#562). `--web-origin` adds one, as the browser tests do
/// for their preview server.
pub const ORIGINS: &[&str] = &[
    "https://app.assurance-forge.com",
    "https://daily.assurance-forge.com",
];

/// The development server's pages (`pnpm --dir ui dev`), allowed to dial
/// only a debug build of af-mcp, as `cargo run -p af-mcp` makes (WL3): a
/// released af-mcp lets in no page served on that local port.
pub const DEVELOPMENT_ORIGINS: &[&str] = &["http://localhost:5183", "http://127.0.0.1:5183"];

/// The origins af-mcp lets in without `--web-origin`: [`ORIGINS`], and,
/// in a `development` build, [`DEVELOPMENT_ORIGINS`] (WL3). af-mcp asks
/// for its own build's (`cfg!(debug_assertions)`).
#[must_use]
pub fn built_in_origins(development: bool) -> Vec<String> {
    let development = if development {
        DEVELOPMENT_ORIGINS
    } else {
        &[]
    };
    ORIGINS
        .iter()
        .chain(development)
        .map(|origin| (*origin).to_owned())
        .collect()
}

/// How long a connection has to finish its handshake and pairing.
const HANDSHAKE_WAIT: Duration = Duration::from_secs(5);
/// A code no page has used this long after it was given expires (WL5).
pub const CODE_LIFETIME: Duration = Duration::from_secs(10 * 60);
/// Shortens [`CODE_LIFETIME`], in seconds, for the tests and nothing else:
/// it never lengthens it. Read only in a build for the tests
/// (`af_link::test_variable`, TM3).
pub const LIFETIME_VARIABLE: &str = "ASSURANCE_FORGE_PAIRING_LIFETIME";
/// Wrong proofs of a code before it is dropped (WL5).
pub const PROOF_TRIES: u32 = 5;
/// Connections in their handshake at once; more are closed unread.
const HANDSHAKES_AT_ONCE: usize = 4;
/// How long `pair` waits for the page to connect with the code.
const PAIR_WAIT: Duration = Duration::from_secs(5);
/// How long a read the link closed during waits for the page to dial again
/// before it is tried once more (DL3).
const REDIAL_WAIT: Duration = Duration::from_secs(4);
/// How often the connection looks for a call or a message.
const POLL: Duration = Duration::from_millis(50);
/// A ping this often, and a page heard from none in [`SILENT_MAX`] is
/// taken as gone: a page put to sleep does not hold the link.
const PING_EVERY: Duration = Duration::from_secs(15);
const SILENT_MAX: Duration = Duration::from_secs(45);
/// Shortens [`SILENT_MAX`], in seconds, for the tests and nothing else: it
/// never lengthens it. Read only in a build for the tests
/// (`af_link::test_variable`, TM3).
pub const SILENCE_VARIABLE: &str = "ASSURANCE_FORGE_WEB_SILENCE";
/// The largest message either side sends, as af-link's line (16 MiB).
const MESSAGE_MAX: usize = 16 * 1024 * 1024;

/// The page's first message: a nonce of its own, new for the connection.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Hello {
    pub pair: PageNonce,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PageNonce {
    /// 32 random bytes, as hex.
    pub page: String,
}

/// af-mcp's answer to [`Hello`]: its own nonce, and its proof that it
/// holds the code ([`proof`] of [`MCP_PROOF`]).
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Challenge {
    pub challenge: Proven,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Proven {
    pub mcp: String,
    pub proof: String,
}

/// The page's proof that it holds the code ([`proof`] of [`PAGE_PROOF`]),
/// sent only once af-mcp's is right.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PageProof {
    pub proof: String,
}

/// The pairing done: what the page answers from now on is af-mcp's
/// session `session`'s calls.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Welcome {
    pub welcome: Session,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Session {
    pub session: String,
}

/// Why af-mcp closes a connection before it is paired: AF-MCP-020,
/// AF-MCP-021 or AF-MCP-022.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Refused {
    pub refused: Code,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Code {
    pub code: String,
}

/// What af-mcp's proof is of: its label, the page's nonce, its own.
pub const MCP_PROOF: &str = "af-mcp";
/// What the page's proof is of.
pub const PAGE_PROOF: &str = "page";

/// HMAC-SHA-256 of `label`, `page` and `mcp`, one to a line, keyed by the
/// pairing code as given (26 letters and digits), as hex. The page computes
/// the same with Web Crypto (`ui/src/core/webAgents.ts`).
pub fn proof(code: &str, label: &str, page: &str, mcp: &str) -> String {
    hex(&mac(code, label, page, mcp).finalize().into_bytes())
}

/// HMAC-SHA-256 keyed by `key`.
fn keyed(key: &[u8]) -> Hmac<Sha256> {
    match Hmac::<Sha256>::new_from_slice(key) {
        Ok(mac) => mac,
        Err(_) => unreachable!("HMAC takes a key of any length"),
    }
}

fn mac(code: &str, label: &str, page: &str, mcp: &str) -> Hmac<Sha256> {
    let mut mac = keyed(code.as_bytes());
    mac.update(format!("{label}\n{page}\n{mcp}").as_bytes());
    mac
}

/// Whether `given`, as hex, is the page's proof for `code`: compared in
/// constant time (`hmac`'s `verify_slice`).
fn page_proved(code: &str, page: &str, mcp: &str, given: &str) -> bool {
    unhex(given).is_some_and(|given| {
        mac(code, PAGE_PROOF, page, mcp)
            .verify_slice(&given)
            .is_ok()
    })
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn unhex(text: &str) -> Option<Vec<u8>> {
    if !text.len().is_multiple_of(2) {
        return None;
    }
    (0..text.len())
        .step_by(2)
        .map(|at| {
            text.get(at..at + 2)
                .and_then(|pair| u8::from_str_radix(pair, 16).ok())
        })
        .collect()
}

fn nonce() -> io::Result<String> {
    let mut bytes = [0_u8; 32];
    getrandom::fill(&mut bytes).map_err(|error| io::Error::other(error.to_string()))?;
    Ok(hex(&bytes))
}

/// The letters a code is written in: Crockford's base 32, which leaves out
/// I, L, O and U.
const ALPHABET: &[u8] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";
/// A code's length: 26 symbols of 5 bits, 130 bits, which the page draws
/// from its generator (WL5, #920). A code of any other length, such as the
/// 16 symbols of before, is not one.
pub const CODE_LENGTH: usize = 26;

/// The code as given, read as the page writes it: upper case, without the
/// dashes and spaces between its groups, I and L read as 1 and O as 0.
/// `None` for anything else.
pub fn read_code(given: &str) -> Option<String> {
    let code: String = given
        .chars()
        .filter(|symbol| !matches!(symbol, '-' | ' '))
        .map(|symbol| match symbol.to_ascii_uppercase() {
            'I' | 'L' => '1',
            'O' => '0',
            other => other,
        })
        .collect();
    (code.len() == CODE_LENGTH && code.bytes().all(|symbol| ALPHABET.contains(&symbol)))
        .then_some(code)
}

/// A call for the page and where its reply goes.
type Job = (Call, mpsc::Sender<io::Result<Reply>>);

struct Given {
    code: String,
    at: Instant,
    lifetime: Duration,
    /// A page has paired with it: it no longer expires, so the page can
    /// dial again after a reload or a dropped connection (WL8).
    used: bool,
    wrong: u32,
    /// Expired unused, or dropped after [`PROOF_TRIES`] wrong proofs.
    dropped: bool,
}

impl Given {
    fn valid(&mut self) -> bool {
        if !self.used && self.at.elapsed() > self.lifetime {
            self.dropped = true;
        }
        !self.dropped
    }
}

struct Connected {
    id: u64,
    jobs: mpsc::Sender<Job>,
}

#[derive(Default)]
struct State {
    given: Option<Given>,
    page: Option<Connected>,
    handshakes: usize,
    /// Connections are being closed unread, [`HANDSHAKES_AT_ONCE`] being
    /// in their handshake: logged once until one of them ends.
    refusing: bool,
    pages: u64,
}

struct Shared {
    state: Mutex<State>,
    changed: Condvar,
    /// af-mcp's session, as its log lines name it.
    session: String,
}

impl Shared {
    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// af-mcp's side of the web link: the port, the origins allowed, and,
/// once paired, the listener and the page connected.
pub struct Web {
    port: u16,
    origins: Vec<String>,
    /// af-mcp's session, as the welcome names it.
    session: String,
    listening: bool,
    lifetime: Duration,
    shared: Arc<Shared>,
}

impl Web {
    /// The web link on `port`, letting in `origins` beside this build's
    /// [`built_in_origins`]; nothing listens until [`Web::pair`].
    pub fn new(port: u16, origins: &[String], session: &str) -> Self {
        let lifetime = shortened(test_seconds(LIFETIME_VARIABLE), CODE_LIFETIME);
        let mut allowed = built_in_origins(cfg!(debug_assertions));
        allowed.extend(
            origins
                .iter()
                .map(|origin| origin.trim_end_matches('/').to_ascii_lowercase()),
        );
        Self {
            port,
            origins: allowed,
            session: session.to_owned(),
            listening: false,
            lifetime,
            shared: Arc::new(Shared {
                state: Mutex::new(State::default()),
                changed: Condvar::new(),
                session: session.to_owned(),
            }),
        }
    }

    /// `pair`: the page's code, as the user gave it to the agent. The
    /// first starts listening on 127.0.0.1; each replaces the code before.
    /// Waits a few seconds for the page to connect with it.
    ///
    /// # Errors
    ///
    /// AF-MCP-011 naming `code` for one that is not a code; AF-MCP-019
    /// with the port when it cannot be listened on.
    pub fn pair(&mut self, given: &str) -> Result<Paired, Refusal> {
        let code = read_code(given)
            .ok_or_else(|| Refusal::new(codes::ARGUMENT, vec!["code".to_owned()]))?;
        if !self.listening {
            let listener = TcpListener::bind(("127.0.0.1", self.port))
                .map_err(|_| Refusal::new(codes::WEB_PORT_TAKEN, vec![self.port.to_string()]))?;
            let shared = Arc::clone(&self.shared);
            let origins = self.origins.clone();
            let (port, session) = (self.port, self.session.clone());
            std::thread::Builder::new()
                .name("af-mcp web".to_owned())
                .spawn(move || listen(&listener, &shared, &origins, port, &session))
                .map_err(|_| Refusal::new(codes::WEB_PORT_TAKEN, vec![self.port.to_string()]))?;
            self.listening = true;
            Line {
                port: Some(self.port),
                ..Line::new(log_codes::WEB_LISTENING).in_session(&self.session)
            }
            .write();
        }
        let mut state = self.shared.lock();
        let same = state
            .given
            .as_ref()
            .is_some_and(|given| given.code == code && !given.dropped);
        if !same {
            // A page paired with the code replaced is not the one the user
            // means now: it is let go, and is sent no call again.
            if let Some(page) = state.page.take() {
                Line {
                    page: Some(page.id),
                    ..Line::new(log_codes::WEB_PAGE_LET_GO).in_session(&self.session)
                }
                .write();
            }
            state.given = Some(Given {
                code,
                at: Instant::now(),
                lifetime: self.lifetime,
                used: false,
                wrong: 0,
                dropped: false,
            });
        }
        let (state, _) = self
            .shared
            .changed
            .wait_timeout_while(state, PAIR_WAIT, |state| state.page.is_none())
            .unwrap_or_else(PoisonError::into_inner);
        Ok(Paired {
            page: if state.page.is_some() {
                "connected"
            } else {
                "waiting"
            }
            .to_owned(),
            port: self.port,
        })
    }

    /// What `status` says of the web link: none before a code is given;
    /// `connected`, `waiting` or `expired`.
    pub fn status(&self) -> Option<String> {
        let mut state = self.shared.lock();
        let connected = state.page.is_some();
        let given = state.given.as_mut()?;
        Some(
            if connected {
                "connected"
            } else if given.valid() {
                "waiting"
            } else {
                "expired"
            }
            .to_owned(),
        )
    }

    /// Whether a page is connected.
    pub fn connected(&self) -> bool {
        self.shared.lock().page.is_some()
    }

    /// Waits up to [`REDIAL_WAIT`] for a page to be connected again, after
    /// the link closed during a read.
    pub fn redialled(&self) -> bool {
        let state = self.shared.lock();
        let (state, _) = self
            .shared
            .changed
            .wait_timeout_while(state, REDIAL_WAIT, |state| state.page.is_none())
            .unwrap_or_else(PoisonError::into_inner);
        state.page.is_some()
    }

    /// Sends `call` to the page connected and waits for its reply,
    /// `af_link::CALL_WAIT` at most.
    ///
    /// # Errors
    ///
    /// `NotConnected` when no page is connected or the call was never
    /// sent to it. Otherwise the connection closed, what came back is not a
    /// reply, or none came in time: the call may or may not have been
    /// answered, and that connection is not used again.
    pub fn call(&self, call: &Call) -> io::Result<Reply> {
        let (id, jobs) = self
            .shared
            .lock()
            .page
            .as_ref()
            .map(|page| (page.id, page.jobs.clone()))
            .ok_or_else(|| io::Error::new(io::ErrorKind::NotConnected, "no page"))?;
        let (back, reply) = mpsc::channel();
        // Not queued, or dropped unread when the connection ended: never sent.
        jobs.send((call.clone(), back))
            .map_err(|_| io::Error::new(io::ErrorKind::NotConnected, "page gone"))?;
        match reply.recv_timeout(af_link::CALL_WAIT + POLL * 4) {
            Ok(replied) => replied,
            Err(RecvTimeoutError::Disconnected) => {
                Err(io::Error::new(io::ErrorKind::NotConnected, "page gone"))
            }
            Err(RecvTimeoutError::Timeout) => {
                // That connection is not used again: a read tried once more
                // waits for the page to dial again.
                gone(&self.shared, id);
                Err(io::Error::new(io::ErrorKind::TimedOut, "no reply in time"))
            }
        }
    }
}

/// The variable `name` kept for the tests, as text (`af_link::test_variable`).
fn test_seconds(name: &str) -> Option<String> {
    af_link::test_variable(name).and_then(|value| value.into_string().ok())
}

/// `longest`, or the seconds `given` names when they are fewer: what a
/// test sets to shorten a wait, never to lengthen it.
fn shortened(given: Option<String>, longest: Duration) -> Duration {
    given
        .and_then(|seconds| seconds.parse().ok())
        .map_or(longest, |seconds| Duration::from_secs(seconds).min(longest))
}

/// Takes each connection, a few at a time, each on a thread of its own.
fn listen(
    listener: &TcpListener,
    shared: &Arc<Shared>,
    origins: &[String],
    port: u16,
    session: &str,
) {
    for stream in listener.incoming() {
        let Ok(stream) = stream else {
            // Out of descriptors, say: wait a moment rather than spin.
            std::thread::sleep(Duration::from_millis(100));
            continue;
        };
        {
            let mut state = shared.lock();
            if state.handshakes >= HANDSHAKES_AT_ONCE {
                // Logged once while it stays full: any user of the computer
                // can open connections as fast as they are closed, and
                // must not flood the log with them.
                let first = !std::mem::replace(&mut state.refusing, true);
                drop(state);
                if first {
                    Line::new(log_codes::WEB_TOO_MANY)
                        .in_session(&shared.session)
                        .write();
                }
                continue;
            }
            state.handshakes += 1;
        }
        let (held, origins, session) = (Arc::clone(shared), origins.to_vec(), session.to_owned());
        let spawned = std::thread::Builder::new()
            .name("af-mcp web connection".to_owned())
            .spawn(move || {
                let paired = handshake(stream, &held, &origins, port, &session);
                ended(&held);
                if let Some((socket, id, jobs)) = paired {
                    serve(socket, &jobs, &|| gone(&held, id));
                    gone(&held, id);
                }
            });
        if spawned.is_err() {
            ended(shared);
        }
    }
}

/// A handshake ended, a page paired or not: another may begin.
fn ended(shared: &Shared) {
    let mut state = shared.lock();
    state.handshakes -= 1;
    state.refusing = false;
}

/// The page `id` gone: no call is sent to it again, and a call waiting
/// for a page to dial again hears of it.
fn gone(shared: &Shared, id: u64) {
    let mut state = shared.lock();
    if state.page.as_ref().is_some_and(|page| page.id == id) {
        state.page = None;
        Line {
            page: Some(id),
            ..Line::new(log_codes::WEB_PAGE_GONE).in_session(&shared.session)
        }
        .write();
    }
    drop(state);
    shared.changed.notify_all();
}

/// Whether the HTTP request that opens the WebSocket may: to this port on
/// the loopback address by name or number (a page on another site that
/// rebinds a name of its own to 127.0.0.1 sends its own `Host`), from an
/// allowed `Origin`, at `/` (WL3).
pub fn let_in(request: &Request, origins: &[String], port: u16) -> bool {
    let header = |name: &str| {
        request
            .headers()
            .get(name)
            .and_then(|value| value.to_str().ok())
            .map(str::to_ascii_lowercase)
    };
    let host = header("host");
    let host_ok = host.is_some_and(|host| {
        host == format!("127.0.0.1:{port}") || host == format!("localhost:{port}")
    });
    let origin_ok = header("origin").is_some_and(|origin| origins.contains(&origin));
    host_ok && origin_ok && request.uri().path() == "/"
}

/// The handshake and the pairing (WL3, WL5, WL6): the socket, the page's
/// number and its calls once paired, or `None` with the connection closed.
fn handshake(
    stream: TcpStream,
    shared: &Shared,
    origins: &[String],
    port: u16,
    session: &str,
) -> Option<(WebSocket<TcpStream>, u64, mpsc::Receiver<Job>)> {
    stream.set_read_timeout(Some(HANDSHAKE_WAIT)).ok()?;
    stream.set_write_timeout(Some(HANDSHAKE_WAIT)).ok()?;
    // One deadline for the whole handshake and pairing, however slowly the
    // other side writes: past it the connection is shut. `_done` ends the
    // watch when this function returns.
    let watched = stream.try_clone().ok()?;
    let (_done, finished) = mpsc::channel::<()>();
    std::thread::Builder::new()
        .name("af-mcp web handshake deadline".to_owned())
        .spawn(move || {
            if finished.recv_timeout(HANDSHAKE_WAIT) == Err(RecvTimeoutError::Timeout) {
                let _ = watched.shutdown(Shutdown::Both);
            }
        })
        .ok()?;
    let config = WebSocketConfig::default()
        .max_message_size(Some(MESSAGE_MAX))
        .max_frame_size(Some(MESSAGE_MAX));
    // The `Origin` of a request refused, for the log line.
    let forbidden: std::cell::RefCell<Option<Option<String>>> = std::cell::RefCell::new(None);
    // The error is tungstenite's own response type, as its callback must return.
    #[allow(clippy::result_large_err)]
    let check = |request: &Request, response: Response| -> Result<Response, ErrorResponse> {
        if let_in(request, origins, port) {
            Ok(response)
        } else {
            let origin = request
                .headers()
                .get("origin")
                .map(|value| String::from_utf8_lossy(value.as_bytes()).into_owned());
            *forbidden.borrow_mut() = Some(origin);
            let mut refused = ErrorResponse::new(None);
            *refused.status_mut() = tungstenite::http::StatusCode::FORBIDDEN;
            Err(refused)
        }
    };
    let Ok(mut socket) = tungstenite::accept_hdr_with_config(stream, check, Some(config)) else {
        let line = match forbidden.into_inner() {
            Some(origin) => Line {
                origin,
                ..Line::new(log_codes::WEB_FORBIDDEN)
            },
            None => Line::new(log_codes::WEB_NO_GREETING),
        };
        line.in_session(session).write();
        return None;
    };
    let started = Instant::now();
    let Some(hello) = read_message::<Hello>(&mut socket, started + HANDSHAKE_WAIT) else {
        Line::new(log_codes::WEB_NO_GREETING)
            .in_session(session)
            .write();
        return None;
    };
    // What is held now: the code, and whether a page is connected.
    let code = {
        let mut state = shared.lock();
        if state.page.is_some() {
            Err(codes::ANOTHER_PAGE)
        } else {
            match state.given.as_mut() {
                Some(given) => {
                    if given.valid() {
                        Ok(given.code.clone())
                    } else {
                        Err(codes::NOT_PAIRED)
                    }
                }
                None => Err(codes::NOT_PAIRED),
            }
        }
    };
    let code = match code {
        Ok(code) => code,
        Err(refused) => return refuse(socket, refused, session),
    };
    let mcp = nonce().ok()?;
    let challenge = Challenge {
        challenge: Proven {
            proof: proof(&code, MCP_PROOF, &hello.pair.page, &mcp),
            mcp: mcp.clone(),
        },
    };
    send(&mut socket, &challenge).ok()?;
    // A connection that leaves with af-mcp's proof and proves nothing
    // counts as a wrong proof: proofs are not handed out without limit.
    let Some(given) = read_message::<PageProof>(&mut socket, started + HANDSHAKE_WAIT) else {
        wrong_proof(shared, &code);
        refused(codes::CODE_MISMATCH, session);
        return None;
    };
    if !page_proved(&code, &hello.pair.page, &mcp, &given.proof) {
        // Counted before the page hears it, so that a page dialling again
        // at once finds the code dropped after its last try.
        wrong_proof(shared, &code);
        return refuse(socket, codes::CODE_MISMATCH, session);
    }
    let (jobs, calls) = mpsc::channel();
    let id = {
        let mut state = shared.lock();
        if state.page.is_some() {
            drop(state);
            return refuse(socket, codes::ANOTHER_PAGE, session);
        }
        // The code another `pair` replaced since is not this page's.
        match state.given.as_mut() {
            Some(held) if held.code == code && !held.dropped => held.used = true,
            _ => {
                drop(state);
                return refuse(socket, codes::NOT_PAIRED, session);
            }
        }
        state.pages += 1;
        let id = state.pages;
        state.page = Some(Connected { id, jobs });
        id
    };
    shared.changed.notify_all();
    // Logged before the page hears it, so the log never lags the pairing.
    Line {
        page: Some(id),
        ..Line::new(log_codes::WEB_PAIRED).in_session(session)
    }
    .write();
    let welcome = Welcome {
        welcome: Session {
            session: session.to_owned(),
        },
    };
    if send(&mut socket, &welcome).is_err() {
        gone(shared, id);
        return None;
    }
    Some((socket, id, calls))
}

/// A wrong proof of `code`, or none: after [`PROOF_TRIES`] the code is
/// dropped.
fn wrong_proof(shared: &Shared, code: &str) {
    let mut state = shared.lock();
    if let Some(held) = state.given.as_mut().filter(|held| held.code == code) {
        held.wrong += 1;
        if held.wrong >= PROOF_TRIES && !held.dropped {
            held.dropped = true;
            Line::new(log_codes::WEB_CODE_DROPPED)
                .in_session(&shared.session)
                .write();
        }
    }
}

/// Logs that a page was refused at its pairing with `code` (AF-SEC-022).
fn refused(code: &str, session: &str) {
    Line {
        refusal: Some(code.to_owned()),
        ..Line::new(log_codes::WEB_PAGE_REFUSED).in_session(session)
    }
    .write();
}

/// Refuses the page on `socket` with `code`, logged, and closes it.
fn refuse<T>(mut socket: WebSocket<TcpStream>, code: &str, session: &str) -> Option<T> {
    refused(code, session);
    let _ = send(
        &mut socket,
        &Refused {
            refused: Code {
                code: code.to_owned(),
            },
        },
    );
    let _ = socket.close(None);
    let _ = socket.flush();
    None
}

fn send(socket: &mut WebSocket<TcpStream>, value: &impl Serialize) -> io::Result<()> {
    let text = serde_json::to_string(value).map_err(io::Error::other)?;
    socket
        .send(Message::text(text))
        .map_err(|error| io::Error::new(io::ErrorKind::ConnectionAborted, error.to_string()))
}

/// Whether `error` is a read that timed out, which leaves the socket as it
/// was: `WouldBlock` on Unix, `TimedOut` on Windows.
fn waited(error: &tungstenite::Error) -> bool {
    matches!(error, tungstenite::Error::Io(error) if matches!(error.kind(), io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut))
}

/// The next text message before `until`, read as `T`: `None` for anything
/// else, or none in time.
fn read_message<T: serde::de::DeserializeOwned>(
    socket: &mut WebSocket<TcpStream>,
    until: Instant,
) -> Option<T> {
    loop {
        if Instant::now() >= until {
            return None;
        }
        match socket.read() {
            Ok(Message::Text(text)) => return serde_json::from_str(text.as_str()).ok(),
            Ok(Message::Ping(_) | Message::Pong(_)) => {}
            Ok(_) => return None,
            Err(error) if waited(&error) => {}
            Err(_) => return None,
        }
    }
}

/// The page's connection once paired: each call sent and its reply read;
/// between calls, pings, and the page's closing heard. A call that fails
/// ends it, `gone` told first, so the caller that hears of the failure
/// finds no page until one dials again.
fn serve(mut socket: WebSocket<TcpStream>, jobs: &mpsc::Receiver<Job>, gone: &dyn Fn()) {
    if socket.get_ref().set_read_timeout(Some(POLL)).is_err()
        || socket
            .get_ref()
            .set_write_timeout(Some(af_link::CALL_WAIT))
            .is_err()
    {
        return;
    }
    let silent_max = shortened(test_seconds(SILENCE_VARIABLE), SILENT_MAX);
    let mut heard = Instant::now();
    let mut pinged = Instant::now();
    loop {
        match jobs.recv_timeout(POLL) {
            Ok((call, back)) => {
                let reply = exchange(&mut socket, &call, &mut heard);
                let failed = reply.is_err();
                if failed {
                    gone();
                }
                let _ = back.send(reply);
                if failed {
                    break;
                }
            }
            Err(RecvTimeoutError::Timeout) => {
                match socket.read() {
                    Ok(Message::Ping(_) | Message::Pong(_)) => heard = Instant::now(),
                    // The page says nothing unasked: anything else ends it.
                    Ok(_) => break,
                    Err(error) if waited(&error) => {}
                    Err(_) => break,
                }
                if heard.elapsed() > silent_max {
                    break;
                }
                if pinged.elapsed() > PING_EVERY {
                    pinged = Instant::now();
                    if socket.send(Message::Ping(Vec::new().into())).is_err() {
                        break;
                    }
                }
            }
            Err(RecvTimeoutError::Disconnected) => break,
        }
    }
    let _ = socket.close(None);
    let _ = socket.flush();
}

/// One call and its reply, within `af_link::CALL_WAIT`.
fn exchange(
    socket: &mut WebSocket<TcpStream>,
    call: &Call,
    heard: &mut Instant,
) -> io::Result<Reply> {
    send(socket, call)?;
    let until = Instant::now() + af_link::CALL_WAIT;
    loop {
        if Instant::now() >= until {
            return Err(io::Error::new(io::ErrorKind::TimedOut, "no reply in time"));
        }
        match socket.read() {
            Ok(Message::Text(text)) => {
                *heard = Instant::now();
                return serde_json::from_str(text.as_str()).map_err(io::Error::other);
            }
            Ok(Message::Ping(_) | Message::Pong(_)) => *heard = Instant::now(),
            Ok(_) => return Err(io::Error::new(io::ErrorKind::InvalidData, "not a reply")),
            Err(error) if waited(&error) => {}
            Err(error) => {
                return Err(io::Error::new(
                    io::ErrorKind::ConnectionAborted,
                    error.to_string(),
                ));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_web_links_limits_hold_their_values() {
        // #905: as the threat model and af-link's line give them.
        assert_eq!(HANDSHAKE_WAIT, Duration::from_secs(5));
        assert_eq!(HANDSHAKES_AT_ONCE, 4);
        assert_eq!(MESSAGE_MAX, 16 * 1024 * 1024);
        assert_eq!(
            u64::try_from(MESSAGE_MAX).unwrap_or_default(),
            af_link::LINE_MAX
        );
        assert_eq!(PING_EVERY, Duration::from_secs(15));
        assert_eq!(SILENT_MAX, Duration::from_secs(45));
        assert_eq!(CODE_LIFETIME, Duration::from_secs(600));
    }

    #[test]
    fn a_released_af_mcp_lets_in_only_the_deployed_sites() {
        // WL3, decided by the maintainer on 14 December 2026: the
        // development server's pages only in a debug build.
        assert_eq!(
            built_in_origins(false),
            [
                "https://app.assurance-forge.com",
                "https://daily.assurance-forge.com"
            ]
        );
        let development = built_in_origins(true);
        for origin in ORIGINS.iter().chain(DEVELOPMENT_ORIGINS) {
            assert!(development.iter().any(|each| each == origin), "{origin}");
        }
        assert_eq!(
            DEVELOPMENT_ORIGINS,
            ["http://localhost:5183", "http://127.0.0.1:5183"]
        );
        // This build lets in its own, and `--web-origin` adds one.
        let web = Web::new(DEFAULT_PORT, &["http://localhost:4199/".to_owned()], "test");
        let mut expected = built_in_origins(cfg!(debug_assertions));
        expected.push("http://localhost:4199".to_owned());
        assert_eq!(web.origins, expected);
    }

    #[test]
    fn a_wait_a_test_sets_is_shortened_never_lengthened() {
        let longest = Duration::from_secs(45);
        assert_eq!(
            shortened(Some("2".to_owned()), longest),
            Duration::from_secs(2)
        );
        assert_eq!(shortened(Some("4500".to_owned()), longest), longest);
        assert_eq!(shortened(Some("soon".to_owned()), longest), longest);
        assert_eq!(shortened(None, longest), longest);
    }

    #[test]
    fn a_code_is_read_as_the_page_writes_it() {
        assert_eq!(
            read_code("k7qm-4txd-9pwr-h2fb-3nce-6v8g-ja").as_deref(),
            Some("K7QM4TXD9PWRH2FB3NCE6V8GJA")
        );
        assert_eq!(
            read_code("K7QM 4TXD 9PWR H2FB 3NCE 6V8G JA").as_deref(),
            Some("K7QM4TXD9PWRH2FB3NCE6V8GJA")
        );
        assert_eq!(
            read_code("K7QM4TXD9PWRH2FB3NCE6V8GJA").as_deref(),
            Some("K7QM4TXD9PWRH2FB3NCE6V8GJA"),
            "without its dashes"
        );
        // I and L are 1, O is 0, as Crockford's base 32 reads them.
        assert_eq!(
            read_code("IL0O-0000-0000-0000-0000-0000-00").as_deref(),
            Some("11000000000000000000000000")
        );
        assert_eq!(CODE_LENGTH, 26);
        assert_eq!(
            read_code("K7QM-4TXD-9PWR-H2FB"),
            None,
            "16 symbols, the code of before (80 bits)"
        );
        assert_eq!(
            read_code("K7QM-4TXD-9PWR-H2FB-3NCE-6V8G-J"),
            None,
            "too short"
        );
        assert_eq!(
            read_code("K7QM-4TXD-9PWR-H2FB-3NCE-6V8G-JU"),
            None,
            "U is not a symbol"
        );
        assert_eq!(
            read_code("K7QM-4TXD-9PWR-H2FB-3NCE-6V8G-JA1"),
            None,
            "too long"
        );
    }

    #[test]
    fn a_proof_is_hmac_sha256_of_the_label_and_both_nonces() {
        // RFC 4231, test case 2: the key "Jefe".
        let mut mac = keyed(b"Jefe");
        mac.update(b"what do ya want for nothing?");
        assert_eq!(
            hex(&mac.finalize().into_bytes()),
            "5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843"
        );
        const CODE: &str = "K7QM4TXD9PWRH2FB3NCE6V8GJA";
        let made = proof(CODE, PAGE_PROOF, "aa", "bb");
        // The page's Web Crypto makes the same (ui/src/core/webAgents.test.ts).
        assert_eq!(
            made,
            "496fcb152807a24f50b7f9c0e5eaad68e396e2b7cc072493dd3c6b0f1326bc76"
        );
        assert_eq!(
            proof(CODE, MCP_PROOF, "aa", "bb"),
            "cabcc59d63cc4481799d1f644974c51e2ced5efd4918292fdc7c7b7e64ab20d0"
        );
        assert!(page_proved(CODE, "aa", "bb", &made));
        assert!(
            !page_proved("K7QM4TXD9PWRH2FB3NCE6V8GJB", "aa", "bb", &made),
            "another code"
        );
        assert!(!page_proved(CODE, "ab", "bb", &made), "another nonce");
        assert_ne!(
            made,
            proof(CODE, MCP_PROOF, "aa", "bb"),
            "the labels differ"
        );
        assert!(!page_proved(CODE, "aa", "bb", "zz"));
    }
}
