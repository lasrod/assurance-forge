//! An away element's own text cleared (W95 of
//! `docs/standards/sacm-gsn-mapping.md`; #742): AF-GSN-015's repair. Its
//! descriptions and `assuranceForge.gsn.identifier` tags are deleted and its
//! name emptied, as W60 and W66 write an away element, one batch; the
//! write reads back strictly with no diagnostic, the diagram draws the
//! same, and AF-GSN-015 is gone with no other problem coming or going. A
//! refusal leaves the document as it was.

use af_gsn::commands::{
    AddError, Refusal, Repair, TextSet, away_text_clearing, clear_away_text, repairs,
};
use af_gsn::view::{View, view};
use af_gsn::wellformed::{self, Finding, Rule};
use sacm::model::{Document, LangString};
use sacm::xmi::{self, Mode, ReadOptions, WriteOptions};

fn strict(bytes: &[u8]) -> Document {
    match xmi::read(bytes, &ReadOptions::default().with_mode(Mode::Strict)) {
        Ok(output) => {
            assert!(
                output.diagnostics().is_empty(),
                "the strict read reported {:?}",
                output.diagnostics()
            );
            output.document().clone()
        }
        Err(error) => panic!("a strict read refused the file: {error:?}"),
    }
}

fn fixture_text() -> String {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/sacm/modular-checks.sacm.xmi"
    );
    std::fs::read_to_string(path).unwrap_or_else(|error| panic!("setup: {error}"))
}

fn bytes(document: &Document) -> String {
    xmi::write(document, &WriteOptions::default()).expect("written")
}

/// Written and read back strictly with no diagnostic, as the same document,
/// written again to the same bytes.
fn reads_back(document: &Document) -> Document {
    let written = bytes(document);
    let read = strict(written.as_bytes());
    assert_eq!(&read, document, "reads back as written");
    assert_eq!(bytes(&read), written);
    read
}

fn shown(document: &Document) -> View {
    view(document, "en")
}

fn findings(document: &Document) -> Vec<Finding> {
    wellformed::check(document, &shown(document))
}

/// The one repair AF-GSN-015 offers for `away`.
fn offered(document: &Document, away: &str) -> Repair {
    let view = shown(document);
    let finding = wellformed::check(document, &view)
        .into_iter()
        .find(|finding| finding.rule == Rule::AwayTextDiffers && finding.nodes == [away])
        .unwrap_or_else(|| panic!("setup: AF-GSN-015 at {away}"));
    let offered = repairs(document, &view, &finding);
    assert_eq!(offered.len(), 1, "{offered:?}");
    offered[0].clone()
}

fn cleared(document: &mut Document, away: &str) {
    let view = shown(document);
    match clear_away_text(document, &view, away) {
        Ok(TextSet::Changed(_)) => {}
        other => panic!("{away} not cleared: {other:?}"),
    }
}

/// Two modules: `a` with a top Goal joined to `body`, an away element,
/// and `b` with the cited Goal `g`.
fn modules(away: &str) -> Document {
    let text = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="a"><name content="A"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="top"><name content="Top"/></argumentElement>
    {away}
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="into" source="away" target="top"><name content="into"/></argumentElement>
  </argumentPackage>
  <argumentPackage xmi:id="b"><name content="B"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="g"><name content="Cited"/><description xmi:id="d_g"><content><value lang="en" content="The cited claim."/></content></description><taggedValue xmi:id="tv_g"><key><value content="assuranceForge.gsn.identifier"/></key><content><value content="G7"/></content></taggedValue></argumentElement>
  </argumentPackage>
</sacm:AssuranceCasePackage>"#
    );
    strict(text.as_bytes())
}

