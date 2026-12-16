//! `cargo xtask capabilities` makes `docs/capabilities.json` from
//! `docs/capabilities.toml` after checking it; with `--check` it writes
//! nothing and fails when the JSON is not the one the TOML makes.
//!
//! `cargo xtask changelog` prints the section the fragments in `changes/`
//! would make, after checking them and that `## [Unreleased]` holds no
//! entry; with `--check` it prints nothing else. `cargo xtask changelog
//! release <version> <YYYY-MM-DD>` writes that section into `CHANGELOG.md`
//! for the release, and removes the fragments.
//!
//! `cargo xtask distribution <af-mcp> [<out-dir>]` makes the Claude Desktop
//! bundle and the Claude Code plugin for this system around an af-mcp built
//! before, after checking them (milestone 5, step 4): in `<out-dir>`,
//! `target/distribution` unless given, the `.mcpb` and `claude-code/`, a
//! marketplace holding the plugin. With `--plugin-zip`, the plugin as a
//! `.zip` too, for a release (#1321). Nothing is published.
//!
//! `cargo xtask mcp-reference` writes `docs/reference/mcp.md`, what af-mcp
//! lets an agent do, from `af-agent`; with `--check` it writes nothing and
//! fails when the page is not the one the code makes. Each field, type or
//! command the code does not describe is printed as a gap, and fails it
//! (#592): what an agent sees says what it means.
//!
//! `cargo xtask rebuild [<sample>…]` rebuilds each sample from an empty case
//! by the interface's own commands and prints, as Markdown, what it could
//! not make as the sample has it, with the ruling `testdata/rebuild/gaps.toml`
//! holds for each (`docs/roadmap/rebuild-testing.md`, step 1); it fails on a
//! gap not listed there, or listed and gone.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use xtask::capabilities::{OUTPUT, SOURCE, check, render_json};
use xtask::changelog;
use xtask::distribution;
use xtask::mcp_reference;
use xtask::rebuild;

const USAGE: &str = "usage: cargo xtask capabilities [--check]
       cargo xtask changelog [--check]
       cargo xtask changelog release <version> <YYYY-MM-DD>
       cargo xtask distribution <af-mcp> [<out-dir>] [--plugin-zip]
       cargo xtask mcp-reference [--check]
       cargo xtask rebuild [<sample>...]";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match args.as_slice() {
        ["capabilities"] => capabilities(false),
        ["capabilities", "--check"] => capabilities(true),
        ["changelog"] => changelog_check(true),
        ["changelog", "--check"] => changelog_check(false),
        ["changelog", "release", version, date] => changelog_release(version, date),
        ["distribution", binary] => distribution(
            Path::new(binary),
            &root().join("target/distribution"),
            false,
        ),
        ["distribution", binary, "--plugin-zip"] => {
            distribution(Path::new(binary), &root().join("target/distribution"), true)
        }
        ["distribution", binary, out] => distribution(Path::new(binary), Path::new(out), false),
        ["distribution", binary, out, "--plugin-zip"] => {
            distribution(Path::new(binary), Path::new(out), true)
        }
        ["mcp-reference"] => mcp_reference(false),
        ["mcp-reference", "--check"] => mcp_reference(true),
        ["rebuild", samples @ ..] => rebuild_samples(samples),
        _ => {
            eprintln!("{USAGE}");
            ExitCode::from(2)
        }
    }
}

