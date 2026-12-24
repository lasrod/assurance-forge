//! The main window's webview stays on the application's own page (#1081,
//! CS11 of `docs/roadmap/clickable-solutions.md`; the threat model's NB6).
//!
//! The page leaves the application only through the shell: a web address
//! out of the case by `open_address`, which opens only one the case holds,
//! and one of the product's own links by `open_product_address`, which
//! opens only one of a fixed list (`address::product`). A link, a form or a
//! script that tries to take the webview anywhere else is refused here: a
//! navigation that is not to the page's own origin, and every new window
//! (`target="_blank"`, `window.open`, a shifted or middle click). The
//! address refused is not handed to the system's browser either, which
//! would let the page open what the shell's two rules refuse; it is logged
//! on standard error, by its scheme and host, for a developer to see.

use tauri::Url;

/// The address of the application's own page: the development server in a
/// build that loads it (`development`, the configuration's `devUrl`), else
/// the protocol Tauri serves the embedded interface on, as Tauri's own
/// `get_app_url` makes it: `http://tauri.localhost` on Windows (`https`
/// when the window asks for it), `tauri://localhost` elsewhere.
pub fn own_page(development: Option<&Url>, https: bool) -> Option<Url> {
    if let Some(url) = development {
        return Some(url.clone());
    }
    let embedded = if cfg!(any(windows, target_os = "android")) {
        if https {
            "https://tauri.localhost/"
        } else {
            "http://tauri.localhost/"
        }
    } else {
        "tauri://localhost/"
    };
    Url::parse(embedded).ok()
}

/// Whether the webview may go to `url`: only to the scheme, host and port
/// of `own`, the application's own page. Any path there is allowed: the
/// embedded interface serves nothing else, and in a development build the
/// development server's origin is trusted whole (Vite's `/@fs/` among it). `tauri://localhost` has an opaque
/// origin, which equals nothing, so the three are compared, not origins.
pub fn allowed(url: &Url, own: &Url) -> bool {
    url.host_str().is_some()
        && url.scheme() == own.scheme()
        && url.host_str() == own.host_str()
        && url.port_or_known_default() == own.port_or_known_default()
}

/// The line logged for a refusal by `program`: what was refused (`navigation`,
/// `window`) and where to, by scheme and host alone; the rest of an
/// address may be the user's.
pub fn refused_line(program: &str, what: &str, url: &Url) -> String {
    format!(
        "{program} {what}-refused scheme={} host={}",
        url.scheme(),
        url.host_str().unwrap_or("")
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn url(text: &str) -> Url {
        Url::parse(text).unwrap_or_else(|error| panic!("{text}: {error}"))
    }

    #[test]
    fn the_development_server_is_the_page_in_a_build_that_loads_it() {
        let development = url("http://localhost:5183");
        assert_eq!(own_page(Some(&development), false), Some(development));
    }

    #[test]
    fn the_embedded_interface_is_served_on_tauris_protocol() {
        let (plain, secure) = (own_page(None, false), own_page(None, true));
        if cfg!(windows) {
            assert_eq!(plain, Some(url("http://tauri.localhost/")));
            assert_eq!(secure, Some(url("https://tauri.localhost/")));
        } else {
            assert_eq!(plain, Some(url("tauri://localhost/")));
            assert_eq!(secure, Some(url("tauri://localhost/")));
        }
    }

    #[test]
    fn the_page_may_go_anywhere_on_its_own_origin() {
        for (own, to) in [
            ("http://localhost:5183/", "http://localhost:5183/"),
            (
                "http://localhost:5183/",
                "http://localhost:5183/?sample=sacm_example_core_argument.sacm.xmi",
            ),
            (
                "http://localhost:5183/",
                "http://localhost:5183/index.html#x",
            ),
            ("http://tauri.localhost/", "http://tauri.localhost/"),
            (
                "http://tauri.localhost/",
                "http://tauri.localhost:80/index.html",
            ),
            ("https://tauri.localhost/", "https://tauri.localhost/a"),
            ("tauri://localhost/", "tauri://localhost/"),
            ("tauri://localhost/", "tauri://localhost/index.html"),
        ] {
            assert!(allowed(&url(to), &url(own)), "{own} to {to}");
        }
    }

    #[test]
    fn the_page_may_not_go_anywhere_else() {
        for own in [
            "http://localhost:5183/",
            "http://tauri.localhost/",
            "tauri://localhost/",
        ] {
            for to in [
                // The web.
                "https://example.org/",
                "http://example.org/",
                "https://creativecommons.org/licenses/by/4.0/",
                // Another port, scheme or host of this machine.
                "http://localhost:5184/",
                "http://localhost/",
                "https://localhost:5183/",
                "http://127.0.0.1:5183/",
                "https://tauri.localhost/",
                "http://ipc.localhost/",
                "tauri://tauri.localhost/",
                "http://tauri.localhost.example.org/",
                // What is not a page served at all.
                "file:///C:/Windows/System32/calc.exe",
                "file:///etc/passwd",
                "data:text/html,<script>alert(1)</script>",
                "javascript:alert(1)",
                "about:blank",
                "blob:http://localhost:5183/0d3f",
                "search-ms:query=x",
                "ms-msdt:/id",
                "mailto:someone@example.org",
            ] {
                assert!(!allowed(&url(to), &url(own)), "{own} to {to}");
            }
        }
    }

    #[test]
    fn a_refusal_is_logged_by_scheme_and_host_alone() {
        assert_eq!(
            refused_line(
                "af-desktop",
                "navigation",
                &url("https://example.org/private/path?q=1")
            ),
            "af-desktop navigation-refused scheme=https host=example.org"
        );
        assert_eq!(
            refused_line("af-desktop", "window", &url("javascript:alert(1)")),
            "af-desktop window-refused scheme=javascript host="
        );
    }
}
