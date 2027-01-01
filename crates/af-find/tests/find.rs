//! What a search gives, and how it says why (#1918; `docs/architecture/find.md`).

use std::collections::BTreeSet;

use af_find::{
    Field, Filters, Found, GroupKind, Hit, How, Item, Kind, LONGEST, Lists, Looked, Part, Search,
    State, Texts, TooLong,
};
use af_gsn::view::{NodeKind, View, view};
use sacm::model::{Document, ReferenceEnd};
use sacm::xmi::{self, Mode, ReadOptions};

const BRAKING: &str = "demo/braking/braking.sacm";

fn case(name: &str) -> (Document, View) {
    let path = format!("{}/../../testdata/{name}", env!("CARGO_MANIFEST_DIR"));
    let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"));
    case_of(name, &bytes)
}

fn case_of(name: &str, bytes: &[u8]) -> (Document, View) {
    let document = match xmi::read(bytes, &ReadOptions::default().with_mode(Mode::Strict)) {
        Ok(output) => output.into_document(),
        Err(error) => panic!("setup: {name}: {error:?}"),
    };
    let view = view(&document, "en");
    (document, view)
}

fn texts(name: &str) -> Texts {
    let (document, view) = case(name);
    Texts::new(&document, &view, "en")
}

fn find(texts: &Texts, typed: &str, reads: &str, limit: usize) -> Result<Found, TooLong> {
    let search = Search {
        reads,
        limit,
        filters: &Filters::default(),
        near: None,
    };
    af_find::find(texts, typed, search)
}

fn found(texts: &Texts, typed: &str) -> Found {
    find(texts, typed, "en", usize::MAX).unwrap_or_else(|_| panic!("too long: {typed}"))
}

