//! The catalogue built in is the file of the SCCG release recorded in
//! `testdata/sccg/release/` (G7 of `docs/roadmap/sccg-0.12.md`): its SHA-256
//! is the one the release's `manifest.json` and `SHA256SUMS` give, and its
//! version is the release's tag. `cargo xtask sccg-verify` verifies, online
//! in CI, that those files are the attested release's; this needs no
//! network.

use std::path::{Path, PathBuf};

use sha2::{Digest as _, Sha256};

fn recorded(name: &str) -> String {
    let path: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../testdata/sccg/release")
        .join(name);
    std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

fn built_in_sha256() -> String {
    Sha256::digest(af_sccg::built_in_source().as_bytes())
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

#[test]
fn the_built_in_catalogue_is_the_recorded_releases_file() {
    let manifest: serde_json::Value =
        serde_json::from_str(&recorded("manifest.json")).expect("the manifest is JSON");
    let listed = manifest["files"]
        .as_array()
        .and_then(|files| {
            files
                .iter()
                .find(|file| file["name"].as_str() == Some("sccg.full.json"))
        })
        .and_then(|file| file["sha256"].as_str())
        .expect("the manifest lists sccg.full.json with its SHA-256");
    assert_eq!(built_in_sha256(), listed, "manifest.json");

    let sums = recorded("SHA256SUMS");
    let line = sums
        .lines()
        .find(|line| line.trim_end().ends_with(" sccg.full.json"))
        .expect("SHA256SUMS lists sccg.full.json");
    assert_eq!(
        line.split_whitespace().next(),
        Some(built_in_sha256().as_str()),
        "SHA256SUMS"
    );

    let catalogue = af_sccg::built_in().expect("the built-in catalogue");
    assert_eq!(
        manifest["tag"].as_str(),
        Some(catalogue.sccg_version.as_str())
    );
}

/// The notices that ship with the application name the release built in.
#[test]
fn the_notices_name_the_built_in_release() {
    let notices = include_str!("../../../THIRD-PARTY-NOTICES.md");
    let version = &af_sccg::built_in()
        .unwrap_or_else(|error| panic!("{error:?}"))
        .sccg_version;
    for named in [
        format!("The guideline catalogue, SCCG {version} ("),
        format!("its tag `{version}`, unchanged."),
    ] {
        assert!(
            notices.contains(&named),
            "THIRD-PARTY-NOTICES.md: no {named:?}"
        );
    }
}
