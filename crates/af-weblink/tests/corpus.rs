//! The rule against the corpus the page's rule is checked against too
//! (`testdata/links/corpus.json`, `ui/src/addresses.test.ts`).

use serde::Deserialize;

#[derive(Deserialize)]
struct Corpus {
    cases: Vec<Case>,
}

#[derive(Deserialize)]
struct Case {
    text: String,
    candidates: Vec<String>,
    // Read by the tests of `href`, built with the `check` feature, which
    // af-desktop turns on (the workspace's tests on Windows).
    #[cfg_attr(not(feature = "check"), allow(dead_code))]
    hrefs: Vec<String>,
}

fn corpus() -> Corpus {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/links/corpus.json"
    );
    serde_json::from_str(&std::fs::read_to_string(path).expect("the corpus")).expect("JSON")
}

#[test]
fn each_text_has_the_candidates_the_corpus_gives() {
    for case in corpus().cases {
        let found: Vec<&str> = af_weblink::candidates(&case.text)
            .into_iter()
            .map(|range| &case.text[range])
            .collect();
        assert_eq!(found, case.candidates, "{:?}", case.text);
    }
}

#[cfg(feature = "check")]
#[test]
fn each_candidate_opens_the_address_the_corpus_gives_or_none() {
    for case in corpus().cases {
        let opened: Vec<String> = af_weblink::candidates(&case.text)
            .into_iter()
            .filter_map(|range| af_weblink::href(&case.text[range]))
            .collect();
        assert_eq!(opened, case.hrefs, "{:?}", case.text);
    }
}

#[cfg(feature = "check")]
#[test]
fn an_address_opens_only_as_the_parser_writes_it() {
    // The address opened is the one the case holds, read by the parser: a
    // text that is not that serialization is not taken as it.
    assert_eq!(
        af_weblink::addresses([
            "see https://例え.jp/a",
            "https://ex.org/b",
            "https://ex.org/b"
        ]),
        ["https://xn--r8jz45g.jp/a", "https://ex.org/b"]
    );
    assert_eq!(af_weblink::href(&"a".repeat(af_weblink::ADDRESS_MAX)), None);
    let long = format!("https://ex.org/{}", "a".repeat(af_weblink::ADDRESS_MAX));
    assert!(af_weblink::candidates(&long).is_empty());
    assert_eq!(af_weblink::href(&long), None);
}

#[test]
fn every_character_the_page_refuses_ends_an_address() {
    for c in [
        '\u{0}',
        '\u{1f}',
        '\u{7f}',
        '\u{9f}',
        ' ',
        '\u{a0}',
        '\u{2028}',
        '\u{3000}',
        '\u{ad}',
        '\u{200b}',
        '\u{200f}',
        '\u{202e}',
        '\u{2066}',
        '\u{feff}',
        '\u{fe0f}',
        '\u{e0041}',
        '\\',
    ] {
        assert!(af_weblink::refused(c), "{c:?}");
    }
    for c in ['a', '/', '例', '-', '~', '%'] {
        assert!(!af_weblink::refused(c), "{c:?}");
    }
}