fn is_element(hit: &&Hit) -> bool {
    matches!(hit.kind, Kind::Element(_)) && hit.pattern.is_none()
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
    let found = found(&Texts::new(&document, &view, "en"), "HG1");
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

/// "5" alone says nothing: what shows it is told that it is the version.
#[test]
fn a_document_cited_says_which_of_its_text_is_its_version_and_its_date() {
    let texts = texts("demo/braking/braking.sacm");
    // Typed over the ends of both, each stays apart.
    for typed in ["FMEA-BRK-12", "\"FMEA-BRK-12 · 5 · 2026-08-07\""] {
        let found = found(&texts, typed);
        let hits = found.groups.iter().flat_map(|group| &group.hits);
        let excerpt = hits
            .filter_map(|hit| hit.excerpt.as_ref())
            .find(|excerpt| excerpt.field == Field::Cited)
            .unwrap_or_else(|| panic!("{typed}: what cites it is found"));
        let of = |part| {
            let pieces = excerpt
                .pieces
                .iter()
                .filter(|piece| piece.part == Some(part));
            pieces.map(|piece| piece.text.as_str()).collect::<String>()
        };
        let read = (of(Part::Version), of(Part::Date));
        assert_eq!(read, ("5".to_owned(), "2026-08-07".to_owned()), "{typed}");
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
    Texts::new(&Document::default(), &view, "en")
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
    let found = found(&Texts::new(&document, &view, "en"), "how does the flywheel");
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
    let texts = Texts::new(&document, &view, "en");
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
    let texts = Texts::new(&document, &view, "en");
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
    let texts = Texts::new(&document, &view_of(&document), "en");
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
        let texts = Texts::new(&document, &view, "en");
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
            let hits = found.groups.iter().flat_map(|group| &group.hits);
            let (hits, otherwise): (Vec<&Hit>, Vec<&Hit>) = hits
                .filter(is_element)
                .partition(|hit| hit.through.is_empty());
            let hits: BTreeSet<&str> = hits.iter().map(|hit| hit.id.as_str()).collect();
            assert_eq!(hits, has, "{word} in {name}");
            // The rest has what it says it has in place of the word.
            for hit in otherwise {
                let own = plain.iter().find(|(id, _)| *id == hit.id);
                let instead = hit.through[0].found.to_lowercase();
                assert!(
                    own.is_some_and(|(_, text)| text.contains(&instead)),
                    "{word} in {name}: {} has no {instead}",
                    hit.id
                );
            }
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
                let hits = hits.filter(is_element);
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

fn filtered(texts: &Texts, typed: &str, filters: &Filters) -> Found {
    let search = Search {
        reads: "en",
        limit: usize::MAX,
        filters,
        near: None,
    };
    af_find::find(texts, typed, search).unwrap_or_else(|_| panic!("too long: {typed}"))
}

fn count(found: &Found) -> usize {
    found.groups.iter().map(|group| group.count).sum()
}

fn ids(found: &Found) -> BTreeSet<String> {
    let hits = found.groups.iter().flat_map(|group| &group.hits);
    hits.map(|hit| hit.id.clone()).collect()
}

fn id_of(view: &View, identifier: &str) -> String {
    let is_it = |node: &&af_gsn::view::Node| node.identifier == identifier && node.away.is_none();
    let node = view.nodes.iter().find(is_it);
    node.map(|node| node.id.clone())
        .unwrap_or_else(|| panic!("setup: {identifier}"))
}

/// Every filter that sets one value of one list.
fn each_alone(lists: &Lists, with: &Filters) -> Vec<(String, Filters, usize)> {
    let mut each = Vec::new();
    let mut add = |name: String, change: &dyn Fn(&mut Filters), count: usize| {
        let mut filters = with.clone();
        change(&mut filters);
        each.push((name, filters, count));
    };
    for &(kind, count) in &lists.kinds {
        add(format!("{kind:?}"), &|to| to.kinds = vec![kind], count);
    }
    for &(state, count) in &lists.states {
        add(format!("{state:?}"), &|to| to.states = vec![state], count);
    }
    for module in &lists.modules {
        let set = |to: &mut Filters| to.modules = vec![module.id.clone()];
        add(module.identifier.clone(), &set, module.count);
    }
    for (language, count) in &lists.languages {
        let set = |to: &mut Filters| to.languages = vec![language.clone()];
        add(language.clone(), &set, *count);
    }
    for under in &lists.under {
        let set = |to: &mut Filters| to.under = vec![under.id.clone()];
        add(format!("under {}", under.identifier), &set, under.count);
    }
    each
}

/// The number beside a value is what choosing it gives, whatever is chosen in
/// the other lists.
#[test]
fn a_count_is_what_its_value_gives() {
    let (document, view) = case(BRAKING);
    let texts = Texts::new(&document, &view, "en");
    let g1 = id_of(&view, "G1");
    let chosen = [
        Filters::default(),
        Filters {
            states: vec![State::Undeveloped, State::Defeated],
            ..Filters::default()
        },
        Filters {
            languages: vec!["ja".to_owned()],
            under: vec![g1.clone()],
            ..Filters::default()
        },
    ];
    let mut seen = 0;
    for typed in ["", "braking", "電源", "G4", "FR-118", "sensor failure"] {
        for with in &chosen {
            let search = Search {
                reads: "en",
                limit: 0,
                filters: with,
                near: Some(&g1),
            };
            let lists = af_find::find(&texts, typed, search)
                .unwrap_or_else(|_| panic!("short"))
                .lists;
            for (name, filters, expected) in each_alone(&lists, with) {
                let given = count(&filtered(&texts, typed, &filters));
                assert_eq!(given, expected, "{typed:?}, {name}, with {with:?}");
                seen += usize::from(expected > 0);
            }
        }
    }
    assert!(seen > 50, "{seen}");
}

#[test]
fn values_of_one_list_add_and_lists_narrow() {
    let texts = texts(BRAKING);
    let of = |kinds: &[Kind], states: &[State]| {
        let filters = Filters {
            kinds: kinds.to_vec(),
            states: states.to_vec(),
            ..Filters::default()
        };
        ids(&filtered(&texts, "", &filters))
    };
    let goals = of(&[Kind::Element(NodeKind::Goal)], &[]);
    let strategies = of(&[Kind::Element(NodeKind::Strategy)], &[]);
    let both: BTreeSet<String> = goals.union(&strategies).cloned().collect();
    assert_eq!(
        of(
            &[
                Kind::Element(NodeKind::Goal),
                Kind::Element(NodeKind::Strategy)
            ],
            &[]
        ),
        both
    );
    let open = of(&[], &[State::Undeveloped]);
    let open_goals: BTreeSet<String> = goals.intersection(&open).cloned().collect();
    assert!(!open_goals.is_empty(), "setup");
    assert_eq!(
        of(&[Kind::Element(NodeKind::Goal)], &[State::Undeveloped]),
        open_goals
    );
}

/// What the filters leave out is still said to be there, and no word is said to
/// be nowhere that a filter alone hides.
#[test]
fn an_empty_result_says_what_there_is_without_the_filters() {
    let (document, view) = case(BRAKING);
    let texts = Texts::new(&document, &view, "en");
    let filters = Filters {
        kinds: vec![Kind::Element(NodeKind::Solution)],
        ..Filters::default()
    };
    let without = found(&texts, "sensor");
    let with = filtered(&texts, "sensor", &filters);
    assert!(with.groups.is_empty() && !without.groups.is_empty());
    let total: usize = with.unfiltered.iter().map(|(_, count)| count).sum();
    assert_eq!(total, count(&without));
    assert!(with.nowhere.is_empty());
    // An identifier left out is no word that is nowhere.
    let named = filtered(&texts, "G4", &filters);
    assert_eq!(named.unfiltered[0], (GroupKind::Identifier, 1));
    assert!(named.nowhere.is_empty());
}

#[test]
fn under_an_element_is_all_that_argues_it_and_not_itself() {
    let (document, view) = case(BRAKING);
    let texts = Texts::new(&document, &view, "en");
    let under = |id: &str| {
        let filters = Filters {
            under: vec![id.to_owned()],
            ..Filters::default()
        };
        filtered(&texts, "", &filters)
    };
    let top = id_of(&view, "G1");
    let whole = under(&top);
    assert_eq!(whole.groups[0].kind, GroupKind::Filtered);
    assert!(!ids(&whole).contains(&top));
    // Through an away goal into the module that argues it.
    let crossed = view.nodes.iter().find(|node| {
        node.away.as_ref().is_some_and(|away| away.file.is_none()) && ids(&whole).contains(&node.id)
    });
    let away = crossed
        .and_then(|node| node.away.as_ref())
        .unwrap_or_else(|| panic!("setup: an away element under G1"));
    assert!(ids(&whole).contains(&away.cites));
    // What stands below what is found is found.
    let found = ids(&whole);
    for edge in view.edges.iter().filter(|edge| !edge.to_relationship) {
        let (above, below) = match edge.kind {
            af_gsn::view::EdgeKind::Challenge => (&edge.to, &edge.from),
            _ => (&edge.from, &edge.to),
        };
        if found.contains(above) || *above == top {
            assert!(found.contains(below) || *below == top, "{above} {below}");
        }
    }
    // Each comes after the one it stands under.
    let order: Vec<&str> = whole.groups[0]
        .hits
        .iter()
        .map(|hit| hit.id.as_str())
        .collect();
    let g2 = id_of(&view, "G2");
    let place = |id: &str| order.iter().position(|each| *each == id);
    let inside = ids(&under(&g2));
    assert!(!inside.is_empty() && inside.iter().any(|id| place(id) > place(&g2)));
}

/// A challenge of a line is a doubt about what the line supports.
#[test]
fn what_challenges_a_line_stands_below_its_upper_end() {
    let (document, mut view) = case(BRAKING);
    let line = view
        .edges
        .iter()
        .find(|edge| edge.kind == af_gsn::view::EdgeKind::SupportedBy)
        .cloned()
        .unwrap_or_else(|| panic!("setup"));
    let mut challenger = view.nodes[0].clone();
    challenger.id = "doubt".to_owned();
    let mut second = challenger.clone();
    second.id = "doubt of the doubt".to_owned();
    let challenge = |from: &str, to: &str, relationship: &str| af_gsn::view::Edge {
        from: from.to_owned(),
        to: to.to_owned(),
        to_relationship: true,
        kind: af_gsn::view::EdgeKind::Challenge,
        relationship: relationship.to_owned(),
        ..line.clone()
    };
    view.edges
        .push(challenge(&challenger.id, &line.relationship, "c1"));
    view.edges.push(challenge(&second.id, "c1", "c2"));
    view.nodes.extend([challenger, second]);
    let texts = Texts::new(&document, &view, "en");
    let filters = Filters {
        under: vec![line.from.clone()],
        ..Filters::default()
    };
    let found = ids(&filtered(&texts, "", &filters));
    assert!(found.contains("doubt") && found.contains("doubt of the doubt"));
}

/// An argument in a circle is read once.
#[test]
fn an_argument_in_a_circle_ends() {
    let (document, mut view) = case(BRAKING);
    let line = view.edges[0].clone();
    view.edges = [(0, 1), (1, 2), (2, 0)]
        .map(|(from, to)| af_gsn::view::Edge {
            from: view.nodes[from].id.clone(),
            to: view.nodes[to].id.clone(),
            kind: af_gsn::view::EdgeKind::SupportedBy,
            relationship: format!("r{from}"),
            ..line.clone()
        })
        .into();
    let (first, others) = (
        view.nodes[0].id.clone(),
        [&view.nodes[1].id, &view.nodes[2].id],
    );
    let texts = Texts::new(&document, &view, "en");
    let filters = Filters {
        under: vec![first.clone()],
        ..Filters::default()
    };
    let found = ids(&filtered(&texts, "", &filters));
    assert!(others.iter().all(|id| found.contains(*id)) && !found.contains(&first));
}

#[test]
fn a_language_chosen_leaves_the_words_of_the_others_out() {
    let texts = texts(BRAKING);
    let of = |typed: &str, language: &str| {
        let filters = Filters {
            languages: vec![language.to_owned()],
            ..Filters::default()
        };
        filtered(&texts, typed, &filters)
    };
    assert!(count(&of("braking", "en")) > 0, "setup");
    for hit in of("braking", "ja")
        .groups
        .iter()
        .flat_map(|group| &group.hits)
    {
        let language = hit.excerpt.as_ref().and_then(|it| it.language.as_deref());
        assert_ne!(language, Some("en"), "{}", hit.identifier);
    }
    assert!(count(&of("電源", "ja")) > 0);
    assert_eq!(count(&of("電源", "en")), 0);
    assert_eq!(count(&of("電源", "ja-JP")), count(&of("電源", "ja")));
    // An identifier is in no language.
    assert_eq!(of("G4", "ja").groups[0].kind, GroupKind::Identifier);
}

/// It allows nothing: were it left out, the search would silently be wider.
#[test]
fn a_filter_of_what_is_gone_allows_nothing_and_is_named() {
    let texts = texts(BRAKING);
    for filters in [
        Filters {
            modules: vec!["nowhere".to_owned()],
            ..Filters::default()
        },
        Filters {
            under: vec!["nowhere".to_owned()],
            ..Filters::default()
        },
    ] {
        let found = filtered(&texts, "braking", &filters);
        assert!(found.groups.is_empty());
        assert_eq!(found.gone, ["nowhere"]);
        assert!(!found.unfiltered.is_empty());
    }
}

fn kinds(found: &Found, group_kind: GroupKind) -> Vec<(Kind, &str)> {
    let hits = group(found, group_kind).iter();
    hits.map(|hit| (hit.kind, hit.identifier.as_str()))
        .collect()
}

/// A term typed whole is what was asked for, and comes before every element
/// that uses it.
#[test]
fn a_term_typed_whole_comes_first() {
    let texts = texts(BRAKING);
    let found = found(&texts, "asil");
    assert_eq!(kinds(&found, GroupKind::Identifier), [(Kind::Term, "ASIL")]);
    assert!(found.nowhere.is_empty());
    // Found by its definition too, in either language.
    for typed in ["\"association of the automotive industry\"", "自動車工業会"] {
        let hits = kinds(&found_in(&texts, typed), GroupKind::AllWords)
            .into_iter()
            .filter(|(kind, _)| *kind == Kind::Term)
            .count();
        assert!(hits > 0, "{typed}");
    }
}

fn found_in(texts: &Texts, typed: &str) -> Found {
    found(texts, typed)
}

#[test]
fn a_module_and_a_line_are_found_by_what_they_say() {
    let texts = texts(BRAKING);
    let named = found(&texts, "hazard analysis");
    assert!(kinds(&named, GroupKind::Identifier).contains(&(Kind::Module, "Hazard analysis")));

    let lines = found(&self::texts("sacm/oasc-ja.sacm.xmi"), "UL 4600");
    let line = group(&lines, GroupKind::AllWords)
        .iter()
        .find(|hit| hit.kind == Kind::Line)
        .unwrap_or_else(|| panic!("a line"));
    assert_eq!(line.on.len(), 2);
    assert_eq!(
        line.identifier,
        format!("{} \u{2192} {}", line.on[0].1, line.on[1].1)
    );
}

/// A pattern file's package, held by a case with a goal of its own.
fn case_with_a_pattern() -> (Document, View) {
    let path = "../../testdata/releases/0.10.0/pattern-use.sacm.xmi";
    let path = format!("{}/{path}", env!("CARGO_MANIFEST_DIR"));
    let file = std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("setup: {error}"));
    let start = file
        .find("<sacm:Assurance")
        .unwrap_or_else(|| panic!("setup"));
    let pattern = file[start..]
        .replace("sacm:AssuranceCasePackage", "assuranceCasePackage")
        .replace(" xmlns:sacm=\"http://www.omg.org/spec/SACM/20220301\"", "")
        .replace(" xmlns:xmi=\"http://www.omg.org/spec/XMI/20131001\"", "");
    let case = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  {pattern}
  <argumentPackage xmi:id="own">
    <argumentElement xmi:type="sacm:Claim" xmi:id="own_G2">
      <description xmi:id="own_d"><content><value lang="en" content="The shell is safe" /></content></description>
      <taggedValue xmi:id="own_t"><content><value content="G2" /></content><key><value content="assuranceForge.gsn.identifier" /></key></taggedValue>
    </argumentElement>
  </argumentPackage>
</sacm:AssuranceCasePackage>"#
    );
    case_of("a case with a pattern", case.as_bytes())
}

/// The elements of a pattern the case holds are no part of its argument, even
/// one whose identifier is typed.
#[test]
fn what_a_pattern_holds_is_in_a_group_of_its_own_and_last() {
    let (document, view) = case_with_a_pattern();
    let texts = Texts::new(&document, &view, "en");
    let found = found(&texts, "G2");
    assert_eq!(
        kinds(&found, GroupKind::Identifier),
        [(Kind::Element(NodeKind::Goal), "G2")]
    );
    let last = found.groups.last().unwrap_or_else(|| panic!("found"));
    assert_eq!(last.kind, GroupKind::Patterns);
    assert_eq!(last.hits[0].identifier, "G2");
    assert_eq!(
        last.hits[0].pattern.clone(),
        Some((
            "pattern_commands".to_owned(),
            "Argument over each command".to_owned()
        ))
    );
    for group in &found.groups[..found.groups.len() - 1] {
        assert!(group.hits.iter().all(|hit| hit.pattern.is_none()));
    }
}

/// What is not in the case's file is handed in, and is found and filtered by
/// the elements it is about.
#[test]
fn a_finding_is_found_by_its_words_and_by_the_element_it_is_on() {
    let (document, view) = case(BRAKING);
    let g9 = id_of(&view, "G9");
    let mut finding = Item::new(Kind::Finding, "F12", "F12").with(
        Field::Statement,
        Some("The braking distance is not justified"),
        Some(""),
    );
    finding.on = vec![g9];
    let texts = Texts::new(&document, &view, "en").and(&[finding]);
    assert!(texts.looked().contains(&(Looked::Findings, 1)));
    let by_id = found(&texts, "f12");
    assert_eq!(
        kinds(&by_id, GroupKind::Identifier),
        [(Kind::Finding, "F12")]
    );
    let hit = &group(&by_id, GroupKind::Identifier)[0];
    assert_eq!((hit.item, hit.on[0].1.as_str()), (Some(0), "G9"));
    let filters = Filters {
        kinds: vec![Kind::Finding],
        under: vec![id_of(&view, "G7")],
        ..Filters::default()
    };
    assert_eq!(count(&filtered(&texts, "justified", &filters)), 1);
    assert_eq!(count(&filtered(&texts, "", &filters)), 1);
}

/// A case with a goal of each of `goals`, G1 and on, and the term FMEA.
fn small(goals: &[&str]) -> Texts {
    let claims: String = (1..)
        .zip(goals)
        .map(|(number, text)| {
            format!(
                r#"<argumentElement xmi:type="sacm:Claim" xmi:id="G{number}"><description xmi:id="d{number}"><content><value lang="en" content="{text}" /></content></description></argumentElement>"#
            )
        })
        .collect();
    let source = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <terminologyPackage xmi:id="terms">
    <terminologyElement xmi:type="sacm:Term" xmi:id="fmea" value="FMEA"><name lang="en" content="Failure mode and effects analysis" /></terminologyElement>
  </terminologyPackage>
  <argumentPackage xmi:id="argument">{claims}</argumentPackage>
</sacm:AssuranceCasePackage>"#
    );
    let (document, view) = case_of("small", source.as_bytes());
    Texts::new(&document, &view, "en")
}

