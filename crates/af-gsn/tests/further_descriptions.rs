//! A node's further descriptions, those after its statement (#1364, W97 to
//! W99): each added, edited and removed as one SACM edit, in the languages
//! the statement is written in (LG1 to LG7), the others kept as they are, in
//! their places. Each refusal leaves the document as it was; each change is
//! written and read back strictly, keeping the descriptions' order and
//! languages.

use af_gsn::commands::{
    AddError, Refusal, TextField, TextSet, add_description, descriptions_refusal,
    further_descriptions, remove_description, set_description_text, set_text,
};
use sacm::model::Document;
use sacm::xmi::{self, Mode, ReadOptions, WriteOptions};

/// G1 with a statement and two further descriptions, in English and
/// Japanese, the second with a value in no language; G2 with a statement
/// alone; G3 with none.
const CASE: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name lang="en" content="Case"/>
  <argumentPackage xmi:id="p"><name lang="en" content="P"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G1">
      <name lang="en" content="Safe"/>
      <description xmi:id="d1"><content><value lang="en" content="The vehicle is safe."/><value lang="ja" content="車両は安全である。"/></content></description>
      <description xmi:id="d2"><content><value lang="en" content="Top-level claim"/><value lang="ja" content="最上位の主張"/></content></description>
      <description xmi:id="d3"><content><value content="Untagged note"/></content></description>
    </argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G2">
      <name lang="en" content="Stops"/>
      <description xmi:id="d4"><content><value lang="en" content="It stops in time."/></content></description>
    </argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G3">
      <name lang="en" content="Bare"/>
    </argumentElement>
  </argumentPackage>
</sacm:AssuranceCasePackage>"#;

/// Read strictly, with no diagnostic: a second description is read as the
/// model allows it (`0..*`); only validation reports SACM 2.3's text's
/// bound, as SACM-MULT-001, a warning (the mapping record's T2/T3 note).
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

/// Each further description of `id` as `(lang, content)` pairs.
fn further(document: &Document, id: &str) -> Vec<Vec<(Option<String>, String)>> {
    further_descriptions(document, id)
        .into_iter()
        .map(|values| {
            values
                .iter()
                .map(|value| {
                    (
                        value.lang().map(str::to_owned),
                        value.content().unwrap_or_default().to_owned(),
                    )
                })
                .collect()
        })
        .collect()
}

fn of(groups: &[&[(Option<&str>, &str)]]) -> Vec<Vec<(Option<String>, String)>> {
    groups
        .iter()
        .map(|pairs| {
            pairs
                .iter()
                .map(|(lang, content)| (lang.map(str::to_owned), (*content).to_owned()))
                .collect()
        })
        .collect()
}

