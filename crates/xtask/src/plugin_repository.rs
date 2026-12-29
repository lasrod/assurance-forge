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
/// The script as this crate was built with, which the plugin's is compared
/// with whole: the test beside it runs each of its branches.
const SCRIPT_TEXT: &str = include_str!("../../../distribution/plugin-repository/af-mcp.sh");
/// The keys the Agent Plugins manifest copies from Claude Code's.
const COPIED: [&str; 8] = [
    "name",
    "version",
    "description",
    "author",
    "homepage",
    "repository",
    "license",
    "keywords",
];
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
    for key in COPIED {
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

/// The number in the bytes from `at`, the lowest first, as each of the
/// three formats has it for the processors here.
fn number<const N: usize>(bytes: &[u8], at: usize) -> Option<u64> {
    let read = bytes.get(at..at.checked_add(N)?)?;
    Some(read.iter().rev().fold(0, |all, b| all << 8 | u64::from(*b)))
}

/// Whether `bytes` begin as a program of `os` for `arch` does: its format,
/// its processor, and that it is a program and not a library.
fn is_program(bytes: &[u8], os: Os, arch: &str) -> bool {
    match (os, arch) {
        // PE: https://learn.microsoft.com/windows/win32/debug/pe-format
        (Os::Windows, "x86_64") => {
            let Some(at) = number::<4>(bytes, 0x3c).and_then(|at| usize::try_from(at).ok()) else {
                return false;
            };
            bytes.starts_with(b"MZ")
                && bytes.get(at..).is_some_and(|pe| {
                    pe.starts_with(b"PE\0\0")
                        && number::<2>(pe, 4) == Some(0x8664)
                        // An image that can run (0x2), not a library (0x2000).
                        && number::<2>(pe, 22).is_some_and(|flags| flags & 0x2002 == 0x2)
                        && number::<2>(pe, 24) == Some(0x20b)
                })
        }
        // ELF, 64 bits, lowest byte first: ET_EXEC or ET_DYN, EM_X86_64.
        (Os::Linux, "x86_64") => {
            bytes.starts_with(b"\x7fELF\x02\x01")
                && matches!(number::<2>(bytes, 16), Some(2 | 3))
                && number::<2>(bytes, 18) == Some(62)
        }
        // Mach-O, 64 bits, for one processor: CPU_TYPE_ARM64, MH_EXECUTE.
        (Os::Macos, "aarch64") => {
            bytes.starts_with(b"\xcf\xfa\xed\xfe")
                && number::<4>(bytes, 4) == Some(0x0100_000c)
                && number::<4>(bytes, 12) == Some(2)
        }
        _ => false,
    }
}

/// What is wrong with the plugin's `files`: what breaks Claude Code's
/// reference ([`distribution::plugin_problems`]), a start script that is not
/// ours, a build it does not start or that is not a program of its system
/// and processor, and a manifest of Codex's or Gemini's that says another
/// thing than Claude's or anything more.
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

    // Each manifest as `pretty` writes it: JSON, and no key twice, of which
    // a client could take the other one.
    for path in [
        ".claude-plugin/plugin.json",
        ".mcp.json",
        "plugin.json",
        "mcp.json",
        "server/gemini-extension.json",
    ] {
        match file(path).map(|file| (file, serde_json::from_slice::<Value>(&file.bytes))) {
            None => problems.push(format!("{path}: missing")),
            Some((_, Err(error))) => problems.push(format!("{path}: not JSON: {error}")),
            Some((file, Ok(read))) if pretty(&read) != file.bytes => {
                problems.push(format!("{path}: not as it is written, or a key is twice"));
            }
            Some(_) => {}
        }
    }

    let script = file("server/af-mcp").map_or_else(String::new, |file| {
        String::from_utf8_lossy(&file.bytes).into_owned()
    });
    if !script.starts_with("#!/bin/sh\n") || script.contains('\r') {
        problems.push("server/af-mcp: not a script of sh, its lines ended by LF".to_owned());
    }
    if script != SCRIPT_TEXT.replace("\r\n", "\n") {
        problems.push(format!("server/af-mcp: not {SCRIPT}"));
    }
    for (os, arch) in BUILDS {
        let folder = folder(os, arch);
        let path = match os {
            Os::Windows => format!("server/{}", os.exe()),
            Os::Linux | Os::Macos => format!("{folder}/{}", os.exe()),
        };
        match file(&path) {
            Some(file) if file.executable && is_program(&file.bytes, os, arch) => {}
            Some(_) => problems.push(format!("{path}: not a program of {} for {arch}", os.name())),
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
    // Another key can have a client load a file, or leave out a tool.
    for (path, copied, own) in [
        ("plugin.json", &COPIED[..], "$schema"),
        ("server/gemini-extension.json", &COPIED[..3], "mcpServers"),
    ] {
        let manifest = value(path);
        for key in copied {
            if manifest[key].is_null() || manifest[key] != claude[key] {
                problems.push(format!("{path}: its {key} is not Claude Code's"));
            }
        }
        for key in manifest.as_object().into_iter().flat_map(|all| all.keys()) {
            if key != own && !copied.contains(&key.as_str()) {
                problems.push(format!("{path}: {key} is not a key here"));
            }
        }
    }
    let codex = value("mcp.json");
    for key in codex.as_object().into_iter().flat_map(|all| all.keys()) {
        if !["$schema", "mcpServers"].contains(&key.as_str()) {
            problems.push(format!("mcp.json: {key} is not a key here"));
        }
    }
    let gemini = value("server/gemini-extension.json");
    if gemini["mcpServers"] != json!({ NAME: { "command": "${extensionPath}/af-mcp" } }) {
        problems.push(
            "server/gemini-extension.json: its server must only start the bundled af-mcp"
                .to_owned(),
        );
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

    /// The first bytes of a program of each of [`BUILDS`], as the 0.9.0
    /// release's have them.
    fn programs() -> [Vec<u8>; 3] {
        let mut windows = vec![0; 0x78 + 26];
        windows[..2].copy_from_slice(b"MZ");
        windows[0x3c] = 0x78;
        windows[0x78..0x7c].copy_from_slice(b"PE\0\0");
        windows[0x7c..0x7e].copy_from_slice(&0x8664_u16.to_le_bytes());
        windows[0x78 + 22..0x78 + 24].copy_from_slice(&0x22_u16.to_le_bytes());
        windows[0x78 + 24..].copy_from_slice(&0x20b_u16.to_le_bytes());
        let mut linux = b"\x7fELF\x02\x01\x01".to_vec();
        linux.resize(16, 0);
        linux.extend([3, 0, 62, 0]);
        let mut macos = b"\xcf\xfa\xed\xfe\x0c\0\0\x01".to_vec();
        macos.extend([0, 0, 0, 0, 2, 0, 0, 0]);
        [windows, linux, macos]
    }

    fn servers(programs: &[Vec<u8>; 3]) -> [Server<'_>; 3] {
        [0, 1, 2].map(|at: usize| Server {
            binary: &programs[at],
            licences: "the licences",
        })
    }

    fn made() -> Vec<File> {
        plugin(&root(), "9.8.7", &servers(&programs())).unwrap_or_else(|e| panic!("{e}"))
    }

    #[test]
    fn the_repository_is_a_marketplace_of_one_plugin_with_each_systems_af_mcp() {
        let files =
            files(&root(), "9.8.7", &servers(&programs())).unwrap_or_else(|e| panic!("{e:?}"));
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
            (
                "server/af-mcp",
                "\nexec ",
                "\nexport AF=1\nexec ",
                "not distribution/plugin-repository/af-mcp.sh",
            ),
            ("plugin.json", "\"GSN\"", "\"GSM\"", "its keywords"),
            ("plugin.json", "\"MIT\"", "\"none\"", "its license"),
            (
                "plugin.json",
                "\"license\"",
                "\"hooks\": \"./hooks.json\", \"license\"",
                "hooks is not a key",
            ),
            (
                "mcp.json",
                "\"mcpServers\"",
                "\"inputs\": [], \"mcpServers\"",
                "inputs is not a key",
            ),
            (
                "mcp.json",
                "\"mcpServers\"",
                "\"mcpServers\": {}, \"mcpServers\"",
                "a key is twice",
            ),
            ("plugin.json", "{", "", "not JSON"),
            ("mcp.json", "{", "", "mcp.json: not JSON: "),
            ("server/gemini-extension.json", "{", "", "not JSON"),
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
        for path in [
            ".mcp.json",
            "plugin.json",
            "mcp.json",
            "server/gemini-extension.json",
        ] {
            let mut files = made();
            files.retain(|file| file.path != path);
            assert!(problems(&files).contains(&format!("{path}: missing")));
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
    fn a_program_of_another_kind_or_processor_is_refused() {
        // Of each build: what it is with one number changed.
        let changes: [&[(usize, u8, &str)]; 3] = [
            &[
                (0, b'N', "no MZ"),
                (0x3c, 0x77, "no PE where it says"),
                (0x3f, 0xff, "PE far beyond the file"),
                (0x7d, 0xaa, "arm64"),
                (0x78 + 22, 0x20, "not runnable"),
                (0x78 + 23, 0x20, "a library"),
                (0x78 + 25, 0x01, "32 bits"),
            ],
            &[
                (0, 0, "no ELF"),
                (4, 1, "32 bits"),
                (5, 2, "highest byte first"),
                (16, 1, "an object file"),
                (18, 183, "arm64"),
            ],
            &[
                (3, 0xca, "no Mach-O"),
                (4, 7, "x86_64"),
                (7, 0, "32 bits"),
                (12, 6, "a library"),
            ],
        ];
        for (at, (os, arch)) in BUILDS.into_iter().enumerate() {
            let program = &programs()[at];
            assert!(is_program(program, os, arch), "{os:?}");
            for (byte, to, what) in changes[at] {
                let mut other = program.clone();
                other[*byte] = *to;
                assert!(!is_program(&other, os, arch), "{os:?}: {what}");
            }
            // Cut short anywhere, and each other build's.
            for end in 0..program.len() {
                assert!(!is_program(&program[..end], os, arch), "{os:?}: {end}");
            }
            for (other, bytes) in programs().iter().enumerate() {
                assert_eq!(is_program(bytes, os, arch), other == at, "{os:?}");
            }
        }
    }

    /// Runs the script itself, with a `uname` and a `sysctl` of the test's
    /// and, for each build, a program that says its name and arguments.
    #[cfg(unix)]
    #[test]
    fn the_script_starts_the_program_of_its_system_with_the_arguments_it_was_given() {
        let folder = std::env::temp_dir().join(format!("af plugin script {}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        let sh = |script: &str, args: &[&std::ffi::OsStr]| {
            std::process::Command::new("sh")
                .arg("-c")
                .arg(script)
                .arg("sh")
                .args(args)
                .output()
                .unwrap_or_else(|e| panic!("sh: {e}"))
        };
        // Written by sh, not here: a file this process still had open for
        // writing as another test starts a program could not be run.
        let out = sh(
            r#"set -e
mkdir -p "$1/tools" "$1/a plugin/server/linux-x86_64" "$1/a plugin/server/macos-aarch64"
cp "$2" "$1/a plugin/server/af-mcp"
printf '%s\n' '#!/bin/sh' 'if [ "$1" = -s ]; then echo "$SYSTEM"; else echo "$PROCESSOR"; fi' > "$1/tools/uname"
printf '%s\n' '#!/bin/sh' '[ "$*" = "-n hw.optional.arm64" ] && [ -n "$ARM" ] || exit 1' 'echo "$ARM"' > "$1/tools/sysctl"
for build in linux-x86_64 macos-aarch64; do
  printf '%s\n' '#!/bin/sh' "echo $build" 'for each in "$@"; do echo "[$each]"; done' 'exit 7' > "$1/a plugin/server/$build/af-mcp"
done
chmod 755 "$1/tools/uname" "$1/tools/sysctl" "$1/a plugin/server/af-mcp" "$1/a plugin/server/"*/af-mcp"#,
            &[folder.as_os_str(), root().join(SCRIPT).as_os_str()],
        );
        assert!(out.status.success(), "{out:?}");

        let path = std::env::var("PATH").unwrap_or_default();
        let run = |system: &str, processor: &str, arm: &str| {
            let out = std::process::Command::new("a plugin/server/af-mcp")
                .args(["--allow", "/a folder", "", "$HOME *"])
                .current_dir(&folder)
                .env("PATH", format!("{}:{path}", folder.join("tools").display()))
                // One that would send `cd` elsewhere, and have it say where.
                .env("CDPATH", &folder)
                .env("SYSTEM", system)
                .env("PROCESSOR", processor)
                .env("ARM", arm)
                .output()
                .unwrap_or_else(|e| panic!("{e}"));
            (
                out.status.code(),
                String::from_utf8_lossy(&out.stdout).into_owned(),
                String::from_utf8_lossy(&out.stderr).into_owned(),
            )
        };
        let started = |build: &str| {
            let said = format!("{build}\n[--allow]\n[/a folder]\n[]\n[$HOME *]\n");
            (Some(7), said, String::new())
        };
        let refused = |system: &str| {
            let said = format!("Assurance Forge has no af-mcp for {system}.\n");
            (Some(1), String::new(), said)
        };
        assert_eq!(run("Linux", "x86_64", ""), started("linux-x86_64"));
        assert_eq!(run("Darwin", "arm64", "1"), started("macos-aarch64"));
        // By Rosetta on Apple silicon, then a Mac with an Intel processor,
        // whose sysctl does not know the name or says 0.
        assert_eq!(run("Darwin", "x86_64", "1"), started("macos-aarch64"));
        assert_eq!(run("Darwin", "x86_64", ""), refused("Darwin-x86_64"));
        assert_eq!(run("Darwin", "x86_64", "0"), refused("Darwin-x86_64"));
        assert_eq!(run("Linux", "aarch64", "1"), refused("Linux-aarch64"));
        assert_eq!(run("Linux", "x86_64 ", ""), refused("Linux-x86_64 "));
        assert_eq!(run("FreeBSD", "amd64", ""), refused("FreeBSD-amd64"));
        let _ = std::fs::remove_dir_all(&folder);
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
