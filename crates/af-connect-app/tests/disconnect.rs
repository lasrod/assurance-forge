//! `--disconnect`, as the uninstaller runs it (#1621): the program's af-mcp
//! goes out of the tools that start it, and a tool that starts another is
//! left as it is. In folders of its own: never the user's settings.

use std::path::{Path, PathBuf};
use std::process::Command;

struct Installed(PathBuf);

impl Installed {
    /// The program and an af-mcp beside it, as a package has them.
    fn new(test: &str) -> Self {
        let root =
            std::env::temp_dir().join(format!("af-disconnect-{test}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        for folder in ["program", "codex", "claude", "home"] {
            std::fs::create_dir_all(root.join(folder)).unwrap_or_else(|e| panic!("{e}"));
        }
        let made = Self(root);
        std::fs::copy(env!("CARGO_BIN_EXE_af-connect-app"), made.program())
            .unwrap_or_else(|e| panic!("{e}"));
        std::fs::write(made.af_mcp(), "not run").unwrap_or_else(|e| panic!("{e}"));
        made
    }

    fn program(&self) -> PathBuf {
        let name = format!("af-connect-app{}", std::env::consts::EXE_SUFFIX);
        self.0.join("program").join(name)
    }

    fn af_mcp(&self) -> PathBuf {
        let name = format!("af-mcp{}", std::env::consts::EXE_SUFFIX);
        self.0.join("program").join(name)
    }

    /// Codex's settings once `--disconnect` has run over `before`.
    fn disconnected(&self, before: &str) -> String {
        let settings = self.0.join("codex").join("config.toml");
        std::fs::write(&settings, before).unwrap_or_else(|e| panic!("{e}"));
        let status = Command::new(self.program())
            .arg("--disconnect")
            .env("CODEX_HOME", self.0.join("codex"))
            .env("CLAUDE_CONFIG_DIR", self.0.join("claude"))
            .env("HOME", self.0.join("home"))
            .env("USERPROFILE", self.0.join("home"))
            .env("APPDATA", self.0.join("home"))
            .env("LOCALAPPDATA", self.0.join("home"))
            .status()
            .unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(status.code(), Some(0));
        std::fs::read_to_string(&settings).unwrap_or_else(|e| panic!("{e}"))
    }
}

impl Drop for Installed {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn codex(af_mcp: &Path) -> String {
    format!(
        "# mine\nmodel = \"x\"\n\n[mcp_servers.assurance-forge]\ncommand = '{}'\n",
        af_mcp.display()
    )
}

#[test]
fn its_own_af_mcp_goes_and_the_rest_stays() {
    let installed = Installed::new("own");
    let after = installed.disconnected(&codex(&installed.af_mcp()));
    assert!(!after.contains("assurance-forge"), "{after}");
    assert!(after.starts_with("# mine\nmodel = \"x\"\n"), "{after}");
}

#[test]
fn a_tool_that_starts_another_is_left() {
    let installed = Installed::new("other");
    let other = codex(&installed.0.join("elsewhere").join("af-mcp"));
    assert_eq!(installed.disconnected(&other), other);
}
