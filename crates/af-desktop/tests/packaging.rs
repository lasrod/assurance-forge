//! The packages' file associations: the Windows installer hooks (#824),
//! wired into the packages' configuration and naming the association
//! tauri.conf.json declares, so a renamed association does not leave the
//! hooks working on a value that is no longer written; and the Linux
//! desktop entry and MIME type (#793), naming the same association.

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

/// The .deb's and the rpm's association (#793): the desktop entry passes
/// the file on and names the types the bundler gives it, and the MIME type
/// they install is tauri.conf.json's, for its extension alone.
#[test]
fn the_linux_desktop_entry_and_mime_type_name_the_sacm_association() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let packages = read_json(&dir.join("packaging/packages.conf.json"));
    let deb = &packages["bundle"]["linux"]["deb"];
    // An rpm (`--bundles rpm`) gets the same entry and type.
    let rpm = &packages["bundle"]["linux"]["rpm"];
    assert_eq!(rpm["desktopTemplate"], deb["desktopTemplate"]);
    assert_eq!(rpm["files"], deb["files"]);
    let template = deb["desktopTemplate"]
        .as_str()
        .expect("packages.conf.json names no desktop template for the .deb");
    let template = std::fs::read_to_string(dir.join(template))
        .unwrap_or_else(|error| panic!("{template}: {error}"));
    let lines: Vec<&str> = template.lines().collect();
    // One file at a time, as `af-desktop FILE` opens one.
    assert!(lines.contains(&"Exec={{exec}} %f"), "{template}");
    // The types come from tauri.conf.json, not written here.
    assert!(lines.contains(&"MimeType={{mime_type}};"), "{template}");

    let files = deb["files"]
        .as_object()
        .expect("packages.conf.json installs no files with the .deb");
    let mime = files
        .get("/usr/share/mime/packages/assurance-forge.xml")
        .and_then(serde_json::Value::as_str)
        .expect("the .deb installs no MIME type for .sacm");
    let mime =
        std::fs::read_to_string(dir.join(mime)).unwrap_or_else(|error| panic!("{mime}: {error}"));

    let tauri = read_json(&dir.join("tauri.conf.json"));
    let association = &tauri["bundle"]["fileAssociations"][0];
    let mime_type = association["mimeType"]
        .as_str()
        .expect("the association names no MIME type");
    assert_eq!(association["ext"], serde_json::json!(["sacm"]));
    // One type, with one glob: the association's.
    assert_eq!(mime.matches("<mime-type ").count(), 1, "{mime}");
    assert!(
        mime.contains(&format!("<mime-type type=\"{mime_type}\">")),
        "{mime}"
    );
    assert_eq!(mime.matches("<glob ").count(), 1, "{mime}");
    assert!(mime.contains("<glob pattern=\"*.sacm\"/>"), "{mime}");
    assert!(
        mime.contains("<sub-class-of type=\"application/xml\"/>"),
        "{mime}"
    );
}

/// A PNG's width and height, from its header.
fn png_size(bytes: &[u8]) -> (u32, u32) {
    assert_eq!(&bytes[..8], b"\x89PNG\r\n\x1a\n", "not a PNG");
    assert_eq!(&bytes[12..16], b"IHDR", "a PNG with no header first");
    let word = |at: usize| u32::from_be_bytes(bytes[at..at + 4].try_into().expect("four bytes"));
    (word(16), word(20))
}

/// The icons the bundler takes (#563): each one there, every PNG square (the
/// AppImage's bundler stops without a square one), the largest first, as
/// Tauri makes the first PNG the window's icon on Linux and macOS, and an
/// .ico for Windows and an .icns for macOS. They are made from the brand
/// mark by `pnpm --dir ui icons` (assets/brand/BRAND.md).
#[test]
fn the_icons_are_there_and_square() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let tauri = read_json(&dir.join("tauri.conf.json"));
    let icons: Vec<&str> = tauri["bundle"]["icon"]
        .as_array()
        .expect("tauri.conf.json names no icons")
        .iter()
        .map(|icon| icon.as_str().expect("an icon's path"))
        .collect();
    let mut sides = Vec::new();
    for icon in &icons {
        let bytes = std::fs::read(dir.join(icon)).unwrap_or_else(|error| panic!("{icon}: {error}"));
        if icon.ends_with(".png") {
            let (width, height) = png_size(&bytes);
            assert_eq!(width, height, "{icon} is {width} by {height}, not square");
            sides.push(width);
        } else if icon.ends_with(".ico") {
            assert_eq!(&bytes[..4], b"\0\0\x01\0", "{icon} is not an .ico");
        } else if icon.ends_with(".icns") {
            assert_eq!(&bytes[..4], b"icns", "{icon} is not an .icns");
        } else {
            panic!("{icon}: an icon the bundler takes is a .png, an .ico or an .icns");
        }
    }
    assert!(
        icons.iter().any(|icon| icon.ends_with(".ico")),
        "no .ico for Windows"
    );
    assert!(
        icons.iter().any(|icon| icon.ends_with(".icns")),
        "no .icns for macOS"
    );
    assert_eq!(
        sides.first(),
        sides.iter().max(),
        "the first PNG, the window's icon, is not the largest"
    );
    assert!(sides.first() >= Some(&512), "no PNG of 512 px or more");
}
