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

use std::io::{self, BufRead, BufReader, Read as _, Write as _};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use interprocess::local_socket::prelude::*;
use interprocess::local_socket::{GenericFilePath, ListenerOptions, Stream};
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// The folder of instance records, set by the tests and by nothing else:
/// in use, the record is where the platform keeps a user's runtime files.
pub const INSTANCES_VARIABLE: &str = "ASSURANCE_FORGE_INSTANCES";

/// The longest line either side reads: a request or an answer larger than
/// this is not a request or an answer of this link.
const LINE_MAX: u64 = 16 * 1024 * 1024;

/// How long af-mcp waits for the application to answer its greeting: a
/// record of an application that hangs does not hold up the search.
const GREETING_WAIT: std::time::Duration = std::time::Duration::from_secs(5);

/// How long af-mcp waits for the application to answer a call, which may
/// wait on the application's lock behind a long layout. Past it, the call
/// is taken as the link closing during it (DL3).
pub const CALL_WAIT: std::time::Duration = std::time::Duration::from_secs(60);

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

/// A tool call, as af-mcp was given it, for the application to read and
/// answer: the tool, its arguments, the client that made it (MCP's
/// `clientInfo`) and when, by af-mcp's clock.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Call {
    pub tool: String,
    pub arguments: Option<Value>,
    /// The client's `name`: what the user's grants are kept by.
    pub client: Option<String>,
    /// The client's `title`, meant for people, when it gives one: what the
    /// application shows ("Claude Code" for `claude-code`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// The af-mcp process that made it: a grant **Once** is for it (DL6).
    pub session: Option<String>,
    pub at: f64,
}

/// The application's answer to a [`Call`]: the tool's answer, or a refusal
/// with its code and arguments.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "reply", rename_all = "camelCase", deny_unknown_fields)]
pub enum Reply {
    Answer {
        answer: Value,
    },
    Refused {
        code: String,
        arguments: Vec<String>,
    },
}

