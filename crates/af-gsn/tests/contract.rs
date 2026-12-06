//! To be supported by contract (M9 of `docs/roadmap/modular-extension.md`,
//! MX18): read (R29 of `docs/standards/sacm-gsn-mapping.md`), set and
//! cleared (W70), refused where Table 1:4-1 and §1:4.3.2 refuse it, and
//! checked (AF-GSN-020). The mark is a Goal declared `needsSupport` and
//! tagged `assuranceForge.gsn.supportedByContract` = `true`: the one
//! declaration slot the undeveloped mark uses too, the tag saying which.
//! Each write reads back strictly with no diagnostic; each refusal leaves
//! the document as it was, to the byte.

use af_gsn::ElementKind;
use af_gsn::commands::{
    AddError, Challenged, Refusal, Target, TextSet, add, add_away, add_module_reference, challenge,
    choices, connect_node, connect_targets, move_node, move_targets, set_supported_by_contract,
    set_undeveloped, supported_by_contract_change, undeveloped_change,
};
use af_gsn::view::{
    Code, NodeKind, SUPPORTED_BY_CONTRACT_KEY, SUPPORTED_BY_CONTRACT_VALUE, View, view,
};
use af_gsn::wellformed::{self, Rule};
use sacm::model::{AssertionDeclaration, Document};
use sacm::xmi::{self, Mode, ReadOptions, WriteOptions};

fn strict(bytes: &[u8]) -> sacm::xmi::ReadOutput {
    xmi::read(bytes, &ReadOptions::default().with_mode(Mode::Strict))
        .unwrap_or_else(|error| panic!("a strict read refused it: {error:?}"))
}

fn read(bytes: &[u8]) -> Document {
    let output = strict(bytes);
    assert!(
        output.diagnostics().is_empty(),
        "setup: the strict read reported {:?}",
        output.diagnostics()
    );
    output.document().clone()
}

fn sample(name: &str) -> Document {
    let path = format!("{}/../../testdata/sacm/{name}", env!("CARGO_MANIFEST_DIR"));
    let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"));
    read(&bytes)
}

fn bytes(document: &Document) -> String {
    xmi::write(document, &WriteOptions::default()).expect("written")
}

/// Written and read back strictly: no diagnostic, the same document, and
/// the same bytes written again.
fn reads_back(document: &Document) {
    let written = bytes(document);
    let read = strict(written.as_bytes());
    assert!(read.diagnostics().is_empty(), "{:?}", read.diagnostics());
    assert_eq!(read.document(), document, "reads back as written");
    assert_eq!(bytes(read.document()), written);
}

fn node<'v>(view: &'v View, id: &str) -> &'v af_gsn::view::Node {
    view.nodes
        .iter()
        .find(|node| node.id == id)
        .unwrap_or_else(|| panic!("{id} is drawn"))
}

fn codes(view: &View, id: &str) -> Vec<Code> {
    view.findings
        .iter()
        .filter(|finding| finding.element == id)
        .map(|finding| finding.code)
        .collect()
}

fn rules(document: &Document) -> Vec<(Rule, Vec<String>)> {
    let view = view(document, "en");
    wellformed::check(document, &view)
        .into_iter()
        .map(|finding| (finding.rule, finding.nodes))
        .collect()
}

