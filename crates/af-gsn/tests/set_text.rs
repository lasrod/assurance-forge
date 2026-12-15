//! Changing a node's identifier, name and statement against the writing
//! rules W15 to W17 of `docs/standards/sacm-gsn-mapping.md`: what is set reads
//! back, by the reading rules T1 to T3, as what was given, in the document
//! and in the file written from it.

use af_gsn::commands::{AddError, Refusal, TextField, TextSet, set_text};
use af_gsn::view::{Node, View, view};
use sacm::model::Document;
use sacm::xmi::{self, Mode, ReadOptions, WriteOptions};

const SAMPLES: [&str; 7] = [
    "assurance-forge-example.sacm.xmi",
    "sacm_example_core_argument.sacm.xmi",
    "sample.sacm.xmi",
    "open-autonomy-safety-case.updated.v2.sacm.xmi",
    "oasc-ja.sacm.xmi",
    "safety-case-sanitized-strict.sacm.xmi",
    "challenges.sacm.xmi",
];

fn read(bytes: &[u8]) -> Document {
    match xmi::read(bytes, &ReadOptions::default().with_mode(Mode::Strict)) {
        Ok(output) => output.document().clone(),
        Err(error) => panic!("setup: a strict read refused the file: {error:?}"),
    }
}

fn sample(name: &str) -> Document {
    let path = format!("{}/../../testdata/sacm/{name}", env!("CARGO_MANIFEST_DIR"));
    let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"));
    read(&bytes)
}

/// The document as the file written from it reads.
fn written(document: &Document) -> Document {
    let bytes = xmi::write(document, &WriteOptions::default())
        .unwrap_or_else(|error| panic!("the document is not written: {error:?}"));
    read(bytes.as_ref())
}

/// An AssuranceCasePackage holding one ArgumentPackage with `body`.
fn case(body: &str) -> Document {
    let text = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="p"><name content="P"/>
    {body}
  </argumentPackage>
</sacm:AssuranceCasePackage>"#
    );
    read(text.as_bytes())
}

/// Two goals joined by an inference: `g1` with a name in English, an
/// identifier tag and a description in English and Japanese; `g2` with a
/// name alone.
fn two_goals() -> Document {
    case(
        r#"<argumentElement xmi:type="sacm:Claim" xmi:id="g1">
      <name lang="en" content="Safe"/>
      <description xmi:id="d1"><content><value lang="en" content="The system is safe"/><value lang="ja" content="システムは安全である"/></content></description>
      <taggedValue xmi:id="t1"><key><value content="assuranceForge.gsn.identifier"/></key><content><value content="G1"/></content></taggedValue>
    </argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="g2"><name content="Tested"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="i1" source="g2" target="g1"><name content=""/></argumentElement>"#,
    )
}

fn node<'a>(view: &'a View, id: &str) -> &'a Node {
    view.nodes
        .iter()
        .find(|node| node.id == id)
        .unwrap_or_else(|| panic!("no node {id}"))
}

fn set(document: &mut Document, id: &str, field: TextField, text: &str, language: &str) -> TextSet {
    let before = view(document, language);
    set_text(document, &before, id, field, text, language)
        .unwrap_or_else(|error| panic!("{id} {field:?}: {error}"))
}

fn refusal(document: &mut Document, id: &str, field: TextField, text: &str) -> Refusal {
    let before = view(document, "en");
    let held = document.clone();
    let result = set_text(document, &before, id, field, text, "en");
    assert!(*document == held, "a refusal changes nothing");
    match result {
        Err(AddError::Refused(refusal)) => refusal,
        other => panic!("{id} {field:?} {text:?} was not refused: {other:?}"),
    }
}

#[test]
fn the_fixture_reads_as_the_tests_expect() {
    let document = two_goals();
    let en = view(&document, "en");
    assert_eq!(node(&en, "g1").identifier, "G1");
    assert_eq!(node(&en, "g1").name.as_deref(), Some("Safe"));
    assert_eq!(
        node(&en, "g1").statement.as_deref(),
        Some("The system is safe")
    );
    assert_eq!(node(&en, "g2").identifier, "g2");
    assert_eq!(node(&en, "g2").statement, None);
}

