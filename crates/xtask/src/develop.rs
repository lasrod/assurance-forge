//! `cargo xtask doctor` says what a machine lacks for each kind of work, and
//! `cargo xtask check` runs the checks a pull request must pass, as CI runs
//! them (#1501). Neither installs anything.
//!
//! `check --changed` runs what the change since `origin/main` needs: the
//! areas `.github/areas.toml` names for its files, and of the crates those
//! changed and every crate that uses one of them. Where a file does not say
//! which crate it touches, the whole workspace is checked.

use std::collections::BTreeSet;
use std::ffi::OsString;
use std::path::Path;
use std::process::{Command, ExitCode};

use crate::architecture::{BROWSER, Crates};
use crate::areas::Areas;

/// A part of the checks, the area of `.github/areas.toml` that asks for it,
/// and what `doctor` must find for it.
struct Part {
    name: &'static str,
    area: &'static str,
    needs: &'static [Need],
}

const PARTS: [Part; 8] = [
    Part {
        name: "core",
        area: "rust",
        needs: &[Need::Rust, Need::Wasm, Need::Submodule],
    },
    Part {
        name: "records",
        area: "capabilities",
        needs: &[Need::Rust],
    },
    Part {
        name: "assurance",
        area: "assurance",
        needs: &[Need::Rust, Need::Submodule],
    },
    Part {
        name: "scripts",
        area: "scripts",
        needs: &[Need::Node, Need::Submodule],
    },
    Part {
        name: "docs",
        area: "docs",
        needs: &[Need::Mkdocs],
    },
    Part {
        name: "ui",
        area: "ui",
        needs: &[
            Need::Rust,
            Need::Wasm,
            Need::Submodule,
            Need::Node,
            Need::Pnpm,
            Need::WasmPack,
            Need::Packages,
        ],
    },
    Part {
        name: "website",
        area: "website",
        needs: &[
            Need::Rust,
            Need::Submodule,
            Need::Node,
            Need::Pnpm,
            Need::WebsitePackages,
        ],
    },
    Part {
        name: "desktop",
        area: "rust",
        needs: &[Need::DesktopRust, Need::Submodule, Need::Webview],
    },
];

/// The areas CI alone checks, and with what.
const CI_ONLY: [(&str, &str); 2] = [
    ("packages", "the desktop packages, installed and removed"),
    ("sccg", "the SCCG release (`cargo xtask sccg-verify`)"),
];

#[derive(Clone, Copy, PartialEq)]
enum Need {
    Rust,
    Wasm,
    Submodule,
    Node,
    Pnpm,
    WasmPack,
    Packages,
    WebsitePackages,
    Mkdocs,
    DesktopRust,
    Webview,
}

const NEEDS: [Need; 11] = [
    Need::Rust,
    Need::Wasm,
    Need::Submodule,
    Need::DesktopRust,
    Need::Webview,
    Need::Node,
    Need::Pnpm,
    Need::WasmPack,
    Need::Packages,
    Need::WebsitePackages,
    Need::Mkdocs,
];

/// The oldest Node that reads the interface's TypeScript as it is.
const NODE: &str = "22.18.0";
const CATALOGUE: &str = "external/safety-case-core-guidelines/dist/sccg.full.json";

