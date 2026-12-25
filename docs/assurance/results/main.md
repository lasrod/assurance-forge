# Test results: the development version

<!-- Made by `cargo xtask results` from docs/assurance/checks.toml and docs/assurance/results.json. Do not edit. -->

What was checked of Assurance Forge, and what came out, for a reader of its security case.

| | |
|---|---|
| What was tested | Assurance Forge, the development version, at commit [f1e2d24b](https://github.com/lasrod/assurance-forge/commit/f1e2d24bde1fc83e3edb8100ec4d0780e7d7c6d5) |
| Report | main-f1e2d24b, made on 25 December 2026 |
| Results in this report | 7, all passed |
| All the automatic checks of this commit, but those of pull requests | 39 passed, none failed, 4 not needed and skipped |
| Who did the testing | The project itself, automatically, on GitHub's computers. No independent tester took part |

The results are of this commit alone, and say nothing of a later version. A result is copied here only when GitHub says that the check ran and passed. The report holds checks the security case cites, and may leave some of them out.

## The core builds for a platform that has no files and no network

**Passed** on 25 December 2026, on Linux.

**What was checked.** The core is the part of Assurance Forge that holds a safety case and changes it. All of it was built for WebAssembly without an operating system, a platform that offers no files, network, threads or clock.

**What counts as a pass.** The build ends without an error.

**What this does not show.** A build alone does not rule out a call that would only fail when the program runs. The check that each part uses only what the architecture allows looks for such calls.

**To look closer.** The run on GitHub: [Rust (fmt, clippy, test, wasm)](https://github.com/lasrod/assurance-forge/actions/runs/51772323624/job/160052505870). What does the checking: [.github/workflows/ci.yml](https://github.com/lasrod/assurance-forge/blob/f1e2d24bde1fc83e3edb8100ec4d0780e7d7c6d5/.github/workflows/ci.yml).

## The parts of the program keep to the boundaries the architecture sets

**Passed** on 25 December 2026, on Linux.

**What was checked.** The architecture lists which of the program's other parts each part may use. Each part was compared with that list. For the parts of the core, the outside libraries they use were compared with a list too, and their source code was read for any use of files, the network, threads or the clock.

**What counts as a pass.** No part uses another that its list does not allow, and no part of the core uses a library that is not on its list, or files, the network, threads or the clock.

**What this does not show.** Which outside libraries the parts around the core use is not checked, and what a library does inside is not read.

**To look closer.** The run on GitHub: [Rust (fmt, clippy, test, wasm)](https://github.com/lasrod/assurance-forge/actions/runs/51772323624/job/160052505870). What does the checking: [crates/xtask/tests/architecture.rs](https://github.com/lasrod/assurance-forge/blob/f1e2d24bde1fc83e3edb8100ec4d0780e7d7c6d5/crates/xtask/tests/architecture.rs).

## The project's own Rust code has no unsafe code

**Passed** on 25 December 2026, on Linux, Windows and macOS.

**What was checked.** Rust lets a programmer switch off some of its memory safety in code marked unsafe. The project forbids that, so the compiler refuses any part that has such code. Every part of the program was compiled under this rule, on each system it is made for, and each part was checked to be under it.

**What counts as a pass.** Every part is under the rule, and every part compiles.

**What this does not show.** It covers the project's own code. Libraries the program uses may have unsafe code.

**To look closer.** The run on GitHub: [Rust (fmt, clippy, test, wasm)](https://github.com/lasrod/assurance-forge/actions/runs/51772323624/job/160052505870), [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/51772323624/job/160052505933), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/51772323624/job/160052505899). What does the checking: [Cargo.toml](https://github.com/lasrod/assurance-forge/blob/f1e2d24bde1fc83e3edb8100ec4d0780e7d7c6d5/Cargo.toml).

## The page in the desktop application is given only the basic permissions

**Passed** on 25 December 2026, on Linux.

**What was checked.** The desktop application shows its interface as a page inside a window. The framework it is built on, Tauri, gives that page only the permissions the application lists. That list was read. The check itself was also tried on lists that break each of its rules.

**What counts as a pass.** The list holds Tauri's basic set, core:default, and nothing more, for the main window alone and for no page from the internet; and every list that breaks a rule is refused.

**What this does not show.** It does not cover the application's own commands, which need no permission from this list.

**To look closer.** The run on GitHub: [Desktop configuration (CSP, capabilities)](https://github.com/lasrod/assurance-forge/actions/runs/51772323657/job/160052398228). What does the checking: [.github/scripts/check_tauri_config.py](https://github.com/lasrod/assurance-forge/blob/f1e2d24bde1fc83e3edb8100ec4d0780e7d7c6d5/.github/scripts/check_tauri_config.py).

## The project's own Rust code opens no network connection

**Passed** on 25 December 2026, on Linux.

**What was checked.** The Rust source code of every part of the program was searched, by name, for the usual ways to open a connection to another computer, send it data or look up its address.

**What counts as a pass.** None of them is found.

**What this does not show.** The search is by name, so an unusual way could be missed. The interface's own code, which is not Rust, is not searched, nor is what a library or the system's web view does.

**To look closer.** The run on GitHub: [Rust (fmt, clippy, test, wasm)](https://github.com/lasrod/assurance-forge/actions/runs/51772323624/job/160052505870). What does the checking: [crates/xtask/tests/network.rs](https://github.com/lasrod/assurance-forge/blob/f1e2d24bde1fc83e3edb8100ec4d0780e7d7c6d5/crates/xtask/tests/network.rs).

## No common Rust library for web requests is used, but for the ones Tauri brings

**Passed** on 25 December 2026, on Linux.

**What was checked.** The list of all the Rust libraries the program is built from was compared with the project's list of forbidden ones, which has the common libraries for making web requests.

**What counts as a pass.** None of them is used, but for reqwest, only as a part of Tauri, the framework of the desktop application, and hyper, which comes with it.

**What this does not show.** It finds the forbidden libraries by name, so one that is not on the list is not found, and libraries for WebSocket connections are not on it. The interface's libraries, which are not Rust, are not looked at. It does not show that Tauri makes no web request.

**To look closer.** The run on GitHub: [Rust dependencies (cargo-deny)](https://github.com/lasrod/assurance-forge/actions/runs/51772323657/job/160052398303). What does the checking: [deny.toml](https://github.com/lasrod/assurance-forge/blob/f1e2d24bde1fc83e3edb8100ec4d0780e7d7c6d5/deny.toml).

## On Windows, the desktop application's web view connected to nothing outside the computer

**Passed** on 25 December 2026, on Windows.

**What was checked.** The desktop application was built as it is for a release, started on Windows and left open for 90 seconds, while the web view it shows its interface in kept a log of its network use.

**What counts as a pass.** The log covers at least nine tenths of that time, and shows no connection and no data sent to another computer, and no search for another computer's address.

**What this does not show.** It was one run of 90 seconds, on Windows, showing a test page, with nobody using the application. It says nothing of macOS or Linux.

**To look closer.** The run on GitHub: [Desktop (Windows build and smoke test)](https://github.com/lasrod/assurance-forge/actions/runs/51772323624/job/160052505800). What does the checking: [crates/af-desktop/packaging/network-check.mjs](https://github.com/lasrod/assurance-forge/blob/f1e2d24bde1fc83e3edb8100ec4d0780e7d7c6d5/crates/af-desktop/packaging/network-check.mjs).

---

End of the report. GitHub keeps the full log of a run for 90 days. This page stays.
