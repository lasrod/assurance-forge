//! The shell opens a web address only when it may (#1038, CS9): an `http`
//! or `https` address as the parser writes it, that the open case holds.

use af_api::Core;
use af_desktop::address::{
    CHANGELOG, NOT_HELD, REFUSED, SOURCE, changelog_links, checked, checked_product, links_of,
    product,
};
use af_layout::Style;
use std::borrow::Cow;
use std::collections::BTreeSet;
use tauri::test::{MockRuntime, mock_builder, mock_context};
use tauri::utils::assets::{AssetKey, AssetsIter, CspHash};

fn opened() -> Core {
    let path = format!(
        "{}/../../testdata/sacm/links.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    let mut core = Core::without_fonts(Style::default(), "en");
    let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"));
    assert!(matches!(
        core.open(&bytes),
        af_api::contract::OpenResult::Opened { .. }
    ));
    core
}

#[test]
fn an_address_the_case_holds_opens() {
    let core = opened();
    for address in [
        // A location.
        "https://wiki.example.org/display/SAF/HIL-run-0412",
        // In a location's prose.
        "https://ex.org/r/0412/annex-b",
        // In a Goal's statement.
        "https://example.org/safety/plan",
        // A host that is not ASCII, as the parser writes it.
        "https://xn--r8jz45g.jp/%E5%A0%B1%E5%91%8A",
    ] {
        assert_eq!(checked(&core, address), Ok(address.to_owned()), "{address}");
    }
}

#[test]
fn an_address_the_case_does_not_hold_is_refused() {
    let core = opened();
    for address in [
        "https://evil.example/",
        "https://example.org/safety/plan2",
        "https://ex.org/r/0412/",
    ] {
        assert_eq!(checked(&core, address), Err(NOT_HELD), "{address}");
    }
    // Nothing open holds nothing.
    let empty = Core::without_fonts(Style::default(), "en");
    assert_eq!(
        checked(&empty, "https://example.org/safety/plan"),
        Err(NOT_HELD)
    );
}

#[test]
fn what_is_not_a_web_address_is_refused_before_the_case_is_read() {
    let core = opened();
    for address in [
        // The case holds these as text: never a link, never opened.
        "javascript:alert(1)",
        "C:\\Reports\\hil\\run-0412.pdf",
        "reports/fmea/brake.xlsx",
        // Schemes a system opener would run or embed.
        "file:///C:/Windows/System32/calc.exe",
        "search-ms:query=x",
        "ms-msdt:/id PCWDiagnostic",
        "mailto:safety@example.org",
        "data:text/html,x",
        // Written otherwise than the parser writes it, so what was shown is
        // not what would open.
        "HTTPS://wiki.example.org/display/SAF/HIL-run-0412",
        "https://例え.jp/報告",
        "https://wiki.example.org/display/SAF/HIL-run-0412 ",
        " https://wiki.example.org/display/SAF/HIL-run-0412",
        // A user before the host.
        "https://trusted@wiki.example.org/display/SAF/HIL-run-0412",
        "",
    ] {
        assert_eq!(checked(&core, address), Err(REFUSED), "{address:?}");
    }
}

#[test]
fn the_products_own_addresses_are_a_fixed_list_holding_the_licence_and_the_source() {
    let catalogue = af_sccg::built_in().unwrap_or_else(|error| panic!("{error:?}"));
    let licence = catalogue.document.license.url.clone();
    assert_eq!(product(), vec![licence.clone(), SOURCE.to_owned()]);
    assert_eq!(checked_product(&licence, &BTreeSet::new()), Ok(licence));
    // Help ▸ About's link to the source (#1453, MB7).
    assert_eq!(
        checked_product(SOURCE, &BTreeSet::new()),
        Ok(SOURCE.to_owned())
    );
    assert!(
        checked_product(
            "https://github.com/lasrod/assurance-forge/issues",
            &BTreeSet::new()
        )
        .is_err()
    );
}

#[test]
fn an_address_off_the_products_list_is_refused_even_when_the_case_holds_it() {
    // The case's addresses open only by `checked`, which reads the case.
    let core = opened();
    let held = "https://example.org/safety/plan";
    assert_eq!(checked(&core, held), Ok(held.to_owned()));
    for address in [
        held,
        "https://evil.example/",
        // The licence's site, but not the licence.
        "https://creativecommons.org/",
        "https://creativecommons.org/licenses/by/4.0",
        "https://creativecommons.org/licenses/by/4.0/?x",
        // Written otherwise than the parser writes it.
        "HTTPS://creativecommons.org/licenses/by/4.0/",
        " https://creativecommons.org/licenses/by/4.0/",
        "https://user@creativecommons.org/licenses/by/4.0/",
        // Not a web address.
        "file:///C:/Windows/System32/calc.exe",
        "javascript:alert(1)",
        "",
    ] {
        assert_eq!(
            checked_product(address, &BTreeSet::new()),
            Err(REFUSED),
            "{address:?}"
        );
    }
}

#[test]
fn a_changelogs_link_opens_by_its_exact_shape_and_nothing_near_it_does() {
    let commit = "0123456789abcdef0123456789abcdef01234567";
    let page = |rest: &str| format!("{SOURCE}/blob/{rest}");
    // Even a changelog that held each of them.
    let holding = |address: &str| links_of(&changelog(&[address]));
    for address in [
        format!("{SOURCE}/issues/1577"),
        "https://github.com/lasrod/datum-ui/issues/339".to_owned(),
        page(&format!("{commit}/docs/user-guide/did-not-start.md")),
    ] {
        assert_eq!(
            checked_product(&address, &holding(&address)),
            Ok(address.clone())
        );
    }
    for address in [
        // What a script in the page could carry a case's text out with.
        format!("{SOURCE}/issues/new?body=text"),
        format!("{SOURCE}/issues/new"),
        format!("{SOURCE}/issues/12?body=text"),
        format!("{SOURCE}/issues/12#text"),
        format!("{SOURCE}/issues/12/text"),
        format!("{SOURCE}/issues/12345678"),
        format!("{SOURCE}/issues/"),
        "https://github.com/lasrod/other/issues/12".to_owned(),
        "https://github.com.evil.example/lasrod/assurance-forge/issues/12".to_owned(),
        "http://github.com/lasrod/assurance-forge/issues/12".to_owned(),
        page(&format!("{commit}/docs/../secrets.md")),
        page(&format!("{commit}/docs/a.md?x")),
        page(&format!("{commit}/docs//a.md")),
        page(&format!("{commit}/README.md")),
        page(&format!("{commit}/docs/a.html")),
        page("main/docs/a.md"),
        page("0123/docs/a.md"),
    ] {
        assert_eq!(
            checked_product(&address, &holding(&address)),
            Err(REFUSED),
            "{address:?}"
        );
    }
}

/// `/changelog.json` as the interface's build writes it, with `links`: the
/// first in an entry's lead, the others in its text.
fn changelog(links: &[&str]) -> Vec<u8> {
    let link = |href: &&str| serde_json::json!({ "type": "link", "text": "#1", "href": href });
    let (lead, rest) = links.split_at(1);
    let mut entry: Vec<serde_json::Value> = rest.iter().map(link).collect();
    entry.push(serde_json::json!({
        "type": "strong", "parts": lead.iter().map(link).collect::<Vec<_>>()
    }));
    serde_json::json!({ "releases": [{
        "version": "0.7.0", "date": "2026-12-25", "about": [],
        "groups": [{ "name": "Fixed", "entries": [entry] }],
    }] })
    .to_string()
    .into_bytes()
}

/// The interface built into an application: this changelog, where any.
struct Interface(Option<Vec<u8>>);

impl tauri::Assets<MockRuntime> for Interface {
    fn get(&self, key: &AssetKey) -> Option<Cow<'_, [u8]>> {
        match key.as_ref() {
            "/changelog.json" => self.0.as_deref().map(Cow::Borrowed),
            // What Tauri answers with for a file that is not there.
            "/index.html" => Some(Cow::Borrowed(b"<!doctype html>")),
            _ => None,
        }
    }
    fn iter(&self) -> Box<AssetsIter<'_>> {
        Box::new(std::iter::empty())
    }
    fn csp_hashes(&self, _: &AssetKey) -> Box<dyn Iterator<Item = CspHash<'_>> + '_> {
        Box::new(std::iter::empty())
    }
}

