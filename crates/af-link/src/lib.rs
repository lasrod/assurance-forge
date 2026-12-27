//! af-link: the link between af-mcp and the open desktop application
//! (milestone 5, step 2; "Agents over MCP on the desktop" in
//! `ARCHITECTURE.md`, DL1 to DL4, DL13).
//!
//! While Agents (MCP) is on, the application writes an instance record in
//! a folder of the user's own: its endpoint, a 256-bit token and its
//! version ([`Record`], DL1). It listens on that endpoint, a named pipe for
//! the current user alone (Windows) or a socket in a folder only the user
//! can open (Unix), through safe calls, as the workspace forbids unsafe
//! code ([`Server`], DL2). af-mcp finds it at each call ([`find`], DL3):
//! a record counts only when its endpoint answers the greeting with its
//! token and instance id. Every message is one JSON line ([`Call`],
//! [`Reply`]).

pub mod log;
pub mod panics;

use std::collections::BTreeMap;
use std::io::{self, BufRead, BufReader, Read as _, Write as _};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use interprocess::local_socket::prelude::*;
use interprocess::local_socket::{GenericFilePath, ListenerOptions, Stream};
use serde::{Deserialize, Serialize};

/// The folder of instance records, set by the tests and by nothing else:
/// in use, the record is where the platform keeps a user's runtime files.
/// Read only in a build for the tests ([`test_variable`]).
pub const INSTANCES_VARIABLE: &str = "ASSURANCE_FORGE_INSTANCES";

/// A variable kept for the tests, such as [`INSTANCES_VARIABLE`]: its value,
/// when set and not empty, in a build for the tests (a debug build, as
/// `cargo test` makes and as the tests start af-mcp and af-desktop, or one
/// with the `test-variables` feature, for the local scripts that drive a
/// release af-desktop). A shipped build reads no such variable: a test-only
/// switch acts only in the build for the tests (TM3, #920).
/// `the_release_build_reads_no_test_variable` holds that no other read of a
/// variable is added to the shells.
#[cfg(any(debug_assertions, feature = "test-variables"))]
pub fn test_variable(name: &str) -> Option<std::ffi::OsString> {
    std::env::var_os(name).filter(|value| !value.is_empty())
}

/// A shipped build reads no variable kept for the tests (TM3).
#[cfg(not(any(debug_assertions, feature = "test-variables")))]
pub fn test_variable(_name: &str) -> Option<std::ffi::OsString> {
    None
}

/// The longest line either side reads: a request or an answer larger than
/// this is not a request or an answer of this link, and its connection is
/// closed.
pub const LINE_MAX: u64 = 16 * 1024 * 1024;

/// The largest instance record read (SD14): one is a few hundred bytes, so
/// a larger file in the folder is no record of an application's.
const RECORD_MAX: u64 = 64 * 1024;

/// The record in the file at `path`, if it is one: read at most to
/// [`RECORD_MAX`] and one byte, its length first.
fn read_record(path: &Path) -> Option<Record> {
    match af_files::read_capped(path, RECORD_MAX).ok()? {
        af_files::Capped::Bytes(bytes) => serde_json::from_slice(&bytes).ok(),
        af_files::Capped::TooLarge(_) => None,
    }
}

/// How long af-mcp waits for the application to answer its greeting: a
/// record of an application that hangs does not hold up the search.
const GREETING_WAIT: Duration = Duration::from_secs(5);

/// How long the application waits for a connection's greeting before it
/// closes it (SR5): a connection that says nothing does not hold a place.
pub const GREETING_LIMIT: Duration = Duration::from_secs(5);

/// The connections the application keeps at once (SR5); one more is closed
/// unread. Each af-mcp that asked the user something keeps one ([`Stays`]),
/// and one more for a moment at each call, as it looks for the application
/// (DL3).
pub const CONNECTIONS_AT_ONCE: usize = 16;

/// How many of those stay open for their sessions ([`Stays`]); one more is
/// refused it, and closes. The others are left for calls, which would else
/// find no place while so many agents wait for their users.
pub const KEPT_AT_ONCE: usize = CONNECTIONS_AT_ONCE / 2;

/// The longest greeting read: a token in JSON is under 100 bytes.
const GREETING_MAX: usize = 1024;

/// How often a greeting not yet whole is looked for.
const GREETING_POLL: Duration = Duration::from_millis(10);

/// How long af-mcp waits for the application to answer a call, which may
/// wait on the application's lock behind a long layout. Past it, the call
/// is taken as the link closing during it (DL3).
pub const CALL_WAIT: Duration = Duration::from_secs(60);

/// An application listening for af-mcp (DL1): written as `<pid>.json` in
/// [`instances`], readable by the user only.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Record {
    /// Random, new each time the link is turned on: what an answer to the
    /// greeting must name, so a record whose process id another program
    /// now has does not count.
    pub instance: String,
    pub pid: u32,
    /// The pipe's or socket's name.
    pub endpoint: String,
    /// 256 bits, as hex: the first line of a connection carries it.
    pub token: String,
    /// The application's version.
    pub version: String,
}

/// The first line a connection sends: the record's token.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Hello {
    pub token: String,
}

/// The application's answer to a greeting with the right token.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Welcome {
    pub instance: String,
}

/// Said by af-mcp on a connection whose last call the application's user
/// has still to answer (#1761): it stays open for as long as the session
/// `stays` lives, though calls have connections of their own (DL3), so its
/// end is the session's. An application that does not know it refuses the
/// line with [`MALFORMED`], and an af-mcp that does not say it is not taken
/// to have ended.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Stays {
    pub stays: String,
}

/// A tool call and the application's reply: the same messages on the web
/// page's WebSocket (step 3), so they are `af-agent`'s, which builds for
/// WebAssembly.
pub use af_agent::link::{Call, MALFORMED, Reply};