/// The goals of each group.
fn goals(found: &Found) -> Vec<(GroupKind, Vec<&str>)> {
    let groups = found.groups.iter().map(|group| {
        let hits = group.hits.iter().filter(is_element);
        (
            group.kind,
            hits.map(|hit| hit.identifier.as_str()).collect(),
        )
    });
    groups
        .filter(|(_, hits): &(_, Vec<_>)| !hits.is_empty())
        .collect()
}

/// Why `hit` is there though it lacks a word: how, for what, and what it has.
fn through(hit: &Hit) -> Vec<(How, &str, &str)> {
    let through = hit.through.iter();
    through
        .map(|one| (one.how, one.typed.as_str(), one.found.as_str()))
        .collect()
}

#[test]
fn another_form_of_a_word_is_the_word_and_comes_after_it() {
    let texts = small(&[
        "A fault is detected",
        "No failure is left",
        "All faults are found",
        "Braking stays possible",
    ]);
    let faults = found(&texts, "faults");
    assert_eq!(
        goals(&faults),
        [(GroupKind::AllWords, vec!["G3", "G1"])],
        "never a failure"
    );
    let hits = group(&faults, GroupKind::AllWords);
    assert!(through(&hits[0]).is_empty());
    assert_eq!(through(&hits[1]), [(How::Form, "faults", "fault")]);
    assert_eq!(shown(&hits[1]), "A *fault* is detected");
    assert!(hits[1].lacks.is_empty() && faults.nowhere.is_empty());

    let brakes = found(&texts, "brakes");
    let hits = group(&brakes, GroupKind::AllWords);
    assert_eq!(through(&hits[0]), [(How::Form, "brakes", "Braking")]);
    let quoted = found(&texts, "\"faults\"");
    assert_eq!(goals(&quoted), [(GroupKind::AllWords, vec!["G3"])]);
}

