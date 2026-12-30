//! What a search gives, and how it says why (#1918; `docs/roadmap/find.md`).

use std::collections::BTreeSet;

use af_find::{Field, Found, GroupKind, Hit, LONGEST, Texts, TooLong, find};
use af_gsn::view::{View, view};
use sacm::model::{Document, ReferenceEnd};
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
    // They are looked for all the same: what has none but them is last.
    let subjects = ["backup", "brake", "fast"];
    let has_none = |hit: &Hit| {
        subjects
            .iter()
            .all(|word| hit.lacks.contains(&(*word).to_owned()))
    };
    let first = some
        .iter()
        .position(has_none)
        .unwrap_or_else(|| panic!("setup: some have none"));
    assert!(some[first..].iter().all(has_none));
    assert!(some[first..].iter().any(|hit| hit.identifier == "FJ1"));
    assert_eq!(found.nowhere, ["fast"]);
}

#[test]
fn an_identifier_is_no_likeness_and_no_mention() {
    let texts = texts(BRAKING);
    for typed in [
        "G4",
        "g4?",
        "\u{FF27}\u{FF14}",
        "[Braking function]G4",
        "braking function g4",
        "[Braking function]G4?",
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
        let found = find(&texts, "FR-118", reads, 10).unwrap_or_else(|_| panic!("short"));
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
    for typed in ["", "  ", "\"\"", "\u{3000}"] {
        assert!(found(&texts, typed).groups.is_empty(), "{typed:?}");
    }
    assert!(find(&texts, &"あ".repeat(LONGEST), "en", 1).is_ok());
    assert_eq!(
        find(&texts, &"あ".repeat(LONGEST + 1), "en", 1),
        Err(TooLong)
    );
}

/// Nodes that hold these statements and nothing else, in this order.
fn stating(statements: &[&str]) -> Texts {
    let (_, mut view) = case(BRAKING);
    let node = view.nodes[0].clone();
    view.edges.clear();
    view.nodes = (0..)
        .zip(statements)
        .map(|(index, statement)| {
            let mut node = node.clone();
            node.id = format!("n{index}");
            node.identifier = format!("X{index}");
            node.name = None;
            node.statement = Some((*statement).to_owned());
            node
        })
        .collect();
    Texts::new(&Document::default(), &view)
}

fn identifiers(hits: &[Hit]) -> Vec<&str> {
    hits.iter().map(|hit| hit.identifier.as_str()).collect()
}

#[test]
fn a_word_that_only_joins_does_not_break_a_tie() {
    let found = found(&stating(&["sensor", "the sensor"]), "the sensor failure");
    assert_eq!(
        identifiers(group(&found, GroupKind::SomeWords)),
        ["X0", "X1"]
    );
}

#[test]
fn words_in_a_row_are_those_with_a_space_or_nothing_between() {
    let texts = stating(&["sensor/failure", "sensor failure"]);
    let found = found(&texts, "sensor failure");
    assert_eq!(
        identifiers(group(&found, GroupKind::AllWords)),
        ["X1", "X0"]
    );
}

#[test]
fn a_statement_that_repeats_the_identifier_is_still_shown() {
    let found = found(&stating(&["X0"]), "X0");
    assert_eq!(shown(&group(&found, GroupKind::Identifier)[0]), "*X0*");
}

#[test]
fn a_place_that_lies_over_another_counts_for_the_order() {
    let texts = stating(&["very very / safe", "very very very safe"]);
    let found = found(&texts, "\"very very\" safe");
    assert_eq!(
        identifiers(group(&found, GroupKind::AllWords)),
        ["X1", "X0"]
    );
}

#[test]
fn of_two_words_in_many_elements_the_rarer_still_leads() {
    let mut statements = vec!["beta"; 2_000];
    statements.extend(["alpha"; 1_999]);
    let found = found(&stating(&statements), "alpha beta");
    assert_eq!(group(&found, GroupKind::SomeWords)[0].identifier, "X2000");
}

/// The word that names the subject is what the excerpt is around, however early
/// the words that only join are.
#[test]
fn an_excerpt_shows_the_word_that_matters() {
    let (mut document, _) = case(BRAKING);
    let view = view_with(&mut document, |statement| {
        *statement = format!(
            "{} the backup flywheel closes.",
            "It is the case that ".repeat(20)
        );
    });
    let found = found(&Texts::new(&document, &view), "how does the flywheel");
    let hit = &group(&found, GroupKind::SomeWords)[0];
    assert!(
        shown(hit).contains("backup *flywheel* closes"),
        "{}",
        shown(hit)
    );
    assert!(
        hit.excerpt
            .as_ref()
            .is_some_and(|excerpt| excerpt.starts_late)
    );
}

/// The case with the statement its first node shows changed by `change`.
fn view_with(document: &mut Document, change: impl Fn(&mut String)) -> View {
    let mut view = view(document, "en");
    let statement = view.nodes[0].statement.get_or_insert_default();
    change(statement);
    view
}

/// A file from anyone may be made to be slow to search. The times are far
/// above what they take, and far below what reading it over and over does.
#[test]
fn no_text_and_no_number_of_lines_makes_a_search_slow() {
    let (mut document, _) = case(BRAKING);
    let mut view = view_with(&mut document, |statement| {
        *statement = format!(
            "{} {} {} {}",
            "^".repeat(300_000) + "3/s",
            "1".repeat(300_000),
            "a1".repeat(150_000),
            "a ".repeat(150_000)
        );
    });
    let many = 30_000;
    let edge = view.edges[0].clone();
    for index in 0..many {
        let mut node = view.nodes[1].clone();
        node.id = format!("n{index}");
        let mut line = edge.clone();
        line.kind = af_gsn::view::EdgeKind::SupportedBy;
        line.from.clone_from(&node.id);
        line.to.clone_from(&view.nodes[0].id);
        view.nodes.push(node);
        view.edges.push(line);
    }
    let started = std::time::Instant::now();
    let texts = Texts::new(&document, &view);
    let reference = format!("{}b", "a1".repeat(31));
    let digits = format!("\"{}2\"", "1".repeat(200));
    let letters = "a b1 c2 d3 e4 f5 ".repeat(15);
    for typed in [reference.as_str(), &digits, &letters, "1", "a1", "^2/s"] {
        let found = found(&texts, typed);
        let hits = found.groups.iter().flat_map(|group| &group.hits);
        assert!(hits.into_iter().all(|hit| hit.parents.len() <= 3));
    }
    assert!(started.elapsed().as_secs() < 30, "{:?}", started.elapsed());

    let first = view.nodes[0].statement.clone().unwrap_or_default();
    let found = found(&texts, &first[first.len() - 20..]);
    let hits = found.groups.iter().flat_map(|group| &group.hits);
    let more = hits.map(|hit| hit.more_parents).max();
    assert!(more >= Some(many - 3), "{more:?}");
}

/// Many away elements may show one long text: it is read once.
#[test]
fn a_text_that_many_show_is_read_once() {
    let path = format!("{}/../../testdata/{BRAKING}", env!("CARGO_MANIFEST_DIR"));
    let file = std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("setup: {error}"));
    let (_, view) = case(BRAKING);
    let is_goal = |node: &&af_gsn::view::Node| node.away.is_some() && node.statement.is_some();
    let away = view
        .nodes
        .iter()
        .find(is_goal)
        .unwrap_or_else(|| panic!("setup: an away node"));
    let statement = away.statement.clone().unwrap_or_default();
    let long = format!("{statement} {}", "a ".repeat(300_000) + "lastly");
    assert!(file.contains(&statement), "setup: {statement}");
    let file = file.replace(&statement, &long);
    let read = xmi::read(
        file.as_bytes(),
        &ReadOptions::default().with_mode(Mode::Strict),
    );
    let document = read.map(|output| output.into_document());
    let document = document.unwrap_or_else(|error| panic!("setup: {error:?}"));
    let mut view = view_of(&document);
    let is_it = |node: &&af_gsn::view::Node| node.id == away.id;
    let away = view
        .nodes
        .iter()
        .find(is_it)
        .unwrap_or_else(|| panic!("setup"))
        .clone();
    assert!(
        away.statement
            .as_ref()
            .is_some_and(|text| text.len() > 600_000),
        "setup"
    );
    for index in 0..2_000 {
        let mut node = away.clone();
        node.id = format!("n{index}");
        // What a view holds of each is compared once, when the case changes.
        if index > 100 {
            node.statement = None;
        }
        view.nodes.push(node);
    }
    let started = std::time::Instant::now();
    let texts = Texts::new(&document, &view);
    assert!(group(&found(&texts, "a"), GroupKind::AllWords).len() > 2_000);
    // One that is nowhere, and one at the very end.
    assert!(found(&texts, "qzx").groups.is_empty());
    assert!(group(&found(&texts, "lastly"), GroupKind::AllWords).len() > 2_000);
    assert!(started.elapsed().as_secs() < 30, "{:?}", started.elapsed());
}

