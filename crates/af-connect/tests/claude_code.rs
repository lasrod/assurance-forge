//! Claude Code is connected by its own command, which this test's own
//! program stands in for: started as `claude`, it changes a settings file
//! made up here as `claude mcp` does, and refuses as it does.

use af_connect::{Places, Refusal, Refused, State, Tool, connect, disconnect, look};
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
    stops_where_the_settings_say_it_must();
    sets_up_where_there_is_no_file_yet();
    puts_no_key_on_a_command_line();
    names_the_copy_really_made();
    carries_no_part_of_arguments_that_are_not_all_text();
    disconnects_or_says_what_is_there();
    tells_of_a_copy_that_could_not_be_deleted();
    takes_the_new_one_from_whoever_wrote_it();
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
    if std::fs::write("command-lines", format!("{said}{}\n", json!(words))).is_err() {
        return 1;
    }
    let servers = &mut settings["mcpServers"];
    if servers.is_null() {
        *servers = json!({});
    }
    if Path::new("copy-held").exists() {
        // No file to delete any more, but a folder.
        let copy = ".claude.json.before-assurance-forge-1";
        if std::fs::remove_file(copy).is_ok() && std::fs::create_dir(copy).is_err() {
            return 1;
        }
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
            // As Claude Code 2.1.322 does.
            if servers[*name]["args"].is_null() {
                servers[*name]["args"] = json!([]);
            }
            true
        }
        ["remove", ..] if Path::new("remove-fails").exists() => false,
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
    if done && after("wanted-after") {
        settings["mcpServers"][NAME] = json!({"command": "/new/af-mcp"});
    }
    if done && after("changed-after") {
        settings["mcpServers"][NAME]["env"] = json!({"KEY": "new"});
    }
    if done && after("malformed-after") {
        settings["mcpServers"][NAME]["args"] = json!(["--allow", null]);
    }
    let text = if after("unreadable-after") {
        "{".to_owned()
    } else if after("empty-after") || after("missing-after") {
        String::new()
    } else {
        settings.to_string()
    };
    if !done || std::fs::write(file, text).is_err() {
        return 1;
    }
    if after("missing-after") && std::fs::remove_file(".claude.json").is_err() {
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
    let seen = look(Tool::ClaudeCode, &user.places, old);
    let done = connect(Tool::ClaudeCode, &user.places, old, seen.entry.as_deref())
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

/// The commands run, in order: each its arguments, the entry of `add-json`
/// read.
fn ran(user: &User) -> Vec<Value> {
    std::fs::read_to_string(user.root.join("command-lines"))
        .unwrap_or_default()
        .lines()
        .map(|line| {
            let mut words: Value = serde_json::from_str(line).unwrap_or_else(|e| panic!("{e}"));
            if words[0] == "add-json" {
                let entry = words[4].as_str().map(serde_json::from_str);
                words[4] = entry.and_then(Result::ok).unwrap_or_default();
            }
            words
        })
        .collect()
}

/// The first `n` commands of a replacement that puts back `old`'s entry.
fn first(n: usize, old: &Value) -> Vec<Value> {
    let mut commands = vec![
        json!(["remove", "-s", "user", NAME]),
        json!(["add", "-s", "user", NAME, "--", "/new/af-mcp"]),
        json!(["add-json", "-s", "user", NAME, old[NAME]]),
    ];
    commands.truncate(n);
    commands
}

/// The `n`th copy made beside the settings.
fn copy_of(user: &User, n: u32) -> PathBuf {
    user.root
        .join(format!(".claude.json.before-assurance-forge-{n}"))
}

/// That the copy `refused` names holds `old`, and is the only one.
fn holds_the_old_one(user: &User, refused: &Refused, old: &Value) {
    let copy = refused.copy().unwrap_or_else(|| panic!("{refused:?}"));
    let kept = std::fs::read_to_string(copy).unwrap_or_else(|e| panic!("{e}"));
    let kept: Value = serde_json::from_str(&kept).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(kept, json!({ "mcpServers": old }));
    assert_eq!(copies(user), 1);
}

fn puts_the_old_server_back() {
    let bare = json!({ NAME: {"command": "old"} });
    for (faults, commands) in [
        (&["add-fails"][..], 3),
        (&["add-does-nothing"], 3),
        (&["remove-says-no", "add-fails"], 3),
        // It is there still: nothing is added over it.
        (&["remove-fails"], 1),
    ] {
        let user = User::new("back", &json!({ "mcpServers": old_server() }));
        assert_eq!(replaced(&user, faults), Err(Refused::Command), "{faults:?}");
        assert_eq!(user.servers(), old_server(), "{faults:?}");
        assert_eq!(copies(&user), 0, "{faults:?}");
        assert_eq!(ran(&user), first(commands, &old_server()), "{faults:?}");
        // What Claude Code adds to it is no other entry.
        let user = User::new("back-bare", &json!({ "mcpServers": bare }));
        assert_eq!(replaced(&user, faults), Err(Refused::Command), "{faults:?}");
        assert_eq!(user.servers()[NAME]["command"], "old");
        assert_eq!(copies(&user), 0, "{faults:?}");
        assert_eq!(ran(&user), first(commands, &bare), "{faults:?}");
    }
    // It took the entry out and answered that it did not: it is replaced.
    let user = User::new("says-no", &json!({ "mcpServers": old_server() }));
    assert_eq!(replaced(&user, &["remove-says-no"]), Ok(()));
    assert_eq!(ran(&user), first(2, &Value::Null));
}

/// After each command the settings are read, and the next runs only where
/// no entry is there: what does not read, and another's entry, are left.
fn stops_where_the_settings_say_it_must() {
    let another = json!({ NAME: {"command": "another"} });
    let with_key = |command: &str, args: Value| json!({ NAME: {"type": "stdio", "command": command, "args": args, "env": {"KEY": "new"}} });
    let old_changed = with_key("old", json!(["-x"]));
    let new_changed = with_key("/new/af-mcp", json!([]));
    let malformed = json!({ NAME: {
        "type": "stdio", "command": "/new/af-mcp", "args": ["--allow", null], "env": {}
    } });
    type Came = fn(Option<PathBuf>) -> Refused;
    let lost: Came = |copy| Refused::Lost(copy.unwrap_or_default());
    let (unread, other): (Came, Came) = (Refused::Unread, Refused::Other);
    // The faults, how many commands were run, what came of it, and the
    // servers then: none where they do not read.
    for (faults, commands, came, servers) in [
        (&["unreadable-after-remove"][..], 1, unread, None),
        (&["empty-after-remove"], 1, unread, None),
        (&["missing-after-remove"], 1, unread, None),
        (&["unreadable-after-add"], 2, unread, None),
        (&["empty-after-add"], 2, unread, None),
        (&["missing-after-add"], 2, unread, None),
        (&["add-fails", "unreadable-after-add-json"], 3, unread, None),
        (&["add-fails", "missing-after-add-json"], 3, unread, None),
        (&["other-after-remove"], 1, other, Some(&another)),
        (&["other-after-add"], 2, other, Some(&another)),
        // The new one with a key, or other arguments, is not the new one.
        (&["changed-after-add"], 2, other, Some(&new_changed)),
        (&["malformed-after-add"], 2, other, Some(&malformed)),
        (
            &["add-fails", "other-after-add-json"],
            3,
            other,
            Some(&another),
        ),
        // The old one with another key is not the old one.
        (
            &["add-fails", "changed-after-add-json"],
            3,
            other,
            Some(&old_changed),
        ),
        (&["add-fails", "add-json-fails"], 3, lost, Some(&json!({}))),
    ] {
        let user = User::new("stops", &json!({ "mcpServers": old_server() }));
        let came = came(Some(copy_of(&user, 1)));
        assert_eq!(
            replaced(&user, faults).err().as_ref(),
            Some(&came),
            "{faults:?}"
        );
        holds_the_old_one(&user, &came, &old_server());
        assert_eq!(ran(&user), first(commands, &old_server()), "{faults:?}");
        if let Some(servers) = servers {
            assert_eq!(&user.servers(), servers, "{faults:?}");
        }
    }
    // Nothing was there: there is no copy to point to.
    for (fault, came) in [
        ("add-fails", Refused::Command),
        ("unreadable-after-add", Refused::Unread(None)),
        ("empty-after-add", Refused::Unread(None)),
        ("missing-after-add", Refused::Unread(None)),
        ("other-after-add", Refused::Other(None)),
        ("changed-after-add", Refused::Other(None)),
        ("malformed-after-add", Refused::Other(None)),
    ] {
        let user = User::new("stops-new", &json!({}));
        assert_eq!(replaced(&user, &[fault]), Err(came), "{fault}");
        assert_eq!(ran(&user), first(2, &Value::Null)[1..], "{fault}");
        assert_eq!(copies(&user), 0, "{fault}");
    }
}

/// Claude Code that has written no settings yet, or an empty file.
fn sets_up_where_there_is_no_file_yet() {
    for (empty, fault, came) in [
        (false, None, Ok(())),
        (true, None, Ok(())),
        (false, Some("add-fails"), Err(Refused::Command)),
    ] {
        let user = User::new("first", &json!({}));
        let file = user.root.join(".claude.json");
        if empty {
            std::fs::write(file, "").unwrap_or_else(|e| panic!("{e}"));
        } else {
            std::fs::remove_file(file).unwrap_or_else(|e| panic!("{e}"));
        }
        assert_eq!(replaced(&user, fault.as_slice()), came);
        assert_eq!(ran(&user), first(2, &Value::Null)[1..]);
    }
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
        // A name can be a key too, and an empty field is a field.
        json!({"command": "old", "s3cret": null}),
        json!({"command": "old", "s3cret": {}}),
        json!({"command": "old", "headers": {}}),
        json!({"command": "old", "later": []}),
        json!({"command": "old", "type": null}),
        json!({"command": "old", "args": null}),
        json!({"command": "old", "env": null}),
    ] {
        for fault in ["add-fails", "add-does-nothing"] {
            let old = json!({ NAME: old });
            let user = User::new("key", &json!({ "mcpServers": old }));
            let refused = replaced(&user, &[fault]).err();
            assert_eq!(refused, Some(Refused::Lost(copy_of(&user, 1))), "{old}");
            holds_the_old_one(&user, &Refused::Lost(copy_of(&user, 1)), &old);
            assert_eq!(ran(&user), first(2, &old), "{old}");
        }
    }
}

