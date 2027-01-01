//! The case's own name set (W93, #1235): the `SetName` of an
//! `AssuranceCasePackage` at the top of a case file, in the language chosen
//! (LG6) or the one it has. Each refusal leaves the document as it was, and
//! the change is written and read back strictly with nothing else changed.

use af_gsn::commands::{AddError, Refusal, TextSet, is_the_case, new_case, set_case_name};
use sacm::model::Document;
use sacm::xmi::{self, Mode, ReadOptions, WriteOptions};

/// A case with a case package inside it, a pattern's copy (an abstract one,
/// TP14) and a module.
const CASE: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name lang="en-GB" content="Brakes"/>
  <description xmi:id="d_case"><content><value lang="en" content="The braking system."/></content></description>
  <taggedValue xmi:id="tv"><key><value content="owner"/></key><content><value content="Ana"/></content></taggedValue>
  <assuranceCasePackage xmi:id="inner"><name content="Inner"/></assuranceCasePackage>
  <assuranceCasePackage xmi:id="copy" isAbstract="true"><name content="Hazard pattern"/></assuranceCasePackage>
  <argumentPackage xmi:id="module"><name content="Wheel"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G1"><name content="Safe"/></argumentElement>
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

/// The case's name and its `lang`.
fn name(document: &Document) -> (String, Option<String>) {
    let name = document
        .get("case")
        .and_then(|element| element.name().cloned())
        .expect("a name");
    (
        name.content().unwrap_or_default().to_owned(),
        name.lang().map(str::to_owned),
    )
}

fn refused(result: Result<TextSet, AddError>) -> Refusal {
    match result {
        Err(AddError::Refused(refusal)) => refusal,
        other => panic!("not refused: {other:?}"),
    }
}

/// A case made with New Case (W51), named what its exports are titled: the
/// language the application gave its name is kept (#1772).
#[test]
fn issue_1235_a_new_case_is_named_and_stays_in_its_language() {
    let made = new_case("New assurance case", "Main argument").expect("setup");
    let mut document = made.document;
    let package = document.roots().next().expect("a root").id().clone();
    let set =
        set_case_name(&mut document, package.as_str(), "  Enterprise trust ", None).expect("named");
    assert!(matches!(set, TextSet::Changed(_)));
    let name = document.get(package.as_str()).and_then(|case| case.name());
    assert_eq!(
        name.map(|name| (name.content(), name.lang())),
        Some((Some("Enterprise trust"), Some("en")))
    );
}

