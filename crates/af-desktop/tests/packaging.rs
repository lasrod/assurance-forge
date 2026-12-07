//! The Windows package's installer hooks (#824): wired into the packages'
//! configuration, and naming the association tauri.conf.json declares, so
//! a renamed association does not leave the hooks working on a value that
//! is no longer written.

use std::path::Path;

fn read_json(path: &Path) -> serde_json::Value {
    let text =
        std::fs::read_to_string(path).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
    serde_json::from_str(&text).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

#[test]
fn the_nsis_hooks_are_wired_and_name_the_sacm_association() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let packages = read_json(&dir.join("packaging/packages.conf.json"));
    let hooks = packages["bundle"]["windows"]["nsis"]["installerHooks"]
        .as_str()
        .expect("packages.conf.json names no NSIS installerHooks");
    // The bundler reads the path from the folder of tauri.conf.json.
    let hooks =
        std::fs::read_to_string(dir.join(hooks)).unwrap_or_else(|error| panic!("{hooks}: {error}"));
    for hook in [
        "NSIS_HOOK_PREINSTALL",
        "NSIS_HOOK_POSTINSTALL",
        "NSIS_HOOK_PREUNINSTALL",
        "NSIS_HOOK_POSTUNINSTALL",
    ] {
        assert!(
            hooks.contains(&format!("!macro {hook}\n"))
                || hooks.contains(&format!("!macro {hook}\r\n")),
            "the hooks file defines no {hook}"
        );
    }

    let tauri = read_json(&dir.join("tauri.conf.json"));
    let associations = tauri["bundle"]["fileAssociations"]
        .as_array()
        .expect("tauri.conf.json declares no file associations");
    assert_eq!(associations.len(), 1, "the hooks handle one association");
    let name = associations[0]["name"]
        .as_str()
        .expect("an association's name");
    let extensions: Vec<&str> = associations[0]["ext"]
        .as_array()
        .expect("an association's extensions")
        .iter()
        .map(|ext| ext.as_str().expect("an extension"))
        .collect();
    assert_eq!(extensions, ["sacm"], "the hooks handle .sacm alone");
    assert!(
        hooks.contains(&format!("!define AF_SACM_CLASS \"{name}\"")),
        "the hooks do not name the association {name:?}"
    );
    assert!(
        hooks.contains(&format!("!define AF_SACM_BACKUP \"{name}_backup\"")),
        "the hooks do not name the backup value {name:?}_backup"
    );
    assert!(hooks.contains("!define AF_SACM_KEY \"Software\\Classes\\.sacm\""));
}