impl Need {
    fn name(self) -> &'static str {
        match self {
            Self::Rust => "Rust, rustfmt and clippy",
            Self::Wasm => "the wasm32-unknown-unknown target",
            Self::Submodule => "the SCCG submodule",
            Self::Node => "Node.js",
            Self::Pnpm => "pnpm",
            Self::WasmPack => "wasm-pack",
            Self::Packages => "the interface's packages",
            Self::WebsitePackages => "the website files' packages",
            Self::Mkdocs => "MkDocs",
            Self::DesktopRust => "Rust for the desktop",
            Self::Webview => "what Tauri builds with",
        }
    }

    /// What is found, or what is wrong and what to do about it.
    fn look(self, root: &Path) -> Result<String, String> {
        match self {
            Self::Rust => {
                let found = at_least("rustc", rust_version(root, "Cargo.toml")?.as_str()).map_err(
                    |error| {
                        format!("{error}: install it from https://rustup.rs, or `rustup update`")
                    },
                )?;
                for tool in ["fmt", "clippy"] {
                    said("cargo", &[tool, "--version"]).ok_or_else(|| {
                        format!("no cargo {tool}: `rustup component add rustfmt clippy`")
                    })?;
                }
                Ok(found)
            }
            Self::DesktopRust => at_least(
                "rustc",
                rust_version(root, "crates/af-desktop/Cargo.toml")?.as_str(),
            )
            .map_err(|error| format!("{error}: `rustup update`")),
            Self::Wasm => {
                let folder = said("rustc", &["--print", "sysroot"]).unwrap_or_default();
                let target =
                    Path::new(folder.trim()).join("lib/rustlib/wasm32-unknown-unknown/lib");
                if target.is_dir() {
                    Ok("installed".to_owned())
                } else {
                    Err("missing: `rustup target add wasm32-unknown-unknown`".to_owned())
                }
            }
            Self::Submodule => {
                if root.join(CATALOGUE).is_file() {
                    Ok("checked out".to_owned())
                } else {
                    Err("missing: `git submodule update --init external/safety-case-core-guidelines`".to_owned())
                }
            }
            Self::Node => at_least("node", NODE).map_err(|error| {
                format!("{error}: install it from https://nodejs.org (CI runs 24)")
            }),
            Self::Pnpm => {
                let pinned = package(root)?["packageManager"]
                    .as_str()
                    .and_then(|manager| manager.strip_prefix("pnpm@"))
                    .unwrap_or_default()
                    .to_owned();
                at_least("pnpm", &pinned)
                    .map_err(|error| format!("{error}: `npm install --global pnpm@{pinned}`"))
            }
            Self::WasmPack => at_least("wasm-pack", "0.13.0")
                .map_err(|error| format!("{error}: `cargo install wasm-pack --locked`")),
            Self::Packages => installed(root),
            Self::WebsitePackages => {
                if root.join("ui/website/node_modules").is_dir() {
                    Ok("installed".to_owned())
                } else {
                    Err("missing: `pnpm --dir ui/website install --frozen-lockfile --ignore-workspace`".to_owned())
                }
            }
            Self::Mkdocs => said("mkdocs", &["--version"])
                .map(|said| said.trim().to_owned())
                .ok_or_else(|| "missing: `pip install -r requirements-docs.txt`".to_owned()),
            Self::Webview => webview(),
        }
    }
}

#[cfg(target_os = "linux")]
fn webview() -> Result<String, String> {
    said("pkg-config", &["--modversion", "webkit2gtk-4.1"])
        .map(|version| format!("WebKitGTK {}", version.trim()))
        .ok_or_else(|| {
            "no webkit2gtk-4.1: install Tauri's prerequisites, https://v2.tauri.app/start/prerequisites/#linux"
                .to_owned()
        })
}

#[cfg(target_os = "macos")]
fn webview() -> Result<String, String> {
    said("xcode-select", &["-p"])
        .map(|_| "Xcode's command line tools".to_owned())
        .ok_or_else(|| "no command line tools: `xcode-select --install`".to_owned())
}

/// The linker, without which this would not run; WebView2 is Windows' own.
#[cfg(not(any(target_os = "linux", target_os = "macos")))]
fn webview() -> Result<String, String> {
    Ok("the system's own".to_owned())
}

/// The `rust-version` the manifest at `path` declares.
fn rust_version(root: &Path, path: &str) -> Result<String, String> {
    let text =
        std::fs::read_to_string(root.join(path)).map_err(|error| format!("{path}: {error}"))?;
    text.lines()
        .find_map(|line| line.strip_prefix("rust-version = \""))
        .map(|rest| rest.trim_end_matches('"').to_owned())
        .ok_or_else(|| format!("{path}: no rust-version"))
}

fn package(root: &Path) -> Result<serde_json::Value, String> {
    let path = "ui/package.json";
    let text =
        std::fs::read_to_string(root.join(path)).map_err(|error| format!("{path}: {error}"))?;
    serde_json::from_str(&text).map_err(|error| format!("{path}: {error}"))
}

