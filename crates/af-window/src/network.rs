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
/// background requests. The next resolves every host but those Tauri serves
/// to nothing, which also stops the DNS probe and whatever a later runtime
/// adds. The next keeps WebRTC from sending to another computer over UDP,
/// which asks no resolver, and for which WebView2 has no Content Security
/// Policy; over TCP it asks the resolver. `WebRtcHideLocalIpsWithMdns` among
/// the features disabled stops the questions WebRTC otherwise sends on the
/// local network. The last leaves out a proxy the system is set to, which one
/// with a name in `.localhost` would otherwise be asked for any host.
pub const WEBVIEW_ARGUMENTS: &str = "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection,WebRtcHideLocalIpsWithMdns \
     --disable-background-networking \
     --disable-component-update \
     --host-resolver-rules=\"MAP * ~NOTFOUND, EXCLUDE *.localhost\" \
     --webrtc-ip-handling-policy=disable_non_proxied_udp \
     --no-proxy-server";

/// The folder of WebView2's profile, in the application's own local data
/// folder, for a webview started with [`WEBVIEW_ARGUMENTS`].
///
/// WebView2 refuses a second webview on a profile in use with other
/// arguments, and the application then does not start. So these arguments
/// have a folder of their own, beside those of earlier releases
/// ([`EARLIER`]). Other arguments need another folder, with this one's
/// settings carried over.
pub const PROFILE: &str = "webview-2";

/// The profile folders of earlier arguments, the latest first: that of
/// releases up to 0.7.0, and the one WebView2 makes when it is given none, a
/// development build's and that of releases up to 0.4.0-alpha.1.
const EARLIER: [&str; 2] = ["webview-1", ""];

/// Where a profile keeps localStorage, which holds the interface's settings:
/// the panels, the reviewer's name, the agents always allowed.
const SETTINGS: [&str; 4] = ["EBWebView", "Default", "Local Storage", "leveldb"];

/// The profile's folder in `local_data`, the application's local data
/// folder, with the settings of the latest earlier profile copied into it the
/// first time. Settings that cannot be copied are left behind: the interface then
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
    let earlier = EARLIER
        .iter()
        .map(|folder| within(&local_data.join(folder)))
        .find(|settings| settings.exists());
    if !to.exists()
        && let Some(from) = earlier
        && let Some(beside) = to.parent()
    {
        // Half a database is worse than none, so it gets its name when whole.
        // The process's own number: another may be started at the same time.
        let part = beside.join(format!("leveldb.part-{}", std::process::id()));
        if copy_files(&from, &part)
            .and_then(|()| std::fs::rename(&part, &to))
            .is_err()
        {
            let _ = std::fs::remove_dir_all(&part);
        }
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
                "webview-2",
                "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection,WebRtcHideLocalIpsWithMdns --disable-background-networking --disable-component-update --host-resolver-rules=\"MAP * ~NOTFOUND, EXCLUDE *.localhost\" --webrtc-ip-handling-policy=disable_non_proxied_udp --no-proxy-server"
            ),
            "WebView2 refuses a profile in use with other arguments: new arguments need a new PROFILE, and the one before it first in EARLIER"
        );
    }

    #[test]
    fn the_latest_earlier_profile_is_the_one_carried_over() {
        let folder = scratch("latest");
        for (earlier, said) in [("", "oldest"), ("webview-1", "latest")] {
            let settings = settings(&folder.join(earlier));
            std::fs::create_dir_all(&settings).expect("setup: an earlier profile");
            std::fs::write(settings.join("000003.log"), said).expect("setup: its settings");
        }

        let carried = settings(&profile(&folder)).join("000003.log");
        assert_eq!(
            std::fs::read_to_string(carried).ok().as_deref(),
            Some("latest")
        );
        let _ = std::fs::remove_dir_all(&folder);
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
        assert_eq!(
            std::fs::read_dir(carried.parent().expect("a folder"))
                .expect("the settings' folder")
                .count(),
            1,
            "nothing is left of the copy being made"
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
