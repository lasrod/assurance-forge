//! A panic outside `catch` goes to the shell's `set_uncaught`, once; one
//! inside it does not; one the shell did not record is still written on
//! standard error, its place and kept message as one line (V16.3.4, #920).
//! A test binary of its own: the hook and what hears it are the process's.

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use af_link::panics::{Caught, catch, set_uncaught};

static HEARD: Mutex<Vec<Caught>> = Mutex::new(Vec::new());
/// Whether what hears answers that it recorded.
static RECORDS: AtomicBool = AtomicBool::new(true);

/// Set in the child process `a_panic_not_recorded_is_written_on_standard_error`
/// starts.
const CHILD: &str = "AF_LINK_UNCAUGHT_CHILD";

fn hear() {
    set_uncaught(|caught| {
        HEARD.lock().unwrap().push(caught.clone());
        RECORDS.load(Ordering::SeqCst)
    });
}

#[test]
fn a_panic_outside_catch_is_heard_once_and_one_inside_is_not() {
    if std::env::var_os(CHILD).is_some() {
        return;
    }
    hear();
    let caught = catch(|| -> u32 { panic!("inside") }).unwrap_err();
    assert_eq!(caught.message.as_deref(), Some("inside"));
    let ended = std::thread::spawn(|| panic!("a thread of its own")).join();
    assert!(ended.is_err());
    let text = String::from("what the case says");
    let ended = std::thread::spawn(move || panic!("{text}")).join();
    assert!(ended.is_err());
    let heard = HEARD.lock().unwrap().clone();
    assert_eq!(heard.len(), 2, "{heard:?}");
    assert_eq!(heard[0].message.as_deref(), Some("a thread of its own"));
    assert!(
        heard[0]
            .at
            .as_deref()
            .is_some_and(|at| at.contains("uncaught.rs:")),
        "{heard:?}"
    );
    assert_eq!(heard[1].message, None);
}

/// Run by the test below in a process of its own, so that its standard
/// error can be read: a panic that what hears could not record.
#[test]
fn child_a_panic_not_recorded() {
    if std::env::var_os(CHILD).is_none() {
        return;
    }
    RECORDS.store(false, Ordering::SeqCst);
    hear();
    let ended = std::thread::spawn(|| panic!("a panic nobody kept")).join();
    assert!(ended.is_err());
}

#[test]
fn a_panic_not_recorded_is_written_on_standard_error() {
    if std::env::var_os(CHILD).is_some() {
        return;
    }
    let exe = std::env::current_exe().unwrap();
    let ran = std::process::Command::new(exe)
        .args([
            "--exact",
            "child_a_panic_not_recorded",
            "--nocapture",
            "--test-threads=1",
        ])
        .env(CHILD, "1")
        .output()
        .unwrap();
    assert!(ran.status.success(), "{ran:?}");
    let stderr = String::from_utf8_lossy(&ran.stderr);
    let line = stderr
        .lines()
        .find(|line| line.starts_with("panicked at \""))
        .unwrap_or_else(|| panic!("no line: {stderr}"));
    assert!(line.contains("uncaught.rs:"), "{line}");
    assert!(line.ends_with(": \"a panic nobody kept\""), "{line}");
}