/// The folder of instance records: [`INSTANCES_VARIABLE`] when set, in a
/// build for the tests ([`test_variable`]); otherwise `%LOCALAPPDATA%\AssuranceForge\instances` (Windows),
/// `$XDG_RUNTIME_DIR/assurance-forge` or `~/.local/state/assurance-forge`
/// (Linux), and the user's caches folder (macOS). `None` when the platform
/// says none.
pub fn instances() -> Option<PathBuf> {
    if let Some(dir) = test_variable(INSTANCES_VARIABLE) {
        return Some(PathBuf::from(dir));
    }
    // The platform's folders, read in every build.
    let variable = |name: &str| std::env::var_os(name).filter(|value| !value.is_empty());
    if cfg!(windows) {
        return variable("LOCALAPPDATA")
            .map(|dir| PathBuf::from(dir).join("AssuranceForge").join("instances"));
    }
    if cfg!(target_os = "macos") {
        return variable("HOME").map(|home| {
            PathBuf::from(home)
                .join("Library")
                .join("Caches")
                .join("AssuranceForge")
                .join("instances")
        });
    }
    variable("XDG_RUNTIME_DIR")
        .map(|dir| PathBuf::from(dir).join("assurance-forge"))
        .or_else(|| {
            variable("HOME").map(|home| {
                PathBuf::from(home)
                    .join(".local")
                    .join("state")
                    .join("assurance-forge")
            })
        })
}

/// `count` random bytes from the operating system, as hex.
fn random_hex(count: usize) -> io::Result<String> {
    let mut bytes = vec![0_u8; count];
    getrandom::fill(&mut bytes).map_err(|error| io::Error::other(error.to_string()))?;
    Ok(bytes.iter().map(|byte| format!("{byte:02x}")).collect())
}

/// Whether `given` is `token`, in a time that does not depend on where
/// they differ (DL2): `subtle`'s comparison (SD11). Their lengths are no
/// secret: a token is 64 digits.
pub fn same(given: &str, token: &str) -> bool {
    use subtle::ConstantTimeEq as _;
    let (given, token) = (given.as_bytes(), token.as_bytes());
    given.len() == token.len() && bool::from(given.ct_eq(token))
}

/// Makes `dir` if it is not there, for the user alone: mode 700 on Unix. On
/// Windows it is under the user's own `%LOCALAPPDATA%`, whose permissions
/// it takes: the user, SYSTEM and the administrators, who could read any of
/// the user's files anyway.
fn user_folder(dir: &Path) -> io::Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::{DirBuilderExt as _, PermissionsExt as _};
        std::fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(dir)?;
        std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o700))?;
    }
    #[cfg(not(unix))]
    std::fs::create_dir_all(dir)?;
    Ok(())
}

/// The longest path a Unix socket is bound at: `sun_path` less its NUL,
/// 108 bytes on Linux and 104 on macOS and the BSDs (#1204).
#[cfg(any(unix, test))]
const SOCKET_PATH_MAX: usize = if cfg!(any(target_os = "linux", target_os = "android")) {
    107
} else {
    103
};

/// Why the link's socket has no place (#1204), as the code the interface
/// turns into a sentence ([`NoPlace::code`], [`failure_code`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoPlace {
    /// Its path would be longer than the system allows, both in the folder
    /// of records and in the short folder.
    TooLong,
    /// The short folder is not the user's alone: a link, not a folder,
    /// another user's, or open to others. It is left as it is.
    NotPrivate,
}

impl NoPlace {
    /// The code the application keeps as why the link did not start.
    pub const fn code(self) -> &'static str {
        match self {
            Self::TooLong => "link-socket-too-long",
            Self::NotPrivate => "link-socket-folder",
        }
    }
}

impl std::fmt::Display for NoPlace {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.code())
    }
}

impl std::error::Error for NoPlace {}

impl From<NoPlace> for io::Error {
    fn from(why: NoPlace) -> Self {
        let kind = match why {
            NoPlace::TooLong => io::ErrorKind::InvalidInput,
            NoPlace::NotPrivate => io::ErrorKind::PermissionDenied,
        };
        Self::new(kind, why)
    }
}

/// The code of why the link did not start, from what [`Server::start`]
/// failed with: a [`NoPlace`]'s, or `link-failed` for any other refusal.
pub fn failure_code(error: &io::Error) -> &'static str {
    error
        .get_ref()
        .and_then(|inner| inner.downcast_ref::<NoPlace>())
        .map_or("link-failed", |why| why.code())
}

/// The file name of `instance`'s socket: its first 12 digits, as a
/// socket's path is short and a user's folder holds few.
#[cfg(any(unix, test))]
fn socket_name(instance: &str) -> String {
    let short = instance.get(..12).unwrap_or(instance);
    format!("{short}.sock")
}

/// Where `instance`'s socket goes (#1204): in `dir`, the folder of records,
/// when its path fits in [`SOCKET_PATH_MAX`] bytes; otherwise in `short`,
/// the user's short folder, when given and it fits there; `None` when it
/// fits in neither.
#[cfg(any(unix, test))]
fn socket_path(dir: &Path, short: Option<&Path>, instance: &str) -> Option<PathBuf> {
    let name = socket_name(instance);
    std::iter::once(dir)
        .chain(short)
        .map(|folder| folder.join(&name))
        .find(|path| path.as_os_str().len() <= SOCKET_PATH_MAX)
}

/// The user's short folder, for a socket whose path would be too long in
/// the folder of records, as under a long home folder (#1204):
/// `/tmp/assurance-forge-<uid>`, `uid` the process's effective user id,
/// which owns what it makes.
#[cfg(unix)]
fn short_folder() -> (PathBuf, u32) {
    let uid = rustix::process::geteuid().as_raw();
    (PathBuf::from(format!("/tmp/assurance-forge-{uid}")), uid)
}

/// Makes `dir` for the user `uid` alone if it is not there, mode 700, and
/// checks that it is ([`is_private`], #1204). One that is not is refused
/// ([`NoPlace::NotPrivate`]) and left as it is, never loosened or taken
/// over: another user may have made it first.
#[cfg(unix)]
fn private_folder(dir: &Path, uid: u32) -> io::Result<()> {
    use std::os::unix::fs::{DirBuilderExt as _, PermissionsExt as _};
    match std::fs::DirBuilder::new().mode(0o700).create(dir) {
        // Made here, so the user's: the mode set whole, past the umask.
        Ok(()) => std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o700))?,
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
        Err(error) => return Err(error),
    }
    if is_private(dir, uid)? {
        Ok(())
    } else {
        Err(NoPlace::NotPrivate.into())
    }
}

