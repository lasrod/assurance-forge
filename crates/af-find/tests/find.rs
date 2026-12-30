//! What a search gives, and how it says why (#1918; `docs/roadmap/find.md`).

use std::collections::BTreeSet;

use af_find::{Field, Found, GroupKind, Hit, LONGEST, Texts, TooLong, find};
use af_gsn::view::{View, view};
use sacm::model::Document;
use sacm::xmi::{self, Mode, ReadOptions};

const BRAKING: &str = "demo/braking/braking.sacm";

fn case(name: &str) -> (Document, View) {
    let path = format!("{}/../../testdata/{name}", env!("CARGO_MANIFEST_DIR"));
    let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"));
    let document = match xmi::read(&bytes, &ReadOptions::default().with_mode(Mode::Strict)) {
        Ok(output) => output.into_document(),
        Err(error) => panic!("setup: {name}: {error:?}"),
    };
    let view = view(&document, "en");
    (document, view)
}

fn texts(name: &str) -> Texts {
    let (document, view) = case(name);
    Texts::new(&document, &view)
}

fn found(texts: &Texts, typed: &str) -> Found {
    find(texts, typed, "en", usize::MAX).unwrap_or_else(|_| panic!("too long: {typed}"))
}

fn group(found: &Found, kind: GroupKind) -> &[Hit] {
    let group = found.groups.iter().find(|group| group.kind == kind);
    group.map(|group| group.hits.as_slice()).unwrap_or_default()
}

/// The excerpt of `hit`, what was found between stars.
fn shown(hit: &Hit) -> String {
    let excerpt = hit
        .excerpt
        .as_ref()
        .unwrap_or_else(|| panic!("{} has a text", hit.id));
    let piece = |piece: &af_find::Piece| match piece.found {
        true => format!("*{}*", piece.text),
        false => piece.text.clone(),
    };
    excerpt.pieces.iter().map(piece).collect()
}

#[test]
fn with_all_the_words_nowhere_together_some_of_them_are_found_the_rarest_first() {
    let found = found(&texts(BRAKING), "sensor failure");
    assert_eq!(found.groups.len(), 1);
    assert!(found.nowhere.is_empty(), "each word is somewhere");
    let some = group(&found, GroupKind::SomeWords);
    assert_eq!(some[0].identifier, "C3");
    assert_eq!(some[0].lacks, ["failure"]);
    assert!(
        shown(&some[0]).starts_with("Pedal *sensor*s, brake"),
        "{}",
        shown(&some[0])
    );
    assert_eq!(
        some[0]
            .parents
            .iter()
            .map(|(_, name)| name.as_str())
            .collect::<Vec<_>>(),
        ["G1"]
    );
    assert_eq!(
        some[0].module.as_ref().map(|(_, name)| name.as_str()),
        Some("Braking function")
    );
    assert!(some[1..].iter().all(|hit| hit.lacks == ["sensor"]));
}

/// "How" and "does" are each in few texts, and say nothing of the subject.
#[test]
fn a_word_that_only_joins_a_question_leads_nothing() {
    let found = found(&texts(BRAKING), "how fast does the backup brake");
    let some = group(&found, GroupKind::SomeWords);
    for hit in &some[..5] {
        let has_subject =
            !(hit.lacks.contains(&"backup".to_owned()) && hit.lacks.contains(&"brake".to_owned()));
        assert!(has_subject, "{} lacks {:?}", hit.identifier, hit.lacks);
    }
    // They are looked for all the same: what has one of them alone is last.
    assert!(some.iter().any(|hit| hit.identifier == "FJ1"));
    assert_eq!(found.nowhere, ["fast"]);
}

#[test]
fn an_identifier_is_no_likeness_and_no_mention() {
    let texts = texts(BRAKING);
    for typed in [
        "G4",
        "g4?",
        "Ｇ４",
        "[Braking function]G4",
        "braking function g4",
    ] {
        let found = found(&texts, typed);
        assert_eq!(found.groups[0].kind, GroupKind::Identifier, "{typed}");
        let named = group(&found, GroupKind::Identifier);
        assert_eq!(
            named
                .iter()
                .map(|hit| hit.identifier.as_str())
                .collect::<Vec<_>>(),
            ["G4"],
            "{typed}"
        );
        assert!(found.nowhere.is_empty(), "{typed}");
    }
    assert!(group(&found(&texts, "[Hazard analysis]G4"), GroupKind::Identifier).is_empty());
}

#[test]
fn an_element_comes_before_the_away_elements_that_repeat_it() {
    let (document, view) = case(BRAKING);
    let is_away = |id: &str| {
        view.nodes
            .iter()
            .any(|node| node.id == id && node.away.is_some())
    };
    let found = found(&Texts::new(&document, &view), "HG1");
    let named = group(&found, GroupKind::Identifier);
    assert_eq!(named.len(), 2);
    assert!(!is_away(&named[0].id) && is_away(&named[1].id));
}

