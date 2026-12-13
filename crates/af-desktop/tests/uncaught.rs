//! A panic outside the commands' and the link's catch, as in an `async`
//! command on Tauri's runtime, is written to the security event log too
//! (V16.3.4, #920). A test binary of its own: the panic hook is the
//! process's.

use af_desktop::security_log::{self, SecurityLog};

#[test]
fn a_panic_outside_the_commands_catch_leaves_one_entry_in_the_security_log() {
    let dir = std::env::temp_dir().join(format!("af-desktop-log-uncaught-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let log = SecurityLog::default();
    log.keep_in(dir.clone());
    log.hear_uncaught_panics();
    let ended = std::thread::spawn(|| panic!("an async command that fails")).join();
    assert!(ended.is_err());
    let text = std::fs::read_to_string(dir.join(security_log::FILE)).unwrap_or_default();
    let _ = std::fs::remove_dir_all(&dir);
    let lines: Vec<serde_json::Value> = text
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    assert_eq!(lines.len(), 1, "{text}");
    let entry = &lines[0];
    assert_eq!(entry["code"], security_log::codes::PANICKED);
    assert_eq!(entry["panic"], "an async command that fails");
    assert!(entry.get("command").is_none(), "{entry}");
    assert!(
        entry["at"]
            .as_str()
            .is_some_and(|at| at.contains("uncaught.rs:")),
        "{entry}"
    );
}