#[test]
fn w16_a_name_is_set_and_keeps_its_language() {
    let mut document = two_goals();
    assert!(matches!(
        set(
            &mut document,
            "g1",
            TextField::Name,
            "Acceptably safe",
            "en"
        ),
        TextSet::Changed(_)
    ));
    for document in [document.clone(), written(&document)] {
        let name = document.get("g1").and_then(|g1| g1.name()).cloned();
        let name = name.unwrap_or_default();
        assert_eq!(name.content(), Some("Acceptably safe"));
        assert_eq!(name.lang(), Some("en"));
        assert_eq!(
            node(&view(&document, "en"), "g1").name.as_deref(),
            Some("Acceptably safe")
        );
    }
}

#[test]
fn w16_a_name_can_be_emptied() {
    let mut document = two_goals();
    // Emptied in the language it has, none, it keeps none (LG6).
    set(&mut document, "g2", TextField::Name, "", "");
    let name = written(&document)
        .get("g2")
        .and_then(|g2| g2.name())
        .cloned()
        .unwrap_or_default();
    assert_eq!(name.content().unwrap_or_default(), "");
    assert_eq!(name.lang(), None, "a name the file held keeps no language");
    // Written again where there is now none, it is taken to be English.
    set(&mut document, "g2", TextField::Name, "Tested again", "en");
    let name = written(&document)
        .get("g2")
        .and_then(|g2| g2.name())
        .cloned()
        .unwrap_or_default();
    assert_eq!(name.content(), Some("Tested again"));
    assert_eq!(name.lang(), Some("en"));
}

#[test]
fn w17_a_statement_is_set_in_the_language_shown_and_the_others_stay() {
    let mut document = two_goals();
    set(
        &mut document,
        "g1",
        TextField::Statement,
        "システムは十分に安全である",
        "ja",
    );
    for document in [document.clone(), written(&document)] {
        assert_eq!(
            node(&view(&document, "ja"), "g1").statement.as_deref(),
            Some("システムは十分に安全である")
        );
        assert_eq!(
            node(&view(&document, "en"), "g1").statement.as_deref(),
            Some("The system is safe"),
            "the English value is as it was"
        );
        assert_eq!(
            document.get("g1").map(|g1| g1.descriptions().count()),
            Some(1)
        );
    }
}

#[test]
fn lg1_a_statement_in_a_language_it_does_not_hold_is_added_beside_the_others() {
    // French is not in the file: before LG1 (#837) the value shown, the
    // English one, was replaced and kept `lang="en"`. Now a French value is
    // added, and the English and the Japanese are as they were.
    let mut document = two_goals();
    set(&mut document, "g1", TextField::Statement, "Sûr", "fr");
    for document in [document.clone(), written(&document)] {
        assert_eq!(
            node(&view(&document, "en"), "g1").statement.as_deref(),
            Some("The system is safe")
        );
        assert_eq!(
            node(&view(&document, "ja"), "g1").statement.as_deref(),
            Some("システムは安全である")
        );
        assert_eq!(
            node(&view(&document, "fr"), "g1").statement.as_deref(),
            Some("Sûr")
        );
        let values = document
            .get("g1")
            .and_then(|g1| g1.descriptions().next())
            .and_then(|description| description.content().map(|c| c.values().to_vec()))
            .unwrap_or_default();
        let held: Vec<(Option<&str>, Option<&str>)> = values
            .iter()
            .map(|value| (value.lang(), value.content()))
            .collect();
        assert_eq!(
            held,
            [
                (Some("en"), Some("The system is safe")),
                (Some("ja"), Some("システムは安全である")),
                (Some("fr"), Some("Sûr")),
            ]
        );
    }
}