/// The user is told of the copy there is, not of the one foreseen when they
/// were asked.
fn names_the_copy_really_made() {
    let old = json!({ NAME: {"command": "old", "env": {"KEY": "s3cret"}} });
    let user = User::new("copy", &json!({ "mcpServers": old }));
    std::fs::write(user.root.join("add-fails"), "").unwrap_or_else(|e| panic!("{e}"));
    let new = Path::new("/new/af-mcp");
    let seen = look(Tool::ClaudeCode, &user.places, new);
    assert_eq!(seen.copy.map(PathBuf::from), Some(copy_of(&user, 1)));
    std::fs::write(copy_of(&user, 1), "another's").unwrap_or_else(|e| panic!("{e}"));
    let refused = connect(Tool::ClaudeCode, &user.places, new, seen.entry.as_deref());
    let told = refused.map_err(Refusal::from).err();
    assert_eq!(
        serde_json::to_value(told).ok(),
        Some(json!({ "code": "agent-tool-lost", "copy": copy_of(&user, 2) }))
    );
    let text = |n| std::fs::read_to_string(copy_of(&user, n)).unwrap_or_else(|e| panic!("{e}"));
    let kept: Value = serde_json::from_str(&text(2)).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(kept, json!({ "mcpServers": old }));
    assert_eq!(text(1), "another's");
    assert_eq!(copies(&user), 2);
}

