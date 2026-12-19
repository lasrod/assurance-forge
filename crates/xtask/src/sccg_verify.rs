//! `cargo xtask sccg-verify`: the SCCG catalogue built in is the attested
//! release file for the tag the submodule points at (G7 of
//! `docs/roadmap/sccg-0.12.md`; SG1 of `docs/roadmap/milestone-3-sccg.md`).
//!
//! The command, which needs the network and `gh`, and runs in CI:
//!
//! 1. reads the submodule's gitlink and finds the release tag at that commit;
//! 2. downloads the release's `sccg.full.json`, `SHA256SUMS` and
//!    `manifest.json` with `gh release download`;
//! 3. verifies the attestation of the submodule's `dist/sccg.full.json`, and
//!    of the downloaded `SHA256SUMS` and `manifest.json`, with
//!    `gh attestation verify`, the release workflow as the signer and the
//!    tag as the source ref;
//! 4. checks the SHA-256 of the submodule's file against the downloaded
//!    file, `SHA256SUMS` and the manifest, and the manifest's commit against
//!    the gitlink;
//! 5. checks that `testdata/sccg/release/` holds the downloaded `SHA256SUMS`
//!    and `manifest.json`; with `--record` it writes them there instead.
//!
//! What is recorded in `testdata/sccg/release/` is what the offline tests
//! compare against, without the network: `af-sccg`'s, the catalogue built
//! in, and this crate's, the submodule's file and gitlink.
//!
//! The checks themselves are the pure functions here; `main.rs` runs `git`
//! and `gh` around them.

use std::path::Path;
use std::process::Command;

use sha2::{Digest as _, Sha256};

/// The SCCG repository, on GitHub.
pub const REPOSITORY: &str = "lasrod/safety-case-core-guidelines";
/// The workflow that builds and attests SCCG's releases.
pub const SIGNER_WORKFLOW: &str =
    "lasrod/safety-case-core-guidelines/.github/workflows/release.yml";
/// The submodule, from the repository's root.
pub const SUBMODULE: &str = "external/safety-case-core-guidelines";
/// The catalogue `af-sccg` builds in, from the repository's root.
pub const CATALOGUE: &str = "external/safety-case-core-guidelines/dist/sccg.full.json";
/// The catalogue's name among the release's files.
pub const ASSET: &str = "sccg.full.json";
/// The release's checksums.
pub const SUMS: &str = "SHA256SUMS";
/// The release's manifest.
pub const MANIFEST: &str = "manifest.json";
/// Where the release's `SHA256SUMS` and `manifest.json` are recorded.
pub const RECORDED: &str = "testdata/sccg/release";

/// The SHA-256 of `bytes`, in lower-case hex.
pub fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// The hash `SHA256SUMS` gives `name`, as `sha256sum` writes it
/// (`<hash>  <name>`, or `<hash> *<name>` for a binary read).
pub fn sums_entry(sums: &str, name: &str) -> Option<String> {
    sums.lines().find_map(|line| {
        let (hash, rest) = line.trim_end().split_once(' ')?;
        let file = rest.strip_prefix(' ').or_else(|| rest.strip_prefix('*'))?;
        (file == name).then(|| hash.to_ascii_lowercase())
    })
}

/// What `manifest.json` says of the release: its tag, its commit and the
/// catalogue's hash.
#[derive(Debug, PartialEq, Eq)]
pub struct Manifest {
    pub tag: String,
    pub commit: String,
    pub catalogue_sha256: String,
}

/// Reads a release's `manifest.json`.
///
/// # Errors
///
/// When it is not JSON, or lacks the tag, the commit or the catalogue's
/// entry in `files`.
pub fn manifest(text: &str) -> Result<Manifest, String> {
    let value: serde_json::Value =
        serde_json::from_str(text).map_err(|e| format!("{MANIFEST}: {e}"))?;
    let field = |key: &str| {
        value[key]
            .as_str()
            .map(str::to_owned)
            .ok_or_else(|| format!("{MANIFEST}: no `{key}`"))
    };
    let catalogue_sha256 = value["files"]
        .as_array()
        .and_then(|files| {
            files
                .iter()
                .find(|file| file["name"].as_str() == Some(ASSET))
        })
        .and_then(|file| file["sha256"].as_str())
        .map(str::to_ascii_lowercase)
        .ok_or_else(|| format!("{MANIFEST}: no `sha256` for {ASSET} in `files`"))?;
    Ok(Manifest {
        tag: field("tag")?,
        commit: field("commit")?,
        catalogue_sha256,
    })
}

/// The names of the tags at `commit`, from GitHub's list of a repository's
/// tags (`GET /repos/{owner}/{repo}/tags`, each page a JSON array).
///
/// # Errors
///
/// When the list is not that JSON.
pub fn tags_at(tags: &str, commit: &str) -> Result<Vec<String>, String> {
    let list: Vec<serde_json::Value> =
        serde_json::from_str(tags).map_err(|e| format!("the tags of {REPOSITORY}: {e}"))?;
    Ok(list
        .iter()
        .filter(|tag| tag["commit"]["sha"].as_str() == Some(commit))
        .filter_map(|tag| tag["name"].as_str().map(str::to_owned))
        .collect())
}

/// What is wrong between the submodule, at `gitlink` with `catalogue` as
/// its `dist/sccg.full.json`, and a release's `manifest.json` and
/// `SHA256SUMS`: nothing when the catalogue is that release's file.
pub fn problems(gitlink: &str, catalogue: &[u8], manifest_text: &str, sums: &str) -> Vec<String> {
    let mut problems = Vec::new();
    let hash = sha256_hex(catalogue);
    match manifest(manifest_text) {
        Ok(release) => {
            if release.commit != gitlink {
                problems.push(format!(
                    "{SUBMODULE} is at {gitlink}, but {MANIFEST} of {} is commit {}",
                    release.tag, release.commit
                ));
            }
            if release.catalogue_sha256 != hash {
                problems.push(format!(
                    "{CATALOGUE} has SHA-256 {hash}, but {MANIFEST} of {} gives {}",
                    release.tag, release.catalogue_sha256
                ));
            }
        }
        Err(problem) => problems.push(problem),
    }
    match sums_entry(sums, ASSET) {
        Some(listed) if listed == hash => {}
        Some(listed) => problems.push(format!(
            "{CATALOGUE} has SHA-256 {hash}, but {SUMS} gives {listed}"
        )),
        None => problems.push(format!("{SUMS}: no line for {ASSET}")),
    }
    problems
}

/// Whether two texts are the same but for line endings.
pub fn same_text(a: &str, b: &str) -> bool {
    a.replace("\r\n", "\n") == b.replace("\r\n", "\n")
}

/// The commit the repository at `root` records for the submodule (its
/// gitlink in the index), as `git ls-files --stage` gives it.
///
/// # Errors
///
/// When `git` cannot be run, or gives no gitlink for the submodule.
pub fn gitlink(root: &Path) -> Result<String, String> {
    let out = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["ls-files", "--stage", "--", SUBMODULE])
        .output()
        .map_err(|e| format!("git: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "git ls-files: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    let text = String::from_utf8_lossy(&out.stdout);
    // `160000 <commit> 0\t<path>`: mode 160000 is a gitlink.
    text.lines()
        .find_map(|line| {
            let mut parts = line.split_whitespace();
            (parts.next() == Some("160000"))
                .then(|| parts.next().map(str::to_owned))
                .flatten()
        })
        .ok_or_else(|| format!("{SUBMODULE}: no gitlink in the index"))
}
