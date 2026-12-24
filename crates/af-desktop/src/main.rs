//! `af-desktop [--smoke] [FILE]`, or `--disconnect`: see the crate's documentation.

// A release build is a windowed application, with no console of its own; its
// log still reaches a parent that captures standard error.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

// A release build without Tauri's `custom-protocol` would load its page from
// the development server's address, with no Content Security Policy, and run
// whatever answers there with the shell's commands: it is not built (SD15).
// `dev` is tauri-build's, and says what was built into Tauri, however the
// feature came: this crate's own, or the Tauri CLI's when it makes a package.
#[cfg(all(not(debug_assertions), dev))]
compile_error!(
    "a release build of af-desktop needs `--features custom-protocol`: without it the window loads the development server instead of the built interface"
);

fn main() {
    // The uninstaller's (#1621): af-mcp taken out of the AI tools, no window.
    if std::env::args().skip(1).any(|arg| arg == "--disconnect") {
        std::process::exit(af_connect::shell::disconnect_all(
            af_connect::shell::server(None).as_ref(),
        ));
    }
    let args = af_desktop::Args::parse(std::env::args().skip(1));
    std::process::exit(af_desktop::run(args));
}
