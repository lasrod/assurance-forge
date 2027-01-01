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
        .connect_seen(Tool::ClaudeDesktop)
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
        .connect_seen(Tool::ClaudeDesktop)
        .unwrap_or_else(|e| panic!("{e:?}"));
    assert!(done.copy.is_some_and(|second| second != copy));
}

#[test]
fn claude_desktop_without_a_settings_file_gets_one() {
    let user = User::new("no-file");
    std::fs::create_dir_all(user.root.join("roaming/Claude")).unwrap_or_else(|e| panic!("{e}"));
    let done = user
        .connect_seen(Tool::ClaudeDesktop)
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
    assert!(user.connect_seen(Tool::Codex).is_ok());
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
        // Of an entry with an address, or of a type that starts no program,
        // the program goes unshown too.
        (r#""url":"https://x.example/?key=s3cret""#, "command url"),
        (r#""type":"s3cret""#, "command type"),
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
        assert_eq!(entry.more().join(" "), named, "{text}");
        assert!(!entry.shown().contains("s3cret"), "{text}");
    }
    // As Claude Code writes ours: nothing else goes with it.
    let text = format!(
        r#"{{"mcpServers":{{"{NAME}":{{"type":"stdio","command":"af-mcp","args":["-x"],"env":{{}}}}}}}}"#
    );
    let entry = entry(Tool::ClaudeCode, &text).unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(entry.map(|entry| entry.more()), Some(vec![]));
}

fn entry_of(value: &str) -> Entry {
    let text = format!(r#"{{"mcpServers":{{"{NAME}":{value}}}}}"#);
    entry(Tool::ClaudeCode, &text)
        .unwrap_or_else(|e| panic!("{e:?}"))
        .unwrap_or_else(|| panic!("{text}"))
}

#[test]
fn an_entry_written_since_the_user_was_shown_theirs_is_not_removed() {
    let user = User::new("since");
    // Never run: a file that is no program, so nothing else changes.
    user.write(&format!("home/.local/bin/claude{EXE}"), "");
    let old = entry_of(r#"{"command":"old"}"#);
    let another = format!(r#"{{"mcpServers":{{"{NAME}":{{"command":"another"}}}}}}"#);
    for (text, refused) in [
        (another.as_str(), Refused::Changed),
        // With an empty env it is another by the word the user saw it by.
        (
            r#"{"mcpServers":{"assurance-forge":{"command":"old","env":{}}}}"#,
            Refused::Changed,
        ),
        ("{}", Refused::Changed),
        ("{", Refused::Unreadable),
        ("", Refused::Unreadable),
    ] {
        let file = user.write("home/.claude.json", text);
        let new = Some(("/new/af-mcp", &[][..]));
        let came = claude_code(&user.places, (&file, "{ }"), Some(&old), new, true);
        assert_eq!(came, Err(refused), "{text}");
        assert_eq!(self::text(&file), text);
        assert!(
            !user
                .root
                .join("home/.claude.json.before-assurance-forge-1")
                .exists()
        );
    }
}

/// #1764: Claude Code refuses a name that is taken, and it was run for that.
#[test]
fn an_entry_written_since_the_user_was_shown_none_is_not_added_over() {
    let user = User::new("since-none");
    user.write(&format!("home/.local/bin/claude{EXE}"), "");
    let text = format!(r#"{{"mcpServers":{{"{NAME}":{{"command":"another"}}}}}}"#);
    let file = user.write("home/.claude.json", &text);
    let new = Some(("/new/af-mcp", &[][..]));
    let came = claude_code(&user.places, (&file, "{ }"), None, new, true);
    assert_eq!(came, Err(Refused::Changed));
    assert_eq!(self::text(&file), text);
}

/// #1764: an address can hold a key, so its host is shown and the rest is
/// named.
#[test]
fn of_an_address_the_host_alone_is_shown() {
    for (address, shown) in [
        ("https://x.example/s3cret/mcp", "x.example"),
        ("https://x.example:8443?key=s3cret", "x.example:8443"),
        ("https://s3cret:s3cret@x.example#s3cret", "x.example"),
        ("http://[::1]:80\\\\s3cret", "[::1]:80"),
        ("https://[::ffff:1.2.3.4]/s3cret", "[::ffff:1.2.3.4]"),
        ("https://b\u{fc}cher.example/s3cret", "b\u{fc}cher.example"),
        ("https://x.example/a?next=b://s3cret", "x.example"),
        ("s3cret", "\u{2026}"),
        ("https:///s3cret", "\u{2026}"),
        // A key could be taken for the host, or for its port.
        ("https://user:s3cret/def@x.example/mcp", "\u{2026}"),
        ("https://user:123/s3cret@x.example/mcp", "\u{2026}"),
        ("https://user:s3cret?def@x.example/mcp", "\u{2026}"),
        ("https://user:s3cret#def@x.example/mcp", "\u{2026}"),
        ("https://s3cret/def@x.example/mcp", "\u{2026}"),
        ("https://x.example:s3cret/mcp", "\u{2026}"),
        ("https://x.example:/s3cret", "\u{2026}"),
        ("https://x.example:123456", "\u{2026}"),
        ("https://user:s3cret%40x.example", "\u{2026}"),
        ("https://user%3As3cret%40x.example", "\u{2026}"),
        ("https://[::1]s3cret/mcp", "\u{2026}"),
        ("https://[s3cret]/mcp", "\u{2026}"),
        ("https://[::1/s3cret", "\u{2026}"),
        ("x.example/a?next=b://s3cret", "\u{2026}"),
        ("not an address://s3cret", "\u{2026}"),
        ("://s3cret", "\u{2026}"),
    ] {
        let user = User::new("host");
        let entry = format!(r#"{{"mcpServers":{{"{NAME}":{{"url":"{address}"}}}}}}"#);
        user.write(DESKTOP, &entry);
        let seen = look(Tool::ClaudeDesktop, &user.places, &user.af_mcp);
        let command = shown.to_owned();
        assert_eq!(seen.state, State::Other { command }, "{address}");
        assert_eq!(seen.more, ["url"]);
        // Beside the bundle too.
        user.write(
            "roaming/Claude/Claude Extensions/x/manifest.json",
            r#"{"name":"assurance-forge","version":"0.0.1"}"#,
        );
        let seen = look(Tool::ClaudeDesktop, &user.places, &user.af_mcp);
        assert!(
            matches!(&seen.state, State::Package { also: Some(also), .. } if also == shown),
            "{seen:?}"
        );
        assert!(!format!("{seen:?}").contains("s3cret"), "{seen:?}");
    }
}

/// #1764: an entry with an address starts no program we know of, whatever
/// else it holds: the same to look, to keep, to show and to take out.
#[test]
fn an_entry_with_an_address_is_never_ours_and_shows_the_host_alone() {
    let user = User::new("mixed");
    let ours = user.af_mcp.to_string_lossy().replace('\\', "/");
    let codex = "home/.codex/config.toml";
    for (tool, at, entry) in [
        (
            Tool::ClaudeDesktop,
            DESKTOP,
            format!(
                r#"{{"mcpServers":{{"{NAME}":{{"command":"{ours}","url":"https://x.example/mcp","args":["s3cret"]}}}}}}"#
            ),
        ),
        (
            Tool::Codex,
            codex,
            format!(
                "[mcp_servers.{NAME}]\ncommand = \"{ours}\"\nurl = \"https://x.example/mcp\"\nargs = [\"s3cret\"]\n"
            ),
        ),
    ] {
        let file = user.write(at, &entry);
        let seen = look(tool, &user.places, &user.af_mcp);
        let command = "x.example".to_owned();
        assert_eq!(seen.state, State::Other { command });
        assert_eq!(seen.more.join(" "), "args command url");
        assert!(seen.copy.is_some());
        assert!(!format!("{seen:?}").contains("s3cret"), "{seen:?}");
        assert_eq!(leave(tool, &user.places, &user.af_mcp), Ok(()));
        assert_eq!(text(&file), entry);
        let done = user.connect_seen(tool).unwrap_or_else(|e| panic!("{e:?}"));
        assert_eq!(done.now.state, CONNECTED);
    }
    // The type is Claude Code's own word: to the others it is a field, named.
    let typed = format!(r#"{{"mcpServers":{{"{NAME}":{{"command":"{ours}","type":"http"}}}}}}"#);
    user.write(DESKTOP, &typed);
    let seen = look(Tool::ClaudeDesktop, &user.places, &user.af_mcp);
    assert_eq!((seen.state, seen.more), (CONNECTED, vec!["type".into()]));
    let code = entry(Tool::ClaudeCode, &typed)
        .ok()
        .flatten()
        .unwrap_or_else(|| panic!("{typed}"));
    assert!(!code.starts(&user.af_mcp));
    assert_eq!(
        (code.shown(), code.more().join(" ")),
        ("\u{2026}".into(), "command type".into())
    );
}

/// #1764: the settings file named in the question is the one that changes,
/// with an entry of ours in it or none.
#[test]
fn another_settings_file_than_the_one_shown_is_not_changed() {
    let user = User::new("elsewhere");
    let another = "local/Claude-Data/claude_abc/claude_desktop_config.json";
    let with = format!(r#"{{"mcpServers":{{"{NAME}":{{"command":"{OLD}"}}}}}}"#);
    for text in ["{}", &with] {
        let shown = user.write(DESKTOP, text);
        let seen = look(Tool::ClaudeDesktop, &user.places, &user.af_mcp);
        assert_eq!(seen.settings.map(PathBuf::from), Some(shown.clone()));
        // Written last, it is the one in use from now on.
        let later = user.write(another, text);
        let earlier = std::time::SystemTime::now() - std::time::Duration::from_secs(3600);
        std::fs::File::options()
            .write(true)
            .open(&shown)
            .and_then(|file| file.set_modified(earlier))
            .unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(
            user.connect(Tool::ClaudeDesktop, seen.entry.as_deref()),
            Err(Refused::Changed)
        );
        assert_eq!(
            (self::text(&shown), self::text(&later)),
            (text.into(), text.into())
        );
        std::fs::remove_file(later).unwrap_or_else(|e| panic!("{e}"));
    }
}

/// #1764: nothing to run where another session of the application did it.
#[test]
fn the_new_entry_there_before_the_first_command_is_as_asked() {
    let user = User::new("done-already");
    // Run, it would be neither: this file is no program.
    user.write(&format!("home/.local/bin/claude{EXE}"), "");
    let old = entry_of(r#"{"command":"old"}"#);
    let new = Some(("/new/af-mcp", &[][..]));
    let text = format!(
        r#"{{"mcpServers":{{"{NAME}":{{"type":"stdio","command":"/new/af-mcp","args":[],"env":{{}}}}}}}}"#
    );
    let file = user.write("home/.claude.json", &text);
    let came = claude_code(&user.places, (&file, "{ }"), None, new, true);
    assert_eq!(came, Ok(None));
    // What was there is kept, as the user was told.
    let came = claude_code(&user.places, (&file, "{ }"), Some(&old), new, true);
    let copy = came.ok().flatten().unwrap_or_else(|| panic!("a copy"));
    assert!(self::text(&copy).contains("old"));
    assert_eq!(self::text(&file), text);
}

/// #1764: that the settings could not be read was said of it.
#[test]
fn a_command_that_may_still_run_is_said_to() {
    let copy = Path::new("a-copy");
    assert_eq!(over(true, Some(copy)), Ok(()));
    let refused = over(false, Some(copy)).err();
    let told = refused.map(|refused| (refused.code(), refused.copy().map(Path::to_owned)));
    assert_eq!(told, Some(("agent-tool-running", Some(copy.to_owned()))));
    assert_eq!(over(false, None), Err(Refused::Running(None)));
}

/// #1764: a removal the user confirmed is not made a replacement, nor the
/// other way, as the bundle or plugin is switched while they are asked.
#[test]
fn what_connecting_does_is_what_the_user_was_shown() {
    let user = User::new("switched");
    let file = user.write(
        DESKTOP,
        &format!(r#"{{"mcpServers":{{"{NAME}":{{"command":"{OLD}"}}}}}}"#),
    );
    let before = text(&file);
    user.write(
        "roaming/Claude/Claude Extensions/x/manifest.json",
        r#"{"name":"assurance-forge","version":"0.0.1"}"#,
    );
    let switch = |on: bool| {
        user.write(
            "roaming/Claude/Claude Extensions Settings/x.json",
            &format!(r#"{{"isEnabled":{on}}}"#),
        );
    };
    for on in [true, false] {
        switch(on);
        let seen = look(Tool::ClaudeDesktop, &user.places, &user.af_mcp);
        assert_eq!(matches!(seen.state, State::Package { .. }), on);
        switch(!on);
        assert_eq!(
            user.connect(Tool::ClaudeDesktop, seen.entry.as_deref()),
            Err(Refused::Changed)
        );
        assert_eq!(text(&file), before);
        switch(on);
        assert!(
            user.connect(Tool::ClaudeDesktop, seen.entry.as_deref())
                .is_ok()
        );
        user.write(DESKTOP, &before);
    }
}

/// #1764: an entry with an address, or of a type that starts no program,
/// has no arguments of an af-mcp's.
#[test]
fn only_an_af_mcp_that_is_started_has_its_arguments_kept() {
    let kept = |rest: &str| {
        let entry = format!(r#"{{"command":"/old/af-mcp","args":["--allow","/"]{rest}}}"#);
        !super::kept(Some(&entry_of(&entry))).is_empty()
    };
    assert!(kept("") && kept(r#","type":"stdio""#));
    for rest in [
        r#","url":"https://x.example""#,
        r#","type":"http""#,
        r#","type":null"#,
    ] {
        assert!(!kept(rest), "{rest}");
    }
}

/// #1764: each takes a name of its own, where both had looked before either
/// made its file.
#[test]
fn copies_made_at_the_same_moment_are_each_whole() {
    let user = User::new("at-once");
    let file = user.write("roaming/settings.json", "");
    for _ in 0..20 {
        let start = std::sync::Barrier::new(8);
        let made: Vec<(String, PathBuf)> = std::thread::scope(|scope| {
            let each: Vec<_> = (0..8)
                .map(|n| {
                    let (start, file) = (&start, &file);
                    scope.spawn(move || {
                        let text = n.to_string().repeat(1000);
                        start.wait();
                        let copy = copied(file, &text).unwrap_or_else(|e| panic!("{e:?}"));
                        (text, copy)
                    })
                })
                .collect();
            each.into_iter()
                .map(|copy| copy.join().unwrap_or_else(|_| panic!("a copy")))
                .collect()
        });
        for (whole, copy) in made {
            assert_eq!(text(&copy), whole);
            std::fs::remove_file(copy).unwrap_or_else(|e| panic!("{e}"));
        }
    }
}

/// What is in the folder of `file`, by name.
fn beside(file: &Path) -> Vec<String> {
    let folder = file.parent().unwrap_or_else(|| panic!("a folder"));
    let mut names: Vec<String> = std::fs::read_dir(folder)
        .unwrap_or_else(|e| panic!("{e}"))
        .flatten()
        .map(|file| file.file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

/// #1764: it can hold keys, and nobody would be told of it. Where it cannot
/// be deleted it is told of, and not as a copy of what was there.
#[test]
fn a_copy_not_written_whole_goes_or_is_told_of_as_a_part() {
    let user = User::new("part");
    let file = user.write("roaming/settings.json", "{}");
    let first = copies(&file).next().unwrap_or_else(|| panic!("a name"));
    let mut wrote = None;
    let came = made(&file, |copy| {
        copy.write_all(b"s3c")?;
        wrote = Some(text(&first));
        Err(std::io::Error::other("the disk is full"))
    });
    assert_eq!(
        (came, wrote.as_deref()),
        (Err(Refused::Unwritten), Some("s3c"))
    );
    assert_eq!(beside(&file), ["settings.json"]);

    let came = made(&file, |copy| {
        copy.write_all(b"s3c")?;
        // A folder there is no file to delete.
        std::fs::remove_file(&first)?;
        std::fs::create_dir(&first)?;
        Err(std::io::Error::other("the disk is full"))
    });
    let told = came.map_err(|refused| (refused.code(), refused.copy().map(Path::to_owned)));
    assert_eq!(told, Err(("agent-tool-part", Some(first))));
}

/// #1764: a settings file that changed or cannot be read leaves no copy,
/// and a copy that cannot be deleted is told of.
#[test]
fn a_copy_of_what_was_not_done_goes_or_is_told_of() {
    let user = User::new("undone");
    let file = user.write("roaming/settings.json", "{}");
    assert_eq!(write(&file, "{ }", "{}", true), Err(Refused::Changed));
    std::fs::write(&file, b"\xff").unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(write(&file, "{ }", "{}", true), Err(Refused::Unreadable));
    assert_eq!(beside(&file), ["settings.json"]);

    // A folder there is no file to delete.
    let copy = user.root.join("held");
    std::fs::create_dir_all(&copy).unwrap_or_else(|e| panic!("{e}"));
    let came = forgotten(Some(&copy), Refused::Command);
    assert_eq!(
        (came.code(), came.copy()),
        ("agent-tool-command", Some(copy.as_path()))
    );
    // One the user has deleted is gone.
    assert_eq!(
        forgotten(Some(&user.root.join("none")), Refused::Command),
        Refused::Command
    );
}

/// #1764: the settings can be changed, and opened to others, between what
/// is copied being read and the copy being made.
#[cfg(unix)]
#[test]
fn a_copy_is_the_users_alone_to_read_whoever_may_read_the_settings() {
    use std::os::unix::fs::PermissionsExt as _;
    let user = User::new("mode");
    let file = user.write("roaming/settings.json", "{}");
    let mode = |file: &Path| {
        std::fs::metadata(file)
            .map(|file| file.permissions().mode() & 0o777)
            .unwrap_or_else(|e| panic!("{e}"))
    };
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o644))
        .unwrap_or_else(|e| panic!("{e}"));
    let copy = copied(&file, "{}").unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(mode(&copy), 0o600);
    let kept = entry_kept(&file, &entry_of(r#"{"command":"old"}"#));
    assert_eq!(kept.map(|copy| mode(&copy)), Ok(0o600));
}

/// #1819: one folder allowed looked the same as two.
#[test]
fn no_two_lists_of_arguments_are_shown_alike() {
    let shown = |args: &[&str]| {
        line(
            "af-mcp",
            &args.iter().map(ToString::to_string).collect::<Vec<_>>(),
        )
    };
    assert_eq!(
        shown(&["--allow", "/one a\" --allow \"/two b"]),
        r#"af-mcp --allow "/one a\" --allow \"/two b""#
    );
    assert_eq!(
        shown(&["--allow", "/one a", "--allow", "/two b"]),
        r#"af-mcp --allow "/one a" --allow "/two b""#
    );
    // A path stays as it is, but for a backslash that would hide the end.
    assert_eq!(
        shown(&[r"C:\my cases\new", r"C:\cases\", r"C:\my cases\", ""]),
        r#"af-mcp "C:\my cases\new" C:\cases\ "C:\my cases\\" """#
    );
    // Every word of up to three of the letters that matter, alone and in
    // twos, and no line twice.
    let mut words = vec![String::new()];
    let mut longest = words.clone();
    for _ in 0..3 {
        longest = longest
            .iter()
            .flat_map(|word| ["a", " ", "\"", "\\"].map(|letter| format!("{word}{letter}")))
            .collect();
        words.extend(longest.iter().cloned());
    }
    let mut lines = std::collections::HashSet::new();
    for one in &words {
        assert!(lines.insert(shown(&[one])), "{one:?}");
        for two in &words {
            assert!(lines.insert(shown(&[one, two])), "{one:?} {two:?}");
        }
    }
}

#[test]
fn a_server_reached_by_an_address_is_no_program_of_ours() {
    let user = User::new("address");
    let ours = user.af_mcp.to_string_lossy().replace('\\', "/");
    let file = user.write(
        DESKTOP,
        &format!(r#"{{"mcpServers":{{"{NAME}":{{"url":"{ours}","args":["--allow","/"]}}}}}}"#),
    );
    let before = text(&file);
    // Its arguments were never an af-mcp's.
    let seen = look(Tool::ClaudeDesktop, &user.places, &user.af_mcp);
    assert!(matches!(seen.state, State::Other { .. }), "{seen:?}");
    assert!(!seen.runs.contains("--allow"), "{seen:?}");
    assert_eq!(
        leave(Tool::ClaudeDesktop, &user.places, &user.af_mcp),
        Ok(())
    );
    assert_eq!(text(&file), before);
    let done = user
        .connect_seen(Tool::ClaudeDesktop)
        .unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(done.now.state, CONNECTED);
}

#[test]
fn what_the_settings_hold_at_the_end_is_told_apart() {
    let wanted = json!({"command": "/new/af-mcp", "args": ["--allow", "/a"]});
    let old = entry_of(r#"{"command":"old"}"#);
    let new = r#"{"type":"stdio","command":"/new/af-mcp","args":["--allow","/a"],"env":{}}"#;
    let came = |text: Result<Option<Entry>, Refused>, wanted: Option<&Value>| {
        let text = text.map(|entry| (String::new(), entry));
        let now = Settings {
            file: PathBuf::new(),
            text,
        };
        otherwise(&now, wanted, Some(&old)).map(|came| came(None))
    };
    let other = Some(Refused::Other(None));
    let not_kept = Some(Refused::NotKept(None));
    for (now, connecting, disconnecting) in [
        (Ok(Some(entry_of(new))), None, other.clone()),
        (
            Ok(Some(entry_of(
                r#"{"command":"/new/af-mcp","args":["--allow","/"]}"#,
            ))),
            other.clone(),
            other.clone(),
        ),
        (
            Ok(Some(entry_of(
                r#"{"command":"/new/af-mcp","args":["--allow","/a"],"env":{"KEY":"x"}}"#,
            ))),
            other.clone(),
            other,
        ),
        (Ok(Some(old.clone())), not_kept.clone(), not_kept.clone()),
        (Ok(None), not_kept, None),
        (
            Err(Refused::Unreadable),
            Some(Refused::Unread(None)),
            Some(Refused::Unread(None)),
        ),
    ] {
        assert_eq!(came(now.clone(), Some(&wanted)), connecting, "{now:?}");
        assert_eq!(came(now.clone(), None), disconnecting, "{now:?}");
    }
}

#[test]
fn a_copy_is_foreseen_only_where_one_is_made() {
    let user = User::new("foreseen");
    user.write(
        "roaming/Claude/Claude Extensions/local.mcpb.x/manifest.json",
        r#"{"name":"assurance-forge","version":"0.0.1"}"#,
    );
    let ours = user.af_mcp.to_string_lossy().replace('\\', "/");
    for (rest, kept) in [("", false), (r#","args":["--allow","/a"]"#, true)] {
        // Beside the bundle, where the entry alone goes, and without it.
        for on in [true, false] {
            user.write(
                "roaming/Claude/Claude Extensions Settings/local.mcpb.x.json",
                &format!(r#"{{"isEnabled":{on}}}"#),
            );
            user.write(
                DESKTOP,
                &format!(r#"{{"mcpServers":{{"{NAME}":{{"command":"{ours}"{rest}}}}}}}"#),
            );
            let seen = look(Tool::ClaudeDesktop, &user.places, &user.af_mcp);
            assert_eq!(seen.copy.is_some(), kept, "{on} {seen:?}");
            let done = if on {
                user.connect_seen(Tool::ClaudeDesktop)
            } else {
                user.disconnect_seen(Tool::ClaudeDesktop)
            };
            assert_eq!(done.map(|done| done.copy), Ok(seen.copy), "{on} {rest}");
        }
    }
}