/// `--allow`, something else, `/` is not `--allow /`: none is carried over,
/// and the user is told that they go.
fn carries_no_part_of_arguments_that_are_not_all_text() {
    let old = json!({ NAME: {"command": "/old/af-mcp", "args": ["--allow", null, "/"]} });
    let user = User::new("args", &json!({ "mcpServers": old }));
    let seen = look(Tool::ClaudeCode, &user.places, Path::new("/new/af-mcp"));
    assert_eq!(
        (seen.runs.as_str(), seen.more),
        ("/new/af-mcp", vec!["args".to_owned()])
    );
    assert_eq!(replaced(&user, &[]), Ok(()));
    assert_eq!(user.servers()[NAME]["args"], json!([]));
    assert_eq!(copies(&user), 1);
}

/// #1764: nothing came of it, and the file that may hold a key is there
/// still.
fn tells_of_a_copy_that_could_not_be_deleted() {
    let user = User::new("held", &json!({ "mcpServers": old_server() }));
    let refused = replaced(&user, &["remove-fails", "copy-held"]).err();
    let told = refused.map(Refusal::from);
    assert_eq!(
        serde_json::to_value(told).ok(),
        Some(json!({ "code": "agent-tool-command", "copy": copy_of(&user, 1) }))
    );
    assert_eq!(user.servers(), old_server());
}

