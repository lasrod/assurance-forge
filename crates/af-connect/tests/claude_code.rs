//! Claude Code is connected by its own command, which this test's own
//! program stands in for: started as `claude`, it changes a settings file
//! made up here as `claude mcp` does, and refuses as it does.

use af_connect::{Places, Refused, State, Tool, connect, disconnect, look};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

const NAME: &str = "assurance-forge";

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().is_some_and(|arg| arg == "mcp") {
        std::process::exit(claude(&args[1..]));
    }
    connects_replaces_and_disconnects();
    puts_the_old_server_back_when_adding_fails();
    println!("test result: ok. claude_code");
}

/// `claude mcp`, run in the made-up home folder.
fn claude(args: &[String]) -> i32 {
    let file = Path::new(".claude.json");
    let mut settings: Value =
        serde_json::from_str(&std::fs::read_to_string(file).unwrap_or_default())
            .unwrap_or_else(|_| json!({}));
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    let servers = &mut settings["mcpServers"];
    if servers.is_null() {
        *servers = json!({});
    }
    let done = match words.as_slice() {
        ["add", "-s", "user", name, "--", command, rest @ ..] => {
            if servers.get(name).is_some() || Path::new("add-fails").exists() {
                return 1;
            }
            servers[*name] = json!({"type": "stdio", "command": command, "args": rest, "env": {}});
            true
        }
        ["add-json", "-s", "user", name, entry] => {
            servers[*name] = serde_json::from_str(entry).unwrap_or_default();
            true
        }
        ["remove", "-s", "user", name] => servers
            .as_object_mut()
            .and_then(|servers| servers.remove(*name))
            .is_some(),
        _ => false,
    };
    if !done || std::fs::write(file, settings.to_string()).is_err() {
        return 1;
    }
    0
}

struct User {
    root: PathBuf,
    places: Places,
}

impl User {
    fn new(test: &str, settings: &Value) -> Self {
        let root = std::env::temp_dir().join(format!("af-claude-{test}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let bin = root.join(".local").join("bin");
        std::fs::create_dir_all(&bin).unwrap_or_else(|e| panic!("{e}"));
        let me = std::env::current_exe().unwrap_or_else(|e| panic!("{e}"));
        let claude = bin.join(format!("claude{}", std::env::consts::EXE_SUFFIX));
        std::fs::copy(me, claude).unwrap_or_else(|e| panic!("{e}"));
        std::fs::write(root.join(".claude.json"), settings.to_string())
            .unwrap_or_else(|e| panic!("{e}"));
        let places = Places {
            home: root.clone(),
            ..Places::default()
        };
        Self { root, places }
    }

    fn servers(&self) -> Value {
        let text = std::fs::read_to_string(self.root.join(".claude.json"))
            .unwrap_or_else(|e| panic!("{e}"));
        let settings: Value = serde_json::from_str(&text).unwrap_or_else(|e| panic!("{e}"));
        settings["mcpServers"].clone()
    }
}

impl Drop for User {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

fn connects_replaces_and_disconnects() {
    let user = User::new("connect", &json!({"projects": {"x": 1}}));
    let old = Path::new("/first place/af-mcp");
    let new = Path::new("/second place/af-mcp");
    let done = connect(Tool::ClaudeCode, &user.places, old, None)
        .unwrap_or_else(|e| panic!("connect: {e:?}"));
    assert_eq!(done.now.state, State::Connected { args: vec![] });
    // Claude Code's own command made the change: no copy is made or promised.
    assert_eq!((done.copy, done.now.copy), (None, None));

    // From another place it is another server, replaced as it was shown.
    let State::Other { command } = look(Tool::ClaudeCode, &user.places, new).state else {
        panic!("another server");
    };
    connect(Tool::ClaudeCode, &user.places, new, Some(&command))
        .unwrap_or_else(|e| panic!("replace: {e:?}"));
    assert_eq!(user.servers()[NAME]["command"], "/second place/af-mcp");

    disconnect(Tool::ClaudeCode, &user.places, new).unwrap_or_else(|e| panic!("disconnect: {e:?}"));
    assert_eq!(user.servers(), json!({}));
}

fn puts_the_old_server_back_when_adding_fails() {
    let servers =
        json!({ NAME: {"type": "stdio", "command": "old", "args": ["-x"], "env": {"A": "1"}} });
    let user = User::new("back", &json!({"mcpServers": servers.clone()}));
    std::fs::write(user.root.join("add-fails"), "").unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        connect(
            Tool::ClaudeCode,
            &user.places,
            Path::new("/new/af-mcp"),
            Some("old -x")
        ),
        Err(Refused::Command)
    );
    assert_eq!(user.servers(), servers);
}
