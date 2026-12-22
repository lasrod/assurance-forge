//! The crates hold the boundaries `docs/architecture/boundaries.toml`
//! records (#1493), and each rule of the check fires: it is run on a copy of
//! what it reads, with one thing broken at a time.

use std::fs;
use std::path::{Path, PathBuf};

use xtask::architecture::{RULES, check};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn copy(from: &Path, to: &Path) {
    if from.is_dir() {
        for entry in fs::read_dir(from).expect("a folder") {
            let entry = entry.expect("an entry");
            copy(&entry.path(), &to.join(entry.file_name()));
        }
    } else {
        fs::create_dir_all(to.parent().expect("a folder")).expect("made");
        fs::copy(from, to).expect("copied");
    }
}

#[test]
fn the_crates_hold_their_boundaries() {
    if let Err(problems) = check(&root()) {
        panic!("{}", problems.join("\n"));
    }
}

/// `file` with `from` replaced by `to` once makes the check say `says`.
struct Break {
    file: &'static str,
    from: &'static str,
    to: &'static str,
    says: &'static str,
}

#[test]
fn each_rule_fires_on_the_real_files_changed_to_break_it() {
    let copied = tempdir();
    for path in ["Cargo.toml", RULES, ".github/workflows/ci.yml"] {
        copy(&root().join(path), &copied.join(path));
    }
    for entry in fs::read_dir(root().join("crates")).expect("the crates") {
        let entry = entry.expect("a crate");
        let to = copied.join("crates").join(entry.file_name());
        for part in ["Cargo.toml", "src"] {
            copy(&entry.path().join(part), &to.join(part));
        }
    }
    assert!(check(&copied).is_ok(), "setup: the copy passes");

    let breaks = [
        // A direction the rules do not have.
        Break {
            file: "crates/af-terms/Cargo.toml",
            from: "[dependencies]",
            to: "[dependencies]\naf-gsn = { path = \"../af-gsn\" }",
            says: "crates/af-terms/Cargo.toml: uses af-gsn, which",
        },
        // Pure crates reach the outside world through no crate, own or not.
        Break {
            file: "crates/af-gsn/Cargo.toml",
            from: "[dependencies]",
            to: "[dependencies]\naf-files = { path = \"../af-files\" }",
            says: "crates/af-gsn/Cargo.toml: uses af-files, which",
        },
        Break {
            file: "crates/af-session/Cargo.toml",
            from: "[dependencies]",
            to: "[target.'cfg(windows)'.dependencies]\ntokio = \"1\"\n\n[dependencies]",
            says: "crates/af-session/Cargo.toml: uses tokio, which",
        },
        Break {
            file: "crates/af-session/Cargo.toml",
            from: "[dependencies]",
            to: "[dependencies]\naf-link = { workspace = true }",
            says: "crates/af-session/Cargo.toml: uses af-link, which",
        },
        // Nor do the rules allow it.
        Break {
            file: RULES,
            from: "[crate.af-terms]\nlayer = \"pure\"\nuses = []",
            to: "[crate.af-terms]\nlayer = \"pure\"\nuses = [\"af-files\"]",
            says: "af-terms is pure and uses af-files, which is not",
        },
        Break {
            file: RULES,
            from: "[crate.af-files]\nlayer = \"shell\"\nuses = []",
            to: "[crate.af-files]\nlayer = \"shell\"\nuses = [\"xtask\"]",
            says: "af-files is part of the application and uses xtask, a tool",
        },
        // The rules are the graph: nothing allowed that is not so.
        Break {
            file: RULES,
            from: "[crate.af-files]\nlayer = \"shell\"\nuses = []",
            to: "[crate.af-files]\nlayer = \"shell\"\nuses = [\"af-terms\"]",
            says: "allows af-files to use af-terms (uses), which it does not",
        },
        Break {
            file: RULES,
            from: "[crate.af-terms]",
            to: "[crate.af-words]",
            says: "crates/af-terms: has no row in",
        },
        // A pure crate's code, in its first file and in a module's.
        Break {
            file: "crates/af-gsn/src/lib.rs",
            from: "\npub mod ",
            to: "\nuse std::fs;\npub mod ",
            says: "names std::fs, and af-gsn is pure",
        },
        Break {
            file: "crates/af-gsn/src/commands/instantiate.rs",
            from: "\nuse ",
            to: "\nuse std::time::{Duration, SystemTime};\nuse ",
            says: "names std::time::SystemTime, and af-gsn is pure",
        },
        // The browser's build reaches every pure crate, in each job.
        Break {
            file: ".github/workflows/ci.yml",
            from: "cargo build -p af-gsn -p af-layout -p af-sccg -p af-review -p af-agent -p af-api -p af-wasm -p af-export-wasm --target",
            to: "cargo build -p af-gsn --target",
            says: "`cargo build -p af-gsn --target wasm32-unknown-unknown` does not reach af-api",
        },
        Break {
            file: "crates/af-files/Cargo.toml",
            from: "[lints]\nworkspace = true",
            to: "[lints]",
            says: "crates/af-files/Cargo.toml: takes no workspace lints",
        },
        // An exception is one that is needed, and says why.
        Break {
            file: RULES,
            from: "[crate.af-terms]",
            to: "[[exception]]\nfile = \"crates/af-terms/src/lib.rs\"\nnames = \"std::fs\"\nwhy = \"\"\n\n[crate.af-terms]",
            says: "no longer names std::fs: remove its exception",
        },
    ];
    for Break {
        file,
        from,
        to,
        says,
    } in breaks
    {
        let path = copied.join(file);
        let whole = fs::read_to_string(&path)
            .expect("a file")
            .replace("\r\n", "\n");
        assert!(whole.contains(from), "setup: {file} holds {from:?}");
        fs::write(&path, whole.replacen(from, to, 1)).expect("broken");
        let said = check(&copied).expect_err(says).join("\n");
        assert!(said.contains(says), "{says:?} is not in:\n{said}");
        fs::write(&path, &whole).expect("restored");
    }

    // With its exception, what a file names is let through.
    let file = "crates/af-terms/src/lib.rs";
    let text = fs::read_to_string(copied.join(file)).expect("a file");
    fs::write(copied.join(file), format!("{text}\nuse std::fs;\n")).expect("broken");
    let rules = fs::read_to_string(copied.join(RULES)).expect("the rules");
    fs::write(
        copied.join(RULES),
        format!(
            "{rules}\n[[exception]]\nfile = \"{file}\"\nnames = \"std::fs\"\nwhy = \"a test\"\n"
        ),
    )
    .expect("written");
    assert_eq!(check(&copied).err(), None);
    fs::remove_dir_all(&copied).expect("removed");
}

fn tempdir() -> PathBuf {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join("architecture");
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).expect("made");
    folder
}