/// Whether `dir` is the user `uid`'s alone (#1204): a folder, not a link
/// to one, owned by `uid`, with no permission for its group or others, in
/// a folder others cannot write to or whose sticky bit keeps them from
/// moving or removing what is not theirs, as `/tmp`'s does. Read only:
/// what af-mcp checks before it greets a socket in the short folder.
#[cfg(unix)]
fn is_private(dir: &Path, uid: u32) -> io::Result<bool> {
    use std::os::unix::fs::MetadataExt as _;
    let metadata = std::fs::symlink_metadata(dir)?;
    let own =
        metadata.file_type().is_dir() && metadata.uid() == uid && metadata.mode() & 0o077 == 0;
    // The folder it is in, followed if a link, as macOS's `/tmp` is one.
    let parent = std::fs::metadata(dir.parent().unwrap_or(Path::new("/")))?;
    let kept = parent.mode() & 0o022 == 0 || parent.mode() & 0o1000 != 0;
    Ok(own && kept)
}

/// The endpoint of `instance`: a named pipe (Windows).
#[cfg(windows)]
fn endpoint(_dir: &Path, instance: &str) -> io::Result<String> {
    Ok(format!(r"\\.\pipe\assurance-forge-{instance}"))
}

/// The endpoint of `instance` (Unix): a socket in `dir`, the folder of
/// records, or, when its path would be too long there, in the user's short
/// folder, checked as the user's alone ([`private_folder`], #1204). The
/// record names it wherever it is, so af-mcp finds it.
#[cfg(unix)]
fn endpoint(dir: &Path, instance: &str) -> io::Result<String> {
    let path = match socket_path(dir, None, instance) {
        Some(path) => path,
        None => {
            let (short, uid) = short_folder();
            let path = socket_path(dir, Some(&short), instance).ok_or(NoPlace::TooLong)?;
            private_folder(&short, uid)?;
            path
        }
    };
    Ok(path.to_string_lossy().into_owned())
}

/// Whether `socket`, named by a record in `dir` that nothing answers, is a
/// socket a server of this user's left: in `dir` or in the user's short
/// folder (#1204), and nowhere else a record might name.
#[cfg(unix)]
fn left_socket(socket: &Path, dir: &Path) -> bool {
    socket.parent() == Some(dir) || socket.parent() == Some(short_folder().0.as_path())
}

/// Whether the socket a record in `dir` names may be greeted: one in
/// `short`, the short folder of the user `uid`, only while that folder is
/// the user's alone (#1204). The records' own folder is the user's, made
/// so by the application.
#[cfg(unix)]
fn private_endpoint(socket: &Path, dir: &Path, (short, uid): (PathBuf, u32)) -> bool {
    socket.parent() == Some(dir)
        || socket.parent() != Some(short.as_path())
        || is_private(&short, uid).unwrap_or(false)
}

/// The listener on `endpoint`, for the current user alone (DL2). Windows:
/// a pipe that must be the first of its name, rejects remote clients, and
/// whose access list lets in its owner and SYSTEM only. Unix: a socket of
/// mode 600 in a folder of mode 700. On Linux the mode is set before the
/// socket is bound (`ListenerOptions::mode`, by `fchmod`); macOS and the
/// other Unixes refuse `fchmod` on a socket, so there it is set on the
/// socket's path once it is bound, the folder of mode 700 keeping others
/// out until then.
fn listen(endpoint: &str) -> io::Result<interprocess::local_socket::Listener> {
    let name = endpoint.to_fs_name::<GenericFilePath>()?;
    let options = ListenerOptions::new().name(name);
    #[cfg(windows)]
    let options = {
        use interprocess::os::windows::local_socket::ListenerOptionsExt as _;
        use interprocess::os::windows::security_descriptor::SecurityDescriptor;
        // P: no access inherited; OW: the pipe's owner, the user who made
        // it; SY: SYSTEM. Everyone else, other users and the network
        // included, is let in by no entry.
        let text = widestring::U16CString::from_str(USER_ONLY)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidInput, error.to_string()))?;
        options.security_descriptor(SecurityDescriptor::deserialize(&text)?)
    };
    #[cfg(target_os = "linux")]
    let options = {
        use interprocess::os::unix::local_socket::ListenerOptionsExt as _;
        options.mode(0o600)
    };
    let listener = options.create_sync()?;
    #[cfg(all(unix, not(target_os = "linux")))]
    {
        use std::os::unix::fs::PermissionsExt as _;
        std::fs::set_permissions(endpoint, std::fs::Permissions::from_mode(0o600))?;
    }
    Ok(listener)
}

/// The access list of the pipe on Windows (DL2), in Microsoft's security
/// descriptor string format.
pub const USER_ONLY: &str = "D:P(A;;GA;;;OW)(A;;GA;;;SY)";

/// Reads one line, of at most [`LINE_MAX`] bytes, as either side reads
/// the other's: `None` at the end; `InvalidData` for a line that is longer
/// or not UTF-8, or that the end cuts short. Public for the fuzz target of
/// the link's lines (SR9).
///
/// # Errors
///
/// What reading `reader` failed with, or `InvalidData`.
pub fn read_line(reader: &mut impl BufRead) -> io::Result<Option<String>> {
    let mut line = String::new();
    let read = reader.by_ref().take(LINE_MAX).read_line(&mut line)?;
    if read == 0 {
        return Ok(None);
    }
    if !line.ends_with('\n') {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "line too long"));
    }
    Ok(Some(line))
}

fn write_line(stream: &mut Stream, value: &impl Serialize) -> io::Result<()> {
    let mut line = serde_json::to_string(value).map_err(io::Error::other)?;
    line.push('\n');
    stream.write_all(line.as_bytes())?;
    stream.flush()
}

/// What answers a [`Call`]: the application's core, behind its lock, told
/// the instance answering (MF13).
pub type Handler = Arc<dyn Fn(&str, Call) -> Reply + Send + Sync>;

/// What became of a connection to the application's side, as its security
/// event log keeps it (SD13). Another user's process never reaches the
/// application: the pipe's access list or the socket's folder refuses it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    /// Greeted with the token: let in.
    Accepted,
    /// Greeted with another token, or with what is not a greeting.
    WrongToken,
    /// [`Limits::at_once`] connections were open already.
    TooMany,
    /// No greeting within [`Limits::greeting`].
    NoGreeting,
}

/// What hears each [`Event`].
pub type Events = Arc<dyn Fn(Event) + Send + Sync>;

/// What is told that the af-mcp session named ended (#1761): the last
/// connection it kept open ([`Stays`]) closed. The instance is first, as in a
/// [`Handler`]: the link can be turned off, and another on, before the
/// application looks.
pub type Ended = Arc<dyn Fn(&str, &str) + Send + Sync>;

/// How many connections each session keeps open ([`Stays`]): two for a
/// moment, as af-mcp keeps the newer before it closes the older.
type Staying = Mutex<BTreeMap<String, usize>>;

