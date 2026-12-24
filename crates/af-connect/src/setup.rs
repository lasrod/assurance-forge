//! af-mcp, the Claude Desktop bundle and the Claude Code plugin as this
//! application has them, for the MCP dialog's setup of each client
//! (milestone 5, step 4, and the desktop packages of #793; DI8, DI10, DI11).
//!
//! A package puts af-mcp beside the application's executable as a Tauri
//! `externalBin`: the install folder on Windows, `Contents/MacOS` on macOS,
//! `/usr/bin` or the AppImage's `usr/bin` on Linux; Cargo builds it there
//! too. The bundle and the plugin are the package's resources, in
//! `agents/`: `assurance-forge-<version>-<system>-<processor>.mcpb`, and
//! `claude-code/`, the marketplace `cargo xtask distribution` makes.
//!
//! VS Code and Cursor each install an MCP server from a link (#1321, step 1
//! of `docs/roadmap/agent-clients.md`): the shell builds it from af-mcp's
//! path here, carrying only that path and the server's name, and opens it
//! as it opens the bundle. The page builds the same link in the browser
//! (`ui/src/agents/agentSetup.ts`, `installLink`), tested with the same cases.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// The package's folder of resources for agents.
pub const AGENTS: &str = "agents";
/// The plugin's marketplace in it.
pub const PLUGIN: &str = "claude-code";

/// af-mcp as this application has it, for the MCP dialog's setup of each
/// client; and whether it is there.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentServer {
    /// Its absolute path, as the system writes it.
    pub path: String,
    /// The system, as the setup must quote for it: `windows`, `macos` or `linux`.
    pub os: &'static str,
    /// It is there; false in a build made without it.
    pub found: bool,
    /// The Claude Desktop bundle the package carries, when it carries one.
    pub bundle: Option<String>,
    /// The Claude Code plugin's marketplace the package carries, when it carries one.
    pub plugin: Option<String>,
    /// The application runs from a place that does not last, so af-mcp's
    /// path is not one to copy into a client's setup (DI10).
    pub temporary: Option<Temporary>,
}

/// A place the application runs from that is gone once it ends (DI10).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Temporary {
    /// An AppImage, mounted under a new name each time it runs.
    AppImage,
    /// A macOS application run where it was downloaded, which the system
    /// runs from a random read-only copy (App Translocation).
    Translocated,
}

/// What the page asks the shell to open (`open_agent_file`): never a path
/// or a link, which the shell finds or builds itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum AgentFile {
    /// The bundle, opened with the program the system has for it: Claude Desktop.
    Bundle,
    /// The plugin's marketplace folder, opened in the file manager.
    Plugin,
    /// VS Code's install link for af-mcp, opened by the program the system
    /// has for `vscode:` links: VS Code, which asks first (#1321).
    #[serde(rename = "vscode")]
    VsCode,
    /// Cursor's install link for af-mcp, opened by the program the system
    /// has for `cursor:` links: Cursor, which asks first (#1321).
    Cursor,
}

/// The name af-mcp is registered under in a client: the plugin's.
pub const SERVER_NAME: &str = "assurance-forge";

/// af-mcp beside the executable `exe`, on this system; the bundle and the
/// plugin in `resources`, the package's folder of resources, when given;
/// and whether `exe` runs from a place that does not last. `appimage` is the
/// AppImage runtime's `APPIMAGE` and `APPDIR`, when both are set.
pub fn agent_server(
    exe: &Path,
    resources: Option<&Path>,
    appimage: Option<(&Path, &Path)>,
) -> Option<AgentServer> {
    let path = exe
        .parent()?
        .join(format!("af-mcp{}", std::env::consts::EXE_SUFFIX));
    let (bundle, plugin) = resources.map(agent_files).unwrap_or_default();
    let shown = |path: PathBuf| path.to_string_lossy().into_owned();
    Some(AgentServer {
        found: path.is_file(),
        path: shown(path),
        os: std::env::consts::OS,
        bundle: bundle.map(shown),
        plugin: plugin.map(shown),
        temporary: temporary(exe, appimage),
    })
}

