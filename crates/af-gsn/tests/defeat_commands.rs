//! Mark Defeated and Clear Defeat (the challenges plan's G6): W87 and W88 of
//! `docs/standards/sacm-gsn-mapping.md`, DF1, DF2, DF5, DF6 and DF8 of
//! `docs/roadmap/milestone-2-challenges.md`. A node or a line is declared
//! `defeated` and the tag `assuranceForge.gsn.declaration` keeps what it
//! replaced; clearing restores it. Each write reads back strictly with no
//! diagnostic; each refusal leaves the document as it was, to the byte.

use af_gsn::ElementKind;
use af_gsn::commands::{
    AddError, Challenged, Refusal, Target, TextSet, add, challenge, defeat_change, move_node,
    set_defeated, set_undeveloped,
};
use af_gsn::view::{DECLARATION_KEY, EdgeKind, NodeKind, View, holds_place, view};
use sacm::model::{AssertionDeclaration, Document};
use sacm::xmi::{self, Mode, ReadOptions, WriteOptions};

fn strict(bytes: &[u8]) -> Document {
    let output = xmi::read(bytes, &ReadOptions::default().with_mode(Mode::Strict))
        .unwrap_or_else(|error| panic!("a strict read refused it: {error:?}"));
    assert!(
        output.diagnostics().is_empty(),
        "the strict read reported {:?}",
        output.diagnostics()
    );
    output.document().clone()
}

fn bytes(document: &Document) -> String {
    xmi::write(document, &WriteOptions::default()).expect("written")
}

fn fixture() -> Document {
    let path = format!(
        "{}/../../testdata/sacm/defeat.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    let read = std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"));
    strict(&read)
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
    strict(text.as_bytes())
}

fn claim(id: &str, declaration: Option<&str>, body: &str) -> String {
    let declared = declaration
        .map(|declaration| format!(r#" assertionDeclaration="{declaration}""#))
        .unwrap_or_default();
    format!(
        r#"<argumentElement xmi:type="sacm:Claim" xmi:id="{id}"{declared}><name content="{id}"/>{body}</argumentElement>"#
    )
}

fn relationship(kind: &str, id: &str, source: &str, target: &str, attributes: &str) -> String {
    format!(
        r#"<argumentElement xmi:type="sacm:{kind}" xmi:id="{id}" source="{source}" target="{target}"{attributes}><name content="{id}"/></argumentElement>"#
    )
}

fn node<'v>(view: &'v View, id: &str) -> &'v af_gsn::view::Node {
    view.nodes
        .iter()
        .find(|node| node.id == id)
        .unwrap_or_else(|| panic!("{id} is drawn"))
}

fn declaration(document: &Document, id: &str) -> Option<AssertionDeclaration> {
    document.get(id).expect("held").assertion_declaration()
}

/// The values of the element's declaration tags.
fn tags(document: &Document, id: &str) -> Vec<String> {
    document
        .get(id)
        .expect("held")
        .tagged_values()
        .filter(|tag| {
            tag.key()
                .and_then(|key| key.values().first())
                .and_then(|value| value.content())
                == Some(DECLARATION_KEY)
        })
        .map(|tag| {
            tag.content()
                .and_then(|content| content.values().first())
                .and_then(|value| value.content())
                .unwrap_or_default()
                .to_owned()
        })
        .collect()
}

/// Marks or clears `at` in `document`, from its view now.
fn set(document: &mut Document, at: Challenged<'_>, defeated: bool) -> Result<TextSet, AddError> {
    let shown = view(document, "en");
    set_defeated(document, &shown, at, defeated)
}

/// `at` is refused with `refusal`, by the menu's question and by the
/// command, and the document is left as it was, to the byte.
fn refused(document: &Document, at: Challenged<'_>, defeated: bool, refusal: Refusal) {
    let shown = view(document, "en");
    assert_eq!(
        defeat_change(document, &shown, at, defeated),
        Err(refusal),
        "{at:?} asked"
    );
    let before = bytes(document);
    let mut changed = document.clone();
    match set_defeated(&mut changed, &shown, at, defeated) {
        Err(AddError::Refused(got)) => assert_eq!(got, refusal, "{at:?}"),
        other => panic!("{at:?}: expected {refusal:?}, got {other:?}"),
    }
    assert_eq!(bytes(&changed), before, "a refusal changes nothing");
}

