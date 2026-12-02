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
fn the_folder_and_the_record_are_the_users_alone() {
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
    drop(server);
    let _ = std::fs::remove_dir_all(&dir);
}
