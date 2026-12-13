//! The page's commands run off the main thread, one at a time, in the order
//! they arrive (RS4, P4): checked through Tauri's own dispatch, on its mock
//! runtime, with `off_main_thread` as the application installs it.

use std::sync::Mutex;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::Duration;

use af_desktop::off_main::off_main_thread;
use af_desktop::security_log::{self, SecurityLog};
use tauri::ipc::{CallbackFn, InvokeBody, InvokeResponse};
use tauri::test::{INVOKE_KEY, MockRuntime, mock_builder, mock_context, noop_assets};
use tauri::webview::InvokeRequest;
use tauri::{Manager as _, State, WebviewWindow, WebviewWindowBuilder};

fn thread() -> String {
    std::thread::current()
        .name()
        .unwrap_or("unnamed")
        .to_owned()
}

/// The thread it ran on.
#[tauri::command]
fn here() -> String {
    thread()
}

/// What holds `held` until the test lets it go.
struct Gate(Mutex<Receiver<()>>);

/// A long core call: runs until the test lets it go, then answers the
/// thread it ran on.
#[tauri::command]
fn held(gate: State<'_, Gate>) -> String {
    let _ = gate.0.lock().unwrap().recv();
    thread()
}

/// One of `ON_MAIN`: the thread it ran on.
#[tauri::command]
fn close_heard() -> String {
    thread()
}

#[tauri::command]
fn record(n: u32, seen: State<'_, Mutex<Vec<u32>>>) {
    seen.lock().unwrap().push(n);
}

#[tauri::command]
fn boom() {
    panic!("a command that fails");
}

/// The mock application with the commands, and the sender that lets `held`
/// go.
fn window() -> (
    tauri::App<MockRuntime>,
    WebviewWindow<MockRuntime>,
    Sender<()>,
) {
    window_logging(SecurityLog::default())
}

/// [`window`], a command that panics written to `log`.
fn window_logging(
    log: SecurityLog,
) -> (
    tauri::App<MockRuntime>,
    WebviewWindow<MockRuntime>,
    Sender<()>,
) {
    let (open, gate) = channel();
    // Should a command run where it arrives, `held` would hold the test for
    // good: let it go after a while, so that the test fails instead.
    let late = open.clone();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_secs(10));
        let _ = late.send(());
    });
    let app = mock_builder()
        .manage(Mutex::new(Vec::<u32>::new()))
        .manage(Gate(Mutex::new(gate)))
        .invoke_handler(off_main_thread(
            tauri::generate_handler![here, held, close_heard, record, boom],
            log,
        ))
        .build(mock_context(noop_assets()))
        .expect("the mock application builds");
    let window = WebviewWindowBuilder::new(&app, "main", Default::default())
        .build()
        .expect("the mock window opens");
    (app, window, open)
}

type Answer = Result<serde_json::Value, serde_json::Value>;

/// Sends `command` with `args` as the page does, and returns at once: the
/// answer comes on the receiver.
fn send(
    window: &WebviewWindow<MockRuntime>,
    command: &str,
    args: serde_json::Value,
) -> Receiver<Answer> {
    let (answer, answered) = channel();
    window.as_ref().clone().on_message(
        InvokeRequest {
            cmd: command.into(),
            callback: CallbackFn(0),
            error: CallbackFn(1),
            // The page's own address: `http://tauri.localhost` on Windows,
            // `tauri://localhost` on macOS and Linux, which Tauri's ACL
            // checks the request against.
            url: window.url().unwrap(),
            body: InvokeBody::Json(args),
            headers: Default::default(),
            invoke_key: INVOKE_KEY.to_string(),
        },
        Box::new(move |_, _, response, _, _| {
            let _ = answer.send(match response {
                InvokeResponse::Ok(body) => Ok(body.deserialize().unwrap()),
                InvokeResponse::Err(error) => Err(error.0),
            });
        }),
    );
    answered
}