/// The folder of instance records: [`INSTANCES_VARIABLE`] when set;
/// otherwise `%LOCALAPPDATA%\AssuranceForge\instances` (Windows),
/// `$XDG_RUNTIME_DIR/assurance-forge` or `~/.local/state/assurance-forge`
/// (Linux), and the user's caches folder (macOS). `None` when the platform
/// says none.
pub fn instances() -> Option<PathBuf> {
    let variable = |name: &str| std::env::var_os(name).filter(|value| !value.is_empty());
    if let Some(dir) = variable(INSTANCES_VARIABLE) {
        return Some(PathBuf::from(dir));
    }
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
/// they differ (DL2). Their lengths are no secret: a token is 64 digits.
pub fn same(given: &str, token: &str) -> bool {
    let (given, token) = (given.as_bytes(), token.as_bytes());
    given.len() == token.len()
        && given
            .iter()
            .zip(token)
            .fold(0_u8, |differ, (a, b)| differ | (a ^ b))
            == 0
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

/// The endpoint of `instance`: a named pipe, or a socket in `dir`, named by
/// the instance's first 12 digits, as a socket's path is at most about 104
/// bytes and a user's folder holds few.
fn endpoint(dir: &Path, instance: &str) -> String {
    if cfg!(windows) {
        format!(r"\\.\pipe\assurance-forge-{instance}")
    } else {
        let short = instance.get(..12).unwrap_or(instance);
        dir.join(format!("{short}.sock"))
            .to_string_lossy()
            .into_owned()
    }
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

/// Reads one line, of at most [`LINE_MAX`] bytes. `None` at the end.
fn read_line(reader: &mut BufReader<Stream>) -> io::Result<Option<String>> {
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
    /// the record in `dir`, of version `version`.
    ///
    /// # Errors
    ///
    /// What the system refused: the folder, the listener, the record.
    pub fn start(dir: &Path, version: &str, handler: Handler) -> io::Result<Self> {
        user_folder(dir)?;
        let instance = random_hex(16)?;
        let record = Record {
            endpoint: endpoint(dir, &instance),
            instance,
            pid: std::process::id(),
            token: random_hex(32)?,
            version: version.to_owned(),
        };
        let listener = listen(&record.endpoint)?;
        let stop = Arc::new(AtomicBool::new(false));
        let thread = {
            let stop = Arc::clone(&stop);
            let token = record.token.clone();
            let instance = record.instance.clone();
            std::thread::Builder::new()
                .name("af-link".to_owned())
                .spawn(move || {
                    for stream in listener.incoming() {
                        if stop.load(Ordering::SeqCst) {
                            break;
                        }
                        let Ok(stream) = stream else { continue };
                        let (token, instance, handler, stop) = (
                            token.clone(),
                            instance.clone(),
                            Arc::clone(&handler),
                            Arc::clone(&stop),
                        );
                        // One thread per connection: one client, its calls
                        // in order. The handler takes the core's lock.
                        let _ = std::thread::Builder::new()
                            .name("af-link connection".to_owned())
                            .spawn(move || {
                                let _ = answer(stream, &token, &instance, &handler, &stop);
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
        let ours = std::fs::read(&self.path)
            .ok()
            .and_then(|bytes| serde_json::from_slice::<Record>(&bytes).ok())
            .is_some_and(|record| record.instance == self.record.instance);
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

/// Writes the record whole, readable by the user only.
fn write_record(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let temporary = path.with_extension("json.tmp");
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

/// One connection: the greeting with the token, then each call answered in
/// turn. A wrong token closes it unanswered.
fn answer(
    stream: Stream,
    token: &str,
    instance: &str,
    handler: &Handler,
    stop: &AtomicBool,
) -> io::Result<()> {
    let mut reader = BufReader::new(stream);
    let Some(line) = read_line(&mut reader)? else {
        return Ok(());
    };
    let hello: Hello = serde_json::from_str(&line).map_err(io::Error::other)?;
    if !same(&hello.token, token) {
        return Ok(());
    }
    write_line(
        reader.get_mut(),
        &Welcome {
            instance: instance.to_owned(),
        },
    )?;
    while let Some(line) = read_line(&mut reader)? {
        // The link turned off: a connection still open is answered no more.
        if stop.load(Ordering::SeqCst) {
            return Ok(());
        }
        let reply = match serde_json::from_str::<Call>(&line) {
            Ok(call) => handler(instance, call),
            Err(_) => Reply::Refused {
                code: MALFORMED.to_owned(),
                arguments: Vec::new(),
            },
        };
        write_line(reader.get_mut(), &reply)?;
    }
    Ok(())
}

/// A call that is not one of this link's: af-mcp of another version.
pub const MALFORMED: &str = "AF-MCP-011";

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

/// One call and its reply on `reader`.
fn exchange(reader: &mut BufReader<Stream>, call: &Call) -> io::Result<Reply> {
    write_line(reader.get_mut(), call)?;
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
        let mut reader = self
            .reader
            .take()
            .ok_or_else(|| io::Error::new(io::ErrorKind::NotConnected, "link closed"))?;
        let call = call.clone();
        let (reader, reply) = within(wait, move || {
            let reply = exchange(&mut reader, &call);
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
        let Some(record) = std::fs::read(&path)
            .ok()
            .and_then(|bytes| serde_json::from_slice::<Record>(&bytes).ok())
        else {
            continue;
        };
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
                let socket = Path::new(&record.endpoint);
                if !cfg!(windows) && socket.parent() == Some(dir) {
                    let _ = std::fs::remove_file(socket);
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

    #[test]
    fn the_connection_that_wakes_the_listener_is_there_when_it_looks() {
        // Woken before it first waits, as a server stopped as soon as it
        // started is: the listener still finds the connection.
        let dir = std::env::temp_dir().join(format!("af-link-wake-{}", std::process::id()));
        user_folder(&dir).unwrap_or_else(|error| panic!("folder: {error}"));
        let endpoint = endpoint(
            &dir,
            &random_hex(16).unwrap_or_else(|error| panic!("{error}")),
        );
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
