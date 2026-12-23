//! The licence texts of the packages af-mcp is built of, which go with every
//! copy of it given out: in the Claude Desktop bundle and the Claude Code
//! plugin, and beside af-mcp alone in a release (#1510). MIT, BSD, Apache-2.0
//! and Unicode-3.0 ask for their text or notice with a copy. The desktop
//! application lists its own under Help ▸ About (`ui/scripts/licences.mjs`).

use serde_json::Value;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;

/// The file in the bundle and the plugin.
pub const FILE: &str = "PACKAGE-LICENSES.txt";

/// A package and what its folder says of its licence.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Package {
    pub name: String,
    pub version: String,
    /// Its SPDX expression.
    pub licence: String,
    pub repository: String,
    /// What each of its licence files says; none when it has none.
    pub texts: Vec<String>,
}

/// Every package's name, version and licence, and each text once, under the
/// packages it is of. A package with no text of its own is given that of one
/// from the same repository under the same licence.
///
/// # Errors
///
/// Names each package that has no text: nothing is given out without it.
pub fn file(packages: &[Package]) -> Result<String, String> {
    let mut texts: BTreeMap<&str, Vec<&Package>> = BTreeMap::new();
    let mut without = Vec::new();
    for package in packages {
        let own = if package.texts.is_empty() {
            packages.iter().find(|other| {
                !other.texts.is_empty()
                    && !package.repository.is_empty()
                    && other.repository == package.repository
                    && other.licence == package.licence
            })
        } else {
            Some(package)
        };
        match own {
            Some(own) => {
                for text in &own.texts {
                    texts.entry(text).or_default().push(package);
                }
            }
            None => without.push(format!("{} {}", package.name, package.version)),
        }
    }
    if !without.is_empty() {
        return Err(format!(
            "no licence text in the package, nor in another of its repository: {}",
            without.join(", ")
        ));
    }
    let mut parts: Vec<(String, &str)> = texts
        .into_iter()
        .map(|(text, mut of)| {
            of.sort_by(|a, b| (&a.name, &a.version).cmp(&(&b.name, &b.version)));
            let names: Vec<String> = of
                .iter()
                .map(|p| format!("{} {} ({})", p.name, p.version, p.licence))
                .collect();
            (names.join("\n"), text)
        })
        .collect();
    parts.sort();
    let rule = "-".repeat(72);
    let mut out = String::from(
        "The licences of the packages af-mcp is built of, each text once, under the\n\
         packages it is of. Assurance Forge's own licence is in LICENSE.md.\n",
    );
    for (names, text) in parts {
        out.push_str(&format!("\n{rule}\n{names}\n{rule}\n\n{text}\n"));
    }
    Ok(out)
}

/// The packages `cargo tree` says af-mcp is built of on this system, but the
/// workspace's own.
///
/// # Errors
///
/// When Cargo fails, or its answer does not read.
pub fn packages(root: &Path) -> Result<Vec<Package>, String> {
    let tree = cargo(
        root,
        &[
            "tree", "--locked", "-p", "af-mcp", "-e", "normal", "--prefix", "none", "--format",
            "{p}",
        ],
    )?;
    let metadata = cargo(root, &["metadata", "--locked", "--format-version", "1"])?;
    let metadata: Value =
        serde_json::from_str(&metadata).map_err(|e| format!("cargo metadata: {e}"))?;
    let word = |value: &Value| value.as_str().unwrap_or_default().to_owned();
    let mut known = BTreeMap::new();
    for package in metadata["packages"].as_array().into_iter().flatten() {
        // The workspace's own have no source.
        if !package["source"].is_null() {
            known.insert((word(&package["name"]), word(&package["version"])), package);
        }
    }
    let mut found = BTreeMap::new();
    for line in tree.lines() {
        let mut words = line.split_whitespace();
        let (Some(name), Some(version)) = (words.next(), words.next()) else {
            continue;
        };
        let key = (name.to_owned(), version.trim_start_matches('v').to_owned());
        let Some(package) = known.get(&key) else {
            continue;
        };
        let folder = PathBuf::from(word(&package["manifest_path"]))
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_default();
        found.insert(
            key.clone(),
            Package {
                name: key.0,
                version: key.1,
                licence: word(&package["license"]),
                repository: word(&package["repository"]),
                texts: texts_in(&folder)?,
            },
        );
    }
    Ok(found.into_values().collect())
}