/// FN3: what cites a document is a group of its own, before what mentions it.
#[test]
fn what_cites_a_document_comes_apart_from_what_mentions_it() {
    let texts = texts(BRAKING);
    let named =
        |hits: &[Hit]| -> Vec<String> { hits.iter().map(|hit| hit.identifier.clone()).collect() };
    let every = |typed: &str| {
        let found = found(&texts, typed);
        let cites = named(group(&found, GroupKind::Cites));
        let hits = found.groups.iter().flat_map(|group| &group.hits);
        let mut once = BTreeSet::new();
        assert!(hits.into_iter().all(|hit| once.insert(&hit.id)), "{typed}");
        (cites, found)
    };
    let (cites, answer) = every("TT-12");
    assert_eq!(cites, ["Sn2", "Sn8", "Sn7"], "as the file has them");
    assert_eq!(answer.groups[0].kind, GroupKind::Cites);
    let hit = &group(&answer, GroupKind::Cites)[0];
    assert_eq!(
        shown(hit),
        "Track test report *TT-12* \u{B7} 3 \u{B7} 2026-10-02"
    );
    assert_eq!(
        hit.excerpt.as_ref().map(|one| one.field),
        Some(Field::Cited)
    );
    // However it is written, and with words of where in it.
    assert_eq!(every("tt12").0, cites);
    assert_eq!(every("TT-12 table-3").0, ["Sn2"]);
    // Its whole name, with no number in it or with.
    assert_eq!(every("track test report tt-12").0, cites);
    // A word of a document's name is a word as any other.
    let (cites, answer) = every("investigation");
    assert!(cites.is_empty());
    assert!(named(group(&answer, GroupKind::AllWords)).contains(&"Sn6".to_owned()));
}