/// #837: the Japanese interface, a statement held in English alone. A
/// Japanese edit keeps the English and adds Japanese tagged `ja`; a name
/// typed in Japanese takes `ja` (LG6).
#[test]
fn issue_837_a_japanese_edit_of_an_english_case_keeps_the_english() {
    let mut document = case(
        r#"<argumentElement xmi:type="sacm:Claim" xmi:id="g1">
      <name lang="en" content="Safe"/>
      <description xmi:id="d1"><content><value lang="en" content="The system is safe"/></content></description>
    </argumentElement>"#,
    );
    set(
        &mut document,
        "g1",
        TextField::Statement,
        "システムは安全である",
        "ja",
    );
    set(&mut document, "g1", TextField::Name, "安全", "ja");
    for document in [document.clone(), written(&document)] {
        let g1 = document.get("g1").expect("g1");
        let values = g1
            .descriptions()
            .next()
            .and_then(|description| description.content().map(|c| c.values().to_vec()))
            .unwrap_or_default();
        let held: Vec<(Option<&str>, Option<&str>)> = values
            .iter()
            .map(|value| (value.lang(), value.content()))
            .collect();
        assert_eq!(
            held,
            [
                (Some("en"), Some("The system is safe")),
                (Some("ja"), Some("システムは安全である")),
            ]
        );
        let name = g1.name().cloned().unwrap_or_default();
        assert_eq!((name.lang(), name.content()), (Some("ja"), Some("安全")));
        // The English interface still shows the English statement.
        assert_eq!(
            node(&view(&document, "en"), "g1").statement.as_deref(),
            Some("The system is safe")
        );
    }
}

/// LG6: a name's language changes with the text or alone, as one edit.
#[test]
fn lg6_a_name_takes_the_language_chosen_and_the_same_text_is_re_tagged() {
    let mut document = two_goals();
    // The same text in another language re-tags it.
    assert!(matches!(
        set(&mut document, "g1", TextField::Name, "Safe", "ja"),
        TextSet::Changed(_)
    ));
    let name = document.get("g1").and_then(|g1| g1.name().cloned());
    assert_eq!(name.as_ref().and_then(|name| name.lang()), Some("ja"));
    // A tag of the same primary language is kept: en-GB written in en.
    let mut british = case(
        r#"<argumentElement xmi:type="sacm:Claim" xmi:id="g1"><name lang="en-GB" content="Colour"/></argumentElement>"#,
    );
    set(&mut british, "g1", TextField::Name, "Colours", "en");
    let name = british.get("g1").and_then(|g1| g1.name().cloned());
    assert_eq!(name.as_ref().and_then(|name| name.lang()), Some("en-GB"));
    // A name with no language, written in English, takes it.
    set(&mut document, "g2", TextField::Name, "Tested", "en");
    let name = document.get("g2").and_then(|g2| g2.name().cloned());
    assert_eq!(name.as_ref().and_then(|name| name.lang()), Some("en"));
}