/// The interface's packages are there, DATUM at the version pinned.
fn installed(root: &Path) -> Result<String, String> {
    const DATUM: &str = "@assurance-forge/datum-react";
    let install = "`pnpm --dir ui install --frozen-lockfile`";
    let manifest = root
        .join("ui/node_modules")
        .join(DATUM)
        .join("package.json");
    let has = std::fs::read_to_string(manifest)
        .ok()
        .and_then(|text| serde_json::from_str::<serde_json::Value>(&text).ok())
        .ok_or_else(|| format!("missing: {install}"))?;
    let (has, pinned) = (&has["version"], &package(root)?["dependencies"][DATUM]);
    if has == pinned {
        Ok(format!(
            "installed, DATUM {}",
            has.as_str().unwrap_or_default()
        ))
    } else {
        Err(format!(
            "DATUM is {has}, and ui/package.json pins {pinned}: {install}"
        ))
    }
}

/// `tool --version`, at least `wanted`.
fn at_least(tool: &str, wanted: &str) -> Result<String, String> {
    let said = said(tool, &["--version"]).ok_or_else(|| format!("no {tool}"))?;
    let found = said
        .split_whitespace()
        .find(|word| {
            word.trim_start_matches('v')
                .starts_with(|c: char| c.is_ascii_digit())
        })
        .unwrap_or_default()
        .trim_start_matches('v')
        .to_owned();
    if numbers(&found) >= numbers(wanted) {
        Ok(found)
    } else {
        Err(format!("{tool} is {found}, older than {wanted}"))
    }
}

fn numbers(version: &str) -> Vec<u32> {
    let version = version.split(['-', '+']).next().unwrap_or_default();
    version
        .split('.')
        .map_while(|part| part.parse().ok())
        .collect()
}

/// `program`, found as a shell finds it: npm's commands on Windows are
/// `.cmd` files, which only `cmd` starts by their names.
fn command(program: &str) -> Command {
    if cfg!(windows) && matches!(program, "pnpm" | "mkdocs") {
        let mut command = Command::new("cmd");
        command.args(["/C", program]);
        command
    } else {
        Command::new(program)
    }
}

/// What a command says, if it is there and succeeds.
fn said(program: &str, arguments: &[&str]) -> Option<String> {
    let output = command(program).args(arguments).output().ok()?;
    output
        .status
        .success()
        .then(|| String::from_utf8_lossy(&output.stdout).into_owned())
}

/// Says what is there and what is missing, for `parts` or for all. Fails
/// when a part named lacks something; without one, when the core does.
pub fn doctor(root: &Path, parts: &[&str]) -> ExitCode {
    let Some(asked) = parts_named(parts) else {
        return ExitCode::from(2);
    };
    let mut lacking = BTreeSet::new();
    for need in NEEDS {
        let by: Vec<&str> = asked
            .iter()
            .filter(|part| part.needs.contains(&need))
            .map(|part| part.name)
            .collect();
        if by.is_empty() {
            continue;
        }
        match need.look(root) {
            Ok(found) => println!("ok       {}: {found}", need.name()),
            Err(problem) => {
                println!(
                    "missing  {}: {problem} (for {})",
                    need.name(),
                    by.join(", ")
                );
                lacking.extend(by);
            }
        }
    }
    let ready: Vec<&str> = asked
        .iter()
        .map(|part| part.name)
        .filter(|name| !lacking.contains(name))
        .collect();
    println!(
        "ready for: {}",
        if ready.is_empty() {
            "nothing yet".to_owned()
        } else {
            ready.join(", ")
        }
    );
    let fails = if parts.is_empty() {
        lacking.contains("core")
    } else {
        !lacking.is_empty()
    };
    if fails {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}

fn parts_named(names: &[&str]) -> Option<Vec<&'static Part>> {
    if names.is_empty() {
        return Some(PARTS.iter().collect());
    }
    let mut parts = Vec::new();
    for name in names {
        let Some(part) = PARTS.iter().find(|part| part.name == *name) else {
            let all: Vec<&str> = PARTS.iter().map(|part| part.name).collect();
            eprintln!("no part {name}: one of {}", all.join(", "));
            return None;
        };
        parts.push(part);
    }
    Some(parts)
}