#[test]
fn the_glossary_joins_a_name_and_its_text_both_ways() {
    let texts = small(&[
        "The failure mode and effects analysis of the backup is complete",
        "The FMEA is complete",
        "The analysis of each failure is complete",
    ]);
    let short = found(&texts, "FMEA complete");
    let hits = group(&short, GroupKind::AllWords);
    assert_eq!(
        goals(&short),
        [
            (GroupKind::AllWords, vec!["G2", "G1"]),
            (GroupKind::SomeWords, vec!["G3"])
        ]
    );
    assert_eq!(
        through(&hits[1]),
        [(How::Glossary, "FMEA", "Failure mode and effects analysis")]
    );
    assert_eq!(
        shown(&hits[1]),
        "The *failure mode and effects analysis* of the backup is *complete*"
    );
    let full = "failure mode and effects analysis";
    let long = found(&texts, full);
    let every = group(&long, GroupKind::AllWords);
    let every: Vec<&Hit> = every.iter().filter(is_element).collect();
    assert_eq!(every.len(), 2);
    assert_eq!(every[0].identifier, "G1");
    assert!(through(every[0]).is_empty());
    assert_eq!(
        through(every[1]),
        [(How::Glossary, "Failure mode and effects analysis", "FMEA")],
        "once, and not for each word"
    );
    // Only some of its words, or as a phrase, say nothing of the FMEA.
    for typed in ["effects analysis", "\"failure mode and effects analysis\""] {
        let found = found(&texts, typed);
        let has = |hit: &Hit| hit.identifier == "G2";
        assert!(
            !found.groups.iter().flat_map(|group| &group.hits).any(has),
            "{typed}"
        );
    }
}