#[test]
fn w95_the_fixtures_away_solution_is_cleared_and_af_gsn_015_goes() {
    let text = fixture_text();
    let mut document = strict(text.as_bytes());
    let before = findings(&document);
    assert_eq!(
        offered(&document, "away_solution"),
        Repair::ClearAwayText {
            element: "away_solution".to_owned(),
            refusal: None,
        }
    );
    let drawn = shown(&document);
    cleared(&mut document, "away_solution");

    // Exactly what the file holds without the away solution's own
    // description and identifier tag: its empty name, citation and
    // everything else of the file as it was.
    let description = r#"
      <description xmi:id="d_away_solution"><content><value lang="en" content="Brake test report, 2025 edition." /></content></description>"#;
    let tag = r#"
      <taggedValue xmi:id="tv_away_solution"><key><value content="assuranceForge.gsn.identifier" /></key><content><value content="Sn9" /></content></taggedValue>"#;
    assert!(text.contains(description) && text.contains(tag), "setup");
    let expected = strict(text.replace(description, "").replace(tag, "").as_bytes());
    assert!(document == expected, "only the own text went");

    let read = reads_back(&document);
    // The diagram draws what it drew: the cited element's texts.
    assert_eq!(shown(&read), drawn);
    // AF-GSN-015 gone, and no other problem come or gone.
    let after = findings(&read);
    let mut expected_findings = before.clone();
    expected_findings.retain(|finding| finding.rule != Rule::AwayTextDiffers);
    assert_eq!(after, expected_findings);
    assert!(
        before
            .iter()
            .any(|finding| finding.rule == Rule::AwayTextDiffers),
        "setup"
    );
}

#[test]
fn w95_every_own_text_goes_and_nothing_else_of_the_element() {
    // A name in a language, two statements, two identifier tags, beside a
    // tag of another key, a gid and the uninstantiated mark.
    let mut document = modules(
        r#"<argumentElement xmi:type="sacm:Claim" xmi:id="away" gid="urn:x:away" isAbstract="true" isCitation="true" citedElement="g" assertionDeclaration="asCited">
      <name lang="en" content="Stale"/>
      <description xmi:id="d1"><content><value lang="en" content="An old copy."/><value lang="ja" content="古い写し。"/></content></description>
      <description xmi:id="d2"><content><value content="Another."/></content></description>
      <taggedValue xmi:id="tv1"><key><value content="assuranceForge.gsn.identifier"/></key><content><value content="G9"/></content></taggedValue>
      <taggedValue xmi:id="tv2"><key><value content="assuranceForge.gsn.identifier"/></key><content><value content="G10"/></content></taggedValue>
      <taggedValue xmi:id="tv3"><key><value content="vendor.note"/></key><content><value content="kept"/></content></taggedValue>
    </argumentElement>"#,
    );
    let drawn = shown(&document);
    cleared(&mut document, "away");
    let read = reads_back(&document);
    let away = read.get("away").expect("the away element");
    assert_eq!(away.descriptions().count(), 0);
    assert_eq!(away.name(), Some(&LangString::default()));
    let keys: Vec<_> = away
        .tagged_values()
        .filter_map(|tag| tag.key()?.values().first()?.content().map(str::to_owned))
        .collect();
    assert_eq!(keys, ["vendor.note"]);
    assert_eq!(away.gid(), Some("urn:x:away"));
    assert!(away.is_abstract() && away.is_citation());
    assert_eq!(shown(&read), drawn);
    assert!(
        !findings(&read)
            .iter()
            .any(|finding| finding.rule == Rule::AwayTextDiffers)
    );
    // Cleared again, nothing is left to clear.
    let mut again = read.clone();
    let view = shown(&again);
    assert!(matches!(
        clear_away_text(&mut again, &view, "away"),
        Ok(TextSet::Unchanged)
    ));
    assert!(again == read);
}

#[test]
fn w95_an_away_element_as_the_editor_writes_it_is_left_as_it_is() {
    let document = modules(
        r#"<argumentElement xmi:type="sacm:Claim" xmi:id="away" isCitation="true" citedElement="g" assertionDeclaration="asCited"><name content=""/></argumentElement>"#,
    );
    let view = shown(&document);
    assert_eq!(away_text_clearing(&document, &view, "away"), Ok(Vec::new()));
    let mut edited = document.clone();
    assert!(matches!(
        clear_away_text(&mut edited, &view, "away"),
        Ok(TextSet::Unchanged)
    ));
    assert!(edited == document);
}

#[test]
fn w95_only_an_away_element_is_cleared() {
    let document = strict(fixture_text().as_bytes());
    let view = shown(&document);
    // A Goal, the element an away element cites, a line, and no element.
    for id in ["G1", "BSn1", "ev_vehicle", "nothing"] {
        assert_eq!(
            away_text_clearing(&document, &view, id),
            Err(Refusal::NotANode),
            "{id}"
        );
        let mut edited = document.clone();
        match clear_away_text(&mut edited, &view, id) {
            Err(AddError::Refused(Refusal::NotANode)) => {}
            other => panic!("{id}: {other:?}"),
        }
        assert!(edited == document, "{id}: unchanged");
    }
    assert_eq!(Refusal::NotANode.code(), "AF-EDIT-011");
}
