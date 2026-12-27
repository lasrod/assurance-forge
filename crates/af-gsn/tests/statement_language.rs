//! A statement's language changed, and one of its texts removed (#1307,
//! W94): one SACM edit of the node's first description each, the other
//! values kept as they are, in their places. Each refusal leaves the
//! document as it was; each change is written and read back strictly, with
//! nothing else changed; a text cleared or removed leaves no empty value.

use af_gsn::commands::{
    AddError, Refusal, TextField, TextSet, remove_statement_text, set_statement_language, set_text,
};
use af_terms::text::WhenHeld;
use sacm::model::Document;
use sacm::xmi::{self, Mode, ReadOptions, WriteOptions};

/// G2 in English, German, French and no language; G3 in English only; G4's
/// text in no language alone; G5 a term's text (L8); a choice; an away goal.
const CASE: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name lang="en" content="Case"/>
  <argumentPackage xmi:id="p"><name lang="en" content="P"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G2">
      <name lang="en" content="Stops"/>
      <description xmi:id="d_G2"><content><value lang="en" content="Der Anhalteweg wird eingehalten."/><value lang="de" content="The stopping distance is met."/><value lang="fr" content="La distance est respectée."/><value content="Stops in time."/></content></description>
    </argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G3">
      <name lang="en" content="Wet"/>
      <description xmi:id="d_G3"><content><value lang="en" content="Auf nasser Straße."/></content></description>
    </argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G4">
      <name content="Dry"/>
      <description xmi:id="d_G4"><content><value content="On a dry road."/></content></description>
    </argumentElement>
  </argumentPackage>
</sacm:AssuranceCasePackage>"#;

fn strict(text: &str) -> Document {
    let read = xmi::read(
        text.as_bytes(),
        &ReadOptions::default().with_mode(Mode::Strict),
    )
    .unwrap_or_else(|error| panic!("a strict read refused it: {error:?}"));
    assert!(read.diagnostics().is_empty(), "{:?}", read.diagnostics());
    read.document().clone()
}

fn written(document: &Document) -> String {
    xmi::write(document, &WriteOptions::default()).expect("written")
}

/// The `(lang, content)` of each value of `id`'s statement; none for none.
fn statement(document: &Document, id: &str) -> Vec<(Option<String>, String)> {
    document
        .get(id)
        .and_then(|element| element.descriptions().next())
        .and_then(|description| description.content())
        .map(|content| {
            content
                .values()
                .iter()
                .map(|value| {
                    (
                        value.lang().map(str::to_owned),
                        value.content().unwrap_or_default().to_owned(),
                    )
                })
                .collect()
        })
        .unwrap_or_default()
}

fn of(pairs: &[(Option<&str>, &str)]) -> Vec<(Option<String>, String)> {
    pairs
        .iter()
        .map(|(lang, content)| (lang.map(str::to_owned), (*content).to_owned()))
        .collect()
}

fn changed(result: Result<TextSet, AddError>) {
    assert!(matches!(result, Ok(TextSet::Changed(_))), "{result:?}");
}

fn refused(result: Result<TextSet, AddError>) -> Refusal {
    match result {
        Err(AddError::Refused(refusal)) => refusal,
        other => panic!("not refused: {other:?}"),
    }
}

/// Re-tags in `document` as the view of it now draws it.
fn retag(
    document: &mut Document,
    id: &str,
    from: &str,
    to: &str,
    when: WhenHeld,
) -> Result<TextSet, AddError> {
    let view = af_gsn::view::view(document, "en");
    set_statement_language(document, &view, id, from, to, when)
}

fn remove(document: &mut Document, id: &str, from: &str) -> Result<TextSet, AddError> {
    let view = af_gsn::view::view(document, "en");
    remove_statement_text(document, &view, id, from)
}

/// The German typed into the English field and the English into the German
/// one: swapped in one edit, and only that description's line changes.
#[test]
fn issue_1307_texts_in_each_others_language_are_swapped() {
    let mut document = strict(CASE);
    let before = written(&document);
    changed(retag(&mut document, "G2", "en", "de", WhenHeld::Swap));
    assert_eq!(
        statement(&document, "G2"),
        of(&[
            (Some("de"), "Der Anhalteweg wird eingehalten."),
            (Some("en"), "The stopping distance is met."),
            (Some("fr"), "La distance est respectée."),
            (None, "Stops in time."),
        ])
    );
    let after = written(&document);
    let lines = |text: &str| text.lines().map(str::to_owned).collect::<Vec<_>>();
    let (was, now) = (lines(&before), lines(&after));
    assert_eq!(was.len(), now.len());
    let differ: Vec<usize> = (0..was.len()).filter(|at| was[*at] != now[*at]).collect();
    assert!(differ.len() <= 2, "{differ:?}\n{after}");
    assert_eq!(statement(&strict(&after), "G2"), statement(&document, "G2"));
}

/// A move to a language held is refused unless asked to swap or replace;
/// a replace deletes the text there.
#[test]
fn a_move_onto_a_text_is_refused_unasked_and_replaces_when_asked() {
    let mut document = strict(CASE);
    let before = written(&document);
    assert_eq!(
        refused(retag(&mut document, "G2", "en", "de", WhenHeld::Refuse)),
        Refusal::LanguageHeld
    );
    assert_eq!(written(&document), before);
    changed(retag(&mut document, "G2", "en", "de", WhenHeld::Replace));
    assert_eq!(
        statement(&document, "G2"),
        of(&[
            (Some("de"), "Der Anhalteweg wird eingehalten."),
            (Some("fr"), "La distance est respectée."),
            (None, "Stops in time."),
        ])
    );
}

