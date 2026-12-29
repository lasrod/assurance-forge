//! `cargo xtask architecture` checks the crates against
//! `docs/architecture/boundaries.toml`: what each uses, and that the pure
//! ones name nothing that reaches the outside world (#1493).
//!
//! `cargo xtask doctor [<part>…]` says what this machine lacks to build and
//! check each part, and what to do about it. `cargo xtask check [<part>…]
//! [--changed] [--list]` runs the checks CI runs: of the parts named or of
//! all, or with `--changed` those the change since `origin/main` needs;
//! `--list` only names them (#1501).
//!
//! `cargo xtask assurance [<commit>] [--since <commit>] [--checks]` prints, as
//! Markdown, which of the pilot's evidence the commit, HEAD unless named,
//! asks to be looked at again since the release `docs/assurance/baseline.json`
//! names, and writes the change file for the application to
//! `target/assurance/changes.json` (#1503). `--since` says which inputs the
//! change since that commit changed, and `--checks` asks GitHub how the CI
//! jobs ended. It fails when the baseline is wrong, never for evidence to
//! look at again.
//!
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
//! marketplace holding the plugin. With `--release`, the plugin as a
//! `.zip` too (#1321), and af-mcp's licence texts as a file (#1510). Nothing is
//! published.
//!
//! `cargo xtask mcp-reference` writes `docs/reference/mcp.md`, what af-mcp
//! lets an agent do, from `af-agent`; with `--check` it writes nothing and
//! fails when the page is not the one the code makes. Each field, type or
//! command the code does not describe is printed as a gap, and fails it
//! (#592): what an agent sees says what it means.
//!
//! `cargo xtask plugin-repository <release> <out-dir>` writes the repository
//! Claude Code and Codex install our plugin from (#1321), in a new folder,
//! from the folder of a release's files: af-mcp for each system, beside the
//! skills. Nothing is published.
//!
//! `cargo xtask rebuild [<sample>…]` rebuilds each sample from an empty case
//! by the interface's own commands and prints, as Markdown, what it could
//! not make as the sample has it, with the ruling `testdata/rebuild/gaps.toml`
//! holds for each (`docs/roadmap/rebuild-testing.md`, step 1); it fails on a
//! gap not listed there, or listed and gone.
//!
//! `cargo xtask results` writes the pages of test results the security case
//! cites, `docs/assurance/results/`, from `docs/assurance/checks.toml` and
//! what CI said. `cargo xtask results record <page> <commit> [<evidence>…]`
//! first asks GitHub what CI said at a commit of main, and records nothing
//! unless every check asked for, all of them unless some are named, passed.
//!
//! `cargo xtask sccg-verify` checks, with `gh` and the network, that the
//! submodule's `dist/sccg.full.json` is the attested release file for the
//! tag at its gitlink, and that `testdata/sccg/release/` records that
//! release's `SHA256SUMS` and `manifest.json` (G7 of
//! `docs/roadmap/sccg-0.12.md`); with `--record` it writes them there.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use xtask::architecture;
use xtask::assurance;
use xtask::capabilities::{OUTPUT, SOURCE, check, render_json};
use xtask::changelog;
use xtask::develop;
use xtask::distribution;
use xtask::mcp_reference;
use xtask::rebuild;
use xtask::results;
use xtask::sccg_verify;