/// The bundle and the plugin's marketplace in the package's resources,
/// each when it is there: the first `.mcpb` in `agents/` by name, and
/// `agents/claude-code` when it holds a marketplace.
pub fn agent_files(resources: &Path) -> (Option<PathBuf>, Option<PathBuf>) {
    let folder = resources.join(AGENTS);
    let bundle = std::fs::read_dir(&folder).ok().and_then(|entries| {
        entries
            .filter_map(Result::ok)
            .map(|entry| entry.path())
            .filter(|path| path.extension().is_some_and(|ext| ext == "mcpb") && path.is_file())
            .min()
    });
    let plugin = folder.join(PLUGIN);
    let plugin = plugin
        .join(".claude-plugin")
        .join("marketplace.json")
        .is_file()
        .then_some(plugin);
    (bundle, plugin)
}

/// Whether `exe` runs from a place that does not last: inside the mount
/// of the AppImage `appimage` names (its file and its mount), or under
/// macOS's `AppTranslocation` folder. An `APPIMAGE` inherited from another
/// AppImage, with the executable outside that mount, is not this one's.
pub fn temporary(exe: &Path, appimage: Option<(&Path, &Path)>) -> Option<Temporary> {
    if appimage.is_some_and(|(file, mount)| {
        !file.as_os_str().is_empty() && !mount.as_os_str().is_empty() && exe.starts_with(mount)
    }) {
        return Some(Temporary::AppImage);
    }
    exe.components()
        .any(|part| part.as_os_str() == "AppTranslocation")
        .then_some(Temporary::Translocated)
}

/// The line a smoke run writes about `server` (`--smoke` of `program`), for
/// CI's package jobs to check that the installed application finds af-mcp
/// beside it, the bundle and the plugin in its resources, and whether its
/// place lasts (#793): `found`, `bundle` and `plugin` as `true` or `false`,
/// `temporary` as `none`, `appImage` or `translocated`, and af-mcp's path
/// last, as it may hold spaces.
pub fn smoke_line(program: &str, server: Option<&AgentServer>) -> String {
    let Some(server) = server else {
        return format!("{program} smoke agents none");
    };
    let temporary = match server.temporary {
        None => "none",
        Some(Temporary::AppImage) => "appImage",
        Some(Temporary::Translocated) => "translocated",
    };
    format!(
        "{program} smoke agents found={} bundle={} plugin={} temporary={temporary} path={}",
        server.found,
        server.bundle.is_some(),
        server.plugin.is_some(),
        server.path
    )
}

/// What the page asked the shell to open, as this application has it: the
/// file's path, or the client's install link for af-mcp; or why not. No
/// link where af-mcp is not beside the application, or its place does not
/// last (DI10).
pub fn agent_file(server: &AgentServer, which: AgentFile) -> Result<String, &'static str> {
    let path = match which {
        AgentFile::Bundle => server.bundle.as_deref(),
        AgentFile::Plugin => server.plugin.as_deref(),
        AgentFile::VsCode | AgentFile::Cursor => {
            if !server.found || server.temporary.is_some() {
                return Err("agent-file-missing");
            }
            return Ok(install_link(which, &server.path));
        }
    };
    path.map(str::to_owned).ok_or("agent-file-missing")
}

/// The link that installs af-mcp at `path` in VS Code or Cursor, as each
/// documents it (read 16 December 2026), carrying only the server's name and
/// that path; `which` names the client.
///
/// - VS Code: `vscode:mcp/install?` and the server's JSON, `name` and
///   `command`, URI-encoded:
///   <https://code.visualstudio.com/api/extension-guides/ai/mcp>.
/// - Cursor: `cursor://anysphere.cursor-deeplink/mcp/install?name=<name>&config=<base64 of the JSON>`,
///   `command` alone in the JSON, the base64 URI-encoded:
///   <https://docs.grok.com/build/agents-window/mcp/install-links>.
pub fn install_link(which: AgentFile, path: &str) -> String {
    let text = |value: &str| serde_json::to_string(value).unwrap_or_default();
    match which {
        AgentFile::Cursor => format!(
            "cursor://anysphere.cursor-deeplink/mcp/install?name={}&config={}",
            uri_component(SERVER_NAME),
            uri_component(&base64(
                format!("{{\"command\":{}}}", text(path)).as_bytes()
            ))
        ),
        _ => format!(
            "vscode:mcp/install?{}",
            uri_component(&format!(
                "{{\"name\":{},\"command\":{}}}",
                text(SERVER_NAME),
                text(path)
            ))
        ),
    }
}

