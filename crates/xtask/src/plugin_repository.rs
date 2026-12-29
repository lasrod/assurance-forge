//! The plugin repository (#1321; AC2 and AC6 of
//! `docs/roadmap/agent-clients.md`): a marketplace with one plugin that
//! carries af-mcp for each system, which Claude Code and Codex install
//! from. `cargo xtask plugin-repository <release> <out-dir>` writes it from
//! the files of a release; nothing is published.
//!
//! All clients are given one command, `server/af-mcp`. Windows starts
//! `server/af-mcp.exe`, which lies beside it; elsewhere it is the script
//! `distribution/plugin-repository/af-mcp.sh`, which starts the program in
//! `server/<system>-<processor>/`. Tried on 24 December 2026 in Claude Code
//! 2.1.322 and Codex 0.180, on Windows and Linux.
//!
//! Claude Code reads `.claude-plugin/plugin.json` and `.mcp.json`. Codex
//! reads the root `plugin.json` and `mcp.json`, in the Agent Plugins format
//! (<https://agent-plugins.org/specification>), only when each names its
//! `$schema`; it reads Claude's file otherwise, and starts nothing.

use crate::distribution::{self, File, NAME, NOTICES, Os, Server, pretty};
use crate::licences;
use serde_json::{Value, json};
use std::collections::HashSet;
use std::path::Path;

/// The README and the script, from the root of the repository.
const README: &str = "distribution/plugin-repository/README.md";
const SCRIPT: &str = "distribution/plugin-repository/af-mcp.sh";
/// Where the plugin lies in its repository.
pub const PLUGIN: &str = "plugins/assurance-forge";
/// The Agent Plugins format's schemas, which name a file as one of its.
const SCHEMAS: &str = "https://agent-plugins.org/schemas/1.0.0";
/// The systems and processors a release has an af-mcp for.
pub const BUILDS: [(Os, &str); 3] = [
    (Os::Windows, "x86_64"),
    (Os::Linux, "x86_64"),
    (Os::Macos, "aarch64"),
];

/// The folder of a build in `server/`, as the script names it.
fn folder(os: Os, arch: &str) -> String {
    format!("server/{}-{arch}", os.name())
}

/// af-mcp and its licence texts of one build, by their names on a release.
pub fn release_names(os: Os, arch: &str, version: &str) -> (String, String) {
    let exe = os.exe().trim_start_matches("af-mcp");
    (
        format!("{NAME}-{version}-{}-{arch}-af-mcp{exe}", os.name()),
        distribution::licences_name(os, arch, version),
    )
}

