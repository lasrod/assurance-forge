use super::*;

const EXE: &str = std::env::consts::EXE_SUFFIX;

/// A user's folders, made up and empty, gone when dropped.
struct User {
    root: PathBuf,
    places: Places,
    af_mcp: PathBuf,
}

impl User {
    fn new(test: &str) -> Self {
        let root = std::env::temp_dir().join(format!("af-connect-{test}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let home = root.join("home");
        std::fs::create_dir_all(&home).unwrap_or_else(|e| panic!("{e}"));
        Self {
            places: Places {
                roaming: Some(root.join("roaming")),
                local: Some(root.join("local")),
                home,
                ..Places::default()
            },
            af_mcp: root.join("Assurance Forge").join(format!("af-mcp{EXE}")),
            root,
        }
    }

    fn write(&self, at: &str, text: &str) -> PathBuf {
        let file = self.root.join(at);
        std::fs::create_dir_all(file.parent().unwrap_or_else(|| panic!("{at}")))
            .unwrap_or_else(|e| panic!("{e}"));
        std::fs::write(&file, text).unwrap_or_else(|e| panic!("{e}"));
        file
    }

    fn state(&self, tool: Tool) -> State {
        look(tool, &self.places, &self.af_mcp).state
    }

    fn connect(&self, tool: Tool, seen: Option<&str>) -> Result<Done, Refused> {
        connect(tool, &self.places, &self.af_mcp, seen)
    }

    fn word(&self, tool: Tool) -> Option<String> {
        look(tool, &self.places, &self.af_mcp).entry
    }

    /// Connected in place of what is there now.
    fn connect_seen(&self, tool: Tool) -> Result<Done, Refused> {
        self.connect(tool, self.word(tool).as_deref())
    }

    fn disconnect_seen(&self, tool: Tool) -> Result<Done, Refused> {
        disconnect(tool, &self.places, &self.af_mcp, self.word(tool).as_deref())
    }
}

impl Drop for User {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

fn text(file: &Path) -> String {
    std::fs::read_to_string(file).unwrap_or_else(|e| panic!("{}: {e}", file.display()))
}

const CONNECTED: State = State::Connected { args: Vec::new() };
const DESKTOP: &str = "roaming/Claude/claude_desktop_config.json";
const OLD: &str = "C:/old/assurance-forge-mcp.exe";

#[test]
fn a_computer_without_the_tools_has_none() {
    let user = User::new("none");
    for tool in TOOLS {
        assert_eq!(user.state(tool), State::Absent);
        assert_eq!(user.connect(tool, None), Err(Refused::Nothing));
    }
}

#[test]
fn claude_desktop_is_connected_its_settings_copied_and_disconnected() {
    let user = User::new("desktop");
    let before =
        "{\n  \"mcpServers\": {\n    \"other\": {\n      \"command\": \"node\"\n    }\n  }\n}\n";
    let file = user.write(DESKTOP, before);
    assert_eq!(user.state(Tool::ClaudeDesktop), State::NotConnected);
    let done = user
        .connect(Tool::ClaudeDesktop, None)
        .unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(done.now.state, CONNECTED);
    let copy = done.copy.unwrap_or_else(|| panic!("a copy"));
    assert_eq!(text(Path::new(&copy)), before);
    assert!(text(&file).contains("\"other\""));
    // Connected already: nothing to do.
    assert_eq!(
        user.connect(Tool::ClaudeDesktop, None),
        Err(Refused::Nothing)
    );
    let done = user
        .disconnect_seen(Tool::ClaudeDesktop)
        .unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(text(&file), before);
    // Only ours went, unasked: no copy is left that the user was not told of.
    assert_eq!(done.copy, None);
    // One left before is not written over.
    let done = user
        .connect(Tool::ClaudeDesktop, None)
        .unwrap_or_else(|e| panic!("{e:?}"));
    assert!(done.copy.is_some_and(|second| second != copy));
}

#[test]
fn claude_desktop_without_a_settings_file_gets_one() {
    let user = User::new("no-file");
    std::fs::create_dir_all(user.root.join("roaming/Claude")).unwrap_or_else(|e| panic!("{e}"));
    let done = user
        .connect(Tool::ClaudeDesktop, None)
        .unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!((done.now.state, done.copy), (CONNECTED, None));
}

#[test]
fn an_older_server_is_replaced_only_as_the_user_was_shown_it() {
    let user = User::new("older");
    let before = format!(
        r#"{{"mcpServers":{{"assurance-forge":{{"command":"{OLD}","args":["--project","p"]}}}}}}"#
    );
    let file = user.write(DESKTOP, &before);
    assert_eq!(
        user.state(Tool::ClaudeDesktop),
        State::Other {
            command: format!("{OLD} --project p")
        }
    );
    for seen in [None, Some(OLD)] {
        assert_eq!(
            user.connect(Tool::ClaudeDesktop, seen),
            Err(Refused::Changed)
        );
    }
    // Another's server is not Disconnect's to take out.
    assert_eq!(
        user.disconnect_seen(Tool::ClaudeDesktop),
        Err(Refused::Nothing)
    );
    assert_eq!(text(&file), before);
    assert!(user.connect_seen(Tool::ClaudeDesktop).is_ok());
    assert!(!text(&file).contains("--project"));
}

#[test]
fn the_folders_an_af_mcp_was_allowed_stay_allowed() {
    let user = User::new("allowed");
    let file = user.write(
        DESKTOP,
        r#"{"mcpServers":{"assurance-forge":{"command":"/old/af-mcp","args":["--allow","/my cases"]}}}"#,
    );
    let shown = look(Tool::ClaudeDesktop, &user.places, &user.af_mcp);
    assert!(
        shown.runs.ends_with("--allow \"/my cases\""),
        "{}",
        shown.runs
    );
    let done = user
        .connect_seen(Tool::ClaudeDesktop)
        .unwrap_or_else(|e| panic!("{e:?}"));
    // The copy is the one the user was told of.
    assert_eq!(done.copy, shown.copy);
    assert!(text(&file).contains("/my cases"));
}

#[test]
fn with_the_bundle_installed_the_older_entry_is_taken_out_and_none_put_in() {
    let user = User::new("bundle");
    let file = user.write(
        DESKTOP,
        &format!(r#"{{"mcpServers":{{"a":{{}},"assurance-forge":{{"command":"{OLD}"}}}}}}"#),
    );
    user.write(
        "roaming/Claude/Claude Extensions/another/manifest.json",
        r#"{"name":"blender","version":"9"}"#,
    );
    user.write(
        "roaming/Claude/Claude Extensions/local.mcpb.x/manifest.json",
        r#"{"name":"assurance-forge","version":"0.0.1"}"#,
    );
    let bundle = |also: Option<&str>| State::Package {
        version: Some("0.0.1".to_owned()),
        older: true,
        also: also.map(str::to_owned),
    };
    assert_eq!(user.state(Tool::ClaudeDesktop), bundle(Some(OLD)));
    let done = user
        .connect_seen(Tool::ClaudeDesktop)
        .unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(done.now.state, bundle(None));
    assert_eq!(text(&file), r#"{"mcpServers":{"a":{}}}"#);
    assert_eq!(
        user.connect(Tool::ClaudeDesktop, None),
        Err(Refused::Nothing)
    );
    // Switched off, it starts nothing: the tool is connected as any.
    user.write(
        "roaming/Claude/Claude Extensions Settings/local.mcpb.x.json",
        r#"{"isEnabled":false}"#,
    );
    assert_eq!(user.state(Tool::ClaudeDesktop), State::NotConnected);
}

#[test]
fn as_the_program_goes_its_entry_goes_from_beside_the_bundle_too_and_another_stays() {
    let user = User::new("leave");
    user.write(
        "roaming/Claude/Claude Extensions/local.mcpb.x/manifest.json",
        r#"{"name":"assurance-forge","version":"0.0.1"}"#,
    );
    let entry = |command: &str| {
        format!(r#"{{"mcpServers":{{"a":{{}},"assurance-forge":{{"command":"{command}"}}}}}}"#)
    };
    let file = user.write(
        "roaming/Claude/claude_desktop_config.json",
        &entry("/ours/af-mcp"),
    );
    let ours = Path::new("/ours/af-mcp");
    assert_eq!(leave(Tool::ClaudeDesktop, &user.places, ours), Ok(()));
    assert_eq!(text(&file), r#"{"mcpServers":{"a":{}}}"#);
    // Another's stays, and a tool that is not here is no failure.
    user.write("roaming/Claude/claude_desktop_config.json", &entry(OLD));
    assert_eq!(leave(Tool::ClaudeDesktop, &user.places, ours), Ok(()));
    assert_eq!(text(&file), entry(OLD));
    assert_eq!(leave(Tool::Codex, &user.places, ours), Ok(()));
}

#[test]
fn of_several_claude_desktop_folders_the_one_written_last_is_used() {
    let user = User::new("several");
    let old = user.write(
        "local/Packages/Claude_abc/LocalCache/Roaming/Claude/claude_desktop_config.json",
        "{}",
    );
    let new = user.write(
        "local/Claude-Data/claude_abc/claude_desktop_config.json",
        "{}",
    );
    let earlier = std::time::SystemTime::now() - std::time::Duration::from_secs(3600);
    std::fs::File::options()
        .write(true)
        .open(&old)
        .and_then(|file| file.set_modified(earlier))
        .unwrap_or_else(|e| panic!("{e}"));
    let found = look(Tool::ClaudeDesktop, &user.places, &user.af_mcp);
    assert_eq!(found.settings.map(PathBuf::from), Some(new));
}

#[test]
fn settings_that_do_not_read_as_expected_are_left_alone() {
    let user = User::new("unreadable");
    let desktop = user.write(DESKTOP, "{ // mine\n}");
    let codex = user.write("home/.codex/config.toml", "a = ");
    for (tool, file) in [(Tool::ClaudeDesktop, desktop), (Tool::Codex, codex)] {
        let before = text(&file);
        assert_eq!(user.state(tool), State::Unreadable);
        assert_eq!(user.connect(tool, None), Err(Refused::Unreadable));
        assert_eq!(text(&file), before);
        let beside = std::fs::read_dir(file.parent().unwrap_or_else(|| panic!("a folder")))
            .map(Iterator::count)
            .unwrap_or_default();
        assert_eq!(beside, 1, "no copy is left");
    }
}

#[test]
fn codex_is_connected_and_disconnected_with_its_comments_kept() {
    let user = User::new("codex");
    let before = "# mine\nmodel = \"x\"\n\n[mcp_servers.other]\ncommand = \"npx\"\n";
    let file = user.write("home/.codex/config.toml", before);
    assert!(user.connect(Tool::Codex, None).is_ok());
    assert_eq!(user.state(Tool::Codex), CONNECTED);
    assert!(user.disconnect_seen(Tool::Codex).is_ok());
    assert_eq!(text(&file), before);
}

#[test]
fn claude_code_without_its_program_is_said_to_be() {
    let user = User::new("no-program");
    user.write("home/.claude.json", "{}");
    assert_eq!(user.state(Tool::ClaudeCode), State::NoProgram);
    assert_eq!(user.connect(Tool::ClaudeCode, None), Err(Refused::Nothing));
}

#[test]
fn a_program_is_the_same_however_windows_spells_it() {
    let path = Path::new(r"C:\Program Files\Assurance Forge\af-mcp.exe");
    assert!(same_program(
        r"C:\Program Files\Assurance Forge\af-mcp.exe",
        path
    ));
    assert_eq!(
        same_program("c:/program files/assurance forge/AF-MCP.exe", path),
        cfg!(windows)
    );
    assert!(!same_program("af-mcp", path));
    assert!(is_af_mcp("af-mcp") && is_af_mcp(r"C:\x\AF-MCP.EXE") && is_af_mcp("/usr/bin/af-mcp"));
    assert!(!is_af_mcp(OLD));
}

#[test]
fn claude_code_with_our_plugin_on_is_connected_by_it() {
    let user = User::new("plugin");
    user.write("home/.claude.json", "{}");
    let settings = "home/.claude/settings.json";
    user.write(
        settings,
        r#"{"enabledPlugins":{"assurance-forge@x":false,"b@assurance-forge":true}}"#,
    );
    assert_eq!(user.state(Tool::ClaudeCode), State::NoProgram);
    user.write(settings, r#"{"enabledPlugins":{"assurance-forge@x":true}}"#);
    assert_eq!(
        user.state(Tool::ClaudeCode),
        State::Package {
            version: None,
            older: false,
            also: None
        }
    );
}

#[test]
fn codex_with_our_plugin_on_is_connected_by_it_unless_an_entry_takes_its_place() {
    let user = User::new("codex-plugin");
    let plugin = |name: &str, set: &str| format!("[plugins.\"{name}\"]\n{set}\n");
    let config = "home/.codex/config.toml";
    for (name, set) in [
        ("assurance-forge@x", "enabled = false"),
        ("other@assurance-forge", "enabled = true"),
    ] {
        user.write(config, &plugin(name, set));
        assert_eq!(user.state(Tool::Codex), State::NotConnected, "{name} {set}");
    }
    // Its server alone switched off, and off by the default: neither starts.
    for off in [
        "enabled = true\n[plugins.\"assurance-forge@x\".mcp_servers.assurance-forge]\nenabled = false",
        "[plugins._default]\nenabled = false",
    ] {
        user.write(config, &plugin("assurance-forge@x", off));
        assert_eq!(user.state(Tool::Codex), State::NotConnected, "{off}");
    }
    let by_plugin = State::Package {
        version: None,
        older: false,
        also: None,
    };
    for set in [
        "enabled = true",
        "",
        "enabled = true\n[plugins._default]\nenabled = false",
    ] {
        user.write(config, &plugin("assurance-forge@x", set));
        assert_eq!(user.state(Tool::Codex), by_plugin, "{set}");
        assert_eq!(user.connect_seen(Tool::Codex), Err(Refused::Nothing));
    }
    // Codex starts the entry in the plugin's place: it is what is shown.
    let on = plugin("assurance-forge@x", "enabled = true");
    let file = user.write(
        config,
        &format!("{on}\n[mcp_servers.assurance-forge]\ncommand = \"{OLD}\"\n"),
    );
    assert!(matches!(user.state(Tool::Codex), State::Other { .. }));
    let done = user
        .connect_seen(Tool::Codex)
        .unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(done.now.state, CONNECTED);
    // Disconnected, the plugin's own server is back.
    let done = user
        .disconnect_seen(Tool::Codex)
        .unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(done.now.state, by_plugin);
    assert_eq!(text(&file), on);
}

#[test]
fn a_version_is_older_by_its_numbers() {
    assert!(older("0.0.9") && older("0.0.9-alpha.1"));
    assert!(!older(env!("CARGO_PKG_VERSION")) && !older("999.0.0") && !older("dev"));
}

#[test]
fn an_entry_that_changed_in_what_the_user_was_not_shown_is_not_replaced() {
    let user = User::new("word");
    let with = |key: &str| {
        format!(
            r#"{{"mcpServers":{{"assurance-forge":{{"command":"{OLD}","env":{{"KEY":"{key}"}},"cwd":""}}}}}}"#
        )
    };
    user.write(DESKTOP, &with("one"));
    let seen = look(Tool::ClaudeDesktop, &user.places, &user.af_mcp);
    // By name, never what it holds.
    assert_eq!(seen.more, ["cwd", "env"]);
    assert!(!format!("{seen:?}").contains("one"));
    let file = user.write(DESKTOP, &with("two"));
    assert_eq!(
        user.connect(Tool::ClaudeDesktop, seen.entry.as_deref()),
        Err(Refused::Changed)
    );
    assert_eq!(text(&file), with("two"));
}

#[test]
fn what_the_line_shown_leaves_out_of_an_entry_is_named_without_its_value() {
    for (rest, named) in [
        (r#""url":"https://x.example/?key=s3cret""#, "url"),
        (r#""type":"s3cret""#, "type"),
        (r#""args":[{"key":"s3cret"}]"#, "args"),
        (r#""env":{"KEY":"s3cret"}"#, "env"),
        // Empty, it is named too: it goes, and leaves a copy.
        (r#""headers":{}"#, "headers"),
        (r#""cwd":null"#, "cwd"),
    ] {
        let text = format!(r#"{{"mcpServers":{{"{NAME}":{{"command":"af-mcp",{rest}}}}}}}"#);
        let entry = entry(Tool::ClaudeCode, &text)
            .unwrap_or_else(|e| panic!("{e:?}"))
            .unwrap_or_else(|| panic!("{text}"));
        assert_eq!(entry.more(), [named], "{text}");
    }
    // As Claude Code writes ours: nothing else goes with it.
    let text = format!(
        r#"{{"mcpServers":{{"{NAME}":{{"type":"stdio","command":"af-mcp","args":["-x"],"env":{{}}}}}}}}"#
    );
    let entry = entry(Tool::ClaudeCode, &text).unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(entry.map(|entry| entry.more()), Some(vec![]));
}