#[test]
fn a_word_nowhere_brings_those_spelled_nearly_so_in_a_group_of_their_own() {
    let texts = small(&[
        "The watchdog trips at once",
        "The timing budget is met",
        "The watchdog keeps the timing",
        "Report TR-114 of 2024",
    ]);
    let typed = found(&texts, "watchdgo timing");
    assert_eq!(
        goals(&typed),
        [
            (GroupKind::SomeWords, vec!["G3", "G2"]),
            (GroupKind::Similar, vec!["G1"])
        ]
    );
    assert_eq!(typed.nowhere, ["watchdgo"], "as typed, it is not there");
    let some = group(&typed, GroupKind::SomeWords);
    assert_eq!(some[0].lacks, ["watchdgo"]);
    assert_eq!(through(&some[0]), [(How::Similar, "watchdgo", "watchdog")]);
    assert!(through(&some[1]).is_empty());
    let alike = group(&typed, GroupKind::Similar);
    assert_eq!(alike[0].lacks, ["timing"]);
    assert_eq!(shown(&alike[0]), "The *watchdog* trips at once");

    // Of a word that is there, a number and a reference, nothing is like it.
    for typed in ["timing", "TR-115", "2025", "\"watchdgo\"", "watc"] {
        let found = found(&texts, typed);
        assert!(group(&found, GroupKind::Similar).is_empty(), "{typed}");
    }
}