/// The values of the element's to-be-supported-by-contract tags.
fn tags(document: &Document, id: &str) -> Vec<String> {
    document
        .get(id)
        .expect("held")
        .tagged_values()
        .filter(|tag| {
            tag.key()
                .and_then(|key| key.values().first())
                .and_then(|value| value.content())
                == Some(SUPPORTED_BY_CONTRACT_KEY)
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

fn declaration(document: &Document, id: &str) -> Option<AssertionDeclaration> {
    document.get(id).expect("held").assertion_declaration()
}

fn element(kind: &str, id: &str, attributes: &str, body: &str) -> String {
    format!(
        r#"<argumentElement xmi:type="sacm:{kind}" xmi:id="{id}"{attributes}><name content="{id}"/>{body}</argumentElement>"#
    )
}

fn contract_tag(id: &str, value: &str) -> String {
    format!(
        r#"<taggedValue xmi:id="tv_{id}"><key><value content="{SUPPORTED_BY_CONTRACT_KEY}"/></key><content><value content="{value}"/></content></taggedValue>"#
    )
}

/// Two argument packages: `a`, holding `body`; `b`, with a Goal `bg`.
fn case(body: &str) -> Document {
    let text = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="a"><name content="A"/>
    {body}
  </argumentPackage>
  <argumentPackage xmi:id="b"><name content="B"/>
    {bg}
  </argumentPackage>
</sacm:AssuranceCasePackage>"#,
        bg = element("Claim", "bg", "", "")
    );
    read(text.as_bytes())
}

/// Sets the mark of `id` in `document`, from its view now.
fn set(document: &mut Document, id: &str, contract: bool) -> Result<TextSet, AddError> {
    let shown = view(document, "en");
    set_supported_by_contract(document, &shown, id, contract)
}

/// Asserts that `outcome` refused with `refusal`, leaving `before` as it was.
fn refused<T: std::fmt::Debug>(
    outcome: Result<T, AddError>,
    refusal: Refusal,
    document: &Document,
    before: &str,
) {
    match outcome {
        Err(AddError::Refused(got)) => assert_eq!(got, refusal),
        other => panic!("expected {refusal:?}, got {other:?}"),
    }
    assert_eq!(bytes(document), before, "a refusal changes nothing");
}

// ===== Reading (R29) =====

#[test]
fn r29_the_fixture_reads_its_marks() {
    let document = sample("modular-contract.sacm.xmi");
    let view = view(&document, "en");

    let braking = node(&view, "G2");
    assert_eq!(braking.kind, NodeKind::Goal);
    assert!(braking.supported_by_contract);
    // Mutually exclusive with undeveloped (Table 1:4-1): drawn instead.
    assert!(!braking.undeveloped);
    assert!(braking.needs_support());

    let steering = node(&view, "G3");
    assert!(steering.undeveloped);
    assert!(!steering.supported_by_contract);
    assert!(steering.needs_support());

    // With "to be instantiated" (Table 1:4-1's combined mark).
    let pattern = node(&view, "G4");
    assert!(pattern.supported_by_contract);
    assert!(pattern.uninstantiated);
    assert!(!pattern.undeveloped);

    let top = node(&view, "G1");
    assert!(!top.supported_by_contract && !top.undeveloped && !top.needs_support());

    // No view code on any element, and no GSN problem but the pattern
    // notation's information on G4 (AF-GSN-011).
    assert!(view.findings.is_empty(), "{:?}", view.findings);
    assert_eq!(
        rules(&document),
        vec![(Rule::PatternNotation, vec!["G4".to_owned()])]
    );
}

#[test]
fn r29_a_tag_that_does_not_mark_a_goal_declared_needs_support_is_not_drawn() {
    let document = sample("modular-contract-checks.sacm.xmi");
    let view = view(&document, "en");

    // On an assumption: drawn as one, AF-VIEW-023.
    let assumption = node(&view, "A1");
    assert_eq!(assumption.kind, NodeKind::Assumption);
    assert!(!assumption.supported_by_contract);
    assert_eq!(codes(&view, "A1"), vec![Code::ContractMarkNotDrawn]);

    // On an asserted goal: a plain goal.
    let asserted = node(&view, "G3");
    assert!(!asserted.supported_by_contract && !asserted.undeveloped);
    assert_eq!(codes(&view, "G3"), vec![Code::ContractMarkNotDrawn]);

    // A value other than `true`: the goal is undeveloped, as R3 reads it.
    let other = node(&view, "G4");
    assert!(other.undeveloped && !other.supported_by_contract);
    assert_eq!(codes(&view, "G4"), vec![Code::ContractMarkNotDrawn]);

    // Drawn, with no code.
    assert!(node(&view, "G1").supported_by_contract);
    assert!(codes(&view, "G1").is_empty());
    assert_eq!(Code::ContractMarkNotDrawn.as_str(), "AF-VIEW-023");
}

#[test]
fn r29_an_away_goal_shows_the_cited_goals_mark() {
    let document = sample("modular-contract-checks.sacm.xmi");
    let view = view(&document, "en");
    let away = node(&view, "away_braking");
    assert!(away.away.is_some());
    assert!(away.supported_by_contract);
    assert!(!away.undeveloped);
    // Its own tags are kept and not drawn (R12): none here, and no code.
    assert!(codes(&view, "away_braking").is_empty());
}

#[test]
fn r29_several_tags_mark_the_goal_only_when_every_one_says_true() {
    let both = format!(
        "{}{}",
        contract_tag("one", SUPPORTED_BY_CONTRACT_VALUE),
        contract_tag("two", SUPPORTED_BY_CONTRACT_VALUE)
    );
    let document = case(&element(
        "Claim",
        "g",
        r#" assertionDeclaration="needsSupport""#,
        &both,
    ));
    let shown = view(&document, "en");
    assert!(node(&shown, "g").supported_by_contract);
    assert!(codes(&shown, "g").is_empty());

    let mixed = format!(
        "{}{}",
        contract_tag("one", SUPPORTED_BY_CONTRACT_VALUE),
        contract_tag("two", "maybe")
    );
    let document = case(&element(
        "Claim",
        "g",
        r#" assertionDeclaration="needsSupport""#,
        &mixed,
    ));
    let shown = view(&document, "en");
    assert!(node(&shown, "g").undeveloped);
    assert!(!node(&shown, "g").supported_by_contract);
    assert_eq!(codes(&shown, "g"), vec![Code::ContractMarkNotDrawn]);

    // One tag whose content says `true` in one language and `false` in
    // another, or says nothing: every value of it counts.
    for content in [
        r#"<content><value lang="en" content="true"/><value lang="ja" content="false"/></content>"#,
        "",
    ] {
        let tag = format!(
            r#"<taggedValue xmi:id="tv_g"><key><value content="{SUPPORTED_BY_CONTRACT_KEY}"/></key>{content}</taggedValue>"#
        );
        let document = case(&element(
            "Claim",
            "g",
            r#" assertionDeclaration="needsSupport""#,
            &tag,
        ));
        let shown = view(&document, "en");
        assert!(node(&shown, "g").undeveloped, "{content}");
        assert!(!node(&shown, "g").supported_by_contract, "{content}");
        assert_eq!(codes(&shown, "g"), vec![Code::ContractMarkNotDrawn]);
    }
}

// ===== Setting and clearing (W70) =====

#[test]
fn w70_marks_a_goal_and_clears_the_mark_reading_back_as_written() {
    let mut document = case(&element("Claim", "g", "", ""));
    let before = bytes(&document);

    let marked = set(&mut document, "g", true).expect("marked");
    assert!(matches!(marked, TextSet::Changed(_)));
    assert_eq!(
        declaration(&document, "g"),
        Some(AssertionDeclaration::NeedsSupport)
    );
    assert_eq!(tags(&document, "g"), vec![SUPPORTED_BY_CONTRACT_VALUE]);
    let shown = view(&document, "en");
    assert!(node(&shown, "g").supported_by_contract);
    assert!(!node(&shown, "g").undeveloped);
    assert!(shown.findings.is_empty());
    reads_back(&document);

    // Again: nothing to do.
    assert!(matches!(
        set(&mut document, "g", true).expect("set"),
        TextSet::Unchanged
    ));

    let cleared = set(&mut document, "g", false).expect("cleared");
    assert!(matches!(cleared, TextSet::Changed(_)));
    assert_eq!(
        declaration(&document, "g"),
        Some(AssertionDeclaration::Asserted)
    );
    assert!(tags(&document, "g").is_empty());
    let shown = view(&document, "en");
    assert!(!node(&shown, "g").supported_by_contract);
    reads_back(&document);
    // `asserted` is the default the writer leaves out: the file is as it
    // was before the mark.
    assert_eq!(bytes(&document), before);
    // Clearing a mark that is not there: nothing.
    assert!(matches!(
        set(&mut document, "g", false).expect("set"),
        TextSet::Unchanged
    ));
}

#[test]
fn w70_the_one_slot_carries_both_marks_and_setting_one_replaces_the_other() {
    let mut document = case(&element(
        "Claim",
        "g",
        r#" assertionDeclaration="needsSupport""#,
        "",
    ));
    assert!(node(&view(&document, "en"), "g").undeveloped);

    // Undeveloped to supported by contract: the tag is added, the
    // declaration kept.
    set(&mut document, "g", true).expect("marked");
    assert_eq!(
        declaration(&document, "g"),
        Some(AssertionDeclaration::NeedsSupport)
    );
    let shown = view(&document, "en");
    assert!(node(&shown, "g").supported_by_contract && !node(&shown, "g").undeveloped);
    reads_back(&document);

    // And back: W26 marking it undeveloped removes the tag.
    let shown = view(&document, "en");
    assert_eq!(undeveloped_change(&document, &shown, "g", true), Ok(true));
    set_undeveloped(&mut document, &shown, "g", true).expect("undeveloped");
    assert!(tags(&document, "g").is_empty());
    let shown = view(&document, "en");
    assert!(node(&shown, "g").undeveloped && !node(&shown, "g").supported_by_contract);
    reads_back(&document);

    // Clearing the undeveloped mark of a goal to be supported by contract
    // changes nothing: it has none.
    set(&mut document, "g", true).expect("marked");
    let shown = view(&document, "en");
    assert_eq!(undeveloped_change(&document, &shown, "g", false), Ok(false));
}

#[test]
fn w70_a_tag_not_drawn_is_set_true_and_any_other_removed() {
    let tags_given = format!(
        "{}{}",
        contract_tag("one", "false"),
        contract_tag("two", "maybe")
    );
    let mut document = case(&element("Claim", "g", "", &tags_given));
    assert_eq!(
        codes(&view(&document, "en"), "g"),
        vec![Code::ContractMarkNotDrawn]
    );
    set(&mut document, "g", true).expect("marked");
    assert_eq!(tags(&document, "g"), vec![SUPPORTED_BY_CONTRACT_VALUE]);
    let shown = view(&document, "en");
    assert!(node(&shown, "g").supported_by_contract);
    assert!(codes(&shown, "g").is_empty());
    reads_back(&document);
}

#[test]
fn w70_only_a_goal_is_marked() {
    let body = [
        element("Claim", "g", "", ""),
        element("Claim", "as", r#" assertionDeclaration="assumed""#, ""),
        element("Claim", "j", r#" assertionDeclaration="axiomatic""#, ""),
        element("ArgumentReasoning", "s", "", ""),
        element("ArtifactReference", "sn", "", ""),
        element("ArtifactReference", "c", "", ""),
        element("Claim", "d", r#" assertionDeclaration="defeated""#, ""),
        element(
            "AssertedContext",
            "ctx_as",
            r#" source="as" target="g""#,
            "",
        ),
        element("AssertedContext", "ctx_j", r#" source="j" target="g""#, ""),
        element("AssertedContext", "ctx_c", r#" source="c" target="g""#, ""),
        element("AssertedEvidence", "ev", r#" source="sn" target="g""#, ""),
    ]
    .concat();
    let mut document = case(&body);
    let before = bytes(&document);
    for id in ["as", "j", "s", "sn", "c", "d"] {
        let shown = view(&document, "en");
        assert_eq!(
            supported_by_contract_change(&document, &shown, id, true),
            Err(Refusal::NotAContractGoal),
            "{id}"
        );
        refused(
            set(&mut document, id, true),
            Refusal::NotAContractGoal,
            &document,
            &before,
        );
    }
    // A relationship, and an id of nothing, are no node.
    refused(
        set(&mut document, "ev", true),
        Refusal::NotANode,
        &document,
        &before,
    );
    refused(
        set(&mut document, "none", true),
        Refusal::NotANode,
        &document,
        &before,
    );
    assert_eq!(Refusal::NotAContractGoal.code(), "AF-EDIT-078");
}

#[test]
fn w70_a_counter_goal_is_not_marked() {
    let mut document = case(&element("Claim", "g", "", ""));
    let shown = view(&document, "en");
    let counter = challenge(
        &mut document,
        &shown,
        Challenged::Node("g"),
        ElementKind::Goal,
    )
    .expect("challenged")
    .element;
    let before = bytes(&document);
    refused(
        set(&mut document, &counter, true),
        Refusal::NotAContractGoal,
        &document,
        &before,
    );
}

#[test]
fn w70_an_away_goal_shows_the_cited_goals_mark_and_is_not_marked_itself() {
    let mut document = sample("modular-contract-checks.sacm.xmi");
    let before = bytes(&document);
    for contract in [true, false] {
        refused(
            set(&mut document, "away_braking", contract),
            Refusal::AwayRepeats,
            &document,
            &before,
        );
    }
}

#[test]
fn w70_a_supported_goal_is_not_marked_but_its_mark_is_cleared() {
    let body = [
        element("Claim", "g", "", ""),
        element("Claim", "sub", "", ""),
        element(
            "AssertedInference",
            "inf",
            r#" source="sub" target="g""#,
            "",
        ),
    ]
    .concat();
    let mut document = case(&body);
    let before = bytes(&document);
    refused(
        set(&mut document, "g", true),
        Refusal::ContractGoalSupported,
        &document,
        &before,
    );
    assert_eq!(Refusal::ContractGoalSupported.code(), "AF-EDIT-077");

    // A file's mark on a supported goal (AF-GSN-020) is cleared.
    let mut document = sample("modular-contract-checks.sacm.xmi");
    assert!(
        rules(&document)
            .iter()
            .any(|(rule, nodes)| *rule == Rule::ContractGoalSupported && nodes == &["G1"])
    );
    set(&mut document, "G1", false).expect("cleared");
    assert!(
        !rules(&document)
            .iter()
            .any(|(rule, _)| *rule == Rule::ContractGoalSupported)
    );
    reads_back(&document);
}

// ===== Support under a marked goal (§1:4.3.2) =====

#[test]
fn w70_nothing_is_added_in_support_under_a_marked_goal_but_context_is() {
    let mut document = sample("modular-contract.sacm.xmi");
    let before = bytes(&document);
    let shown = view(&document, "en");
    let offered = choices(&document, &shown, Target::Node("G2"));
    for choice in &offered {
        let support = matches!(
            choice.kind,
            ElementKind::Goal | ElementKind::Strategy | ElementKind::Solution
        );
        if support {
            assert_eq!(
                choice.refusal,
                Some(Refusal::ContractGoalSupported),
                "{:?}",
                choice.kind
            );
            assert!(!choice.develops);
        } else {
            assert_eq!(choice.refusal, None, "{:?}", choice.kind);
        }
    }
    for kind in [
        ElementKind::Goal,
        ElementKind::Strategy,
        ElementKind::Solution,
    ] {
        let shown = view(&document, "en");
        refused(
            add(&mut document, &shown, Target::Node("G2"), kind),
            Refusal::ContractGoalSupported,
            &document,
            &before,
        );
    }
    // An away goal and a module reference in support are refused too.
    let shown = view(&document, "en");
    refused(
        add_away(&mut document, &shown, "G2", ElementKind::Goal, "BG1", false),
        Refusal::ContractGoalSupported,
        &document,
        &before,
    );
    let shown = view(&document, "en");
    refused(
        add_module_reference(&mut document, &shown, "G2", "pkg_braking", false),
        Refusal::ContractGoalSupported,
        &document,
        &before,
    );
    // Context is no support: added, and the mark stays.
    let shown = view(&document, "en");
    add(
        &mut document,
        &shown,
        Target::Node("G2"),
        ElementKind::Context,
    )
    .expect("context");
    let shown = view(&document, "en");
    assert!(node(&shown, "G2").supported_by_contract);
    let shown = view(&document, "en");
    add_module_reference(&mut document, &shown, "G2", "pkg_braking", true).expect("context");
    assert!(node(&view(&document, "en"), "G2").supported_by_contract);
    reads_back(&document);
}

#[test]
fn w70_nothing_is_moved_or_connected_in_support_under_a_marked_goal() {
    let mut document = sample("modular-contract.sacm.xmi");
    let shown = view(&document, "en");
    // G3 supports G1 through S1; moved under G2 it would support G2.
    let targets = move_targets(&document, &shown, "G3").expect("movable");
    let to_g2 = targets
        .nodes
        .iter()
        .find(|target| target.node == "G2")
        .expect("G2 listed");
    assert_eq!(to_g2.refusal, Some(Refusal::ContractGoalSupported));
    let before = bytes(&document);
    refused(
        move_node(&mut document, &shown, "G3", Target::Node("G2")),
        Refusal::ContractGoalSupported,
        &document,
        &before,
    );
    let targets = connect_targets(&document, &shown, "G3").expect("connectable");
    let to_g2 = targets
        .nodes
        .iter()
        .find(|target| target.node == "G2")
        .expect("G2 listed");
    assert_eq!(to_g2.refusal, Some(Refusal::ContractGoalSupported));
    refused(
        connect_node(&mut document, &shown, "G3", "G2"),
        Refusal::ContractGoalSupported,
        &document,
        &before,
    );
}

// ===== The GSN check (AF-GSN-020) =====

#[test]
fn af_gsn_020_a_marked_goal_supported_in_its_module_is_an_error() {
    let document = sample("modular-contract-checks.sacm.xmi");
    let shown = view(&document, "en");
    let found: Vec<_> = wellformed::check(&document, &shown)
        .into_iter()
        .filter(|finding| finding.rule == Rule::ContractGoalSupported)
        .collect();
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].nodes, vec!["G1".to_owned()]);
    assert_eq!(found[0].relationship, None);
    assert_eq!(Rule::ContractGoalSupported.code(), "AF-GSN-020");
    assert_eq!(found[0].requirement(&shown), "GSN3-MOD-013");
    assert!(Rule::ContractGoalSupported.is_error());
    // Not the undeveloped check: the goal is not undeveloped.
    assert!(
        !wellformed::check(&document, &shown)
            .iter()
            .any(|finding| finding.rule == Rule::UndevelopedSupported)
    );
    // No repair: which of the mark and the support goes is the author's.
    assert!(af_gsn::commands::repairs(&document, &shown, &found[0]).is_empty());
    // An away goal showing the mark is not reported: nothing is under it
    // here (AF-GSN-014 would say so), and the fixture's away goal has none.
    assert!(
        !found
            .iter()
            .any(|finding| finding.nodes == ["away_braking"])
    );
}

#[test]
fn af_gsn_020_is_found_once_however_many_lines_support_the_goal() {
    let body = [
        element(
            "Claim",
            "g",
            r#" assertionDeclaration="needsSupport""#,
            &contract_tag("g", SUPPORTED_BY_CONTRACT_VALUE),
        ),
        element("Claim", "one", "", ""),
        element("Claim", "two", "", ""),
        element("ArtifactReference", "sn", "", ""),
        element(
            "AssertedInference",
            "inf_one",
            r#" source="one" target="g""#,
            "",
        ),
        element(
            "AssertedInference",
            "inf_two",
            r#" source="two" target="g""#,
            "",
        ),
        element("AssertedEvidence", "ev", r#" source="sn" target="g""#, ""),
    ]
    .concat();
    let document = case(&body);
    let found: Vec<_> = rules(&document)
        .into_iter()
        .filter(|(rule, _)| *rule == Rule::ContractGoalSupported)
        .collect();
    assert_eq!(
        found,
        vec![(Rule::ContractGoalSupported, vec!["g".to_owned()])]
    );
}

#[test]
fn r29_a_counter_goal_s_tag_is_kept_and_not_drawn() {
    // A counter goal declared `needsSupport` with the tag: the editor never
    // sets it (AF-EDIT-078), so the view does not draw it either. Drawn
    // undeveloped, as R3 reads the declaration, with AF-VIEW-023.
    let document = case(&format!(
        "{}{}{}",
        element("Claim", "g", "", ""),
        element(
            "Claim",
            "cg",
            r#" assertionDeclaration="needsSupport""#,
            &contract_tag("cg", SUPPORTED_BY_CONTRACT_VALUE)
        ),
        r#"<argumentElement xmi:type="sacm:AssertedInference" xmi:id="ch" source="cg" target="g" isCounter="true"><name content="ch"/></argumentElement>"#
    ));
    let view = view(&document, "en");
    let counter = node(&view, "cg");
    assert_eq!(counter.kind, NodeKind::Goal);
    assert!(counter.undeveloped && !counter.supported_by_contract);
    assert_eq!(codes(&view, "cg"), vec![Code::ContractMarkNotDrawn]);
    assert_eq!(tags(&document, "cg"), vec!["true".to_owned()]);
}

#[test]
fn w26_marking_a_goal_with_a_tag_not_drawn_undeveloped_removes_the_tag() {
    // An asserted goal with a `true` tag (AF-VIEW-023, as G3 of
    // modular-contract-checks.sacm.xmi). Marked undeveloped it is declared
    // `needsSupport`: kept, the tag would make R29 read it as to be
    // supported by contract, so it goes, in the same undo step.
    let mut document = case(&element(
        "Claim",
        "G3",
        "",
        &contract_tag("G3", SUPPORTED_BY_CONTRACT_VALUE),
    ));
    assert_eq!(
        codes(&view(&document, "en"), "G3"),
        vec![Code::ContractMarkNotDrawn]
    );
    let shown = view(&document, "en");
    assert!(undeveloped_change(&document, &shown, "G3", true).expect("allowed"));
    assert!(matches!(
        set_undeveloped(&mut document, &shown, "G3", true),
        Ok(TextSet::Changed(_))
    ));
    let after = view(&document, "en");
    let g3 = node(&after, "G3");
    assert!(g3.undeveloped && !g3.supported_by_contract);
    assert!(codes(&after, "G3").is_empty());
    assert!(tags(&document, "G3").is_empty());
    assert_eq!(
        declaration(&document, "G3"),
        Some(AssertionDeclaration::NeedsSupport)
    );
    reads_back(&document);
}