/// LG1 and LG8: a value with no `lang` that holds a text is not known to be
/// in any language. An edit in English adds an `en` value beside it and
/// never takes it over; an empty one, as a new element has, is filled.
#[test]
fn issue_1307_a_value_with_no_language_is_edited_as_english_and_only_then_tagged() {
    let mut document = case(
        r#"<argumentElement xmi:type="sacm:Claim" xmi:id="g1">
      <name content="A"/>
      <description xmi:id="d1"><content><value content="Untagged text"/></content></description>
    </argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="g2">
      <name content="B"/>
      <description xmi:id="d2"><content><value content=""/></content></description>
    </argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="g3">
      <name content="C"/>
      <description xmi:id="d3"><content><value content="Untagged text"/></content></description>
    </argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="g4">
      <name content="D"/>
      <description xmi:id="d4"><content><value content="Untagged text"/><value lang="en" content="English"/></content></description>
    </argumentElement>"#,
    );
    // Read as English (decided on 15 December 2026): an edit in English
    // writes it, and only then is it tagged `en`.
    set(
        &mut document,
        "g1",
        TextField::Statement,
        "English text",
        "en",
    );
    set(&mut document, "g2", TextField::Statement, "New text", "en");
    // In the second language it is kept as it is, and the text added beside it (LG1).
    set(&mut document, "g3", TextField::Statement, "日本語", "ja");
    // Beside a value tagged English it is not English: that one is written.
    set(
        &mut document,
        "g4",
        TextField::Statement,
        "More English",
        "en",
    );
    let values = |id: &str| -> Vec<(Option<String>, Option<String>)> {
        document
            .get(id)
            .and_then(|element| element.descriptions().next())
            .and_then(|description| description.content().map(|c| c.values().to_vec()))
            .unwrap_or_default()
            .iter()
            .map(|value| {
                (
                    value.lang().map(str::to_owned),
                    value.content().map(str::to_owned),
                )
            })
            .collect()
    };
    assert_eq!(
        values("g1"),
        [(Some("en".to_owned()), Some("English text".to_owned()))]
    );
    assert_eq!(
        values("g2"),
        [(Some("en".to_owned()), Some("New text".to_owned()))]
    );
    assert_eq!(
        values("g3"),
        [
            (None, Some("Untagged text".to_owned())),
            (Some("ja".to_owned()), Some("日本語".to_owned())),
        ]
    );
    assert_eq!(
        values("g4"),
        [
            (None, Some("Untagged text".to_owned())),
            (Some("en".to_owned()), Some("More English".to_owned())),
        ]
    );
}

#[test]
fn w17_a_statement_with_no_description_makes_one() {
    let mut document = two_goals();
    let TextSet::Changed(mutation) = set(
        &mut document,
        "g2",
        TextField::Statement,
        "Every test passed.\nOn the bench.",
        "en",
    ) else {
        panic!("nothing changed");
    };
    assert_eq!(mutation.created_ids().len(), 1);
    for document in [document.clone(), written(&document)] {
        assert_eq!(
            node(&view(&document, "en"), "g2").statement.as_deref(),
            Some("Every test passed.\nOn the bench.")
        );
        // English is assumed for a text first written here.
        let langs: Vec<Option<String>> = document
            .get("g2")
            .and_then(|g2| g2.descriptions().next())
            .and_then(|description| description.content())
            .map(|content| {
                content
                    .values()
                    .iter()
                    .map(|value| value.lang().map(str::to_owned))
                    .collect()
            })
            .unwrap_or_default();
        assert_eq!(langs, [Some("en".to_owned())]);
    }
}

#[test]
fn w17_an_emptied_statement_reads_back_as_what_the_file_still_holds() {
    let mut document = two_goals();
    set(&mut document, "g1", TextField::Statement, "", "en");
    // The English value is empty, so T3 reads the next: the Japanese one.
    assert_eq!(
        node(&view(&document, "en"), "g1").statement.as_deref(),
        Some("システムは安全である")
    );
    // An element with no description gets none for an empty statement.
    assert!(matches!(
        set(&mut document, "g2", TextField::Statement, "", "en"),
        TextSet::Unchanged
    ));
    assert_eq!(
        document.get("g2").map(|g2| g2.descriptions().count()),
        Some(0)
    );
}

#[test]
fn w15_an_identifier_is_set_in_its_tag_or_given_one() {
    let mut document = two_goals();
    set(&mut document, "g1", TextField::Identifier, "G-TOP", "en");
    let TextSet::Changed(mutation) = set(&mut document, "g2", TextField::Identifier, "G2", "en")
    else {
        panic!("nothing changed");
    };
    assert_eq!(mutation.created_ids().len(), 1, "g2 had no tag");
    for document in [document.clone(), written(&document)] {
        let after = view(&document, "en");
        assert_eq!(node(&after, "g1").identifier, "G-TOP");
        assert_eq!(node(&after, "g2").identifier, "G2");
        assert_eq!(
            document.get("g1").map(|g1| g1.tagged_values().count()),
            Some(1),
            "the tag is changed, not made again"
        );
        // The SACM ids, which the relationship names, are as they were.
        assert_eq!(after.edges.len(), 1);
    }
}

