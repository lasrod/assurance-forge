//! An open's phases and its Cancel on the desktop (RS8 and RS9 of
//! `docs/roadmap/responsiveness.md`), checked through Tauri's own dispatch
//! on its mock runtime, as P4 checks the commands' thread: the open runs
//! on the commands' thread and sends each phase to the page; the page's
//! `cancel_open` runs on the main thread, not behind the open, and the open
//! refuses itself at its next phase with AF-OPEN-004, leaving nothing open.
//!
//! The commands here stand in for the application's, which are built for
//! its own runtime: each does what its namesake does, with the same
//! `Desktop`, `opening::Watch` and `opening::Cancels`, and the open can be
//! held in a phase, as a long one holds it.

use std::path::PathBuf;
use std::sync::Mutex;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::Duration;

use af_api::contract::{OpenPhase, OpenedFile};
use af_desktop::off_main::off_main_thread;
use af_desktop::opening::{Cancels, PHASE_EVENT, PhaseTold, Watch};
use af_desktop::{Args, Desktop};
use af_layout::Fonts;
use tauri::ipc::{CallbackFn, InvokeBody, InvokeResponse};
use tauri::test::{INVOKE_KEY, MockRuntime, mock_builder, mock_context, noop_assets};
use tauri::webview::InvokeRequest;
use tauri::{AppHandle, Emitter as _, Listener as _, State, WebviewWindow, WebviewWindowBuilder};

fn testdata(path: &str) -> PathBuf {
    PathBuf::from(format!(
        "{}/../../testdata/{path}",
        env!("CARGO_MANIFEST_DIR")
    ))
}

fn fonts() -> Fonts {
    let read = |path: &str| {
        std::fs::read(testdata(path)).unwrap_or_else(|error| panic!("setup: {path}: {error}"))
    };
    Fonts::new(
        read("fonts/IBMPlexSans-Regular.ttf"),
        read("fonts/IBMPlexSans-SemiBold.ttf"),
        read("fonts/AFTestSansJP-Regular.ttf"),
        read("fonts/AFTestSansJP-SemiBold.ttf"),
        read("fonts/IBMPlexMono-Regular.ttf"),
    )
    .unwrap_or_else(|error| panic!("setup: {error:?}"))
}

fn thread() -> String {
    std::thread::current()
        .name()
        .unwrap_or("unnamed")
        .to_owned()
}

/// What holds a command until the test lets it go.
struct Gate(Mutex<Receiver<()>>);

impl Gate {
    fn wait(&self) {
        let _ = self.0.lock().map(|gate| gate.recv());
    }
}

/// A long core call: runs until the test lets it go.
#[tauri::command]
fn held(gate: State<'_, Gate>) {
    gate.wait();
}

/// `open_dialog`'s open, of the file at `path` chosen, numbered `ticket`:
/// each phase sent to the page as the application sends it; held in the
/// phase `hold_in` until the test lets it go, as a long phase holds it.
#[tauri::command]
fn open(
    app: AppHandle<MockRuntime>,
    path: String,
    ticket: String,
    hold_in: Option<String>,
    desktop: State<'_, Mutex<Desktop>>,
    cancels: State<'_, Cancels>,
    gate: State<'_, Gate>,
) -> Result<OpenedFile, String> {
    let path = PathBuf::from(path);
    let name = path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned());
    let mut watch = Watch::new(Some(ticket), name, &cancels, |told: PhaseTold| {
        let phase = told.phase;
        let _ = app.emit(PHASE_EVENT, told);
        if hold_in.as_deref() == Some(phase.code()) {
            gate.wait();
        }
    });
    let mut desktop = desktop.lock().map_err(|_| "core-poisoned".to_owned())?;
    desktop.open_path_watched(&path, &mut watch)
}

/// The application's `cancel_open`: the ticket recorded, nothing more.
#[tauri::command]
fn cancel_open(ticket: String, cancels: State<'_, Cancels>) -> String {
    cancels.cancel(ticket);
    thread()
}

/// How many nodes the open case has, or `None` when nothing is open.
#[tauri::command]
fn counts(desktop: State<'_, Mutex<Desktop>>) -> Option<u32> {
    let mut desktop = desktop.lock().ok()?;
    desktop.core_mut().counts().map(|(nodes, _)| nodes)
}

/// The mock application with a desktop holding the core sample, the
/// commands, the phases the page is sent, and the sender that lets a held
/// command go.
fn window() -> (
    tauri::App<MockRuntime>,
    WebviewWindow<MockRuntime>,
    Receiver<PhaseTold>,
    Sender<()>,
) {
    let (release, gate) = channel();
    // Should a command be held where it should not, let it go after a
    // while, so that the test fails instead of hanging.
    let late = release.clone();
    std::thread::spawn(move || {
        for _ in 0..4 {
            std::thread::sleep(Duration::from_secs(10));
            let _ = late.send(());
        }
    });
    let (mut desktop, _) = Desktop::start(&Args::default());
    desktop.core_mut().set_fonts(fonts());
    // A case open before, which the user gave up by opening another.
    let before = desktop.open_path(&testdata("sacm/sacm_example_core_argument.sacm.xmi"));
    assert!(before.is_ok(), "setup: {before:?}");
    let app = mock_builder()
        .manage(Mutex::new(desktop))
        .manage(Cancels::default())
        .manage(Gate(Mutex::new(gate)))
        .invoke_handler(off_main_thread(
            tauri::generate_handler![held, open, cancel_open, counts],
            af_desktop::security_log::SecurityLog::default(),
        ))
        .build(mock_context(noop_assets()))
        .expect("the mock application builds");
    let (told, phases) = channel();
    app.listen(PHASE_EVENT, move |event| {
        if let Ok(phase) = serde_json::from_str::<serde_json::Value>(event.payload()) {
            let _ = told.send(phase_told(&phase));
        }
    });
    let window = WebviewWindowBuilder::new(&app, "main", Default::default())
        .build()
        .expect("the mock window opens");
    (app, window, phases, release)
}