#[test]
fn only_the_links_of_the_changelog_the_application_ships_open() {
    // #1741: a commit's 40 digits, a page's path and an issue's number can
    // each spell a case's text, in the right shape.
    let commit = "0123456789abcdef0123456789abcdef01234567";
    let spelt = "5468652062726162652066616c73206174203430";
    let shipped = [
        format!("{SOURCE}/issues/1577"),
        "https://github.com/lasrod/datum-ui/issues/339".to_owned(),
        format!("{SOURCE}/blob/{commit}/docs/user-guide/did-not-start.md"),
    ];
    let links = |interface: Interface| {
        let app = mock_builder()
            .build(mock_context(interface))
            .unwrap_or_else(|error| panic!("setup: {error}"));
        changelog_links(app.handle())
    };
    let known = links(Interface(Some(changelog(
        &shipped.each_ref().map(String::as_str),
    ))));
    for address in &shipped {
        assert_eq!(checked_product(address, &known), Ok(address.clone()));
    }
    for address in [
        format!("{SOURCE}/issues/1578"),
        "https://github.com/lasrod/datum-ui/issues/1577".to_owned(),
        format!("{SOURCE}/blob/{spelt}/docs/user-guide/did-not-start.md"),
        format!("{SOURCE}/blob/{commit}/docs/the-brake-fails-at-40.md"),
    ] {
        assert_eq!(checked_product(&address, &known), Err(REFUSED), "{address}");
    }
    // An interface with no changelog, or one that does not read, has none.
    assert_eq!(links(Interface(None)), BTreeSet::new());
    assert_eq!(links(Interface(Some(b"{".to_vec()))), BTreeSet::new());
}