#[test]
fn w15_an_identifier_that_is_empty_or_taken_is_refused() {
    let mut document = two_goals();
    for empty in ["", "  "] {
        assert_eq!(
            refusal(&mut document, "g1", TextField::Identifier, empty),
            Refusal::IdentifierEmpty
        );
    }
    // Another node's identifier: its tag, or its SACM id.
    assert_eq!(
        refusal(&mut document, "g2", TextField::Identifier, "G1"),
        Refusal::IdentifierTaken
    );
    assert_eq!(
        refusal(&mut document, "g1", TextField::Identifier, "g2"),
        Refusal::IdentifierTaken
    );
    // An element the view does not draw as a node keeps its id to itself.
    assert_eq!(
        refusal(&mut document, "g1", TextField::Identifier, "i1"),
        Refusal::IdentifierTaken
    );
    // Its own SACM id is its own.
    assert!(matches!(
        set(&mut document, "g1", TextField::Identifier, "g1", "en"),
        TextSet::Changed(_)
    ));
}

#[test]
fn the_text_it_already_has_changes_nothing() {
    let mut document = two_goals();
    let held = document.clone();
    // Each in the language it is held in: g2's name has none (LG6).
    for (id, field, text, language) in [
        ("g1", TextField::Identifier, "G1", "en"),
        ("g1", TextField::Name, "Safe", "en"),
        ("g1", TextField::Statement, "The system is safe", "en"),
        ("g1", TextField::Statement, "システムは安全である", "ja"),
        ("g2", TextField::Name, "Tested", ""),
    ] {
        assert!(
            matches!(
                set(&mut document, id, field, text, language),
                TextSet::Unchanged
            ),
            "{id} {field:?}"
        );
    }
    assert!(document == held);
}

#[test]
fn only_a_node_of_the_diagram_has_its_text_set() {
    let mut document = two_goals();
    for id in ["i1", "p", "d1", "nothing"] {
        assert_eq!(
            refusal(&mut document, id, TextField::Name, "x"),
            Refusal::NotANode
        );
    }
}

/// On a few nodes of every sample, in both languages: each text reads back
/// as set, in the document and in the file written from it; nothing else of
/// the view changes; and the document is as valid as it was.
#[test]
fn every_text_reads_back_as_set_on_every_sample() {
    let mut checked = 0;
    for name in SAMPLES {
        let document = sample(name);
        let diagnostics = sacm::validation::validate(&document).len();
        for language in ["en", "ja"] {
            let before = view(&document, language);
            let step = (before.nodes.len() / 6).max(1);
            for target in before.nodes.iter().step_by(step) {
                for (field, text) in [
                    (TextField::Identifier, "Z-new-1"),
                    (TextField::Name, "A new name"),
                    (TextField::Statement, "A new statement.\n二行目。"),
                ] {
                    let what = format!("{name} {language} {} {field:?}", target.id);
                    let mut edited = document.clone();
                    let result = set_text(&mut edited, &before, &target.id, field, text, language);
                    if matches!(result, Err(AddError::Refused(Refusal::TextIsExpression))) {
                        assert!(edited == document, "{what}");
                        continue;
                    }
                    assert!(
                        matches!(result, Ok(TextSet::Changed(_))),
                        "{what}: {result:?}"
                    );
                    assert_eq!(
                        sacm::validation::validate(&edited).len(),
                        diagnostics,
                        "{what}"
                    );
                    for edited in [edited.clone(), written(&edited)] {
                        let after = view(&edited, language);
                        assert_eq!(after.nodes.len(), before.nodes.len(), "{what}");
                        assert_eq!(after.edges, before.edges, "{what}");
                        assert_eq!(after.findings, before.findings, "{what}");
                        for (was, is) in before.nodes.iter().zip(&after.nodes) {
                            let mut expected = was.clone();
                            if was.id == target.id {
                                match field {
                                    TextField::Identifier => expected.identifier = text.to_owned(),
                                    // Written in the language given, which
                                    // its `lang` says (#1171).
                                    TextField::Name => {
                                        expected.name = Some(text.to_owned());
                                        expected.name_language = Some(language.to_owned());
                                    }
                                    TextField::Statement => {
                                        expected.statement = Some(text.to_owned());
                                        expected.statement_language = Some(language.to_owned());
                                    }
                                    // Not set here: a ball's label is an
                                    // edge's (tests/set_multiplicity.rs).
                                    // A pattern's (tests/pattern_description.rs).
                                    TextField::MultiplicityLabel | TextField::Participant => {}
                                }
                            }
                            assert_eq!(*is, expected, "{what}");
                        }
                    }
                    checked += 1;
                }
            }
        }
    }
    assert!(checked > 100, "only {checked} texts were set");
}

