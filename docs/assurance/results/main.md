# Test results: the development version

<!-- Made by `cargo xtask results` from docs/assurance/checks.toml and docs/assurance/results.json. Do not edit. -->

What was checked of Assurance Forge, and what came out, for a reader of its security case. All of it is of the development version at commit [934f3e7c](https://github.com/lasrod/assurance-forge/commit/934f3e7ca73bb1989068c2f43c9e0ab4cb75e253).

The checks run automatically on GitHub. A result is copied here only when GitHub says that the check ran and passed.

## The core builds for a platform that has no files and no network

**Passed** on 25 December 2026.

**What was checked.** The core is the part of Assurance Forge that holds a safety case and changes it. Every part of it was built for WebAssembly without an operating system, a platform that offers no files, network, threads or clock.

**What this does not show.** A build alone does not rule out a call that would only fail when the program runs. The check that each part uses only what the architecture allows looks for such calls.

**To look closer.** The run on GitHub: [Rust (fmt, clippy, test, wasm)](https://github.com/lasrod/assurance-forge/actions/runs/51764371596/job/160026952348). What does the checking: [.github/workflows/ci.yml](https://github.com/lasrod/assurance-forge/blob/934f3e7ca73bb1989068c2f43c9e0ab4cb75e253/.github/workflows/ci.yml).

## Each part of the program uses only what the architecture allows it

**Passed** on 25 December 2026.

**What was checked.** The architecture lists, for each part of the program, which other parts and which outside libraries it may use, and which parts may not reach files, the network, threads or the clock. The source code of every part was read and compared with that list.

**What this does not show.** It reads the project's own source code. What a library does inside is not read.

**To look closer.** The run on GitHub: [Rust (fmt, clippy, test, wasm)](https://github.com/lasrod/assurance-forge/actions/runs/51764371596/job/160026952348). What does the checking: [crates/xtask/tests/architecture.rs](https://github.com/lasrod/assurance-forge/blob/934f3e7ca73bb1989068c2f43c9e0ab4cb75e253/crates/xtask/tests/architecture.rs).

## The project's own code has no unsafe Rust

**Passed** on 25 December 2026.

**What was checked.** Rust lets a programmer switch off some of its memory safety in code marked unsafe. The project forbids that, and the compiler refuses any part that has such code. Every part of the program was compiled with this rule, and each was checked to be under it.

**What this does not show.** It covers the project's own code. Libraries the program uses may have unsafe code.

**To look closer.** The run on GitHub: [Rust (fmt, clippy, test, wasm)](https://github.com/lasrod/assurance-forge/actions/runs/51764371596/job/160026952348), [Desktop (Windows build and smoke test)](https://github.com/lasrod/assurance-forge/actions/runs/51764371596/job/160026952342). What does the checking: [Cargo.toml](https://github.com/lasrod/assurance-forge/blob/934f3e7ca73bb1989068c2f43c9e0ab4cb75e253/Cargo.toml).

## The page in the desktop application is given only the basic permissions

**Passed** on 25 December 2026.

**What was checked.** The desktop application shows its interface as a page inside a window. The framework it is built on, Tauri, gives that page only the permissions the application lists. The list was checked to hold Tauri's basic set, core:default, and nothing more, for the main window alone and for no page from the internet. The check was also given lists that break each of these rules, and refused every one.

**What this does not show.** It does not cover the application's own commands, which need no permission from this list.

**To look closer.** The run on GitHub: [Desktop configuration (CSP, capabilities)](https://github.com/lasrod/assurance-forge/actions/runs/51764371494/job/160026734178). What does the checking: [.github/scripts/check_tauri_config.py](https://github.com/lasrod/assurance-forge/blob/934f3e7ca73bb1989068c2f43c9e0ab4cb75e253/.github/scripts/check_tauri_config.py).

## The project's own code opens no network connection

**Passed** on 25 December 2026.

**What was checked.** The source code of every part of the program was searched for the usual ways to open a connection to another computer, send it data or look up its address. None was found.

**What this does not show.** The search is by name, so an unusual way could be missed. It reads the project's own source code, not what a library or the system's web view does.

**To look closer.** The run on GitHub: [Rust (fmt, clippy, test, wasm)](https://github.com/lasrod/assurance-forge/actions/runs/51764371596/job/160026952348). What does the checking: [crates/xtask/tests/network.rs](https://github.com/lasrod/assurance-forge/blob/934f3e7ca73bb1989068c2f43c9e0ab4cb75e253/crates/xtask/tests/network.rs).

## No library for web requests is used, but for the one Tauri brings

**Passed** on 25 December 2026.

**What was checked.** The list of all the libraries the program is built from was compared with the project's list of forbidden ones, which has the common libraries for making web requests. One of them, reqwest, is allowed only as a part of Tauri, the framework of the desktop application.

**What this does not show.** It finds the forbidden libraries by name. It does not show that Tauri makes no web request with the one it brings.

**To look closer.** The run on GitHub: [Rust dependencies (cargo-deny)](https://github.com/lasrod/assurance-forge/actions/runs/51764371494/job/160026734572). What does the checking: [deny.toml](https://github.com/lasrod/assurance-forge/blob/934f3e7ca73bb1989068c2f43c9e0ab4cb75e253/deny.toml).

## On Windows, the desktop application's web view connected to nothing outside the computer

**Passed** on 25 December 2026.

**What was checked.** The desktop application was built as it is for a release, started on Windows and left open for 90 seconds, while the web view it shows its interface in recorded every connection it made. All of them were to the computer itself.

**What this does not show.** It was one run of 90 seconds, on Windows, showing a test page, with nobody using the application. It says nothing of macOS or Linux.

**To look closer.** The run on GitHub: [Desktop (Windows build and smoke test)](https://github.com/lasrod/assurance-forge/actions/runs/51764371596/job/160026952342). What does the checking: [crates/af-desktop/packaging/network-check.mjs](https://github.com/lasrod/assurance-forge/blob/934f3e7ca73bb1989068c2f43c9e0ab4cb75e253/crates/af-desktop/packaging/network-check.mjs).

GitHub keeps the full log of a run for 90 days. This page stays.
