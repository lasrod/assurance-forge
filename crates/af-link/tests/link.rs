//! The link (milestone 5, step 2, DL1 to DL4), over a real pipe or socket:
//! a call answered with the token, a wrong token or another instance not,
//! records that no longer answer removed, several applications told apart.

#[cfg(windows)]
#[path = "../../af-files/tests/common/tried.rs"]
mod tried;

use std::path::PathBuf;
use std::sync::Arc;

use af_link::{Call, Found, Link, Record, Reply, Server, find, same};
use serde_json::json;

/// A fresh folder of records for one test.
fn folder(test: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("af-link-{test}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

/// A server that answers every call with its tool and client.
fn echo(dir: &std::path::Path) -> Server {
    Server::start(
        dir,
        "0.0.0-test",
        Arc::new(|_: &str, call: Call| Reply::Answer {
            answer: json!({ "tool": call.tool, "client": call.client }),
        }),
    )
    .unwrap_or_else(|error| panic!("start: {error}"))
}

fn call(tool: &str) -> Call {
    Call {
        tool: tool.to_owned(),
        arguments: None,
        client: Some("scripted".to_owned()),
        title: None,
        session: Some("s1".to_owned()),
        at: 1.0,
    }
}

fn records(dir: &std::path::Path) -> Vec<PathBuf> {
    std::fs::read_dir(dir)
        .map(|entries| {
            entries
                .filter_map(Result::ok)
                .map(|entry| entry.path())
                .filter(|path| {
                    path.extension()
                        .is_some_and(|extension| extension == "json")
                })
                .collect()
        })
        .unwrap_or_default()
}

#[test]
fn a_token_is_compared_whole() {
    assert!(same("ab12", "ab12"));
    assert!(!same("ab13", "ab12"));
    assert!(!same("ab1", "ab12"));
    assert!(!same("", "ab12"));
}

#[test]
fn a_call_is_answered_with_the_token_and_the_record_goes_with_the_server() {
    let dir = folder("answered");
    let server = echo(&dir);
    let record = server.record().clone();
    // The record: this process, a 256-bit token, a fresh instance.
    assert_eq!(record.pid, std::process::id());
    assert_eq!(record.token.len(), 64);
    assert_eq!(records(&dir).len(), 1);
    let written: Record =
        serde_json::from_slice(&std::fs::read(&records(&dir)[0]).unwrap_or_default())
            .unwrap_or_else(|error| panic!("record: {error}"));
    assert_eq!(written, record);

    let mut link = Link::open(&record).unwrap_or_else(|error| panic!("open: {error}"));
    // Several calls on one connection, in turn.
    for tool in ["status", "review"] {
        assert_eq!(
            link.call(&call(tool)).ok(),
            Some(Reply::Answer {
                answer: json!({ "tool": tool, "client": "scripted" })
            })
        );
    }
    drop(link);
    server.stop();
    assert!(records(&dir).is_empty());
    assert!(Link::open(&record).is_err());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_wrong_token_or_another_instance_is_not_let_in() {
    let dir = folder("refused");
    let server = echo(&dir);
    let record = server.record().clone();
    let mut wrong = record.clone();
    wrong.token = "0".repeat(64);
    assert!(Link::open(&wrong).is_err());
    // A record naming another instance at the same endpoint: what answers
    // is not what the record says, as after a process id is reused.
    let mut other = record.clone();
    other.instance = "f".repeat(32);
    assert!(Link::open(&other).is_err());
    // The right one still is.
    assert!(Link::open(&record).is_ok());
    drop(server);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn find_takes_the_one_that_answers_and_removes_records_that_do_not() {
    let dir = folder("find");
    std::fs::create_dir_all(&dir).unwrap_or_else(|error| panic!("{error}"));
    assert!(matches!(find(&dir), Found::None));
    // A record a crash left: nothing listens at its endpoint.
    let left = Record {
        instance: "0".repeat(32),
        pid: 1,
        endpoint: if cfg!(windows) {
            r"\\.\pipe\assurance-forge-gone".to_owned()
        } else {
            dir.join("gone.sock").to_string_lossy().into_owned()
        },
        token: "0".repeat(64),
        version: "0".to_owned(),
    };
    let left_path = dir.join("1.json");
    std::fs::write(&left_path, serde_json::to_vec(&left).unwrap_or_default())
        .unwrap_or_else(|error| panic!("{error}"));
    assert!(matches!(find(&dir), Found::None));
    assert!(!left_path.exists(), "a record nothing answers is removed");

    let server = echo(&dir);
    match find(&dir) {
        Found::One(mut link) => {
            assert_eq!(link.record().instance, server.record().instance);
            assert!(link.call(&call("status")).is_ok());
        }
        _ => panic!("one application"),
    }
    drop(server);
    assert!(matches!(find(&dir), Found::None));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_record_over_its_cap_is_passed_over_unread() {
    // SD14: an instance record is read at most to 64 KiB and one byte. One
    // the cap long, padded with the spaces JSON allows after it, counts;
    // one byte more is no record, and is left where it is.
    let dir = folder("record-cap");
    let other = folder("record-cap-server");
    let server = echo(&other);
    let mut record = serde_json::to_vec(server.record()).unwrap_or_default();
    record.resize(64 * 1024, b' ');
    std::fs::create_dir_all(&dir).unwrap_or_else(|error| panic!("{error}"));
    let path = dir.join("2.json");
    std::fs::write(&path, &record).unwrap_or_else(|error| panic!("{error}"));
    assert!(matches!(find(&dir), Found::One(_)));
    record.push(b' ');
    std::fs::write(&path, &record).unwrap_or_else(|error| panic!("{error}"));
    assert!(matches!(find(&dir), Found::None));
    assert!(path.exists(), "left where it is");
    drop(server);
    let _ = std::fs::remove_dir_all(&dir);
    let _ = std::fs::remove_dir_all(&other);
}

#[test]
fn several_applications_are_counted_and_none_chosen() {
    let dir = folder("several");
    let first = echo(&dir);
    // A second server in the same process writes the same `<pid>.json`:
    // the second record is written beside it under another name, as a
    // second application's would be.
    let second = echo(&folder("several-second"));
    let copy = dir.join("2.json");
    std::fs::write(
        &copy,
        serde_json::to_vec(second.record()).unwrap_or_default(),
    )
    .unwrap_or_else(|error| panic!("{error}"));
    assert!(matches!(find(&dir), Found::Several(2)));
    drop(second);
    assert!(matches!(find(&dir), Found::One(_)));
    drop(first);
    let _ = std::fs::remove_dir_all(&dir);
    let _ = std::fs::remove_dir_all(folder("several-second"));
}

#[cfg(unix)]
#[test]
fn the_folder_the_record_and_the_socket_are_the_users_alone() {
    use std::os::unix::fs::PermissionsExt as _;
    let dir = folder("modes");
    let server = echo(&dir);
    let mode = |path: &std::path::Path| {
        std::fs::metadata(path)
            .map(|metadata| metadata.permissions().mode() & 0o777)
            .unwrap_or_default()
    };
    assert_eq!(mode(&dir), 0o700);
    assert_eq!(mode(&records(&dir)[0]), 0o600);
    let socket = std::path::PathBuf::from(&server.record().endpoint);
    assert!(socket.starts_with(&dir), "{}", socket.display());
    assert_eq!(mode(&socket), 0o600, "{}", socket.display());
    drop(server);
    let _ = std::fs::remove_dir_all(&dir);
}

#[cfg(unix)]
#[test]
fn a_link_under_a_long_folder_listens_in_the_short_folder_and_is_found() {
    // #1204: a folder of records under a long home folder. The socket
    // could not be bound there; it is in `/tmp/assurance-forge-<uid>`, the
    // user's alone, and the record names it, so af-mcp finds it.
    use std::os::unix::fs::{MetadataExt as _, PermissionsExt as _};
    let dir = folder("long").join("a".repeat(120));
    let server = echo(&dir);
    let socket = PathBuf::from(&server.record().endpoint);
    assert!(socket.as_os_str().len() <= 103, "{}", socket.display());
    let short = socket
        .parent()
        .unwrap_or_else(|| panic!("{}", socket.display()));
    let metadata = std::fs::symlink_metadata(short).unwrap_or_else(|error| panic!("{error}"));
    assert!(short.starts_with("/tmp"), "{}", short.display());
    assert!(metadata.is_dir());
    assert_eq!(metadata.permissions().mode() & 0o777, 0o700);
    assert_eq!(
        short,
        PathBuf::from(format!("/tmp/assurance-forge-{}", metadata.uid()))
    );
    let Found::One(mut link) = find(&dir) else {
        panic!("not found")
    };
    assert!(link.call(&call("status")).is_ok());
    drop(link);
    drop(server);
    assert!(!socket.exists(), "the socket goes with the server");
    // A crash's socket in the short folder goes with its record too.
    let gone = short.join(format!("gone{}.sock", std::process::id()));
    drop(std::os::unix::net::UnixListener::bind(&gone).unwrap_or_else(|error| panic!("{error}")));
    let left = Record {
        instance: "0".repeat(32),
        pid: 1,
        endpoint: gone.to_string_lossy().into_owned(),
        token: "0".repeat(64),
        version: "0".to_owned(),
    };
    std::fs::write(
        dir.join("1.json"),
        serde_json::to_vec(&left).unwrap_or_default(),
    )
    .unwrap_or_else(|error| panic!("{error}"));
    assert!(matches!(find(&dir), Found::None));
    assert!(!gone.exists());
    let _ = std::fs::remove_dir_all(folder("long"));
}

#[test]
fn a_server_stopped_leaves_another_servers_record() {
    let dir = folder("replaced");
    let first = echo(&dir);
    // Turned off and on again: the new server writes `<pid>.json` before
    // the old one is dropped.
    let second = echo(&dir);
    drop(first);
    let left: Record =
        serde_json::from_slice(&std::fs::read(&records(&dir)[0]).unwrap_or_default())
            .unwrap_or_else(|error| panic!("record: {error}"));
    assert_eq!(left.instance, second.record().instance);
    assert!(matches!(find(&dir), Found::One(_)));
    drop(second);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_connection_open_is_answered_no_more_once_the_link_stops() {
    let dir = folder("stopped");
    let server = echo(&dir);
    let mut link = Link::open(server.record()).unwrap_or_else(|error| panic!("open: {error}"));
    assert!(link.call(&call("status")).is_ok());
    server.stop();
    assert!(link.call(&call("status")).is_err());
    let _ = std::fs::remove_dir_all(&dir);
}

/// A server that answers as [`echo`] does, but asks the user to read at
/// `review`, and the sessions it was told
/// ended.
fn hearing(dir: &std::path::Path) -> (Server, Arc<Mutex<Vec<String>>>) {
    let seen = Arc::new(Mutex::new(Vec::new()));
    let heard = Arc::clone(&seen);
    let server = Server::start_with(
        dir,
        "0.0.0-test",
        Arc::new(|_: &str, call: Call| {
            if call.tool == "review" {
                Reply::Refused {
                    code: af_agent::codes::ASKED_TO_READ.to_owned(),
                    arguments: vec!["A1".to_owned()],
                }
            } else {
                Reply::Answer {
                    answer: json!(call.tool),
                }
            }
        }),
        Limits::default(),
        None,
        Some(Arc::new(move |instance: &str, session: &str| {
            assert_eq!(instance.len(), 32, "the link's instance");
            heard
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .push(session.to_owned());
        })),
    )
    .unwrap_or_else(|error| panic!("start: {error}"));
    (server, seen)
}

fn sessions(seen: &Mutex<Vec<String>>) -> Vec<String> {
    seen.lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .clone()
}

/// Waits up to `wait` for `seen` to hold a session.
fn ended_within(seen: &Mutex<Vec<String>>, wait: Duration) -> Vec<String> {
    let started = Instant::now();
    while sessions(seen).is_empty() && started.elapsed() < wait {
        std::thread::sleep(Duration::from_millis(10));
    }
    sessions(seen)
}

#[test]
fn a_session_ends_with_the_last_connection_it_keeps_and_not_with_a_calls() {
    // #1761: af-mcp opens a connection for each call (DL3), so a call's
    // end says nothing of its session.
    let dir = folder("ended");
    let (server, seen) = hearing(&dir);
    let open = || {
        let mut link = Link::open(server.record()).unwrap_or_else(|error| panic!("open: {error}"));
        assert!(link.call(&call("review")).is_ok());
        link
    };
    let quiet = Duration::from_millis(300);
    drop(open());
    assert!(ended_within(&seen, quiet).is_empty(), "a call's");
    let mut first = open();
    // Only the session that asked on it, and only as itself.
    assert_eq!(first.stay("another").ok(), Some(false));
    assert_eq!(first.stay("s1").ok(), Some(true));
    drop(open());
    assert!(ended_within(&seen, quiet).is_empty(), "a call beside it");
    // Kept, it is that session's alone.
    let mut other = call("review");
    other.session = Some("s2".to_owned());
    let refused = first.call(&other);
    assert!(
        matches!(&refused, Ok(Reply::Refused { code, .. }) if code == af_link::MALFORMED),
        "{refused:?}"
    );
    assert_eq!(first.stay("s2").ok(), Some(false));
    // Nothing asked: there is nothing to stay for.
    let mut answered = open();
    assert!(answered.call(&call("status")).is_ok());
    assert_eq!(answered.stay("s1").ok(), Some(false));
    let mut second = open();
    assert_eq!(second.stay("s1").ok(), Some(true));
    drop(first);
    assert!(ended_within(&seen, quiet).is_empty(), "another is kept");
    drop(second);
    assert_eq!(ended_within(&seen, Duration::from_secs(5)), ["s1"]);
    drop(server);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn connections_kept_for_sessions_leave_places_for_calls() {
    // Each session that asked keeps one: as many as there are places would
    // have every later call closed unread, and nobody could free one.
    let dir = folder("kept-places");
    let (server, _) = hearing(&dir);
    let mut links = Vec::new();
    let mut kept = 0;
    for n in 0..af_link::CONNECTIONS_AT_ONCE {
        let session = format!("s{n}");
        let mut link = Link::open(server.record()).unwrap_or_else(|error| panic!("{n}: {error}"));
        let mut asks = call("review");
        asks.session = Some(session.clone());
        assert!(link.call(&asks).is_ok(), "{n}");
        // As af-mcp: a connection it may not keep, it closes.
        if link.stay(&session).unwrap_or_else(|e| panic!("{n}: {e}")) {
            kept += 1;
            links.push(link);
        }
    }
    assert_eq!(kept, af_link::KEPT_AT_ONCE);
    let mut link = Link::open(server.record()).unwrap_or_else(|error| panic!("open: {error}"));
    assert!(link.call(&call("review")).is_ok());
    // One that goes leaves its place to the next.
    links.pop();
    let started = Instant::now();
    while !link.stay("s1").unwrap_or_else(|e| panic!("{e}")) {
        assert!(started.elapsed() < Duration::from_secs(5), "no place");
        std::thread::sleep(Duration::from_millis(10));
    }
    drop(server);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_question_whose_answer_reaches_nobody_goes_and_one_told_of_stays() {
    let dir = folder("unread");
    let (taken, waits) = std::sync::mpsc::channel();
    let (go, going) = std::sync::mpsc::channel::<()>();
    let going = Mutex::new(going);
    let seen = Arc::new(Mutex::new(Vec::new()));
    let heard = Arc::clone(&seen);
    let server = Server::start_with(
        &dir,
        "0.0.0-test",
        Arc::new(move |_: &str, call: Call| {
            let _ = taken.send(());
            let _ = going.lock().map(|going| going.recv());
            Reply::Refused {
                code: call.tool,
                arguments: vec!["A1".to_owned()],
            }
        }),
        Limits::default(),
        None,
        Some(Arc::new(move |_: &str, session: &str| {
            let _ = heard.lock().map(|mut seen| seen.push(session.to_owned()));
        })),
    )
    .unwrap_or_else(|error| panic!("start: {error}"));
    let asks = af_agent::codes::ASKED_TO_READ;
    // Told, and closed after: af-mcp of an earlier version does that.
    assert!(go.send(()).is_ok());
    let mut link = Link::open(server.record()).unwrap_or_else(|error| panic!("open: {error}"));
    assert!(link.call(&call(asks)).is_ok());
    drop(link);
    assert!(waits.recv_timeout(Duration::from_secs(5)).is_ok());
    // Gone while it was asked: with a question, and with none.
    let quiet = Duration::from_millis(300);
    for (tool, ended) in [("AF-MCP-005", None), (asks, Some("s1"))] {
        let (mut stream, session) = (raw(&server), ended.unwrap_or("s1"));
        greet(&mut stream, &server.record().token);
        let (_, mut stream) = line_within(stream).unwrap_or_else(|| panic!("no welcome"));
        let line = serde_json::to_string(&call(tool)).unwrap_or_else(|e| panic!("{e}"));
        stream
            .write_all(format!("{line}\n").as_bytes())
            .unwrap_or_else(|e| panic!("{e}"));
        assert!(waits.recv_timeout(Duration::from_secs(5)).is_ok());
        drop(stream);
        // The system may close it a moment after.
        std::thread::sleep(quiet);
        assert!(go.send(()).is_ok());
        if ended.is_some() {
            assert_eq!(ended_within(&seen, Duration::from_secs(5)), [session]);
        } else {
            assert!(ended_within(&seen, quiet).is_empty(), "{tool}");
        }
    }
    drop(server);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_link_turned_off_tells_of_no_session_that_ends_after() {
    // #1761: the session may have asked over the link turned on since.
    let dir = folder("ended-off");
    let (server, seen) = hearing(&dir);
    let mut link = Link::open(server.record()).unwrap_or_else(|error| panic!("open: {error}"));
    assert!(link.call(&call("review")).is_ok());
    assert_eq!(link.stay("s1").ok(), Some(true));
    server.stop();
    drop(link);
    assert!(ended_within(&seen, Duration::from_millis(300)).is_empty());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_call_the_link_stopped_during_is_not_answered() {
    // #1737: it waited for the application as the user turned the link off.
    let dir = folder("stopped-during");
    let (taken, waits) = std::sync::mpsc::channel();
    let (go, going) = std::sync::mpsc::channel::<()>();
    let going = Mutex::new(going);
    let server = Server::start(
        &dir,
        "0.0.0-test",
        Arc::new(move |_: &str, call: Call| {
            let _ = taken.send(());
            let _ = going.lock().map(|going| going.recv());
            Reply::Answer {
                answer: json!(call.tool),
            }
        }),
    )
    .unwrap_or_else(|error| panic!("start: {error}"));
    let mut link = Link::open(server.record()).unwrap_or_else(|error| panic!("open: {error}"));
    let called = std::thread::spawn(move || link.call(&call("review")).is_err());
    assert!(waits.recv_timeout(Duration::from_secs(5)).is_ok());
    server.stop();
    assert!(go.send(()).is_ok());
    assert!(called.join().unwrap_or(false), "answered once it was off");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_call_not_answered_in_time_is_given_up_and_the_link_not_used_again() {
    let dir = folder("slow");
    let server = Server::start(
        &dir,
        "0.0.0-test",
        Arc::new(|_: &str, call: Call| {
            if call.tool == "slow" {
                std::thread::sleep(std::time::Duration::from_secs(2));
            }
            Reply::Answer {
                answer: json!(call.tool),
            }
        }),
    )
    .unwrap_or_else(|error| panic!("start: {error}"));
    let mut link = Link::open(server.record()).unwrap_or_else(|error| panic!("open: {error}"));
    let wait = std::time::Duration::from_millis(200);
    let late = link.call_within(&call("slow"), wait);
    assert_eq!(
        late.err().map(|error| error.kind()),
        Some(std::io::ErrorKind::TimedOut)
    );
    // Its reply may still come: this link is not read again.
    assert_eq!(
        link.call_within(&call("status"), wait)
            .err()
            .map(|error| error.kind()),
        Some(std::io::ErrorKind::NotConnected)
    );
    drop(server);
    let _ = std::fs::remove_dir_all(&dir);
}

#[cfg(unix)]
#[test]
fn a_crashed_applications_socket_goes_with_its_record() {
    let dir = folder("socket");
    std::fs::create_dir_all(&dir).unwrap_or_else(|error| panic!("{error}"));
    // A socket whose listener is gone, as a crash leaves one: connecting
    // to it is refused. (A plain file is not refused on macOS.)
    let socket = dir.join("gone.sock");
    drop(std::os::unix::net::UnixListener::bind(&socket).unwrap_or_else(|error| panic!("{error}")));
    assert!(socket.exists());
    let left = Record {
        instance: "0".repeat(32),
        pid: 1,
        endpoint: socket.to_string_lossy().into_owned(),
        token: "0".repeat(64),
        version: "0".to_owned(),
    };
    std::fs::write(
        dir.join("1.json"),
        serde_json::to_vec(&left).unwrap_or_default(),
    )
    .unwrap_or_else(|error| panic!("{error}"));
    assert!(matches!(find(&dir), Found::None));
    assert!(!socket.exists());
    let _ = std::fs::remove_dir_all(&dir);
}

#[cfg(unix)]
#[test]
fn stopping_does_not_wait_for_a_listener_nothing_can_wake() {
    let dir = folder("unwakeable");
    let server = echo(&dir);
    // The socket removed under it, as a cleaner of the folder might.
    let _ = std::fs::remove_file(&server.record().endpoint);
    let (done, finished) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        server.stop();
        let _ = done.send(());
    });
    assert!(
        finished
            .recv_timeout(std::time::Duration::from_secs(5))
            .is_ok(),
        "stop returned"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

// ===== The server's limits and what it tells (SR5, SD13, #905) =====

use std::io::{Read as _, Write as _};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use af_link::{Event, LINE_MAX, Limits};
use interprocess::local_socket::prelude::*;
use interprocess::local_socket::{GenericFilePath, Stream};

/// A server that answers as [`echo`] does, with `limits`, and the events it
/// told.
fn told(dir: &std::path::Path, limits: Limits) -> (Server, Arc<Mutex<Vec<Event>>>) {
    let seen = Arc::new(Mutex::new(Vec::new()));
    let heard = Arc::clone(&seen);
    let server = Server::start_with(
        dir,
        "0.0.0-test",
        Arc::new(|_: &str, call: Call| Reply::Answer {
            answer: json!({ "tool": call.tool }),
        }),
        limits,
        Some(Arc::new(move |event| {
            heard
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .push(event);
        })),
        None,
    )
    .unwrap_or_else(|error| panic!("start: {error}"));
    (server, seen)
}

fn events(seen: &Mutex<Vec<Event>>) -> Vec<Event> {
    seen.lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .clone()
}

/// Waits up to 5 s for `seen` to hold `count` events.
fn until_told(seen: &Mutex<Vec<Event>>, count: usize) -> Vec<Event> {
    let started = Instant::now();
    while events(seen).len() < count && started.elapsed() < Duration::from_secs(5) {
        std::thread::sleep(Duration::from_millis(10));
    }
    events(seen)
}

/// A connection of its own to `server`'s endpoint, saying nothing yet.
fn raw(server: &Server) -> Stream {
    let name = server
        .record()
        .endpoint
        .as_str()
        .to_fs_name::<GenericFilePath>()
        .unwrap_or_else(|error| panic!("{error}"));
    Stream::connect(name).unwrap_or_else(|error| panic!("connect: {error}"))
}

/// Whether the other end closes `stream` within `wait`: a read that ends,
/// or fails, rather than one still waiting. A pipe takes no timeout, so the
/// read is on a thread of its own.
fn closed_within(mut stream: Stream, wait: Duration) -> bool {
    let (done, ended) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let mut rest = [0_u8; 256];
        loop {
            match stream.read(&mut rest) {
                Ok(0) | Err(_) => break,
                Ok(_) => {}
            }
        }
        let _ = done.send(());
    });
    ended.recv_timeout(wait).is_ok()
}

/// Reads one line from `stream`, on a thread, within 10 s.
fn line_within(stream: Stream) -> Option<(String, Stream)> {
    let (done, read) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let mut reader = std::io::BufReader::new(stream);
        let mut line = String::new();
        let got = std::io::BufRead::read_line(&mut reader, &mut line);
        let _ = done.send(
            got.ok()
                .filter(|read| *read > 0)
                .map(|_| (line, reader.into_inner())),
        );
    });
    read.recv_timeout(Duration::from_secs(10)).ok().flatten()
}

fn greet(stream: &mut Stream, token: &str) {
    stream
        .write_all(format!("{{\"token\":\"{token}\"}}\n").as_bytes())
        .unwrap_or_else(|error| panic!("greet: {error}"));
}

#[test]
fn the_limits_hold_their_values() {
    // SR5 and #905: the values decided, not only the mechanisms.
    assert_eq!(
        Limits::default(),
        Limits {
            greeting: Duration::from_secs(5),
            at_once: 16
        }
    );
    assert_eq!(LINE_MAX, 16 * 1024 * 1024);
    assert_eq!(af_link::CALL_WAIT, Duration::from_secs(60));
}

#[test]
fn a_connection_let_in_or_refused_for_its_token_is_told() {
    // SD13: accepted, and refused for a wrong token or what is no greeting.
    let dir = folder("told-token");
    let (server, seen) = told(&dir, Limits::default());
    assert!(Link::open(server.record()).is_ok());
    assert_eq!(until_told(&seen, 1), [Event::Accepted]);

    let mut wrong = raw(&server);
    greet(&mut wrong, &"0".repeat(64));
    assert!(
        closed_within(wrong, Duration::from_secs(5)),
        "closed unanswered"
    );
    assert_eq!(until_told(&seen, 2)[1], Event::WrongToken);

    let mut garbage = raw(&server);
    assert!(garbage.write_all(b"not a greeting\n").is_ok());
    assert!(closed_within(garbage, Duration::from_secs(5)));
    assert_eq!(until_told(&seen, 3)[2], Event::WrongToken);
    drop(server);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_connection_that_never_greets_is_closed_in_time_and_told() {
    // SR5: the greeting's limit, shortened here as `call_within` shortens
    // the reply's wait; its value is held by `the_limits_hold_their_values`.
    let dir = folder("no-greeting");
    let limits = Limits {
        greeting: Duration::from_millis(300),
        ..Limits::default()
    };
    let (server, seen) = told(&dir, limits);
    let started = Instant::now();
    assert!(
        closed_within(raw(&server), Duration::from_secs(5)),
        "closed"
    );
    assert!(
        started.elapsed() >= Duration::from_millis(300),
        "not before"
    );
    assert_eq!(until_told(&seen, 1), [Event::NoGreeting]);
    // One that greets in time is let in.
    assert!(Link::open(server.record()).is_ok());
    drop(server);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn one_connection_more_than_the_limit_is_closed_unread_and_told() {
    // SR5: with two at once, a third is closed at once, and once one of
    // the two goes, another is let in.
    let dir = folder("at-once");
    let limits = Limits {
        at_once: 2,
        ..Limits::default()
    };
    let (server, seen) = told(&dir, limits);
    let first = raw(&server);
    let second = raw(&server);
    // The listener counts each as it takes it.
    std::thread::sleep(Duration::from_millis(300));
    assert!(
        closed_within(raw(&server), Duration::from_secs(2)),
        "the third is closed"
    );
    assert_eq!(until_told(&seen, 1), [Event::TooMany]);
    drop(first);
    std::thread::sleep(Duration::from_millis(300));
    let mut link = Link::open(server.record()).unwrap_or_else(|error| panic!("let in: {error}"));
    assert!(link.call(&call("status")).is_ok());
    drop(second);
    drop(link);
    drop(server);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_line_of_the_limit_is_read_and_one_longer_closes_the_connection() {
    // #905, the application's end: a line of 16 MiB, its newline counted,
    // is read (and, not being a call, refused); one byte longer closes it.
    let dir = folder("line-server");
    let (server, _) = told(&dir, Limits::default());
    let token = server.record().token.clone();
    let line = usize::try_from(LINE_MAX).unwrap_or(usize::MAX);
    let mut stream = raw(&server);
    greet(&mut stream, &token);
    let (welcome, mut stream) = line_within(stream).unwrap_or_else(|| panic!("no welcome"));
    assert!(welcome.contains("instance"), "{welcome}");
    let mut long = vec![b'x'; line - 1];
    long.push(b'\n');
    assert!(stream.write_all(&long).is_ok());
    let (reply, stream) = line_within(stream).unwrap_or_else(|| panic!("no reply"));
    assert!(reply.contains(af_link::MALFORMED), "{reply}");
    drop(stream);
    // One byte longer, written on a thread while the end is read here:
    // the application stops at the limit and closes the connection.
    let mut over = raw(&server);
    greet(&mut over, &token);
    let (_, over) = line_within(over).unwrap_or_else(|| panic!("no welcome"));
    // `&Stream` reads and writes: one thread writes, another reads.
    let over = Arc::new(over);
    let send = Arc::clone(&over);
    let receive = over;
    std::thread::spawn(move || {
        let mut send = &*send;
        let _ = send.write_all(&vec![b'x'; line + 1]);
        let _ = send.write_all(b"\n");
        // Held open, so only the application's end can close it.
        std::thread::sleep(Duration::from_secs(20));
    });
    let (done, ended) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let mut rest = [0_u8; 256];
        let mut receive = &*receive;
        // Closed: the read ends or fails; an answer is something read.
        let end = matches!(receive.read(&mut rest), Ok(0) | Err(_));
        let _ = done.send(end);
    });
    assert_eq!(
        ended.recv_timeout(Duration::from_secs(15)),
        Ok(true),
        "the connection was closed, nothing answered"
    );
    drop(server);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_reply_of_the_limit_is_read_and_one_longer_is_not() {
    // #905, af-mcp's end: a reply line of 16 MiB, its newline counted, is
    // read; one byte longer fails the call, and the link is not used again.
    let empty = serde_json::to_string(&Reply::Answer { answer: json!("") }).unwrap_or_default();
    let line = usize::try_from(LINE_MAX).unwrap_or(usize::MAX);
    // The reply's line is its JSON and a newline.
    let fits = line - empty.len() - 1;
    let dir = folder("line-client");
    let server = Server::start(
        &dir,
        "0.0.0-test",
        Arc::new(move |_: &str, call: Call| Reply::Answer {
            answer: json!("x".repeat(if call.tool == "over" { fits + 1 } else { fits })),
        }),
    )
    .unwrap_or_else(|error| panic!("start: {error}"));
    let mut link = Link::open(server.record()).unwrap_or_else(|error| panic!("{error}"));
    assert!(link.call(&call("fits")).is_ok(), "the limit is read");
    let over = link.call(&call("over")).map_err(|error| error.kind());
    assert_eq!(over.err(), Some(std::io::ErrorKind::InvalidData));
    assert!(link.call(&call("fits")).is_err(), "not used again");
    drop(server);
    let _ = std::fs::remove_dir_all(&dir);
}

/// What PowerShell prints for `script`.
#[cfg(windows)]
fn powershell(script: &str) -> String {
    let output = std::process::Command::new("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-Command", script])
        // Windows PowerShell's own modules, not those of a newer PowerShell
        // that started the tests (CI's runner): Get-Acl loads from them.
        .env_remove("PSModulePath")
        .output()
        .unwrap_or_else(|error| panic!("powershell: {error}"));
    format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout).trim(),
        String::from_utf8_lossy(&output.stderr).trim()
    )
}

/// The entries given to the pipe and the record: its owner and SYSTEM with
/// all access (`af_link::USER_ONLY`, as Windows reads it back).
#[cfg(windows)]
const READ_BACK: &str = "(A;;FA;;;OW)(A;;FA;;;SY)";

/// A discretionary access list in SDDL: whether it is protected (inherits
/// nothing), and its entries.
#[cfg(windows)]
fn entries(sddl: &str) -> (bool, &str) {
    let flags = sddl.strip_prefix("D:").unwrap_or_default();
    let at = flags.find('(').unwrap_or(flags.len());
    (flags[..at].contains('P'), &flags[at..])
}

#[cfg(windows)]
#[test]
fn the_pipe_and_the_record_are_the_users_alone() {
    // #904, LK1, LK10: each read back as Windows holds it.
    let dir = folder("acl");
    let server = echo(&dir);
    let record = records(&dir)
        .into_iter()
        .next()
        .unwrap_or_else(|| panic!("no record"));
    let file = powershell(&format!(
        "(Get-Acl -LiteralPath '{}').GetSecurityDescriptorSddlForm('Access')",
        record.display()
    ));
    assert_eq!(entries(&file), (true, READ_BACK), "the record: {file}");
    let name = server
        .record()
        .endpoint
        .trim_start_matches(r"\\.\pipe\")
        .to_owned();
    let pipe = powershell(&format!(
        "$c = New-Object System.IO.Pipes.NamedPipeClientStream('.', '{name}', [System.IO.Pipes.PipeDirection]::InOut); $c.Connect(5000); $c.GetAccessControl().GetSecurityDescriptorSddlForm('Access'); $c.Dispose()"
    ));
    assert_eq!(entries(&pipe), (true, READ_BACK), "the pipe: {pipe}");
    drop(server);
    let _ = std::fs::remove_dir_all(&dir);
}

#[cfg(windows)]
#[test]
fn a_remote_client_is_rejected() {
    // #904: the pipe is reached through the computer's own name as a
    // remote client is, over the network's file sharing, and refused
    // (PIPE_REJECT_REMOTE_CLIENTS, DL2).
    use interprocess::os::windows::named_pipe::{PipeListenerOptions, pipe_mode};
    // A pipe of the test's own that lets remote clients in shows the path
    // reaches a pipe here; without the computer's file sharing it cannot,
    // and nothing is shown.
    let control = format!(r"\\.\pipe\af-link-remote-control-{}", std::process::id());
    let listener = PipeListenerOptions::new()
        .path(control.as_str())
        .accept_remote(true)
        .create_duplex::<pipe_mode::Bytes>()
        .unwrap_or_else(|error| panic!("control: {error}"));
    std::thread::spawn(move || {
        let _ = listener.accept();
    });
    let reached = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(control.replacen(r"\\.\", r"\\localhost\", 1))
        .is_ok();
    if !tried::tried(reached, "a pipe through this computer's file sharing") {
        return;
    }
    let dir = folder("remote");
    let server = echo(&dir);
    let remote = server
        .record()
        .endpoint
        .replacen(r"\\.\", r"\\localhost\", 1);
    let opened = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(&remote);
    assert!(opened.is_err(), "a remote client got in: {remote}");
    drop(server);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_greeting_longer_than_one_is_closed_at_once_and_told() {
    // SR5: a greeting is a token's line; 1 KiB with no end is none, closed
    // well before the greeting's limit.
    let dir = folder("long-greeting");
    let limits = Limits {
        greeting: Duration::from_secs(30),
        ..Limits::default()
    };
    let (server, seen) = told(&dir, limits);
    let mut long = raw(&server);
    let _ = long.write_all(&[b'a'; 2048]);
    assert!(
        closed_within(long, Duration::from_secs(3)),
        "closed at once"
    );
    assert_eq!(until_told(&seen, 1), [Event::WrongToken]);
    drop(server);
    let _ = std::fs::remove_dir_all(&dir);
}