fn wait(answered: &Receiver<Answer>) -> Answer {
    answered
        .recv_timeout(Duration::from_secs(20))
        .expect("an answer")
}

#[test]
fn a_command_runs_on_the_commands_thread_and_close_heard_where_it_arrives() {
    let (_app, window, _open) = window();
    let answer = wait(&send(&window, "here", serde_json::json!({})));
    assert_eq!(answer, Ok(serde_json::json!("af-commands")));
    let answer = wait(&send(&window, "close_heard", serde_json::json!({})));
    assert_eq!(answer, Ok(serde_json::json!(thread())));
}

#[test]
fn a_long_call_holds_neither_the_thread_it_came_on_nor_close_heard() {
    let (_app, window, open) = window();
    // `send` returns while `held` runs: the thread the page's commands
    // arrive on, the main thread, is free for the window.
    let long = send(&window, "held", serde_json::json!({}));
    let heard = wait(&send(&window, "close_heard", serde_json::json!({})));
    assert_eq!(heard, Ok(serde_json::json!(thread())));
    assert!(long.try_recv().is_err(), "the long call is still running");
    open.send(()).unwrap();
    assert_eq!(wait(&long), Ok(serde_json::json!("af-commands")));
}

#[test]
fn commands_are_answered_in_the_order_they_arrived() {
    let (app, window, open) = window();
    // A long call first, so the rest queue behind it, as behind a long
    // core call; they must still run in the order the page sent them.
    let long = send(&window, "held", serde_json::json!({}));
    let sent: Vec<_> = (0..100)
        .map(|n| send(&window, "record", serde_json::json!({ "n": n })))
        .collect();
    open.send(()).unwrap();
    assert!(wait(&long).is_ok());
    for answered in &sent {
        assert!(wait(answered).is_ok());
    }
    let seen = app.state::<Mutex<Vec<u32>>>();
    assert_eq!(*seen.lock().unwrap(), (0..100).collect::<Vec<_>>());
}

#[test]
fn an_unknown_command_and_a_panic_are_refused_and_the_thread_goes_on() {
    let (_app, window, _open) = window();
    let answer = wait(&send(&window, "nope", serde_json::json!({})));
    assert_eq!(answer, Err(serde_json::json!("Command nope not found")));
    let answer = wait(&send(&window, "boom", serde_json::json!({})));
    assert_eq!(answer, Err(serde_json::json!("core-poisoned")));
    let answer = wait(&send(&window, "here", serde_json::json!({})));
    assert_eq!(answer, Ok(serde_json::json!("af-commands")));
}

#[test]
fn a_command_that_panics_leaves_one_entry_in_the_security_log() {
    // ASVS V16.3.4 (#920): the command by its name, where the panic began
    // and its message, which the code wrote; nothing else.
    let dir = std::env::temp_dir().join(format!("af-desktop-log-panic-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let log = SecurityLog::default();
    log.keep_in(dir.clone());
    let (_app, window, _open) = window_logging(log);
    let answer = wait(&send(&window, "boom", serde_json::json!({})));
    assert_eq!(answer, Err(serde_json::json!("core-poisoned")));
    let answer = wait(&send(&window, "here", serde_json::json!({})));
    assert_eq!(answer, Ok(serde_json::json!("af-commands")));
    let text = std::fs::read_to_string(dir.join(security_log::FILE)).unwrap_or_default();
    let _ = std::fs::remove_dir_all(&dir);
    let lines: Vec<serde_json::Value> = text
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    assert_eq!(lines.len(), 1, "{text}");
    let entry = &lines[0];
    assert_eq!(entry["code"], security_log::codes::PANICKED);
    assert_eq!(entry["command"], "boom");
    assert_eq!(entry["panic"], "a command that fails");
    let at = entry["at"].as_str().unwrap_or_default();
    assert!(at.contains("off_main.rs:"), "{at}");
    assert!(
        entry["time"]
            .as_str()
            .is_some_and(|time| time.ends_with('Z'))
    );
}