/// A connection that stays open for its session, told ended with the last.
struct Kept<'a> {
    session: String,
    with: &'a Answering<'a>,
}

impl<'a> Kept<'a> {
    /// None where [`KEPT_AT_ONCE`] are kept.
    fn new(session: String, with: &'a Answering<'a>) -> Option<Self> {
        let mut staying = lock(with.staying);
        if staying.values().sum::<usize>() >= KEPT_AT_ONCE {
            return None;
        }
        *staying.entry(session.clone()).or_default() += 1;
        drop(staying);
        Some(Self { session, with })
    }
}

impl Drop for Kept<'_> {
    fn drop(&mut self) {
        let last = {
            let mut staying = lock(self.with.staying);
            let left = staying
                .get(&self.session)
                .map_or(0, |count| count.saturating_sub(1));
            if left == 0 {
                staying.remove(&self.session);
            } else {
                staying.insert(self.session.clone(), left);
            }
            left == 0
        };
        // The link turned off asks nothing any more, and a link turned on
        // since hears of the session's connections to it alone.
        if last && !self.with.stop.load(Ordering::SeqCst) {
            (self.with.ended)(self.with.instance, &self.session);
        }
    }
}

fn lock(staying: &Staying) -> std::sync::MutexGuard<'_, BTreeMap<String, usize>> {
    staying.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The application's limits on connections (SR5).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits {
    /// How long a connection has to greet: [`GREETING_LIMIT`].
    pub greeting: Duration,
    /// How many connections are kept at once: [`CONNECTIONS_AT_ONCE`].
    pub at_once: usize,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            greeting: GREETING_LIMIT,
            at_once: CONNECTIONS_AT_ONCE,
        }
    }
}

/// A connection counted among those open, uncounted when it ends.
struct Counted(Arc<AtomicUsize>);

impl Drop for Counted {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::SeqCst);
    }
}

/// The application's side of the link (DL1, DL2): the record written, the
/// endpoint listened on, each connection answered on a thread of its own.
/// Dropped or stopped, it removes its record and stops listening.
pub struct Server {
    record: Record,
    path: PathBuf,
    stop: Arc<AtomicBool>,
    thread: Option<std::thread::JoinHandle<()>>,
}

impl Server {
    /// Listens for af-mcp, with `handler` answering each call, and writes
    /// the record in `dir`, of version `version`, with the default
    /// [`Limits`] and no one told of connections.
    ///
    /// # Errors
    ///
    /// What the system refused: the folder, the listener, the record.
    pub fn start(dir: &Path, version: &str, handler: Handler) -> io::Result<Self> {
        Self::start_with(dir, version, handler, Limits::default(), None, None)
    }

    /// [`Server::start`] with `limits`, `events` told what became of each
    /// connection (SD13), and `ended` of each session that ended (#1761).
    ///
    /// # Errors
    ///
    /// As [`Server::start`].
    pub fn start_with(
        dir: &Path,
        version: &str,
        handler: Handler,
        limits: Limits,
        events: Option<Events>,
        ended: Option<Ended>,
    ) -> io::Result<Self> {
        user_folder(dir)?;
        let instance = random_hex(16)?;
        let record = Record {
            endpoint: endpoint(dir, &instance)?,
            instance,
            pid: std::process::id(),
            token: random_hex(32)?,
            version: version.to_owned(),
        };
        let listener = listen(&record.endpoint)?;
        let stop = Arc::new(AtomicBool::new(false));
        let tell: Events = events.unwrap_or_else(|| Arc::new(|_| {}));
        let ended: Ended = ended.unwrap_or_else(|| Arc::new(|_, _| {}));
        let thread = {
            let stop = Arc::clone(&stop);
            let token = record.token.clone();
            let instance = record.instance.clone();
            let open = Arc::new(AtomicUsize::new(0));
            let staying = Arc::new(Staying::default());
            std::thread::Builder::new()
                .name("af-link".to_owned())
                .spawn(move || {
                    for stream in listener.incoming() {
                        if stop.load(Ordering::SeqCst) {
                            break;
                        }
                        let Ok(stream) = stream else { continue };
                        // One more than the limit is closed unread (SR5).
                        if open.load(Ordering::SeqCst) >= limits.at_once {
                            drop(stream);
                            tell(Event::TooMany);
                            continue;
                        }
                        open.fetch_add(1, Ordering::SeqCst);
                        let counted = Counted(Arc::clone(&open));
                        let (token, instance, handler, stop, tell) = (
                            token.clone(),
                            instance.clone(),
                            Arc::clone(&handler),
                            Arc::clone(&stop),
                            Arc::clone(&tell),
                        );
                        let (ended, staying) = (Arc::clone(&ended), Arc::clone(&staying));
                        // One thread per connection: one client, its calls
                        // in order. The handler takes the core's lock.
                        let _ = std::thread::Builder::new()
                            .name("af-link connection".to_owned())
                            .spawn(move || {
                                let _counted = counted;
                                let _ = answer(
                                    stream,
                                    &Answering {
                                        token: &token,
                                        instance: &instance,
                                        handler: &handler,
                                        stop: &stop,
                                        greeting: limits.greeting,
                                        tell: &tell,
                                        ended: &ended,
                                        staying: &staying,
                                    },
                                );
                            });
                    }
                })?
        };
        let path = dir.join(format!("{}.json", record.pid));
        let written = serde_json::to_vec_pretty(&record)
            .map_err(io::Error::other)
            .and_then(|bytes| write_record(&path, &bytes));
        let server = Self {
            record,
            path,
            stop,
            thread: Some(thread),
        };
        written?;
        Ok(server)
    }

    /// The record written.
    pub fn record(&self) -> &Record {
        &self.record
    }

    /// Stops listening and removes the record (DL1).
    pub fn stop(mut self) {
        self.end();
    }

    fn end(&mut self) {
        // The record is this server's only while it names this instance:
        // another server of this process may have written its own since.
        let ours =
            read_record(&self.path).is_some_and(|record| record.instance == self.record.instance);
        if ours {
            let _ = std::fs::remove_file(&self.path);
        }
        if let Some(thread) = self.thread.take() {
            // Connections open stop answering at their next call.
            self.stop.store(true, Ordering::SeqCst);
            // The listener waits for a connection: one wakes it to stop. If
            // none can be made, it is left waiting rather than waited for.
            let waking = wake(&self.record.endpoint);
            if waking.is_some() {
                let _ = thread.join();
            }
            drop(waking);
        }
        if !cfg!(windows) {
            let _ = std::fs::remove_file(&self.record.endpoint);
        }
    }
}

