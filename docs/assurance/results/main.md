# Test results: the development version

<!-- Made by `cargo xtask results` from docs/assurance/checks.toml and docs/assurance/results/main.json. Do not edit. -->

What was checked of Assurance Forge, and what came out, for a reader of its security case.

| | |
|---|---|
| What was tested | Assurance Forge, the development version, at commit [4df59954](https://github.com/lasrod/assurance-forge/commit/4df599541bbcb87d84d05fb4db1ce2895c218d66) |
| Report | main-4df59954, made on 31 December 2026 |
| Results in this report | 180, all passed |
| All the automatic checks of this commit, but those of pull requests | 38 passed, none failed, 5 not needed and skipped |
| Who did the testing | The project itself, automatically, on GitHub's computers. No independent tester took part |

The results are of this commit alone, and say nothing of a later version. A result is copied here only when GitHub says that the check ran and passed. The report holds checks the security case cites, and may leave some of them out.

## The core builds for a platform that has no files and no network

**Passed** on 31 December 2026, on Linux.

**What was checked.** The core is the part of Assurance Forge that holds a safety case and changes it. All of it was built for WebAssembly without an operating system, a platform that offers no files, network, threads or clock.

**What counts as a pass.** The build ends without an error.

**What this does not show.** A build alone does not rule out a call that would only fail when the program runs. The check that each part uses only what the architecture allows looks for such calls.

**To look closer.** The run on GitHub: [Rust (fmt, clippy, test, wasm)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462617). What does the checking: [.github/workflows/ci.yml](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/.github/workflows/ci.yml).

## The parts of the program keep to the boundaries the architecture sets

**Passed** on 31 December 2026, on Linux.

**What was checked.** The architecture lists which of the program's other parts each part may use. Each part was compared with that list. For the parts of the core, the outside libraries they use were compared with a list too, and their source code was read for any use of files, the network, threads or the clock.

**What counts as a pass.** No part uses another that its list does not allow, and no part of the core uses a library that is not on its list, or files, the network, threads or the clock.

**What this does not show.** Which outside libraries the parts around the core use is not checked, and what a library does inside is not read.

**To look closer.** The run on GitHub: [Rust (fmt, clippy, test, wasm)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462617). What does the checking: [crates/xtask/tests/architecture.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/xtask/tests/architecture.rs).

## The project's own Rust code has no unsafe code

**Passed** on 31 December 2026, on Linux, Windows and macOS.

**What was checked.** Rust lets a programmer switch off some of its memory safety in code marked unsafe. The project forbids that, so the compiler refuses any part that has such code. Every part of the program was compiled under this rule, on each system it is made for, and each part was checked to be under it.

**What counts as a pass.** Every part is under the rule, and every part compiles.

**What this does not show.** It covers the project's own code. Libraries the program uses may have unsafe code.

**To look closer.** The run on GitHub: [Rust (fmt, clippy, test, wasm)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462617), [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [Cargo.toml](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/Cargo.toml).

## The page in the desktop application is given only the basic permissions

**Passed** on 31 December 2026, on Linux.

**What was checked.** The desktop application shows its interface as a page inside a window. The framework it is built on, Tauri, gives that page only the permissions the application lists. That list was read. The check itself was also tried on lists that break each of its rules.

**What counts as a pass.** The list holds Tauri's basic set, core:default, and nothing more, for the main window alone and for no page from the internet; and every list that breaks a rule is refused.

**What this does not show.** It does not cover the application's own commands, which need no permission from this list.

**To look closer.** The run on GitHub: [Desktop configuration (CSP, capabilities)](https://github.com/lasrod/assurance-forge/actions/runs/52936799921/job/163892852414). What does the checking: [.github/scripts/check_tauri_config.py](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/.github/scripts/check_tauri_config.py).

## The project's own Rust code opens no network connection

**Passed** on 31 December 2026, on Linux.

**What was checked.** The Rust source code of every part of the program was searched, by name, for the usual ways to open a connection to another computer, send it data or look up its address.

**What counts as a pass.** None of them is found.

**What this does not show.** The search is by name, so an unusual way could be missed. The interface's own code, which is not Rust, is not searched, nor is what a library or the system's web view does.

**To look closer.** The run on GitHub: [Rust (fmt, clippy, test, wasm)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462617). What does the checking: [crates/xtask/tests/network.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/xtask/tests/network.rs).

## No common Rust library for web requests is used, but for the ones Tauri brings

**Passed** on 31 December 2026, on Linux.

**What was checked.** The list of all the Rust libraries the program is built from was compared with the project's list of forbidden ones, which has the common libraries for making web requests.

**What counts as a pass.** None of them is used, but for reqwest, only as a part of Tauri, the framework of the desktop application, and hyper, which comes with it.

**What this does not show.** It finds the forbidden libraries by name, so one that is not on the list is not found, and libraries for WebSocket connections are not on it. The interface's libraries, which are not Rust, are not looked at. It does not show that Tauri makes no web request.

**To look closer.** The run on GitHub: [Rust dependencies (cargo-deny)](https://github.com/lasrod/assurance-forge/actions/runs/52936799921/job/163892852388). What does the checking: [deny.toml](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/deny.toml).

## On Windows, the desktop application's web view connected to nothing outside the computer

**Passed** on 31 December 2026, on Windows.

**What was checked.** The desktop application was built as it is for a release, started on Windows and left open for 90 seconds, while the web view it shows its interface in kept a log of its network use.

**What counts as a pass.** The log covers at least nine tenths of that time, and shows no connection and no data sent to another computer, and no search for another computer's address.

**What this does not show.** It was one run of 90 seconds, on Windows, showing a test page, with nobody using the application. It says nothing of macOS or Linux.

**To look closer.** The run on GitHub: [Desktop (Windows build and smoke test)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462851). What does the checking: [crates/af-desktop/packaging/network-check.mjs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-desktop/packaging/network-check.mjs).

## A case file that breaks off in the middle is refused

**Passed** on 31 December 2026, on Linux, Windows and macOS.

**What was checked.** With a sample case open, a file that stops in the middle of its first element was opened.

**What counts as a pass.** The file is refused, the message says where in the file the fault is, and no case is open afterwards.

**What this does not show.** It covers one broken file. The random-input tests try many more.

**To look closer.** The run on GitHub: [Rust (fmt, clippy, test, wasm)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462617), [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-api/tests/core.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-api/tests/core.rs).

## A case file that gives two elements the same identifier is refused

**Passed** on 31 December 2026, on Linux, Windows and macOS.

**What was checked.** A file that is correct XML, but has two claims with the same identifier, was opened.

**What counts as a pass.** The file is refused, and the message names the identifier and the line.

**What this does not show.** It covers one rule of the many a case file must follow.

**To look closer.** The run on GitHub: [Rust (fmt, clippy, test, wasm)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462617), [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-api/tests/core.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-api/tests/core.rs).

## A case file with too many levels is refused

**Passed** on 31 December 2026, on Linux, Windows and macOS.

**What was checked.** A case file with 300 elements inside one another was opened. The limit is 256.

**What counts as a pass.** The file is refused.

**What this does not show.** It does not try a file at the limit itself, nor show how long one just under it takes.

**To look closer.** The run on GitHub: [Rust (fmt, clippy, test, wasm)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462617), [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-api/tests/core.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-api/tests/core.rs).

## A case file with more than a million parts is refused

**Passed** on 31 December 2026, on Linux, Windows and macOS.

**What was checked.** A case file with a million and one small elements was opened. The limit is a million.

**What counts as a pass.** The file is refused, and for that reason.

**What this does not show.** It does not show how much memory or time a file just under the limit takes.

**To look closer.** The run on GitHub: [Rust (fmt, clippy, test, wasm)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462617), [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-api/tests/core.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-api/tests/core.rs).

## A case file that defines its own text shortcuts is refused

**Passed** on 31 December 2026, on Linux, Windows and macOS.

**What was checked.** XML files can define shortcuts, called entities, that pull in another file or grow until the computer runs out of memory. Four case files were opened: one that only declares a document type, one with a shortcut, one with a shortcut to another file on the computer, and one whose shortcuts multiply.

**What counts as a pass.** Each file is refused before any shortcut is followed, and no case is open afterwards.

**What this does not show.** It covers these four forms, in case files.

**To look closer.** The run on GitHub: [Rust (fmt, clippy, test, wasm)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462617), [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-api/tests/core.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-api/tests/core.rs).

## A case file over the size limit is refused

**Passed** on 31 December 2026, on Linux, Windows and macOS.

**What was checked.** A case file one byte larger than the limit of 32 MiB was opened.

**What counts as a pass.** The file is refused, no case is open afterwards, and the refusal is the same one the application gives when it sees the size before reading.

**What this does not show.** It does not show how much memory or time a file just under the limit takes.

**To look closer.** The run on GitHub: [Rust (fmt, clippy, test, wasm)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462617), [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-api/tests/core.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-api/tests/core.rs).

## A file that grows past its limit while it is being read is refused

**Passed** on 31 December 2026, on Linux, Windows and macOS.

**What was checked.** A small file was opened and its size read. Another writer then made it larger than the limit, before its content was read.

**What counts as a pass.** The file is refused, and no more than one byte past the limit is read.

**What this does not show.** It tests the function that reads files, with a limit of a few bytes, and not the whole application.

**To look closer.** The run on GitHub: [Rust (fmt, clippy, test, wasm)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462617), [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-files/src/lib.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-files/src/lib.rs).

## The main code of the desktop application and the agent program reads whole files only up to a limit

**Passed** on 31 December 2026, on Linux, Windows and macOS.

**What was checked.** The source code of the desktop application, the agent program af-mcp and the link between them was searched, by name, for the usual ways to read a whole file without a limit.

**What counts as a pass.** None of them is found outside the code's own tests.

**What this does not show.** The search is by name, so an unusual way could be missed. The part that connects AI tools is not searched: it reads those tools' settings files in another way. What a library reads is not searched.

**To look closer.** The run on GitHub: [Rust (fmt, clippy, test, wasm)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462617), [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-files/tests/whole_reads.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-files/tests/whole_reads.rs).

## A review report with a mistake or an unknown part in its form is refused

**Passed** on 31 December 2026, on Linux, Windows and macOS.

**What was checked.** A correct review report was changed in one way at a time: broken text, another format, an unknown version, an unknown field, a value of the wrong kind, the same id twice, an unknown command, a missing field, and others like them.

**What counts as a pass.** The unchanged report is read, and each changed one is refused with the reason that fits.

**What this does not show.** It covers the kinds of change listed in the test. A finding made with another version of the guidelines is read, even if it names a part of the review that is not known, and is marked as out of date. Fuzzing tries random changes.

**To look closer.** The run on GitHub: [Rust (fmt, clippy, test, wasm)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462617), [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-review/tests/reports.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-review/tests/reports.rs).

## A review report over its size limit is refused

**Passed** on 31 December 2026, on Linux, Windows and macOS.

**What was checked.** Two review reports were read: one of exactly the largest size allowed, 64 MiB, and one that is one byte larger.

**What counts as a pass.** The first is read, and the second is refused with its size and the limit.

**What this does not show.** It tests the part that reads a report. That the applications stop before they load a larger file is not shown here.

**To look closer.** The run on GitHub: [Rust (fmt, clippy, test, wasm)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462617), [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-review/tests/reports.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-review/tests/reports.rs).

## A review report whose numbers would run out is refused

**Passed** on 31 December 2026, on Linux, Windows and macOS.

**What was checked.** The findings, proposals and requests in a report are numbered. Reports were read with numbers above the highest the application accepts, 999,999,999, and with numbers written in ways the application never writes.

**What counts as a pass.** Each of them is refused.

**What this does not show.** It covers the numbering alone. Before release 0.8.0, that fault could make later review work impossible to save. Other ways to lose work are not looked for.

**To look closer.** The run on GitHub: [Rust (fmt, clippy, test, wasm)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462617), [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-review/tests/reports.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-review/tests/reports.rs).

## A review that starts from the highest number accepted can still be continued and saved

**Passed** on 31 December 2026, on Linux, Windows and macOS.

**What was checked.** A report with the highest numbers that are accepted was read. Findings, proposals and requests were then added three times, and the review was saved and read again each time.

**What counts as a pass.** Each new item has a number of its own, every saved review can be read again, and the open request can be withdrawn.

**What this does not show.** It covers the numbering alone, not other ways in which a report could make later work be lost.

**To look closer.** The run on GitHub: [Rust (fmt, clippy, test, wasm)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462617), [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-review/tests/reports.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-review/tests/reports.rs).

## A recovery copy of an unknown version or format is refused

**Passed** on 31 December 2026, on Linux, Windows and macOS.

**What was checked.** A recovery copy is what the application keeps of unsaved work. One was written and read back. It was then changed to a later version, to a version that never existed, to another format, to one with its version given twice, and to text that is no copy at all.

**What counts as a pass.** The copy as written reads back the same, one of an earlier version is read, and every other one is refused.

**What this does not show.** It covers the outer part of the copy. The case inside is read as strictly as a case file is.

**To look closer.** The run on GitHub: [Rust (fmt, clippy, test, wasm)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462617), [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-api/src/recovery.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-api/src/recovery.rs).

## A recovery copy over its size limit is refused

**Passed** on 31 December 2026, on Linux, Windows and macOS.

**What was checked.** A recovery copy of exactly the largest size allowed was read, and then one that is one byte larger.

**What counts as a pass.** The first is read. The second is refused, and the open case stays as it was.

**What this does not show.** It does not show how much memory or time the largest copy takes.

**To look closer.** The run on GitHub: [Rust (fmt, clippy, test, wasm)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462617), [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-api/tests/recovery.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-api/tests/recovery.rs).

## Every sample case that can be saved reads back the same

**Passed** on 31 December 2026, on Linux, Windows and macOS.

**What was checked.** Each sample case that the application can open and save was opened, written and read again. At least eleven of the project's own samples were also edited, written and read again.

**What counts as a pass.** What is read back before the edit is the same case that was opened, and what is written after the edit opens again and writes to exactly the same bytes.

**What this does not show.** It covers the samples and one set of edits, not every possible case.

**To look closer.** The run on GitHub: [Rust (fmt, clippy, test, wasm)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462617), [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-api/tests/save.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-api/tests/save.rs).

## A save that would change the case is noticed

**Passed** on 31 December 2026, on Linux, Windows and macOS.

**What was checked.** Before a save is handed over, the application reads back what it has written and compares it with the open case. That comparison was given a file with one letter changed, and a file that is no case.

**What counts as a pass.** The correct file is accepted, and both others are refused.

**What this does not show.** It tests the comparison itself. That each save goes through it is not shown here.

**To look closer.** The run on GitHub: [Rust (fmt, clippy, test, wasm)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462617), [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-api/src/tests.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-api/src/tests.rs).

## Content from another tool that Assurance Forge does not know is kept in the saved case

**Passed** on 31 December 2026, on Linux, Windows and macOS.

**What was checked.** A case was given two things that the file format does not have, as another tool could add them, and a reference to something that does not exist. It was opened, edited and saved.

**What counts as a pass.** The two unknown things are each reported when the case is opened. All of it is in the saved case, and that case, opened and saved again, does not change.

**What this does not show.** It covers these three examples in one case.

**To look closer.** The run on GitHub: [Rust (fmt, clippy, test, wasm)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462617), [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-api/tests/save.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-api/tests/save.rs).

## Text that a case file cannot hold is refused when it is entered

**Passed** on 31 December 2026, on Linux, Windows and macOS.

**What was checked.** Two characters that the file format cannot hold were entered in each of eleven places, such as a node's name, its statement and a term's definition.

**What counts as a pass.** Each entry is refused, the case stays as it was, and it can still be saved.

**What this does not show.** It covers two such characters, in the texts of nodes, terms and categories.

**To look closer.** The run on GitHub: [Rust (fmt, clippy, test, wasm)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462617), [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-api/tests/core.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-api/tests/core.rs).

## An edit that is refused changes nothing, and one that is made is recorded exactly

**Passed** on 31 December 2026, on Linux, Windows and macOS.

**What was checked.** 200 made-up sequences of edits were tried on 13 sample cases. Many of the edits did not fit the part they were made on.

**What counts as a pass.** A refused edit leaves the case as it was. The record of each edit names exactly what it added, changed and removed. The case can still be saved and read back, and Undo gives back exactly the case before.

**What this does not show.** It does not show that an edit did what the user meant. The tests of each kind of edit look at that. A few kinds of edit are not among those tried.

**To look closer.** The run on GitHub: [Rust (fmt, clippy, test, wasm)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462617), [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-session/tests/properties.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-session/tests/properties.rs).

## Saving over a file replaces all of it and leaves nothing beside it

**Passed** on 31 December 2026, on Linux, Windows and macOS.

**What was checked.** A file was written, and then written again with other content.

**What counts as a pass.** The file holds the second content alone, and no temporary file is left in the folder.

**What this does not show.** The write was not interrupted, so this does not show what a power cut or a full disk leaves behind.

**To look closer.** The run on GitHub: [Rust (fmt, clippy, test, wasm)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462617), [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-files/src/lib.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-files/src/lib.rs).

## A save that fails halfway because the disk is full leaves the file as it was

**Passed** on 31 December 2026, on Linux, Windows and macOS.

**What was checked.** A file was saved, and then saved again. Halfway through the second time, the test answered as a full disk does.

**What counts as a pass.** The save fails with that reason. The file still holds what was saved first, and nothing is left beside it.

**What this does not show.** The disk was not really full. It tests the part of the program that writes files, not the whole application.

**To look closer.** The run on GitHub: [Rust (fmt, clippy, test, wasm)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462617), [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-files/src/lib.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-files/src/lib.rs).

## A program that stops halfway through a save leaves the file as it was

**Passed** on 31 December 2026, on Linux, Windows and macOS.

**What was checked.** A program was made to stop suddenly when half of a file was written. The file was then read, and saved once more.

**What counts as a pass.** The file still holds what was saved before, and the next save works.

**What this does not show.** The program stopped, not the computer: a real power cut was not tried. The half that was written is left beside the file under another name.

**To look closer.** The run on GitHub: [Rust (fmt, clippy, test, wasm)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462617), [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-files/src/lib.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-files/src/lib.rs).

## A file that another program changed is not overwritten by a save

**Passed** on 31 December 2026, on Windows and macOS.

**What was checked.** A case was opened in the desktop application and edited. Another program then changed the file, and the case was saved.

**What counts as a pass.** The save is refused, the other program's file is untouched, and the work is still marked as not saved. Saving under another name works, and so does replacing the file when the user chooses it in the save dialog.

**What this does not show.** It covers the desktop application, with a change made before the save starts.

**To look closer.** The run on GitHub: [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-desktop/src/tests/saving.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-desktop/src/tests/saving.rs).

## Restoring a recovery copy gives back exactly the unsaved work

**Passed** on 31 December 2026, on Linux, Windows and macOS.

**What was checked.** At least eleven sample cases were edited and a recovery copy was taken of each. Each case was then opened again, as after a crash, and its copy restored.

**What counts as a pass.** The restored case is the same as the edited one, and one Undo gives back the case as it was saved.

**What this does not show.** The program was not really stopped by a crash here, and it does not show how much of the latest work a copy holds.

**To look closer.** The run on GitHub: [Rust (fmt, clippy, test, wasm)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462617), [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-api/tests/recovery.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-api/tests/recovery.rs).

## A recovery copy of an older file is never saved over the newer one unasked

**Passed** on 31 December 2026, on Windows and macOS.

**What was checked.** A recovery copy was left by a crash, and another program then saved the case file with other content. The case was opened in the desktop application and the copy restored.

**What counts as a pass.** The application notices that the copy is of other content. After restoring, the newer file is untouched, and Save has no file to write to until the user names one.

**What this does not show.** It covers the desktop application.

**To look closer.** The run on GitHub: [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-desktop/src/tests/copies.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-desktop/src/tests/copies.rs).

## After a fault in the middle of a command, the desktop application saves nothing for an agent

**Passed** on 31 December 2026, on Windows and macOS.

**What was checked.** In the desktop application, a command was made to fail in the middle, when the case had unsaved work. An agent that was allowed to read and save then asked to do both.

**What counts as a pass.** Every request is refused. The case file is unchanged, and no review file is written.

**What this does not show.** It shows an agent's requests. That the user's own Save is refused too is not tried here. The test made the fault itself, and no window was open.

**To look closer.** The run on GitHub: [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-desktop/tests/link.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-desktop/tests/link.rs).

## After a fault while a change is made, the desktop application refuses the user's own Save

**Passed** on 31 December 2026, on Windows and macOS.

**What was checked.** In the desktop application, a case was changed and saved with Save. The next change was then made, and the command that made it was made to fail just after it, before it had finished. Save and Save As were asked for again, as the application's window asks for them.

**What counts as a pass.** The first Save writes the file. After the fault, Save and Save As are refused. The file is as it was before the fault, and nothing is left beside it.

**What this does not show.** The test made the fault itself, and no window was open: what the user is told is not shown. It covers one sample case.

**To look closer.** The run on GitHub: [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-desktop/tests/save_after_fault.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-desktop/tests/save_after_fault.rs).

## After a fault in the desktop application, the recovery copy from before it is kept

**Passed** on 31 December 2026, on Windows and macOS.

**What was checked.** In the desktop application, a recovery copy was kept, and a command then failed in the middle. The application was asked to keep a new copy, to remove the old one and to close the case. The application was then started anew and the case opened again.

**What counts as a pass.** The three requests are refused, and the copy is as it was. It is offered when the case is opened again, and it can be restored.

**What this does not show.** It does not try to save the case after the fault. Work done after the copy was kept is lost. The test made the fault itself, and no window was open.

**To look closer.** The run on GitHub: [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-desktop/src/tests/reviews.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-desktop/src/tests/reviews.rs).

## After a fault in the web application, requests that could change or remove the recovery copy are refused

**Passed** on 31 December 2026, on Windows.

**What was checked.** The part of the web application that holds the case was made to fail. It was then asked to keep or remove a recovery copy, to mark the case or its review as saved, to close, and to open or make another case.

**What counts as a pass.** Every request tried is refused, and nothing is written to or removed from the place where recovery copies are kept.

**What this does not show.** It uses a stand-in for the part that failed and for the browser's storage. The request that writes a file to save is not among those tried.

**To look closer.** The run on GitHub: [Interface (chromium 1/4)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163900024441). What does the checking: [ui/src/core/wasmWorker.test.ts](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/ui/src/core/wasmWorker.test.ts).

## After a fault in the web application, the user's own Save is refused and nothing is downloaded

**Passed** on 31 December 2026, on Windows.

**What was checked.** In the web application, Save and Save Review were used, and each handed the browser a file to download. The part that holds the case was then made to fail, and both were used again.

**What counts as a pass.** Before the fault, both files are handed over. After it, both requests are refused, the part that failed is not asked to write, and the browser is handed no file.

**What this does not show.** It uses a stand-in for the part that failed and for the browser's downloads, and no window was open.

**To look closer.** The run on GitHub: [Interface (chromium 1/4)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163900024441). What does the checking: [ui/src/core/saveAfterFault.test.ts](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/ui/src/core/saveAfterFault.test.ts).

## After a fault in the web application, the case, its review, a picture, a page and a case from another format are not written

**Passed** on 31 December 2026, on Windows.

**What was checked.** The part of the web application that holds the case was made to fail. It was then asked to write the case, its review, a picture, a page, and a case made from another format, each of which it had written before the fault.

**What counts as a pass.** Every request is refused, and no text of a file is given.

**What this does not show.** It uses a stand-in for the part that failed. That the page then downloads nothing is another check.

**To look closer.** The run on GitHub: [Interface (chromium 1/4)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163900024441). What does the checking: [ui/src/core/wasmWorker.test.ts](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/ui/src/core/wasmWorker.test.ts).

## After a crash, the web application offers the unsaved work and Undo takes it back

**Passed** on 31 December 2026, on Chromium (Windows), Firefox (Windows) and WebKit (Windows).

**What was checked.** In the web application, a case was edited and the page was then ended as in a crash. The case was opened again, Restore was pressed, and then Undo.

**What counts as a pass.** The unsaved work is offered and nothing is changed until the user decides. Restore brings the work back, Undo takes it away again, and the copy is then removed.

**What this does not show.** It covers one sample case and one edit.

**To look closer.** The run on GitHub: [Interface (chromium 3/4)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163900024450), [Interface (firefox 3/4)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163900024670), [Interface (webkit 3/4)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163900024446). What does the checking: [ui/e2e/recovery.spec.ts](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/ui/e2e/recovery.spec.ts).

## Opening another case asks about work that is not saved

**Passed** on 31 December 2026, on Chromium (Windows), Firefox (Windows) and WebKit (Windows).

**What was checked.** In the web application, a case was edited and another case file was dropped on the window. Cancel was then pressed.

**What counts as a pass.** The user is asked whether to save. After Cancel, the first case is still open with its unsaved work.

**What this does not show.** It covers one way to open another case, in the web application. The desktop application was not used here.

**To look closer.** The run on GitHub: [Interface (chromium 4/4)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163900024427), [Interface (firefox 4/4)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163900024463), [Interface (webkit 4/4)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163900024453). What does the checking: [ui/e2e/save.spec.ts](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/ui/e2e/save.spec.ts).

## Closing a case asks about work that is not saved, even the last text typed

**Passed** on 31 December 2026, on Chromium (Windows), Firefox (Windows) and WebKit (Windows).

**What was checked.** In the web application, a text was typed in a case, and Close was chosen at once. Save was then pressed in the question.

**What counts as a pass.** The user is asked before the case closes, and the saved file has the text.

**What this does not show.** It covers one edit in the web application. The desktop application was not used here. The text was Japanese, and the fonts to draw it had not yet arrived.

**To look closer.** The run on GitHub: [Interface (chromium 4/4)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163900024427), [Interface (firefox 4/4)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163900024463), [Interface (webkit 4/4)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163900024453). What does the checking: [ui/e2e/unsaved-fonts.spec.ts](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/ui/e2e/unsaved-fonts.spec.ts).

## Leaving the web application asks about work that is not saved

**Passed** on 31 December 2026, on Chromium (Windows), Firefox (Windows) and WebKit (Windows).

**What was checked.** In the web application, the page was told that it was about to be left: before an edit, at the moment of the edit, and after it.

**What counts as a pass.** The page asks the browser to warn the user once there is an edit, and not before.

**What this does not show.** The browser shows the warning itself, and that is not seen here. A browser that is ended by force shows none.

**To look closer.** The run on GitHub: [Interface (chromium 4/4)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163900024427), [Interface (firefox 4/4)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163900024463), [Interface (webkit 4/4)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163900024453). What does the checking: [ui/e2e/save.spec.ts](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/ui/e2e/save.spec.ts).

## The desktop application's window does not close while an edit is still being made

**Passed** on 31 December 2026, on Windows and macOS.

**What was checked.** In the desktop application, the window was asked to close when an edit had been sent but not yet made.

**What counts as a pass.** The window is kept open until the page can ask the user, and by then the case is marked as not saved.

**What this does not show.** It tests the part that decides whether the window may close. No window was open, and the question itself is not shown.

**To look closer.** The run on GitHub: [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-desktop/src/tests/saving.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-desktop/src/tests/saving.rs).

## No command the page can use asks for the place of a file, apart from listed exceptions

**Passed** on 31 December 2026, on Windows and macOS.

**What was checked.** The interface is a page that asks the desktop application to do things through a fixed set of commands. The source code of every command was read for anything the page sends that could be used as the place of a file.

**What counts as a pass.** No command takes anything whose kind or name says that it is the place of a file, apart from a written list of exceptions, each with the reason why it is never used as a place.

**What this does not show.** The check goes by kinds and names. A text with another name, in a command whose name does not say that it handles files, is not noticed. Whether a reason in the list is right was judged by a person.

**To look closer.** The run on GitHub: [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-desktop/tests/commands.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-desktop/tests/commands.rs).

## The desktop application refuses to read a case file that the open case does not name

**Passed** on 31 December 2026, on Windows and macOS.

**What was checked.** A case that names two other case files was open. The application was asked to read a third one in the same folder, and one that does not exist.

**What counts as a pass.** Both are refused with the same reason, so the answer does not tell which files are in the folder.

**What this does not show.** It covers files asked for as linked case files. A cited report, and what the application keeps beside the case, are read in other ways. That the file is not looked at before the refusal is not shown.

**To look closer.** The run on GitHub: [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-desktop/tests/linked_files.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-desktop/tests/linked_files.rs).

## The desktop application does not save a case over a case file it links to

**Passed** on 31 December 2026, on Windows and macOS.

**What was checked.** A case that links to another case file was open. It was then saved under that file's name.

**What counts as a pass.** The save is refused, and the other file is unchanged.

**What this does not show.** It covers one case and one linked file.

**To look closer.** The run on GitHub: [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-desktop/tests/linked_files.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-desktop/tests/linked_files.rs).

## A review report or an export is not written over the case or a case file it links to

**Passed** on 31 December 2026, on Windows and macOS.

**What was checked.** A review report and an export were saved under the name of the open case and of the case files it links to, also with the folder written in another way.

**What counts as a pass.** Each is refused, and the files are unchanged. Under a new name, both are saved.

**What this does not show.** It covers one case and the files it links to. A user may still choose another file and replace it.

**To look closer.** The run on GitHub: [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-desktop/tests/linked_files.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-desktop/tests/linked_files.rs).

## The interface's code uses none of the browser functions that turn text into page content

**Passed** on 31 December 2026, on Windows.

**What was checked.** Text from a case that is put into the page as HTML could carry a script. The interface's source code was searched for seven browser functions that do so, such as innerHTML.

**What counts as a pass.** None of them is used.

**What this does not show.** The search is by name, in the project's own code. A line that a developer has marked as an exception passes. The small script that runs while the application starts, and the libraries the interface uses, are not searched.

**To look closer.** The run on GitHub: [Interface (chromium 1/4)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163900024441). What does the checking: [ui/eslint.config.js](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/ui/eslint.config.js).

## The interface's code uses none of the other ways to put text into the page as HTML

**Passed** on 31 December 2026, on Windows.

**What was checked.** The interface's source code was searched for the way its framework, React, offers to put HTML into the page, for frames made from text, and for document.write.

**What counts as a pass.** None of them is used.

**What this does not show.** The search is by the way the code is written, in the project's own code. A line that a developer has marked as an exception passes. The small script that runs while the application starts, and the libraries the interface uses, are not searched.

**To look closer.** The run on GitHub: [Interface (chromium 1/4)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163900024441). What does the checking: [ui/eslint.config.js](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/ui/eslint.config.js).

## The interface's code uses none of the usual ways to run text as a program

**Passed** on 31 December 2026, on Windows.

**What was checked.** The interface's source code was searched for the ways a page can run text as a program: eval, new Function, and text written in the code and given to a timer.

**What counts as a pass.** None of them is used.

**What this does not show.** The search is by name, in the project's own code. Text that a timer gets from elsewhere while the program runs is not noticed. A line that a developer has marked as an exception passes. The small script that runs while the application starts, and the libraries the interface uses, are not searched.

**To look closer.** The run on GitHub: [Interface (chromium 1/4)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163900024441). What does the checking: [ui/eslint.config.js](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/ui/eslint.config.js).

## The desktop application's page may load and run only what comes with the application

**Passed** on 31 December 2026, on Linux.

**What was checked.** A page can carry a policy that tells the web view what it may load, run and connect to. The policy of the desktop application, and that of the program that connects AI tools, was compared with a fixed list.

**What counts as a pass.** Only the application's own files may be loaded, but for images, fonts and styles written in the page itself. No text may be run as a program, no other site is named, and nothing may frame the page. A policy that lacks one of four required rules is refused.

**What this does not show.** It reads the policy as it is written. That the web view follows it is not shown here.

**To look closer.** The run on GitHub: [Desktop configuration (CSP, capabilities)](https://github.com/lasrod/assurance-forge/actions/runs/52936799921/job/163892852414). What does the checking: [.github/scripts/check_tauri_config.py](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/.github/scripts/check_tauri_config.py).

## The web application works without breaking its own security settings

**Passed** on 31 December 2026, on Chromium (Windows), Firefox (Windows) and WebKit (Windows).

**What was checked.** In a browser that enforces the web application's security settings, a case was opened, a diagram exported and the link to an AI agent turned on.

**What counts as a pass.** The browser reports no attempt that the settings forbid, and the link goes to the user's own computer.

**What this does not show.** It covers these three uses. It shows that the settings do not get in the way, not that they stop an attack. The page came from a test server that sends the same settings, not from the real site.

**To look closer.** The run on GitHub: [Interface (chromium 2/4)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163900024458), [Interface (firefox 2/4)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163900024496), [Interface (webkit 2/4)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163900024471). What does the checking: [ui/e2e/csp.spec.ts](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/ui/e2e/csp.spec.ts).

## The project's own files let only the approved steps put a new version on the web application's addresses

**Passed** on 31 December 2026, on Linux, Windows and macOS.

**What was checked.** The files that describe how the web application is built and put on its two addresses were read and compared with the project's decisions.

**What counts as a pass.** Only the two deployment steps have the key to the hosting, and the build has none. Each step first checks the proof of where the site was built. The released site is deployed only for a release, and only when its checks have passed.

**What this does not show.** It looks for the expected words in the project's files, and deploys nothing. The settings at the hosting company and on GitHub are not read, so it does not show that someone with access to those accounts could not put up another version.

**To look closer.** The run on GitHub: [Rust (fmt, clippy, test, wasm)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462617), [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/xtask/tests/web_hosting.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/xtask/tests/web_hosting.rs).

## Text in a case cannot become a script in an exported interactive page

**Passed** on 31 December 2026, on Linux, Windows and macOS.

**What was checked.** A case whose text is written to break out of its place, with the marks that end a script and open a comment, was exported as an interactive page.

**What counts as a pass.** The text stays data: it ends no script and opens no comment, and it reads back exactly as it was written.

**What this does not show.** It covers one text, made of the marks that matter. The page was read as a file, not opened in a browser.

**To look closer.** The run on GitHub: [Rust (fmt, clippy, test, wasm)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462617), [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-export/tests/page.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-export/tests/page.rs).

## Text in a case cannot become a script in an exported picture

**Passed** on 31 December 2026, on Linux, Windows and macOS.

**What was checked.** The part of the program that writes an SVG picture was given text with a script tag, and a value with quotation marks, both of which have a meaning in the file.

**What counts as a pass.** They are written so that a reader shows them as text, and a character the format forbids is left out.

**What this does not show.** It covers the part that writes text and values, not a whole exported picture.

**To look closer.** The run on GitHub: [Rust (fmt, clippy, test, wasm)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462617), [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-layout/src/svg.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-layout/src/svg.rs).

## In an exported page, an address that could run something is not a link

**Passed** on 31 December 2026, on Windows.

**What was checked.** Eleven addresses that would run a script, open a file or start another program were given to the part of the exported page that makes links.

**What counts as a pass.** None of them is accepted as a link.

**What this does not show.** It covers these eleven addresses.

**To look closer.** The run on GitHub: [Interface (chromium 1/4)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163900024441). What does the checking: [ui/src/viewer/locations.test.ts](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/ui/src/viewer/locations.test.ts).

## In a diagram exported for a website, the text of a case runs no script

**Passed** on 31 December 2026, on Chromium (Windows), Firefox (Windows) and WebKit (Windows).

**What was checked.** The names, descriptions and definitions of a sample case and the review's findings were written as code for a web page, in eight ways in turn. Its evidence addresses, one term, one id and the file's name were each written so in one way more. The case was exported for a website with all a reader can be given, and opened in a browser from a site with none of the protection a site can add, by its own page and on another page. Every element was chosen. Its terms, the evidence addresses that are not links, the glossary, the legend and a link to an element were opened. The pointer was put on the evidence addresses that are links, which were not opened. The exported picture was opened by itself.

**What counts as a pass.** Each text a reader is given is shown as it was written. No script from a text runs, and nothing in the page is made from one. A script of the first of the eight ways, put in the page as code, does run and is noticed, before the texts are read and after.

**What this does not show.** It covers one sample case with one package, and these ways of writing code. That each of the other seven would run, put in the page as code, is not shown. A site's own pages around the diagram are not covered.

**To look closer.** The run on GitHub: [Interface (chromium 4/4)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163900024427), [Interface (firefox 4/4)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163900024463), [Interface (webkit 4/4)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163900024453). What does the checking: [ui/e2e/website-kit-hostile.spec.ts](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/ui/e2e/website-kit-hostile.spec.ts).

## In a review exported as Markdown, text from the case or the review does not act as formatting

**Passed** on 31 December 2026, on Windows.

**What was checked.** Markdown is a text format in which some characters mean a heading, a link or bold text. Every text of a review and of its case was given such characters, in 116 ways, before it, after it and around it. The review was exported in English and in Japanese and read by a program that shows Markdown.

**What counts as a pass.** The program finds the same headings, lists and paragraphs as with harmless text, and no link, picture or web page code. The texts looked at are shown as written, with no character added that a copy would carry. Every web address, e-mail address, sign that GitHub reads as a link, a formula, a picture or a box to tick, and number of an issue, a commit or a vulnerability, which GitHub makes a link of, is shown as code, where a program looks for none.

**What this does not show.** One such program, marked, reads the file. GitHub's own was not run: for it, the text outside code is searched for what its rules read as a link. Its rules for the numbers of issues, commits and vulnerabilities were tried with its own service on 31 December 2026. GH-12 joined to an account's name with no space, signs that only other programs know, signs that a repository on GitHub adds for itself, and a web address with neither www. nor //, are not covered.

**To look closer.** The run on GitHub: [Interface (chromium 1/4)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163900024441). What does the checking: [ui/src/review/reviewMarkdown.hostile.test.ts](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/ui/src/review/reviewMarkdown.hostile.test.ts).

## An exported interactive page leaves out descriptions, the glossary and SACM details when they are turned off

**Passed** on 31 December 2026, on Chromium (Windows), Firefox (Windows) and WebKit (Windows).

**What was checked.** In the web application, a case was exported as an interactive page four times: with all three parts, with none, with the descriptions alone and with the glossary alone. Each file was read.

**What counts as a pass.** A part that was not chosen is not among the data of the file.

**What this does not show.** The drawing itself still shows each statement, whatever is chosen. It covers one case and the interactive page: the website kit and exported pictures are not looked at. Descriptions and the glossary are on until the user turns them off. The choice of other modules is not tried here.

**To look closer.** The run on GitHub: [Interface (chromium 3/4)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163900024450), [Interface (firefox 3/4)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163900024670), [Interface (webkit 3/4)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163900024446). What does the checking: [ui/e2e/reader-options.spec.ts](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/ui/e2e/reader-options.spec.ts).

## An exported interactive page has evidence locations, problems and findings only when they are chosen

**Passed** on 31 December 2026, on Chromium (Windows), Firefox (Windows) and WebKit (Windows).

**What was checked.** In the web application, a case was exported as an interactive page with none of the three, and with each of them alone. Each file was read.

**What counts as a pass.** All three are off until the user chooses them. A part that was not chosen is not among the data of the file, but for one that was not checked, named below. The choice is kept for the next export.

**What this does not show.** It covers one case and the interactive page. The website kit offers the same choices, but its files are not read here. The page with the findings alone was not checked for evidence locations.

**To look closer.** The run on GitHub: [Interface (chromium 3/4)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163900024450), [Interface (firefox 3/4)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163900024670), [Interface (webkit 3/4)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163900024446). What does the checking: [ui/e2e/reader-evidence.spec.ts](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/ui/e2e/reader-evidence.spec.ts).

## The core puts a part in an exported page only when it is asked for

**Passed** on 31 December 2026, on Linux, Windows and macOS.

**What was checked.** The core, the part of the program that makes the export, was asked for the data of two cases with nothing optional, with one part at a time and with everything. The parts are descriptions, the glossary, SACM details and other modules.

**What counts as a pass.** The data has the parts asked for, and no other of these.

**What this does not show.** Evidence locations, problems and review findings are not among the parts looked at here. It covers the interactive page, not the website kit.

**To look closer.** The run on GitHub: [Rust (fmt, clippy, test, wasm)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462617), [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-export/tests/page.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-export/tests/page.rs).

## The desktop application refuses to open a web address the case does not have

**Passed** on 31 December 2026, on Windows and macOS.

**What was checked.** The desktop application was asked to open three web addresses that are not in the open case, two of them only slightly different from one that is. It was also asked with no case open.

**What counts as a pass.** Each is refused.

**What this does not show.** It tests the decision, and no browser was started.

**To look closer.** The run on GitHub: [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-desktop/tests/address.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-desktop/tests/address.rs).

## The desktop application refuses to open anything but a web address

**Passed** on 31 December 2026, on Windows and macOS.

**What was checked.** The desktop application was asked to open scripts, files, addresses that start other programs, and web addresses written in a misleading way, among them some that are in the open case.

**What counts as a pass.** Each is refused.

**What this does not show.** It covers the fourteen texts listed in the test.

**To look closer.** The run on GitHub: [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-desktop/tests/address.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-desktop/tests/address.rs).

## The desktop application's list of its own web addresses holds only two

**Passed** on 31 December 2026, on Windows and macOS.

**What was checked.** The list of the product's own web addresses was read, and an address that is not on it was asked for.

**What counts as a pass.** The list holds the guidelines' licence and the project's source code, and nothing else. The other address is refused.

**What this does not show.** Beside the list, the application also opens links of a fixed form from its list of changes. Those, and the addresses in a case, are results of their own.

**To look closer.** The run on GitHub: [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-desktop/tests/address.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-desktop/tests/address.rs).

## The desktop application's window refuses to show any other page

**Passed** on 31 December 2026, on Windows and macOS.

**What was checked.** The rule that decides where the window may go was asked about web sites, files, scripts, addresses that start other programs, and other addresses on the same computer.

**What counts as a pass.** Each is refused.

**What this does not show.** It tests the rule. That the window asks it each time is not shown here.

**To look closer.** The run on GitHub: [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-window/src/guard.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-window/src/guard.rs).

## The web application remembers ten recent files at most

**Passed** on 31 December 2026, on Windows.

**What was checked.** An eleventh file was added to a full list of recent files.

**What counts as a pass.** The new file is first, ten are kept, and the oldest is named to be removed.

**What this does not show.** It tests the list itself, not that the browser has removed the oldest file.

**To look closer.** The run on GitHub: [Interface (chromium 1/4)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163900024441). What does the checking: [ui/src/core/webRecent.test.ts](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/ui/src/core/webRecent.test.ts).

## The web application removes its recovery copy once the work is saved or given up

**Passed** on 31 December 2026, on Windows.

**What was checked.** A recovery copy was kept twice. The first time the changes were given up, and the second time they were saved.

**What counts as a pass.** The copy is gone both times.

**What this does not show.** It uses stand-ins for the browser's storage and for the part that holds the case. That the application takes these steps when a user saves or gives up is not shown here.

**To look closer.** The run on GitHub: [Interface (chromium 1/4)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163900024441). What does the checking: [ui/src/core/webRecovery.test.ts](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/ui/src/core/webRecovery.test.ts).

## An agent cannot open a case outside the folders the user allowed

**Passed** on 31 December 2026, on Linux, Windows and macOS.

**What was checked.** The agent program, af-mcp, was allowed one folder. An agent then asked it for a case in another folder: by its full path, by a path that climbs out of the allowed folder, and through a link placed inside it.

**What counts as a pass.** Each request is refused, and the linked case is not listed. A case inside the folder opens.

**What this does not show.** It covers these ways out.

**To look closer.** The run on GitHub: [Rust (fmt, clippy, test, wasm)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462617), [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-mcp/tests/stdio.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-mcp/tests/stdio.rs).

## The agent program reads pattern files only in the folders the user allowed

**Passed** on 31 December 2026, on Linux, Windows and macOS.

**What was checked.** The agent program was allowed one folder. It was asked to list the pattern files, to read one of them, and to read one in another folder.

**What counts as a pass.** The two pattern files in the allowed folder are listed, and the one asked for is read. The one in the other folder is refused. No file is written.

**What this does not show.** The other folder was named directly. A way to it through a link is tried for cases and reports, not here.

**To look closer.** The run on GitHub: [Rust (fmt, clippy, test, wasm)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462617), [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-mcp/tests/stdio.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-mcp/tests/stdio.rs).

## The agent program reads linked case files only in the folders the user allowed

**Passed** on 31 December 2026, on Linux, Windows and macOS.

**What was checked.** The agent program opened a case that names three other case files: one in the allowed folder, one that is missing and one outside the folder.

**What counts as a pass.** Only the first is read. The one outside is refused, with a reason of its own.

**What this does not show.** It covers one case, and a file outside that is named directly. A way to it through a link is not tried here.

**To look closer.** The run on GitHub: [Rust (fmt, clippy, test, wasm)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462617), [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-mcp/src/lib.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-mcp/src/lib.rs).

## A review report is not written outside the allowed folders

**Passed** on 31 December 2026, on Linux, Windows and macOS.

**What was checked.** A case was opened in an allowed folder. The folder was then replaced by a link to a folder that is not allowed, and the agent asked to save its review.

**What counts as a pass.** The save is refused, and nothing appears in the other folder.

**What this does not show.** It covers a folder replaced before the save starts.

**To look closer.** The run on GitHub: [Rust (fmt, clippy, test, wasm)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462617), [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-mcp/tests/stdio.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-mcp/tests/stdio.rs).

## Saving to a name that is a link leaves the linked file alone

**Passed** on 31 December 2026, on Linux, Windows and macOS.

**What was checked.** A file was saved under a name that was a link to another file. The same was done with a link waiting at the name of the temporary file a save uses.

**What counts as a pass.** The other file keeps its content both times, and the new content is in a file of its own.

**What this does not show.** It tests the function that saves files.

**To look closer.** The run on GitHub: [Rust (fmt, clippy, test, wasm)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462617), [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-files/src/lib.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-files/src/lib.rs).

## When the agent program works on a file, nothing an agent calls changes the case

**Passed** on 31 December 2026, on Linux, Windows and macOS.

**What was checked.** With three sample cases, every tool the agent program offers was called three times in each of three mixed orders. After each call, every file in the folder was compared with what it was at the start.

**What counts as a pass.** No file has changed, but for the review report that is saved beside a case.

**What this does not show.** It covers these orders and samples, with the agent program working on a file and not in the application. Calls that were refused count too: only filing a finding and saving the review had to succeed at least once.

**To look closer.** The run on GitHub: [Rust (fmt, clippy, test, wasm)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462617), [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-mcp/tests/stdio.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-mcp/tests/stdio.rs).

## Every tool an agent can call says exactly which inputs it takes

**Passed** on 31 December 2026, on Linux, Windows and macOS.

**What was checked.** The description of every tool was read.

**What counts as a pass.** Each one lists its inputs and allows no other.

**What this does not show.** It reads the descriptions, and only their outer level: what is inside an input made of several parts is not looked at. That each tool also refuses an unknown input is not tried here.

**To look closer.** The run on GitHub: [Rust (fmt, clippy, test, wasm)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462617), [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-agent/tests/tools.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-agent/tests/tools.rs).

## Every tool refuses an input it does not know

**Passed** on 31 December 2026, on Linux, Windows and macOS.

**What was checked.** Each tool an agent can use was called with an input it does not have. A few were also called with an input of the wrong kind, without one they need, and by a name that is no tool's.

**What counts as a pass.** Each call is refused, and the answer names the input that is wrong.

**What this does not show.** The unknown input was tried on every tool, and the other mistakes on a few of them.

**To look closer.** The run on GitHub: [Rust (fmt, clippy, test, wasm)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462617), [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-agent/tests/tools.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-agent/tests/tools.rs).

## The agent program refuses a request with a wrong or unknown input

**Passed** on 31 December 2026, on Linux, Windows and macOS.

**What was checked.** The agent program was started and sent requests with an unknown input, with a word where a number belongs, without an input that is needed, and for a tool that does not exist.

**What counts as a pass.** Each request is refused. For a wrong, unknown or missing input, the answer names it.

**What this does not show.** It covers one or two examples of each mistake.

**To look closer.** The run on GitHub: [Rust (fmt, clippy, test, wasm)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462617), [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-mcp/tests/stdio.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-mcp/tests/stdio.rs).

## An agent that asks for more than the limit is refused

**Passed** on 31 December 2026, on Linux, Windows and macOS.

**What was checked.** An agent may ask for up to 200 items at a time. The function that checks this was given 200, 201 and 0. It was also given a bookmark for the next page that belongs to another tool or to an older version of the case.

**What counts as a pass.** 200 is accepted. The others are refused, and none is quietly changed to an allowed number.

**What this does not show.** It tests the function, not each tool that uses it.

**To look closer.** The run on GitHub: [Rust (fmt, clippy, test, wasm)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462617), [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-agent/tests/tools.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-agent/tests/tools.rs).

## What an agent is sent to review a claim is refused when it is too large, and can be read in parts

**Passed** on 31 December 2026, on Linux, Windows and macOS.

**What was checked.** An agent asked for everything needed to review one claim, with a very long request text that made the answer larger than the limit of 64,000 bytes. It then asked for one part of the review at a time.

**What counts as a pass.** The whole answer is refused, and the refusal says its size and names the parts. Each part can be read by itself.

**What this does not show.** It covers this one kind of answer, and only the whole answer is held to the limit. One part is sent whatever its size, and in this test each part is over the limit too, because each repeats the long request text. An answer that has no parts, such as one for evidence, is also sent when it is over the limit.

**To look closer.** The run on GitHub: [Rust (fmt, clippy, test, wasm)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462617), [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-api/tests/agent.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-api/tests/agent.rs).

## An agent is sent no answer of a tool, resource or prompt larger than 1 MiB

**Passed** on 31 December 2026, on Linux, Windows and macOS.

**What was checked.** af-mcp is the program an AI agent reads a case through. One text of a sample case was made so long that the answer about it was just within 1 MiB, and then one character longer. This was done for a case af-mcp read from a file, and for one it reached in the desktop application.

**What counts as a pass.** The answer just within the limit is sent whole. The longer one is refused, with its size and the limit, and no part of it is sent.

**What this does not show.** It covers one question about one element. Every other answer in the same set of tests was measured too, and none was over the limit. The size counted is that of the whole line sent, the id of the agent's own request in it. Not held to the limit: the answers to initialize and to the requests for the lists of tools, resources and prompts, and a refusal that has to carry back an id of more than 500 KB.

**To look closer.** The run on GitHub: [Rust (fmt, clippy, test, wasm)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462617), [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-mcp/tests/stdio.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-mcp/tests/stdio.rs).

## An agent is sent no answer of a tool larger than 1 MiB from the web application

**Passed** on 31 December 2026, on Linux, Windows and macOS.

**What was checked.** An agent was connected to a stand-in for the web application, which gave an answer over 1 MiB to a question, and to a request that changes something.

**What counts as a pass.** Neither answer is sent. The question is refused, and the agent is told that the change was made.

**What this does not show.** The web application was a stand-in.

**To look closer.** The run on GitHub: [Rust (fmt, clippy, test, wasm)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462617), [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-mcp/tests/web.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-mcp/tests/web.rs).

## Asked with a name of 2 MiB, af-mcp answers an agent within 1 MiB

**Passed** on 31 December 2026, on Linux, Windows and macOS.

**What was checked.** An agent gave a name of 2 MiB: as a setting, which a refusal normally repeats, as a document to read, to be put in af-mcp's written instructions, and as a request af-mcp does not know. It also read the largest document that af-mcp offers.

**What counts as a pass.** Each request with the long name is refused in an answer within the limit, which says why. The document is sent, within the limit.

**What this does not show.** It covers one question, one document and one of the instructions.

**To look closer.** The run on GitHub: [Rust (fmt, clippy, test, wasm)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462617), [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-mcp/tests/stdio.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-mcp/tests/stdio.rs).

## A malformed request of 2 MiB is refused within 1 MiB

**Passed** on 31 December 2026, on Linux, Windows and macOS.

**What was checked.** An agent sent af-mcp requests of 2 MiB that are refused before af-mcp reads them, by an answer that repeats what was sent: a long text where a list of settings or of answers belongs, and an unknown version of the protocol. It also sent the same requests with a text of 500 characters.

**What counts as a pass.** Each long request is refused in an answer within the limit, with the same code as the short one, and for the unknown version with the same list of known versions. The refusals of the short requests repeat the text whole.

**What this does not show.** It covers three kinds of malformed request. No request had a long id: a refusal has to carry its id back, however long it is.

**To look closer.** The run on GitHub: [Rust (fmt, clippy, test, wasm)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462617), [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-mcp/tests/stdio.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-mcp/tests/stdio.rs).

## An agent whose change was made is not told that it was refused, however large the answer

**Passed** on 31 December 2026, on Linux, Windows and macOS.

**What was checked.** An agent filed a finding whose answer was over 1 MiB, on a case in a file and on one in the desktop application.

**What counts as a pass.** The answer is not sent. The agent is told that the finding was filed and not to file it again, and the finding is in the review once.

**What this does not show.** It covers one kind of change. That every tool that may change something is answered so is another check.

**To look closer.** The run on GitHub: [Rust (fmt, clippy, test, wasm)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462617), [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-mcp/tests/stdio.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-mcp/tests/stdio.rs).

## An agent that only asks what a change would do is refused an answer over 1 MiB

**Passed** on 31 December 2026, on Linux, Windows and macOS.

**What was checked.** An agent asked what a change to a case would do, without proposing it, where the answer was over 1 MiB. It then proposed the same change.

**What counts as a pass.** The question is refused, and nothing is proposed. The proposal is made, and the agent is told so.

**What this does not show.** It covers one kind of change, on a case in the desktop application.

**To look closer.** The run on GitHub: [Rust (fmt, clippy, test, wasm)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462617), [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-mcp/tests/stdio.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-mcp/tests/stdio.rs).

## An agent told that the user's decisions are too large to send can go on

**Passed** on 31 December 2026, on Linux, Windows and macOS.

**What was checked.** The user turned down a proposal with a note of 600,000 characters. The agent asked what the user had decided, was refused, and did as the refusal says. The user then turned down another proposal.

**What counts as a pass.** The first question is refused. After doing as it was told, the agent is told of the second decision alone.

**What this does not show.** It covers one kind of decision, in the desktop application. The long note itself cannot be read by the agent.

**To look closer.** The run on GitHub: [Rust (fmt, clippy, test, wasm)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462617), [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-mcp/tests/stdio.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-mcp/tests/stdio.rs).

## Every tool that may change something says that it was done when its answer is too large

**Passed** on 31 December 2026, on Linux, Windows and macOS.

**What was checked.** Each tool that an agent can use was given an answer over 1 MiB, in the part of af-mcp that decides what is sent.

**What counts as a pass.** A tool that only reads is refused. One that may change something is said to be done.

**What this does not show.** The tools themselves were not run. Which of them only read is taken from the list that the agent is given.

**To look closer.** The run on GitHub: [Rust (fmt, clippy, test, wasm)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462617), [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-mcp/src/lib.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-mcp/src/lib.rs).

## An agent reads the argument of a case in pages of a limited length

**Passed** on 31 December 2026, on Linux, Windows and macOS.

**What was checked.** An agent asked for the argument of a case with a small number of levels and of rows, and then for more of each than the limit allows.

**What counts as a pass.** No more levels or rows are sent than were asked for, and the next page starts with another row. A request over the limit is refused.

**What this does not show.** It limits the number of rows, not the length of the texts in them.

**To look closer.** The run on GitHub: [Rust (fmt, clippy, test, wasm)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462617), [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-api/tests/agent.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-api/tests/agent.rs).

## Text from a case reaches an agent only where case text is expected

**Passed** on 31 December 2026, on Linux, Windows and macOS.

**What was checked.** Text in a case could be written to look like instructions to an AI agent. Sample cases and their reviews had every text marked, and every tool was then called, on a file and in the application. Each answer, and the agent program's log, was searched for the marks.

**What counts as a pass.** The marks appear only in the parts of an answer that are meant for the case's content, and nowhere else.

**What this does not show.** It shows where the text appears. It does not show that an AI model will never follow it. The application was a stand-in, without its window.

**To look closer.** The run on GitHub: [Rust (fmt, clippy, test, wasm)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462617), [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-mcp/tests/stdio.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-mcp/tests/stdio.rs).

## An agent cannot write a false line into the log

**Passed** on 31 December 2026, on Linux, Windows and macOS.

**What was checked.** The agent program was called with a tool name that holds line breaks and hidden characters, made to look like a line of its log, and with a name of 1,000 letters.

**What counts as a pass.** Each is refused and logged on one line of its own, with nothing hidden in it, and the long name is cut.

**What this does not show.** It covers the name of a tool. Other texts in the log are a result of their own.

**To look closer.** The run on GitHub: [Rust (fmt, clippy, test, wasm)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462617), [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-mcp/tests/stdio.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-mcp/tests/stdio.rs).

## A program without the right key cannot connect to the desktop application

**Passed** on 31 December 2026, on Linux, Windows and macOS.

**What was checked.** The agent program connects to the desktop application with a secret key that the application makes. A connection was tried with a wrong key, and with the name of another running copy of the application.

**What counts as a pass.** Both are refused, and the right key is let in.

**What this does not show.** A program that can read the user's own files can read the key, and is then let in. The application was a stand-in that uses the same connection code.

**To look closer.** The run on GitHub: [Rust (fmt, clippy, test, wasm)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462617), [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-link/tests/link.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-link/tests/link.rs).

## The whole key is compared, not a part of it

**Passed** on 31 December 2026, on Linux, Windows and macOS.

**What was checked.** The function that compares keys was given the same key, one that differs in its last letter, one cut short, and an empty one.

**What counts as a pass.** Only the same key is accepted.

**What this does not show.** It tests the function with short examples. How long a comparison takes is not measured.

**To look closer.** The run on GitHub: [Rust (fmt, clippy, test, wasm)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462617), [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-link/tests/link.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-link/tests/link.rs).

## On Windows, no other user can reach the connection and its key

**Passed** on 31 December 2026, on Windows.

**What was checked.** The part of the desktop application that makes the connection for agents was started. Windows was then asked who may use the connection, and who may read the file with the key.

**What counts as a pass.** Windows names the user and its own system account, and nobody else.

**What this does not show.** An administrator of the computer can change these rights. The application was a stand-in that uses the same connection code.

**To look closer.** The run on GitHub: [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965). What does the checking: [crates/af-link/tests/link.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-link/tests/link.rs).

## On Windows, the connection for agents refuses other computers

**Passed** on 31 December 2026, on Windows.

**What was checked.** The connection was tried the way another computer on the network would reach it.

**What counts as a pass.** It is refused.

**What this does not show.** It was tried from the same computer, through its network name. The application was a stand-in that uses the same connection code.

**To look closer.** The run on GitHub: [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965). What does the checking: [crates/af-link/tests/link.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-link/tests/link.rs).

## On Linux and macOS, only the user can reach the connection and its key

**Passed** on 31 December 2026, on Linux and macOS.

**What was checked.** The part of the desktop application that makes the connection for agents was started. The rights to its folder, to the file with the key and to the connection were then read.

**What counts as a pass.** Each gives access to the user alone.

**What this does not show.** An administrator of the computer has access all the same. The application was a stand-in that uses the same connection code.

**To look closer.** The run on GitHub: [Rust (fmt, clippy, test, wasm)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462617), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-link/tests/link.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-link/tests/link.rs).

## In the desktop application, an agent reads and files only what the user allows

**Passed** on 31 December 2026, on Windows and macOS.

**What was checked.** An agent asked the desktop application to read the open case and to file findings, before and after the user had answered.

**What counts as a pass.** Before the user allows it, the agent is not even told the name of the case. What is allowed for one session does not hold for another, and reading, filing and saving are asked separately.

**What this does not show.** It covers one sample case, with the user's answers given by the test and not in the window.

**To look closer.** The run on GitHub: [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-desktop/tests/link.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-desktop/tests/link.rs).

## A permission to file findings is asked for separately and holds for one AI tool's name only

**Passed** on 31 December 2026, on Linux, Windows and macOS.

**What was checked.** An AI tool asked to file findings, and the answer was Always. The case was then replaced by another, and a second tool asked too.

**What counts as a pass.** The answer is kept for the first tool, and the other one must ask. The permission to file gives no permission to read.

**What this does not show.** A tool is known by the name it gives, and another program could give the same name.

**To look closer.** The run on GitHub: [Rust (fmt, clippy, test, wasm)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462617), [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-agent/tests/grants.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-agent/tests/grants.rs).

## A permission to read the case does not include the user's pattern library

**Passed** on 31 December 2026, on Linux, Windows and macOS.

**What was checked.** The rules for permissions were given several answers from a user: reading the case with and without the pattern library, Not now, a permission to file, and an end to the sharing.

**What counts as a pass.** The library may be read only when the user included it with a permission to read. It ends when the user stops it, or with the case.

**What this does not show.** It tests the rules alone. That a connected agent is held to them is shown by two other checks.

**To look closer.** The run on GitHub: [Rust (fmt, clippy, test, wasm)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462617), [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-agent/tests/grants.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-agent/tests/grants.rs).

## In the desktop application, an agent reads the pattern library only once the user allows it

**Passed** on 31 December 2026, on Windows and macOS.

**What was checked.** In the desktop application, a user let an agent read the case without the pattern library in one session, and with it in another. The agent asked for the library in both. The user then stopped sharing it.

**What counts as a pass.** The library is read only in the session where the user allowed it, and no longer in that session once the user stopped it.

**What this does not show.** The library had one pattern. The test gave the user's answers: no window was open.

**To look closer.** The run on GitHub: [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-desktop/tests/link.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-desktop/tests/link.rs).

## In the web application, an agent reads the pattern library only once the user allows it

**Passed** on 31 December 2026, on Linux, Windows and macOS.

**What was checked.** An agent was connected to a stand-in for the web page, which used the application's own core. The user let it read the case without the pattern library, then with it, and then stopped sharing it.

**What counts as a pass.** The library is hidden and refused, then read, and then hidden and refused again.

**What this does not show.** The library had one pattern. The real page in a browser was not used, and the test gave the user's answers.

**To look closer.** The run on GitHub: [Rust (fmt, clippy, test, wasm)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462617), [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-mcp/tests/web.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-mcp/tests/web.rs).

## Turning agents off stops listening for them and withdraws the permission to read

**Passed** on 31 December 2026, on Windows and macOS.

**What was checked.** An agent was allowed to read the case, and agents were then turned off in the desktop application.

**What counts as a pass.** The application reports that it no longer listens for agents, and the permission to read is gone.

**What this does not show.** No agent tried to use its connection afterwards. Only the permission to read was tried. AI tools the user has always allowed to file stay on that list, for when agents are turned on again.

**To look closer.** The run on GitHub: [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-desktop/tests/link.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-desktop/tests/link.rs).

## A connection that says nothing is closed

**Passed** on 31 December 2026, on Linux, Windows and macOS.

**What was checked.** A program connected to the desktop application's side of the connection and stayed silent.

**What counts as a pass.** The connection is closed when the time is up and not before, the event is reported, and a proper connection is still let in.

**What this does not show.** The time was shortened for the test.

**To look closer.** The run on GitHub: [Rust (fmt, clippy, test, wasm)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462617), [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-link/tests/link.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-link/tests/link.rs).

## Too many connections at once are refused

**Passed** on 31 December 2026, on Linux, Windows and macOS.

**What was checked.** With the limit set to two connections, a third was made.

**What counts as a pass.** The third is closed at once and reported. When one of the two ends, a new one is let in.

**What this does not show.** The limit was lowered for the test.

**To look closer.** The run on GitHub: [Rust (fmt, clippy, test, wasm)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462617), [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-link/tests/link.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-link/tests/link.rs).

## A message over the size limit closes the connection

**Passed** on 31 December 2026, on Linux, Windows and macOS.

**What was checked.** A message of exactly the largest size, 16 MiB, was sent to the desktop application's side of the connection, and then one that is one byte longer.

**What counts as a pass.** The first is read to its end. The second closes the connection and gets no answer.

**What this does not show.** It does not show how much memory a message of the largest size takes.

**To look closer.** The run on GitHub: [Rust (fmt, clippy, test, wasm)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462617), [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-link/tests/link.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-link/tests/link.rs).

## A change is never sent twice when the connection breaks

**Passed** on 31 December 2026, on Linux, Windows and macOS.

**What was checked.** The connection to the application was broken while an agent filed a finding, and again while it read the review.

**What counts as a pass.** The finding is sent once, and the agent is told that it may or may not have arrived. The reading is tried once more, and answered.

**What this does not show.** It covers one tool that changes something and one that reads. The application was a stand-in, without its window.

**To look closer.** The run on GitHub: [Rust (fmt, clippy, test, wasm)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462617), [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-mcp/tests/stdio.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-mcp/tests/stdio.rs).

## Another web site cannot connect to the agent program

**Passed** on 31 December 2026, on Linux, Windows and macOS.

**What was checked.** The agent program listens on the user's computer for the web application. Connections were tried as another site, as another program on the computer, as a page with no address, and under a false computer name.

**What counts as a pass.** Each is refused and logged. The web application's address is let in, and so is one that was added when the program was started.

**What this does not show.** A program on the computer that is not a browser can pretend to be the web application. It still needs the pairing code. Of the web application's two addresses, one was tried.

**To look closer.** The run on GitHub: [Rust (fmt, clippy, test, wasm)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462617), [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-mcp/tests/web.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-mcp/tests/web.rs).

## A released agent program accepts only the project's two web addresses

**Passed** on 31 December 2026, on Linux, Windows and macOS.

**What was checked.** The list of web addresses built into the agent program was read, as it is in a release and as it is during development.

**What counts as a pass.** A release has app.assurance-forge.com and daily.assurance-forge.com alone. The addresses used during development are in a development build only.

**What this does not show.** A user can add an address when starting the program.

**To look closer.** The run on GitHub: [Rust (fmt, clippy, test, wasm)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462617), [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-mcp/src/web.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-mcp/src/web.rs).

## A wrong pairing code is refused, and five wrong tries end the code

**Passed** on 31 December 2026, on Linux, Windows and macOS.

**What was checked.** Pages tried to connect with wrong pairing codes, five times in all. A page with the right code then tried.

**What counts as a pass.** Every wrong try is refused. After the fifth, the right code is refused too, until the user pairs again. No code is written to the log.

**What this does not show.** It covers tries one after another, not many at the same time.

**To look closer.** The run on GitHub: [Rust (fmt, clippy, test, wasm)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462617), [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-mcp/tests/web.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-mcp/tests/web.rs).

## A pairing code that is not used in time stops working

**Passed** on 31 December 2026, on Linux, Windows and macOS.

**What was checked.** A pairing code was given to the agent program, and a page used it after the time was up.

**What counts as a pass.** The page is refused, and the agent is told that the code has expired.

**What this does not show.** The time was shortened to one second for the test.

**To look closer.** The run on GitHub: [Rust (fmt, clippy, test, wasm)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462617), [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-mcp/tests/web.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-mcp/tests/web.rs).

## The agent program listens for the web application only after pairing

**Passed** on 31 December 2026, on Linux, Windows and macOS.

**What was checked.** The agent program was started, and its port on the computer was tried before pairing, after a code of the wrong form, and after a correct one.

**What counts as a pass.** Nothing answers until a code of the right form has been given.

**What this does not show.** It looks at one port, the one the web application uses.

**To look closer.** The run on GitHub: [Rust (fmt, clippy, test, wasm)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462617), [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-mcp/tests/web.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-mcp/tests/web.rs).

## In the web application, an agent reads and files only what the user allows

**Passed** on 31 December 2026, on Linux, Windows and macOS.

**What was checked.** An agent paired with a page asked to read the open case, to file a finding and a proposal, to save, and to read the files the case refers to.

**What counts as a pass.** Nothing of the case is given before the user allows it, and filing is asked for separately. What is filed changes nothing in the case. Saving and reading other files are refused.

**What this does not show.** The page was a stand-in for the web application, with the same core.

**To look closer.** The run on GitHub: [Rust (fmt, clippy, test, wasm)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462617), [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-mcp/tests/web.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-mcp/tests/web.rs).

## Too many unfinished connections to the agent program are refused

**Passed** on 31 December 2026, on Linux, Windows and macOS.

**What was checked.** Four connections were opened to the agent program that said nothing, and then twenty-one more.

**What counts as a pass.** The four are held, and each of the others is closed at once. When the four have timed out, a page can connect again.

**What this does not show.** A program that keeps opening connections can still keep a page from connecting.

**To look closer.** The run on GitHub: [Rust (fmt, clippy, test, wasm)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462617), [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-mcp/tests/web.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-mcp/tests/web.rs).

## The web application sends only a first greeting to a program that does not know the pairing code

**Passed** on 31 December 2026, on Windows.

**What was checked.** A program that poses as the agent program answered the web application, but had the wrong pairing code.

**What counts as a pass.** The web application sends nothing after its first greeting. It closes the connection and shows that the program was refused.

**What this does not show.** It uses a stand-in for the browser's connection. The greeting itself is sent before the other side has proved anything.

**To look closer.** The run on GitHub: [Interface (chromium 1/4)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163900024441). What does the checking: [ui/src/core/webAgents.test.ts](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/ui/src/core/webAgents.test.ts).

## Over the connection to the web application, a change is not sent twice

**Passed** on 31 December 2026, on Linux, Windows and macOS.

**What was checked.** An agent filed a finding, and the page closed the connection as the finding arrived. The page then connected again.

**What counts as a pass.** The agent is told that the connection was lost. The page is not sent the finding again, and the next request to read goes through.

**What this does not show.** It tries one kind of change, a finding. A stand-in was used for the page.

**To look closer.** The run on GitHub: [Rust (fmt, clippy, test, wasm)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462617), [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-mcp/tests/web.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-mcp/tests/web.rs).

## A message over the size limit closes the connection between a web page and the agent program

**Passed** on 31 December 2026, on Linux, Windows and macOS.

**What was checked.** Two messages were sent to the agent program the way the web application sends them: one of exactly the largest size allowed, 16 MiB, and one that is one byte larger.

**What counts as a pass.** The first is read and answered. For the larger one, the connection is closed without an answer.

**What this does not show.** It tries the first message of a connection, before pairing is complete. Messages in the other direction are not tried.

**To look closer.** The run on GitHub: [Rust (fmt, clippy, test, wasm)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462617), [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-mcp/tests/web.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-mcp/tests/web.rs).

## An agent cannot read a cited file outside the allowed folders

**Passed** on 31 December 2026, on Linux, Windows and macOS.

**What was checked.** A case can refer to files. An agent asked for files outside the folder the user allowed: by a path that climbs out, by a full path, through links, and on another computer.

**What counts as a pass.** Each is refused, a file that exists in the same way as one that does not, and no other computer is contacted.

**What this does not show.** It covers these ways out. That no computer is contacted is judged by the time the refusal takes.

**To look closer.** The run on GitHub: [Rust (fmt, clippy, test, wasm)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462617), [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-mcp/tests/cited_file.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-mcp/tests/cited_file.rs).

## On Windows, a link to another computer is refused before it is followed

**Passed** on 31 December 2026, on Windows.

**What was checked.** Following such a link would offer the user's sign-in to the other computer. Links to shared folders on other computers were placed inside an allowed folder, and an agent asked for files through them.

**What counts as a pass.** Each is refused, and too quickly for the other computer to have been contacted.

**What this does not show.** That it was not contacted is judged by the time.

**To look closer.** The run on GitHub: [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965). What does the checking: [crates/af-mcp/tests/cited_file.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-mcp/tests/cited_file.rs).

## A permission to read cited files is asked for separately and ends with the case

**Passed** on 31 December 2026, on Linux, Windows and macOS.

**What was checked.** An AI tool that was allowed to read the case asked to read the files it refers to. The user's different answers were tried, and the case was then replaced by another.

**What counts as a pass.** Reading the case does not allow reading its files. The permission holds for a session or while the case is open, and never longer.

**What this does not show.** It tests the rules for permissions, not the window that asks.

**To look closer.** The run on GitHub: [Rust (fmt, clippy, test, wasm)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462617), [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-agent/tests/grants.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-agent/tests/grants.rs).

## In the desktop application, cited files are read only after the user allows it

**Passed** on 31 December 2026, on Linux, Windows and macOS.

**What was checked.** An agent connected to the desktop application asked for files that the open case refers to.

**What counts as a pass.** The user is asked first for the case and then for its files. After that a file inside the allowed folders is read, and one outside is still refused. Another session must ask again.

**What this does not show.** The application was a stand-in with the same rules, without its window.

**To look closer.** The run on GitHub: [Rust (fmt, clippy, test, wasm)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462617), [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-mcp/tests/cited_file.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-mcp/tests/cited_file.rs).

## A cited file that is missing, too large or not text is refused

**Passed** on 31 December 2026, on Linux, Windows and macOS.

**What was checked.** An agent asked for cited files that do not exist, that are one byte over the limit of 1 MiB, that are not text, such as a PDF, and for one on a web site.

**What counts as a pass.** Each is refused with its reason. A text file of exactly the largest size is read.

**What this does not show.** It covers the kinds of file listed in the test. That the web site is not contacted is not measured.

**To look closer.** The run on GitHub: [Rust (fmt, clippy, test, wasm)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462617), [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-mcp/tests/cited_file.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-mcp/tests/cited_file.rs).

## A cited text file reaches the agent as content of the case

**Passed** on 31 December 2026, on Linux, Windows and macOS.

**What was checked.** An agent asked for text files that a case refers to, one of them in Japanese.

**What counts as a pass.** The answer holds exactly the file's text, in the part meant for content, with the file and the node it belongs to.

**What this does not show.** It does not show that an AI model will never follow instructions written in such a file.

**To look closer.** The run on GitHub: [Rust (fmt, clippy, test, wasm)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462617), [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-mcp/tests/cited_file.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-mcp/tests/cited_file.rs).

## A permission to save is asked for separately and ends with the case

**Passed** on 31 December 2026, on Linux, Windows and macOS.

**What was checked.** An AI tool that was allowed to read the case asked to save it. The user's different answers were tried, and the case was then replaced by another.

**What counts as a pass.** Reading does not allow saving, and saving does not allow filing. The permission holds for a session or while the case is open, and never longer.

**What this does not show.** It tests the rules for permissions, not the window that asks.

**To look closer.** The run on GitHub: [Rust (fmt, clippy, test, wasm)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462617), [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-agent/tests/grants.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-agent/tests/grants.rs).

## An agent's save writes only what the user has accepted

**Passed** on 31 December 2026, on Windows and macOS.

**What was checked.** A user edited a case and had a proposal open that was not accepted. An agent asked to save.

**What counts as a pass.** The user is asked first. The saved file has the user's edit and nothing of the open proposal. The security log says that the case and its review were saved, and has a line for each permission and each refusal.

**What this does not show.** It covers one edit and one open proposal, in the desktop application.

**To look closer.** The run on GitHub: [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-desktop/tests/link.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-desktop/tests/link.rs).

## An agent's save does not overwrite a file that another program changed

**Passed** on 31 December 2026, on Windows and macOS.

**What was checked.** In the desktop application, an agent was allowed to save. Another program then changed the case file, and the agent asked to save. The same was tried with another file in the place of the review report, and with a new case that has no file yet.

**What counts as a pass.** The save over the changed case file is refused, and that file is untouched. With another file in the place of the report, the case is saved, the review is not, and that other file is untouched. The new case is not saved: the user must do it.

**What this does not show.** The change was made before the save started. One made in the instant of the save is not noticed.

**To look closer.** The run on GitHub: [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-desktop/tests/link.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-desktop/tests/link.rs).

## The agent program connects only to an application that is really running

**Passed** on 31 December 2026, on Linux, Windows and macOS.

**What was checked.** The agent program looked for the application where none was running, where a crash had left a trace of one, and where one was running.

**What counts as a pass.** It finds only the running one, and removes the trace the crash left.

**What this does not show.** It covers one application at a time. The application was a stand-in that uses the same connection code.

**To look closer.** The run on GitHub: [Rust (fmt, clippy, test, wasm)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462617), [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-link/tests/link.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-link/tests/link.rs).

## When several applications run, the agent program does not choose one

**Passed** on 31 December 2026, on Linux, Windows and macOS.

**What was checked.** The agent program looked for the application while two were running.

**What counts as a pass.** It says that there are two and connects to neither. When one ends, it finds the other.

**What this does not show.** The two were made by the test, in one program.

**To look closer.** The run on GitHub: [Rust (fmt, clippy, test, wasm)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462617), [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-link/tests/link.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-link/tests/link.rs).

## No tool lets an agent accept, reject or apply a proposal

**Passed** on 31 December 2026, on Linux, Windows and macOS.

**What was checked.** The list of everything an agent can ask Assurance Forge to do was compared with a fixed list kept in the project.

**What counts as a pass.** The two lists are the same, tool for tool. The fixed list has no tool named for accepting, rejecting or applying a proposal.

**What this does not show.** It compares the names of the tools. What each one does is shown by other results.

**To look closer.** The run on GitHub: [Rust (fmt, clippy, test, wasm)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462617), [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-agent/tests/tools.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-agent/tests/tools.rs).

## With every permission given, nothing an agent calls changes the case or decides a proposal

**Passed** on 31 December 2026, on Windows and macOS.

**What was checked.** In the desktop application, an agent was given every permission there is, and one of its proposals waited for the user. The agent then used every tool it has, twice. Each tool was answered, not refused, at least once, but for three. It also asked for the user's own actions: accept, reject, undo, redo and restore.

**What counts as a pass.** After each call the open case, its file and the whole waiting proposal are as before. When the user accepts the proposal, its one text changes in the case and nothing else.

**What this does not show.** It covers one case and a few ways to call each tool. Those three answer only outside an open desktop application: to list files, open a file and pair with a browser. No window was open: the test gave the user's answers and accepted the proposal itself. That each tool does its own work is shown by its own tests.

**To look closer.** The run on GitHub: [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-desktop/tests/link.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-desktop/tests/link.rs).

## A proposal cannot hold an action that belongs to the user

**Passed** on 31 December 2026, on Linux, Windows and macOS.

**What was checked.** A proposal is a list of edits. One was given an edit and also the restoring of a recovery copy, which is for the user alone.

**What counts as a pass.** The proposal is refused with that action, and accepted with the edit alone.

**What this does not show.** The action tried is Restore. The others the rule covers are not tried one by one.

**To look closer.** The run on GitHub: [Rust (fmt, clippy, test, wasm)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462617), [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-review/tests/proposals.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-review/tests/proposals.rs).

## A person's proposal changes the case only when it is accepted

**Passed** on 31 December 2026, on Chromium (Windows), Firefox (Windows) and WebKit (Windows).

**What was checked.** In the web application, a person made a proposal, looked at its preview and closed it, twice, and then accepted it. After each step the case was read.

**What counts as a pass.** The case is unchanged after each preview, and changes when Accept is pressed.

**What this does not show.** It covers one proposal that changes one text.

**To look closer.** The run on GitHub: [Interface (chromium 3/4)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163900024450), [Interface (firefox 3/4)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163900024670), [Interface (webkit 3/4)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163900024446). What does the checking: [ui/e2e/proposal-boundary.spec.ts](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/ui/e2e/proposal-boundary.spec.ts).

## An agent's proposal changes the case only when the user accepts it

**Passed** on 31 December 2026, on Chromium (Windows), Firefox (Windows) and WebKit (Windows).

**What was checked.** In the web application, an agent filed a proposal. The user looked at its preview and closed it, twice, and then accepted it. After each step the case was read.

**What counts as a pass.** The case is unchanged when the proposal arrives and after each preview, and changes when the user presses Accept.

**What this does not show.** It covers one proposal that changes one text. The agent was a stand-in.

**To look closer.** The run on GitHub: [Interface (chromium 3/4)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163900024450), [Interface (firefox 3/4)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163900024670), [Interface (webkit 3/4)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163900024446). What does the checking: [ui/e2e/proposal-boundary.spec.ts](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/ui/e2e/proposal-boundary.spec.ts).

## In the desktop application, an accepted proposal is applied and can be saved at once with its review

**Passed** on 31 December 2026, on Windows and macOS.

**What was checked.** In the desktop application, a proposal was made and accepted, and the save that can follow an accept was then made.

**What counts as a pass.** The accept changes the case. The case file is written anew, nothing is left unsaved, and the review file says that the proposal was accepted.

**What this does not show.** The test accepted the proposal itself: no window was open and no button was pressed. That the case is unchanged before the accept is shown by another check. The user's setting for saving at once was not used.

**To look closer.** The run on GitHub: [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-desktop/src/tests/agents.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-desktop/src/tests/agents.rs).

## The desktop application and the web application give the same answers, also when a proposal is accepted

**Passed** on 31 December 2026, on Windows (compared on Linux).

**What was checked.** The same steps were run in the real desktop application on Windows and in the web application in a browser: opening, editing and saving cases, and making, closing, accepting, undoing and rejecting proposals. Every answer and every saved file was then compared.

**What counts as a pass.** All answers and saved files are the same, apart from differences the project has written down.

**What this does not show.** It shows that the two are alike, not that they are right: the checks of the web application look at that. The steps call the application directly, so no button was pressed. The desktop application was a test build, not a release. The browser was Chromium. The connection to AI tools, exports, the pattern library and the list of recent files are not compared.

**To look closer.** The run on GitHub: [Contract (desktop and browser answer alike)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163911951480). What does the checking: [.github/workflows/ci.yml](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/.github/workflows/ci.yml).

## An agent that only tries out a proposal files nothing

**Passed** on 31 December 2026, on Windows and macOS.

**What was checked.** An agent that was allowed to read the case, and not to file, asked what a proposal would do.

**What counts as a pass.** It gets an answer, no proposal is filed, and the user is asked nothing.

**What this does not show.** It covers one proposal, in the desktop application.

**To look closer.** The run on GitHub: [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-desktop/tests/link.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-desktop/tests/link.rs).

## A saved review says which AI tool filed a finding

**Passed** on 31 December 2026, on Linux, Windows and macOS.

**What was checked.** A review with a finding from an AI tool and one from a person was saved and opened again.

**What counts as a pass.** The first finding still names the tool, and the second names none.

**What this does not show.** The name is the one the tool gives itself.

**To look closer.** The run on GitHub: [Rust (fmt, clippy, test, wasm)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462617), [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-review/tests/reports.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-review/tests/reports.rs).

## A finding is marked with the AI tool that filed it

**Passed** on 31 December 2026, on Linux, Windows and macOS.

**What was checked.** An agent filed a finding on what it had been given to read. The review and the list of problems were then read. The case was then changed, and the agent tried to file from what it had read before.

**What counts as a pass.** Both name the agent. The filing from before the change is refused, so that the agent reads the case again. So is a page of the review from before a later filing.

**What this does not show.** The name is the one the agent gives itself.

**To look closer.** The run on GitHub: [Rust (fmt, clippy, test, wasm)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462617), [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-api/tests/agent.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-api/tests/agent.rs).

## A proposal says which AI tool filed it

**Passed** on 31 December 2026, on Linux, Windows and macOS.

**What was checked.** An agent tried out a proposal and then filed it. The review was read as the user and as the agent see it.

**What counts as a pass.** Trying it out files nothing. The filed proposal is marked with the name of the AI tool, and the case is unchanged.

**What this does not show.** The name is the one the AI tool gives itself. It covers one proposal.

**To look closer.** The run on GitHub: [Rust (fmt, clippy, test, wasm)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462617), [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-api/tests/agent.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-api/tests/agent.rs).

## A record that nothing was found says which AI tool made it

**Passed** on 31 December 2026, on Linux, Windows and macOS.

**What was checked.** An agent marked one part of a review as done with nothing found, and then a part that does not exist.

**What counts as a pass.** The first record has the name of the AI tool, both for the user and for the agent. The second is refused.

**What this does not show.** The name is the one the AI tool gives itself. A record made after the case has changed is not tried here.

**To look closer.** The run on GitHub: [Rust (fmt, clippy, test, wasm)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462617), [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-api/tests/agent.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-api/tests/agent.rs).

## A proposal about something that has changed since the agent read it is refused

**Passed** on 31 December 2026, on Linux, Windows and macOS.

**What was checked.** An agent read a case, and the user then changed one goal. The agent proposed to add evidence to that goal, and to another goal that had not changed.

**What counts as a pass.** The proposal about the changed goal is refused, and the answer names the goal. The other one is accepted for the user to decide on. Once the agent has the new state of the case, the first is taken too.

**What this does not show.** It covers one kind of change and one kind of proposal.

**To look closer.** The run on GitHub: [Rust (fmt, clippy, test, wasm)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462617), [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-api/tests/older_state.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-api/tests/older_state.rs).

## What an agent found in a case that has changed since it read it is refused

**Passed** on 31 December 2026, on Linux, Windows and macOS.

**What was checked.** An agent read a goal to review it. The user then changed the text of that goal, or of another one. The agent then reported what it found: a problem, no problem, no reason to doubt, a guideline judged, and an earlier problem that still applies or no longer does. It also reported on two goals in one request, having read both before the change, and since the change both or only one of them again.

**What counts as a pass.** Every report is refused as made from an older state of the case, and the review is as it was before. Once the agent has read the goal again, its report is taken. Of two goals in one request, only what was read again is taken.

**What this does not show.** It covers one sample case, and changes of one kind: the text of a goal. An agent that corrects or withdraws a problem it reported itself does not say which state of the case it read, and is not refused.

**To look closer.** The run on GitHub: [Rust (fmt, clippy, test, wasm)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462617), [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-api/tests/older_state.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-api/tests/older_state.rs).

## Turning agents on and off is written to the security log

**Passed** on 31 December 2026, on Windows and macOS.

**What was checked.** In the desktop application, agents were turned on and off, and the log was read. Turning them on was also tried when it could not succeed, and when they were on already.

**What counts as a pass.** The log has one line for on and one for off, each with its time, and none for what changed nothing.

**What this does not show.** The log is a file the user can change.

**To look closer.** The run on GitHub: [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-desktop/tests/link.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-desktop/tests/link.rs).

## What an agent was allowed and what it filed is logged, without the case's text

**Passed** on 31 December 2026, on Windows and macOS.

**What was checked.** In the desktop application, an agent asked to read and to file, was allowed both, and filed a finding. The log was then read.

**What counts as a pass.** Each permission, the refused try and the filing have a line with the time and the agent. No text of the case, of the finding or of its file's name is in the log.

**What this does not show.** It covers one agent and one finding. The log is a file the user can change.

**To look closer.** The run on GitHub: [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-desktop/tests/link.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-desktop/tests/link.rs).

## Programs that connect to the desktop application as an agent, or are refused, are written to the security log

**Passed** on 31 December 2026, on Windows and macOS.

**What was checked.** Programs connected to the desktop application's connection for agents: two that were let in, one with a wrong key, one that said nothing, and one that was too many.

**What counts as a pass.** The security log has one line for each, with the time and what happened.

**What this does not show.** It covers the desktop application. The web application keeps no log. The test started the connection itself, with a shorter wait and a lower limit than the application has. A program that connects and leaves without a word is not logged.

**To look closer.** The run on GitHub: [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-desktop/tests/link.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-desktop/tests/link.rs).

## Each request of an agent for a cited file is written to the security log

**Passed** on 31 December 2026, on Windows and macOS.

**What was checked.** In the desktop application, an agent asked for files that the case cites: before the user allowed it, after, and once for a web address.

**What counts as a pass.** The log has a line for each request and for each permission, and the reason for each refusal. It does not have the file's name or place, or the name of the case.

**What this does not show.** It covers one case in the desktop application. The web application keeps no log.

**To look closer.** The run on GitHub: [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-desktop/tests/link.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-desktop/tests/link.rs).

## The agent program logs each call and each refusal, and never its key

**Passed** on 31 December 2026, on Linux, Windows and macOS.

**What was checked.** Several calls were made to the agent program, among them some it refuses, on a file and through the application. Its log was then read.

**What counts as a pass.** Each call has a line of its own with the agent, and each refusal its reason. The secret key for the connection is not in the log.

**What this does not show.** The agent program hands its log to the AI tool that started it. Whether it is kept is up to that tool.

**To look closer.** The run on GitHub: [Rust (fmt, clippy, test, wasm)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462617), [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-mcp/tests/stdio.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-mcp/tests/stdio.rs).

## No Rust library has a vulnerability on RustSec's list; its warnings are not counted

**Passed** on 31 December 2026, on Linux.

**What was checked.** The exact versions of all the Rust libraries the program is built from were compared with the public list of known vulnerabilities, RustSec. It was also checked that one library that nobody maintains any more, chrono, is in no part of the program.

**What counts as a pass.** No library matches an entry that RustSec lists as a vulnerability, and no exception is made for one. None has been withdrawn, but for field-offset 0.3.6, let through under issue #1859. chrono is not used.

**What this does not show.** It covers what was known that day. A warning that a library is unsafe in some uses, or no longer maintained, is reported here only for libraries the program uses directly. Two are known among the others, both on Linux: glib, which has a memory safety fault, and proc-macro-error, which nobody maintains. The check against OSV lists both as exceptions, with the reasons. One withdrawn version is let through, on Linux: field-offset 0.3.6, which has a memory safety fault that RustSec did not list on 27 December 2026. A search of the sources that day found no use of the faulty function; this check does not look for one. It is to be replaced by hand once the repaired version is a week old, on 3 January 2027 (issue #1859): this check does not fail when that is late.

**To look closer.** The run on GitHub: [Rust dependencies (cargo-deny)](https://github.com/lasrod/assurance-forge/actions/runs/52936799921/job/163892852388). What does the checking: [.github/workflows/security.yml](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/.github/workflows/security.yml).

## Every Rust library comes from the official library site

**Passed** on 31 December 2026, on Linux.

**What was checked.** For each Rust library the program is built from, the place it is fetched from was read.

**What counts as a pass.** All of them come from crates.io, the official site for Rust libraries.

**What this does not show.** It says where a library comes from, not that the library is safe.

**To look closer.** The run on GitHub: [Rust dependencies (cargo-deny)](https://github.com/lasrod/assurance-forge/actions/runs/52936799921/job/163892852388). What does the checking: [deny.toml](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/deny.toml).

## No library with an unexplained known vulnerability is used

**Passed** on 31 December 2026, on Linux.

**What was checked.** The exact versions of all the libraries, those in Rust and those of the interface, the website and the deployment, were compared with OSV, a public database of known vulnerabilities.

**What counts as a pass.** None has a known vulnerability, but for the exceptions the project has written down.

**What this does not show.** It covers what was known that day. There are three exceptions, each with a reason and an end date. glib, in the Linux application, has a known memory safety fault in a part the project's own code does not use. proc-macro-error, used only to build the Linux application, and chrono, which is not used, are no longer maintained.

**To look closer.** The run on GitHub: [Known vulnerabilities (osv-scanner)](https://github.com/lasrod/assurance-forge/actions/runs/52936799921/job/163892852472). What does the checking: [.github/workflows/security.yml](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/.github/workflows/security.yml).

## Every library of the interface is fixed to one exact version that the official site has signed

**Passed** on 31 December 2026, on Linux.

**What was checked.** The interface, the website and what deploys the web application use libraries from npm, the official site for them. The project's lists of those libraries were read. For each library, the exact version and its checksum were compared with the signature npm gives.

**What counts as a pass.** Every library in the lists has one exact version and a checksum that npm signed. A list written in a way the check does not know is refused.

**What this does not show.** It shows that each library in the lists is one that npm published and signed, not that it is safe or that it is the one the project meant to choose. That each build uses the lists, and that the check runs on every change, is not shown here.

**To look closer.** The run on GitHub: [Known vulnerabilities (osv-scanner)](https://github.com/lasrod/assurance-forge/actions/runs/52936799921/job/163892852472). What does the checking: [ui/scripts/npm-signatures.mjs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/ui/scripts/npm-signatures.mjs).

## Every Rust library is fixed to one exact version, and none is in its first week apart from named exceptions

**Passed** on 31 December 2026, on Linux.

**What was checked.** The project's list of Rust libraries was read. For each library, the exact version and its checksum were compared with the official site, crates.io, and so was the day it was published. The libraries from npm had their days checked too, apart from the maintainer's own.

**What counts as a pass.** Every Rust library has one exact version with the checksum crates.io has. Every version was published at least seven days before, apart from the maintainer's own libraries and versions that repair a known vulnerability.

**What this does not show.** It does not show that a library is safe: harmful code may be found later than the first week. That the check runs on every change is not shown here.

**To look closer.** The run on GitHub: [Known vulnerabilities (osv-scanner)](https://github.com/lasrod/assurance-forge/actions/runs/52936799921/job/163892852472). What does the checking: [ui/scripts/new-versions.mjs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/ui/scripts/new-versions.mjs).

## A list of all the parts the software is made of was made

**Passed** on 31 December 2026, on Linux.

**What was checked.** A software bill of materials lists every library a program is built from. One was made for each part of the program, for the interface, for the website and for what deploys the web application.

**What counts as a pass.** The lists are made without an error. That of the agents' connection has a library that only Windows uses, which shows that the lists are not of Linux alone.

**What this does not show.** The lists are kept for 90 days. Those of a release are kept with it.

**To look closer.** The run on GitHub: [SBOM (CycloneDX)](https://github.com/lasrod/assurance-forge/actions/runs/52936799921/job/163892852540). What does the checking: [.github/workflows/security.yml](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/.github/workflows/security.yml).

## The review guidelines built into the application are the intended version

**Passed** on 31 December 2026, on Linux, Windows and macOS.

**What was checked.** The guidelines the application reviews a case against, SCCG, are built into it. Their version, their number and some of their content were read.

**What counts as a pass.** They are version 0.17.0, with its 46 guidelines and 7 kinds of review.

**What this does not show.** It compares the version and counts, not every word.

**To look closer.** The run on GitHub: [Rust (fmt, clippy, test, wasm)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462617), [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-sccg/tests/catalogue.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-sccg/tests/catalogue.rs).

## The review guidelines built into the application are, to the last character, those of the recorded release

**Passed** on 31 December 2026, on Linux, Windows and macOS.

**What was checked.** The checksum of the guidelines built into the application was compared with the one that their release gives in two places. A checksum changes when any character does.

**What counts as a pass.** All of them are the same, and the version is the release's.

**What this does not show.** The release's checksums are read from copies kept in the project. That those copies are the real ones is shown by another check.

**To look closer.** The run on GitHub: [Rust (fmt, clippy, test, wasm)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462617), [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-sccg/tests/release.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-sccg/tests/release.rs).

## The review guidelines in the project are the ones their own project released

**Passed** on 31 December 2026, on Linux.

**What was checked.** The released guidelines were downloaded from GitHub, with their checksums and the signed proof of where they were made. They were compared with the copy the application is built from.

**What counts as a pass.** The proof is valid, and the two copies have the same checksum.

**What this does not show.** It says that the text is the released one, not that the guidelines are good. The proof relies on GitHub.

**To look closer.** The run on GitHub: [SCCG release (attestation, hashes)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462626). What does the checking: [.github/workflows/ci.yml](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/.github/workflows/ci.yml).

## Damaged review guidelines, or ones in an unknown format, are refused

**Passed** on 31 December 2026, on Linux, Windows and macOS.

**What was checked.** The guidelines were changed in one way at a time: another version of their format, a review without its subject, a guideline left out or named twice, and others like them.

**What counts as a pass.** The unchanged guidelines are read, and so are ones in a later small revision of the same format. Every other changed version is refused.

**What this does not show.** It covers the kinds of change listed in the test. A changed wording would not be noticed here.

**To look closer.** The run on GitHub: [Rust (fmt, clippy, test, wasm)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462617), [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-sccg/tests/catalogue.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-sccg/tests/catalogue.rs).

## Every outside step in the project's automation is fixed to one exact version

**Passed** on 31 December 2026, on Linux, Windows and macOS.

**What was checked.** The project is built and checked by automatic steps on GitHub, many of them written by others. The files that describe them were read for every step from outside, and for a name written in a form that the check does not read.

**What counts as a pass.** Each names one exact version by its commit, which its author cannot change afterwards. No name is in a form the check does not read.

**What this does not show.** It covers the steps the project names itself, not what those steps use in turn, nor the container images some of them run.

**To look closer.** The run on GitHub: [Rust (fmt, clippy, test, wasm)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462617), [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/xtask/tests/workflows.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/xtask/tests/workflows.rs).

## No part of the project's automation may write with GitHub's key unless it is listed as needing to

**Passed** on 31 December 2026, on Linux, Windows and macOS.

**What was checked.** GitHub gives each run of the automation a temporary key. The files of the automation were read for what each part may write with it. The check was also tried on a file changed in 40 ways, to give a part more or to say it in another form, and on one that gives a part what is not on the list.

**What counts as a pass.** Every file starts from a key that writes nothing. Each part that may write is on a list in the test, and its file says beside it what it needs that for. Each changed file is refused, and what is not on the list is found.

**What this does not show.** A person decided that each part on the list needs what it is given; the test cannot. What an outside step does with the key is not checked.

**To look closer.** The run on GitHub: [Rust (fmt, clippy, test, wasm)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462617), [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/xtask/tests/workflows.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/xtask/tests/workflows.rs).

## No password or key was found in the project's files or their history

**Passed** on 31 December 2026, on Linux.

**What was checked.** The history of the project's files, on all its branches, was searched for what looks like a password or a secret key.

**What counts as a pass.** None is found, but for what the project has listed as harmless, each with a reason.

**What this does not show.** The search is by pattern, so a secret of an unusual form could be missed. Pictures, fonts, office documents, programs and some lists of libraries are skipped by the tool.

**To look closer.** The run on GitHub: [Secrets in the history (gitleaks)](https://github.com/lasrod/assurance-forge/actions/runs/52936799921/job/163892852376). What does the checking: [.github/workflows/security.yml](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/.github/workflows/security.yml).

## The automation that builds a release is given none of the project's stored passwords or keys

**Passed** on 31 December 2026, on Linux, Windows and macOS.

**What was checked.** GitHub can store passwords and keys, and give them to the project's automation. All the files of that automation were read for any use of them. The check was also tried on a file changed to use one, in five ways.

**What counts as a pass.** Only the steps that put the web application on its addresses use a stored password or key. Each changed file is noticed.

**What this does not show.** GitHub also gives each run a temporary key of its own, which is not looked for. The files of a release were not searched for passwords or keys.

**To look closer.** The run on GitHub: [Rust (fmt, clippy, test, wasm)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462617), [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/xtask/tests/web_hosting.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/xtask/tests/web_hosting.rs).

## The installers have no update channel and claim only their own file type

**Passed** on 31 December 2026, on Linux.

**What was checked.** An update channel could replace the application, and a claim to a file type could take over another tool's files. The settings the installers are made from were read. The check of file types was also tried on settings for the Linux package that break its rules.

**What counts as a pass.** The settings turn on no update channel, and .sacm is the only file type claimed. The Linux settings that break a rule are refused.

**What this does not show.** It reads the settings, and not the finished installers or the program's code. The rule against an update channel was not itself tried on settings that break it.

**To look closer.** The run on GitHub: [Desktop configuration (CSP, capabilities)](https://github.com/lasrod/assurance-forge/actions/runs/52936799921/job/163892852414). What does the checking: [.github/scripts/check_tauri_config.py](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/.github/scripts/check_tauri_config.py).

## The Windows installer's steps for file types are set up for .sacm

**Passed** on 31 December 2026, on Windows and macOS.

**What was checked.** The Windows installer has steps of its own. Some put back what .sacm files opened with before. The file with those steps, and the settings that point to it, were read.

**What counts as a pass.** All four steps are there. The one file type the application claims is .sacm, and the steps use the same name for it as the settings do.

**What this does not show.** It reads the steps, and does not install or remove the application. It does not check that the steps do nothing else. They also replace the agent program, and when the application is removed they take that program out of the settings of the user's AI tools.

**To look closer.** The run on GitHub: [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-desktop/tests/packaging.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-desktop/tests/packaging.rs).

## The reviewing agent in the plugin may only read a case and file findings

**Passed** on 31 December 2026, on Linux, Windows and macOS.

**What was checked.** The plugin for Claude Code has an agent that reviews a case. The list of what that agent may use was read.

**What counts as a pass.** It names only Assurance Forge's own tools for reading and for filing findings, and none for proposing changes, opening another case or saving.

**What this does not show.** The AI tool enforces the list, and this result does not show that it does.

**To look closer.** The run on GitHub: [Rust (fmt, clippy, test, wasm)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462617), [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-mcp/tests/distribution.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-mcp/tests/distribution.rs).

## A plugin that gives an agent more than the agent program's tools would be noticed

**Passed** on 31 December 2026, on Linux, Windows and macOS.

**What was checked.** The plugin was changed in one way at a time: an action that starts by itself, another source of tools, a start command that is not the agent program, a command hidden in its instructions, a stray file, and others like them.

**What counts as a pass.** Each changed plugin is refused with the reason.

**What this does not show.** It covers the changes listed in the test. What the plugin asks an agent to do in plain words is read by a person and an agent, and not by this check.

**To look closer.** The run on GitHub: [Rust (fmt, clippy, test, wasm)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462617), [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/xtask/src/distribution.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/xtask/src/distribution.rs).

## The bundle for Claude Desktop starts the agent program and offers only its tools

**Passed** on 31 December 2026, on Linux, Windows and macOS.

**What was checked.** The bundle was put together as it is for a release and started as its settings say. It was then asked for its tools.

**What counts as a pass.** The agent program answers, and its tools are exactly those the bundle lists.

**What this does not show.** It was started by the test, not by Claude Desktop.

**To look closer.** The run on GitHub: [Rust (fmt, clippy, test, wasm)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462617), [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-mcp/tests/distribution.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-mcp/tests/distribution.rs).

## The project's code was analysed for security mistakes

**Passed** on 31 December 2026, on Linux.

**What was checked.** GitHub's analysis tool, CodeQL, read the whole Rust and TypeScript code with its larger set of security rules.

**What counts as a pass.** The analysis runs to its end for both languages, and its findings are handed over to the project.

**What this does not show.** It passes also when the analysis finds something: what it finds is a list on GitHub that a person decides on. A tool like this does not find every mistake. Scripts in other languages, and the files that describe the automatic steps, are not read. This run was made once the change was in the main version. That each change is analysed before that is a rule set on GitHub, which this does not show.

**To look closer.** The run on GitHub: [CodeQL (rust)](https://github.com/lasrod/assurance-forge/actions/runs/52936799921/job/163892852283), [CodeQL (javascript-typescript)](https://github.com/lasrod/assurance-forge/actions/runs/52936799921/job/163892851922). What does the checking: [.github/workflows/security.yml](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/.github/workflows/security.yml).

## The random-input tests are ready to run, and the known inputs pass

**Passed** on 31 December 2026, on Linux.

**What was checked.** The five tests that feed random input to the program were built, and each was run once over its collection of known inputs.

**What counts as a pass.** All five are built, and none of the known inputs makes the program fail.

**What this does not show.** No random input is tried here. That is a result of its own, made each week.

**To look closer.** The run on GitHub: [Fuzz targets (build and seeds)](https://github.com/lasrod/assurance-forge/actions/runs/52936799921/job/163892852429). What does the checking: [.github/workflows/security.yml](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/.github/workflows/security.yml).

## The built interface has none of the switches made for the tests

**Passed** on 31 December 2026, on Windows.

**What was checked.** The tests use hidden switches, such as one for a pretended agent. The interface was built much as it is for a release, and its scripts, pages, styles and other text files were searched for their names.

**What counts as a pass.** None of the names is found.

**What this does not show.** It finds the switches on its list. One that nobody added to the list would be missed. The compiled core of the program, images and fonts are not searched.

**To look closer.** The run on GitHub: [Interface (chromium 1/4)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163900024441). What does the checking: [ui/scripts/check-dist.mjs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/ui/scripts/check-dist.mjs).

## The desktop application and the agent program ignore the settings made for the tests

**Passed** on 31 December 2026, on Linux, Windows and macOS.

**What was checked.** The tests can change some limits through settings of the computer. The source code of the desktop application, the agent program and the link between them was searched for each place that reads such a setting.

**What counts as a pass.** There is one such place, and it is left out of every build but the one for the tests.

**What this does not show.** The search is by name, so an unusual way could be missed. The separate program that connects AI tools, Assurance Forge Connect, is not searched.

**To look closer.** The run on GitHub: [Rust (fmt, clippy, test, wasm)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462617), [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-link/tests/test_variables.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-link/tests/test_variables.rs).

## On Windows, a release build keeps its page locked down while it runs

**Passed** on 31 December 2026, on Windows.

**What was checked.** The desktop application was built as for a release and started with a page that tries what it must not do: send a form, change its base address, load an object, show itself in a frame, and open the developer tools. A build in the state of a release that lacks a needed setting was also tried.

**What counts as a pass.** Everything the page tries is blocked, and there are no developer tools to open. The build without the setting is refused, so that no release can load a page from the development server.

**What this does not show.** It was tried on Windows alone, with a page made for the check and not the real interface. Loading a script from elsewhere, or connecting elsewhere, was not tried, nor were the key and the menu that open developer tools.

**To look closer.** The run on GitHub: [Desktop (Windows build and smoke test)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462851). What does the checking: [.github/workflows/ci.yml](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/.github/workflows/ci.yml).

## A weaker policy for the desktop application's page would be noticed

**Passed** on 31 December 2026, on Linux.

**What was checked.** The check of the page's policy was given policies that lack one of four required rules, or have it in a weaker form.

**What counts as a pass.** Each of the eight weaker policies is refused, and the correct one passes.

**What this does not show.** It tests the check. The policy itself is a result of its own.

**To look closer.** The run on GitHub: [Desktop configuration (CSP, capabilities)](https://github.com/lasrod/assurance-forge/actions/runs/52936799921/job/163892852414). What does the checking: [.github/scripts/test_check_tauri_config.py](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/.github/scripts/test_check_tauri_config.py).

## Turning on developer tools in a release would be noticed

**Passed** on 31 December 2026, on Linux.

**What was checked.** Developer tools would let someone look into the page and change it. The check of the desktop application's settings was given seven settings files that turn them on in different ways.

**What counts as a pass.** Each is refused, and the project's own files pass.

**What this does not show.** It covers these seven ways.

**To look closer.** The run on GitHub: [Desktop configuration (CSP, capabilities)](https://github.com/lasrod/assurance-forge/actions/runs/52936799921/job/163892852414). What does the checking: [.github/scripts/test_check_tauri_config.py](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/.github/scripts/test_check_tauri_config.py).

## Every piece of evidence in this case exists in the project

**Passed** on 31 December 2026, on Linux, Windows and macOS.

**What was checked.** For each piece of evidence in this security case, the file it comes from was opened and the named part looked for.

**What counts as a pass.** Every part is found.

**What this does not show.** It shows that the evidence is there, not that it supports its claim. That is for a reader to judge. It is of the case as it was in the version tested, which is earlier than the case that cites this result.

**To look closer.** The run on GitHub: [Rust (fmt, clippy, test, wasm)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462617), [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-api/tests/security_case.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-api/tests/security_case.rs).

## Assurance Forge finds no problem in this case

**Passed** on 31 December 2026, on Linux, Windows and macOS.

**What was checked.** This security case was opened in Assurance Forge, and its list of problems was read.

**What counts as a pass.** The list is empty.

**What this does not show.** The application checks the form of a case, such as missing links and undefined abbreviations. Claims that have no evidence yet, and challenges to the argument, are not counted as problems, and this case has both. It does not judge whether the argument convinces. It is of the case as it was in the version tested, which is earlier than the case that cites this result.

**To look closer.** The run on GitHub: [Rust (fmt, clippy, test, wasm)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462617), [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-api/tests/security_case.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-api/tests/security_case.rs).

## This case does not change when Assurance Forge opens and saves it

**Passed** on 31 December 2026, on Linux, Windows and macOS.

**What was checked.** The file of this case was opened and written again by the core, the part of the application that reads and writes cases.

**What counts as a pass.** What is written is the same as the file, to the last character.

**What this does not show.** The case was not edited in between, and it was not written to a disk. It covers this version of the case.

**To look closer.** The run on GitHub: [Rust (fmt, clippy, test, wasm)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462617), [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-api/tests/security_case.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-api/tests/security_case.rs).

## A link from the application's list of changes opens only when it has one of the expected forms

**Passed** on 31 December 2026, on Windows and macOS.

**What was checked.** The desktop application was asked to open three links of the forms its list of changes uses, and seventeen that are nearly right, such as one that carries extra text or goes to another project.

**What counts as a pass.** The three are let through, and each of the others is refused.

**What this does not show.** It covers these addresses. That the browser opens the page is not shown here.

**To look closer.** The run on GitHub: [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-desktop/tests/address.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-desktop/tests/address.rs).

## A link said to be from the application's list of changes is refused when it is not in that list

**Passed** on 31 December 2026, on Windows and macOS.

**What was checked.** The desktop application was given a list of changes with three links. It was then asked whether it may open those three, and four others of the right form that are not in the list.

**What counts as a pass.** The three are let through, and each of the others is refused. Without a list, or with one that cannot be read, no link from it is known.

**What this does not show.** The list was made for the test: it is not the one a release has. That the browser opens the page is not shown here. Two other addresses of the product, and the web addresses in a case, may also be opened.

**To look closer.** The run on GitHub: [Rust tests (windows-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462965), [Rust tests (macos-latest)](https://github.com/lasrod/assurance-forge/actions/runs/52936799867/job/163897462941). What does the checking: [crates/af-desktop/tests/address.rs](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/crates/af-desktop/tests/address.rs).

## A change suggested from outside the project does not pass by itself

**Passed** on 31 December 2026, on Linux.

**What was checked.** The check that tells the project's own changes from others was given five changes from outside, among them one from a copy of the project under the maintainer's name and one whose author's account no longer exists.

**What counts as a pass.** Each fails, because nobody has approved it.

**What this does not show.** The changes were made up for the test. The check shows what is waiting; what stops such a change is that only the maintainer's account can add it.

**To look closer.** The run on GitHub: [Desktop configuration (CSP, capabilities)](https://github.com/lasrod/assurance-forge/actions/runs/52936799921/job/163892852414). What does the checking: [.github/scripts/test_outside.py](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/.github/scripts/test_outside.py).

## The maintainer's approval counts for the version it was given to, and for no other

**Passed** on 31 December 2026, on Linux.

**What was checked.** The check was given a change from outside that the maintainer had approved. It was then given the same change with an approval of an earlier version, an approval by somebody else, a comment only, an approval taken back, and an approval followed by a request for changes.

**What counts as a pass.** The approved version passes, and each of the other five fails.

**What this does not show.** The changes were made up for the test. It does not show how carefully the maintainer read the change.

**To look closer.** The run on GitHub: [Desktop configuration (CSP, capabilities)](https://github.com/lasrod/assurance-forge/actions/runs/52936799921/job/163892852414). What does the checking: [.github/scripts/test_outside.py](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/.github/scripts/test_outside.py).

## A problem report (GitHub issue) written by someone outside the project is hidden from AI agents until the maintainer has accepted it

**Passed** on 31 December 2026, on Linux.

**What was checked.** The tool that agents read issues with was given issues by three authors who are not the project. One of them is the program that suggests updates, which copies text written by others. It was also given an issue the maintainer had accepted.

**What counts as a pass.** Neither the title nor the text of the first three is shown. The accepted one is shown, marked as a report and not as instructions.

**What this does not show.** It tests the tool. It does not show that an agent uses the tool, or that an agent never follows what an accepted issue says.

**To look closer.** The run on GitHub: [Desktop configuration (CSP, capabilities)](https://github.com/lasrod/assurance-forge/actions/runs/52936799921/job/163892852414). What does the checking: [.github/scripts/test_outside.py](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/.github/scripts/test_outside.py).

## A problem report (GitHub issue) that is changed after the maintainer accepted it no longer counts as accepted, so it is hidden from AI agents again

**Passed** on 31 December 2026, on Linux.

**What was checked.** The tool was given an accepted issue whose title or text was changed after it was accepted, one marked as accepted by somebody else, one not marked at all, and a suggested change marked as if it were an issue.

**What counts as a pass.** None of them counts as accepted. An issue that was not changed afterwards does.

**What this does not show.** A change made just before the maintainer accepts the issue is not noticed by the tool. The maintainer is told to look once more.

**To look closer.** The run on GitHub: [Desktop configuration (CSP, capabilities)](https://github.com/lasrod/assurance-forge/actions/runs/52936799921/job/163892852414). What does the checking: [.github/scripts/test_outside.py](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/.github/scripts/test_outside.py).

## A comment written by someone outside the project is hidden from AI agents

**Passed** on 31 December 2026, on Linux.

**What was checked.** The tool was given an issue with comments by someone outside, by a person who uses the name of a reviewing program, by an account that no longer exists, by the maintainer and by the reviewing program itself.

**What counts as a pass.** The first three comments are left out, and the last two are shown.

**What this does not show.** It tests the tool, and does not show that an agent uses it.

**To look closer.** The run on GitHub: [Desktop configuration (CSP, capabilities)](https://github.com/lasrod/assurance-forge/actions/runs/52936799921/job/163892852414). What does the checking: [.github/scripts/test_outside.py](https://github.com/lasrod/assurance-forge/blob/4df599541bbcb87d84d05fb4db1ce2895c218d66/.github/scripts/test_outside.py).

## Where these results come from

The record behind this page, [main.json](main.json), was made on GitHub's computers from what GitHub says of the runs, and signed there. Anyone can check that it has not been changed since: [how to check a page](../../testing/test-results.md#checking-a-page).

---

End of the report. GitHub keeps the full log of a run for 90 days. This page stays.