/// Written and read back strictly: no diagnostic, and the same bytes again.
fn reads_back(document: &Document) -> Document {
    let written = bytes(document);
    let read = strict(written.as_bytes());
    assert_eq!(bytes(&read), written, "reads back as written");
    read
}

// ===== W87, W88: a node =====

/// A Goal G1 with, under it, the Claim `X` declared `declaration` (absent
/// for `None`), joined as its kind is, and a counter goal CG1 challenging X.
fn claim_case(declaration: Option<&str>, x_body: &str) -> Document {
    let join = match declaration {
        Some("assumed" | "axiomatic") => relationship("AssertedContext", "R1", "X", "G1", ""),
        _ => relationship("AssertedInference", "R1", "X", "G1", ""),
    };
    case(&format!(
        "{}{}{}{join}{}",
        claim("G1", None, ""),
        claim("X", declaration, x_body),
        claim("CG1", None, ""),
        relationship(
            "AssertedInference",
            "CH1",
            "CG1",
            "X",
            r#" isCounter="true""#
        ),
    ))
}

#[test]
fn w87_w88_a_goal_assumption_or_justification_is_marked_and_cleared_for_every_declaration() {
    for (declared, kind, undeveloped, kept) in [
        (None, NodeKind::Goal, false, "asserted"),
        (Some("asserted"), NodeKind::Goal, false, "asserted"),
        (Some("needsSupport"), NodeKind::Goal, true, "needsSupport"),
        (Some("assumed"), NodeKind::Assumption, false, "assumed"),
        (
            Some("axiomatic"),
            NodeKind::Justification,
            false,
            "axiomatic",
        ),
    ] {
        let original = claim_case(declared, "");
        let written = bytes(&original);
        let mut document = original.clone();
        // Marked: declared defeated, the tag keeping what it replaced, one
        // change, drawn as the same kind with the cross.
        assert!(matches!(
            set(&mut document, Challenged::Node("X"), true),
            Ok(TextSet::Changed(_))
        ));
        assert_eq!(
            declaration(&document, "X"),
            Some(AssertionDeclaration::Defeated),
            "{declared:?}"
        );
        assert_eq!(tags(&document, "X"), vec![kept.to_owned()], "{declared:?}");
        // Saved and read back strictly, then drawn so.
        let read = reads_back(&document);
        let shown = view(&read, "en");
        let x = node(&shown, "X");
        assert_eq!(
            (x.kind, x.undeveloped, x.defeated),
            (kind, undeveloped, true)
        );
        assert!(
            shown.findings.iter().all(|finding| finding.element != "X"),
            "{declared:?}: {:?}",
            shown.findings
        );
        // Marked again: nothing to change.
        let mut again = read.clone();
        assert!(matches!(
            set(&mut again, Challenged::Node("X"), true),
            Ok(TextSet::Unchanged)
        ));
        // Cleared from the file read: the declaration restored, the tag
        // gone, and the file as it was before the mark.
        let mut cleared = read;
        assert!(matches!(
            set(&mut cleared, Challenged::Node("X"), false),
            Ok(TextSet::Changed(_))
        ));
        assert!(tags(&cleared, "X").is_empty());
        assert_eq!(bytes(&reads_back(&cleared)), written, "{declared:?}");
        let shown = view(&cleared, "en");
        let x = node(&shown, "X");
        assert_eq!(
            (x.kind, x.undeveloped, x.defeated),
            (kind, undeveloped, false)
        );
        // Cleared again: nothing to change.
        assert!(matches!(
            set(&mut cleared, Challenged::Node("X"), false),
            Ok(TextSet::Unchanged)
        ));
    }
}