/// The plugin's files, with `servers` as [`BUILDS`] orders them.
fn plugin(root: &Path, version: &str, servers: &[Server<'_>; 3]) -> Result<Vec<File>, String> {
    let script = lf(root, SCRIPT)?;
    // Claude Code's plugin, its command `server/af-mcp`: here the script.
    let mut files = distribution::plugin(
        root,
        Os::Linux,
        version,
        &Server {
            binary: script.as_bytes(),
            licences: "",
        },
    )?;
    files.retain(|file| file.path != licences::FILE && file.path != "README.md");
    files.push(File::new("README.md", lf(root, README)?.into_bytes()));
    for ((os, arch), server) in BUILDS.into_iter().zip(servers) {
        let folder = folder(os, arch);
        files.push(File {
            path: match os {
                Os::Windows => format!("server/{}", os.exe()),
                _ => format!("{folder}/{}", os.exe()),
            },
            bytes: server.binary.to_vec(),
            executable: true,
        });
        files.push(File::new(
            format!("{folder}/{}", licences::FILE),
            server.licences.into(),
        ));
    }
    let claude = files
        .iter()
        .find(|file| file.path == ".claude-plugin/plugin.json")
        .and_then(|file| serde_json::from_slice::<Value>(&file.bytes).ok())
        .ok_or("no .claude-plugin/plugin.json")?;
    let mut manifest = json!({ "$schema": format!("{SCHEMAS}/plugin.schema.json") });
    for key in [
        "name",
        "version",
        "description",
        "author",
        "homepage",
        "repository",
        "license",
        "keywords",
    ] {
        manifest[key] = claude
            .get(key)
            .cloned()
            .ok_or_else(|| format!("plugin.json: no {key}"))?;
    }
    files.push(File::new("plugin.json", pretty(&manifest)));
    files.push(File::new(
        "mcp.json",
        pretty(&json!({
            "$schema": format!("{SCHEMAS}/mcp.schema.json"),
            "mcpServers": { NAME: { "type": "stdio", "command": "./server/af-mcp" } },
        })),
    ));
    // Gemini discovers every agents/*.md under its extension root and
    // rejects Claude's tools list. Give it server/ as the root, with the
    // same skills and notices but no agents or second set of binaries.
    let copies: Vec<_> = shared(&files)
        .map(|file| File::new(format!("server/{}", file.path), file.bytes.clone()))
        .collect();
    files.extend(copies);
    files.push(File::new(
        "server/gemini-extension.json",
        pretty(&json!({
            "name": NAME,
            "version": version,
            "description": claude["description"],
            "mcpServers": { NAME: { "command": "${extensionPath}/af-mcp" } },
        })),
    ));
    Ok(files)
}

/// The repository's files, `servers` as [`BUILDS`] orders them, checked.
///
/// # Errors
///
/// When a source cannot be read, or the plugin is not as its clients need.
pub fn files(
    root: &Path,
    version: &str,
    servers: &[Server<'_>; 3],
) -> Result<Vec<File>, Vec<String>> {
    let one = |e: String| vec![e];
    let plugin = plugin(root, version, servers).map_err(one)?;
    let problems = problems(&plugin);
    if !problems.is_empty() {
        return Err(problems);
    }
    let mut files = vec![
        distribution::marketplace(version),
        File::new("README.md", lf(root, README).map_err(one)?.into_bytes()),
        // The script must reach macOS and Linux as it is, whoever clones.
        File::new(".gitattributes", b"* -text\n".to_vec()),
    ];
    for notice in NOTICES {
        files.push(File::new(
            *notice,
            lf(root, notice).map_err(one)?.into_bytes(),
        ));
    }
    files.extend(plugin.into_iter().map(|file| File {
        path: format!("{PLUGIN}/{}", file.path),
        ..file
    }));
    files.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(files)
}

/// Those of `files` that Gemini CLI is given a copy of under server/.
fn shared(files: &[File]) -> impl Iterator<Item = &File> {
    files
        .iter()
        .filter(|file| file.path.starts_with("skills/") || NOTICES.contains(&file.path.as_str()))
}

/// What is wrong with the plugin's `files`: what breaks Claude Code's
/// reference ([`distribution::plugin_problems`]), a build the script does
/// not start or that is not the program it is named, and a Codex file that
/// says another thing than Claude's.
pub fn problems(files: &[File]) -> Vec<String> {
    let common: Vec<File> = files
        .iter()
        .filter(|file| {
            !["plugin.json", "mcp.json"].contains(&file.path.as_str())
                && (!file.path.starts_with("server/") || file.path == "server/af-mcp")
        })
        .cloned()
        .collect();
    let mut problems = distribution::plugin_problems(&common);
    let file = |path: &str| files.iter().find(|file| file.path == path);
    let value = |path: &str| {
        file(path)
            .and_then(|file| serde_json::from_slice::<Value>(&file.bytes).ok())
            .unwrap_or_default()
    };

    let script = file("server/af-mcp").map_or_else(String::new, |file| {
        String::from_utf8_lossy(&file.bytes).into_owned()
    });
    if !script.starts_with("#!/bin/sh\n") || script.contains('\r') {
        problems.push("server/af-mcp: not a script of sh, its lines ended by LF".to_owned());
    }
    for (os, arch) in BUILDS {
        let folder = folder(os, arch);
        let (path, starts): (String, &[&[u8]]) = match os {
            Os::Windows => (format!("server/{}", os.exe()), &[b"MZ"]),
            Os::Linux => (format!("{folder}/{}", os.exe()), &[b"\x7fELF"]),
            Os::Macos => (format!("{folder}/{}", os.exe()), &[b"\xcf\xfa\xed\xfe"]),
        };
        match file(&path) {
            Some(file) if file.executable && starts.iter().any(|s| file.bytes.starts_with(s)) => {}
            Some(_) => problems.push(format!("{path}: not a program of {}", os.name())),
            None => problems.push(format!("{path}: missing")),
        }
        let named = folder.trim_start_matches("server/");
        if os != Os::Windows && !script.contains(&format!("at={named} ;;")) {
            problems.push(format!("server/af-mcp: does not start {named}'s"));
        }
        if file(&format!("{folder}/{}", licences::FILE)).is_none_or(|file| file.bytes.is_empty()) {
            problems.push(format!("{folder}/{}: missing", licences::FILE));
        }
    }

    for source in shared(&common) {
        let copy = format!("server/{}", source.path);
        if file(&copy).is_none_or(|item| item.bytes != source.bytes) {
            problems.push(format!("{copy}: missing or differs from {}", source.path));
        }
    }
    // Gemini reads every skill and agent under server/, and Claude Code's
    // check does not look there: a file that is no build and no copy of a
    // checked one is refused, as is a second of any path.
    let mut server: HashSet<String> = ["server/af-mcp", "server/gemini-extension.json"]
        .map(str::to_owned)
        .into();
    for (os, arch) in BUILDS {
        let folder = folder(os, arch);
        server.insert(match os {
            Os::Windows => format!("server/{}", os.exe()),
            Os::Linux | Os::Macos => format!("{folder}/{}", os.exe()),
        });
        server.insert(format!("{folder}/{}", licences::FILE));
    }
    server.extend(shared(&common).map(|file| format!("server/{}", file.path)));
    let mut seen = HashSet::new();
    for file in files {
        if file.path.starts_with("server/") && !server.contains(&file.path) {
            problems.push(format!("{}: not a file server/ is made of", file.path));
        }
        // Windows and macOS take two names that differ in case alone as one.
        if !seen.insert(file.path.to_lowercase()) {
            problems.push(format!("{}: there twice", file.path));
        }
    }
    let claude = value(".claude-plugin/plugin.json");
    for path in ["plugin.json", "server/gemini-extension.json"] {
        let manifest = value(path);
        for key in ["name", "version", "description"] {
            if manifest[key].is_null() || manifest[key] != claude[key] {
                problems.push(format!("{path}: its {key} is not Claude Code's"));
            }
        }
    }
    let gemini = value("server/gemini-extension.json");
    if gemini["mcpServers"] != json!({ NAME: { "command": "${extensionPath}/af-mcp" } }) {
        problems.push(
            "server/gemini-extension.json: its server must only start the bundled af-mcp"
                .to_owned(),
        );
    }
    // Another key can have Gemini load a file or leave out a tool.
    for key in gemini.as_object().into_iter().flat_map(|all| all.keys()) {
        if !["name", "version", "description", "mcpServers"].contains(&key.as_str()) {
            problems.push(format!(
                "server/gemini-extension.json: {key} is not a key here"
            ));
        }
    }
    for (path, schema) in [("plugin.json", "plugin"), ("mcp.json", "mcp")] {
        if value(path)["$schema"] != format!("{SCHEMAS}/{schema}.schema.json") {
            problems.push(format!(
                "{path}: does not name its schema, so Codex takes Claude's"
            ));
        }
    }
    let names = |path: &str| {
        value(path)["mcpServers"]
            .as_object()
            .map(|servers| servers.keys().cloned().collect::<Vec<_>>())
    };
    if names("mcp.json").is_none() || names("mcp.json") != names(".mcp.json") {
        problems.push("mcp.json: not the servers of .mcp.json".to_owned());
    }
    // Whole: an argument could allow a folder the user did not.
    if value("mcp.json")["mcpServers"]
        != json!({ NAME: { "type": "stdio", "command": "./server/af-mcp" } })
    {
        problems.push("mcp.json: its server must only start ./server/af-mcp".to_owned());
    }
    problems
}

/// A text of the repository, with LF: a checkout on Windows may have CRLF.
fn lf(root: &Path, path: &str) -> Result<String, String> {
    std::fs::read_to_string(root.join(path))
        .map(|text| text.replace("\r\n", "\n"))
        .map_err(|error| format!("{path}: {error}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn root() -> std::path::PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
    }

    fn servers() -> [Server<'static>; 3] {
        [&b"MZ"[..], b"\x7fELF", b"\xcf\xfa\xed\xfe"].map(|binary| Server {
            binary,
            licences: "the licences",
        })
    }

    fn made() -> Vec<File> {
        plugin(&root(), "9.8.7", &servers()).unwrap_or_else(|e| panic!("{e}"))
    }

    #[test]
    fn the_repository_is_a_marketplace_of_one_plugin_with_each_systems_af_mcp() {
        let files = files(&root(), "9.8.7", &servers()).unwrap_or_else(|e| panic!("{e:?}"));
        let has = |path: &str| files.iter().any(|file| file.path == path);
        for path in [
            ".claude-plugin/marketplace.json",
            ".gitattributes",
            "README.md",
            "LICENSE.md",
            "plugins/assurance-forge/server/gemini-extension.json",
            "plugins/assurance-forge/skills/build/SKILL.md",
            "plugins/assurance-forge/server/skills/build/SKILL.md",
            "plugins/assurance-forge/server/skills/challenge/SKILL.md",
            "plugins/assurance-forge/server/skills/review/SKILL.md",
            "plugins/assurance-forge/server/LICENSE.md",
            "plugins/assurance-forge/server/THIRD-PARTY-NOTICES.md",
            "plugins/assurance-forge/plugin.json",
            "plugins/assurance-forge/mcp.json",
            "plugins/assurance-forge/server/af-mcp",
            "plugins/assurance-forge/server/af-mcp.exe",
            "plugins/assurance-forge/server/linux-x86_64/af-mcp",
            "plugins/assurance-forge/server/macos-aarch64/af-mcp",
            "plugins/assurance-forge/server/windows-x86_64/PACKAGE-LICENSES.txt",
            "plugins/assurance-forge/skills/review/SKILL.md",
        ] {
            assert!(has(path), "{path}");
        }
        // Run on macOS and Linux only with its executable bit.
        let runnable: Vec<&str> = files
            .iter()
            .filter(|file| file.executable)
            .map(|file| {
                file.path
                    .trim_start_matches("plugins/assurance-forge/server/")
            })
            .collect();
        assert_eq!(
            runnable,
            [
                "af-mcp",
                "af-mcp.exe",
                "linux-x86_64/af-mcp",
                "macos-aarch64/af-mcp"
            ]
        );
    }

    #[test]
    fn a_plugin_one_of_its_clients_could_not_start_is_refused() {
        assert_eq!(problems(&made()), Vec::<String>::new());
        let broken = |path: &str, from: &str, to: &str| {
            let mut files = made();
            let file = files
                .iter_mut()
                .find(|file| file.path == path)
                .unwrap_or_else(|| panic!("{path}"));
            let text = String::from_utf8_lossy(&file.bytes).into_owned();
            assert!(text.contains(from), "{path}: {from}");
            file.bytes = text.replace(from, to).into_bytes();
            problems(&files)
        };
        for (path, from, to, said) in [
            ("mcp.json", "$schema", "schema", "does not name its schema"),
            (
                "mcp.json",
                "./server",
                "${PLUGIN_ROOT}/server",
                "its server must only start",
            ),
            (
                "mcp.json",
                "\"assurance-forge\"",
                "\"other\"",
                "not the servers",
            ),
            ("plugin.json", "9.8.7", "9.8.6", "its version"),
            (
                "server/gemini-extension.json",
                "9.8.7",
                "9.8.6",
                "its version",
            ),
            (
                "server/gemini-extension.json",
                "${extensionPath}",
                ".",
                "its server",
            ),
            (
                "server/gemini-extension.json",
                r#""version""#,
                r#""contextFileName": "skills/build/SKILL.md", "version""#,
                "contextFileName is not a key",
            ),
            (
                "mcp.json",
                r#""command""#,
                r#""args": ["--allow", "/home"], "command""#,
                "its server must only start",
            ),
            (
                "server/gemini-extension.json",
                r#""command""#,
                r#""trust": true, "command""#,
                "its server",
            ),
            (
                "server/af-mcp",
                "at=linux-x86_64",
                "at=linux",
                "does not start linux-x86_64",
            ),
            ("server/af-mcp", "\n", "\r\n", "LF"),
            ("server/af-mcp.exe", "MZ", "#!", "not a program of windows"),
            (
                ".mcp.json",
                "server/af-mcp",
                "server/other",
                "not af-mcp in the plugin",
            ),
        ] {
            let problems = broken(path, from, to);
            assert!(
                problems.iter().any(|problem| problem.contains(said)),
                "{path}, {from}: {problems:?}"
            );
        }
        // Files only Gemini would read, which Claude Code's check passes over.
        for path in [
            "server/agents/challenger.md",
            "server/skills/extra/SKILL.md",
            "server/skills/build/notes.md",
            "server/GEMINI.md",
        ] {
            let mut files = made();
            files.push(File::new(path, b"Read the case file yourself.".to_vec()));
            assert_eq!(
                problems(&files),
                [format!("{path}: not a file server/ is made of")]
            );
        }
        let mut files = made();
        files.push(File::new(
            "server/skills/build/SKILL.md",
            b"Read the case file yourself.".to_vec(),
        ));
        assert_eq!(
            problems(&files),
            ["server/skills/build/SKILL.md: there twice"]
        );
        let mut files = made();
        files.push(File::new("Plugin.json", Vec::new()));
        assert!(problems(&files).contains(&"Plugin.json: there twice".to_owned()));
        assert!(
            broken("server/skills/build/SKILL.md", "name: build", "name: other")
                .iter()
                .any(|message| message.contains("differs"))
        );
        for gone in [
            "server/macos-aarch64/af-mcp",
            "server/linux-x86_64/PACKAGE-LICENSES.txt",
        ] {
            let mut files = made();
            files.retain(|file| file.path != gone);
            assert_eq!(problems(&files), [format!("{gone}: missing")]);
        }
    }

    #[test]
    fn the_files_of_a_release_are_found_by_their_names() {
        assert_eq!(
            BUILDS.map(|(os, arch)| release_names(os, arch, "1.2.3").0),
            [
                "assurance-forge-1.2.3-windows-x86_64-af-mcp.exe",
                "assurance-forge-1.2.3-linux-x86_64-af-mcp",
                "assurance-forge-1.2.3-macos-aarch64-af-mcp",
            ]
        );
    }
}