const USAGE: &str = "usage: cargo xtask doctor [<part>...]
       cargo xtask check [<part>...] [--changed] [--list]
       cargo xtask architecture
       cargo xtask assurance [<commit>] [--since <commit>] [--checks]
       cargo xtask capabilities [--check]
       cargo xtask changelog [--check]
       cargo xtask changelog release <version> <YYYY-MM-DD>
       cargo xtask distribution <af-mcp> [<out-dir>] [--release]
       cargo xtask mcp-reference [--check]
       cargo xtask plugin-repository <release> <out-dir>
       cargo xtask rebuild [<sample>...]
       cargo xtask results
       cargo xtask results record <page> <commit> [<evidence>...]
       cargo xtask results predicate <page>
       cargo xtask results verify
       cargo xtask sccg-verify [--record]";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match args.as_slice() {
        ["doctor", parts @ ..] => develop::doctor(&root(), parts),
        ["check", rest @ ..] => {
            let (flags, parts): (Vec<&str>, Vec<&str>) =
                rest.iter().partition(|word| word.starts_with("--"));
            if flags
                .iter()
                .any(|flag| !["--changed", "--list"].contains(flag))
            {
                eprintln!("{USAGE}");
                return ExitCode::from(2);
            }
            develop::check(
                &root(),
                &parts,
                flags.contains(&"--changed"),
                flags.contains(&"--list"),
            )
        }
        ["architecture"] => architecture_check(),
        ["assurance", rest @ ..] => assured(rest),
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
        ["distribution", binary, "--release"] => {
            distribution(Path::new(binary), &root().join("target/distribution"), true)
        }
        ["distribution", binary, out] => distribution(Path::new(binary), Path::new(out), false),
        ["distribution", binary, out, "--release"] => {
            distribution(Path::new(binary), Path::new(out), true)
        }
        ["mcp-reference"] => mcp_reference(false),
        ["mcp-reference", "--check"] => mcp_reference(true),
        ["plugin-repository", release, out] => {
            plugin_repository(Path::new(release), Path::new(out))
        }
        ["rebuild", samples @ ..] => rebuild_samples(samples),
        ["results"] => results_pages(None),
        ["results", "predicate", page] => match results::predicate(&root(), page) {
            Ok(said) => {
                print!("{said}");
                ExitCode::SUCCESS
            }
            Err(error) => {
                eprintln!("results: {error}");
                ExitCode::FAILURE
            }
        },
        ["results", "verify"] => match results::verify(&root()) {
            Ok(pages) => {
                println!(
                    "signed by GitHub's run of results.yml: {}",
                    pages.join(", ")
                );
                ExitCode::SUCCESS
            }
            Err(error) => {
                eprintln!("results: {error}");
                ExitCode::FAILURE
            }
        },
        ["results", "record", page, commit, only @ ..] => results_pages(Some((page, commit, only))),
        ["sccg-verify"] => sccg_verify(false),
        ["sccg-verify", "--record"] => sccg_verify(true),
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

fn architecture_check() -> ExitCode {
    match architecture::check(&root()) {
        Ok(crates) => {
            eprintln!("{}: {crates} crates checked", architecture::RULES);
            ExitCode::SUCCESS
        }
        Err(problems) => {
            for problem in &problems {
                eprintln!("{problem}");
            }
            eprintln!("{}: {} problem(s)", architecture::RULES, problems.len());
            ExitCode::FAILURE
        }
    }
}

fn assured(rest: &[&str]) -> ExitCode {
    let mut commit = None;
    let mut since = None;
    let mut checks = false;
    let mut words = rest.iter();
    while let Some(&word) = words.next() {
        match word {
            "--checks" => checks = true,
            "--since" if since.is_none() => match words.next() {
                Some(&name) => since = Some(name),
                None => {
                    eprintln!("{USAGE}");
                    return ExitCode::from(2);
                }
            },
            name if !name.starts_with('-') && commit.is_none() => commit = Some(name),
            _ => {
                eprintln!("{USAGE}");
                return ExitCode::from(2);
            }
        }
    }
    match assurance_report(commit.unwrap_or("HEAD"), since, checks) {
        Ok(report) => {
            print!("{report}");
            eprintln!("{} written", assurance::CHANGES);
            ExitCode::SUCCESS
        }
        Err(problem) => {
            eprintln!("{problem}");
            ExitCode::FAILURE
        }
    }
}