#[test]
fn w87_a_counter_goal_and_a_goal_to_be_supported_by_contract_keep_what_they_are() {
    // A counter goal is a Goal (DF5): CG2 challenges CG1, which challenges X.
    let original = case(&format!(
        "{}{}{}{}{}",
        claim("X", None, ""),
        claim("CG1", None, ""),
        claim("CG2", None, ""),
        relationship(
            "AssertedInference",
            "CH1",
            "CG1",
            "X",
            r#" isCounter="true""#
        ),
        relationship(
            "AssertedInference",
            "CH2",
            "CG2",
            "CG1",
            r#" isCounter="true""#
        ),
    ));
    let mut document = original.clone();
    set(&mut document, Challenged::Node("CG1"), true).expect("marked");
    let shown = view(&reads_back(&document), "en");
    assert!(node(&shown, "CG1").defeated);
    set(&mut document, Challenged::Node("CG1"), false).expect("cleared");
    assert_eq!(bytes(&document), bytes(&original));

    // The to-be-supported-by-contract mark (R29) is drawn from the tag's
    // `needsSupport`, and survives the defeat and its clearing.
    let contract = r#"<taggedValue xmi:id="tv_X"><key><value content="assuranceForge.gsn.supportedByContract"/></key><content><value content="true"/></content></taggedValue>"#;
    let original = claim_case(Some("needsSupport"), contract);
    assert!(node(&view(&original, "en"), "X").supported_by_contract);
    let mut document = original.clone();
    set(&mut document, Challenged::Node("X"), true).expect("marked");
    let shown = view(&reads_back(&document), "en");
    let x = node(&shown, "X");
    assert!(x.defeated && x.supported_by_contract && !x.undeveloped);
    set(&mut document, Challenged::Node("X"), false).expect("cleared");
    assert_eq!(bytes(&document), bytes(&original));
}

#[test]
fn w87_a_stray_declaration_tag_is_set_to_what_the_mark_replaces() {
    // A tag a file left on an undefeated Claim, twice and wrong: the first
    // is set to the declaration replaced, the other deleted.
    let stray = r#"<taggedValue xmi:id="tv_a"><key><value content="assuranceForge.gsn.declaration"/></key><content><value content="axiomatic"/></content></taggedValue><taggedValue xmi:id="tv_b"><key><value content="assuranceForge.gsn.declaration"/></key><content><value content="assumed"/></content></taggedValue>"#;
    let mut document = claim_case(None, stray);
    set(&mut document, Challenged::Node("X"), true).expect("marked");
    assert_eq!(tags(&document, "X"), vec!["asserted".to_owned()]);
    assert!(document.get("tv_a").is_some() && document.get("tv_b").is_none());
    let shown = view(&reads_back(&document), "en");
    assert_eq!(node(&shown, "X").kind, NodeKind::Goal);
}

// ===== W87, W88: a line =====

/// A Goal G1 supported by G2 (`I1`, declared `declaration`), with context
/// C1 (`X1`), each line challenged; and CH1's challenge CG2 of it.
fn line_case(declaration: Option<&str>) -> Document {
    let declared = declaration
        .map(|declaration| format!(r#" assertionDeclaration="{declaration}""#))
        .unwrap_or_default();
    case(&format!(
        r#"{}{}{}{}{}
    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="C1"><name content="C1"/></argumentElement>
    {}{}{}{}{}"#,
        claim("G1", None, ""),
        claim("G2", None, ""),
        claim("CG1", None, ""),
        claim("CG2", None, ""),
        claim("CG3", None, ""),
        relationship("AssertedInference", "I1", "G2", "G1", &declared),
        relationship("AssertedContext", "X1", "C1", "G1", ""),
        relationship(
            "AssertedInference",
            "CH1",
            "CG1",
            "I1",
            r#" isCounter="true""#
        ),
        relationship(
            "AssertedInference",
            "CH2",
            "CG2",
            "CH1",
            r#" isCounter="true""#
        ),
        relationship(
            "AssertedInference",
            "CH3",
            "CG3",
            "X1",
            r#" isCounter="true""#
        ),
    ))
}

fn line<'a>(relationship: &'a str, from: &'a str, to: &'a str) -> Challenged<'a> {
    Challenged::Line {
        relationship,
        from,
        to,
    }
}