/// The connection that wakes the listener on `endpoint`, kept open until it
/// has stopped. On Windows a named pipe's client that has gone before the
/// listener looks is passed over, and the listener waits for the next: a
/// server stopped as soon as it started would wait for ever.
fn wake(endpoint: &str) -> Option<Stream> {
    endpoint
        .to_fs_name::<GenericFilePath>()
        .and_then(Stream::connect)
        .ok()
}

impl Drop for Server {
    fn drop(&mut self) {
        self.end();
    }
}

/// Writes the record whole, readable by the user only: on Unix mode 600,
/// on Windows an access list of its owner and SYSTEM alone, as the pipe's
/// ([`USER_ONLY`]), set on the file before the token is written into it.
fn write_record(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let temporary = path.with_extension("json.tmp");
    #[cfg(windows)]
    {
        std::fs::write(&temporary, b"")?;
        user_only_file(&temporary).inspect_err(|_| {
            let _ = std::fs::remove_file(&temporary);
        })?;
    }
    std::fs::write(&temporary, bytes)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        std::fs::set_permissions(&temporary, std::fs::Permissions::from_mode(0o600))?;
    }
    std::fs::rename(&temporary, path).inspect_err(|_| {
        let _ = std::fs::remove_file(&temporary);
    })
}

/// Sets the access list of the file at `path` to its owner and SYSTEM
/// alone, nothing inherited (SR5, LK10): `icacls`, from the system's own
/// folder, as the workspace forbids the unsafe calls that would set it
/// directly. First `/reset`: the entries a new file is given explicitly
/// (from the creator's default access list, where its folder hands down
/// none: the user and the administrators, as on CI's runner) give way to
/// what the folder hands down; then that is removed and the two granted.
/// `*S-1-3-4` is OWNER RIGHTS and `*S-1-5-18` SYSTEM, the `OW` and `SY` of
/// the pipe's [`USER_ONLY`].
#[cfg(windows)]
fn user_only_file(path: &Path) -> io::Result<()> {
    let icacls = |arguments: &[&str]| -> io::Result<bool> {
        use std::os::windows::process::CommandExt as _;
        let system = std::env::var_os("SystemRoot")
            .map_or_else(|| PathBuf::from(r"C:\Windows"), PathBuf::from);
        Ok(
            std::process::Command::new(system.join("System32").join("icacls.exe"))
                .arg(path)
                .args(arguments)
                .stdin(std::process::Stdio::null())
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null())
                // A console program started by a window's application is
                // given a console window of its own unless told not to
                // (CREATE_NO_WINDOW).
                .creation_flags(0x0800_0000)
                .status()?
                .success(),
        )
    };
    if icacls(&["/reset"])?
        && icacls(&[
            "/inheritance:r",
            "/grant:r",
            "*S-1-3-4:(F)",
            "*S-1-5-18:(F)",
        ])?
    {
        Ok(())
    } else {
        Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "the record's access list was not set",
        ))
    }
}

/// What a connection is answered with.
struct Answering<'a> {
    token: &'a str,
    instance: &'a str,
    handler: &'a Handler,
    stop: &'a AtomicBool,
    greeting: Duration,
    tell: &'a Events,
    ended: &'a Ended,
    staying: &'a Staying,
}

/// The greeting's line, read a byte at a time within `wait`, so that
/// nothing after it is read and a connection that says nothing is closed in
/// time: on Windows a pipe takes no timeout, so the stream is read without
/// blocking until the line is whole. `Ok(None)` when it closed first;
/// `TimedOut` past `wait`; `InvalidData` for a line longer than a greeting.
fn greeting(stream: &mut Stream, wait: Duration) -> io::Result<Option<Vec<u8>>> {
    stream.set_nonblocking(true)?;
    let started = Instant::now();
    let mut line = Vec::new();
    let mut byte = [0_u8; 1];
    loop {
        match stream.read(&mut byte) {
            // On Windows a pipe read without blocking says "nothing yet"
            // as it says "closed": a write of nothing tells them apart,
            // as it fails only on a pipe its client has closed.
            #[cfg(windows)]
            Ok(0) if stream.write(&[]).is_ok() => {
                if started.elapsed() >= wait {
                    return Err(io::Error::new(io::ErrorKind::TimedOut, "no greeting"));
                }
                std::thread::sleep(GREETING_POLL);
            }
            Ok(0) => return Ok(None),
            Ok(_) => {
                line.push(byte[0]);
                if byte[0] == b'\n' {
                    break;
                }
                if line.len() >= GREETING_MAX {
                    return Err(io::Error::new(io::ErrorKind::InvalidData, "not a greeting"));
                }
            }
            Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
                if started.elapsed() >= wait {
                    return Err(io::Error::new(io::ErrorKind::TimedOut, "no greeting"));
                }
                std::thread::sleep(GREETING_POLL);
            }
            Err(error) => return Err(error),
        }
    }
    stream.set_nonblocking(false)?;
    Ok(Some(line))
}