/// A document only a location names is found by it, and one in another file as
/// it is written; one that nothing cites is said not to be looked for.
#[test]
fn a_citation_is_found_by_its_location_alone() {
    assert!(af_find::NOT_SEARCHED.contains(&af_find::NotSearched::Uncited));
    let bytes = r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="c">
  <argumentPackage xmi:id="p">
    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="Sn1" referencedArtifactElement="r1" />
    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="Sn2" referencedArtifactElement="a1" />
  </argumentPackage>
  <artifactPackage xmi:id="q">
    <artifactElement xmi:type="sacm:Resource" xmi:id="r1"><location xmi:id="l1"><value lang="" content="https://example.org/reports/TR-114-issue-2.pdf#page=4" /></location></artifactElement>
    <artifactElement xmi:type="sacm:Artifact" xmi:id="a1"><name content="Safety plan" /></artifactElement>
    <artifactElement xmi:type="sacm:Artifact" xmi:id="a2"><name content="Report TR-900" /></artifactElement>
  </artifactPackage>
</sacm:AssuranceCasePackage>"#;
    let document = match xmi::read(
        bytes.as_bytes(),
        &ReadOptions::default().with_mode(Mode::Strict),
    ) {
        Ok(output) => output.into_document(),
        Err(error) => panic!("setup: {error:?}"),
    };
    let texts = Texts::new(&document, &view_of(&document));
    let cites = |typed: &str| -> Vec<String> {
        let found = found(&texts, typed);
        let hits = group(&found, GroupKind::Cites).iter();
        hits.map(|hit| hit.id.clone()).collect()
    };
    assert_eq!(cites("TR-114"), ["Sn1"]);
    assert!(cites("TR-11").is_empty());
    assert_eq!(cites("safety plan"), ["Sn2"]);
    assert!(cites("safety").is_empty());
    assert!(found(&texts, "TR-900").groups.is_empty());
}

