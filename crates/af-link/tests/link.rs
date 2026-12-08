//! The link (milestone 5, step 2, DL1 to DL4), over a real pipe or socket:
//! a call answered with the token, a wrong token or another instance not,
//! records that no longer answer removed, several applications told apart.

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