#[test]
fn w15_an_identifier_is_set_without_the_space_around_it() {
    let mut document = two_goals();
    // With its space, G1 would read as another identifier than g1's.
    assert_eq!(
        refusal(&mut document, "g2", TextField::Identifier, " G1 "),
        Refusal::IdentifierTaken
    );
    set(&mut document, "g2", TextField::Identifier, "  G2\t", "en");
    assert_eq!(node(&view(&document, "en"), "g2").identifier, "G2");
    // The same identifier with space around it is no change.
    assert!(matches!(
        set(&mut document, "g2", TextField::Identifier, "G2 ", "en"),
        TextSet::Unchanged
    ));
}

/// L8: a statement that is a term (an `ExpressionLangString`) reads as the
/// term, in either language; in its language, leaving it as it reads
/// changes nothing. In the
/// term's language, `en`, any other text is refused (AF-EDIT-014), since it
/// would replace the term. In another (LG1), a text is a value of its own,
/// added beside the term, which is kept; an empty one there changes
/// nothing.
#[test]
fn l8_a_statement_that_is_a_term_is_shown_and_not_edited_as_text() {
    for language in ["en", "ja"] {
        let mut document = sample("terms.sacm.xmi");
        let before = document.clone();
        let shown = view(&document, language);
        let statement = shown
            .nodes
            .iter()
            .find(|node| node.id == "G3")
            .and_then(|node| node.statement.clone());
        assert_eq!(statement.as_deref(), Some("ODD"), "{language}");
        // In the term's own language, the text it reads as is no change.
        assert!(
            matches!(
                set_text(
                    &mut document,
                    &shown,
                    "G3",
                    TextField::Statement,
                    "ODD",
                    "en"
                ),
                Ok(TextSet::Unchanged)
            ),
            "{language}"
        );
        let emptied = set_text(
            &mut document,
            &shown,
            "G3",
            TextField::Statement,
            "",
            language,
        );
        if language == "en" {
            assert!(
                matches!(emptied, Err(AddError::Refused(Refusal::TextIsExpression))),
                "{emptied:?}"
            );
        } else {
            assert!(matches!(emptied, Ok(TextSet::Unchanged)), "{emptied:?}");
        }
        assert!(document == before, "{language}");
        let result = set_text(
            &mut document,
            &shown,
            "G3",
            TextField::Statement,
            "Operational design domain",
            language,
        );
        if language == "en" {
            assert!(
                matches!(result, Err(AddError::Refused(Refusal::TextIsExpression))),
                "{result:?}"
            );
            assert!(document == before);
        } else {
            assert!(matches!(result, Ok(TextSet::Changed(_))), "{result:?}");
            let values = document
                .get("G3")
                .and_then(|g3| g3.descriptions().next())
                .and_then(|description| description.content().map(|c| c.values().to_vec()))
                .unwrap_or_default();
            assert_eq!(values.len(), 2);
            assert!(values[0].is_expression_lang_string(), "the term is kept");
            assert_eq!(
                (values[1].lang(), values[1].content()),
                (Some("ja"), Some("Operational design domain"))
            );
        }
    }
}