#[test]
fn a_text_is_found_in_a_language_that_is_not_on_screen() {
    let texts = texts(BRAKING);
    let found = found(&texts, "電源 ソフトウェア");
    let all = group(&found, GroupKind::AllWords);
    assert_eq!(all[0].identifier, "G5");
    let excerpt = all[0].excerpt.as_ref();
    assert_eq!(
        excerpt.and_then(|excerpt| excerpt.language.as_deref()),
        Some("ja")
    );
    // Where both languages have it, the one read is shown.
    for reads in ["en", "ja"] {
        let found = find(&texts, "TT-12", reads, 10).unwrap_or_else(|_| panic!("short"));
        let first = &group(&found, GroupKind::AllWords)[0];
        assert_eq!(
            first
                .excerpt
                .as_ref()
                .and_then(|one| one.language.as_deref()),
            Some(reads)
        );
    }
}

#[test]
fn a_description_the_diagram_does_not_draw_is_found_and_named() {
    let found = found(
        &texts("sacm/oasc-ja.sacm.xmi"),
        "\"comprehensive hazard analysis\"",
    );
    let all = group(&found, GroupKind::AllWords);
    assert_eq!(all.len(), 1);
    assert_eq!(all[0].identifier, "G37");
    assert_eq!(
        all[0].excerpt.as_ref().map(|excerpt| excerpt.field),
        Some(Field::Description)
    );
}

#[test]
fn a_group_says_how_many_there_are_when_fewer_are_asked_for() {
    let texts = texts(BRAKING);
    let whole = found(&texts, "braking failure");
    let part = find(&texts, "braking failure", "en", 2).unwrap_or_else(|_| panic!("short"));
    assert_eq!(whole.groups.len(), part.groups.len());
    for (whole, part) in whole.groups.iter().zip(&part.groups) {
        assert_eq!(whole.count, whole.hits.len());
        assert_eq!(part.count, whole.count);
        assert_eq!(part.hits, whole.hits[..2]);
    }
}

#[test]
fn no_word_finds_nothing_and_too_many_are_refused() {
    let texts = texts(BRAKING);
    for typed in ["", "  ", "\"\"", "　"] {
        assert!(found(&texts, typed).groups.is_empty(), "{typed:?}");
    }
    assert!(find(&texts, &"あ".repeat(LONGEST), "en", 1).is_ok());
    assert_eq!(
        find(&texts, &"あ".repeat(LONGEST + 1), "en", 1),
        Err(TooLong)
    );
}

/// FN13: what has every word is all there is, read plainly: each word of
/// three letters or more, and each pair of Japanese characters, of each case.
#[test]
fn nothing_is_missed_and_nothing_added_against_a_plain_reading() {
    for name in [BRAKING, "sacm/oasc-ja.sacm.xmi", "sacm/languages.sacm.xmi"] {
        let (document, view) = case(name);
        let texts = Texts::new(&document, &view);
        let plain: Vec<(String, String)> = view
            .nodes
            .iter()
            .map(|node| (node.id.clone(), plainly(&document, node)))
            .collect();
        let mut words = BTreeSet::new();
        for (_, text) in &plain {
            words.extend(
                text.split(|c: char| !c.is_ascii_alphabetic())
                    .filter(|word| word.len() > 2)
                    .map(str::to_owned),
            );
            let chars: Vec<char> = text.chars().collect();
            let kanji = |pair: &&[char]| pair.iter().all(|c| ('\u{4E00}'..='\u{9FFF}').contains(c));
            words.extend(
                chars
                    .windows(2)
                    .filter(kanji)
                    .map(|pair| pair.iter().collect::<String>()),
            );
        }
        assert!(words.len() > 30, "setup: {name} has words");
        for word in words {
            let has: BTreeSet<&str> = plain
                .iter()
                .filter(|(_, text)| text.contains(&word))
                .map(|(id, _)| id.as_str())
                .collect();
            let found = found(&texts, &word);
            let hits: BTreeSet<&str> = found
                .groups
                .iter()
                .flat_map(|group| &group.hits)
                .map(|hit| hit.id.as_str())
                .collect();
            assert_eq!(hits, has, "{word} in {name}");
        }
    }
}

/// Every text `node` shows, one a line, in lower case.
fn plainly(document: &Document, node: &af_gsn::view::Node) -> String {
    let own = node
        .away
        .as_ref()
        .map_or(node.id.as_str(), |away| away.cites.as_str());
    let mut texts = vec![
        node.identifier.clone(),
        node.name.clone().unwrap_or_default(),
        node.statement.clone().unwrap_or_default(),
    ];
    if let Some(element) = document.get(own) {
        for description in element.descriptions() {
            let values = description
                .content()
                .map(|content| content.values())
                .unwrap_or_default();
            texts.extend(
                values
                    .iter()
                    .filter_map(|value| value.content())
                    .map(str::to_owned),
            );
        }
    }
    texts.join("\n").to_lowercase()
}