/// The statement of `id`: its first description's values.
fn statement(document: &Document, id: &str) -> Vec<(Option<String>, String)> {
    af_gsn::commands::text_values(document, id, TextField::Statement)
        .iter()
        .map(|value| {
            (
                value.lang().map(str::to_owned),
                value.content().unwrap_or_default().to_owned(),
            )
        })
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

fn add(document: &mut Document, id: &str, text: &str, language: &str) -> Result<TextSet, AddError> {
    let view = af_gsn::view::view(document, "en");
    add_description(document, &view, id, text, language)
}

fn set(
    document: &mut Document,
    id: &str,
    index: usize,
    text: &str,
    language: &str,
) -> Result<TextSet, AddError> {
    let view = af_gsn::view::view(document, "en");
    set_description_text(document, &view, id, index, text, language)
}

fn remove(document: &mut Document, id: &str, index: usize) -> Result<TextSet, AddError> {
    let view = af_gsn::view::view(document, "en");
    remove_description(document, &view, id, index)
}

/// They are read in the file's order, each with every language it holds;
/// the statement is not one of them.
#[test]
fn issue_1364_the_further_descriptions_are_read_in_order() {
    let document = strict(CASE);
    assert_eq!(
        further(&document, "G1"),
        of(&[
            &[
                (Some("en"), "Top-level claim"),
                (Some("ja"), "最上位の主張")
            ],
            &[(None, "Untagged note")],
        ])
    );
    assert!(further(&document, "G2").is_empty());
    assert!(further(&document, "G3").is_empty());
    assert!(further(&document, "nothing").is_empty());
}

/// W97: one added after the others, in the language given; then its other
/// language set beside it (W98). The statement is never touched.
#[test]
fn issue_1364_a_description_is_added_after_the_others_and_its_second_language_set() {
    let mut document = strict(CASE);
    let statement_before = statement(&document, "G1");
    changed(add(&mut document, "G1", "Scope: public roads", "en"));
    changed(set(&mut document, "G1", 3, "範囲：公道", "ja"));
    assert_eq!(
        further(&document, "G1"),
        of(&[
            &[
                (Some("en"), "Top-level claim"),
                (Some("ja"), "最上位の主張")
            ],
            &[(None, "Untagged note")],
            &[
                (Some("en"), "Scope: public roads"),
                (Some("ja"), "範囲：公道")
            ],
        ])
    );
    assert_eq!(statement(&document, "G1"), statement_before);
    // A node with a statement alone takes its first further one.
    changed(add(&mut document, "G2", "絶対に止まる", "ja"));
    assert_eq!(
        further(&document, "G2"),
        of(&[&[(Some("ja"), "絶対に止まる")]])
    );
    // An empty text adds nothing.
    assert!(matches!(
        add(&mut document, "G2", "", "en"),
        Ok(TextSet::Unchanged)
    ));
    assert_eq!(further(&document, "G2").len(), 1);
}

/// W98 as W17 writes the first (LG1): the value in the language written,
/// or added beside the others; a text with no language read as English is
/// written as English and then tagged (#1307); the same text changes
/// nothing; a cleared language drops its value, and the last one the
/// description.
#[test]
fn issue_1364_a_further_description_is_written_per_language() {
    let mut document = strict(CASE);
    changed(set(&mut document, "G1", 1, "最上位の安全主張", "ja"));
    changed(set(&mut document, "G1", 2, "A note", "en"));
    changed(set(&mut document, "G1", 2, "注記", "ja"));
    assert_eq!(
        further(&document, "G1"),
        of(&[
            &[
                (Some("en"), "Top-level claim"),
                (Some("ja"), "最上位の安全主張")
            ],
            &[(Some("en"), "A note"), (Some("ja"), "注記")],
        ])
    );
    assert!(matches!(
        set(&mut document, "G1", 2, "A note", "en"),
        Ok(TextSet::Unchanged)
    ));
    // Cleared: its value goes, then, with the last, the description.
    changed(set(&mut document, "G1", 1, "", "ja"));
    assert_eq!(
        further(&document, "G1")[0],
        of(&[&[(Some("en"), "Top-level claim")]])[0]
    );
    changed(set(&mut document, "G1", 1, "", "en"));
    assert_eq!(
        further(&document, "G1"),
        of(&[&[(Some("en"), "A note"), (Some("ja"), "注記")]])
    );
    let xmi = written(&document);
    assert!(!xmi.contains(r#"content="""#), "{xmi}");
    assert!(!xmi.contains(r#"xmi:id="d2""#), "{xmi}");
}

/// W99: removed with every language it holds; those after it move up, and
/// the statement stays.
#[test]
fn issue_1364_a_further_description_is_removed_whole() {
    let mut document = strict(CASE);
    let statement_before = statement(&document, "G1");
    changed(remove(&mut document, "G1", 1));
    assert_eq!(further(&document, "G1"), of(&[&[(None, "Untagged note")]]));
    assert_eq!(statement(&document, "G1"), statement_before);
    changed(remove(&mut document, "G1", 1));
    assert!(further(&document, "G1").is_empty());
    assert_eq!(statement(&document, "G1"), statement_before);
}

/// Each refusal, with the document unchanged: the statement's place (0)
/// and a place past the last (AF-EDIT-136); an add to a node with no
/// statement (AF-EDIT-137); no node (AF-EDIT-011).
#[test]
fn issue_1364_what_cannot_be_done_correctly_is_refused() {
    let mut document = strict(CASE);
    let before = written(&document);
    assert_eq!(
        refused(set(&mut document, "G1", 0, "Over the statement", "en")),
        Refusal::NoFurtherDescription
    );
    assert_eq!(
        refused(remove(&mut document, "G1", 0)),
        Refusal::NoFurtherDescription
    );
    assert_eq!(
        refused(set(&mut document, "G1", 3, "Past the last", "en")),
        Refusal::NoFurtherDescription
    );
    assert_eq!(
        refused(remove(&mut document, "G2", 1)),
        Refusal::NoFurtherDescription
    );
    assert_eq!(
        refused(add(&mut document, "G3", "No statement yet", "en")),
        Refusal::NoStatement
    );
    assert_eq!(
        refused(add(&mut document, "p", "A module", "en")),
        Refusal::NotANode
    );
    assert_eq!(
        refused(remove(&mut document, "nothing", 1)),
        Refusal::NotANode
    );
    assert_eq!(written(&document), before);
    // Once the statement is set, one can be added.
    let view = af_gsn::view::view(&document, "en");
    changed(set_text(
        &mut document,
        &view,
        "G3",
        TextField::Statement,
        "Bare no more",
        "en",
    ));
    changed(add(&mut document, "G3", "Now a second", "en"));
    assert_eq!(
        further(&document, "G3"),
        of(&[&[(Some("en"), "Now a second")]])
    );
}

/// A choice's one text is its label (W84, AF-EDIT-114), and an away
/// element's texts are the cited element's (W62, AF-EDIT-067): neither
/// takes a further description, and each refusal changes nothing.
#[test]
fn issue_1364_a_choice_and_an_away_element_are_refused() {
    for (sample, kind_wanted) in [
        ("pattern-choice.sacm.xmi", Refusal::AtChoice),
        ("modular.sacm.xmi", Refusal::AwayRepeats),
    ] {
        let path = format!(
            "{}/../../testdata/sacm/{sample}",
            env!("CARGO_MANIFEST_DIR")
        );
        let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("{path}: {error}"));
        let mut document = xmi::read(&bytes, &ReadOptions::default())
            .unwrap_or_else(|error| panic!("{sample}: {error:?}"))
            .document()
            .clone();
        let view = af_gsn::view::view(&document, "en");
        let node = view
            .nodes
            .iter()
            .find(|node| match kind_wanted {
                Refusal::AtChoice => node.kind == af_gsn::view::NodeKind::Choice,
                _ => node.away.is_some(),
            })
            .unwrap_or_else(|| panic!("{sample}: no such node"))
            .id
            .clone();
        assert_eq!(
            descriptions_refusal(&document, &view, &node),
            Some(kind_wanted),
            "{sample}"
        );
        let before = written(&document);
        assert_eq!(
            refused(add_description(&mut document, &view, &node, "More", "en")),
            kind_wanted
        );
        assert_eq!(
            refused(set_description_text(
                &mut document,
                &view,
                &node,
                1,
                "More",
                "en"
            )),
            kind_wanted
        );
        assert_eq!(
            refused(remove_description(&mut document, &view, &node, 1)),
            kind_wanted
        );
        assert_eq!(written(&document), before, "{sample}");
    }
}

/// Written and read back strictly: the descriptions keep their order,
/// their languages and the statement first; the file is otherwise as it
/// was.
#[test]
fn issue_1364_further_descriptions_round_trip_in_order_and_language() {
    let mut document = strict(CASE);
    changed(add(&mut document, "G1", "Third added", "en"));
    changed(set(&mut document, "G1", 3, "三番目", "ja"));
    changed(set(
        &mut document,
        "G1",
        1,
        "Top-level claim, revised",
        "en",
    ));
    changed(remove(&mut document, "G1", 2));
    let expected = of(&[
        &[
            (Some("en"), "Top-level claim, revised"),
            (Some("ja"), "最上位の主張"),
        ],
        &[(Some("en"), "Third added"), (Some("ja"), "三番目")],
    ]);
    assert_eq!(further(&document, "G1"), expected);
    let xmi = written(&document);
    let read = strict(&xmi);
    assert_eq!(further(&read, "G1"), expected);
    assert_eq!(statement(&read, "G1"), statement(&document, "G1"));
    // The first description, the statement, comes first in the file.
    let first = xmi.find("The vehicle is safe.").expect("statement");
    let second = xmi.find("Top-level claim, revised").expect("second");
    let third = xmi.find("Third added").expect("third");
    assert!(first < second && second < third, "{xmi}");
    assert_eq!(written(&read), xmi);
}

/// The statement's last text is not cleared or removed while further
/// descriptions follow it: its description deleted, the next would become
/// the statement the diagram draws, which changes the argument unasked
/// (AF-EDIT-138; review of #1376). One of its two texts still goes, and
/// with no further description the last goes with its description (W17).
#[test]
fn issue_1364_a_statement_is_not_emptied_while_descriptions_follow_it() {
    let mut document = strict(CASE);
    let before = written(&document);
    let view = af_gsn::view::view(&document, "en");
    // G1's English cleared: its Japanese stays the statement.
    changed(set_text(
        &mut document,
        &view,
        "G1",
        TextField::Statement,
        "",
        "en",
    ));
    assert_eq!(
        statement(&document, "G1"),
        [(Some("ja".to_owned()), "車両は安全である。".to_owned())]
    );
    let emptied = written(&document);
    // Its last, cleared or removed: refused, and nothing changes.
    let view = af_gsn::view::view(&document, "en");
    assert_eq!(
        refused(set_text(
            &mut document,
            &view,
            "G1",
            TextField::Statement,
            "",
            "ja"
        )),
        Refusal::DescriptionsFollow
    );
    assert_eq!(
        refused(af_gsn::commands::remove_statement_text(
            &mut document,
            &view,
            "G1",
            "ja"
        )),
        Refusal::DescriptionsFollow
    );
    assert_eq!(Refusal::DescriptionsFollow.code(), "AF-EDIT-138");
    assert_eq!(written(&document), emptied);
    assert_eq!(further_descriptions(&document, "G1").len(), 2);
    // G2, with no further description: its last text removed, its
    // description goes with it.
    let mut document = strict(&before);
    let view = af_gsn::view::view(&document, "en");
    changed(af_gsn::commands::remove_statement_text(
        &mut document,
        &view,
        "G2",
        "en",
    ));
    assert!(statement(&document, "G2").is_empty());
}