/// Runs the checks of `parts`, or of all; with `changed`, those of them the
/// change since `origin/main` needs; with `list`, only says what it would
/// run. A part this machine cannot run is said and fails, so that what
/// passed here is never taken for more than it is.
pub fn check(root: &Path, parts: &[&str], changed: bool, list: bool) -> ExitCode {
    let Some(asked) = parts_named(parts) else {
        return ExitCode::from(2);
    };
    match checks(root, &asked, changed, list) {
        Ok(failed) if failed.is_empty() => ExitCode::SUCCESS,
        Ok(failed) => {
            for line in failed {
                eprintln!("{line}");
            }
            ExitCode::FAILURE
        }
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

fn checks(root: &Path, asked: &[&Part], changed: bool, list: bool) -> Result<Vec<String>, String> {
    let crates = Crates::read(root)?;
    let mut scope = Scope::Workspace;
    let mut parts: Vec<&Part> = asked.to_vec();
    if changed {
        let files = changed_files(root)?;
        let areas = Areas::read(root)?;
        let needed = areas.of(&files);
        parts.retain(|part| needed.contains(part.area));
        scope = Scope::of(&files, &crates);
        eprintln!("{} file(s) changed since origin/main", files.len());
        for (area, what) in CI_ONLY {
            if needed.contains(area) {
                eprintln!("CI alone checks {what}");
            }
        }
    }
    // The workspace's tests are the assurance part's too.
    if scope == Scope::Workspace && parts.iter().any(|part| part.name == "core") {
        parts.retain(|part| part.name != "assurance");
    }
    let mut failed = Vec::new();
    for part in parts {
        let commands = commands(part.name, &scope);
        if commands.is_empty() {
            continue;
        }
        if !list {
            let lacks: Vec<String> = part
                .needs
                .iter()
                .filter_map(|need| {
                    need.look(root)
                        .err()
                        .map(|error| format!("{}: {error}", need.name()))
                })
                .collect();
            if !lacks.is_empty() {
                failed.push(format!("not run  {}: {}", part.name, lacks.join("; ")));
                continue;
            }
        }
        for words in commands {
            let said = words.join(" ").replacen(
                "xtask ",
                "cargo xtask ",
                usize::from(words[0] == "xtask"),
            );
            println!("[{}] {said}", part.name);
            if list {
                continue;
            }
            let mut run = if words[0] == "xtask" {
                Command::new(std::env::current_exe().map_err(|error| error.to_string())?)
            } else {
                command(&words[0])
            };
            let ended = run
                .args(words[1..].iter().map(OsString::from))
                .current_dir(root)
                .status();
            if !ended.is_ok_and(|status| status.success()) {
                failed.push(format!("failed   {}: {said}", part.name));
                // What follows in a part mostly needs what failed.
                break;
            }
        }
    }
    Ok(failed)
}

/// The crates to check.
#[derive(Debug, PartialEq)]
enum Scope {
    Workspace,
    /// Those changed, and all that use one, by themselves or through others.
    Crates(BTreeSet<String>),
}

impl Scope {
    fn of(files: &[String], crates: &Crates) -> Self {
        let mut changed = BTreeSet::new();
        for file in files {
            let of = match file
                .strip_prefix("crates/")
                .and_then(|rest| rest.split_once('/'))
            {
                Some((name, _)) if crates.has(name) => name,
                // A crate added, moved or taken away.
                _ if file.starts_with("crates/") => return Self::Workspace,
                // af-rebuild's test reads the commands the interface calls (RB2).
                _ if file.starts_with("ui/src/core/") => "af-rebuild",
                // The pages and the interface are the other parts' to check.
                _ if [
                    "docs/",
                    "ui/",
                    "changes/",
                    "scripts/",
                    "deploy/",
                    "fuzz/",
                    ".github/scripts/",
                ]
                .iter()
                .any(|folder| file.starts_with(folder)) =>
                {
                    continue;
                }
                _ if !file.contains('/')
                    && file.ends_with(".md")
                    && file != "LICENSE.md"
                    && file != "THIRD-PARTY-NOTICES.md" =>
                {
                    continue;
                }
                // Test data, the lockfile, the toolchain: any crate's.
                _ => return Self::Workspace,
            };
            changed.insert(of.to_owned());
        }
        Self::Crates(crates.with_users(&changed))
    }

    fn holds(&self, name: &str) -> bool {
        match self {
            Self::Workspace => true,
            Self::Crates(names) => names.contains(name),
        }
    }
}

/// The crates built with Tauri: the desktop programs and their window.
const DESKTOP: [&str; 3] = ["af-connect-app", "af-desktop", "af-window"];

/// The commands of a part, each as its words. `xtask` is this program.
fn commands(part: &str, scope: &Scope) -> Vec<Vec<String>> {
    let words = |line: &str| line.split(' ').map(str::to_owned).collect::<Vec<_>>();
    match part {
        "core" => {
            let mut all = vec![words("cargo fmt --all -- --check")];
            // What is built with Tauri is a part of its own: on Linux it needs WebKitGTK.
            let only = match scope {
                Scope::Workspace => {
                    let mut all = words("--workspace");
                    all.extend(
                        DESKTOP
                            .iter()
                            .flat_map(|name| words(&format!("--exclude {name}"))),
                    );
                    all
                }
                Scope::Crates(names) => names
                    .iter()
                    .filter(|&name| !DESKTOP.contains(&name.as_str()))
                    .flat_map(|name| ["-p".to_owned(), name.clone()])
                    .collect(),
            };
            if !only.is_empty() {
                let mut clippy = words("cargo clippy");
                clippy.extend(only.iter().cloned());
                clippy.extend(words("--all-targets -- -D warnings"));
                // Each link in the documentation leads somewhere: the lints
                // are the workspace's (Cargo.toml).
                let mut doc = words("cargo doc --no-deps --document-private-items");
                doc.extend(only.iter().cloned());
                let mut test = words("cargo test");
                test.extend(only);
                all.extend([clippy, doc, test]);
            }
            // What the browser runs, and with it every pure crate.
            if BROWSER.iter().any(|name| scope.holds(name)) {
                all.push(words(
                    "cargo build -p af-wasm -p af-export-wasm --target wasm32-unknown-unknown",
                ));
            }
            all
        }
        "records" => vec![
            words("xtask capabilities --check"),
            words("xtask architecture"),
            words("xtask mcp-reference --check"),
        ],
        // The records whose evidence is anywhere in the repository.
        "assurance" => vec![
            words("cargo test -p af-api --test security_case"),
            words("cargo test -p xtask --tests"),
        ],
        "desktop" => {
            let only: String = DESKTOP
                .iter()
                .filter(|name| scope.holds(name))
                .map(|name| format!(" -p {name}"))
                .collect();
            if only.is_empty() {
                return Vec::new();
            }
            vec![
                words(&format!("cargo clippy{only} --all-targets -- -D warnings")),
                words(&format!(
                    "cargo doc --no-deps --document-private-items{only}"
                )),
                words(&format!("cargo test{only}")),
            ]
        }
        "ui" => vec![words("pnpm --dir ui wasm"), words("pnpm --dir ui check")],
        "website" => vec![
            words("node --test ui/website/website.test.mjs"),
            words("node ui/website/files.mjs --check"),
        ],
        "scripts" => vec![words("node --test scripts/**/*.test.mjs")],
        "docs" => vec![words("mkdocs build --strict --site-dir target/site")],
        _ => Vec::new(),
    }
}

/// The files changed since `origin/main`: committed, not yet, and new.
fn changed_files(root: &Path) -> Result<Vec<String>, String> {
    let git = |arguments: &[&str]| {
        let output = Command::new("git")
            .args(["-c", "core.quotePath=false"])
            .args(arguments)
            .current_dir(root)
            .output()
            .map_err(|error| format!("git: {error}"))?;
        if output.status.success() {
            Ok(String::from_utf8_lossy(&output.stdout).into_owned())
        } else {
            Err(format!(
                "git {}: {}",
                arguments.join(" "),
                String::from_utf8_lossy(&output.stderr).trim()
            ))
        }
    };
    let base = git(&["merge-base", "origin/main", "HEAD"]).map_err(|error| {
        format!("{error}\nthe change is measured from origin/main: `git fetch origin main`")
    })?;
    // Both names of a file moved: what used the old one changed too.
    let mut files = git(&["diff", "--name-only", "--no-renames", base.trim()])?;
    files.push_str(&git(&["ls-files", "--others", "--exclude-standard"])?);
    Ok(files
        .lines()
        .map(str::to_owned)
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn root() -> std::path::PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
    }

    fn scope(files: &[&str]) -> Scope {
        let files: Vec<String> = files.iter().map(|&file| file.to_owned()).collect();
        Scope::of(&files, &Crates::read(&root()).expect("the rules"))
    }

    fn crates(names: &[&str]) -> Scope {
        Scope::Crates(names.iter().map(|&name| name.to_owned()).collect())
    }

    #[test]
    fn the_areas_are_the_examples_and_each_is_checked_here_or_said_to_be_cis() {
        let areas = Areas::read(&root()).expect("the areas");
        for (file, needed) in areas.examples() {
            let of: BTreeSet<String> = areas
                .of(std::slice::from_ref(file))
                .into_iter()
                .map(str::to_owned)
                .collect();
            assert_eq!(&of, needed, "{file}");
        }
        let covered: BTreeSet<&str> = PARTS
            .iter()
            .map(|part| part.area)
            .chain(CI_ONLY.map(|(area, _)| area))
            .collect();
        assert_eq!(covered, areas.names());
    }

    #[test]
    fn a_changed_crate_is_checked_with_all_that_use_it() {
        assert_eq!(
            scope(&["crates/af-desktop/src/lib.rs"]),
            crates(&["af-desktop"])
        );
        // Through af-mcp's tests, and through the crates between.
        assert_eq!(
            scope(&["crates/xtask/src/main.rs"]),
            crates(&["af-mcp", "xtask"])
        );
        let Scope::Crates(all) = scope(&["crates/af-terms/src/lib.rs"]) else {
            panic!("a crate");
        };
        for name in [
            "af-terms",
            "af-gsn",
            "af-api",
            "af-desktop",
            "af-wasm",
            "af-rebuild",
        ] {
            assert!(all.contains(name), "{name}");
        }
        assert!(!all.contains("af-files"));
    }

    #[test]
    fn what_may_touch_any_crate_checks_the_workspace() {
        for file in [
            "Cargo.lock",
            "testdata/sacm/x.sacm",
            "crates/af-new/src/lib.rs",
            "crates/x.txt",
            "new/file",
            "LICENSE.md",
        ] {
            assert_eq!(
                scope(&["crates/af-files/src/lib.rs", file]),
                Scope::Workspace,
                "{file}"
            );
        }
        assert_eq!(
            scope(&["docs/index.md", "README.md", "ui/src/App.tsx"]),
            crates(&[])
        );
        assert!(scope(&["ui/src/core/Core.ts"]).holds("af-rebuild"));
    }

    #[test]
    fn ci_runs_the_parts_as_they_are_here() {
        let ci = std::fs::read_to_string(root().join(".github/workflows/ci.yml")).expect("CI");
        for part in ["core", "records", "assurance", "desktop"] {
            assert!(
                ci.lines()
                    .any(|line| line.trim() == format!("- run: cargo xtask check {part}")),
                "CI does not run `cargo xtask check {part}`"
            );
        }
    }

    /// CI names one part to a job: it must never run nothing.
    #[test]
    fn each_part_named_alone_runs_something() {
        for part in &PARTS {
            assert!(
                !commands(part.name, &Scope::Workspace).is_empty(),
                "{}",
                part.name
            );
        }
    }

    #[test]
    fn versions_are_compared_by_number() {
        assert!(numbers("1.100.0") > numbers("1.88"));
        assert!(numbers("10.12.4") >= numbers("10.12.4"));
        assert!(numbers("9.9.0-rc.1") < numbers("10.0.0"));
    }
}