fn assurance_report(name: &str, since: Option<&str>, checks: bool) -> Result<String, String> {
    let root = root();
    let read = |path: &str| {
        std::fs::read_to_string(root.join(path)).map_err(|error| format!("{path}: {error}"))
    };
    let baseline = assurance::read(&read(assurance::BASELINE)?)?;
    let accepted = assurance::commit(&root, &baseline.commit).map_err(|error| {
        format!(
            "{error}\nthe release's commit is not here: `git fetch origin {}`",
            baseline.commit
        )
    })?;
    let unlike = assurance::unlike(
        &baseline,
        &assurance::versions(&root, &baseline, &accepted)?,
    );
    if !unlike.is_empty() {
        return Err(unlike.join("\n"));
    }
    let commit = assurance::commit(&root, name)?;
    let now = assurance::versions(&root, &baseline, &commit)?;
    let before = match since {
        Some(name) => Some(assurance::versions(
            &root,
            &baseline,
            &assurance::commit(&root, name)?,
        )?),
        None => None,
    };
    let changes = assurance::changes(
        &format!("Assurance Forge at {}", &commit[..12]),
        &now,
        before.as_ref(),
    );
    let changes = format!("{changes:#}\n");
    let checks = if checks {
        match assurance::checks(&root, &commit) {
            Ok(found) => assurance::Checks::Known(found),
            Err(error) => assurance::Checks::NotKnown(error),
        }
    } else {
        assurance::Checks::NotAsked
    };
    let report = assurance::report(
        &baseline,
        &read(assurance::CASE)?,
        changes.as_bytes(),
        &checks,
    )?;
    let out = root.join(assurance::CHANGES);
    if let Some(folder) = out.parent() {
        std::fs::create_dir_all(folder)
            .map_err(|error| format!("{}: {error}", folder.display()))?;
    }
    std::fs::write(&out, &changes).map_err(|error| format!("{}: {error}", out.display()))?;
    Ok(report)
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

fn distribution(binary: &Path, out: &Path, release: bool) -> ExitCode {
    match make_distribution(binary, out, release) {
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
/// with `release`, the plugin as a `.zip` and af-mcp's licence texts beside them
/// (#1321), which the desktop packages leave out: they carry the marketplace.
fn make_distribution(
    binary: &Path,
    out: &Path,
    release: bool,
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

    let licences = xtask::licences::packages(&root)
        .and_then(|packages| xtask::licences::file(&packages))
        .map_err(one)?;
    let server = distribution::Server {
        binary: &bytes,
        licences: &licences,
    };
    let bundle = distribution::bundle(&root, os, &version, &server).map_err(one)?;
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
    let plugin = distribution::plugin(&root, os, &version, &server).map_err(one)?;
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
    if release {
        let archive = out.join(distribution::plugin_zip_name(
            os,
            std::env::consts::ARCH,
            &version,
        ));
        std::fs::write(&archive, distribution::zip(&plugin).map_err(one)?).map_err(io(&archive))?;
        made.push(archive);
        let beside = out.join(distribution::licences_name(
            os,
            std::env::consts::ARCH,
            &version,
        ));
        std::fs::write(&beside, &licences).map_err(io(&beside))?;
        made.push(beside);
    }
    let market = out.join("claude-code");
    if market.exists() {
        std::fs::remove_dir_all(&market).map_err(io(&market))?;
    }
    let inside = format!("plugins/{}", distribution::NAME);
    let mut files: Vec<distribution::File> = plugin
        .into_iter()
        .map(|file| distribution::File {
            path: format!("{inside}/{}", file.path),
            ..file
        })
        .collect();
    files.push(distribution::marketplace(&version));
    write_files(&market, files)?;
    made.push(market);
    Ok(made)
}

fn plugin_repository(release: &Path, out: &Path) -> ExitCode {
    match make_plugin_repository(release, out) {
        Ok(()) => {
            eprintln!("{} written", out.display());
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

/// The plugin repository in `out`, which holds nothing yet, from the files
/// of a release in `release`.
fn make_plugin_repository(release: &Path, out: &Path) -> Result<(), Vec<String>> {
    use xtask::plugin_repository::{BUILDS, files, release_names};
    if std::fs::read_dir(out).is_ok_and(|mut there| there.next().is_some()) {
        return Err(vec![format!("{}: not empty", out.display())]);
    }
    let root = root();
    let version = distribution::version(&root).map_err(|e| vec![e])?;
    let mut read = Vec::new();
    for (os, arch) in BUILDS {
        let (program, licences) = release_names(os, arch, &version);
        let (program, licences) = (release.join(program), release.join(licences));
        read.push((
            std::fs::read(&program).map_err(|e| vec![format!("{}: {e}", program.display())])?,
            std::fs::read_to_string(&licences)
                .map_err(|e| vec![format!("{}: {e}", licences.display())])?,
        ));
    }
    let servers = [0, 1, 2].map(|at: usize| distribution::Server {
        binary: &read[at].0,
        licences: &read[at].1,
    });
    write_files(out, files(&root, &version, &servers)?)
}

/// Each of `files` in the folder `out`, with its executable bit.
fn write_files(out: &Path, files: Vec<distribution::File>) -> Result<(), Vec<String>> {
    for file in files {
        let path = out.join(&file.path);
        let io = |e: std::io::Error| vec![format!("{}: {e}", path.display())];
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(io)?;
        }
        std::fs::write(&path, &file.bytes).map_err(io)?;
        #[cfg(unix)]
        if file.executable {
            use std::os::unix::fs::PermissionsExt as _;
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).map_err(io)?;
        }
    }
    Ok(())
}

fn sccg_verify(record: bool) -> ExitCode {
    match verify_sccg_release(record) {
        Ok(summary) => {
            eprintln!("{summary}");
            ExitCode::SUCCESS
        }
        Err(problems) => {
            for problem in &problems {
                eprintln!("{problem}");
            }
            eprintln!(
                "{}: not the attested release file ({} problem(s))",
                sccg_verify::CATALOGUE,
                problems.len()
            );
            ExitCode::FAILURE
        }
    }
}

/// Runs `program` with `args`, and gives its standard output, or what it
/// said on failure.
fn run(program: &str, args: &[&str]) -> Result<String, Vec<String>> {
    let out = std::process::Command::new(program)
        .args(args)
        .output()
        .map_err(|e| vec![format!("{program}: {e}")])?;
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).into_owned())
    } else {
        Err(vec![format!(
            "{program} {}: {}",
            args.join(" "),
            String::from_utf8_lossy(&out.stderr).trim()
        )])
    }
}

fn verify_sccg_release(record: bool) -> Result<String, Vec<String>> {
    use sccg_verify::{ASSET, CATALOGUE, MANIFEST, RECORDED, REPOSITORY, SUMS};
    let root = root();
    let io = |path: &Path| {
        let shown = path.display().to_string();
        move |e: std::io::Error| vec![format!("{shown}: {e}")]
    };

    // 1. The gitlink, and the release tag at it.
    let gitlink = sccg_verify::gitlink(&root).map_err(|e| vec![e])?;
    let tags = run(
        "gh",
        &[
            "api",
            "--paginate",
            "--slurp",
            &format!("repos/{REPOSITORY}/tags?per_page=100"),
        ],
    )?;
    // `--slurp` gives the pages as one array of arrays.
    let pages: Vec<serde_json::Value> =
        serde_json::from_str(&tags).map_err(|e| vec![format!("the tags of {REPOSITORY}: {e}")])?;
    let flat = serde_json::Value::Array(
        pages
            .into_iter()
            .flat_map(|page| page.as_array().cloned().unwrap_or_default())
            .collect(),
    );
    let at = sccg_verify::tags_at(&flat.to_string(), &gitlink).map_err(|e| vec![e])?;
    let tag = match at.as_slice() {
        [tag] => tag.clone(),
        [] => {
            return Err(vec![format!(
                "{}: {gitlink} is no tag of {REPOSITORY}; the submodule must be at a release",
                sccg_verify::SUBMODULE
            )]);
        }
        several => {
            return Err(vec![format!(
                "{}: {gitlink} is tagged {}; which release it is cannot be told",
                sccg_verify::SUBMODULE,
                several.join(", ")
            )]);
        }
    };

    // 2. The release's files.
    let dir = root.join("target/sccg-verify").join(&tag);
    std::fs::create_dir_all(&dir).map_err(io(&dir))?;
    let dir_text = dir.display().to_string();
    run(
        "gh",
        &[
            "release",
            "download",
            &tag,
            "--repo",
            REPOSITORY,
            "--dir",
            &dir_text,
            "--clobber",
            "--pattern",
            ASSET,
            "--pattern",
            SUMS,
            "--pattern",
            MANIFEST,
        ],
    )?;

    // 3. The attestations: the catalogue built in, and the files that give
    // its hash.
    let catalogue_path = root.join(CATALOGUE);
    let source_ref = format!("refs/tags/{tag}");
    let mut problems = Vec::new();
    for path in [catalogue_path.clone(), dir.join(SUMS), dir.join(MANIFEST)] {
        let shown = path.display().to_string();
        if let Err(failed) = run(
            "gh",
            &[
                "attestation",
                "verify",
                &shown,
                "--repo",
                REPOSITORY,
                "--signer-workflow",
                sccg_verify::SIGNER_WORKFLOW,
                "--source-ref",
                &source_ref,
            ],
        ) {
            problems.extend(failed);
        }
    }

    // 4. The hashes, and the manifest's tag and commit.
    let catalogue = std::fs::read(&catalogue_path).map_err(io(&catalogue_path))?;
    let read_text = |path: &Path| std::fs::read_to_string(path).map_err(io(path));
    let manifest = read_text(&dir.join(MANIFEST))?;
    let sums = read_text(&dir.join(SUMS))?;
    let asset = std::fs::read(dir.join(ASSET)).map_err(io(&dir.join(ASSET)))?;
    problems.extend(sccg_verify::problems(
        &gitlink, &catalogue, &manifest, &sums,
    ));
    if sccg_verify::sha256_hex(&asset) != sccg_verify::sha256_hex(&catalogue) {
        problems.push(format!(
            "{CATALOGUE} is not the {ASSET} of release {tag}: their SHA-256 differ"
        ));
    }
    match sccg_verify::manifest(&manifest) {
        Ok(release) if release.tag != tag => {
            problems.push(format!(
                "{MANIFEST} of release {tag} names tag {}",
                release.tag
            ));
        }
        _ => {}
    }
    if !problems.is_empty() {
        return Err(problems);
    }

    // 5. What the offline tests read.
    let recorded = root.join(RECORDED);
    if record {
        std::fs::create_dir_all(&recorded).map_err(io(&recorded))?;
        for (name, text) in [(SUMS, &sums), (MANIFEST, &manifest)] {
            let path = recorded.join(name);
            std::fs::write(&path, text).map_err(io(&path))?;
        }
    } else {
        for (name, text) in [(SUMS, &sums), (MANIFEST, &manifest)] {
            let path = recorded.join(name);
            let on_disk = std::fs::read_to_string(&path).unwrap_or_default();
            if !sccg_verify::same_text(&on_disk, text) {
                problems.push(format!(
                    "{RECORDED}/{name} is not release {tag}'s: run `cargo xtask sccg-verify --record` and commit it"
                ));
            }
        }
        if !problems.is_empty() {
            return Err(problems);
        }
    }
    Ok(format!(
        "{CATALOGUE}: the attested {ASSET} of release {tag} ({gitlink}), SHA-256 {}{}",
        sccg_verify::sha256_hex(&catalogue),
        if record {
            format!("; recorded in {RECORDED}")
        } else {
            String::new()
        }
    ))
}

/// Writes the pages of test results, after recording one when it is given:
/// its name, its commit and the evidence it is of.
fn results_pages(recorded: Option<(&str, &str, &[&str])>) -> ExitCode {
    let root = root();
    let made = match recorded {
        Some((page, commit, only)) => assurance::commit(&root, commit)
            .and_then(|commit| results::look_up(&root, page, &commit, only)),
        None => Ok(Vec::new()),
    }
    .and_then(|changed| Ok((changed, results::write(&root)?)));
    match made {
        Ok((changed, written)) => {
            if !changed.is_empty() {
                println!(
                    "the file of these is not as it was at the commit; read their words against the earlier one:\n  {}",
                    changed.join("\n  ")
                );
            }
            for path in written {
                println!("wrote {path}");
            }
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("results: {error}");
            ExitCode::FAILURE
        }
    }
}
