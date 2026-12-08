//! Reading and drawing defeat (the challenges plan's G5): DF3, DF4, DF7 and
//! DF8's drawing of `docs/roadmap/milestone-2-challenges.md`, as R7, E5a's
//! replacement and R19 of `docs/standards/sacm-gsn-mapping.md` record them;
//! and the commands that would write a defeated element's declaration,
//! refused (DF8).

use af_gsn::ElementKind;
use af_gsn::commands::{
    AddError, Refusal, Target, add, connect_node, move_node, remove, set_supported_by_contract,
    set_undeveloped,
};
use af_gsn::view::{Code, EdgeKind, MultiplicityKind, Node, NodeKind, View, view};
use af_gsn::wellformed::{self, Rule};
use sacm::model::{AssertionDeclaration, Document};
use sacm::xmi::{self, Mode, ReadOptions, WriteOptions};

fn read(bytes: &[u8]) -> Document {
    match xmi::read(bytes, &ReadOptions::default().with_mode(Mode::Strict)) {
        Ok(output) => {
            assert!(
                output.diagnostics().is_empty(),
                "{:?}",
                output.diagnostics()
            );
            output.document().clone()
        }
        Err(error) => panic!("setup: a strict read refused the file: {error:?}"),
    }
}

fn fixture() -> Document {
    let path = format!(
        "{}/../../testdata/sacm/defeat.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"));
    read(&bytes)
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

/// A defeated Claim with `tags`, each a key and its values.
fn defeated(id: &str, tags: &[(&str, &[&str])]) -> String {
    let tags: String = tags
        .iter()
        .enumerate()
        .map(|(n, (key, values))| {
            let values: String = values
                .iter()
                .map(|value| format!(r#"<value content="{value}"/>"#))
                .collect();
            format!(
                r#"<taggedValue xmi:id="tv_{id}_{n}"><key><value content="{key}"/></key><content>{values}</content></taggedValue>"#
            )
        })
        .collect();
    format!(
        r#"<argumentElement xmi:type="sacm:Claim" xmi:id="{id}" assertionDeclaration="defeated"><name content="{id}"/>{tags}</argumentElement>"#
    )
}

fn node<'v>(view: &'v View, id: &str) -> &'v Node {
    view.nodes
        .iter()
        .find(|node| node.id == id)
        .unwrap_or_else(|| panic!("no node {id}"))
}

fn codes_of(view: &View, id: &str) -> Vec<Code> {
    view.findings
        .iter()
        .filter(|finding| finding.element == id)
        .map(|finding| finding.code)
        .collect()
}

const DECLARATION: &str = "assuranceForge.gsn.declaration";
const TYPE: &str = "sacm.import.extensionType";

#[test]
fn df3_a_defeated_claim_is_drawn_as_its_tag_says_with_the_cross() {
    let document = fixture();
    let shown = view(&document, "en");
    // The tag's declaration: an assumption, a justification, a goal, and
    // an undeveloped goal (DF8: the mark with the cross).
    for (id, kind, undeveloped) in [
        ("A1", NodeKind::Assumption, false),
        ("J1", NodeKind::Justification, false),
        ("G2", NodeKind::Goal, false),
        ("G3", NodeKind::Goal, true),
    ] {
        let drawn = node(&shown, id);
        assert_eq!(drawn.kind, kind, "{id}");
        assert_eq!(drawn.undeveloped, undeveloped, "{id}");
        assert!(drawn.defeated, "{id}");
        assert!(codes_of(&shown, id).is_empty(), "{id}");
    }
    // With no tag, the type R1 records.
    assert_eq!(node(&shown, "G4").kind, NodeKind::Goal);
    assert!(node(&shown, "G4").defeated);
    assert!(!node(&shown, "G4").undeveloped);
    assert!(codes_of(&shown, "G4").is_empty());
    // With neither: neutral, with the cross, AF-VIEW-002 (defeated, kind
    // unknown).
    assert_eq!(node(&shown, "G5").kind, NodeKind::Neutral);
    assert!(node(&shown, "G5").defeated);
    assert_eq!(codes_of(&shown, "G5"), [Code::DeclarationHasNoShape]);
    // What is not defeated has no cross.
    for id in [
        "G1", "C1", "S1", "G6", "Sn1", "CG1", "CG2", "CG3", "CSn1", "V1",
    ] {
        assert!(!node(&shown, id).defeated, "{id}");
    }
    // The fixture's only code is G5's.
    assert_eq!(
        shown
            .findings
            .iter()
            .map(|finding| (finding.element.as_str(), finding.code))
            .collect::<Vec<_>>(),
        [("G5", Code::DeclarationHasNoShape)]
    );
}

