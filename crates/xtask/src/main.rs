//! `cargo xtask capabilities` makes `docs/capabilities.json` from
//! `docs/capabilities.toml` after checking it; with `--check` it writes
//! nothing and fails when the JSON is not the one the TOML makes.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use xtask::capabilities::{OUTPUT, SOURCE, check, render_json};

const USAGE: &str = "usage: cargo xtask capabilities [--check]";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match args.as_slice() {
        ["capabilities"] => capabilities(false),
        ["capabilities", "--check"] => capabilities(true),
        _ => {
            eprintln!("{USAGE}");
            ExitCode::from(2)
        }
    }
}

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn capabilities(only_check: bool) -> ExitCode {
    let root = root();
    let read = |path: &str| std::fs::read_to_string(root.join(path)).ok();
    let Some(source) = read(SOURCE) else {
        eprintln!("{SOURCE}: cannot be read");
        return ExitCode::FAILURE;
    };
    let rows = match check(&source, &read) {
        Ok(rows) => rows,
        Err(problems) => {
            for problem in &problems {
                eprintln!("{problem}");
            }
            eprintln!("{SOURCE}: {} problem(s)", problems.len());
            return ExitCode::FAILURE;
        }
    };
    let json = render_json(&rows);
    let current = read(OUTPUT).is_some_and(|on_disk| on_disk.replace("\r\n", "\n") == json);
    if only_check {
        if !current {
            eprintln!(
                "{OUTPUT} is not what {SOURCE} makes: run `cargo xtask capabilities` and commit it"
            );
            return ExitCode::FAILURE;
        }
    } else if !current {
        if let Err(e) = std::fs::write(root.join(OUTPUT), &json) {
            eprintln!("{OUTPUT}: {e}");
            return ExitCode::FAILURE;
        }
        eprintln!("{OUTPUT} written");
    }
    eprintln!("{SOURCE}: {} capabilities checked", rows.len());
    ExitCode::SUCCESS
}
