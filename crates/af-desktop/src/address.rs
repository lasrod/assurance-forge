//! Opening a web address in the system's browser (#1038, CS9 of
//! `docs/roadmap/clickable-solutions.md`; TM2 and the threat model's row
//! "The page asks the shell to open an address").
//!
//! The page asks with the address its rule found and DATUM's `externalHref`
//! read. The shell trusts none of it: it opens an address only when the
//! WHATWG parser reads it as an `http` or `https` address written exactly
//! as the parser writes it, up to the escape of a character RFC 3986 allows
//! nowhere, which the webview's parser may make where the url crate does
//! not (#1086; so the address the page showed is the one that opens), and when the open case holds it, in a location or in a drawn
//! name or statement. Nothing but a web address reaches the system's
//! opener: no path, no file, no other scheme (`search-ms:`, `ms-msdt:`,
//! `file:`), which on Windows could run something.
//!
//! What this does not stop: the page also edits the case, so a script in it
//! could write an address into the case, open it, and undo the edit (NB5,
//! #1741). That no script gets into the page is what keeps that away.
//!
//! The product's own addresses are the exact ones the application ships
//! with ([`checked_product`]).

use af_api::Core;
use std::collections::BTreeSet;

/// The address is not an `http` or `https` address as the parser writes it.
pub const REFUSED: &str = "address-refused";
/// The open case holds no such address, or nothing is open.
pub const NOT_HELD: &str = "address-not-held";
/// The system has no program that opens it, or did not start one.
pub const UNOPENED: &str = "address-unopened";

/// The variable a test names a file in, to which each address is written
/// in place of opening it: read only in a build for the tests (TM3).
pub const OPENED_VARIABLE: &str = "ASSURANCE_FORGE_OPENED_ADDRESSES";

/// `address` if the shell may open it: an `http` or `https` address, as
/// the parser writes it, that the case open in `core` holds. Otherwise the
/// code of the refusal.
///
/// The page's parser is the webview's (Chromium's in WebView2, WebKit's on
/// macOS and Linux), which may percent-encode a character RFC 3986 allows
/// nowhere where the url crate keeps it (`|` in a path, #1086): such an
/// escape is the same address ([`af_weblink::same_address`]). What opens is
/// the parser's writing of the page's address: the address the page showed.
pub fn checked(core: &Core, address: &str) -> Result<String, &'static str> {
    let href = af_weblink::href(address).ok_or(REFUSED)?;
    if !af_weblink::same_address(&href, address) {
        return Err(REFUSED);
    }
    let held = core.addresses();
    if !af_weblink::addresses(held.iter().map(String::as_str))
        .iter()
        .any(|held| af_weblink::same_address(held, &href))
    {
        return Err(NOT_HELD);
    }
    Ok(href)
}

/// The application's source, which Help ▸ About links to (#1453, MB7).
pub const SOURCE: &str = "https://github.com/lasrod/assurance-forge";

/// The product's own addresses, which the interface links to apart from a
/// case (#1081, CS12): the SCCG catalogue's licence and the application's
/// source. A fixed list, built into the application: the page cannot add
/// to it.
pub fn product() -> Vec<String> {
    let mut addresses: Vec<String> = af_sccg::built_in()
        .map(|catalogue| vec![catalogue.document.license.url.clone()])
        .unwrap_or_default();
    addresses.push(SOURCE.to_owned());
    addresses
}

/// The repositories whose issues What's New links to (#1577).
const ISSUES: [&str; 2] = [
    "https://github.com/lasrod/assurance-forge/issues/",
    "https://github.com/lasrod/datum-ui/issues/",
];

/// The interface's file that holds the changelog, made with it
/// (`ui/vite.config.ts`).
pub const CHANGELOG: &str = "changelog.json";

/// The links of the changelog in Help ▸ What's New… (#1577), read from the
/// interface built into `app`, which the page cannot change: the very file
/// the page draws. A development build reads it from `ui/dist`, which may
/// be older than the page: then only the links `ui/dist` holds open.
pub fn changelog_links<R: tauri::Runtime>(app: &tauri::AppHandle<R>) -> BTreeSet<String> {
    app.asset_resolver()
        .get(CHANGELOG.to_owned())
        .map(|asset| links_of(&asset.bytes))
        .unwrap_or_default()
}