/// #1764: another session of the application connected it at that moment:
/// it is as the user asked, and not another's server.
fn takes_the_new_one_from_whoever_wrote_it() {
    let user = User::new("wanted", &json!({ "mcpServers": old_server() }));
    assert_eq!(replaced(&user, &["wanted-after-remove"]), Ok(()));
    assert_eq!(user.servers()[NAME]["command"], "/new/af-mcp");
    assert_eq!(ran(&user), first(1, &old_server()));
}

/// Disconnecting adds nothing: it never says that the new server could not
/// be added, and another program's entry is left as it is.
fn disconnects_or_says_what_is_there() {
    let new = Path::new("/new/af-mcp");
    for (env, kept) in [(json!({"KEY": "s3cret"}), true), (json!({}), false)] {
        // As Claude Code writes ours, with a key or without.
        let old =
            json!({ NAME: {"type": "stdio", "command": "/new/af-mcp", "args": [], "env": env} });
        type Came = fn(Option<PathBuf>) -> Refused;
        let cases: [(&str, Came); 5] = [
            ("unreadable-after-remove", Refused::Unread),
            ("empty-after-remove", Refused::Unread),
            ("missing-after-remove", Refused::Unread),
            ("other-after-remove", Refused::Other),
            ("remove-fails", |_| Refused::Command),
        ];
        for (fault, came) in cases {
            let user = User::new("gone", &json!({ "mcpServers": old }));
            std::fs::write(user.root.join(fault), "").unwrap_or_else(|e| panic!("{e}"));
            let seen = look(Tool::ClaudeCode, &user.places, new).entry;
            let refused = disconnect(Tool::ClaudeCode, &user.places, new, seen.as_deref()).err();
            let came = came(kept.then(|| copy_of(&user, 1)));
            assert_eq!(refused.as_ref(), Some(&came), "{fault}");
            assert_eq!(ran(&user), first(1, &old), "{fault}");
            if came.copy().is_some() {
                holds_the_old_one(&user, &came, &old);
            } else {
                assert_eq!(copies(&user), 0, "{fault}");
            }
            if fault == "other-after-remove" {
                assert_eq!(user.servers(), json!({ NAME: {"command": "another"} }));
            }
        }
    }
}