fn rebuild_samples(samples: &[&str]) -> ExitCode {
    let samples: Vec<String> = samples.iter().map(|&sample| sample.to_owned()).collect();
    let (report, problems) = rebuild::report(&root(), &samples);
    print!("{report}");
    for problem in &problems {
        eprintln!("{problem}");
    }
    if problems.is_empty() {
        ExitCode::SUCCESS
    } else {
        eprintln!("{}: {} problem(s)", rebuild::GAPS, problems.len());
        ExitCode::FAILURE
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

/// The fragments, checked with `## [Unreleased]`, in a release's order.
fn checked_fragments() -> Result<(Vec<changelog::Fragment>, String), Vec<String>> {
    let files = changelog::read(&root().join(changelog::FOLDER))?;
    let found = changelog::fragments(&files)?;
    let text = std::fs::read_to_string(root().join(changelog::CHANGELOG))
        .map_err(|error| vec![format!("{}: {error}", changelog::CHANGELOG)])?;
    let problems = changelog::unreleased_problems(&text);
    if problems.is_empty() {
        Ok((found, text))
    } else {
        Err(problems)
    }
}

fn changelog_check(preview: bool) -> ExitCode {
    match checked_fragments() {
        Ok((found, _)) => {
            if preview {
                print!("{}", changelog::body(&found));
            }
            eprintln!(
                "{}/: {} fragment(s) checked",
                changelog::FOLDER,
                found.len()
            );
            ExitCode::SUCCESS
        }
        Err(problems) => {
            for problem in &problems {
                eprintln!("{problem}");
            }
            ExitCode::FAILURE
        }
    }
}

fn changelog_release(version: &str, date: &str) -> ExitCode {
    let (found, text) = match checked_fragments() {
        Ok(checked) => checked,
        Err(problems) => {
            for problem in &problems {
                eprintln!("{problem}");
            }
            return ExitCode::FAILURE;
        }
    };
    let written = match changelog::release(&text, version, date, &found) {
        Ok(written) => written,
        Err(problem) => {
            eprintln!("{problem}");
            return ExitCode::FAILURE;
        }
    };
    if let Err(error) = std::fs::write(root().join(changelog::CHANGELOG), written) {
        eprintln!("{}: {error}", changelog::CHANGELOG);
        return ExitCode::FAILURE;
    }
    // Every removal is tried: a section written with fragments left would be
    // refused when run again, so each one left is named for removing by hand.
    let left: Vec<String> = found
        .iter()
        .filter_map(|fragment| {
            let path = root().join(changelog::FOLDER).join(&fragment.name);
            std::fs::remove_file(&path)
                .err()
                .map(|error| format!("{}: {error}", path.display()))
        })
        .collect();
    if !left.is_empty() {
        for problem in &left {
            eprintln!("{problem}");
        }
        eprintln!(
            "{}: `## [{version}] - {date}` is written; remove the {} fragment(s) above by hand",
            changelog::CHANGELOG,
            left.len()
        );
        return ExitCode::FAILURE;
    }
    eprintln!(
        "{}: `## [{version}] - {date}` written from {} fragment(s), which are removed",
        changelog::CHANGELOG,
        found.len()
    );
    ExitCode::SUCCESS
}

fn mcp_reference(only_check: bool) -> ExitCode {
    let path = root().join(mcp_reference::OUTPUT);
    let page = mcp_reference::render();
    eprint!("{}", mcp_reference::gap_lines(&page.gaps));
    let current = std::fs::read_to_string(&path)
        .is_ok_and(|on_disk| on_disk.replace("\r\n", "\n") == page.text);
    if only_check {
        if !current {
            eprintln!(
                "{}: not what the code makes: run `cargo xtask mcp-reference` and commit it",
                mcp_reference::OUTPUT
            );
            return ExitCode::FAILURE;
        }
    } else if !current {
        if let Err(e) = std::fs::write(&path, &page.text) {
            eprintln!("{}: {e}", mcp_reference::OUTPUT);
            return ExitCode::FAILURE;
        }
        eprintln!("{} written", mcp_reference::OUTPUT);
    }
    if !page.gaps.is_empty() {
        eprintln!(
            "{}: {} gap(s) in the code's descriptions: describe each in the code",
            mcp_reference::OUTPUT,
            page.gaps.len()
        );
        return ExitCode::FAILURE;
    }
    eprintln!(
        "{}: current, no gap in the code's descriptions",
        mcp_reference::OUTPUT
    );
    ExitCode::SUCCESS
}

fn distribution(binary: &Path, out: &Path, plugin_zip: bool) -> ExitCode {
    match make_distribution(binary, out, plugin_zip) {
        Ok(made) => {
            for path in made {
                eprintln!("{} written", path.display());
            }
            ExitCode::SUCCESS
        }
        Err(problems) => {
            for problem in &problems {
                eprintln!("{problem}");
            }
            ExitCode::FAILURE
        }
    }
}

/// The bundle and the plugin's marketplace, in `out`, once both are checked;
/// with `plugin_zip`, the plugin as a `.zip` beside them, for a release
/// (#1321), which the desktop packages leave out: they carry the marketplace.
fn make_distribution(
    binary: &Path,
    out: &Path,
    plugin_zip: bool,
) -> Result<Vec<PathBuf>, Vec<String>> {
    let one = |e: String| vec![e];
    fn io(path: &Path) -> impl Fn(std::io::Error) -> Vec<String> + '_ {
        move |e| vec![format!("{}: {e}", path.display())]
    }
    let root = root();
    let os = distribution::Os::host().ok_or_else(|| one("this system has no bundle".to_owned()))?;
    let version = distribution::version(&root).map_err(one)?;
    // `target/debug/af-mcp` names af-mcp.exe on Windows too.
    let suffixed = binary.with_extension(std::env::consts::EXE_EXTENSION);
    let binary = if binary.is_file() || std::env::consts::EXE_EXTENSION.is_empty() {
        binary
    } else {
        &suffixed
    };
    let bytes = std::fs::read(binary).map_err(io(binary))?;

    let bundle = distribution::bundle(&root, os, &version, &bytes).map_err(one)?;
    let schema: serde_json::Value = std::fs::read(root.join(distribution::BUNDLE_SCHEMA))
        .map_err(|e| e.to_string())
        .and_then(|b| serde_json::from_slice(&b).map_err(|e| e.to_string()))
        .map_err(|e| one(format!("{}: {e}", distribution::BUNDLE_SCHEMA)))?;
    let manifest = distribution::bundle_manifest(&root, os, &version).map_err(one)?;
    let problems = distribution::schema_problems(&schema, &manifest);
    if !problems.is_empty() {
        return Err(problems
            .into_iter()
            .map(|p| format!("{}: {p}", distribution::BUNDLE_MANIFEST))
            .collect());
    }
    let plugin = distribution::plugin(&root, os, &version, &bytes).map_err(one)?;
    let problems = distribution::plugin_problems(&plugin);
    if !problems.is_empty() {
        return Err(problems
            .into_iter()
            .map(|p| format!("{}: {p}", distribution::PLUGIN))
            .collect());
    }

    std::fs::create_dir_all(out).map_err(io(out))?;
    let mcpb = out.join(distribution::bundle_name(
        os,
        std::env::consts::ARCH,
        &version,
    ));
    std::fs::write(&mcpb, distribution::zip(&bundle).map_err(one)?).map_err(io(&mcpb))?;
    let mut made = vec![mcpb];
    if plugin_zip {
        let archive = out.join(distribution::plugin_zip_name(
            os,
            std::env::consts::ARCH,
            &version,
        ));
        std::fs::write(&archive, distribution::zip(&plugin).map_err(one)?).map_err(io(&archive))?;
        made.push(archive);
    }
    let market = out.join("claude-code");
    if market.exists() {
        std::fs::remove_dir_all(&market).map_err(io(&market))?;
    }
    let inside = market.join("plugins").join(distribution::NAME);
    let mut files: Vec<(PathBuf, distribution::File)> = plugin
        .into_iter()
        .map(|f| (inside.join(&f.path), f))
        .collect();
    let listing = distribution::marketplace(&version);
    files.push((market.join(&listing.path), listing));
    for (path, file) in files {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(io(parent))?;
        }
        std::fs::write(&path, &file.bytes).map_err(io(&path))?;
        #[cfg(unix)]
        if file.executable {
            use std::os::unix::fs::PermissionsExt as _;
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755))
                .map_err(io(&path))?;
        }
    }
    made.push(market);
    Ok(made)
}