#[test]
fn df4_a_defeated_relationship_is_drawn_as_e1_to_e5_give_it_with_no_code() {
    let document = fixture();
    let shown = view(&document, "en");
    let edges = |relationship: &str| -> Vec<(&str, &str, EdgeKind, bool)> {
        shown
            .edges
            .iter()
            .filter(|edge| edge.relationship == relationship)
            .map(|edge| {
                (
                    edge.from.as_str(),
                    edge.to.as_str(),
                    edge.kind,
                    edge.defeated,
                )
            })
            .collect()
    };
    assert_eq!(edges("X1"), [("G1", "C1", EdgeKind::InContextOf, true)]);
    assert_eq!(edges("I2"), [("G1", "G4", EdgeKind::SupportedBy, true)]);
    assert_eq!(edges("E1"), [("G6", "Sn1", EdgeKind::SupportedBy, true)]);
    assert_eq!(edges("CH4"), [("CG3", "G6", EdgeKind::Challenge, true)]);
    assert_eq!(
        edges("I1"),
        [
            ("G1", "S1", EdgeKind::SupportedBy, false),
            ("S1", "G2", EdgeKind::SupportedBy, false),
            ("S1", "G3", EdgeKind::SupportedBy, false),
            ("S1", "G6", EdgeKind::SupportedBy, false),
        ]
    );
    // AF-VIEW-011 is retired: no relationship sends it.
    assert!(
        shown
            .findings
            .iter()
            .all(|finding| finding.code != Code::Defeated)
    );
    // A defeated line still reaches its node: the ball and the ACP are drawn
    // on it (R18, E11), a challenge of it points at it (E5).
    let ball = shown
        .edges
        .iter()
        .find(|edge| edge.relationship == "E1")
        .and_then(|edge| edge.multiplicity.as_ref())
        .map(|ball| ball.kind);
    assert_eq!(ball, Some(MultiplicityKind::Many));
    assert_eq!(node(&shown, "Sn1").kind, NodeKind::Solution);
    assert!(
        shown
            .acps
            .iter()
            .any(|acp| acp.relationship == "I2" && acp.claim == "ACP1")
    );
    assert!(
        shown
            .edges
            .iter()
            .any(|edge| edge.relationship == "CH2" && edge.to == "I2" && edge.to_relationship)
    );
}

#[test]
fn df4_every_edge_of_a_defeated_inference_through_a_strategy_says_so() {
    let document = case(
        r#"<argumentElement xmi:type="sacm:Claim" xmi:id="top"><name content="top"/></argumentElement>
        <argumentElement xmi:type="sacm:ArgumentReasoning" xmi:id="s"><name content="s"/></argumentElement>
        <argumentElement xmi:type="sacm:Claim" xmi:id="a"><name content="a"/></argumentElement>
        <argumentElement xmi:type="sacm:Claim" xmi:id="b"><name content="b"/></argumentElement>
        <argumentElement xmi:type="sacm:AssertedInference" xmi:id="i" source="a b" target="top" reasoning="s" assertionDeclaration="defeated"><name content="i"/></argumentElement>"#,
    );
    let shown = view(&document, "en");
    assert_eq!(shown.edges.len(), 3);
    assert!(
        shown
            .edges
            .iter()
            .all(|edge| edge.kind == EdgeKind::SupportedBy && edge.defeated)
    );
    // The first is the line into the Strategy, which the layout crosses.
    assert_eq!(
        (shown.edges[0].from.as_str(), shown.edges[0].to.as_str()),
        ("top", "s")
    );
    assert!(shown.findings.is_empty(), "{:?}", shown.findings);
}

#[test]
fn df7_an_away_goal_of_a_defeated_goal_shows_the_cross_and_its_mark() {
    let document = fixture();
    let shown = view(&document, "en");
    let away = node(&shown, "AG2");
    assert_eq!(away.kind, NodeKind::Goal);
    assert!(away.away.is_some());
    assert!(away.defeated);
    assert!(!away.undeveloped);
    let undeveloped = node(&shown, "AG3");
    assert!(undeveloped.away.is_some());
    assert!(undeveloped.defeated);
    assert!(undeveloped.undeveloped);
    // An away assumption of a defeated assumption: its kind from the tag.
    let assumption = node(&shown, "AA1");
    assert_eq!(assumption.kind, NodeKind::Assumption);
    assert!(assumption.away.is_some());
    assert!(assumption.defeated);
}