/// One connection: the greeting with the token, within the limit, then
/// each call answered in turn. A wrong token, or none in time, closes it
/// unanswered; each is told (SD13).
fn answer(mut stream: Stream, with: &Answering<'_>) -> io::Result<()> {
    let line = match greeting(&mut stream, with.greeting) {
        Ok(Some(line)) => line,
        // Closed before it greeted: nothing was refused.
        Ok(None) => return Ok(()),
        Err(error) if error.kind() == io::ErrorKind::TimedOut => {
            (with.tell)(Event::NoGreeting);
            return Ok(());
        }
        Err(error) if error.kind() == io::ErrorKind::InvalidData => {
            (with.tell)(Event::WrongToken);
            return Ok(());
        }
        Err(error) => return Err(error),
    };
    let greeted =
        serde_json::from_slice::<Hello>(&line).is_ok_and(|hello| same(&hello.token, with.token));
    if !greeted {
        (with.tell)(Event::WrongToken);
        return Ok(());
    }
    (with.tell)(Event::Accepted);
    let (instance, handler, stop) = (with.instance, with.handler, with.stop);
    let mut reader = BufReader::new(stream);
    write_line(
        reader.get_mut(),
        &Welcome {
            instance: instance.to_owned(),
        },
    )?;
    // The session of the last call, where that asked the user something, and
    // whether the connection stays open for it: dropped, however this
    // returns, it is counted no more.
    let mut asking: Option<String> = None;
    let mut kept: Option<Kept<'_>> = None;
    while let Some(line) = read_line(&mut reader)? {
        // The link turned off: a connection still open is answered no more.
        if stop.load(Ordering::SeqCst) {
            return Ok(());
        }
        let malformed = || Reply::Refused {
            code: MALFORMED.to_owned(),
            arguments: Vec::new(),
        };
        // One kept is its session's alone.
        let its = |session: Option<&String>| {
            kept.as_ref()
                .is_none_or(|kept| session == Some(&kept.session))
        };
        let reply = if let Ok(call) = serde_json::from_str::<Call>(&line) {
            if its(call.session.as_ref()) {
                let session = call.session.clone();
                let reply = handler(instance, call);
                let asks =
                    matches!(&reply, Reply::Refused { code, .. } if af_agent::codes::asks(code));
                asking = session.filter(|_| asks);
                reply
            } else {
                malformed()
            }
        } else if let Some(stays) = serde_json::from_str::<Stays>(&line)
            .ok()
            .filter(|said| asking.as_ref() == Some(&said.stays))
        {
            if kept.is_none() {
                kept = Kept::new(stays.stays, with);
            }
            if kept.is_some() {
                Reply::Answer {
                    answer: serde_json::Value::Null,
                }
            } else {
                // No place: as an application that does not know it answers.
                malformed()
            }
        } else {
            malformed()
        };
        // Turned off while the call waited for the application: what it is
        // answered then is no answer, and the connection closes (#1737).
        if stop.load(Ordering::SeqCst) {
            return Ok(());
        }
        let written = write_line(reader.get_mut(), &reply);
        if let (Err(_), Some(session)) = (&written, &asking)
            && !lock(with.staying).contains_key(session)
        {
            // Its af-mcp went while the call waited, so nobody knows of the
            // question. A connection that only closes says nothing: an
            // af-mcp of an earlier version closes each, and lives on.
            (with.ended)(instance, session);
        }
        written?;
    }
    Ok(())
}

/// af-mcp's side of the link: a connection greeted and welcomed by the
/// instance its record names.
pub struct Link {
    /// The connection; `None` once a call outwaited [`CALL_WAIT`], when
    /// it is left to the thread still reading it.
    reader: Option<BufReader<Stream>>,
    record: Record,
}

/// What `work` gives, if it gives it within `wait`; it runs on a thread of
/// its own, as a Windows pipe takes no timeout. Past `wait` it is left to
/// end when what it waits on does: `TimedOut`.
fn within<T: Send + 'static>(
    wait: std::time::Duration,
    work: impl FnOnce() -> T + Send + 'static,
) -> io::Result<T> {
    let (sender, receiver) = std::sync::mpsc::channel();
    std::thread::Builder::new()
        .name("af-link wait".to_owned())
        .spawn(move || {
            let _ = sender.send(work());
        })?;
    receiver
        .recv_timeout(wait)
        .map_err(|_| io::Error::new(io::ErrorKind::TimedOut, "no answer in time"))
}

/// Connects to `record`'s endpoint, greets it with its token and reads
/// the welcome.
fn greet(record: &Record) -> io::Result<BufReader<Stream>> {
    let name = record.endpoint.as_str().to_fs_name::<GenericFilePath>()?;
    let mut stream = Stream::connect(name)?;
    write_line(
        &mut stream,
        &Hello {
            token: record.token.clone(),
        },
    )?;
    let mut reader = BufReader::new(stream);
    let line = read_line(&mut reader)?
        .ok_or_else(|| io::Error::new(io::ErrorKind::UnexpectedEof, "no welcome"))?;
    let welcome: Welcome = serde_json::from_str(&line).map_err(io::Error::other)?;
    if welcome.instance != record.instance {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "another instance",
        ));
    }
    Ok(reader)
}

/// One line, a call or [`Stays`], and its reply on `reader`.
fn exchange(reader: &mut BufReader<Stream>, said: &impl Serialize) -> io::Result<Reply> {
    write_line(reader.get_mut(), said)?;
    let line = read_line(reader)?
        .ok_or_else(|| io::Error::new(io::ErrorKind::UnexpectedEof, "link closed"))?;
    serde_json::from_str(&line).map_err(io::Error::other)
}

impl Link {
    /// Connects to `record`'s endpoint and greets it with its token, waiting
    /// [`GREETING_WAIT`] at most: a record of an application that hangs
    /// does not hold up the search.
    ///
    /// # Errors
    ///
    /// What the system refused; `InvalidData` when what answered is not the
    /// instance the record names; `TimedOut`.
    pub fn open(record: &Record) -> io::Result<Self> {
        let given = record.clone();
        let reader = within(GREETING_WAIT, move || greet(&given))??;
        Ok(Self {
            reader: Some(reader),
            record: record.clone(),
        })
    }

    /// The record of the application at the other end.
    pub fn record(&self) -> &Record {
        &self.record
    }

    /// Sends `call` and waits for its reply, [`CALL_WAIT`] at most: the
    /// reply may wait on the application's lock.
    ///
    /// # Errors
    ///
    /// The link closed, or what came back is not a reply, or none came in
    /// time: the call may or may not have been answered, and this link is
    /// not used again.
    pub fn call(&mut self, call: &Call) -> io::Result<Reply> {
        self.call_within(call, CALL_WAIT)
    }

    /// [`Link::call`], waiting `wait` at most.
    ///
    /// # Errors
    ///
    /// As [`Link::call`].
    pub fn call_within(&mut self, call: &Call, wait: std::time::Duration) -> io::Result<Reply> {
        self.say(call.clone(), wait)
    }

    /// Says that this connection stays open for as long as `session`, which
    /// made its last call, does ([`Stays`]): whether the application will
    /// take its end for the session's. One of an earlier version does not.
    ///
    /// # Errors
    ///
    /// As [`Link::call`].
    pub fn stay(&mut self, session: &str) -> io::Result<bool> {
        let stays = Stays {
            stays: session.to_owned(),
        };
        self.say(stays, GREETING_WAIT)
            .map(|reply| matches!(reply, Reply::Answer { .. }))
    }

