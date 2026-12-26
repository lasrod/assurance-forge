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
    puts_the_old_server_back();
    says_when_the_old_server_is_lost();
    puts_no_key_on_a_command_line();
    says_when_the_settings_do_not_read_afterwards();
    says_when_another_server_is_there_after_disconnecting();
    println!("test result: ok. claude_code");
}

/// `claude mcp`, run in the made-up home folder.
fn claude(args: &[String]) -> i32 {
    let file = Path::new(".claude.json");
    let mut settings: Value =
        serde_json::from_str(&std::fs::read_to_string(file).unwrap_or_default())
            .unwrap_or_else(|_| json!({}));
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    // What another program could read of this command line.
    let said = std::fs::read_to_string("command-lines").unwrap_or_default();
    if std::fs::write("command-lines", format!("{said}{}\n", words.join(" "))).is_err() {
        return 1;
    }
    let servers = &mut settings["mcpServers"];
    if servers.is_null() {
        *servers = json!({});
    }
    let done = match words.as_slice() {
        ["add", "-s", "user", name, "--", command, rest @ ..] => {
            if servers.get(name).is_some() || Path::new("add-fails").exists() {
                return 1;
            }
            if Path::new("add-does-nothing").exists() {
                return 0;
            }
            servers[*name] = json!({"type": "stdio", "command": command, "args": rest, "env": {}});
            true
        }
        ["add-json", "-s", "user", name, entry] => {
            if Path::new("add-json-fails").exists() {
                return 1;
            }
            servers[*name] = serde_json::from_str(entry).unwrap_or_default();
            true
        }
        ["remove", "-s", "user", name] => servers
            .as_object_mut()
            .and_then(|servers| servers.remove(*name))
            .is_some(),
        _ => false,
    };
    let after = |fault: &str| Path::new(&format!("{fault}-{}", words[0])).exists();
    if done && after("other-after") {
        settings["mcpServers"][NAME] = json!({"command": "another"});
    }
    let text = if after("unreadable-after") {
        "{".to_owned()
    } else {
        settings.to_string()
    };
    if !done || std::fs::write(file, text).is_err() {
        return 1;
    }
    i32::from(words.first() == Some(&"remove") && Path::new("remove-says-no").exists())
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
    // Nothing went: nothing is kept.
    assert_eq!(done.copy, None);

    // From another place it is another server, replaced as it was shown,
    // and what it was is kept.
    let seen = look(Tool::ClaudeCode, &user.places, new);
    assert!(matches!(seen.state, State::Other { .. }), "{seen:?}");
    let done = connect(Tool::ClaudeCode, &user.places, new, seen.entry.as_deref())
        .unwrap_or_else(|e| panic!("replace: {e:?}"));
    assert_eq!(user.servers()[NAME]["command"], "/second place/af-mcp");
    assert_eq!(done.copy, seen.copy);
    let kept =
        std::fs::read_to_string(done.copy.unwrap_or_default()).unwrap_or_else(|e| panic!("{e}"));
    assert!(kept.contains("/first place/af-mcp"), "{kept}");

    disconnect(
        Tool::ClaudeCode,
        &user.places,
        new,
        done.now.entry.as_deref(),
    )
    .unwrap_or_else(|e| panic!("disconnect: {e:?}"));
    assert_eq!(copies(&user), 1, "of the one replaced alone");
    assert_eq!(user.servers(), json!({}));
}

fn old_server() -> Value {
    json!({ NAME: {"type": "stdio", "command": "old", "args": ["-x"], "env": {}} })
}

/// Replaced while `claude` does as `faults` name: what came of it.
fn replaced(user: &User, faults: &[&str]) -> Result<(), Refused> {
    for fault in faults {
        std::fs::write(user.root.join(fault), "").unwrap_or_else(|e| panic!("{e}"));
    }
    let new = Path::new("/new/af-mcp");
    let seen = look(Tool::ClaudeCode, &user.places, new).entry;
    connect(Tool::ClaudeCode, &user.places, new, seen.as_deref()).map(|_| ())
}

fn copies(user: &User) -> usize {
    std::fs::read_dir(&user.root)
        .unwrap_or_else(|e| panic!("{e}"))
        .flatten()
        .filter(|file| file.file_name().to_string_lossy().contains(".before-"))
        .count()
}

fn puts_the_old_server_back() {
    for faults in [
        &["add-fails"][..],
        &["add-does-nothing"],
        &["remove-says-no", "add-fails"],
    ] {
        let user = User::new("back", &json!({ "mcpServers": old_server() }));
        assert_eq!(replaced(&user, faults), Err(Refused::Command), "{faults:?}");
        assert_eq!(user.servers(), old_server(), "{faults:?}");
        assert_eq!(copies(&user), 0, "{faults:?}");
    }
    // It took the entry out and answered that it did not: it is replaced.
    let user = User::new("says-no", &json!({ "mcpServers": old_server() }));
    assert_eq!(replaced(&user, &["remove-says-no"]), Ok(()));
}

