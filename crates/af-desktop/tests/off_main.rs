//! The page's commands run off the main thread, one at a time, in the order
//! they arrive (RS4, P4): checked through Tauri's own dispatch, on its mock
//! runtime, with `off_main_thread` as the application installs it.

use std::sync::Mutex;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::Duration;

use af_desktop::off_main::off_main_thread;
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
        .invoke_handler(off_main_thread(tauri::generate_handler![
            here,
            held,
            close_heard,
            record,
            boom
        ]))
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