#[test]
fn the_interface_is_built_with_its_changelog_under_the_name_the_shell_reads() {
    let source = |path: &str| {
        let path = format!("{}/../../ui/{path}", env!("CARGO_MANIFEST_DIR"));
        std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{path}: {error}"))
    };
    let made = format!("const changelogRead = () => made('{CHANGELOG}', () => changelog(");
    assert!(source("vite.config.ts").contains(&made), "{made}");
    // And it is what What's New… draws.
    let read = format!("fetch(new URL('{CHANGELOG}', document.baseURI)");
    assert!(source("src/shell/whatsNew.ts").contains(&read), "{read}");
}

/// A case whose one Goal's statement is `statement`.
fn holding(statement: &str) -> Core {
    let xml = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="p"><name content="P"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G1"><name content="G1"/>
      <description xmi:id="d1"><content><value lang="en" content="{statement}"/></content></description>
    </argumentElement>
  </argumentPackage>
</sacm:AssuranceCasePackage>"#
    );
    let mut core = Core::without_fonts(Style::default(), "en");
    assert!(matches!(
        core.open(xml.as_bytes()),
        af_api::contract::OpenResult::Opened { .. }
    ));
    core
}

#[test]
fn an_address_the_webview_encodes_further_opens_as_the_case_holds_it() {
    // #1086: Chromium, WebView2's engine on Windows, writes the `|` of a
    // path as `%7C`, where the url crate keeps it: RFC 3986 allows neither
    // `{ } | ^` nor a backtick or `" < > \` in an address, so an engine's
    // escape of one is the same address.
    let core = holding("See https://ex.org/a{b}|c^d.");
    for page in [
        "https://ex.org/a%7Bb%7D%7Cc%5Ed",
        "https://ex.org/a%7Bb%7D|c%5Ed",
    ] {
        assert_eq!(checked(&core, page), Ok(page.to_owned()), "{page}");
    }
    // Another address is still not held, nor one whose escape is of a
    // character RFC 3986 reserves: `%2F` is not a `/`, nor `%27` a `'`.
    for page in [
        "https://ex.org/a%7Bb%7D%7Cc%5Ee",
        "https://ex.org/a%7Bb%7D%7Cc%2Fd",
    ] {
        assert_eq!(checked(&core, page), Err(NOT_HELD), "{page}");
    }
    let quoted = holding("See https://ex.org/a'b.");
    assert_eq!(
        checked(&quoted, "https://ex.org/a%27b"),
        Err(NOT_HELD),
        "a reserved character's escape"
    );
    assert_eq!(
        checked(&quoted, "https://ex.org/a'b"),
        Ok("https://ex.org/a'b".to_owned())
    );
}