/// What a filter would give is counted of what is only like a word too.
#[test]
fn what_is_spelled_nearly_so_is_filtered_and_counted() {
    let texts = small(&["The watchdog trips in time"]);
    let german = Filters {
        languages: vec!["de".to_owned()],
        ..Filters::default()
    };
    let search = |filters| Search {
        reads: "en",
        limit: 5,
        filters,
        near: None,
    };
    let all = Filters::default();
    let found = |filters| {
        af_find::find(&texts, "watchdgo", search(filters)).unwrap_or_else(|_| panic!("too long"))
    };
    assert_eq!(found(&all).unfiltered, [(GroupKind::Similar, 1)]);
    assert!(found(&german).groups.is_empty());
    assert_eq!(found(&german).unfiltered, [(GroupKind::Similar, 1)]);
}

/// A mark on the diagram is of what the list has, all of it, though the list
/// shows only its first rows.
#[test]
fn what_a_diagram_draws_is_told_whatever_the_limit() {
    let texts = texts(BRAKING);
    let all = found(&texts, "sensor failure");
    let one = find(&texts, "sensor failure", "en", 1).unwrap();
    assert_eq!(all.drawn, one.drawn);
    let elements = |found: &Found| -> BTreeSet<String> {
        let hits = found.groups.iter().flat_map(|group| &group.hits);
        let hits = hits.filter(|hit| matches!(hit.kind, Kind::Element(_)));
        hits.map(|hit| hit.id.clone()).collect()
    };
    assert!(elements(&all).len() > 1);
    assert!(
        all.drawn.whole.is_empty(),
        "nothing has both the words: {:?}",
        all.drawn.whole
    );
    assert!(all.drawn.part.is_superset(&elements(&all)));

    let named = found(&texts, "G4");
    assert!(named.drawn.whole.contains(&named.groups[0].hits[0].id));
    let similar = found(&texts, "hydrualics");
    assert!(!group(&similar, GroupKind::Similar).is_empty());
    assert!(similar.drawn.whole.is_empty() && !similar.drawn.part.is_empty());
}

/// What no diagram draws is in the list alone.
#[test]
fn what_no_diagram_draws_is_not_told() {
    let texts = texts(BRAKING);
    let mut finding = Item::new(Kind::Finding, "F1", "F1");
    finding = finding.with(af_find::Field::Statement, Some("zebra crossing"), Some(""));
    let found = found(&texts.and(&[finding]), "zebra");
    assert_eq!(found.groups[0].hits[0].id, "F1");
    assert_eq!(found.drawn, af_find::Drawn::default());
}