/// What the licence files of a package's folder say, in the order of their
/// names: LICENSE, LICENSE-MIT, LICENCE.md, COPYING, NOTICE, UNLICENSE.
fn texts_in(folder: &Path) -> Result<Vec<String>, String> {
    let fail = |e: std::io::Error| format!("{}: {e}", folder.display());
    let mut files = Vec::new();
    for entry in std::fs::read_dir(folder).map_err(fail)? {
        let path = entry.map_err(fail)?.path();
        let name = path
            .file_name()
            .map(|name| name.to_string_lossy().to_lowercase())
            .unwrap_or_default();
        let is_licence = ["license", "licence", "copying", "notice", "unlicense"]
            .iter()
            .any(|start| name.starts_with(start));
        if is_licence && path.is_file() {
            files.push(path);
        }
    }
    files.sort();
    let mut texts = Vec::new();
    for path in files {
        let bytes = std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        let text = String::from_utf8_lossy(&bytes).replace("\r\n", "\n");
        let text = text.trim();
        if !text.is_empty() {
            texts.push(text.to_owned());
        }
    }
    Ok(texts)
}

fn cargo(root: &Path, arguments: &[&str]) -> Result<String, String> {
    let program = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_owned());
    let out = Command::new(program)
        .args(arguments)
        .current_dir(root)
        .output()
        .map_err(|e| format!("cargo {}: {e}", arguments[0]))?;
    if !out.status.success() {
        return Err(format!(
            "cargo {}: {}",
            arguments[0],
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    String::from_utf8(out.stdout).map_err(|e| format!("cargo {}: {e}", arguments[0]))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn package(name: &str, repository: &str, texts: &[&str]) -> Package {
        Package {
            name: name.to_owned(),
            version: "1.0.0".to_owned(),
            licence: "MIT".to_owned(),
            repository: repository.to_owned(),
            texts: texts.iter().map(|text| (*text).to_owned()).collect(),
        }
    }

    #[test]
    fn a_text_several_packages_share_is_given_once_under_all_their_names() {
        let made = file(&[
            package("b", "", &["Text one"]),
            package("a", "", &["Text one", "Text two"]),
            package("c", "", &["Text two"]),
        ])
        .unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(made.matches("Text one").count(), 1);
        assert!(made.contains("a 1.0.0 (MIT)\nb 1.0.0 (MIT)\n---"), "{made}");
        assert_eq!(made.matches("Text two").count(), 1);
        assert!(made.contains("a 1.0.0 (MIT)\nc 1.0.0 (MIT)\n---"), "{made}");
    }

    #[test]
    fn a_package_without_a_text_takes_its_repositorys_or_is_refused() {
        let shared = [
            package("with", "https://example.org/r", &["The text"]),
            package("without", "https://example.org/r", &[]),
        ];
        let made = file(&shared).unwrap_or_else(|e| panic!("{e}"));
        assert!(made.contains("with 1.0.0 (MIT)\nwithout 1.0.0 (MIT)"));

        let mut other_licence = shared.clone();
        other_licence[1].licence = "BSD-3-Clause".to_owned();
        for lacking in [
            other_licence.to_vec(),
            vec![package("without", "https://example.org/other", &[])],
            vec![
                package("with", "", &["The text"]),
                package("without", "", &[]),
            ],
        ] {
            let refused = file(&lacking);
            assert!(
                matches!(&refused, Err(why) if why.ends_with(": without 1.0.0")),
                "{refused:?}"
            );
        }
    }

    #[test]
    fn every_package_af_mcp_is_built_of_here_has_a_licence_text() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let packages = packages(&root).unwrap_or_else(|e| panic!("{e}"));
        for name in ["serde", "rmcp"] {
            assert!(packages.iter().any(|p| p.name == name), "{name}");
        }
        assert!(!packages.iter().any(|p| p.name == "af-api"), "our own");
        let made = file(&packages).unwrap_or_else(|e| panic!("{e}"));
        for package in &packages {
            let line = format!("{} {} (", package.name, package.version);
            assert!(made.contains(&line), "{line}");
        }
    }
}