    /// Sends `said` and waits for its reply, `wait` at most.
    fn say(
        &mut self,
        said: impl Serialize + Send + 'static,
        wait: std::time::Duration,
    ) -> io::Result<Reply> {
        let mut reader = self
            .reader
            .take()
            .ok_or_else(|| io::Error::new(io::ErrorKind::NotConnected, "link closed"))?;
        let (reader, reply) = within(wait, move || {
            let reply = exchange(&mut reader, &said);
            (reader, reply)
        })?;
        if reply.is_ok() {
            self.reader = Some(reader);
        }
        reply
    }
}

/// What [`find`] found in the folder of records (DL3, DL4).
pub enum Found {
    /// No application is listening: af-mcp works on a file.
    None,
    One(Link),
    /// Several are: none is chosen (AF-MCP-007). How many.
    Several(usize),
}

/// The applications listening, found from the records in `dir` (DL1, DL3):
/// each record whose endpoint answers with its instance counts; one whose
/// endpoint is gone is removed, as a crash or an ended session left it.
pub fn find(dir: &Path) -> Found {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Found::None;
    };
    let mut live = Vec::new();
    for entry in entries.filter_map(Result::ok) {
        let path = entry.path();
        if path.extension().and_then(|extension| extension.to_str()) != Some("json") {
            continue;
        }
        let Some(record) = read_record(&path) else {
            continue;
        };
        // A socket in the short folder is greeted, with the token, only
        // while that folder is the user's alone (#1204); one that is not
        // is left as it is.
        #[cfg(unix)]
        if !private_endpoint(Path::new(&record.endpoint), dir, short_folder()) {
            continue;
        }
        match Link::open(&record) {
            Ok(link) => live.push(link),
            Err(error)
                if matches!(
                    error.kind(),
                    io::ErrorKind::NotFound | io::ErrorKind::ConnectionRefused
                ) =>
            {
                // Nothing listens there any more: its record goes, and on
                // Unix the socket it left in this folder.
                let _ = std::fs::remove_file(&path);
                #[cfg(unix)]
                if left_socket(Path::new(&record.endpoint), dir) {
                    let _ = std::fs::remove_file(&record.endpoint);
                }
            }
            Err(_) => {}
        }
    }
    match live.len() {
        0 => Found::None,
        1 => live.pop().map_or(Found::None, Found::One),
        count => Found::Several(count),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(windows)]
    #[test]
    fn a_file_given_entries_of_its_own_is_left_its_owner_and_system_alone() {
        // LK10: a new file may be given explicit entries (on CI's runner the
        // user and the administrators, from the creator's default access
        // list); none survives. Here Everyone and the administrators.
        let dir = std::env::temp_dir().join(format!("af-link-acl-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        assert!(std::fs::create_dir_all(&dir).is_ok());
        let file = dir.join("record.json.tmp");
        assert!(std::fs::write(&file, b"").is_ok());
        let system = std::env::var_os("SystemRoot")
            .map_or_else(|| PathBuf::from(r"C:\Windows"), PathBuf::from);
        let granted = std::process::Command::new(system.join("System32").join("icacls.exe"))
            .arg(&file)
            .args(["/grant", "*S-1-1-0:(R)", "*S-1-5-32-544:(F)"])
            .stdout(std::process::Stdio::null())
            .status()
            .is_ok_and(|status| status.success());
        assert!(granted);
        assert!(user_only_file(&file).is_ok());
        let output = std::process::Command::new("powershell.exe")
            .args([
                "-NoProfile",
                "-NonInteractive",
                "-Command",
                &format!(
                    "(Get-Acl -LiteralPath '{}').GetSecurityDescriptorSddlForm('Access')",
                    file.display()
                ),
            ])
            .env_remove("PSModulePath")
            .output()
            .unwrap_or_else(|error| panic!("powershell: {error}"));
        let sddl = String::from_utf8_lossy(&output.stdout).trim().to_owned();
        let entries = sddl.find('(').map_or("", |at| &sddl[at..]);
        assert!(sddl.starts_with("D:P"), "{sddl}");
        assert_eq!(entries, "(A;;FA;;;OW)(A;;FA;;;SY)", "{sddl}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A folder of records as `instances` makes it on macOS under a home
    /// folder of `length` bytes, the longest of the platforms' (#1204).
    fn under_home(length: usize) -> PathBuf {
        let home = format!("/Users/{}", "a".repeat(length - "/Users/".len()));
        PathBuf::from(home).join("Library/Caches/AssuranceForge/instances")
    }

    #[test]
    fn a_socket_under_a_long_home_folder_goes_to_the_short_folder_and_fits() {
        // #1204: `$HOME` + 58 bytes on macOS, so a home of more than 45
        // could not bind there (more than 49 on Linux). The longest that
        // fits still has its socket where the records are.
        let instance = "0123456789abcdef0123456789abcdef";
        let short = Path::new("/tmp/assurance-forge-501");
        let longest = SOCKET_PATH_MAX - 58;
        let fitting = under_home(longest);
        assert_eq!(
            socket_path(&fitting, Some(short), instance),
            Some(fitting.join("0123456789ab.sock"))
        );
        for length in [longest + 1, 80, 200] {
            let path = socket_path(&under_home(length), Some(short), instance);
            let path = path.unwrap_or_else(|| panic!("no place under a home of {length}"));
            assert_eq!(path, short.join("0123456789ab.sock"));
            assert!(
                path.as_os_str().len() <= SOCKET_PATH_MAX,
                "{}",
                path.display()
            );
            assert!(path.as_os_str().len() <= 103, "macOS's sun_path");
        }
        // Too long in the short folder too: no place, refused with a code
        // of its own rather than `link-failed`.
        let long = under_home(120);
        assert_eq!(socket_path(&long, Some(&long), instance), None);
        assert_eq!(socket_path(&long, None, instance), None);
        assert_eq!(
            failure_code(&NoPlace::TooLong.into()),
            "link-socket-too-long"
        );
        assert_eq!(
            failure_code(&NoPlace::NotPrivate.into()),
            "link-socket-folder"
        );
        assert_eq!(failure_code(&io::Error::other("bind")), "link-failed");
    }

    #[cfg(unix)]
    mod short_folder {
        use super::super::*;
        use std::os::unix::fs::{MetadataExt as _, PermissionsExt as _};

        /// A fresh scratch folder for one test, and the process's user id.
        fn scratch(test: &str) -> (PathBuf, u32) {
            let dir = std::env::temp_dir().join(format!("af-short-{test}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            assert!(std::fs::create_dir_all(&dir).is_ok());
            (dir, rustix::process::geteuid().as_raw())
        }

        fn mode(path: &Path) -> u32 {
            std::fs::symlink_metadata(path).map_or(0, |metadata| metadata.mode() & 0o777)
        }

        fn refused(result: io::Result<()>) -> bool {
            result.is_err_and(|error| failure_code(&error) == "link-socket-folder")
        }

        #[test]
        fn the_short_folder_is_made_for_the_user_alone() {
            let (root, uid) = scratch("made");
            let dir = root.join("af-uid");
            assert!(private_folder(&dir, uid).is_ok());
            assert_eq!(mode(&dir), 0o700);
            // There already, as the user's: taken again.
            assert!(private_folder(&dir, uid).is_ok());
            let _ = std::fs::remove_dir_all(&root);
        }

        #[test]
        fn a_short_folder_open_to_others_is_refused_and_left_as_it_is() {
            let (root, uid) = scratch("open");
            let dir = root.join("af-uid");
            assert!(std::fs::create_dir(&dir).is_ok());
            for open in [0o755, 0o750, 0o701] {
                assert!(
                    std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(open)).is_ok()
                );
                assert!(refused(private_folder(&dir, uid)), "{open:o}");
                assert_eq!(mode(&dir), open, "never loosened or tightened");
            }
            let _ = std::fs::remove_dir_all(&root);
        }

        #[test]
        fn a_link_to_a_folder_of_the_users_is_refused() {
            let (root, uid) = scratch("link");
            let real = root.join("real");
            assert!(private_folder(&real, uid).is_ok());
            let link = root.join("af-uid");
            assert!(std::os::unix::fs::symlink(&real, &link).is_ok());
            assert!(refused(private_folder(&link, uid)));
            assert!(
                std::fs::symlink_metadata(&link)
                    .is_ok_and(|metadata| metadata.file_type().is_symlink()),
                "the link left as it is"
            );
            let _ = std::fs::remove_dir_all(&root);
        }

        #[test]
        fn a_short_folder_of_another_user_or_a_file_is_refused() {
            let (root, uid) = scratch("owner");
            let dir = root.join("af-uid");
            assert!(private_folder(&dir, uid).is_ok());
            // Another user's, as the folder's owner is not the one asked.
            assert!(refused(private_folder(&dir, uid.wrapping_add(1))));
            let file = root.join("af-file");
            assert!(std::fs::write(&file, b"").is_ok());
            assert!(
                std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o600)).is_ok()
            );
            assert!(refused(private_folder(&file, uid)));
            let _ = std::fs::remove_dir_all(&root);
        }

        #[test]
        fn a_short_folder_in_a_folder_others_may_write_to_is_refused_unless_sticky() {
            let (root, uid) = scratch("parent");
            let shared = root.join("shared");
            assert!(std::fs::create_dir(&shared).is_ok());
            let dir = shared.join("af-uid");
            assert!(
                std::fs::set_permissions(&shared, std::fs::Permissions::from_mode(0o777)).is_ok()
            );
            // Others could move it away and put their own in its place.
            assert!(refused(private_folder(&dir, uid)));
            assert!(
                std::fs::set_permissions(&shared, std::fs::Permissions::from_mode(0o1777)).is_ok()
            );
            assert!(private_folder(&dir, uid).is_ok(), "as /tmp is");
            let _ = std::fs::remove_dir_all(&root);
        }

        #[test]
        fn af_mcp_greets_a_socket_in_the_short_folder_only_while_it_is_the_users_alone() {
            let (root, uid) = scratch("greets");
            let records = root.join("records");
            let short = root.join("short");
            assert!(private_folder(&short, uid).is_ok());
            let socket = short.join("0123456789ab.sock");
            let greets = |uid: u32| private_endpoint(&socket, &records, (short.clone(), uid));
            assert!(greets(uid));
            assert!(!greets(uid.wrapping_add(1)), "another user's");
            assert!(
                std::fs::set_permissions(&short, std::fs::Permissions::from_mode(0o755)).is_ok()
            );
            assert!(!greets(uid), "open to others");
            // In the records' folder, or elsewhere, as before.
            assert!(private_endpoint(
                &records.join("x.sock"),
                &records,
                (short.clone(), uid)
            ));
            let _ = std::fs::remove_dir_all(&root);
        }

        #[test]
        fn the_short_folder_is_short_and_the_users() {
            let (folder, uid) = short_folder();
            assert_eq!(folder, PathBuf::from(format!("/tmp/assurance-forge-{uid}")));
            let socket = folder.join(socket_name(&"f".repeat(32)));
            assert!(socket.as_os_str().len() <= 49, "{}", socket.display());
        }
    }

    #[test]
    fn af_mcp_waits_five_seconds_for_the_greeting() {
        // #905: the value, beside the mechanism its tests shorten.
        assert_eq!(GREETING_WAIT, Duration::from_secs(5));
    }

    #[test]
    fn a_second_listener_of_the_same_name_is_refused() {
        // DL2, #904: the first instance of its name (Windows), a socket
        // path already bound (Unix): another process cannot listen in its
        // place.
        let dir = std::env::temp_dir().join(format!("af-link-second-{}", std::process::id()));
        user_folder(&dir).unwrap_or_else(|error| panic!("folder: {error}"));
        let endpoint = endpoint(
            &dir,
            &random_hex(16).unwrap_or_else(|error| panic!("{error}")),
        )
        .unwrap_or_else(|error| panic!("endpoint: {error}"));
        let first = listen(&endpoint).unwrap_or_else(|error| panic!("listen: {error}"));
        assert!(listen(&endpoint).is_err(), "a second listener of its name");
        drop(first);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_connection_that_wakes_the_listener_is_there_when_it_looks() {
        // Woken before it first waits, as a server stopped as soon as it
        // started is: the listener still finds the connection.
        let dir = std::env::temp_dir().join(format!("af-link-wake-{}", std::process::id()));
        user_folder(&dir).unwrap_or_else(|error| panic!("folder: {error}"));
        let endpoint = endpoint(
            &dir,
            &random_hex(16).unwrap_or_else(|error| panic!("{error}")),
        )
        .unwrap_or_else(|error| panic!("endpoint: {error}"));
        let listener = listen(&endpoint).unwrap_or_else(|error| panic!("listen: {error}"));
        let waking = wake(&endpoint);
        assert!(waking.is_some(), "connected");
        let (done, accepted) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let _ = done.send(listener.accept().is_ok());
        });
        assert_eq!(
            accepted.recv_timeout(std::time::Duration::from_secs(5)),
            Ok(true),
            "the listener woke"
        );
        drop(waking);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
