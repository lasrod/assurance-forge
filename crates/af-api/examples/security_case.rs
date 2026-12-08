//! Makes the security assurance case (SR14, SD21 of
//! `docs/roadmap/security-1-0.md`) by the core's own commands and writes it
//! to `docs/assurance/security-1-0.sacm`, or to `<out>` when given.
//!
//! ```text
//! cargo run -p af-api --example security_case -- [<out>] [--pin <commit> <YYYY-MM-DD>]
//! ```
//!
//! The argument is `examples/common/security_case.rs`: change it there and
//! run this again; `tests/security_case.rs` fails while the file and the
//! generator differ. `--pin` is for the release checkpoint (SR15): each
//! Solution then cites an artifact whose version is the release commit and
//! whose date is the release's (SD17).

use std::path::PathBuf;
use std::process::ExitCode;

#[path = "common/security_case.rs"]
mod security_case;

fn run() -> Result<PathBuf, String> {
    let mut args = std::env::args().skip(1);
    let mut out = None;
    let mut pin = None;
    while let Some(arg) = args.next() {
        if arg == "--pin" {
            let commit = args.next().ok_or("--pin takes a commit and a date")?;
            let date = args.next().ok_or("--pin takes a commit and a date")?;
            pin = Some((commit, date));
        } else if out.is_none() {
            out = Some(PathBuf::from(arg));
        } else {
            return Err(format!("unexpected argument: {arg}"));
        }
    }
    let out = out.unwrap_or_else(|| {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .join(security_case::PATH)
    });
    let xmi = security_case::make(
        pin.as_ref()
            .map(|(commit, date)| security_case::Pin { commit, date }),
    )?;
    std::fs::write(&out, xmi).map_err(|error| format!("{}: {error}", out.display()))?;
    Ok(out)
}

fn main() -> ExitCode {
    match run() {
        Ok(out) => {
            let counts = security_case::counts();
            println!("wrote {}: {counts:?}", out.display());
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("security_case: {error}");
            ExitCode::FAILURE
        }
    }
}