/// Only the name's element of the file changes: every other line is written
/// as it was, and it reads back as the document that was written.
#[test]
fn the_name_alone_changes_and_reads_back() {
    let mut document = strict(CASE);
    let before = written(&document);
    let set = set_case_name(&mut document, "case", "Braking", None).expect("named");
    assert!(matches!(set, TextSet::Changed(_)));
    // None chosen: its own language is kept (W16).
    assert_eq!(
        name(&document),
        ("Braking".to_owned(), Some("en-GB".to_owned()))
    );
    let after = written(&document);
    assert_eq!(
        after,
        before.replace(r#"content="Brakes""#, r#"content="Braking""#)
    );
    assert!(strict(&after) == document, "reads back as written");
    // Named that already: nothing changes.
    assert!(matches!(
        set_case_name(&mut document, "case", " Braking ", None),
        Ok(TextSet::Unchanged)
    ));
    assert_eq!(written(&document), after);
}

/// LG6: the name takes the language chosen, one of the same primary subtag
/// kept; the same text in another language re-tags it.
#[test]
fn the_name_takes_the_language_chosen() {
    let mut document = strict(CASE);
    set_case_name(&mut document, "case", "Braking", Some("en")).expect("named");
    assert_eq!(name(&document).1.as_deref(), Some("en-GB"));
    set_case_name(&mut document, "case", "制動", Some("ja")).expect("named");
    assert_eq!(name(&document), ("制動".to_owned(), Some("ja".to_owned())));
    assert!(matches!(
        set_case_name(&mut document, "case", "制動", Some("")),
        Ok(TextSet::Changed(_))
    ));
    assert_eq!(name(&document), ("制動".to_owned(), None));
}

#[test]
fn a_name_that_is_empty_or_not_the_cases_is_refused_and_changes_nothing() {
    let original = strict(CASE);
    let mut document = original.clone();
    for blank in ["", "  ", "\t"] {
        assert_eq!(
            refused(set_case_name(&mut document, "case", blank, None)),
            Refusal::CaseNameEmpty
        );
    }
    // A case package inside the case, a pattern's copy, a module, a node,
    // and nothing.
    for not in ["inner", "copy", "module", "G1", "nothing"] {
        assert_eq!(
            refused(set_case_name(&mut document, not, "Braking", None)),
            Refusal::NotTheCase,
            "{not}"
        );
    }
    // Another element's name is no reason: a case's is no identifier.
    assert!(document == original, "a refusal changes nothing");
    assert!(set_case_name(&mut document, "case", "Wheel", None).is_ok());
    // The codes, as the interface and an agent read them.
    assert_eq!(Refusal::NotTheCase.code(), "AF-EDIT-130");
    assert_eq!(Refusal::CaseNameEmpty.code(), "AF-EDIT-131");
}

/// W77: a pattern's name is set as a topic of its description, not here.
#[test]
fn a_patterns_name_is_not_set_as_a_cases() {
    let text = CASE.replace(r#"xmi:id="case">"#, r#"xmi:id="case" isAbstract="true">"#);
    let original = strict(&text);
    assert!(af_gsn::pattern::is_pattern(&original), "setup");
    let mut document = original.clone();
    assert_eq!(
        refused(set_case_name(&mut document, "case", "Braking", None)),
        Refusal::NotTheCase
    );
    assert!(document == original);
}

/// A pattern's package beside a case, at the top of one file, which is no
/// pattern file: the case is named, the pattern is not.
#[test]
fn a_pattern_beside_a_case_is_not_the_case() {
    let packages = CASE.split_once("<sacm:").expect("setup").1;
    let packages = format!("<sacm:{packages}")
        .replace(
            r#" xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001""#,
            "",
        );
    let text = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<xmi:XMI xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001"><sacm:AssuranceCasePackage xmi:id="pattern" isAbstract="true"><name content="Hazard"/></sacm:AssuranceCasePackage>{packages}</xmi:XMI>"#
    );
    let original = strict(&text);
    assert!(!af_gsn::pattern::is_pattern(&original), "setup");
    let mut document = original.clone();
    let the_case = |id: &str| is_the_case(original.get(id).expect("setup"));
    assert!(the_case("case"));
    for not in ["pattern", "inner", "copy", "module", "G1"] {
        assert!(!the_case(not), "{not}");
    }
    assert_eq!(
        refused(set_case_name(&mut document, "pattern", "Braking", None)),
        Refusal::NotTheCase
    );
    assert!(document == original);
    assert!(matches!(
        set_case_name(&mut document, "case", "Braking", None),
        Ok(TextSet::Changed(_))
    ));
}

/// A name that is a terminology expression's value is not edited as text
/// (AF-EDIT-014), as a module's is not (W58).
#[test]
fn a_name_that_is_an_expression_is_refused() {
    let text = CASE.replace(
        r#"<name lang="en-GB" content="Brakes"/>"#,
        r#"<name xmi:type="sacm:ExpressionLangString" lang="en" content="Brakes" expression="term"/>"#,
    ).replace(
        r#"<argumentPackage xmi:id="module">"#,
        r#"<terminologyPackage xmi:id="terms"><name content="Terms"/><terminologyElement xmi:type="sacm:Term" xmi:id="term" value="brakes"><name content="Brakes"/></terminologyElement></terminologyPackage><argumentPackage xmi:id="module">"#,
    );
    let original = strict(&text);
    let mut document = original.clone();
    assert_eq!(
        refused(set_case_name(&mut document, "case", "Braking", None)),
        Refusal::TextIsExpression
    );
    assert!(document == original);
}
