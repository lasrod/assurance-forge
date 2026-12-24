//! Where each tool keeps its settings and its program, on this computer.

use crate::{NAME, Tool};
use std::ffi::OsString;
use std::path::{Path, PathBuf};

/// The folders of the user this looks in; made up in the tests.
#[derive(Clone, Debug, Default)]
pub struct Places {
    /// The user's own folder.
    pub home: PathBuf,
    /// `%APPDATA%` on Windows, `~/Library/Application Support` on macOS.
    pub roaming: Option<PathBuf>,
    /// `%LOCALAPPDATA%` on Windows.
    pub local: Option<PathBuf>,
    /// `CODEX_HOME`, where the user moved Codex's folder.
    pub codex: Option<PathBuf>,
    /// `CLAUDE_CONFIG_DIR`, where the user moved Claude Code's settings.
    pub claude: Option<PathBuf>,
    /// `PATH`.
    pub path: Option<OsString>,
}

impl Places {
    /// This user's; none where the system names no folder of theirs.
    pub fn of_this_user() -> Option<Self> {
        let folder = |name| {
            std::env::var_os(name)
                .map(PathBuf::from)
                .filter(|path| path.is_absolute())
        };
        let home = folder(if cfg!(windows) { "USERPROFILE" } else { "HOME" })?;
        Some(Self {
            roaming: if cfg!(windows) {
                folder("APPDATA")
            } else if cfg!(target_os = "macos") {
                Some(home.join("Library/Application Support"))
            } else {
                None
            },
            local: if cfg!(windows) {
                folder("LOCALAPPDATA")
            } else {
                None
            },
            codex: folder("CODEX_HOME"),
            claude: folder("CLAUDE_CONFIG_DIR"),
            path: std::env::var_os("PATH"),
            home,
        })
    }

    /// The settings file of `tool`, there or yet to be made; none where the
    /// tool is not on this computer.
    pub(crate) fn settings(&self, tool: Tool) -> Option<PathBuf> {
        match tool {
            Tool::ClaudeDesktop => self.claude_desktop(),
            Tool::ClaudeCode => {
                let file = self
                    .claude
                    .as_ref()
                    .unwrap_or(&self.home)
                    .join(".claude.json");
                (file.is_file() || self.claude_code().is_some()).then_some(file)
            }
            Tool::Codex => {
                let folder = self
                    .codex
                    .clone()
                    .unwrap_or_else(|| self.home.join(".codex"));
                folder.is_dir().then(|| folder.join("config.toml"))
            }
        }
    }

    /// Claude Desktop's settings. The documented folder is `Claude` in the
    /// user's application data. The Microsoft Store's Claude keeps its own
    /// in its package's folder, and since autumn 2026 in `Claude-Data`
    /// (seen on Windows 11, not documented). A folder left behind by a move
    /// can stay, so of several the one written last is the one in use.
    fn claude_desktop(&self) -> Option<PathBuf> {
        let mut folders = Vec::new();
        if let Some(roaming) = &self.roaming {
            folders.push(roaming.join("Claude"));
        }
        if let Some(local) = &self.local {
            folders.extend(
                named(&local.join("Packages"), "claude_")
                    .into_iter()
                    .map(|package| package.join("LocalCache").join("Roaming").join("Claude")),
            );
            folders.extend(named(&local.join("Claude-Data"), "claude_"));
        }
        let written = |file: &Path| std::fs::metadata(file).and_then(|m| m.modified()).ok();
        folders
            .into_iter()
            .filter(|folder| folder.is_dir())
            .map(|folder| folder.join("claude_desktop_config.json"))
            // A file before none, then the latest; without files, the
            // folder used last.
            .max_by_key(|file| (written(file), file.parent().and_then(written)))
    }

    /// Whether Claude Code has our plugin on, which starts an af-mcp too.
    pub(crate) fn plugin(&self) -> bool {
        let folder = self
            .claude
            .clone()
            .unwrap_or_else(|| self.home.join(".claude"));
        manifest(&folder.join("settings.json"))
            .and_then(|settings| settings.get("enabledPlugins")?.as_object().cloned())
            .is_some_and(|plugins| {
                plugins
                    .iter()
                    .any(|(name, on)| name.split('@').next() == Some(NAME) && on == true)
            })
    }

    /// Claude Code's program: where its installer puts it, then the
    /// folders of `PATH`, never a relative one. On Windows only an `.exe`:
    /// npm's `claude.cmd` would go through the command shell.
    pub(crate) fn claude_code(&self) -> Option<PathBuf> {
        let name = format!("claude{}", std::env::consts::EXE_SUFFIX);
        let mut folders = vec![self.home.join(".local").join("bin")];
        if let Some(path) = &self.path {
            folders.extend(std::env::split_paths(path).filter(|folder| folder.is_absolute()));
        }
        // An application started from the Dock has a short PATH.
        if cfg!(target_os = "macos") && self.path.is_some() {
            folders.extend(["/opt/homebrew/bin", "/usr/local/bin"].map(PathBuf::from));
        }
        folders
            .into_iter()
            .map(|folder| folder.join(&name))
            .find(|program| program.is_file())
    }
}

/// The folders in `folder` whose name starts with `start`, in any case.
fn named(folder: &Path, start: &str) -> Vec<PathBuf> {
    std::fs::read_dir(folder)
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .filter(|entry| {
            entry
                .file_name()
                .to_string_lossy()
                .to_ascii_lowercase()
                .starts_with(start)
        })
        .map(|entry| entry.path())
        .collect()
}

/// A small JSON file, where it reads as one.
fn manifest(file: &Path) -> Option<serde_json::Value> {
    if std::fs::metadata(file).ok()?.len() > 1024 * 1024 {
        return None;
    }
    serde_json::from_str(&std::fs::read_to_string(file).ok()?).ok()
}

/// The version of our bundle installed in Claude Desktop's `folder`, by the
/// manifests of its extensions.
pub(crate) fn bundle(folder: &Path) -> Option<String> {
    named(&folder.join("Claude Extensions"), "")
        .into_iter()
        .filter_map(|extension| {
            // Switched off in Claude Desktop, it starts nothing. Seen in its
            // folder on Windows, not documented.
            let settings = folder
                .join("Claude Extensions Settings")
                .join(format!("{}.json", extension.file_name()?.to_string_lossy()));
            if manifest(&settings).is_some_and(|settings| settings["isEnabled"] == false) {
                return None;
            }
            let manifest = manifest(&extension.join("manifest.json"))?;
            (manifest.get("name")?.as_str()? == NAME)
                .then(|| manifest.get("version")?.as_str().map(str::to_owned))?
        })
        .next()
}