/// English moved to German where German has none; a row in French made the
/// English text, replacing it; the row in no language removed.
#[test]
fn a_text_moves_a_row_is_made_english_and_one_is_removed() {
    let mut document = strict(CASE);
    changed(retag(&mut document, "G3", "en", "de", WhenHeld::Refuse));
    assert_eq!(
        statement(&document, "G3"),
        of(&[(Some("de"), "Auf nasser Straße.")])
    );
    changed(retag(&mut document, "G2", "fr", "en", WhenHeld::Replace));
    changed(remove(&mut document, "G2", ""));
    assert_eq!(
        statement(&document, "G2"),
        of(&[
            (Some("en"), "La distance est respectée."),
            (Some("de"), "The stopping distance is met."),
        ])
    );
    // Already in it: nothing changes; a language it has no text in: refused.
    assert!(matches!(
        retag(&mut document, "G2", "en", "en", WhenHeld::Refuse),
        Ok(TextSet::Unchanged)
    ));
    assert_eq!(
        refused(remove(&mut document, "G2", "fr")),
        Refusal::TextNotHeld
    );
    assert_eq!(
        refused(retag(&mut document, "G2", "sv", "en", WhenHeld::Refuse)),
        Refusal::TextNotHeld
    );
    // Not a node; a text in no language alone, read as English, tagged as it is moved.
    assert_eq!(refused(remove(&mut document, "p", "en")), Refusal::NotANode);
    changed(retag(&mut document, "G4", "en", "de", WhenHeld::Refuse));
    assert_eq!(
        statement(&document, "G4"),
        of(&[(Some("de"), "On a dry road.")])
    );
}

/// The last text removed takes the description with it, and a field cleared
/// deletes its value: no empty value and no empty description are written.
#[test]
fn issue_1307_a_text_cleared_or_removed_leaves_no_empty_value() {
    let mut document = strict(CASE);
    let view = af_gsn::view::view(&document, "en");
    changed(set_text(
        &mut document,
        &view,
        "G2",
        TextField::Statement,
        "",
        "de",
    ));
    assert_eq!(statement(&document, "G2").len(), 3);
    changed(remove(&mut document, "G3", "en"));
    let view = af_gsn::view::view(&document, "en");
    changed(set_text(
        &mut document,
        &view,
        "G4",
        TextField::Statement,
        "",
        "en",
    ));
    let xmi = written(&document);
    assert!(!xmi.contains(r#"content="""#), "{xmi}");
    assert!(!xmi.contains("d_G3"), "{xmi}");
    assert!(!xmi.contains("d_G4"), "{xmi}");
    assert!(!xmi.contains("The stopping distance is met."), "{xmi}");
    let read = strict(&xmi);
    assert!(statement(&read, "G3").is_empty());
    // With no statement, nothing is held to move or remove.
    assert_eq!(
        refused(remove(&mut document, "G3", "en")),
        Refusal::TextNotHeld
    );
}

/// Where a description's values carry ids, which an edit keeps by position,
/// a value removed is kept emptied in its place, so no id moves onto
/// another language's text (W46's rule); with none, it goes.
#[test]
fn issue_1307_a_removed_value_keeps_the_ids_of_the_others_in_place() {
    let case = CASE.replace(
        r#"<description xmi:id="d_G2"><content><value lang="en" content="Der Anhalteweg wird eingehalten."/><value lang="de" content="The stopping distance is met."/>"#,
        r#"<description xmi:id="d_G2"><content><value lang="en" content="Der Anhalteweg wird eingehalten."/><value xmi:id="v_de" lang="de" content="The stopping distance is met."/>"#,
    );
    let mut document = strict(&case);
    changed(remove(&mut document, "G2", "en"));
    for document in [&document, &strict(&written(&document))] {
        assert_eq!(
            statement(document, "G2"),
            of(&[
                (Some("en"), ""),
                (Some("de"), "The stopping distance is met."),
                (Some("fr"), "La distance est respectée."),
                (None, "Stops in time."),
            ])
        );
        assert_eq!(
            document
                .get("d_G2")
                .map(|d| d.content_value_ids()[1].clone()),
            Some(Some("v_de".into()))
        );
    }
    // After the value with the id, nothing moves: the French one goes.
    changed(remove(&mut document, "G2", "fr"));
    assert_eq!(
        statement(&document, "G2"),
        of(&[
            (Some("en"), ""),
            (Some("de"), "The stopping distance is met."),
            (None, "Stops in time."),
        ])
    );
}

#[test]
fn issue_1757_a_text_that_replaces_another_leaves_one_value_of_its_language() {
    // G2's German text is English: made English over the English one, each
    // value with an id. The German value's place is what is left empty, so
    // `v_en` still names the English text and no language holds two (SACM
    // 2.3 §8.5).
    let case = CASE.replace(
        r#"<description xmi:id="d_G2"><content><value lang="en" content="Der Anhalteweg wird eingehalten."/><value lang="de" content="The stopping distance is met."/>"#,
        r#"<description xmi:id="d_G2"><content><value xmi:id="v_en" lang="en" content="Der Anhalteweg wird eingehalten."/><value xmi:id="v_de" lang="de" content="The stopping distance is met."/>"#,
    );
    assert_ne!(case, CASE, "setup");
    let mut document = strict(&case);
    changed(retag(&mut document, "G2", "de", "en", WhenHeld::Replace));
    for document in [&document, &strict(&written(&document))] {
        assert_eq!(
            statement(document, "G2"),
            of(&[
                (Some("en"), "The stopping distance is met."),
                (Some("de"), ""),
                (Some("fr"), "La distance est respectée."),
                (None, "Stops in time."),
            ])
        );
        let ids = document
            .get("d_G2")
            .map(|description| description.content_value_ids()[..2].to_vec());
        assert_eq!(ids, Some(vec![Some("v_en".into()), Some("v_de".into())]));
    }
}