#[test]
fn w87_w88_a_line_is_marked_and_cleared_for_every_declaration() {
    for declared in [
        None,
        Some("asserted"),
        Some("needsSupport"),
        Some("assumed"),
        Some("axiomatic"),
        Some("asCited"),
    ] {
        let original = line_case(declared);
        let written = bytes(&original);
        let mut document = original.clone();
        set(&mut document, line("I1", "G1", "G2"), true).expect("marked");
        assert_eq!(
            declaration(&document, "I1"),
            Some(AssertionDeclaration::Defeated)
        );
        assert_eq!(
            tags(&document, "I1"),
            vec![declared.unwrap_or("asserted").to_owned()]
        );
        let read = reads_back(&document);
        let shown = view(&read, "en");
        let edge = shown
            .edges
            .iter()
            .find(|edge| edge.relationship == "I1")
            .expect("drawn");
        assert_eq!((edge.kind, edge.defeated), (EdgeKind::SupportedBy, true));
        let mut cleared = read;
        set(&mut cleared, line("I1", "G1", "G2"), false).expect("cleared");
        assert_eq!(bytes(&reads_back(&cleared)), written, "{declared:?}");
    }
}

#[test]
fn w87_context_and_challenge_lines_are_marked_and_cleared() {
    let original = line_case(None);
    for (relationship, from, to, kind) in [
        ("X1", "G1", "C1", EdgeKind::InContextOf),
        ("CH1", "CG1", "I1", EdgeKind::Challenge),
    ] {
        let mut document = original.clone();
        set(&mut document, line(relationship, from, to), true).expect("marked");
        let shown = view(&reads_back(&document), "en");
        let edge = shown
            .edges
            .iter()
            .find(|edge| edge.relationship == relationship)
            .expect("drawn");
        assert_eq!((edge.kind, edge.defeated), (kind, true), "{relationship}");
        set(&mut document, line(relationship, from, to), false).expect("cleared");
        assert_eq!(bytes(&document), bytes(&original), "{relationship}");
    }
}

#[test]
fn w87_an_inference_through_a_strategy_is_marked_on_its_first_line_only() {
    // G1 -> S1 -> G2, G3; a challenge of the inference.
    let original = case(&format!(
        r#"{}{}{}{}
    <argumentElement xmi:type="sacm:ArgumentReasoning" xmi:id="S1"><name content="S1"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="I1" source="G2 G3" target="G1" reasoning="S1"><name content="I1"/></argumentElement>
    {}"#,
        claim("G1", None, ""),
        claim("G2", None, ""),
        claim("G3", None, ""),
        claim("CG1", None, ""),
        relationship(
            "AssertedInference",
            "CH1",
            "CG1",
            "I1",
            r#" isCounter="true""#
        ),
    ));
    let shown = view(&original, "en");
    let lines: Vec<(&str, &str)> = shown
        .edges
        .iter()
        .filter(|edge| edge.relationship == "I1")
        .map(|edge| (edge.from.as_str(), edge.to.as_str()))
        .collect();
    assert_eq!(lines.first(), Some(&("G1", "S1")), "{lines:?}");
    // A premise's line has no relationship of its own (W29).
    refused(
        &original,
        line("I1", "S1", "G2"),
        true,
        Refusal::NotTheFirstLine,
    );
    // The Strategy is no Claim: its inference is marked on its line.
    refused(
        &original,
        Challenged::Node("S1"),
        true,
        Refusal::NotDefeatable,
    );
    let mut document = original.clone();
    set(&mut document, line("I1", "G1", "S1"), true).expect("marked");
    let shown = view(&reads_back(&document), "en");
    assert!(
        shown
            .edges
            .iter()
            .filter(|edge| edge.relationship == "I1")
            .all(|edge| edge.defeated)
    );
}

// ===== DF5, DF6, DF7: what is refused =====

