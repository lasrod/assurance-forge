//! The window: made, held open while changes are not saved, and the macOS menu.

use crate::{Desktop, guard, network};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use tauri::Manager;
use tauri::menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem, Submenu};

/// The event the page hears when the window is to close with changes that
/// are not saved: it says it heard (`close_heard`), asks, and answers with
/// `quit` or not at all.
pub const CLOSE_REQUESTED: &str = "af-close-requested";

/// Whether the page heard the last close of the window that was held for
/// it. A page that has stopped (an error took it down, or it is reloading)
/// hears nothing, and would hold the window open for good: the next close
/// is then not held.
#[derive(Debug, Default)]
pub struct CloseHold {
    unheard: AtomicBool,
}

impl CloseHold {
    /// Whether to hold a close of the window, which has changes that are
    /// not saved when `modified`, for the page to ask about first (S9).
    pub fn hold(&self, modified: bool) -> bool {
        modified && !self.unheard.swap(true, Ordering::SeqCst)
    }

    /// The page heard the close held for it.
    pub fn heard(&self) {
        self.unheard.store(false, Ordering::SeqCst);
    }
}

/// Whether a close of the window is held for the page to decide (S9, RR8):
/// every close, but with the core poisoned. The page asks about changes not
/// saved, to the case or to the review's report, from the history read
/// after the commands on their way (`guardSettled` in `App.tsx`), and closes
/// at once when there are none. Neither the lock nor the case is read here:
/// an edit the main thread has queued may not hold the lock yet (P4), and
/// one the page has sent may not have arrived; the page knows both. The
/// main thread never waits for a command or an agent's call to close.
pub fn close_wants_asking(state: &Mutex<Desktop>) -> bool {
    !state.is_poisoned()
}

/// The window's end: the recovery copy goes if the user chose it (R3).
/// With the core poisoned, nothing is done: the copy kept before the panic
/// stays, offered when the file is next opened (#1154).
pub fn window_destroyed(state: &Mutex<Desktop>) {
    if let Ok(mut desktop) = state.lock() {
        desktop.end();
    }
}

/// The id of the application's own Quit item (macOS).
pub(crate) const QUIT_ITEM: &str = "af-quit";

/// The application's menu on macOS: Tauri's default, but for Quit, which is
/// the application's own item. The system's Quit ends the process with no
/// close of the window, so changes that are not saved would be lost without
/// asking; this one closes the window as its close button does (S9).
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub(crate) fn macos_menu<R: tauri::Runtime>(app: &tauri::AppHandle<R>) -> tauri::Result<Menu<R>> {
    let name = app.package_info().name.clone();
    let quit = MenuItem::with_id(
        app,
        QUIT_ITEM,
        format!("Quit {name}"),
        true,
        Some("CmdOrCtrl+Q"),
    )?;
    let application = Submenu::with_items(
        app,
        name,
        true,
        &[
            &PredefinedMenuItem::about(app, None, None)?,
            &PredefinedMenuItem::separator(app)?,
            &PredefinedMenuItem::services(app, None)?,
            &PredefinedMenuItem::separator(app)?,
            &PredefinedMenuItem::hide(app, None)?,
            &PredefinedMenuItem::hide_others(app, None)?,
            &PredefinedMenuItem::separator(app)?,
            &quit,
        ],
    )?;
    let edit = Submenu::with_items(
        app,
        "Edit",
        true,
        &[
            &PredefinedMenuItem::undo(app, None)?,
            &PredefinedMenuItem::redo(app, None)?,
            &PredefinedMenuItem::separator(app)?,
            &PredefinedMenuItem::cut(app, None)?,
            &PredefinedMenuItem::copy(app, None)?,
            &PredefinedMenuItem::paste(app, None)?,
            &PredefinedMenuItem::select_all(app, None)?,
        ],
    )?;
    let view = Submenu::with_items(
        app,
        "View",
        true,
        &[&PredefinedMenuItem::fullscreen(app, None)?],
    )?;
    let window = Submenu::with_items(
        app,
        "Window",
        true,
        &[
            &PredefinedMenuItem::minimize(app, None)?,
            &PredefinedMenuItem::maximize(app, None)?,
            &PredefinedMenuItem::separator(app)?,
            &PredefinedMenuItem::close_window(app, None)?,
        ],
    )?;
    Menu::with_items(app, &[&application, &edit, &view, &window])
}

/// The application's own Quit: closes the window, which asks first about
/// changes that are not saved, and the application ends with it.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub(crate) fn on_menu<R: tauri::Runtime>(app: &tauri::AppHandle<R>, event: &MenuEvent) {
    if event.id() == QUIT_ITEM {
        match app.get_webview_window("main") {
            Some(window) => {
                let _ = window.close();
            }
            None => app.exit(0),
        }
    }
}

/// Builds the main window as the configuration describes it (`create` is
/// off there), its webview kept on the application's own page: a
/// navigation elsewhere and every new window refused and logged, nothing
/// opened (`guard`, #1081, CS11), and no connection made beyond the
/// computer (`network`, #1225).
pub(crate) fn main_window(app: &tauri::App) -> tauri::Result<()> {
    let Some(config) = app
        .config()
        .app
        .windows
        .iter()
        .find(|window| window.label == "main")
        .cloned()
    else {
        return Err(tauri::Error::WindowNotFound);
    };
    let development = tauri::is_dev()
        .then(|| app.config().build.dev_url.clone())
        .flatten();
    let own = guard::own_page(development.as_ref(), config.use_https_scheme);
    let mut window = tauri::WebviewWindowBuilder::from_config(app.handle(), &config)?;
    // A build that loads the development server needs its host.
    if cfg!(windows) && !tauri::is_dev() {
        window = window.additional_browser_args(network::WEBVIEW_ARGUMENTS);
        let local_data = app.path().app_local_data_dir()?;
        window = window.data_directory(network::profile(&local_data));
    }
    window
        .on_navigation(move |url| {
            let allowed = own.as_ref().is_some_and(|own| guard::allowed(url, own));
            if !allowed {
                eprintln!("{}", guard::refused_line("navigation", url));
            }
            allowed
        })
        .on_new_window(|url, _| {
            eprintln!("{}", guard::refused_line("window", &url));
            tauri::webview::NewWindowResponse::Deny
        })
        .build()?;
    Ok(())
}
