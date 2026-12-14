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

/// What the webview of a release build is started with on Windows.
///
/// The first argument is what wry passes when it is given none: passing any
/// takes its place, so it is kept. The next two stop the browser's own
/// background requests. The last resolves every host but those Tauri serves
/// to nothing, which also stops the DNS probe and whatever a later runtime
/// adds.
pub const WEBVIEW_ARGUMENTS: &str = "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection \
     --disable-background-networking \
     --disable-component-update \
     --host-resolver-rules=\"MAP * ~NOTFOUND, EXCLUDE *.localhost\"";