/// A phase as the page reads the event's JSON.
fn phase_told(json: &serde_json::Value) -> PhaseTold {
    let phase = match json["phase"].as_str() {
        Some("AF-OPEN-001") => OpenPhase::Reading,
        Some("AF-OPEN-002") => OpenPhase::Checking,
        Some("AF-OPEN-003") => OpenPhase::LayingOut,
        other => panic!("not a phase: {other:?}"),
    };
    PhaseTold {
        ticket: json["ticket"].as_str().unwrap_or_default().to_owned(),
        phase,
        name: json["name"].as_str().map(str::to_owned),
    }
}

type Answer = Result<serde_json::Value, serde_json::Value>;

/// Sends `command` with `args` as the page does, from the page's own
/// address, and returns at once: the answer comes on the receiver.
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

fn wait<T>(answered: &Receiver<T>) -> T {
    answered
        .recv_timeout(Duration::from_secs(30))
        .expect("an answer")
}

fn sample() -> String {
    testdata("sacm/sacm_example_core_argument.sacm.xmi")
        .display()
        .to_string()
}

/// The open's answer, as `OpenResult`'s code: `opened`, or the refusal's.
fn outcome(answer: &Answer) -> String {
    let Ok(file) = answer else {
        panic!("the open failed: {answer:?}");
    };
    match file["result"]["result"].as_str() {
        Some("opened") => "opened".to_owned(),
        _ => file["result"]["code"].as_str().unwrap_or("?").to_owned(),
    }
}

fn told(ticket: &str, phase: OpenPhase) -> PhaseTold {
    PhaseTold {
        ticket: ticket.to_owned(),
        phase,
        name: Some("sacm_example_core_argument.sacm.xmi".to_owned()),
    }
}

#[test]
fn a_cancel_reaches_an_open_in_a_long_phase_which_is_refused_and_leaves_nothing_open() {
    let (_app, window, phases, release) = window();
    let opening = send(
        &window,
        "open",
        serde_json::json!({ "path": sample(), "ticket": "t1", "holdIn": "AF-OPEN-002" }),
    );
    assert_eq!(wait(&phases), told("t1", OpenPhase::Reading));
    assert_eq!(wait(&phases), told("t1", OpenPhase::Checking));
    // The open is held in its second phase on the commands' thread: the
    // Cancel is answered on the main thread meanwhile.
    let cancelled = wait(&send(
        &window,
        "cancel_open",
        serde_json::json!({ "ticket": "t1" }),
    ));
    assert_eq!(cancelled, Ok(serde_json::json!(thread())));
    assert!(opening.try_recv().is_err(), "the open is still running");
    release.send(()).unwrap();
    assert_eq!(outcome(&wait(&opening)), "AF-OPEN-004");
    // No phase after the Cancel, and nothing open: the case before was
    // given up when the open began.
    assert!(phases.recv_timeout(Duration::from_millis(200)).is_err());
    assert_eq!(
        wait(&send(&window, "counts", serde_json::json!({}))),
        Ok(serde_json::Value::Null)
    );
}

#[test]
fn a_cancel_sent_while_the_open_waits_its_turn_ends_it_after_its_first_phase() {
    let (_app, window, phases, release) = window();
    let long = send(&window, "held", serde_json::json!({}));
    let opening = send(
        &window,
        "open",
        serde_json::json!({ "path": sample(), "ticket": "t2" }),
    );
    let cancelled = wait(&send(
        &window,
        "cancel_open",
        serde_json::json!({ "ticket": "t2" }),
    ));
    assert_eq!(cancelled, Ok(serde_json::json!(thread())));
    assert!(long.try_recv().is_err(), "the long call is still running");
    release.send(()).unwrap();
    assert!(wait(&long).is_ok());
    assert_eq!(outcome(&wait(&opening)), "AF-OPEN-004");
    assert_eq!(wait(&phases), told("t2", OpenPhase::Reading));
    assert!(phases.recv_timeout(Duration::from_millis(200)).is_err());
    assert_eq!(
        wait(&send(&window, "counts", serde_json::json!({}))),
        Ok(serde_json::Value::Null)
    );
}

#[test]
fn another_opens_cancel_leaves_an_open_alone_and_its_three_phases_are_sent_in_order() {
    let (_app, window, phases, _release) = window();
    let cancelled = wait(&send(
        &window,
        "cancel_open",
        serde_json::json!({ "ticket": "t3" }),
    ));
    assert!(cancelled.is_ok());
    let opening = send(
        &window,
        "open",
        serde_json::json!({ "path": sample(), "ticket": "t4" }),
    );
    assert_eq!(outcome(&wait(&opening)), "opened");
    let sent: Vec<PhaseTold> = (0..3).map(|_| wait(&phases)).collect();
    assert_eq!(
        sent,
        [
            told("t4", OpenPhase::Reading),
            told("t4", OpenPhase::Checking),
            told("t4", OpenPhase::LayingOut)
        ]
    );
    assert_eq!(
        wait(&send(&window, "counts", serde_json::json!({}))),
        Ok(serde_json::json!(8))
    );
}
