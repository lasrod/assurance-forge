//! The shell opens a web address only when it may (#1038, CS9): an `http`
//! or `https` address as the parser writes it, that the open case holds.

use af_api::Core;
use af_desktop::address::{NOT_HELD, REFUSED, checked, checked_product, product};
use af_layout::Style;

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
fn the_products_own_addresses_are_a_fixed_list_holding_the_licence() {
    let catalogue = af_sccg::built_in().unwrap_or_else(|error| panic!("{error:?}"));
    let licence = catalogue.document.license.url.clone();
    assert_eq!(product(), std::slice::from_ref(&licence));
    assert_eq!(checked_product(&licence), Ok(licence));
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
        assert_eq!(checked_product(address), Err(REFUSED), "{address:?}");
    }
}