#[test]
fn df5_df6_what_may_not_be_marked_is_refused_and_left_as_it_was() {
    let document = fixture();
    // DF7: an away goal shows the cited goal's defeat.
    refused(
        &document,
        Challenged::Node("AG2"),
        false,
        Refusal::AwayRepeats,
    );
    // DF5: a Strategy, a Solution, a Context (gap row 3).
    refused(
        &document,
        Challenged::Node("S1"),
        true,
        Refusal::NotDefeatable,
    );
    refused(
        &document,
        Challenged::Node("Sn1"),
        true,
        Refusal::NotDefeatable,
    );
    refused(
        &document,
        Challenged::Node("C1"),
        true,
        Refusal::NotDefeatable,
    );
    // R17: an ACP's description is no node.
    refused(&document, Challenged::Node("ACP1"), true, Refusal::NotANode);
    // DF6: no challenge targets G1, nor the line of X2.
    refused(
        &document,
        Challenged::Node("G1"),
        true,
        Refusal::NotChallenged,
    );
    refused(
        &document,
        line("X2", "G1", "A1"),
        true,
        Refusal::NotChallenged,
    );
    // Nor what is not drawn.
    refused(
        &document,
        Challenged::Node("nothing"),
        true,
        Refusal::NotANode,
    );
    refused(&document, line("I1", "G1", "G6"), true, Refusal::NotANode);

    // A neutral node, a neutral (cited) line and a placeholder (R16).
    let mut document = case(&format!(
        "{}{}{}{}{}{}",
        claim("G1", None, ""),
        claim("N1", Some("asCited"), ""),
        claim("CG1", None, ""),
        relationship(
            "AssertedInference",
            "I1",
            "N1",
            "G1",
            r#" isCitation="true""#
        ),
        relationship(
            "AssertedInference",
            "CH1",
            "CG1",
            "N1",
            r#" isCounter="true""#
        ),
        relationship(
            "AssertedInference",
            "CH2",
            "CG1",
            "I1",
            r#" isCounter="true""#
        ),
    ));
    assert_eq!(node(&view(&document, "en"), "N1").kind, NodeKind::Neutral);
    refused(
        &document,
        Challenged::Node("N1"),
        true,
        Refusal::KindUnknown,
    );
    refused(
        &document,
        line("I1", "G1", "N1"),
        true,
        Refusal::KindUnknown,
    );
    let shown = view(&document, "en");
    add(
        &mut document,
        &shown,
        Target::Node("G1"),
        ElementKind::Strategy,
    )
    .expect("added");
    let placeholder = document
        .elements()
        .find(|element| holds_place(&document, element.id().as_str()))
        .map(|element| element.id().as_str().to_owned())
        .expect("a placeholder");
    refused(
        &document,
        Challenged::Node(&placeholder),
        true,
        Refusal::NotANode,
    );
}

#[test]
fn df6_a_node_is_marked_once_a_challenge_targets_it() {
    let mut document = case(&format!(
        "{}{}{}",
        claim("G1", None, ""),
        claim("G2", None, ""),
        relationship("AssertedInference", "I1", "G2", "G1", ""),
    ));
    refused(
        &document,
        Challenged::Node("G2"),
        true,
        Refusal::NotChallenged,
    );
    refused(
        &document,
        line("I1", "G1", "G2"),
        true,
        Refusal::NotChallenged,
    );
    let shown = view(&document, "en");
    challenge(
        &mut document,
        &shown,
        Challenged::Node("G2"),
        ElementKind::Solution,
    )
    .expect("challenged");
    set(&mut document, Challenged::Node("G2"), true).expect("marked");
    // The line is not challenged by the node's challenge.
    refused(
        &document,
        line("I1", "G1", "G2"),
        true,
        Refusal::NotChallenged,
    );
}