/// Every `href` of `changelog`, the text of [`CHANGELOG`], that has the
/// shape of its links; none where it does not read.
pub fn links_of(changelog: &[u8]) -> BTreeSet<String> {
    fn gather(value: &serde_json::Value, links: &mut BTreeSet<String>) {
        match value {
            serde_json::Value::Array(values) => {
                values.iter().for_each(|value| gather(value, links));
            }
            serde_json::Value::Object(values) => {
                for (key, value) in values {
                    match value.as_str() {
                        Some(href) if key == "href" && of_the_changelog(href) => {
                            links.insert(href.to_owned());
                        }
                        _ => gather(value, links),
                    }
                }
            }
            _ => {}
        }
    }
    let mut links = BTreeSet::new();
    if let Ok(value) = serde_json::from_slice(changelog) {
        gather(&value, &mut links);
    }
    links
}

/// Whether `href` has the shape of a link of the changelog: an issue by its
/// number, or a page of `docs/` at a commit, never `/issues/new?body=…`.
/// Not enough to open it: a number, a commit and a path can spell a case's
/// text (#1741).
fn of_the_changelog(href: &str) -> bool {
    let issue = |number: &str| {
        (1..=7).contains(&number.len()) && number.bytes().all(|byte| byte.is_ascii_digit())
    };
    if ISSUES
        .iter()
        .any(|issues| href.strip_prefix(issues).is_some_and(issue))
    {
        return true;
    }
    let name = |part: &str| {
        !part.is_empty()
            && part
                .bytes()
                .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
    };
    let page = |path: &str| {
        path.strip_suffix(".md")
            .is_some_and(|path| path.split('/').all(name))
    };
    href.strip_prefix(SOURCE)
        .and_then(|rest| rest.strip_prefix("/blob/"))
        .and_then(|rest| rest.split_once("/docs/"))
        .is_some_and(|(commit, path)| {
            commit.len() == 40
                && commit
                    .bytes()
                    .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
                && page(path)
        })
}

/// `address` if the shell may open it as one of the product's own: an
/// `http` or `https` address, as the parser writes it, on [`product`]'s
/// list or one of `changelog`, the links of the changelog the application
/// ships with ([`changelog_links`]). Otherwise [`REFUSED`]: not an address
/// the case holds, which only [`checked`] opens.
pub fn checked_product(
    address: &str,
    changelog: &BTreeSet<String>,
) -> Result<String, &'static str> {
    let href = af_weblink::href(address).ok_or(REFUSED)?;
    if href != address || !(product().contains(&href) || changelog.contains(&href)) {
        return Err(REFUSED);
    }
    Ok(href)
}

/// Hands `href`, checked, to the system's opener, on a thread of its own,
/// as `open_agent_file` does: the browser may take a while to come up, and
/// an answer not given in three seconds is taken as opened. A build for
/// the tests with [`OPENED_VARIABLE`] set writes it to that file instead.
pub fn open(href: String) -> Result<(), &'static str> {
    if let Some(file) = af_link::test_variable(OPENED_VARIABLE) {
        use std::io::Write as _;
        return std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(file)
            .and_then(|mut file| writeln!(file, "{href}"))
            .map_err(|_| UNOPENED);
    }
    let (answer, answered) = std::sync::mpsc::channel();
    std::thread::Builder::new()
        .name("open-address".to_owned())
        .spawn(move || {
            let opened = if cfg!(target_os = "macos") {
                open::that(&href)
            } else {
                open::that_detached(&href)
            };
            let _ = answer.send(opened.is_ok());
        })
        .map_err(|_| UNOPENED)?;
    match answered.recv_timeout(std::time::Duration::from_secs(3)) {
        Ok(true) | Err(std::sync::mpsc::RecvTimeoutError::Timeout) => Ok(()),
        Ok(false) | Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => Err(UNOPENED),
    }
}