/// `text` as JavaScript's `encodeURIComponent` writes it: each UTF-8 byte
/// but a letter, a digit and `-_.!~*'()` as `%XX`, as the page writes it.
fn uri_component(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || b"-_.!~*'()".contains(&byte) {
            out.push(char::from(byte));
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

/// `bytes` in base64 (RFC 4648, the standard alphabet, padded), as the
/// browser's `btoa` writes it.
fn base64(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b = [
            chunk[0],
            chunk.get(1).copied().unwrap_or(0),
            chunk.get(2).copied().unwrap_or(0),
        ];
        let n = (u32::from(b[0]) << 16) | (u32::from(b[1]) << 8) | u32::from(b[2]);
        for (index, shift) in [18, 12, 6, 0].into_iter().enumerate() {
            if index <= chunk.len() {
                out.push(char::from(ALPHABET[((n >> shift) & 63) as usize]));
            } else {
                out.push('=');
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(test: &str) -> PathBuf {
        let folder =
            std::env::temp_dir().join(format!("af-desktop-setup-{test}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).unwrap_or_else(|e| panic!("{e}"));
        folder
    }

    fn write(path: &Path) {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).unwrap_or_else(|e| panic!("{e}"));
        }
        std::fs::write(path, b"x").unwrap_or_else(|e| panic!("{e}"));
    }

    const EXE: &str = std::env::consts::EXE_SUFFIX;

    /// A package laid out as the Tauri bundler lays it out on `os`: the
    /// executable, af-mcp beside it, and the resources folder.
    fn package(root: &Path, os: &str) -> (PathBuf, PathBuf) {
        match os {
            // The install folder holds all three (NSIS).
            "windows" => (root.join(format!("af-desktop{EXE}")), root.to_owned()),
            "macos" => {
                let contents = root.join("Assurance Forge.app").join("Contents");
                (
                    contents.join("MacOS").join(format!("af-desktop{EXE}")),
                    contents.join("Resources"),
                )
            }
            // A .deb, and an AppImage's mount: `usr/bin` and `usr/lib/<product>`.
            _ => (
                root.join("usr/bin").join(format!("af-desktop{EXE}")),
                root.join("usr/lib/Assurance Forge"),
            ),
        }
    }

    #[test]
    fn af_mcp_the_bundle_and_the_plugin_are_found_in_each_package() {
        for os in ["windows", "macos", "linux"] {
            let root = scratch(os);
            let (exe, resources) = package(&root, os);
            let beside = exe.with_file_name(format!("af-mcp{EXE}"));
            // Nothing there yet: a build made without them.
            let server =
                agent_server(&exe, Some(&resources), None).unwrap_or_else(|| panic!("{os}"));
            assert_eq!(server.path, beside.to_string_lossy(), "{os}");
            assert_eq!(server.os, std::env::consts::OS);
            assert_eq!(
                (
                    server.found,
                    &server.bundle,
                    &server.plugin,
                    server.temporary
                ),
                (false, &None, &None, None),
                "{os}"
            );

            write(&beside);
            let bundle = resources
                .join(AGENTS)
                .join("assurance-forge-0.4.0-windows-x86_64.mcpb");
            write(&bundle);
            // A folder named as a bundle is not one.
            std::fs::create_dir_all(resources.join(AGENTS).join("a-folder.mcpb"))
                .unwrap_or_else(|e| panic!("{e}"));
            let plugin = resources.join(AGENTS).join(PLUGIN);
            // The plugin is a marketplace: a folder without one is not offered.
            std::fs::create_dir_all(&plugin).unwrap_or_else(|e| panic!("{e}"));
            assert_eq!(
                agent_files(&resources),
                (Some(bundle.clone()), None),
                "{os}"
            );
            write(&plugin.join(".claude-plugin/marketplace.json"));

            let server =
                agent_server(&exe, Some(&resources), None).unwrap_or_else(|| panic!("{os}"));
            assert!(server.found, "{os}");
            assert_eq!(
                server.bundle.as_deref(),
                Some(&*bundle.to_string_lossy()),
                "{os}"
            );
            assert_eq!(
                server.plugin.as_deref(),
                Some(&*plugin.to_string_lossy()),
                "{os}"
            );
            assert_eq!(
                agent_file(&server, AgentFile::Bundle),
                Ok(bundle.to_string_lossy().into_owned())
            );
            assert_eq!(
                agent_file(&server, AgentFile::Plugin),
                Ok(plugin.to_string_lossy().into_owned())
            );
            let _ = std::fs::remove_dir_all(&root);
        }
    }

    #[test]
    fn a_smoke_run_says_what_the_setup_would_offer() {
        let server = AgentServer {
            path: "/tmp/.mount_Assura1/usr/bin/af-mcp".to_owned(),
            os: "linux",
            found: true,
            bundle: None,
            plugin: Some(
                "/tmp/.mount_Assura1/usr/lib/Assurance Forge/agents/claude-code".to_owned(),
            ),
            temporary: Some(Temporary::AppImage),
        };
        assert_eq!(
            smoke_line("af-desktop", Some(&server)),
            "af-desktop smoke agents found=true bundle=false plugin=true temporary=appImage path=/tmp/.mount_Assura1/usr/bin/af-mcp"
        );
        let installed = AgentServer {
            path: "/usr/bin/af-mcp".to_owned(),
            bundle: Some("/usr/lib/Assurance Forge/agents/a.mcpb".to_owned()),
            temporary: None,
            ..server
        };
        assert_eq!(
            smoke_line("af-desktop", Some(&installed)),
            "af-desktop smoke agents found=true bundle=true plugin=true temporary=none path=/usr/bin/af-mcp"
        );
        assert_eq!(
            smoke_line("af-desktop", None),
            "af-desktop smoke agents none"
        );
    }

    #[test]
    fn a_development_build_has_af_mcp_beside_it_and_neither_file() {
        let root = scratch("cargo");
        let exe = root.join("debug").join(format!("af-desktop{EXE}"));
        write(&exe.with_file_name(format!("af-mcp{EXE}")));
        // Tauri's resource folder of a build that is not a package is its own.
        let server = agent_server(&exe, exe.parent(), None).unwrap_or_else(|| panic!("a folder"));
        assert!(server.found);
        assert_eq!(
            (server.bundle, server.plugin, server.temporary),
            (None, None, None)
        );
        assert_eq!(
            agent_file(
                &agent_server(&exe, None, None).unwrap_or_else(|| panic!("a folder")),
                AgentFile::Bundle
            ),
            Err("agent-file-missing")
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    // The same cases as ui/src/agents/agentSetup.test.ts: the shell and the page
    // build one link.
    #[test]
    fn the_install_links_carry_af_mcps_path_and_name_as_the_page_writes_them() {
        let windows = r"C:\Program Files\Assurance Forge\af-mcp.exe";
        assert_eq!(
            install_link(AgentFile::VsCode, windows),
            "vscode:mcp/install?%7B%22name%22%3A%22assurance-forge%22%2C%22command%22%3A%22C%3A%5C%5CProgram%20Files%5C%5CAssurance%20Forge%5C%5Caf-mcp.exe%22%7D"
        );
        assert_eq!(
            install_link(AgentFile::Cursor, windows),
            "cursor://anysphere.cursor-deeplink/mcp/install?name=assurance-forge&config=eyJjb21tYW5kIjoiQzpcXFByb2dyYW0gRmlsZXNcXEFzc3VyYW5jZSBGb3JnZVxcYWYtbWNwLmV4ZSJ9"
        );
        // Not ASCII: its UTF-8, in the URI and in the base64.
        let macos = "/Users/山田/Applications/Assurance Forge.app/Contents/MacOS/af-mcp";
        assert_eq!(
            install_link(AgentFile::VsCode, macos),
            "vscode:mcp/install?%7B%22name%22%3A%22assurance-forge%22%2C%22command%22%3A%22%2FUsers%2F%E5%B1%B1%E7%94%B0%2FApplications%2FAssurance%20Forge.app%2FContents%2FMacOS%2Faf-mcp%22%7D"
        );
        assert_eq!(
            install_link(AgentFile::Cursor, macos),
            "cursor://anysphere.cursor-deeplink/mcp/install?name=assurance-forge&config=eyJjb21tYW5kIjoiL1VzZXJzL%2BWxseeUsC9BcHBsaWNhdGlvbnMvQXNzdXJhbmNlIEZvcmdlLmFwcC9Db250ZW50cy9NYWNPUy9hZi1tY3AifQ%3D%3D"
        );
        assert_eq!(base64(b""), "");
        assert_eq!(base64(b"f"), "Zg==");
        assert_eq!(base64(b"fo"), "Zm8=");
        assert_eq!(base64(b"foo"), "Zm9v");
        assert_eq!(
            uri_component("a b&c=d/é'()*!~"),
            "a%20b%26c%3Dd%2F%C3%A9'()*!~"
        );
    }

    #[test]
    fn no_install_link_where_af_mcp_is_missing_or_its_place_does_not_last() {
        let server = AgentServer {
            path: "/usr/bin/af-mcp".to_owned(),
            os: "linux",
            found: true,
            bundle: None,
            plugin: None,
            temporary: None,
        };
        assert_eq!(
            agent_file(&server, AgentFile::Cursor),
            Ok(install_link(AgentFile::Cursor, "/usr/bin/af-mcp"))
        );
        let missing = AgentServer {
            found: false,
            ..server.clone()
        };
        let appimage = AgentServer {
            temporary: Some(Temporary::AppImage),
            ..server
        };
        for which in [AgentFile::VsCode, AgentFile::Cursor] {
            assert_eq!(agent_file(&missing, which), Err("agent-file-missing"));
            assert_eq!(agent_file(&appimage, which), Err("agent-file-missing"));
        }
    }

    #[test]
    fn an_appimage_mount_and_a_translocated_application_do_not_last() {
        let mount = Path::new("/tmp/.mount_AssuraXyZ123");
        let file = Path::new("/home/someone/Apps/Assurance_Forge_0.4.0_amd64.AppImage");
        let inside = mount.join("usr/bin/af-desktop");
        assert_eq!(
            temporary(&inside, Some((file, mount))),
            Some(Temporary::AppImage)
        );
        // APPIMAGE inherited from another AppImage: this application is installed.
        assert_eq!(
            temporary(Path::new("/usr/bin/af-desktop"), Some((file, mount))),
            None
        );
        assert_eq!(temporary(&inside, Some((Path::new(""), mount))), None);
        assert_eq!(temporary(&inside, None), None);

        let translocated = Path::new(
            "/private/var/folders/xy/abc123/T/AppTranslocation/6F2C1E0A-1B2C-4D3E-8F90-123456789ABC/d/Assurance Forge.app/Contents/MacOS/af-desktop",
        );
        assert_eq!(temporary(translocated, None), Some(Temporary::Translocated));
        assert_eq!(
            temporary(
                Path::new("/Applications/Assurance Forge.app/Contents/MacOS/af-desktop"),
                None
            ),
            None
        );
        // A folder that only has the name in it is not the system's.
        assert_eq!(
            temporary(
                Path::new("/Users/someone/MyAppTranslocationNotes/af-desktop"),
                None
            ),
            None
        );
    }
}