#[test]
fn df6_df7_a_challenge_of_an_away_goal_lets_the_goal_it_repeats_be_marked() {
    // G1 is challenged nowhere; an away goal of it in the module Vehicle is.
    let path = format!(
        "{}/../../testdata/sacm/defeat.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    let text = std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("setup: {error}"));
    let (head, tail) = text.rsplit_once("  </argumentPackage>").expect("setup");
    let text = format!(
        r#"{head}    <argumentElement xmi:type="sacm:Claim" xmi:id="AG1" isCitation="true" citedElement="G1" assertionDeclaration="asCited"><name content="" /></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="VI2" source="AG1" target="V1"><name content="VI2" /></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="CGV"><name content="CGV" /></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="CHV" source="CGV" target="AG1" isCounter="true"><name content="CHV" /></argumentElement>
  </argumentPackage>{tail}"#
    );
    let mut document = strict(text.as_bytes());
    let original = bytes(&document);
    let shown = view(&document, "en");
    assert_eq!(
        node(&shown, "AG1")
            .away
            .as_ref()
            .map(|away| away.cites.as_str()),
        Some("G1"),
        "setup: AG1 is an away goal of G1"
    );
    // DF7: the away goal is not marked on its own; the goal it repeats is.
    refused(
        &document,
        Challenged::Node("AG1"),
        true,
        Refusal::AwayRepeats,
    );
    assert_eq!(
        defeat_change(&document, &shown, Challenged::Node("G1"), true),
        Ok(true)
    );
    set(&mut document, Challenged::Node("G1"), true).expect("marked");
    let marked = reads_back(&document);
    let shown = view(&marked, "en");
    assert!(node(&shown, "G1").defeated);
    assert!(node(&shown, "AG1").defeated, "DF7: the away goal shows it");
    set(&mut document, Challenged::Node("G1"), false).expect("cleared");
    assert_eq!(bytes(&document), original);
}

#[test]
fn w88_a_defeat_with_no_record_of_what_it_replaced_is_not_cleared() {
    let document = fixture();
    // G4: a recorded GSN type, no tag; G5: neither, drawn neutral.
    refused(
        &document,
        Challenged::Node("G4"),
        false,
        Refusal::DefeatUnrecorded,
    );
    refused(
        &document,
        Challenged::Node("G5"),
        false,
        Refusal::DefeatUnrecorded,
    );
    // Marked, it is as asked already.
    let shown = view(&document, "en");
    assert_eq!(
        defeat_change(&document, &shown, Challenged::Node("G5"), true),
        Ok(false)
    );
    let mut unchanged = document.clone();
    assert!(matches!(
        set_defeated(&mut unchanged, &shown, Challenged::Node("G5"), true),
        Ok(TextSet::Unchanged)
    ));
    // A relationship defeated by another tool, with no tag; and one whose
    // tag's values disagree.
    let document = case(&format!(
        r#"{}{}{}{}
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="I2" source="G3" target="G1" assertionDeclaration="defeated"><name content="I2"/><taggedValue xmi:id="tv_I2"><key><value content="assuranceForge.gsn.declaration"/></key><content><value content="asserted"/><value content="assumed"/></content></taggedValue></argumentElement>"#,
        claim("G1", None, ""),
        claim("G2", None, ""),
        claim("G3", None, ""),
        relationship(
            "AssertedInference",
            "I1",
            "G2",
            "G1",
            r#" assertionDeclaration="defeated""#
        ),
    ));
    refused(
        &document,
        line("I1", "G1", "G2"),
        false,
        Refusal::DefeatUnrecorded,
    );
    refused(
        &document,
        line("I2", "G1", "G3"),
        false,
        Refusal::DefeatUnrecorded,
    );
}

// ===== DF8: once cleared, the commands work again =====

#[test]
fn df8_once_the_defeat_is_cleared_the_refused_commands_work_again() {
    let original = fixture();
    let mut document = original.clone();
    // G3, defeated and undeveloped: its mark is not cleared, nor is a Goal
    // added under it.
    let shown = view(&document, "en");
    assert!(matches!(
        set_undeveloped(&mut document, &shown, "G3", false),
        Err(AddError::Refused(Refusal::Defeated))
    ));
    set(&mut document, Challenged::Node("G3"), false).expect("cleared");
    assert_eq!(
        declaration(&document, "G3"),
        Some(AssertionDeclaration::NeedsSupport)
    );
    let shown = view(&document, "en");
    add(&mut document, &shown, Target::Node("G3"), ElementKind::Goal).expect("added");
    // The context line X1, defeated: C1 is not moved until it is cleared.
    let shown = view(&document, "en");
    assert!(matches!(
        move_node(&mut document, &shown, "C1", Target::Node("G6")),
        Err(AddError::Refused(Refusal::Defeated))
    ));
    set(&mut document, line("X1", "G1", "C1"), false).expect("cleared");
    let shown = view(&document, "en");
    move_node(&mut document, &shown, "C1", Target::Node("G6")).expect("moved");
    reads_back(&document);
}