fn view_of(document: &Document) -> View {
    view(document, "en")
}

/// FN13: what has every word is all there is, read plainly: each word of
/// three letters or more, each pair of Japanese characters and each reference,
/// of each case.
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
            let is_japanese =
                |c: &char| matches!(c, '\u{4E00}'..='\u{9FFF}' | '\u{3041}'..='\u{3096}');
            let japanese = |pair: &&[char]| pair.iter().all(is_japanese);
            words.extend(
                chars
                    .windows(2)
                    .filter(japanese)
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
        for reference in plain.iter().flat_map(|(_, text)| references(text)) {
            let bare = reference.replace('-', "");
            let has: BTreeSet<&str> = plain
                .iter()
                .filter(|(_, text)| references(text).any(|one| one.replace('-', "") == bare))
                .map(|(id, _)| id.as_str())
                .collect();
            for typed in [reference, bare.as_str()] {
                let found = found(&texts, typed);
                let hits = found.groups.iter().flat_map(|group| &group.hits);
                let hits: BTreeSet<&str> = hits.map(|hit| hit.id.as_str()).collect();
                assert_eq!(hits, has, "{typed} in {name}");
            }
        }
    }
}

/// The references in `text` as they are written: letters, then a number, with a
/// dash or none between.
fn references(text: &str) -> impl Iterator<Item = &str> {
    let is_other = |c: char| !(c.is_ascii_alphanumeric() || c == '-' || c == '.');
    let words = text.split(is_other).map(|word| word.trim_matches('.'));
    words.filter(|word| {
        let number = word.trim_start_matches(|c: char| c.is_ascii_alphabetic() || c == '-');
        !number.is_empty()
            && number.chars().all(|c| c.is_ascii_digit() || c == '.')
            && word.starts_with(|c: char| c.is_ascii_alphabetic())
    })
}

/// Every text `node` shows, one a line, in lower case and in hiragana.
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
    if let Some(element) = document.get(own) {
        for id in element.references(ReferenceEnd::ReferencedArtifactElement) {
            let cited = document
                .get(id.as_str())
                .unwrap_or_else(|| panic!("{own} cites {}", id.as_str()));
            let values = cited.descriptions().filter_map(|one| one.content());
            let values = values.flat_map(|content| content.values());
            texts.extend(
                values
                    .filter_map(|value| value.content())
                    .map(str::to_owned),
            );
            texts.extend(cited.version().map(str::to_owned));
            texts.extend(cited.date().map(str::to_owned));
            texts.extend(
                cited
                    .name()
                    .and_then(|name| name.content())
                    .map(str::to_owned),
            );
            let locations = cited.location().map(|location| location.values());
            let values = locations.unwrap_or_default().iter();
            texts.extend(
                values
                    .filter_map(|value| value.content())
                    .map(str::to_owned),
            );
        }
    }
    let hiragana = |c: char| match c {
        '\u{30A1}'..='\u{30F6}' => char::from_u32(u32::from(c) - 0x60).unwrap_or(c),
        _ => c,
    };
    texts
        .join("\n")
        .to_lowercase()
        .chars()
        .map(hiragana)
        .collect()
}
