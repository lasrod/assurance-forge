//! af-link: the link between af-mcp and the open desktop application
//! (milestone 5, step 2; `docs/roadmap/milestone-5-desktop-link.md`, DL1 to
//! DL4).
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
    pub client: Option<String>,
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
/// mode 600 in a folder of mode 700.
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
    #[cfg(unix)]
    let options = {
        use interprocess::os::unix::local_socket::ListenerOptionsExt as _;
        options.mode(0o600)
    };
    options.create_sync()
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
                        let (token, instance, handler) =
                            (token.clone(), instance.clone(), Arc::clone(&handler));
                        // One thread per connection: one client, its calls
                        // in order. The handler takes the core's lock.
                        let _ = std::thread::Builder::new()
                            .name("af-link connection".to_owned())
                            .spawn(move || {
                                let _ = answer(stream, &token, &instance, &handler);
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
        let _ = std::fs::remove_file(&self.path);
        if let Some(thread) = self.thread.take() {
            self.stop.store(true, Ordering::SeqCst);
            // The listener waits for a connection: one wakes it to stop.
            if let Ok(name) = self
                .record
                .endpoint
                .as_str()
                .to_fs_name::<GenericFilePath>()
            {
                let _ = Stream::connect(name);
            }
            let _ = thread.join();
        }
        if !cfg!(windows) {
            let _ = std::fs::remove_file(&self.record.endpoint);
        }
    }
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
fn answer(stream: Stream, token: &str, instance: &str, handler: &Handler) -> io::Result<()> {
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
    reader: BufReader<Stream>,
    record: Record,
}

impl Link {
    /// Connects to `record`'s endpoint and greets it with its token.
    ///
    /// # Errors
    ///
    /// What the system refused, or `InvalidData` when what answered is not
    /// the instance the record names.
    pub fn open(record: &Record) -> io::Result<Self> {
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
        Ok(Self {
            reader,
            record: record.clone(),
        })
    }

    /// The record of the application at the other end.
    pub fn record(&self) -> &Record {
        &self.record
    }

    /// Sends `call` and waits for its reply.
    ///
    /// # Errors
    ///
    /// The link closed, or what came back is not a reply: the call may or
    /// may not have been answered.
    pub fn call(&mut self, call: &Call) -> io::Result<Reply> {
        write_line(self.reader.get_mut(), call)?;
        let line = read_line(&mut self.reader)?
            .ok_or_else(|| io::Error::new(io::ErrorKind::UnexpectedEof, "link closed"))?;
        serde_json::from_str(&line).map_err(io::Error::other)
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
                // Nothing listens there any more.
                let _ = std::fs::remove_file(&path);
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
