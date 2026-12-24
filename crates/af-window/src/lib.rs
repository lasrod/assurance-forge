//! The window of each desktop program of Assurance Forge (`af-desktop`,
//! `af-connect-app`): its webview is kept on the program's own page
//! ([`guard`], #1081, CS11) and makes no connection beyond the computer
//! ([`network`], #1225).

pub mod guard;
pub mod network;

use tauri::Manager as _;

/// Builds the window `main` as the configuration describes it (`create` is
/// off there), its webview kept on the program's own page: a navigation
/// elsewhere and every new window refused and logged as `program`'s, nothing
/// opened, and no connection made beyond the computer.
pub fn main_window(app: &tauri::App, program: &'static str) -> tauri::Result<()> {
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
                eprintln!("{}", guard::refused_line(program, "navigation", url));
            }
            allowed
        })
        .on_new_window(move |url, _| {
            eprintln!("{}", guard::refused_line(program, "window", &url));
            tauri::webview::NewWindowResponse::Deny
        })
        .build()?;
    Ok(())
}
