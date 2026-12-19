//! The SCCG catalogue's release, checked offline (G7 of
//! `docs/roadmap/sccg-0.12.md`): the submodule's gitlink and its
//! `dist/sccg.full.json` are what the release recorded in
//! `testdata/sccg/release/` (its `manifest.json` and `SHA256SUMS`, downloaded
//! and their attestations verified by `cargo xtask sccg-verify --record`)
//! gives. The attestation itself is verified online, by the command, in CI.
//! Each check is shown to fire on the real files changed to break it.

use std::fs;
use std::path::{Path, PathBuf};

use xtask::sccg_verify::{
    ASSET, CATALOGUE, MANIFEST, RECORDED, SUMS, gitlink, manifest, problems, sha256_hex,
    sums_entry, tags_at,
};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read(path: &str) -> String {
    fs::read_to_string(root().join(path)).unwrap_or_else(|error| panic!("{path}: {error}"))
}

fn catalogue() -> Vec<u8> {
    fs::read(root().join(CATALOGUE)).unwrap_or_else(|error| panic!("{CATALOGUE}: {error}"))
}

fn recorded(name: &str) -> String {
    read(&format!("{RECORDED}/{name}"))
}

#[test]
fn the_submodule_is_the_recorded_release() {
    let link = gitlink(&root()).expect("the submodule's gitlink");
    let found = problems(&link, &catalogue(), &recorded(MANIFEST), &recorded(SUMS));
    assert!(found.is_empty(), "{found:#?}");
}

#[test]
fn the_recorded_release_is_the_catalogue_built_in() {
    let release = manifest(&recorded(MANIFEST)).expect("the recorded manifest");
    let sccg: serde_json::Value =
        serde_json::from_slice(&catalogue()).expect("the catalogue is JSON");
    assert_eq!(sccg["sccg_version"].as_str(), Some(release.tag.as_str()));
    assert_eq!(
        sums_entry(&recorded(SUMS), ASSET),
        Some(release.catalogue_sha256)
    );
}

#[test]
fn a_changed_catalogue_is_refused_by_both_hashes() {
    let link = gitlink(&root()).expect("the submodule's gitlink");
    let mut changed = catalogue();
    changed.push(b'\n');
    let found = problems(&link, &changed, &recorded(MANIFEST), &recorded(SUMS));
    assert_eq!(found.len(), 2, "{found:#?}");
    assert!(found[0].contains(MANIFEST), "{}", found[0]);
    assert!(found[1].contains(SUMS), "{}", found[1]);
}

#[test]
fn another_commit_is_refused() {
    let other = "0000000000000000000000000000000000000000";
    let found = problems(other, &catalogue(), &recorded(MANIFEST), &recorded(SUMS));
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(found[0].contains(other), "{}", found[0]);
}

#[test]
fn a_release_without_the_catalogue_is_refused() {
    let link = gitlink(&root()).expect("the submodule's gitlink");
    let sums: String = recorded(SUMS)
        .lines()
        .filter(|line| !line.ends_with(ASSET))
        .map(|line| format!("{line}\n"))
        .collect();
    let manifest_text = recorded(MANIFEST).replace(
        &format!("\"name\": \"{ASSET}\""),
        "\"name\": \"renamed.json\"",
    );
    let found = problems(&link, &catalogue(), &manifest_text, &sums);
    assert_eq!(found.len(), 2, "{found:#?}");
    assert!(found[0].contains("no `sha256`"), "{}", found[0]);
    assert!(found[1].contains("no line"), "{}", found[1]);
}

#[test]
fn sums_are_read_as_sha256sum_writes_them() {
    let hash = sha256_hex(b"");
    assert_eq!(
        hash,
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
    let sums = format!("{hash}  a.json\r\n{} *{ASSET}\r\n", hash.to_uppercase());
    assert_eq!(sums_entry(&sums, "a.json"), Some(hash.clone()));
    assert_eq!(sums_entry(&sums, ASSET), Some(hash));
    assert_eq!(sums_entry(&sums, "json"), None);
}

#[test]
fn the_tag_is_found_by_its_commit() {
    // As GitHub's list of tags gives them.
    let tags = r#"[
        {"name": "0.12.2", "commit": {"sha": "ad6a7f9933031680f923e4f961fe4440339a2e0e"}},
        {"name": "0.12.1", "commit": {"sha": "1111111111111111111111111111111111111111"}}
    ]"#;
    assert_eq!(
        tags_at(tags, "ad6a7f9933031680f923e4f961fe4440339a2e0e"),
        Ok(vec!["0.12.2".to_owned()])
    );
    assert_eq!(
        tags_at(tags, "2222222222222222222222222222222222222222"),
        Ok(vec![])
    );
}
