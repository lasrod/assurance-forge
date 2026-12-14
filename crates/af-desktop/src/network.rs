//! The webview makes no connection beyond the user's computer (#1225).
//!
//! The application's own code opens none (RA1), but on Windows the webview
//! is Microsoft's WebView2, a whole browser, which by itself asks Edge's
//! configuration and update services at `config.edge.skype.com` and
//! `edge.microsoft.com`, and probes DNS over HTTPS at `dns.google`. Nothing
//! of a case is in those requests, but an organization that keeps its cases
//! on its own computers should see none. The embedded interface needs no
//! host: Tauri serves `tauri.localhost` and `ipc.localhost` itself.
//!
//! `packaging/network-check.mjs` runs a release build and fails when its
//! webview connects outside the computer, so a WebView2 that no longer
//! takes these arguments is seen. The runtime's own updates are the Edge
//! updater's, a service of the system, and go on as before.

use std::path::{Path, PathBuf};

/// What the webview of a release build is started with on Windows.
///
/// Passing any takes the place of what wry passes when it is given none. The
/// first argument is wry's and is kept; its autoplay policy is not, as the
/// interface plays nothing. The next two stop the browser's own
/// background requests. The last resolves every host but those Tauri serves
/// to nothing, which also stops the DNS probe and whatever a later runtime
/// adds.
pub const WEBVIEW_ARGUMENTS: &str = "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection \
     --disable-background-networking \
     --disable-component-update \
     --host-resolver-rules=\"MAP * ~NOTFOUND, EXCLUDE *.localhost\"";

/// The folder of WebView2's profile, in the application's own local data
/// folder, for a webview started with [`WEBVIEW_ARGUMENTS`].
///
/// WebView2 refuses a second webview on a profile in use with other
/// arguments, and the application then does not start. So these arguments
/// have a folder of their own, beside the one of a development build and of
/// releases up to 0.4.0-alpha.1 ([`EARLIER`]). Other arguments need another
/// folder, with this one's settings carried over.
pub const PROFILE: &str = "webview-1";

/// The profile folder WebView2 makes when it is given none.
const EARLIER: &str = "";

/// Where a profile keeps localStorage, which holds the interface's settings:
/// the panels, the reviewer's name, the agents always allowed.
const SETTINGS: [&str; 4] = ["EBWebView", "Default", "Local Storage", "leveldb"];

/// The profile's folder in `local_data`, the application's local data
/// folder, with the settings of the earlier profile copied into it the first
/// time. Settings that cannot be copied are left behind: the interface then
/// starts with its defaults.
pub fn profile(local_data: &Path) -> PathBuf {
    let profile = local_data.join(PROFILE);
    let within = |root: &Path| {
        SETTINGS
            .iter()
            .fold(root.to_owned(), |at, part| at.join(part))
    };
    // Not the profile's folder, which is made empty before WebView2 fills it.
    let to = within(&profile);
    if !to.exists() && copy_files(&within(&local_data.join(EARLIER)), &to).is_err() {
        // Half a database is worse than none.
        let _ = std::fs::remove_dir_all(&to);
    }
    profile
}

/// Copies the files in `from` to `to`, but for the lock of a database that
/// may be in use.
fn copy_files(from: &Path, to: &Path) -> std::io::Result<()> {
    let files = std::fs::read_dir(from)?;
    std::fs::create_dir_all(to)?;
    for file in files {
        let file = file?;
        if file.file_type()?.is_file() && file.file_name() != "LOCK" {
            std::fs::copy(file.path(), to.join(file.file_name()))?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A new folder under the system's temporary one.
    fn scratch(test: &str) -> PathBuf {
        let folder =
            std::env::temp_dir().join(format!("af-desktop-network-{test}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).expect("setup: a folder");
        folder
    }

    fn settings(root: &Path) -> PathBuf {
        root.join("EBWebView/Default/Local Storage/leveldb")
    }

    #[test]
    fn other_arguments_have_another_profile() {
        assert_eq!(
            (PROFILE, WEBVIEW_ARGUMENTS),
            (
                "webview-1",
                "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection --disable-background-networking --disable-component-update --host-resolver-rules=\"MAP * ~NOTFOUND, EXCLUDE *.localhost\""
            ),
            "WebView2 refuses a profile in use with other arguments: new arguments need a new PROFILE, and `profile` the one before it as EARLIER"
        );
    }

    #[test]
    fn the_settings_of_the_earlier_profile_are_carried_over_once() {
        let folder = scratch("carried");
        let earlier = settings(&folder);
        std::fs::create_dir_all(&earlier).expect("setup: the earlier profile");
        std::fs::write(earlier.join("000003.log"), "first").expect("setup: its settings");
        std::fs::write(earlier.join("LOCK"), "").expect("setup: its lock");

        std::fs::create_dir_all(folder.join(PROFILE)).expect("setup: the folder, empty");

        let made = profile(&folder);
        let carried = settings(&made);
        assert_eq!(made, folder.join(PROFILE));
        assert_eq!(
            std::fs::read_to_string(carried.join("000003.log"))
                .ok()
                .as_deref(),
            Some("first")
        );
        assert!(
            !carried.join("LOCK").exists(),
            "the lock is the running one's"
        );

        std::fs::write(earlier.join("000003.log"), "later").expect("setup: a later change");
        profile(&folder);
        assert_eq!(
            std::fs::read_to_string(carried.join("000003.log"))
                .ok()
                .as_deref(),
            Some("first"),
            "a profile in use is not written over"
        );
        let _ = std::fs::remove_dir_all(&folder);
    }

    #[test]
    fn with_no_earlier_profile_nothing_is_made() {
        let folder = scratch("none");
        let made = profile(&folder);
        assert!(!made.exists(), "WebView2 makes its own");
        let _ = std::fs::remove_dir_all(&folder);
    }
}
