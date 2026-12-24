//! The description of a line's relationship set (W109, #1603), as a node's
//! statement is written (W17, LG1): made, written into, added beside the
//! others, and removed with its last value. What the view draws is as it
//! was, and each change is written and read back strictly.

use af_gsn::commands::{AddError, Refusal, TextField, TextSet, set_text, text_values};
use af_gsn::view::view;
use sacm::model::Document;
use sacm::xmi::{self, Mode, ReadOptions, WriteOptions};

/// I1 has no description, I2 one in two languages, I3 a further one.
const CASE: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <argumentPackage xmi:id="arg">
    <argumentElement xmi:type="sacm:Claim" xmi:id="G1"><name content="G1"/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G2"><name content="G2"/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G3"><name content="G3"/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G4"><name content="G4"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="I1" source="G2" target="G1"/>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="I2" source="G3" target="G2">
      <description xmi:id="d2"><content><value lang="en" content="Why."/><value lang="ja" content="理由。"/></content></description>
    </argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="I3" source="G4" target="G2">
      <description xmi:id="d3"><content><value lang="en" content="First."/></content></description>
      <description xmi:id="d4"><content><value lang="en" content="Second."/></content></description>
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

fn set(
    document: &mut Document,
    id: &str,
    field: TextField,
    text: &str,
    language: &str,
) -> Result<TextSet, AddError> {
    let now = view(document, "en");
    set_text(document, &now, id, field, text, language)
}

/// The description's values of the line `id`, read back as the next session opens them.
fn values(document: &Document, id: &str) -> Vec<(String, String)> {
    text_values(&strict(&written(document)), id, TextField::Statement)
        .iter()
        .map(|value| {
            (
                value.lang().unwrap_or_default().to_owned(),
                value.content().unwrap_or_default().to_owned(),
            )
        })
        .collect()
}

fn pair(lang: &str, text: &str) -> (String, String) {
    (lang.to_owned(), text.to_owned())
}

#[test]
fn w109_a_lines_description_is_made_and_nothing_drawn_changes() {
    let mut document = strict(CASE);
    let before = view(&document, "en");
    let made = set(
        &mut document,
        "I1",
        TextField::Statement,
        "Each part.",
        "en",
    );
    assert!(matches!(made, Ok(TextSet::Changed(_))), "{made:?}");
    assert_eq!(values(&document, "I1"), [pair("en", "Each part.")]);
    let after = view(&document, "en");
    assert_eq!(before.nodes, after.nodes);
    assert_eq!(before.edges, after.edges);
    let again = set(
        &mut document,
        "I1",
        TextField::Statement,
        "Each part.",
        "en",
    );
    assert!(matches!(again, Ok(TextSet::Unchanged)), "{again:?}");
}

#[test]
fn w109_each_language_is_written_beside_the_other_and_the_last_removes_it() {
    let mut document = strict(CASE);
    set(&mut document, "I2", TextField::Statement, "根拠。", "ja").expect("set");
    assert_eq!(
        values(&document, "I2"),
        [pair("en", "Why."), pair("ja", "根拠。")]
    );
    set(&mut document, "I2", TextField::Statement, "", "en").expect("set");
    set(&mut document, "I2", TextField::Statement, "", "ja").expect("set");
    assert!(values(&document, "I2").is_empty());
    assert!(!written(&document).contains("d2"), "no empty description");
}

#[test]
fn w109_one_cleared_before_a_further_one_keeps_its_place() {
    let mut document = strict(CASE);
    set(&mut document, "I3", TextField::Statement, "", "en").expect("set");
    // The second is not read as the first.
    assert_eq!(values(&document, "I3"), [pair("en", "")]);
    assert!(written(&document).contains("Second."));
}

#[test]
fn w109_what_is_refused_leaves_the_document_as_it_was() {
    let mut document = strict(CASE);
    let before = written(&document);
    for (id, field, text, refusal) in [
        // A line has no identifier or name to set here, nor a ball's label.
        ("I2", TextField::Name, "Name", Refusal::NotANode),
        ("I2", TextField::Identifier, "L1", Refusal::NotANode),
        ("I2", TextField::MultiplicityLabel, "n", Refusal::NotANode),
        // What no line is drawn for.
        ("arg", TextField::Statement, "Text", Refusal::NotANode),
    ] {
        let refused = set(&mut document, id, field, text, "en");
        assert!(
            matches!(&refused, Err(AddError::Refused(given)) if *given == refusal),
            "{id} {field:?}: {refused:?}"
        );
    }
    assert_eq!(written(&document), before);
}