#[test]
fn df7_an_away_goal_declared_defeated_on_its_own_is_no_away_goal() {
    // R23: a citation's declaration is `asCited` or the cited element's
    // kind; `defeated` is neither, so it is drawn neutral, as before.
    let text = std::fs::read_to_string(format!(
        "{}/../../testdata/sacm/defeat.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    ))
    .expect("the fixture");
    let from = r#"xmi:id="AG2" isCitation="true" citedElement="G2" assertionDeclaration="asCited""#;
    assert_eq!(text.matches(from).count(), 1);
    let changed = text.replace(
        from,
        r#"xmi:id="AG2" isCitation="true" citedElement="G6" assertionDeclaration="defeated""#,
    );
    let shown = view(&read(changed.as_bytes()), "en");
    let away = node(&shown, "AG2");
    assert_eq!(away.kind, NodeKind::Neutral);
    assert!(!away.defeated);
    assert_eq!(codes_of(&shown, "AG2"), [Code::AwayDeclaration]);
}

#[test]
fn df3_what_the_tag_says_and_how_it_meets_a_recorded_type() {
    let document = case(
        &[
            // A tag and a recorded type that agree: no code.
            defeated(
                "agree",
                &[
                    (DECLARATION, &["assumed"]),
                    (TYPE, &["{http://acwg.org/3.0/gsn}Assumption"]),
                ],
            ),
            // A tag and a recorded type that disagree: the tag, AF-VIEW-001.
            defeated(
                "disagree",
                &[
                    (DECLARATION, &["axiomatic"]),
                    (TYPE, &["{http://acwg.org/3.0/gsn}Goal"]),
                ],
            ),
            // A recorded Justification with no tag.
            defeated(
                "typed",
                &[(TYPE, &["{http://scsc.acwg.gsn/2.0}Justification"])],
            ),
            // A recorded Strategy cannot be a Claim's: AF-VIEW-001, and the
            // kind is unknown.
            defeated(
                "strategy",
                &[(TYPE, &["{http://acwg.org/3.0/gsn}Strategy"])],
            ),
            // Values the tag may not hold on a Claim, or none of the four.
            defeated("relationship_only", &[(DECLARATION, &["asCited"])]),
            defeated("itself", &[(DECLARATION, &["defeated"])]),
            defeated("nonsense", &[(DECLARATION, &["Assumed"])]),
            // Two tags, or two values, that disagree.
            defeated(
                "two_tags",
                &[(DECLARATION, &["asserted"]), (DECLARATION, &["assumed"])],
            ),
            defeated("two_values", &[(DECLARATION, &["asserted", "assumed"])]),
            // Two that agree.
            defeated(
                "same_twice",
                &[(DECLARATION, &["needsSupport"]), (DECLARATION, &["needsSupport"])],
            ),
            // The tag on a Claim that is not defeated: kept, not read.
            r#"<argumentElement xmi:type="sacm:Claim" xmi:id="live"><name content="live"/><taggedValue xmi:id="tv_live"><key><value content="assuranceForge.gsn.declaration"/></key><content><value content="assumed"/></content></taggedValue></argumentElement>"#.to_owned(),
        ]
        .concat(),
    );
    let shown = view(&document, "en");
    let read = |id: &str| {
        let drawn = node(&shown, id);
        (
            drawn.kind,
            drawn.undeveloped,
            drawn.defeated,
            codes_of(&shown, id),
        )
    };
    assert_eq!(read("agree"), (NodeKind::Assumption, false, true, vec![]));
    assert_eq!(
        read("disagree"),
        (
            NodeKind::Justification,
            false,
            true,
            vec![Code::RecordedTypeNotUsed]
        )
    );
    assert_eq!(
        read("typed"),
        (NodeKind::Justification, false, true, vec![])
    );
    assert_eq!(
        read("strategy"),
        (
            NodeKind::Neutral,
            false,
            true,
            vec![Code::RecordedTypeNotUsed, Code::DeclarationHasNoShape]
        )
    );
    for id in [
        "relationship_only",
        "itself",
        "nonsense",
        "two_tags",
        "two_values",
    ] {
        assert_eq!(
            read(id),
            (
                NodeKind::Neutral,
                false,
                true,
                vec![Code::DeclarationHasNoShape]
            ),
            "{id}"
        );
    }
    assert_eq!(read("same_twice"), (NodeKind::Goal, true, true, vec![]));
    assert_eq!(read("live"), (NodeKind::Goal, false, false, vec![]));
}

#[test]
fn a_read_and_a_save_keep_the_defeat_and_the_tag() {
    let document = fixture();
    let written = xmi::write(&document, &WriteOptions::default().with_mode(Mode::Strict))
        .unwrap_or_else(|error| panic!("{error:?}"));
    let again = read(written.as_bytes());
    for id in ["A1", "J1", "G2", "G3", "G4", "G5", "X1", "I2", "E1", "CH4"] {
        let element = again.get(id).unwrap_or_else(|| panic!("{id}"));
        assert_eq!(
            element.assertion_declaration(),
            Some(AssertionDeclaration::Defeated),
            "{id}"
        );
    }
    for (id, replaced) in [
        ("A1", AssertionDeclaration::Assumed),
        ("J1", AssertionDeclaration::Axiomatic),
        ("G2", AssertionDeclaration::Asserted),
        ("G3", AssertionDeclaration::NeedsSupport),
    ] {
        let element = again.get(id).unwrap_or_else(|| panic!("{id}"));
        assert_eq!(
            af_gsn::view::replaced_declaration(element),
            Some(replaced),
            "{id}"
        );
    }
    assert_eq!(view(&again, "en"), view(&document, "en"));
}

fn refused(result: Result<impl std::fmt::Debug, AddError>, what: &str) {
    match result {
        Err(AddError::Refused(Refusal::Defeated)) => {}
        other => panic!("{what}: {other:?}"),
    }
}

#[test]
fn df8_no_command_writes_a_defeated_element_s_declaration() {
    let original = fixture();
    let shown = view(&original, "en");
    let mut document = original.clone();
    // W11: a Goal under the undeveloped defeated G3 would develop it.
    refused(
        add(&mut document, &shown, Target::Node("G3"), ElementKind::Goal),
        "add under G3",
    );
    refused(
        add(
            &mut document,
            &shown,
            Target::Node("G3"),
            ElementKind::Solution,
        ),
        "evidence under G3",
    );
    // W22, W49: nor a node moved or connected there.
    refused(
        move_node(&mut document, &shown, "G6", Target::Node("G3")),
        "G6 moved under G3",
    );
    refused(
        connect_node(&mut document, &shown, "G6", "G3"),
        "G6 connected under G3",
    );
    // W26: the mark, set or cleared.
    refused(
        set_undeveloped(&mut document, &shown, "G3", false),
        "G3 developed",
    );
    refused(
        set_undeveloped(&mut document, &shown, "G2", true),
        "G2 undeveloped",
    );
    // W70: the to-be-supported-by-contract mark.
    refused(
        set_supported_by_contract(&mut document, &shown, "G2", true),
        "G2 to be supported by contract",
    );
    // W25: a defeated relationship is not given another source or target:
    // C1, the context of the defeated X1, is not moved to another Goal.
    refused(
        move_node(&mut document, &shown, "C1", Target::Node("G6")),
        "C1 moved",
    );
    // Every refusal left the document as it was.
    assert_eq!(view(&document, "en"), shown);
    let bytes =
        |document: &Document| xmi::write(document, &WriteOptions::default()).expect("written");
    assert_eq!(bytes(&document), bytes(&original));
    // A Goal under the defeated, asserted G2 adds support and writes no
    // declaration: allowed, and the defeat kept.
    add(&mut document, &shown, Target::Node("G2"), ElementKind::Goal)
        .unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(
        document.get("G2").and_then(|g2| g2.assertion_declaration()),
        Some(AssertionDeclaration::Defeated)
    );
}

/// Two goals supporting a third through one inference declared defeated,
/// its tag recording `replaced`.
fn defeated_inference(replaced: &str) -> Document {
    case(&format!(
        r#"<argumentElement xmi:type="sacm:Claim" xmi:id="G1"><name content="G1"/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G2"><name content="G2"/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G3"><name content="G3"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="I1" source="G2 G3" target="G1" assertionDeclaration="defeated"><name content="I1"/><taggedValue xmi:id="tv_I1"><key><value content="assuranceForge.gsn.declaration"/></key><content><value content="{replaced}"/></content></taggedValue></argumentElement>"#
    ))
}

#[test]
fn df1_a_defeated_relationship_says_the_declaration_it_replaced_is_not_drawn() {
    // Asserted before: nothing to say.
    let asserted = view(&defeated_inference("asserted"), "en");
    assert!(codes_of(&asserted, "I1").is_empty());
    // Assumed or cited before: E6's code, as before the defeat.
    for replaced in ["assumed", "asCited"] {
        let shown = view(&defeated_inference(replaced), "en");
        assert_eq!(
            codes_of(&shown, "I1"),
            vec![Code::RelationshipDeclarationNotDrawn],
            "{replaced}"
        );
        assert!(shown.edges.iter().all(|edge| edge.defeated));
    }
}

#[test]
fn df8_a_source_of_a_defeated_relationship_is_not_removed_alone() {
    let original = defeated_inference("asserted");
    let shown = view(&original, "en");
    let mut document = original.clone();
    refused(remove(&mut document, &shown, "G3"), "G3 removed");
    let bytes =
        |document: &Document| xmi::write(document, &WriteOptions::default()).expect("written");
    assert_eq!(bytes(&document), bytes(&original));
}

/// The AF-GSN-034 findings of `document`'s whole view: each as its nodes and
/// its relationship.
fn unchallenged(document: &Document) -> Vec<(Vec<String>, Option<String>)> {
    wellformed::check(document, &view(document, "en"))
        .into_iter()
        .filter(|finding| finding.rule == Rule::DefeatUnchallenged)
        .map(|finding| (finding.nodes, finding.relationship))
        .collect()
}

fn ids(list: &[&str]) -> Vec<String> {
    list.iter().map(|id| (*id).to_owned()).collect()
}

#[test]
fn df6_a_defeat_no_challenge_targets_is_a_warning_once_per_node_then_line() {
    // G7: the fixture's defeated goals, assumption and justification that
    // no counter goal challenges, the one of no known kind among them, then
    // its defeated context line and its defeated challenge. G2, I2 and E1
    // are challenged (CH1 to CH3); the away goals and assumption show a
    // defeat and are not defeated on their own (DF7).
    let found = unchallenged(&fixture());
    assert_eq!(
        found,
        vec![
            (ids(&["A1"]), None),
            (ids(&["J1"]), None),
            (ids(&["G3"]), None),
            (ids(&["G4"]), None),
            (ids(&["G5"]), None),
            (ids(&["G1", "C1"]), Some("X1".to_owned())),
            (ids(&["CG3", "G6"]), Some("CH4".to_owned())),
        ]
    );
    assert_eq!(Rule::DefeatUnchallenged.code(), "AF-GSN-034");
    assert_eq!(Rule::DefeatUnchallenged.requirement(), "GSN3-DIA-007");
    assert_eq!(
        Rule::DefeatUnchallenged.severity(),
        wellformed::Severity::Warning
    );
}

#[test]
fn df6_a_challenge_of_the_defeated_node_or_line_answers_it() {
    let goal = defeated("D", &[("assuranceForge.gsn.declaration", &["asserted"])]);
    let claim = |id: &str| {
        format!(
            r#"<argumentElement xmi:type="sacm:Claim" xmi:id="{id}"><name content="{id}"/></argumentElement>"#
        )
    };
    let line = |id: &str, source: &str, target: &str, extra: &str| {
        format!(
            r#"<argumentElement xmi:type="sacm:AssertedInference" xmi:id="{id}" source="{source}" target="{target}"{extra}><name content="{id}"/></argumentElement>"#
        )
    };
    let top = [claim("T"), goal.clone(), line("I", "D", "T", "")].concat();
    // Alone: the warning.
    assert_eq!(unchallenged(&case(&top)), vec![(ids(&["D"]), None)]);
    // A counter goal challenges it: none.
    let challenged = [
        top.clone(),
        claim("K"),
        line("CH", "K", "D", r#" isCounter="true""#),
    ]
    .concat();
    assert!(unchallenged(&case(&challenged)).is_empty());
    // A defeated line, then challenged.
    let defeated_line = [
        claim("T"),
        claim("S"),
        line("I", "S", "T", r#" assertionDeclaration="defeated""#),
    ]
    .concat();
    assert_eq!(
        unchallenged(&case(&defeated_line)),
        vec![(ids(&["T", "S"]), Some("I".to_owned()))]
    );
    let answered = [
        defeated_line,
        claim("K"),
        line("CH", "K", "I", r#" isCounter="true""#),
    ]
    .concat();
    assert!(unchallenged(&case(&answered)).is_empty());
}