fn says_when_the_old_server_is_lost() {
    let user = User::new("lost", &json!({ "mcpServers": old_server() }));
    assert_eq!(
        replaced(&user, &["add-fails", "add-json-fails"]),
        Err(Refused::Lost)
    );
    assert_eq!(copies(&user), 1, "what it held is kept");
}

/// #1742: an entry that holds what may be a key is not put back by a
/// command, which other programs could read; it is in its copy, and said.
fn puts_no_key_on_a_command_line() {
    for old in [
        json!({"type": "stdio", "command": "old", "args": [], "env": {"KEY": "s3cret"}}),
        json!({"type": "http", "url": "https://old.example/mcp", "headers": {"Authorization": "s3cret"}}),
        json!({"type": "http", "url": "https://old.example/mcp?key=s3cret"}),
        json!({"command": "old", "url": "https://old.example/mcp?key=s3cret"}),
        json!({"command": "old", "type": "s3cret"}),
        json!({"command": "old", "args": [{"key": "s3cret"}]}),
        json!({"command": "old", "a field of a later version": "s3cret"}),
    ] {
        for fault in ["add-fails", "add-does-nothing"] {
            let user = User::new("key", &json!({ "mcpServers": { NAME: old } }));
            let copy = look(Tool::ClaudeCode, &user.places, Path::new("/new/af-mcp")).copy;
            assert_eq!(replaced(&user, &[fault]), Err(Refused::Lost), "{old}");
            let said = std::fs::read_to_string(user.root.join("command-lines"))
                .unwrap_or_else(|e| panic!("{e}"));
            assert!(
                said.contains("remove") && !said.contains("s3cret"),
                "{said}"
            );
            // Whole, where the user was told it would be.
            let kept =
                std::fs::read_to_string(copy.unwrap_or_default()).unwrap_or_else(|e| panic!("{e}"));
            let kept: Value = serde_json::from_str(&kept).unwrap_or_else(|e| panic!("{e}"));
            assert_eq!(kept, json!({ "mcpServers": { NAME: old } }));
        }
    }
}

/// An entry that starts `/new/af-mcp`, with a key or as Claude Code writes
/// one of ours.
fn ours(env: &Value) -> Value {
    json!({ "mcpServers": { NAME: {
        "type": "stdio", "command": "/new/af-mcp", "args": [], "env": env
    } } })
}

fn disconnected(user: &User) -> Result<(), Refused> {
    let new = Path::new("/new/af-mcp");
    let seen = look(Tool::ClaudeCode, &user.places, new).entry;
    disconnect(Tool::ClaudeCode, &user.places, new, seen.as_deref()).map(|_| ())
}

/// Its commands ran and the settings do not read: neither done nor not done
/// is said, nothing more is run, and the copy stays.
fn says_when_the_settings_do_not_read_afterwards() {
    let with_key = json!({ NAME: {"command": "old", "env": {"KEY": "s3cret"}} });
    for old in [with_key, old_server()] {
        let user = User::new("unread", &json!({ "mcpServers": old }));
        let came = replaced(&user, &["unreadable-after-add"]);
        assert_eq!(came, Err(Refused::Unread { kept: true }), "{old}");
        assert_eq!(copies(&user), 1);
        let said = std::fs::read_to_string(user.root.join("command-lines"))
            .unwrap_or_else(|e| panic!("{e}"));
        assert!(!said.contains("add-json"), "{said}");
    }
    // Nothing was there: there is no copy to point to.
    let user = User::new("unread-new", &json!({}));
    let came = replaced(&user, &["unreadable-after-add"]);
    assert_eq!(came, Err(Refused::Unread { kept: false }));
    // Disconnecting, with a copy and without.
    for (env, kept) in [(json!({"KEY": "s3cret"}), true), (json!({}), false)] {
        let user = User::new("unread-gone", &ours(&env));
        std::fs::write(user.root.join("unreadable-after-remove"), "")
            .unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(disconnected(&user), Err(Refused::Unread { kept }));
        assert_eq!(copies(&user), usize::from(kept));
    }
}

/// Disconnecting adds nothing: it never says that the new server could not
/// be added, and another program's entry is left as it is.
fn says_when_another_server_is_there_after_disconnecting() {
    for env in [json!({"KEY": "s3cret"}), json!({})] {
        let user = User::new("other", &ours(&env));
        std::fs::write(user.root.join("other-after-remove"), "").unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(disconnected(&user), Err(Refused::NotKept), "{env}");
        assert_eq!(user.servers(), json!({ NAME: {"command": "another"} }));
    }
}
