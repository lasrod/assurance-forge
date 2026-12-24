//! `af-connect-app [--smoke | --disconnect]`: see the crate's documentation.

// A release build is a windowed application, with no console of its own.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

// As in af-desktop (SD15): a release build that would load its page from the
// development server's address is not built.
#[cfg(all(not(debug_assertions), dev))]
compile_error!(
    "a release build of af-connect-app needs `--features custom-protocol`: without it the window loads the development server instead of the built page"
);

fn main() {
    // The uninstaller's: no window.
    if std::env::args().skip(1).any(|arg| arg == "--disconnect") {
        std::process::exit(af_connect::shell::disconnect_all(
            af_connect::shell::server(None).as_ref(),
        ));
    }
    let smoke = std::env::args().skip(1).any(|arg| arg == "--smoke");
    std::process::exit(af_connect_app::run(smoke));
}
