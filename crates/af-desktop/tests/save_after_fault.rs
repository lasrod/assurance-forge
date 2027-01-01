//! After a fault that stopped a page's command while it held the case, the
//! user's own Save writes nothing: the real `save` and `save_as`, called
//! through Tauri's dispatch as the page calls them, on its mock runtime.

use af_api::contract::{EditResult, TextField};
use af_desktop::off_main::off_main_thread;
use af_desktop::security_log::SecurityLog;
use af_desktop::{Args, Desktop, save_commands};
use serde_json::{Value, json};
use std::sync::mpsc::channel;
use std::sync::{Mutex, PoisonError};
use std::time::Duration;
use tauri::ipc::{CallbackFn, Invoke, InvokeBody, InvokeResponse};
use tauri::test::{INVOKE_KEY, MockRuntime, mock_builder, mock_context, noop_assets};
use tauri::webview::InvokeRequest;
use tauri::{Manager as _, State};

/// The user's edit of G3, not saved.
fn change(desktop: &mut Desktop, statement: &str) {
    assert!(matches!(
        (desktop.core_mut()).set_text("G3", TextField::Statement, statement),
        EditResult::Applied { .. }
    ));
}

/// A page's command stopped by a fault after it changed the case, its lock
/// still held.
#[tauri::command]
fn stopped_halfway(state: State<'_, Mutex<Desktop>>) {
    let mut desktop = state.lock().unwrap_or_else(|_| panic!("setup"));
    change(&mut desktop, "Half of a change.");
    panic!("a page command that fails");
}

/// What the page is answered when it calls `command` with `args`.
fn answered(
    window: &tauri::WebviewWindow<MockRuntime>,
    command: &str,
    args: Value,
) -> Result<Value, Value> {
    let (answer, came) = channel();
    window.as_ref().clone().on_message(
        InvokeRequest {
            cmd: command.into(),
            callback: CallbackFn(0),
            error: CallbackFn(1),
            url: window.url().unwrap_or_else(|error| panic!("{error}")),
            body: InvokeBody::Json(args),
            headers: tauri::http::HeaderMap::default(),
            invoke_key: INVOKE_KEY.to_string(),
        },
        Box::new(move |_, _, response, _, _| {
            let _ = answer.send(match response {
                InvokeResponse::Ok(body) => {
                    Ok(body.deserialize().unwrap_or_else(|error| panic!("{error}")))
                }
                InvokeResponse::Err(error) => Err(error.0),
            });
        }),
    );
    came.recv_timeout(Duration::from_secs(20))
        .unwrap_or_else(|error| panic!("{command}: {error}"))
}

#[test]
fn after_a_page_command_panicked_the_users_save_is_refused_and_the_file_is_as_it_was() {
    let directory = std::env::temp_dir().join(format!(
        "af-desktop-save-after-fault-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&directory);
    assert!(std::fs::create_dir_all(&directory).is_ok(), "setup");
    let copy = directory.join("case.sacm.xmi");
    let sample = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/sacm/prechecks.sacm.xmi"
    );
    assert!(std::fs::copy(sample, &copy).is_ok(), "setup");
    let (mut desktop, _) = Desktop::start(&Args::default());
    assert!(desktop.open_path(&copy).is_ok());
    change(&mut desktop, "Detected within 50 ms.");
    let own: fn(Invoke<MockRuntime>) -> bool = tauri::generate_handler![stopped_halfway];
    let save = save_commands();
    let app = mock_builder()
        .manage(Mutex::new(desktop))
        .invoke_handler(off_main_thread(
            move |invoke: Invoke<MockRuntime>| match invoke.message.command() {
                "stopped_halfway" => own(invoke),
                _ => save(invoke),
            },
            SecurityLog::default(),
        ))
        .build(mock_context(noop_assets()))
        .unwrap_or_else(|error| panic!("{error}"));
    let window = tauri::WebviewWindowBuilder::new(&app, "main", tauri::WebviewUrl::default())
        .build()
        .unwrap_or_else(|error| panic!("{error}"));
    let state = app.state::<Mutex<Desktop>>();
    let args = || {
        let mut desktop = state.lock().unwrap_or_else(PoisonError::into_inner);
        let core = desktop.core_mut();
        json!({
            "name": "case.sacm.xmi",
            "revision": core.revision(),
            "reviewRevision": core.review_revision(),
        })
    };

    let read = || std::fs::read_to_string(&copy).unwrap_or_else(|error| panic!("{error}"));

    // Before the fault, this Save writes the case as it was changed.
    assert!(!read().contains("Detected within 50 ms."), "setup");
    let saved = answered(&window, "save", args());
    assert_eq!(
        saved.map(|saved| saved["result"].clone()),
        Ok(json!("saved"))
    );
    let before = read();
    assert!(before.contains("Detected within 50 ms."));

    // The command stopped halfway is refused, and Save and Save As… after
    // it, and the case's file holds what it did.
    let refused = Err(json!("core-poisoned"));
    assert_eq!(answered(&window, "stopped_halfway", json!({})), refused);
    assert!(
        (state.lock().unwrap_or_else(PoisonError::into_inner)).is_modified(),
        "setup: there is a change to save"
    );
    for command in ["save", "save_as"] {
        assert_eq!(answered(&window, command, args()), refused, "{command}");
        assert_eq!(read(), before, "{command}: the file is as it was");
    }
    // Nor is anything left beside it, such as a file half written.
    let beside: Vec<_> = std::fs::read_dir(&directory)
        .unwrap_or_else(|error| panic!("{error}"))
        .map(|entry| entry.unwrap_or_else(|error| panic!("{error}")).file_name())
        .collect();
    assert_eq!(beside, ["case.sacm.xmi"]);
    let _ = std::fs::remove_dir_all(&directory);
}
