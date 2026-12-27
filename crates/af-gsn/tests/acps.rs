//! Assurance claim points read and drawn (E11 and R17 of
//! `docs/standards/sacm-gsn-mapping.md`; G2 of
//! `docs/roadmap/milestone-2-acps.md`).

use af_gsn::ElementKind;
use af_gsn::commands::{
    AcpKind, AddError, Line, Refusal, acp_choices, acp_node_refusal, acp_removal, add_acp,
    line_removal, link_acp, removal, remove, remove_acp, remove_line,
};
use af_gsn::view::{
    Acp, Code, Confidence, argument_package_of, confidence_modules, of_package, view,
};
use sacm::model::{Document, ElementKind as SacmKind};
use sacm::xmi::{self, Mode, ReadOptions, WriteOptions};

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

fn acp(relationship: &str, claim: &str, label: &str, package: Option<&str>) -> Acp {
    // The first edge of each relationship of the fixture.
    let (from, to) = match relationship {
        "I1" => ("G1", "S1"),
        "E1" => ("G2", "Sn1"),
        "E2" => ("G3", "Sn2"),
        "X1" => ("G1", "C1"),
        other => panic!("no first edge known for {other}"),
    };
    Acp {
        relationship: relationship.to_owned(),
        from: from.to_owned(),
        to: to.to_owned(),
        claim: claim.to_owned(),
        label: label.to_owned(),
        package: package.map(str::to_owned),
        // The fixture's one description (R17).
        description: claim == "ACP1",
    }
}

#[test]
fn e11_a_meta_claim_of_a_support_or_context_line_is_an_acp() {
    let document = sample("acps.sacm.xmi");
    let shown = view(&document, "en");
    assert_eq!(
        shown.acps,
        vec![
            // On the inference through S1, a description (§1:5.3.3).
            acp("I1", "ACP1", "ACP1", None),
            // On a line of evidence, a confidence argument in its own
            // package, labelled with it (§1:5.2.3).
            acp("E1", "ACP2", "ACP2[Confidence]", Some("argpkg_confidence")),
            // On a line of context, a confidence goal of the same argument.
            acp("X1", "ACP4", "ACP4", None),
        ]
    );
    // No metaClaim is left undrawn.
    assert!(
        shown
            .findings
            .iter()
            .all(|finding| finding.code != Code::MetaClaimNotDrawn)
    );
}

#[test]
fn r17_a_description_is_not_a_node_and_a_supported_confidence_goal_is() {
    let document = sample("acps.sacm.xmi");
    let shown = view(&document, "en");
    let drawn = |id: &str| shown.nodes.iter().any(|node| node.id == id);
    // ACP1 says what it is in its text alone: the ACP shows it.
    assert!(!drawn("ACP1"));
    assert!(
        shown
            .unplaced
            .iter()
            .any(|item| item.id == "ACP1" && item.code == Code::AcpDescription)
    );
    assert_eq!(Code::AcpDescription.as_str(), "AF-VIEW-015");
    // ACP4 is supported: a Goal of the argument. ACP2 is in another package.
    assert!(drawn("ACP4"));
    assert!(drawn("ACP2"));
}

#[test]
fn a_package_diagram_keeps_the_acps_of_its_lines() {
    let document = sample("acps.sacm.xmi");
    let whole = view(&document, "en");
    let main = of_package(&document, &whole, "argpkg_main")
        .unwrap_or_else(|| panic!("argpkg_main is a package"));
    assert_eq!(main.acps.len(), 3);
    let confidence = of_package(&document, &whole, "argpkg_confidence")
        .unwrap_or_else(|| panic!("argpkg_confidence is a package"));
    assert!(confidence.acps.is_empty());
}

fn case(relationships: &str, claims: &str) -> Document {
    read(format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <argumentPackage xmi:id="p">
    <argumentElement xmi:type="sacm:Claim" xmi:id="g" />
    <argumentElement xmi:type="sacm:Claim" xmi:id="sub" />
    <argumentElement xmi:type="sacm:Claim" xmi:id="k" />
    {claims}
    {relationships}
  </argumentPackage>
</sacm:AssuranceCasePackage>"#
    )
    .as_bytes())
}

#[test]
fn e11_a_meta_claim_of_a_challenge_or_of_anything_but_a_claim_is_not_drawn() {
    // On a challenge: GSN puts no ACP there.
    let document = case(
        r#"<argumentElement xmi:type="sacm:AssertedInference" xmi:id="i" source="sub" target="g" />
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="ch" source="k" target="g" isCounter="true" metaClaim="c" />"#,
        r#"<argumentElement xmi:type="sacm:Claim" xmi:id="c" />"#,
    );
    let shown = view(&document, "en");
    assert!(shown.acps.is_empty());
    assert!(
        shown
            .findings
            .iter()
            .any(|finding| finding.element == "ch" && finding.code == Code::MetaClaimNotDrawn)
    );
    // The Claim it names is a node: it is not a description of an ACP.
    assert!(shown.nodes.iter().any(|node| node.id == "c"));
}

#[test]
fn r17_a_claim_also_named_by_a_claim_is_drawn() {
    // c is the metaClaim of the line and of the Claim k: not only an ACP's.
    let document = case(
        r#"<argumentElement xmi:type="sacm:AssertedInference" xmi:id="i" source="sub" target="g" metaClaim="c" />"#,
        r#"<argumentElement xmi:type="sacm:Claim" xmi:id="c" />
    <argumentElement xmi:type="sacm:Claim" xmi:id="k2" metaClaim="c" />"#,
    );
    let shown = view(&document, "en");
    assert_eq!(shown.acps.len(), 1);
    assert!(shown.nodes.iter().any(|node| node.id == "c"));
}

fn line<'a>(relationship: &'a str, from: &'a str, to: &'a str) -> Line<'a> {
    Line {
        relationship,
        from,
        to,
    }
}

fn refusals(document: &Document, at: Line<'_>) -> Vec<Option<Refusal>> {
    let shown = view(document, "en");
    acp_choices(document, &shown, at)
        .choices
        .into_iter()
        .map(|(_, refusal)| refusal)
        .collect()
}

#[test]
fn w33_a_support_or_context_line_takes_an_acp_on_its_first_line_only() {
    let document = sample("acps.sacm.xmi");
    let shown = view(&document, "en");
    // The next identifier is above every ACP the file has.
    assert_eq!(
        acp_choices(&document, &shown, line("E2", "G3", "Sn2")).identifier,
        "ACP5"
    );
    assert_eq!(
        refusals(&document, line("E2", "G3", "Sn2")),
        [None, None, None]
    );
    assert_eq!(
        refusals(&document, line("X1", "G1", "C1")),
        [None, None, None]
    );
    // An inference through a Strategy: on its first line, into S1, and not
    // on a premise's below it (GSN v3 §1:5.3.3).
    assert_eq!(
        refusals(&document, line("I1", "G1", "S1")),
        [None, None, None]
    );
    assert_eq!(
        refusals(&document, line("I1", "S1", "G2")),
        [Some(Refusal::NotTheFirstLine); 3]
    );
    assert_eq!(
        refusals(&document, line("E2", "G1", "Sn2")),
        [Some(Refusal::NotANode); 3]
    );
    // Not on a node, other than one SACM 2.4 will let it on.
    assert_eq!(acp_node_refusal(&shown, "Sn1"), Refusal::AcpNeedsSacm24);
    assert_eq!(acp_node_refusal(&shown, "C1"), Refusal::AcpNeedsSacm24);
    assert_eq!(acp_node_refusal(&shown, "G1"), Refusal::NotAnAcpPlace);
    assert_eq!(Refusal::NotAnAcpPlace.code(), "AF-EDIT-029");
    assert_eq!(Refusal::AcpNeedsSacm24.code(), "AF-EDIT-030");
}

#[test]
fn w33_a_challenge_takes_no_acp() {
    let document = case(
        r#"<argumentElement xmi:type="sacm:AssertedInference" xmi:id="i" source="sub" target="g" />
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="ch" source="k" target="g" isCounter="true" />"#,
        "",
    );
    assert_eq!(
        refusals(&document, line("ch", "k", "g")),
        [Some(Refusal::NotAnAcpPlace); 3]
    );
    assert_eq!(
        refusals(&document, line("i", "g", "sub")),
        [None, None, None]
    );
}

fn strict(document: &Document) -> Document {
    let written = xmi::write(document, &WriteOptions::default().with_mode(Mode::Strict))
        .unwrap_or_else(|error| panic!("a strict write refused it: {error:?}"));
    read(written.as_bytes())
}

#[test]
fn w34_a_description_is_a_claim_of_the_lines_package_shown_by_the_acp() {
    let original = sample("acps.sacm.xmi");
    let shown = view(&original, "en");
    let mut document = original.clone();
    let added = add_acp(
        &mut document,
        &shown,
        line("E2", "G3", "Sn2"),
        AcpKind::Description,
        "unused",
    )
    .unwrap_or_else(|error| panic!("{error}"));
    let after = view(&strict(&document), "en");
    assert!(after.acps.contains(&Acp {
        description: true,
        ..acp("E2", &added.element, "ACP5", None)
    }));
    // Not a node: the ACP shows it, and its text is edited as a node's is.
    assert!(!after.nodes.iter().any(|node| node.id == added.element));
    assert!(
        after
            .descriptions
            .iter()
            .any(|node| node.id == added.element)
    );
    assert_eq!(
        argument_package_of(&document, &added.element).as_deref(),
        Some("argpkg_main")
    );
    // No package is made, and nothing else changed.
    let packages = |document: &Document| {
        document
            .elements()
            .filter(|element| element.kind() == SacmKind::ArgumentPackage)
            .count()
    };
    assert_eq!(packages(&document), packages(&original));
    assert_eq!(after.nodes.len(), shown.nodes.len());
    assert_eq!(after.findings.len(), shown.findings.len());
}

#[test]
fn w34_a_confidence_argument_is_a_new_package_beside_the_lines() {
    let original = sample("acps.sacm.xmi");
    let shown = view(&original, "en");
    let mut document = original.clone();
    let added = add_acp(
        &mut document,
        &shown,
        line("X1", "G1", "C1"),
        AcpKind::Argument,
        "Confidence ACP5",
    )
    .unwrap_or_else(|error| panic!("{error}"));
    let read_back = strict(&document);
    let after = view(&read_back, "en");
    let package = argument_package_of(&read_back, &added.element)
        .unwrap_or_else(|| panic!("the Claim is in a package"));
    assert_ne!(package, "argpkg_main");
    // Beside the line's package, in the assurance case.
    let holder = read_back
        .get(package.as_str())
        .and_then(|found| found.parent())
        .map(|parent| parent.id().as_str().to_owned());
    assert_eq!(holder.as_deref(), Some("case_acps"));
    // The ACP already on X1 stays, and the new one is labelled with the
    // package (§1:5.2.3); its Claim is that package's top goal, a node.
    let on_x1: Vec<&Acp> = after
        .acps
        .iter()
        .filter(|acp| acp.relationship == "X1")
        .collect();
    assert_eq!(on_x1.len(), 2);
    assert_eq!(on_x1[0].claim, "ACP4");
    assert_eq!(on_x1[1].label, "ACP5[Confidence ACP5]");
    assert_eq!(on_x1[1].package.as_deref(), Some(package.as_str()));
    assert!(after.nodes.iter().any(|node| node.id == added.element));
    let confidence =
        of_package(&read_back, &after, &package).unwrap_or_else(|| panic!("a package"));
    assert_eq!(confidence.nodes.len(), 1);
}

#[test]
fn w34_a_refused_acp_changes_nothing() {
    let original = sample("acps.sacm.xmi");
    let shown = view(&original, "en");
    for kind in [AcpKind::Description, AcpKind::LocalGoal, AcpKind::Argument] {
        let mut document = original.clone();
        match add_acp(&mut document, &shown, line("I1", "S1", "G2"), kind, "x") {
            Err(AddError::Refused(refusal)) => assert_eq!(refusal, Refusal::NotTheFirstLine),
            other => panic!("{kind:?}: {other:?}"),
        }
        assert_eq!(document, original, "{kind:?}");
    }
}

#[test]
fn w34_a_local_goal_is_a_top_goal_of_the_lines_package() {
    let original = sample("acps.sacm.xmi");
    let shown = view(&original, "en");
    let mut document = original.clone();
    let added = add_acp(
        &mut document,
        &shown,
        line("E2", "G3", "Sn2"),
        AcpKind::LocalGoal,
        "unused",
    )
    .unwrap_or_else(|error| panic!("{error}"));
    let read_back = strict(&document);
    let after = view(&read_back, "en");
    // Labelled with its identifier alone: it is in the line's package
    // (GSN v3 §1:5.2.3), and opens nothing else.
    assert!(
        after
            .acps
            .contains(&acp("E2", &added.element, "ACP5", None))
    );
    assert_eq!(
        argument_package_of(&read_back, &added.element).as_deref(),
        Some("argpkg_main")
    );
    // A Goal the diagram draws, reached by no line: a top goal beside the
    // argument the line is in. Not a description.
    let node = after
        .nodes
        .iter()
        .find(|node| node.id == added.element)
        .unwrap_or_else(|| panic!("the goal is a node"));
    assert_eq!(node.kind, af_gsn::view::NodeKind::Goal);
    assert!(!after.edges.iter().any(|edge| edge.to == added.element));
    assert!(
        !after
            .descriptions
            .iter()
            .any(|description| description.id == added.element)
    );
    // Marked as made for its ACP (A10), which a linked goal is not.
    let first = |text: Option<&sacm::model::MultiLangString>| {
        text.and_then(|text| text.values().first())
            .and_then(|value| value.content())
            .map(str::to_owned)
    };
    let tagged = read_back
        .get(added.element.as_str())
        .and_then(|claim| {
            claim
                .tagged_values()
                .find(|tag| first(tag.key()).as_deref() == Some("assuranceForge.gsn.acp"))
        })
        .and_then(|tag| first(tag.content()));
    assert_eq!(tagged.as_deref(), Some("goal"));
    // No package is made, and nothing else changed but the one node.
    let packages = |document: &Document| {
        document
            .elements()
            .filter(|element| element.kind() == SacmKind::ArgumentPackage)
            .count()
    };
    assert_eq!(packages(&document), packages(&original));
    assert_eq!(after.nodes.len(), shown.nodes.len() + 1);
    assert_eq!(after.edges, shown.edges);
    assert_eq!(after.acps.len(), shown.acps.len() + 1);
}

#[test]
fn w18_a_removal_takes_the_description_only_its_lines_named() {
    let original = sample("acps.sacm.xmi");
    let shown = view(&original, "en");
    let mut document = original.clone();
    let added = add_acp(
        &mut document,
        &shown,
        line("E2", "G3", "Sn2"),
        AcpKind::Description,
        "unused",
    )
    .unwrap_or_else(|error| panic!("{error}"));
    let shown = view(&document, "en");
    // Removing Sn2 deletes E2, the only line naming the description: it is
    // listed, and goes too.
    let listed = removal(&document, &shown, "Sn2").unwrap_or_else(|why| panic!("{why:?}"));
    assert_eq!(listed.nodes, ["Sn2".to_owned(), added.element.clone()]);
    remove(&mut document, &shown, "Sn2").unwrap_or_else(|error| panic!("{error}"));
    assert!(document.get(added.element.as_str()).is_none());
    let after = view(&document, "en");
    assert!(!after.nodes.iter().any(|node| node.identifier == "ACP5"));
    // ACP1, on I1, which stays, is kept.
    assert!(after.descriptions.iter().any(|node| node.id == "ACP1"));
}

#[test]
fn r17_a_claim_no_acp_is_drawn_for_is_a_node() {
    // The relationship's source is inside an interface (R15): it draws no
    // edge, so no ACP, and the Claim it names stays in view as a node.
    let document = read(
        br#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <argumentPackage xmi:id="p">
    <name content="P" />
    <argumentElement xmi:type="sacm:Claim" xmi:id="c1"><name content="c1" /></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="d"><name content="d" /></argumentElement>
    <argumentElement xmi:type="sacm:ArgumentPackageInterface" xmi:id="i1" implements="p">
      <name content="i1" />
      <argumentElement xmi:type="sacm:Claim" xmi:id="inside"><name content="inside" /></argumentElement>
    </argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="r" source="inside" target="c1" metaClaim="d"><name content="r" /></argumentElement>
  </argumentPackage>
</sacm:AssuranceCasePackage>"#,
    );
    let shown = view(&document, "en");
    assert!(shown.acps.is_empty());
    assert!(shown.nodes.iter().any(|node| node.id == "d"));
    assert!(
        shown
            .findings
            .iter()
            .any(|finding| finding.element == "r" && finding.code == Code::MetaClaimNotDrawn)
    );
}

fn two_packages(a: &str, b: &str) -> Document {
    read(format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <argumentPackage xmi:id="a"><name content="A" />{a}</argumentPackage>
  <argumentPackage xmi:id="b"><name content="B" />{b}</argumentPackage>
</sacm:AssuranceCasePackage>"#
    )
    .as_bytes())
}

#[test]
fn a_package_diagram_keeps_what_its_challenges_point_at() {
    // CG1, in A, challenges the inference i of B.
    let document = two_packages(
        r#"<argumentElement xmi:type="sacm:Claim" xmi:id="cg"><name content="cg" /></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="ch" source="cg" target="i" isCounter="true"><name content="ch" /></argumentElement>"#,
        r#"<argumentElement xmi:type="sacm:Claim" xmi:id="g"><name content="g" /></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="sub"><name content="sub" /></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="i" source="sub" target="g"><name content="i" /></argumentElement>"#,
    );
    let whole = view(&document, "en");
    let a = of_package(&document, &whole, "a").unwrap_or_else(|| panic!("a package"));
    assert!(a.edges.iter().any(|edge| edge.relationship == "ch"));
    assert!(a.edges.iter().any(|edge| edge.relationship == "i"));
    let elsewhere = |id: &str| {
        a.nodes
            .iter()
            .find(|node| node.id == id)
            .and_then(|node| node.elsewhere.as_ref())
            .map(|elsewhere| elsewhere.package.clone())
    };
    assert_eq!(elsewhere("g").as_deref(), Some("b"));
    assert_eq!(elsewhere("sub").as_deref(), Some("b"));
}

#[test]
fn a_package_diagram_draws_an_acp_with_its_first_edge() {
    // The inference runs from G1 through S1, of A, to G2, of B; its ACP is
    // on the line into S1, which B's diagram keeps for it, with G1 and S1
    // marked as A's.
    let document = two_packages(
        r#"<argumentElement xmi:type="sacm:Claim" xmi:id="G1"><name content="G1" /></argumentElement>
    <argumentElement xmi:type="sacm:ArgumentReasoning" xmi:id="S1"><name content="S1" /></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="c"><name content="c" /></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="I1" source="G2" target="G1" reasoning="S1" metaClaim="c"><name content="I1" /></argumentElement>"#,
        r#"<argumentElement xmi:type="sacm:Claim" xmi:id="G2"><name content="G2" /></argumentElement>"#,
    );
    let whole = view(&document, "en");
    assert_eq!(whole.acps.len(), 1);
    let a = of_package(&document, &whole, "a").unwrap_or_else(|| panic!("a package"));
    assert_eq!(a.acps.len(), 1);
    let b = of_package(&document, &whole, "b").unwrap_or_else(|| panic!("b package"));
    assert!(
        b.edges
            .iter()
            .any(|edge| edge.relationship == "I1" && edge.from == "G1" && edge.to == "S1")
    );
    assert_eq!(b.acps.len(), 1);
    assert!(
        b.nodes
            .iter()
            .filter(|node| node.id == "G1" || node.id == "S1")
            .all(|node| node.elsewhere.as_ref().is_some_and(|at| at.package == "a"))
    );
}

#[test]
fn w19_a_confidence_goal_is_removed_with_its_acp() {
    // ACP4 is a local confidence goal: the line X1 names it. Removing it
    // takes it out of X1's metaClaim, and the ACP goes with it.
    let mut document = sample("acps.sacm.xmi");
    let shown = view(&document, "en");
    let listed = removal(&document, &shown, "ACP4").unwrap_or_else(|why| panic!("{why:?}"));
    assert_eq!(listed.nodes, ["ACP4".to_owned(), "Sn4".to_owned()]);
    // Its ACP, on X1, which stays, goes with it, and is listed.
    assert_eq!(listed.acps, [("X1".to_owned(), "ACP4".to_owned())]);
    remove(&mut document, &shown, "ACP4").unwrap_or_else(|error| panic!("{error}"));
    let after = view(&strict(&document), "en");
    assert!(!after.acps.iter().any(|acp| acp.claim == "ACP4"));
    assert!(after.edges.iter().any(|edge| edge.relationship == "X1"));
    // The other ACPs stay.
    assert_eq!(after.acps.len(), 2);
}

#[test]
fn r17_what_building_a_description_finds_is_said() {
    // ACP1 records a GSN type that does not agree with its class: the file
    // says it, so the problem list does, though ACP1 is not drawn.
    let text = std::fs::read_to_string(format!(
        "{}/../../testdata/sacm/acps.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap_or_else(|error| panic!("setup: {error}"));
    let tagged = text.replacen(
        r#"<name content="HazardsIdentified" />"#,
        r#"<name content="HazardsIdentified" />
      <taggedValue xmi:id="tv_acp1"><key><value content="sacm.import.extensionType" /></key><content><value content="{http://acwg.org/3.0/gsn}Solution" /></content></taggedValue>"#,
        1,
    );
    assert_ne!(tagged, text, "setup: the name is where it was");
    let document = read(tagged.as_bytes());
    let shown = view(&document, "en");
    assert!(shown.descriptions.iter().any(|node| node.id == "ACP1"));
    assert!(
        shown
            .findings
            .iter()
            .any(|finding| finding.element == "ACP1" && finding.code == Code::RecordedTypeNotUsed)
    );
}

#[test]
fn r17_a_description_on_a_line_with_a_declaration_is_one() {
    // An assumed inference is drawn live (E6): its ACP's description is not
    // a node either.
    let mut document = case(
        r#"<argumentElement xmi:type="sacm:AssertedInference" xmi:id="i" source="sub" target="g" assertionDeclaration="assumed"><name content="i" /></argumentElement>"#,
        "",
    );
    let shown = view(&document, "en");
    let added = add_acp(
        &mut document,
        &shown,
        line("i", "g", "sub"),
        AcpKind::Description,
        "x",
    )
    .unwrap_or_else(|error| panic!("{error}"));
    let after = view(&document, "en");
    assert!(
        after
            .descriptions
            .iter()
            .any(|node| node.id == added.element)
    );
    assert!(!after.nodes.iter().any(|node| node.id == added.element));
}

#[test]
fn w19_a_meta_claim_the_diagram_does_not_draw_still_refuses() {
    // The challenge ch names c by metaClaim, which E11 does not draw on a
    // challenge: removing c would change it unseen.
    let mut document = case(
        r#"<argumentElement xmi:type="sacm:AssertedInference" xmi:id="i" source="sub" target="g"><name content="i" /></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="ch" source="k" target="g" isCounter="true" metaClaim="c"><name content="ch" /></argumentElement>"#,
        r#"<argumentElement xmi:type="sacm:Claim" xmi:id="c"><name content="c" /></argumentElement>"#,
    );
    let shown = view(&document, "en");
    assert_eq!(
        removal(&document, &shown, "c").err(),
        Some(Refusal::Entangled)
    );
    assert!(matches!(
        remove(&mut document, &shown, "c"),
        Err(AddError::Refused(Refusal::Entangled))
    ));
}

#[test]
fn w19_a_removal_lists_an_acp_whose_line_goes() {
    // Removing Sn1 deletes E1, which carries ACP2 to the confidence package:
    // the Claim stays, its ACP goes, and the removal says so.
    let document = sample("acps.sacm.xmi");
    let shown = view(&document, "en");
    let listed = removal(&document, &shown, "Sn1").unwrap_or_else(|why| panic!("{why:?}"));
    assert_eq!(listed.nodes, ["Sn1".to_owned()]);
    assert_eq!(listed.acps, [("E1".to_owned(), "ACP2".to_owned())]);
}

#[test]
fn r17_only_a_claim_the_editor_marked_is_a_description() {
    // ACP4 is a confidence goal: removing its only support leaves it named
    // by X1's metaClaim alone, and it stays a Goal of the argument.
    let mut document = sample("acps.sacm.xmi");
    let shown = view(&document, "en");
    remove(&mut document, &shown, "Sn4").unwrap_or_else(|error| panic!("{error}"));
    let after = view(&document, "en");
    assert!(after.nodes.iter().any(|node| node.id == "ACP4"));
    assert!(!after.descriptions.iter().any(|node| node.id == "ACP4"));
    // A Claim another tool wrote, named only by a metaClaim, is a Goal.
    let document = case(
        r#"<argumentElement xmi:type="sacm:AssertedInference" xmi:id="i" source="sub" target="g" metaClaim="c"><name content="i" /></argumentElement>"#,
        r#"<argumentElement xmi:type="sacm:Claim" xmi:id="c"><name content="c" /></argumentElement>"#,
    );
    let shown = view(&document, "en");
    assert_eq!(shown.acps.len(), 1);
    assert!(shown.nodes.iter().any(|node| node.id == "c"));
    // A marked one declared needing support is an undeveloped Goal, drawn.
    let document = case(
        r#"<argumentElement xmi:type="sacm:AssertedInference" xmi:id="i" source="sub" target="g" metaClaim="c"><name content="i" /></argumentElement>"#,
        r#"<argumentElement xmi:type="sacm:Claim" xmi:id="c" assertionDeclaration="needsSupport"><name content="c" /><taggedValue xmi:id="tv_c"><key><value content="assuranceForge.gsn.acp" /></key><content><value content="description" /></content></taggedValue></argumentElement>"#,
    );
    let shown = view(&document, "en");
    assert!(
        shown
            .nodes
            .iter()
            .any(|node| node.id == "c" && node.undeveloped)
    );
}

#[test]
fn e11_a_meta_claim_naming_a_claim_the_view_hides_is_no_acp() {
    // The Claim is inside an interface (R15): no ACP is drawn for it, and
    // the finding names it.
    let document = read(
        br#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <argumentPackage xmi:id="p">
    <name content="P" />
    <argumentElement xmi:type="sacm:Claim" xmi:id="g"><name content="g" /></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="sub"><name content="sub" /></argumentElement>
    <argumentElement xmi:type="sacm:ArgumentPackageInterface" xmi:id="i1" implements="p">
      <name content="i1" />
      <argumentElement xmi:type="sacm:Claim" xmi:id="hidden"><name content="hidden" /></argumentElement>
    </argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="r" source="sub" target="g" metaClaim="hidden"><name content="r" /></argumentElement>
  </argumentPackage>
</sacm:AssuranceCasePackage>"#,
    );
    let shown = view(&document, "en");
    assert!(shown.acps.is_empty());
    assert!(shown.findings.iter().any(|finding| finding.element == "r"
        && finding.code == Code::MetaClaimNotDrawn
        && finding.end.as_deref() == Some("hidden")));
}

#[test]
fn w25_an_inference_with_an_acp_keeps_its_premises() {
    // I1, through S1, carries ACP1: a Goal added under S1, or a premise
    // removed, would change what the ACP is about.
    let mut document = sample("acps.sacm.xmi");
    let shown = view(&document, "en");
    let offered =
        af_gsn::commands::choices(&document, &shown, af_gsn::commands::Target::Node("S1"));
    assert_eq!(
        offered
            .iter()
            .find(|choice| choice.kind == ElementKind::Goal)
            .and_then(|choice| choice.refusal),
        Some(Refusal::Entangled)
    );
    assert_eq!(
        removal(&document, &shown, "G2").err(),
        Some(Refusal::Entangled)
    );
    assert!(matches!(
        remove(&mut document, &shown, "G2"),
        Err(AddError::Refused(Refusal::Entangled))
    ));
}

#[test]
fn w19_a_relationship_with_a_meta_claim_not_drawn_is_not_deleted() {
    // A cited line, drawn neutral, names c by metaClaim: removing its source
    // would delete it and that link unseen.
    let mut document = case(
        r#"<argumentElement xmi:type="sacm:AssertedInference" xmi:id="i" source="sub" target="g" isCitation="true" metaClaim="c"><name content="i" /></argumentElement>"#,
        r#"<argumentElement xmi:type="sacm:Claim" xmi:id="c"><name content="c" /></argumentElement>"#,
    );
    let shown = view(&document, "en");
    assert_eq!(
        removal(&document, &shown, "sub").err(),
        Some(Refusal::Entangled)
    );
    assert!(matches!(
        remove(&mut document, &shown, "sub"),
        Err(AddError::Refused(Refusal::Entangled))
    ));
    // And a metaClaim named twice is one ACP.
    let document = case(
        r#"<argumentElement xmi:type="sacm:AssertedInference" xmi:id="i" source="sub" target="g" metaClaim="c c"><name content="i" /></argumentElement>"#,
        r#"<argumentElement xmi:type="sacm:Claim" xmi:id="c"><name content="c" /></argumentElement>"#,
    );
    assert_eq!(view(&document, "en").acps.len(), 1);
}

// ===== Removing an ACP (W35) =====

/// The fixture with each `from` replaced by its `to`, which must be in it.
fn changed(replacements: &[(&str, &str)]) -> Document {
    let path = format!(
        "{}/../../testdata/sacm/acps.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    let mut text = std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("setup: {error}"));
    for (from, to) in replacements {
        assert!(text.contains(from), "setup: {from} is not in the fixture");
        text = text.replace(from, to);
    }
    read(text.as_bytes())
}

fn meta_claims(document: &Document, relationship: &str) -> Vec<String> {
    document
        .get(relationship)
        .map(|element| {
            element
                .meta_claims()
                .iter()
                .map(|id| id.as_str().to_owned())
                .collect()
        })
        .unwrap_or_default()
}

#[test]
fn w35_a_description_goes_with_its_acp() {
    let original = sample("acps.sacm.xmi");
    let shown = view(&original, "en");
    let plan = acp_removal(&original, &shown, "I1", "ACP1").unwrap_or_else(|why| panic!("{why:?}"));
    assert_eq!(plan.description.as_deref(), Some("ACP1"));
    assert_eq!(plan.argument, None);
    let mut document = original.clone();
    remove_acp(&mut document, &shown, "I1", "ACP1", false)
        .unwrap_or_else(|error| panic!("{error}"));
    let read_back = strict(&document);
    assert!(read_back.get("ACP1").is_none());
    assert!(meta_claims(&read_back, "I1").is_empty());
    let after = view(&read_back, "en");
    assert!(!after.acps.iter().any(|acp| acp.relationship == "I1"));
    // Not left behind as a Goal of its own, and nothing else changed.
    assert_eq!(after.nodes, shown.nodes);
    assert_eq!(after.acps.len(), shown.acps.len() - 1);
    assert!(after.descriptions.is_empty());
}

#[test]
fn w35_a_description_another_acp_shows_stays_for_it() {
    let original = changed(&[(
        r#"xmi:id="E2" source="Sn2" target="G3""#,
        r#"xmi:id="E2" source="Sn2" target="G3" metaClaim="ACP1""#,
    )]);
    let shown = view(&original, "en");
    let plan = acp_removal(&original, &shown, "I1", "ACP1").unwrap_or_else(|why| panic!("{why:?}"));
    assert_eq!(plan.description, None);
    let mut document = original.clone();
    remove_acp(&mut document, &shown, "I1", "ACP1", false)
        .unwrap_or_else(|error| panic!("{error}"));
    let after = view(&strict(&document), "en");
    assert!(meta_claims(&document, "I1").is_empty());
    assert_eq!(meta_claims(&document, "E2"), ["ACP1".to_owned()]);
    assert!(after.descriptions.iter().any(|node| node.id == "ACP1"));
}

#[test]
fn w35_a_goal_of_the_argument_stays_and_only_its_acp_goes() {
    let original = sample("acps.sacm.xmi");
    let shown = view(&original, "en");
    let plan = acp_removal(&original, &shown, "X1", "ACP4").unwrap_or_else(|why| panic!("{why:?}"));
    assert_eq!(plan.description, None);
    assert_eq!(plan.argument, None);
    let mut document = original.clone();
    // Asking for a confidence argument it does not have changes nothing more.
    remove_acp(&mut document, &shown, "X1", "ACP4", true).unwrap_or_else(|error| panic!("{error}"));
    let after = view(&strict(&document), "en");
    assert!(meta_claims(&document, "X1").is_empty());
    assert_eq!(after.nodes, shown.nodes);
    assert_eq!(after.edges.len(), shown.edges.len());
    assert!(!after.acps.iter().any(|acp| acp.relationship == "X1"));
}

#[test]
fn w35_a_confidence_argument_is_kept_or_deleted_with_its_acp() {
    let original = sample("acps.sacm.xmi");
    let shown = view(&original, "en");
    let plan = acp_removal(&original, &shown, "E1", "ACP2").unwrap_or_else(|why| panic!("{why:?}"));
    assert_eq!(plan.description, None);
    let argument = plan
        .argument
        .unwrap_or_else(|| panic!("ACP2 has a confidence argument"));
    assert_eq!(argument.package.as_deref(), Some("argpkg_confidence"));
    assert_eq!(argument.nodes, ["ACP2".to_owned(), "Sn3".to_owned()]);
    assert_eq!(argument.refusal, None);

    // Kept: the package stays, its goal now a top goal of its own.
    let mut kept = original.clone();
    remove_acp(&mut kept, &shown, "E1", "ACP2", false).unwrap_or_else(|error| panic!("{error}"));
    let after = view(&strict(&kept), "en");
    assert!(meta_claims(&kept, "E1").is_empty());
    assert!(kept.get("argpkg_confidence").is_some());
    assert_eq!(after.nodes, shown.nodes);
    assert!(!after.acps.iter().any(|acp| acp.relationship == "E1"));

    // Deleted: the package goes with all it holds, and nothing else does.
    let mut deleted = original.clone();
    remove_acp(&mut deleted, &shown, "E1", "ACP2", true).unwrap_or_else(|error| panic!("{error}"));
    let read_back = strict(&deleted);
    for id in ["argpkg_confidence", "ACP2", "Sn3", "E3"] {
        assert!(read_back.get(id).is_none(), "{id} is deleted");
    }
    let after = view(&read_back, "en");
    let left: Vec<&str> = shown
        .nodes
        .iter()
        .map(|node| node.id.as_str())
        .filter(|id| !["ACP2", "Sn3"].contains(id))
        .collect();
    assert_eq!(
        after
            .nodes
            .iter()
            .map(|node| node.id.as_str())
            .collect::<Vec<_>>(),
        left
    );
    assert_eq!(after.acps.len(), shown.acps.len() - 1);
}

#[test]
fn w35_a_confidence_argument_tied_to_the_rest_is_not_deleted() {
    let cases: [&[(&str, &str)]; 8] = [
        // Another line's ACP names its goal.
        &[(
            r#"xmi:id="E2" source="Sn2" target="G3""#,
            r#"xmi:id="E2" source="Sn2" target="G3" metaClaim="ACP2""#,
        )],
        // The same line carries a second ACP into it.
        &[
            (r#"metaClaim="ACP2""#, r#"metaClaim="ACP2 ACP6""#),
            (
                r#"<argumentElement xmi:type="sacm:ArtifactReference" xmi:id="Sn3">"#,
                r#"<argumentElement xmi:type="sacm:Claim" xmi:id="ACP6"><name content="Second" /></argumentElement>
    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="Sn3">"#,
            ),
        ],
        // One of its lines leaves it.
        &[(
            r#"xmi:id="E3" source="Sn3""#,
            r#"xmi:id="E3" source="Sn3 Sn4""#,
        )],
        // One of its lines has a source in another file (#1830).
        &[(
            r#"xmi:id="E3" source="Sn3" target="ACP2">"#,
            r#"xmi:id="E3" target="ACP2"><source xmi:idref="Sn3" /><source href="other.xmi#Sn9" />"#,
        )],
        // Its Solution names an artifact of another file, which the
        // deletion would forget (#1830).
        &[(
            r#"<argumentElement xmi:type="sacm:ArtifactReference" xmi:id="Sn3">"#,
            r#"<argumentElement xmi:type="sacm:ArtifactReference" xmi:id="Sn3"><referencedArtifactElement href="other.xmi#A9" />"#,
        )],
        // One of its lines has a reasoning the diagram does not draw it to.
        &[(
            r#"<argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="E3""#,
            r#"<argumentElement xmi:type="sacm:ArtifactReference" xmi:id="C9" /><argumentElement xmi:type="sacm:ArgumentReasoning" xmi:id="S9" /><argumentElement xmi:type="sacm:AssertedContext" xmi:id="X9" source="C9" target="ACP2" reasoning="S9" /><argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="E3""#,
        )],
        // A `metaClaim` the diagram draws no ACP for, on a challenge.
        &[(
            r#"<argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="E3""#,
            r#"<argumentElement xmi:type="sacm:Claim" xmi:id="K9" /><argumentElement xmi:type="sacm:AssertedInference" xmi:id="X9" source="K9" target="ACP2" isCounter="true" metaClaim="K9" /><argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="E3""#,
        )],
        // It holds a relationship the diagram does not draw.
        &[(
            r#"<argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="E3""#,
            r#"<argumentElement xmi:type="sacm:AssertedInference" xmi:id="I9" source="ACP2" target="E3" /><argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="E3""#,
        )],
    ];
    for case in cases {
        let original = changed(case);
        let to = case[0].1;
        let shown = view(&original, "en");
        assert!(
            !shown.edges.iter().any(|edge| edge.relationship == "I9"),
            "setup: I9 is not drawn"
        );
        let plan =
            acp_removal(&original, &shown, "E1", "ACP2").unwrap_or_else(|why| panic!("{why:?}"));
        let argument = plan
            .argument
            .unwrap_or_else(|| panic!("a confidence argument"));
        assert_eq!(argument.refusal, Some(Refusal::Entangled), "{to}");
        let mut document = original.clone();
        match remove_acp(&mut document, &shown, "E1", "ACP2", true) {
            Err(AddError::Refused(refusal)) => assert_eq!(refusal, Refusal::Entangled),
            other => panic!("{other:?}"),
        }
        assert_eq!(document, original);
        // The ACP alone still goes.
        remove_acp(&mut document, &shown, "E1", "ACP2", false)
            .unwrap_or_else(|error| panic!("{error}"));
        assert!(!meta_claims(&document, "E1").contains(&"ACP2".to_owned()));
        assert!(document.get("argpkg_confidence").is_some());
    }
}

#[test]
fn w35_no_such_acp_is_refused_and_changes_nothing() {
    let original = sample("acps.sacm.xmi");
    let shown = view(&original, "en");
    assert_eq!(
        acp_removal(&original, &shown, "E2", "ACP1"),
        Err(Refusal::NotAnAcp)
    );
    let mut document = original.clone();
    match remove_acp(&mut document, &shown, "I1", "ACP2", true) {
        Err(AddError::Refused(refusal)) => assert_eq!(refusal, Refusal::NotAnAcp),
        other => panic!("{other:?}"),
    }
    assert_eq!(document, original);
}

fn goals(document: &Document, at: Line<'_>) -> Vec<(String, String, Option<Refusal>)> {
    let shown = view(document, "en");
    acp_choices(document, &shown, at)
        .goals
        .into_iter()
        .map(|goal| (goal.claim, goal.label, goal.refusal))
        .collect()
}

fn goal(claim: &str, label: &str, refusal: Option<Refusal>) -> (String, String, Option<Refusal>) {
    (claim.to_owned(), label.to_owned(), refusal)
}

#[test]
fn w36_a_line_may_name_the_top_goal_of_another_package() {
    let document = sample("acps.sacm.xmi");
    // The top goals of every package, labelled as its ACP would be: those of
    // the line's own package without a package's name (A9). G1's argument
    // holds the line.
    assert_eq!(
        goals(&document, line("E2", "G3", "Sn2")),
        [
            goal("G1", "G1", Some(Refusal::AcpOfItself)),
            goal("ACP4", "ACP4", None),
            goal("ACP2", "ACP2[Confidence]", None)
        ]
    );
    // Already this line's ACP.
    assert_eq!(
        goals(&document, line("E1", "G2", "Sn1")),
        [
            goal("G1", "G1", Some(Refusal::AcpOfItself)),
            goal("ACP4", "ACP4", None),
            goal("ACP2", "ACP2[Confidence]", Some(Refusal::AlreadyAnAcp))
        ]
    );
    // What refuses the line refuses each goal.
    assert_eq!(
        goals(&document, line("I1", "S1", "G2")),
        [
            goal("G1", "G1", Some(Refusal::NotTheFirstLine)),
            goal("ACP4", "ACP4", Some(Refusal::NotTheFirstLine)),
            goal("ACP2", "ACP2[Confidence]", Some(Refusal::NotTheFirstLine))
        ]
    );
    // From the confidence package, the main package's top goals: the
    // argument's, which holds E1 and so ACP2's argument and the line
    // (#949), and the one of the confidence argument it holds itself; and
    // its own, whose argument holds the line.
    assert_eq!(
        goals(&document, line("E3", "ACP2", "Sn3")),
        [
            goal("G1", "G1[MainArgument]", Some(Refusal::AcpOfItself)),
            goal("ACP4", "ACP4[MainArgument]", None),
            goal("ACP2", "ACP2", Some(Refusal::AcpOfItself))
        ]
    );
    assert_eq!(Refusal::AlreadyAnAcp.code(), "AF-EDIT-033");
    assert_eq!(Refusal::AcpOfItself.code(), "AF-EDIT-034");
    assert_eq!(Refusal::NotATopGoal.code(), "AF-EDIT-035");
}

#[test]
fn w36_a_goal_whose_argument_holds_the_line_is_not_its_confidence_argument() {
    // ACP2 is now above G1: the main argument is part of its own.
    let document = changed(&[(
        r#"    <argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="E3""#,
        r#"    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="I9" source="G1" target="ACP2" />
    <argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="E3""#,
    )]);
    assert_eq!(
        goals(&document, line("X1", "G1", "C1")),
        [
            goal("ACP4", "ACP4", Some(Refusal::AlreadyAnAcp)),
            goal("ACP2", "ACP2[Confidence]", Some(Refusal::AcpOfItself))
        ]
    );
    let shown = view(&document, "en");
    let mut edited = document.clone();
    match link_acp(&mut edited, &shown, line("X1", "G1", "C1"), "ACP2") {
        Err(AddError::Refused(refusal)) => assert_eq!(refusal, Refusal::AcpOfItself),
        other => panic!("{other:?}"),
    }
    assert_eq!(edited, document);
}

/// The line under `node` that `added` ends, as the view draws it.
fn line_to(document: &Document, node: &str, added: &str) -> (String, String, String) {
    let shown = view(document, "en");
    let edge = shown
        .edges
        .iter()
        .find(|edge| edge.from == node && edge.to == added)
        .unwrap_or_else(|| panic!("setup: no line from {node} to {added}"));
    (
        edge.relationship.clone(),
        edge.from.clone(),
        edge.to.clone(),
    )
}

#[test]
fn w36_a_line_inside_a_confidence_argument_of_the_goals_argument_is_refused() {
    // #949: E2 (G3 to Sn2) is in G1's argument. ACP5, a goal in this
    // module, is E2's confidence argument, and a line under ACP5 is in it.
    // G1's argument would be that line's confidence argument, which holds
    // E2 and so ACP5's argument and the line: its own, through the ACP.
    let mut document = sample("acps.sacm.xmi");
    let shown = view(&document, "en");
    let acp5 = add_acp(
        &mut document,
        &shown,
        line("E2", "G3", "Sn2"),
        AcpKind::LocalGoal,
        "",
    )
    .unwrap_or_else(|error| panic!("setup: {error}"))
    .element;
    let shown = view(&document, "en");
    let solution = af_gsn::commands::add(
        &mut document,
        &shown,
        af_gsn::commands::Target::Node(&acp5),
        ElementKind::Solution,
    )
    .unwrap_or_else(|error| panic!("setup: {error}"))
    .element;
    let (relationship, from, to) = line_to(&document, &acp5, &solution);
    let under = line(&relationship, &from, &to);
    let offered = goals(&document, under);
    assert!(
        offered.contains(&goal("G1", "G1", Some(Refusal::AcpOfItself))),
        "{offered:?}"
    );
    // ACP5's own argument holds the line, as before; ACP4's does not.
    assert!(
        offered.iter().any(|(claim, label, refusal)| *claim == acp5
            && label == "ACP5"
            && *refusal == Some(Refusal::AcpOfItself)),
        "{offered:?}"
    );
    assert!(offered.contains(&goal("ACP4", "ACP4", None)));
    let shown = view(&document, "en");
    let mut edited = document.clone();
    match link_acp(&mut edited, &shown, under, "G1") {
        Err(AddError::Refused(refusal)) => assert_eq!(refusal, Refusal::AcpOfItself),
        other => panic!("{other:?}"),
    }
    assert_eq!(edited, document);
}

#[test]
fn w36_a_chain_of_acps_is_followed_back_to_the_goals_argument() {
    // #949, through two ACPs: ACP5 is a confidence argument of E2, in G1's
    // argument; ACP6 one of the line under ACP5, in a package of its own;
    // and a line under ACP6 is in that. G1, and ACP5, are refused there.
    let mut document = sample("acps.sacm.xmi");
    let shown = view(&document, "en");
    let acp5 = add_acp(
        &mut document,
        &shown,
        line("E2", "G3", "Sn2"),
        AcpKind::LocalGoal,
        "",
    )
    .unwrap_or_else(|error| panic!("setup: {error}"))
    .element;
    let shown = view(&document, "en");
    let first = af_gsn::commands::add(
        &mut document,
        &shown,
        af_gsn::commands::Target::Node(&acp5),
        ElementKind::Solution,
    )
    .unwrap_or_else(|error| panic!("setup: {error}"))
    .element;
    let (relationship, from, to) = line_to(&document, &acp5, &first);
    let shown = view(&document, "en");
    let acp6 = add_acp(
        &mut document,
        &shown,
        line(&relationship, &from, &to),
        AcpKind::Argument,
        "Confidence ACP6",
    )
    .unwrap_or_else(|error| panic!("setup: {error}"))
    .element;
    let shown = view(&document, "en");
    let second = af_gsn::commands::add(
        &mut document,
        &shown,
        af_gsn::commands::Target::Node(&acp6),
        ElementKind::Solution,
    )
    .unwrap_or_else(|error| panic!("setup: {error}"))
    .element;
    let (relationship, from, to) = line_to(&document, &acp6, &second);
    let under = line(&relationship, &from, &to);
    let refused: Vec<String> = goals(&document, under)
        .into_iter()
        .filter(|(_, _, refusal)| *refusal == Some(Refusal::AcpOfItself))
        .map(|(claim, _, _)| claim)
        .collect();
    assert_eq!(refused, ["G1".to_owned(), acp5.clone(), acp6.clone()]);
    for claim in ["G1", acp5.as_str()] {
        let shown = view(&document, "en");
        let mut edited = document.clone();
        match link_acp(&mut edited, &shown, under, claim) {
            Err(AddError::Refused(refusal)) => {
                assert_eq!(refusal, Refusal::AcpOfItself, "{claim}");
            }
            other => panic!("{claim}: {other:?}"),
        }
        assert_eq!(edited, document);
    }
}

#[test]
fn w36_linking_a_goal_adds_it_to_the_meta_claim_and_nothing_else() {
    let original = sample("acps.sacm.xmi");
    let shown = view(&original, "en");
    let mut document = original.clone();
    link_acp(&mut document, &shown, line("X1", "G1", "C1"), "ACP2")
        .unwrap_or_else(|error| panic!("{error}"));
    let read_back = strict(&document);
    // After the ACP X1 named already.
    assert_eq!(
        meta_claims(&read_back, "X1"),
        ["ACP4".to_owned(), "ACP2".to_owned()]
    );
    let after = view(&read_back, "en");
    assert!(after.acps.contains(&acp(
        "X1",
        "ACP2",
        "ACP2[Confidence]",
        Some("argpkg_confidence")
    )));
    // One ACP more; the same elements, nodes and lines.
    assert_eq!(after.acps.len(), shown.acps.len() + 1);
    assert_eq!(after.nodes, shown.nodes);
    assert_eq!(after.edges, shown.edges);
    assert_eq!(read_back.elements().count(), original.elements().count());
    // Now it is this line's: offered again, refused.
    assert_eq!(
        goals(&read_back, line("X1", "G1", "C1")),
        [
            goal("G1", "G1", Some(Refusal::AcpOfItself)),
            goal("ACP4", "ACP4", Some(Refusal::AlreadyAnAcp)),
            goal("ACP2", "ACP2[Confidence]", Some(Refusal::AlreadyAnAcp))
        ]
    );
}

#[test]
fn w36_a_confidence_argument_kept_by_a_removal_is_linked_back() {
    let original = sample("acps.sacm.xmi");
    let shown = view(&original, "en");
    let mut document = original.clone();
    remove_acp(&mut document, &shown, "E1", "ACP2", false)
        .unwrap_or_else(|error| panic!("{error}"));
    let kept = view(&document, "en");
    assert_eq!(
        goals(&document, line("E1", "G2", "Sn1")),
        [
            goal("G1", "G1", Some(Refusal::AcpOfItself)),
            goal("ACP4", "ACP4", None),
            goal("ACP2", "ACP2[Confidence]", None)
        ]
    );
    link_acp(&mut document, &kept, line("E1", "G2", "Sn1"), "ACP2")
        .unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(view(&strict(&document), "en"), shown);
}

#[test]
fn w36_only_a_goal_offered_is_linked() {
    let original = sample("acps.sacm.xmi");
    let shown = view(&original, "en");
    // A goal below the top, a Solution, an ACP's description, and no
    // element; and the top goal of the line's own argument (AF-EDIT-034).
    for (claim, refused) in [
        ("G2", Refusal::NotATopGoal),
        ("Sn3", Refusal::NotATopGoal),
        ("ACP1", Refusal::NotATopGoal),
        ("nothing", Refusal::NotATopGoal),
        ("G1", Refusal::AcpOfItself),
    ] {
        let mut document = original.clone();
        match link_acp(&mut document, &shown, line("E2", "G3", "Sn2"), claim) {
            Err(AddError::Refused(refusal)) => assert_eq!(refusal, refused, "{claim}"),
            other => panic!("{claim}: {other:?}"),
        }
        assert_eq!(document, original);
    }
    // Nor on a line that takes no ACP.
    let mut document = original.clone();
    match link_acp(&mut document, &shown, line("I1", "S1", "G2"), "ACP2") {
        Err(AddError::Refused(refusal)) => assert_eq!(refusal, Refusal::NotTheFirstLine),
        other => panic!("{other:?}"),
    }
    assert_eq!(document, original);
}

#[test]
fn w36_a_line_may_name_a_top_goal_of_its_own_package() {
    let original = sample("acps.sacm.xmi");
    let shown = view(&original, "en");
    let mut document = original.clone();
    // ACP4, the confidence goal X1 names, beside the main argument.
    link_acp(&mut document, &shown, line("E2", "G3", "Sn2"), "ACP4")
        .unwrap_or_else(|error| panic!("{error}"));
    let read_back = strict(&document);
    assert_eq!(meta_claims(&read_back, "E2"), ["ACP4".to_owned()]);
    let after = view(&read_back, "en");
    // Labelled without a package's name, and opening nothing else.
    assert!(after.acps.contains(&acp("E2", "ACP4", "ACP4", None)));
    assert_eq!(after.nodes, shown.nodes);
    assert_eq!(after.edges, shown.edges);
    assert_eq!(read_back.elements().count(), original.elements().count());
    // A goal A9 made is offered to another line as any top goal.
    let mut made = original.clone();
    let added = add_acp(
        &mut made,
        &shown,
        line("E1", "G2", "Sn1"),
        AcpKind::LocalGoal,
        "unused",
    )
    .unwrap_or_else(|error| panic!("{error}"));
    assert!(goals(&made, line("E2", "G3", "Sn2")).contains(&goal(&added.element, "ACP5", None)));
    assert!(goals(&made, line("E1", "G2", "Sn1")).contains(&goal(
        &added.element,
        "ACP5",
        Some(Refusal::AlreadyAnAcp)
    )));
}

/// The fixture with ACP4, the goal of the main package X1's ACP names, marked
/// as one the editor made for it (A9).
fn made_locally(more: &[(&str, &str)]) -> Document {
    let mut replacements = vec![(
        r#"<name content="HazardLogTrusted" />"#,
        r#"<name content="HazardLogTrusted" />
      <taggedValue xmi:id="tv_ACP4_acp"><key><value content="assuranceForge.gsn.acp" /></key><content><value content="goal" /></content></taggedValue>"#,
    )];
    replacements.extend_from_slice(more);
    changed(&replacements)
}

#[test]
fn w35_a_local_goal_made_for_its_acp_is_kept_or_deleted_with_it() {
    let original = made_locally(&[]);
    let shown = view(&original, "en");
    let plan = acp_removal(&original, &shown, "X1", "ACP4").unwrap_or_else(|why| panic!("{why:?}"));
    assert_eq!(plan.description, None);
    let argument = plan
        .argument
        .unwrap_or_else(|| panic!("ACP4 was made for X1's ACP"));
    // With what is under it, and in no package of its own.
    assert_eq!(argument.package, None);
    assert_eq!(argument.nodes, ["ACP4".to_owned(), "Sn4".to_owned()]);
    assert_eq!(argument.refusal, None);

    // Kept: the goal stays, a top goal of the argument's package.
    let mut kept = original.clone();
    remove_acp(&mut kept, &shown, "X1", "ACP4", false).unwrap_or_else(|error| panic!("{error}"));
    let after = view(&strict(&kept), "en");
    assert!(meta_claims(&kept, "X1").is_empty());
    assert_eq!(after.nodes, shown.nodes);
    assert_eq!(after.edges, shown.edges);
    assert!(!after.acps.iter().any(|acp| acp.relationship == "X1"));

    // Deleted: the goal and what is under it, and nothing else.
    let mut deleted = original.clone();
    remove_acp(&mut deleted, &shown, "X1", "ACP4", true).unwrap_or_else(|error| panic!("{error}"));
    let read_back = strict(&deleted);
    for id in ["ACP4", "Sn4", "E4"] {
        assert!(read_back.get(id).is_none(), "{id} is deleted");
    }
    assert!(meta_claims(&read_back, "X1").is_empty());
    assert!(read_back.get("X1").is_some());
    let after = view(&read_back, "en");
    let left: Vec<&str> = shown
        .nodes
        .iter()
        .map(|node| node.id.as_str())
        .filter(|id| !["ACP4", "Sn4"].contains(id))
        .collect();
    assert_eq!(
        after
            .nodes
            .iter()
            .map(|node| node.id.as_str())
            .collect::<Vec<_>>(),
        left
    );
    assert_eq!(after.acps.len(), shown.acps.len() - 1);
}

#[test]
fn w35_a_local_goal_another_acp_shows_is_not_deleted() {
    // E2's ACP names ACP4 too: deleting it would take that ACP unlisted.
    let original = made_locally(&[(
        r#"xmi:id="E2" source="Sn2" target="G3""#,
        r#"xmi:id="E2" source="Sn2" target="G3" metaClaim="ACP4""#,
    )]);
    let shown = view(&original, "en");
    let plan = acp_removal(&original, &shown, "X1", "ACP4").unwrap_or_else(|why| panic!("{why:?}"));
    let argument = plan.argument.unwrap_or_else(|| panic!("made for an ACP"));
    assert_eq!(argument.refusal, Some(Refusal::Entangled));
    let mut document = original.clone();
    match remove_acp(&mut document, &shown, "X1", "ACP4", true) {
        Err(AddError::Refused(refusal)) => assert_eq!(refusal, Refusal::Entangled),
        other => panic!("{other:?}"),
    }
    assert_eq!(document, original);
    // The ACP alone still goes, and the goal stays for E2's.
    remove_acp(&mut document, &shown, "X1", "ACP4", false)
        .unwrap_or_else(|error| panic!("{error}"));
    assert!(meta_claims(&document, "X1").is_empty());
    assert_eq!(meta_claims(&document, "E2"), ["ACP4".to_owned()]);
}

#[test]
fn w35_a_local_goal_added_then_removed_with_its_acp_leaves_the_case_as_it_was() {
    let original = sample("acps.sacm.xmi");
    let shown = view(&original, "en");
    let mut document = original.clone();
    let added = add_acp(
        &mut document,
        &shown,
        line("E2", "G3", "Sn2"),
        AcpKind::LocalGoal,
        "unused",
    )
    .unwrap_or_else(|error| panic!("{error}"));
    let with = view(&document, "en");
    let plan =
        acp_removal(&document, &with, "E2", &added.element).unwrap_or_else(|why| panic!("{why:?}"));
    assert_eq!(
        plan.argument
            .map(|argument| (argument.package, argument.nodes, argument.refusal)),
        Some((None, vec![added.element.clone()], None))
    );
    remove_acp(&mut document, &with, "E2", &added.element, true)
        .unwrap_or_else(|error| panic!("{error}"));
    assert!(document.get(added.element.as_str()).is_none());
    assert_eq!(view(&strict(&document), "en"), shown);
}

#[test]
fn w36_linking_a_goal_made_for_an_acp_makes_it_one_linked() {
    let original = sample("acps.sacm.xmi");
    let shown = view(&original, "en");
    let mut document = original.clone();
    let made = add_acp(
        &mut document,
        &shown,
        line("E1", "G2", "Sn1"),
        AcpKind::LocalGoal,
        "unused",
    )
    .unwrap_or_else(|error| panic!("{error}"))
    .element;
    // Kept when its ACP is removed, then linked from another line: it was
    // not made for that one, so it stays when that ACP is removed (A10).
    let at = view(&document, "en");
    remove_acp(&mut document, &at, "E1", &made, false).unwrap_or_else(|error| panic!("{error}"));
    let kept = view(&document, "en");
    link_acp(&mut document, &kept, line("E2", "G3", "Sn2"), &made)
        .unwrap_or_else(|error| panic!("{error}"));
    let linked = view(&strict(&document), "en");
    let plan = acp_removal(&document, &linked, "E2", &made).unwrap_or_else(|why| panic!("{why:?}"));
    assert_eq!(plan.argument, None);
    // Linked while its own ACP is still on it: that one no longer deletes it
    // either, since another line names it.
    let mut twice = original.clone();
    let again = add_acp(
        &mut twice,
        &shown,
        line("E1", "G2", "Sn1"),
        AcpKind::LocalGoal,
        "unused",
    )
    .unwrap_or_else(|error| panic!("{error}"))
    .element;
    let at = view(&twice, "en");
    link_acp(&mut twice, &at, line("E2", "G3", "Sn2"), &again)
        .unwrap_or_else(|error| panic!("{error}"));
    let both = view(&twice, "en");
    for relationship in ["E1", "E2"] {
        let plan = acp_removal(&twice, &both, relationship, &again)
            .unwrap_or_else(|why| panic!("{why:?}"));
        assert_eq!(plan.argument, None, "{relationship}");
    }
}

#[test]
fn w35_a_local_goal_the_argument_took_in_stays() {
    // ACP4, made for X1's ACP, now supports G3 too: part of the argument.
    let original = made_locally(&[(
        r#"    <argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="E4""#,
        r#"    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="I9" source="ACP4" target="G3" />
    <argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="E4""#,
    )]);
    let shown = view(&original, "en");
    assert!(
        shown.edges.iter().any(|edge| edge.to == "ACP4"),
        "setup: a line reaches ACP4"
    );
    let plan = acp_removal(&original, &shown, "X1", "ACP4").unwrap_or_else(|why| panic!("{why:?}"));
    assert_eq!(plan.argument, None);
    let mut document = original.clone();
    remove_acp(&mut document, &shown, "X1", "ACP4", true).unwrap_or_else(|error| panic!("{error}"));
    assert!(document.get("ACP4").is_some());
    assert!(document.get("Sn4").is_some());
    assert!(meta_claims(&document, "X1").is_empty());
}

// ===== Risk and confidence told apart (A11, G8) =====

fn confidence(id: &str, acps: &[(&str, &str)]) -> Confidence {
    Confidence {
        id: id.to_owned(),
        acps: acps
            .iter()
            .map(|(relationship, claim)| ((*relationship).to_owned(), (*claim).to_owned()))
            .collect(),
    }
}

#[test]
fn a11_a_confidence_argument_is_the_claim_an_acp_names_and_what_is_under_it() {
    let document = sample("acps.sacm.xmi");
    let shown = view(&document, "en");
    // ACP4, a goal of the main package X1's ACP names, and Sn4 under it;
    // ACP2, the confidence package's, and Sn3. ACP1 is a description, text
    // and not a node; G1's argument is the risk argument.
    assert_eq!(
        shown.confidence,
        [
            confidence("ACP4", &[("X1", "ACP4")]),
            confidence("Sn4", &[("X1", "ACP4")]),
            confidence("ACP2", &[("E1", "ACP2")]),
            confidence("Sn3", &[("E1", "ACP2")]),
        ]
    );
    // The confidence package's only top goal is ACP2: a confidence module.
    // The main package's top goals are G1 and ACP4: not one.
    assert_eq!(confidence_modules(&document, &shown), ["argpkg_confidence"]);
    // A package's diagram keeps what it draws.
    let package =
        of_package(&document, &shown, "argpkg_confidence").unwrap_or_else(|| panic!("a package"));
    assert_eq!(
        package.confidence,
        [
            confidence("ACP2", &[("E1", "ACP2")]),
            confidence("Sn3", &[("E1", "ACP2")]),
        ]
    );
}

#[test]
fn a11_nothing_is_stored_a_removal_or_a_link_changes_what_is_confidence() {
    let original = sample("acps.sacm.xmi");
    let shown = view(&original, "en");
    // Its ACP removed and the package kept: ACP2 is a top goal of its own,
    // no longer a confidence argument, and its package no confidence module.
    let mut kept = original.clone();
    remove_acp(&mut kept, &shown, "E1", "ACP2", false).unwrap_or_else(|error| panic!("{error}"));
    let after = view(&kept, "en");
    assert!(
        !after
            .confidence
            .iter()
            .any(|entry| entry.id == "ACP2" || entry.id == "Sn3")
    );
    assert!(confidence_modules(&kept, &after).is_empty());
    // Linked from two lines: the confidence argument of both, in the order
    // of the ACPs.
    let mut linked = original.clone();
    link_acp(&mut linked, &shown, line("X1", "G1", "C1"), "ACP2")
        .unwrap_or_else(|error| panic!("{error}"));
    let after = view(&linked, "en");
    let of_acp2 = after
        .confidence
        .iter()
        .find(|entry| entry.id == "Sn3")
        .unwrap_or_else(|| panic!("Sn3 is under ACP2"));
    assert_eq!(
        of_acp2.acps,
        [
            ("E1".to_owned(), "ACP2".to_owned()),
            ("X1".to_owned(), "ACP2".to_owned())
        ]
    );
    // A goal made in this module (A9) is one, and leaves the main package
    // none: G1 is still its top goal.
    let mut local = original.clone();
    let added = add_acp(
        &mut local,
        &shown,
        line("E2", "G3", "Sn2"),
        AcpKind::LocalGoal,
        "unused",
    )
    .unwrap_or_else(|error| panic!("{error}"));
    let after = view(&local, "en");
    assert!(
        after
            .confidence
            .iter()
            .any(|entry| entry.id == added.element)
    );
    assert_eq!(confidence_modules(&local, &after), ["argpkg_confidence"]);
}

#[test]
fn a11_the_cpp_applications_purpose_tag_is_kept_and_not_read() {
    // The C++ application tagged a confidence package so. Here the main
    // package carries it too, and a third package, whose goal no ACP names.
    let tag = |id: &str| {
        format!(
            r#"<taggedValue xmi:id="{id}"><key><value content="assuranceForge.argumentPackage.purpose" /></key><content><value content="confidence" /></content></taggedValue>"#
        )
    };
    let main_tag = tag("tv_main_purpose");
    let other_tag = tag("tv_other_purpose");
    let main = format!(
        "<name content=\"MainArgument\" />
    {main_tag}"
    );
    let other = format!(
        r#"</argumentPackage>
  <argumentPackage xmi:id="argpkg_other">
    <name content="Other" />
    {other_tag}
    <argumentElement xmi:type="sacm:Claim" xmi:id="G9"><name content="Unnamed" /></argumentElement>
  </argumentPackage>
</sacm:AssuranceCasePackage>"#
    );
    let document = changed(&[
        (r#"<name content="MainArgument" />"#, main.as_str()),
        (
            "</argumentPackage>
</sacm:AssuranceCasePackage>",
            other.as_str(),
        ),
    ]);
    let shown = view(&document, "en");
    // Read as the ACPs say: the tag makes nothing a confidence argument.
    assert_eq!(confidence_modules(&document, &shown), ["argpkg_confidence"]);
    assert!(
        !shown
            .confidence
            .iter()
            .any(|entry| entry.id == "G9" || entry.id == "G1")
    );
    // Kept: written back with the file.
    let written = xmi::write(&document, &WriteOptions::default().with_mode(Mode::Strict))
        .unwrap_or_else(|error| panic!("a strict write refused it: {error:?}"));
    assert_eq!(
        written
            .matches("assuranceForge.argumentPackage.purpose")
            .count(),
        2
    );
    assert_eq!(view(&read(written.as_bytes()), "en"), shown);
}

#[test]
fn a11_an_away_goal_in_a_confidence_module_is_not_one_of_its_top_goals() {
    // An away goal citing G1, unconnected, in the confidence package: W36
    // offers no citation as a top goal, and the package stays a confidence
    // module.
    let document = changed(&[(
        r#"<name content="Confidence" />"#,
        r#"<name content="Confidence" />
    <argumentElement xmi:type="sacm:Claim" xmi:id="AG1" isCitation="true" citedElement="G1" assertionDeclaration="asCited"><name content="AG1" /></argumentElement>"#,
    )]);
    let shown = view(&document, "en");
    assert!(
        shown
            .nodes
            .iter()
            .any(|node| node.id == "AG1" && node.kind == af_gsn::view::NodeKind::Goal)
    );
    assert_eq!(confidence_modules(&document, &shown), ["argpkg_confidence"]);
}

/// #954: ACP5, a goal in this module, made E2's confidence argument (G3 to
/// Sn2, under S1 and G1), as the issue makes it.
fn with_acp5() -> (Document, String) {
    let mut document = sample("acps.sacm.xmi");
    let shown = view(&document, "en");
    let acp5 = add_acp(
        &mut document,
        &shown,
        line("E2", "G3", "Sn2"),
        AcpKind::LocalGoal,
        "",
    )
    .unwrap_or_else(|error| panic!("setup: {error}"))
    .element;
    (document, acp5)
}

/// AF-GSN-035's findings: each Claim with its line's two ends.
fn circular(document: &Document) -> Vec<(Vec<String>, Option<String>)> {
    af_gsn::wellformed::check(document, &view(document, "en"))
        .into_iter()
        .filter(|finding| finding.rule == af_gsn::wellformed::Rule::CircularConfidence)
        .map(|finding| (finding.nodes, finding.relationship))
        .collect()
}

fn ids(nodes: &[&str]) -> Vec<String> {
    nodes.iter().map(|&id| id.to_owned()).collect()
}

#[test]
fn w48_a_node_is_not_connected_under_the_confidence_argument_of_a_line_under_it() {
    // #954: G3 under ACP5 would put E2 in its own confidence argument. G2,
    // whose argument does not hold E2, may go there, and Sn2, below E2, is
    // not above it.
    let (document, acp5) = with_acp5();
    let shown = view(&document, "en");
    assert!(circular(&document).is_empty());
    let refusal_for = |id: &str| {
        af_gsn::commands::connect_targets(&document, &shown, id)
            .unwrap_or_else(|refusal| panic!("{id} is connectable: {refusal:?}"))
            .nodes
            .into_iter()
            .find(|target| target.node == acp5)
            .unwrap_or_else(|| panic!("{acp5} is listed"))
            .refusal
    };
    assert_eq!(refusal_for("G3"), Some(Refusal::ConfidenceOfItself));
    assert_eq!(refusal_for("G2"), None);
    assert_eq!(refusal_for("Sn2"), None);
    let mut edited = document.clone();
    match af_gsn::commands::connect_node(&mut edited, &shown, "G3", &acp5) {
        Err(AddError::Refused(refusal)) => assert_eq!(refusal, Refusal::ConfidenceOfItself),
        other => panic!("{other:?}"),
    }
    assert_eq!(edited, document);
    // What is drawn under G1, joined to nothing, is still AF-EDIT-018's.
    let mut edited = document.clone();
    match af_gsn::commands::connect_node(&mut edited, &shown, "G1", "G3") {
        Err(AddError::Refused(refusal)) => assert_eq!(refusal, Refusal::UnderItself),
        other => panic!("{other:?}"),
    }
}

#[test]
fn w22_a_node_is_not_moved_under_the_confidence_argument_of_a_line_under_it() {
    // #954, through a chain of ACPs: ACP6, a goal in this module, is the
    // confidence argument of a line under ACP5, which is E2's. G3's argument
    // holds E2, so ACP5's, so that line's, so ACP6's: G3 goes under neither.
    let (mut document, acp5) = with_acp5();
    let shown = view(&document, "en");
    let solution = af_gsn::commands::add(
        &mut document,
        &shown,
        af_gsn::commands::Target::Node(&acp5),
        ElementKind::Solution,
    )
    .unwrap_or_else(|error| panic!("setup: {error}"))
    .element;
    let (relationship, from, to) = line_to(&document, &acp5, &solution);
    let shown = view(&document, "en");
    let acp6 = add_acp(
        &mut document,
        &shown,
        line(&relationship, &from, &to),
        AcpKind::LocalGoal,
        "",
    )
    .unwrap_or_else(|error| panic!("setup: {error}"))
    .element;
    let shown = view(&document, "en");
    let targets = af_gsn::commands::move_targets(&document, &shown, "G3")
        .unwrap_or_else(|refusal| panic!("G3 moves: {refusal:?}"));
    let refusal_at = |id: &str| {
        targets
            .nodes
            .iter()
            .find(|target| target.node == id)
            .unwrap_or_else(|| panic!("{id} is listed"))
            .refusal
    };
    assert_eq!(refusal_at(&acp5), Some(Refusal::ConfidenceOfItself));
    assert_eq!(refusal_at(&acp6), Some(Refusal::ConfidenceOfItself));
    // A place no node could take says that first: the Solution under ACP5
    // is a leaf, and ACP2[Confidence], whose argument G2's holds (E1), is
    // in another package.
    assert_eq!(refusal_at(&solution), Some(Refusal::Leaf));
    let g2 = af_gsn::commands::move_targets(&document, &shown, "G2")
        .unwrap_or_else(|refusal| panic!("G2 moves: {refusal:?}"));
    assert!(
        g2.nodes
            .iter()
            .any(|target| target.node == "ACP2" && target.refusal == Some(Refusal::OtherPackage)),
        "{:?}",
        g2.nodes
    );
    let mut edited = document.clone();
    match af_gsn::commands::move_node(
        &mut edited,
        &shown,
        "G3",
        af_gsn::commands::Target::Node(&acp6),
    ) {
        Err(AddError::Refused(refusal)) => assert_eq!(refusal, Refusal::ConfidenceOfItself),
        other => panic!("{other:?}"),
    }
    assert_eq!(edited, document);
    assert!(circular(&document).is_empty());
}

#[test]
fn af_gsn_035_a_line_part_of_its_own_confidence_argument_is_reported() {
    // A file from another tool: c is the ACP of g to sub, and g supports c,
    // so c's argument holds the line. One finding, the Claim first.
    let document = case(
        r#"<argumentElement xmi:type="sacm:AssertedInference" xmi:id="i" source="sub" target="g" metaClaim="c" />
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="j" source="g" target="c" />"#,
        r#"<argumentElement xmi:type="sacm:Claim" xmi:id="c" />"#,
    );
    assert_eq!(
        circular(&document),
        [(ids(&["c", "g", "sub"]), Some("i".to_owned()))]
    );
    let problem = af_gsn::wellformed::check(&document, &view(&document, "en"))
        .into_iter()
        .find(|finding| finding.rule == af_gsn::wellformed::Rule::CircularConfidence)
        .unwrap_or_else(|| panic!("reported"));
    assert_eq!(problem.rule.code(), "AF-GSN-035");
    assert_eq!(problem.rule.requirement(), "GSN3-ACP-005");
    assert_eq!(
        problem.rule.severity(),
        af_gsn::wellformed::Severity::Warning
    );
    // A confidence argument with the line's lower end in it holds no line
    // of its own: sub is below c, not g.
    let document = case(
        r#"<argumentElement xmi:type="sacm:AssertedInference" xmi:id="i" source="sub" target="g" metaClaim="c" />
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="j" source="sub" target="c" />"#,
        r#"<argumentElement xmi:type="sacm:Claim" xmi:id="c" />"#,
    );
    assert!(circular(&document).is_empty());
}

#[test]
fn af_gsn_035_a_chain_of_acps_is_followed_and_each_line_on_it_reported() {
    // c is the ACP of g to sub; d that of c to k; and g supports d. Each
    // line is in its own confidence argument, through the other's ACP.
    let document = case(
        r#"<argumentElement xmi:type="sacm:AssertedInference" xmi:id="i" source="sub" target="g" metaClaim="c" />
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="j" source="k" target="c" metaClaim="d" />
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="m" source="g" target="d" />"#,
        r#"<argumentElement xmi:type="sacm:Claim" xmi:id="c" />
    <argumentElement xmi:type="sacm:Claim" xmi:id="d" />"#,
    );
    assert_eq!(
        circular(&document),
        [
            (ids(&["c", "g", "sub"]), Some("i".to_owned())),
            (ids(&["d", "c", "k"]), Some("j".to_owned())),
        ]
    );
    // Without the line from d back to g, the chain is no circle.
    let document = case(
        r#"<argumentElement xmi:type="sacm:AssertedInference" xmi:id="i" source="sub" target="g" metaClaim="c" />
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="j" source="k" target="c" metaClaim="d" />"#,
        r#"<argumentElement xmi:type="sacm:Claim" xmi:id="c" />
    <argumentElement xmi:type="sacm:Claim" xmi:id="d" />"#,
    );
    assert!(circular(&document).is_empty());
}

// ===== #1771: what another tool's file holds is not lost =====

#[test]
fn w34_w36_an_acp_keeps_a_meta_claim_of_another_file() {
    let elsewhere = "other.sacm.xmi#oc";
    let original = changed(&[(
        r#"xmi:id="X1" source="C1" target="G1" metaClaim="ACP4">
      <name content="X1" />"#,
        r#"xmi:id="X1" source="C1" target="G1">
      <name content="X1" />
      <metaClaim xmi:idref="ACP4" />
      <metaClaim href="other.sacm.xmi#oc" />"#,
    )]);
    // What X1 itself names, in order, in the file written.
    let named = |document: &Document| -> Vec<String> {
        let text = xmi::write(document, &WriteOptions::default().with_mode(Mode::Strict))
            .unwrap_or_else(|error| panic!("a strict write refused it: {error:?}"));
        let from = text.find(r#"xmi:id="X1""#).expect("X1 is written");
        let line = &text[from..];
        let line = &line[..line.find("</argumentElement>").expect("X1 ends")];
        line.split("<metaClaim ")
            .skip(1)
            .map(|each| {
                let value = each.split('"').nth(1).expect("a value");
                value.trim_start_matches('#').to_owned()
            })
            .collect()
    };
    // libSACM writes the elements of this file before those of another.
    assert_eq!(named(&original), ["ACP4", elsewhere], "setup: it is read");
    let shown = view(&original, "en");
    let at = line("X1", "G1", "C1");
    for kind in [AcpKind::Description, AcpKind::LocalGoal, AcpKind::Argument] {
        let mut document = original.clone();
        let added = add_acp(&mut document, &shown, at, kind, "Confidence ACP5")
            .unwrap_or_else(|error| panic!("{kind:?}: {error}"));
        assert_eq!(
            named(&document),
            ["ACP4", &added.element, elsewhere],
            "{kind:?}"
        );
    }
    let mut document = original.clone();
    link_acp(&mut document, &shown, at, "ACP2").unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(named(&document), ["ACP4", "ACP2", elsewhere], "linked");
}

#[test]
fn w35_a_confidence_module_with_unread_content_or_a_child_of_another_file_is_not_deleted() {
    let cases = [
        // An element of another file is a proxy, not a child.
        (
            r#"<argumentPackage xmi:id="argpkg_confidence">
    <name content="Confidence" />"#,
            r#"<argumentPackage xmi:id="argpkg_confidence">
    <name content="Confidence" />
    <argumentElement href="other.sacm.xmi#g" />"#,
        ),
        // Content libSACM keeps without reading it, on the package and on
        // an element it holds.
        (
            r#"<argumentPackage xmi:id="argpkg_confidence">"#,
            r#"<argumentPackage xmi:id="argpkg_confidence" xmlns:v="urn:v" v:colour="red">"#,
        ),
        (
            r#"xmi:id="Sn3">"#,
            r#"xmi:id="Sn3" xmlns:v="urn:v" v:colour="red">"#,
        ),
    ];
    for (from, to) in cases {
        let path = format!(
            "{}/../../testdata/sacm/acps.sacm.xmi",
            env!("CARGO_MANIFEST_DIR")
        );
        let text = std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("setup: {error}"));
        assert!(text.contains(from), "setup: {from}");
        let original = xmi::read(text.replace(from, to).as_bytes(), &ReadOptions::default())
            .unwrap_or_else(|error| panic!("setup: {to}: {error:?}"))
            .into_document();
        let shown = view(&original, "en");
        let argument = acp_removal(&original, &shown, "E1", "ACP2")
            .unwrap_or_else(|why| panic!("{to}: {why:?}"))
            .argument
            .unwrap_or_else(|| panic!("{to}: ACP2 has a confidence argument"));
        assert_eq!(argument.refusal, Some(Refusal::Entangled), "{to}");
        let mut document = original.clone();
        assert!(
            matches!(
                remove_acp(&mut document, &shown, "E1", "ACP2", true),
                Err(AddError::Refused(Refusal::Entangled))
            ),
            "{to}"
        );
        assert_eq!(document, original, "{to}");
        // The ACP alone may still go.
        remove_acp(&mut document, &shown, "E1", "ACP2", false)
            .unwrap_or_else(|error| panic!("{to}: {error}"));
        assert!(document.contains("argpkg_confidence"), "{to}");
    }
}

#[test]
fn w34_the_name_of_a_confidence_arguments_module_is_checked_as_any_modules() {
    let original = sample("acps.sacm.xmi");
    let shown = view(&original, "en");
    let at = line("X1", "G1", "C1");
    for (name, why) in [
        ("  ", Refusal::ModuleNameEmpty),
        ("Confidence", Refusal::ModuleNameTaken),
        ("argpkg_main", Refusal::ModuleNameTaken),
    ] {
        let mut document = original.clone();
        match add_acp(&mut document, &shown, at, AcpKind::Argument, name) {
            Err(AddError::Refused(refusal)) => assert_eq!(refusal, why, "{name}"),
            other => panic!("{name}: {other:?}"),
        }
        assert_eq!(document, original, "{name}");
    }
    // The other two make no module: the name is not used.
    let mut document = original.clone();
    add_acp(&mut document, &shown, at, AcpKind::Description, "")
        .unwrap_or_else(|error| panic!("{error}"));
}

/// The name of the module that holds the Claim `claim`.
fn module_name(document: &Document, claim: &str) -> String {
    let package = argument_package_of(document, claim).expect("held in a module");
    document
        .get(package.as_str())
        .and_then(|package| package.name())
        .and_then(|name| name.content())
        .unwrap_or_default()
        .to_owned()
}

#[test]
fn w34_a_name_made_of_the_number_gives_way_to_the_next_free_one() {
    // The interface names the module after the ACP it is about to add, and
    // the user has no field for it. A module kept from an ACP since removed
    // or renamed may have that name (#1771).
    for (taken, free, next) in [
        ("Confidence ACP5", "Confidence ACP5-2", "Confidence ACP6"),
        ("確信 ACP5", "確信 ACP5-2", "確信 ACP6"),
    ] {
        let mut document = changed(&[(
            r#"<name content="Confidence" />"#,
            &format!(r#"<name content="{taken}" />"#),
        )]);
        let shown = view(&document, "en");
        let at = line("X1", "G1", "C1");
        let first = add_acp(&mut document, &shown, at, AcpKind::Argument, taken)
            .unwrap_or_else(|error| panic!("{taken}: {error}"));
        assert_eq!(module_name(&document, &first.element), free);
        // A second made with the name of the first, as two proposals made on
        // one case are: it is named after its own number.
        let shown = view(&document, "en");
        let second = add_acp(&mut document, &shown, at, AcpKind::Argument, taken)
            .unwrap_or_else(|error| panic!("{taken}: {error}"));
        assert_eq!(module_name(&document, &second.element), next);
    }
}

/// Module A: `ga`, supported by what `support` holds, of A. Module B: `gb`,
/// supported by `s` on the line `i`, and `more`.
fn two_modules(support: &str, more: &str) -> Document {
    read(format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case"><name content="Case"/>
<argumentPackage xmi:id="a"><name content="A"/><argumentElement xmi:type="sacm:Claim" xmi:id="ga"><name content="GA"/></argumentElement>{support}</argumentPackage>
<argumentPackage xmi:id="b"><name content="B"/><argumentElement xmi:type="sacm:Claim" xmi:id="gb"><name content="GB"/></argumentElement><argumentElement xmi:type="sacm:Claim" xmi:id="s"><name content="S"/></argumentElement>
<argumentElement xmi:type="sacm:AssertedInference" xmi:id="i" source="s" target="gb"{more}><name content="i"/></argumentElement></argumentPackage>
</sacm:AssuranceCasePackage>"#
    )
    .as_bytes())
}

#[test]
fn w36_an_acp_of_a_goal_that_rests_on_the_line_through_another_module_is_refused() {
    // `ga` rests on `gb`: by a module reference to B, whose top goal it is
    // (V16), or by an away goal citing it. Made the confidence argument of
    // the line under `gb`, it would be part of its own.
    for (kind, support) in [
        (
            "a module reference",
            r#"<argumentElement xmi:type="sacm:ArtifactReference" xmi:id="m" referencedArtifactElement="b"><name content=""/></argumentElement><argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="e" source="m" target="ga"><name content="e"/></argumentElement>"#,
        ),
        (
            "an away goal",
            r#"<argumentElement xmi:type="sacm:Claim" xmi:id="m" isCitation="true" citedElement="gb" assertionDeclaration="asCited"><name content=""/></argumentElement><argumentElement xmi:type="sacm:AssertedInference" xmi:id="e" source="m" target="ga"><name content="e"/></argumentElement>"#,
        ),
    ] {
        let mut document = two_modules(support, "");
        let shown = view(&document, "en");
        let at = line("i", "gb", "s");
        let offered = acp_choices(&document, &shown, at)
            .goals
            .into_iter()
            .find(|goal| goal.claim == "ga")
            .and_then(|goal| goal.refusal);
        assert_eq!(offered, Some(Refusal::AcpOfItself), "{kind}");
        let before = document.clone();
        match link_acp(&mut document, &shown, at, "ga") {
            Err(AddError::Refused(refusal)) => assert_eq!(refusal, Refusal::AcpOfItself, "{kind}"),
            other => panic!("{kind}: {other:?}"),
        }
        assert_eq!(document, before, "{kind}");
        // One a file holds is reported.
        let held = two_modules(support, r#" metaClaim="ga""#);
        assert_eq!(
            circular(&held),
            [(ids(&["ga", "gb", "s"]), Some("i".to_owned()))],
            "{kind}"
        );
    }
    // Resting on nothing of B, it is no part of the line's argument.
    let mut document = two_modules("", "");
    let shown = view(&document, "en");
    link_acp(&mut document, &shown, line("i", "gb", "s"), "ga").expect("linked");
    assert!(circular(&document).is_empty());
}

// ===== #1827: an ACP's own goal is no top goal of its module =====

/// System `sys` holds the module `a` (`ga` supported by `sa`, by `ia`), and
/// nothing has an interface. Module `b`, beside it, refers to both.
fn referenced(a: &str) -> Document {
    strict_text(&referenced_text(a, ""))
}

/// [`referenced`]'s packages, with `b` holding `more` too.
fn referenced_text(a: &str, more: &str) -> String {
    let reference = |id: &str, names: &str| {
        format!(
            r#"<argumentElement xmi:type="sacm:ArtifactReference" xmi:id="{id}" referencedArtifactElement="{names}"/>"#
        )
    };
    format!(
        r#"<argumentPackage xmi:id="sys"><name content="System"/>
<argumentElement xmi:type="sacm:ArgumentPackage" xmi:id="a"><name content="A"/>
<argumentElement xmi:type="sacm:Claim" xmi:id="ga"/><argumentElement xmi:type="sacm:Claim" xmi:id="sa"/>
<argumentElement xmi:type="sacm:AssertedInference" xmi:id="ia" source="sa" target="ga"/>{a}</argumentElement></argumentPackage>
<argumentPackage xmi:id="b"><name content="B"/><argumentElement xmi:type="sacm:Claim" xmi:id="gb"/>{}{}{more}</argumentPackage>"#,
        reference("r_sys", "sys"),
        reference("r_a", "a"),
    )
}

fn strict_text(packages: &str) -> Document {
    read(
        format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">{packages}</sacm:AssuranceCasePackage>"#
        )
        .as_bytes(),
    )
}

fn stands_for(document: &Document, module: &str) -> Vec<String> {
    let shown = view(document, "en");
    af_gsn::view::referenced_goals(document, &shown, module)
        .into_iter()
        .map(str::to_owned)
        .collect()
}

#[test]
fn v16_an_acps_own_goal_changes_no_module_reference() {
    let original = referenced("");
    assert_eq!(stands_for(&original, "a"), ["ga"]);
    assert_eq!(stands_for(&original, "sys"), ["ga"]);
    for kind in [AcpKind::Description, AcpKind::LocalGoal, AcpKind::Argument] {
        let mut document = original.clone();
        let shown = view(&document, "en");
        let added = add_acp(
            &mut document,
            &shown,
            line("ia", "ga", "sa"),
            kind,
            "Confidence ACP1",
        )
        .unwrap_or_else(|error| panic!("{kind:?}: {error}"));
        assert_eq!(stands_for(&document, "a"), ["ga"], "{kind:?}");
        assert_eq!(stands_for(&document, "sys"), ["ga"], "{kind:?}");
        // The confidence argument's own module is about its goal: a
        // reference to it stands for that.
        if kind == AcpKind::Argument {
            let own = argument_package_of(&document, &added.element)
                .unwrap_or_else(|| panic!("a module"));
            assert_eq!(stands_for(&document, &own), [added.element]);
        }
    }
}

/// The references the link's choice says would stand for the goal `claim` too.
fn named_by_link(document: &Document, line: Line<'_>, claim: &str) -> Vec<String> {
    let shown = view(document, "en");
    acp_choices(document, &shown, line)
        .goals
        .into_iter()
        .find(|goal| goal.claim == claim)
        .unwrap_or_else(|| panic!("{claim} is offered"))
        .references
}

#[test]
fn v16_a_link_to_the_only_top_goal_of_a_module_changes_no_reference() {
    // R1, C1: `a` is an ordinary module, and `ga` its only top goal. An ACP
    // of a line of `b` that names it makes neither the ACP's own.
    let b = "<argumentElement xmi:type=\"sacm:Claim\" xmi:id=\"sb\"/><argumentElement xmi:type=\"sacm:AssertedInference\" xmi:id=\"ib\" source=\"sb\" target=\"gb\"/>";
    let mut document = strict_text(&referenced_text("", b));
    assert_eq!(
        named_by_link(&document, line("ib", "gb", "sb"), "ga"),
        [""; 0]
    );
    let shown = view(&document, "en");
    link_acp(&mut document, &shown, line("ib", "gb", "sb"), "ga")
        .unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(stands_for(&document, "a"), ["ga"]);
    assert_eq!(stands_for(&document, "sys"), ["ga"]);
}

#[test]
fn v16_a_goal_is_its_acps_own_by_the_line_in_its_package_alone() {
    // An ACP of a line of `b` names the goal too, as a file may: once the
    // one in `a` goes, the goal is `a`'s, and the references are named.
    let b = "<argumentElement xmi:type=\"sacm:Claim\" xmi:id=\"sb\"/><argumentElement xmi:type=\"sacm:AssertedInference\" xmi:id=\"ib\" source=\"sb\" target=\"gb\"/>";
    let mut document = strict_text(&referenced_text("", b));
    let shown = view(&document, "en");
    let own = add_acp(
        &mut document,
        &shown,
        line("ia", "ga", "sa"),
        AcpKind::LocalGoal,
        "",
    )
    .unwrap_or_else(|error| panic!("{error}"))
    .element;
    let text = xmi::write(&document, &WriteOptions::default())
        .unwrap_or_else(|error| panic!("written: {error:?}"))
        .replace(
            "xmi:id=\"ib\" ",
            &format!("xmi:id=\"ib\" metaClaim=\"{own}\" "),
        );
    let mut document = read(text.as_bytes());
    let shown = view(&document, "en");
    assert_eq!(shown.acps.len(), 2, "setup");
    assert_eq!(stands_for(&document, "a"), ["ga"]);
    let said = acp_removal(&document, &shown, "ia", &own)
        .unwrap_or_else(|error| panic!("{error:?}"))
        .references;
    assert_eq!(said, ["r_sys", "r_a"]);
    remove_acp(&mut document, &shown, "ia", &own, false).unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(stands_for(&document, "a"), ["ga".to_owned(), own]);
}

#[test]
fn v16_a_goal_kept_when_its_acp_goes_is_the_modules_again() {
    for kind in [AcpKind::LocalGoal, AcpKind::Argument] {
        for with_line in [false, true] {
            let what = format!("{kind:?}, line {with_line}");
            let mut document = referenced("");
            let shown = view(&document, "en");
            let added = add_acp(
                &mut document,
                &shown,
                line("ia", "ga", "sa"),
                kind,
                "Confidence ACP1",
            )
            .unwrap_or_else(|error| panic!("{what}: {error}"));
            let own = added.element;
            // What is asked first names the references that change.
            let shown = view(&document, "en");
            let said = if with_line {
                line_removal(&document, &shown, line("ia", "ga", "sa"))
                    .unwrap_or_else(|error| panic!("{what}: {error:?}"))
                    .references
            } else {
                acp_removal(&document, &shown, "ia", &own)
                    .unwrap_or_else(|error| panic!("{what}: {error:?}"))
                    .references
            };
            // The goal of a module of its own, beside `a`, is none of `a`'s.
            let expected: &[&str] = match kind {
                AcpKind::Argument => &["r_sys"],
                _ => &["r_sys", "r_a"],
            };
            assert_eq!(said, expected, "{what}");
            if with_line {
                remove_line(&mut document, &shown, line("ia", "ga", "sa"))
                    .unwrap_or_else(|error| panic!("{what}: {error}"));
            } else {
                remove_acp(&mut document, &shown, "ia", &own, false)
                    .unwrap_or_else(|error| panic!("{what}: {error}"));
            }
            assert!(stands_for(&document, "sys").contains(&own), "{what}");
            assert_eq!(
                stands_for(&document, "a").contains(&own),
                kind == AcpKind::LocalGoal,
                "{what}"
            );
        }
    }
}

#[test]
fn v16_removing_a_node_names_the_references_its_acps_goal_changes() {
    let mut document = referenced("");
    let shown = view(&document, "en");
    let added = add_acp(
        &mut document,
        &shown,
        line("ia", "ga", "sa"),
        AcpKind::Argument,
        "Confidence ACP1",
    )
    .unwrap_or_else(|error| panic!("{error}"));
    let shown = view(&document, "en");
    let removal = removal(&document, &shown, "sa").unwrap_or_else(|error| panic!("{error:?}"));
    assert_eq!(removal.references, ["r_sys"]);
    remove(&mut document, &shown, "sa").unwrap_or_else(|error| panic!("{error}"));
    assert!(stands_for(&document, "sys").contains(&added.element));
}

#[test]
fn v16_a_goal_removed_with_its_acp_is_gained_by_no_reference() {
    // Codex 5: the ACP's goal chosen itself, or under what is chosen.
    let mut document = referenced("");
    let shown = view(&document, "en");
    let own = add_acp(
        &mut document,
        &shown,
        line("ia", "ga", "sa"),
        AcpKind::LocalGoal,
        "",
    )
    .unwrap_or_else(|error| panic!("{error}"))
    .element;
    let shown = view(&document, "en");
    let alone = removal(&document, &shown, &own).unwrap_or_else(|error| panic!("{error:?}"));
    assert_eq!(alone.acps, [("ia".to_owned(), own.clone())]);
    assert_eq!(alone.references, [""; 0]);
}

#[test]
fn v16_a_removal_that_takes_the_last_interface_names_the_goal_its_acp_kept() {
    // Codex 6: `a`'s interface, the editor's, publishes `ga` alone, so a
    // reference to `a` stands for that. With `ga` go its line, its ACP and
    // the interface: `own` is then a top goal `a` shares.
    let mut document = referenced("");
    let shown = view(&document, "en");
    let own = add_acp(
        &mut document,
        &shown,
        line("ia", "ga", "sa"),
        AcpKind::LocalGoal,
        "",
    )
    .unwrap_or_else(|error| panic!("{error}"))
    .element;
    let shown = view(&document, "en");
    af_gsn::commands::set_public(&mut document, &shown, "ga", true)
        .unwrap_or_else(|error| panic!("{error}"));
    let shown = view(&document, "en");
    assert_eq!(stands_for(&document, "a"), ["ga"]);
    let said = removal(&document, &shown, "ga").unwrap_or_else(|error| panic!("{error:?}"));
    assert_eq!(said.interfaces.len(), 1);
    remove(&mut document, &shown, "ga").unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(stands_for(&document, "a"), [own.as_str()]);
    assert!(stands_for(&document, "sys").contains(&own));
    assert_eq!(said.references, ["r_sys", "r_a"]);
}

#[test]
fn af_gsn_025_a_circle_a_released_goal_closes_is_reported() {
    // Codex 4: `own`, of `a`, rests on an away goal citing `gb`, which rests
    // on a reference to `a`. An ACP's own goal, the reference does not stand
    // for it; released, it does, and closes a circle, which is reported.
    let document = strict_text(
        r#"<argumentPackage xmi:id="a"><name content="A"/><argumentElement xmi:type="sacm:Claim" xmi:id="ga"/><argumentElement xmi:type="sacm:Claim" xmi:id="sa"/>
<argumentElement xmi:type="sacm:AssertedInference" xmi:id="ia" source="sa" target="ga" metaClaim="own"/>
<argumentElement xmi:type="sacm:Claim" xmi:id="own"><taggedValue><key><value lang="" content="assuranceForge.gsn.acp"/></key><content><value lang="" content="goal"/></content></taggedValue></argumentElement>
<argumentElement xmi:type="sacm:Claim" xmi:id="away" isCitation="true" citedElement="gb" assertionDeclaration="asCited"/>
<argumentElement xmi:type="sacm:AssertedInference" xmi:id="io" source="away" target="own"/></argumentPackage>
<argumentPackage xmi:id="b"><name content="B"/><argumentElement xmi:type="sacm:Claim" xmi:id="gb"/>
<argumentElement xmi:type="sacm:ArtifactReference" xmi:id="r_a" referencedArtifactElement="a"/>
<argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="eb" source="r_a" target="gb"/></argumentPackage>
<argumentPackage xmi:id="c"><name content="C"/><argumentElement xmi:type="sacm:Claim" xmi:id="gc"/><argumentElement xmi:type="sacm:Claim" xmi:id="sc"/>
<argumentElement xmi:type="sacm:AssertedInference" xmi:id="ic" source="sc" target="gc"/></argumentPackage>"#,
    );
    let circles = |document: &Document| {
        af_gsn::wellformed::check(document, &view(document, "en"))
            .into_iter()
            .filter(|finding| finding.rule.code() == "AF-GSN-025")
            .count()
    };
    assert_eq!(circles(&document), 0);
    let shown = view(&document, "en");
    let mut linked = document.clone();
    link_acp(&mut linked, &shown, line("ic", "gc", "sc"), "own")
        .unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(circles(&linked), 1);
    let mut removed = document.clone();
    remove_acp(&mut removed, &shown, "ia", "own", false).unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(circles(&removed), 1);
}

#[test]
fn v16_an_acp_left_keeps_the_goal_its_own() {
    // The goal made for the ACP of one line, which another ACP names too: a
    // file may hold both, since a link takes the mark away.
    let mut document = referenced(
        r#"<argumentElement xmi:type="sacm:Claim" xmi:id="sc"/><argumentElement xmi:type="sacm:AssertedInference" xmi:id="ic" source="sc" target="ga" metaClaim="own"/><argumentElement xmi:type="sacm:AssertedInference" xmi:id="id" source="sc" target="sa" metaClaim="own"/><argumentElement xmi:type="sacm:Claim" xmi:id="own"><taggedValue><key><value lang="" content="assuranceForge.gsn.acp"/></key><content><value lang="" content="goal"/></content></taggedValue></argumentElement>"#,
    );
    assert_eq!(stands_for(&document, "a"), ["ga"]);
    let shown = view(&document, "en");
    let removal =
        acp_removal(&document, &shown, "ic", "own").unwrap_or_else(|error| panic!("{error:?}"));
    assert_eq!(removal.references, [""; 0]);
    remove_acp(&mut document, &shown, "ic", "own", false).unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(stands_for(&document, "a"), ["ga"]);
}

#[test]
fn w36_a_link_that_takes_the_mark_away_names_the_references_it_changes() {
    for (kind, expected) in [
        (AcpKind::LocalGoal, &["r_sys", "r_a"][..]),
        (AcpKind::Argument, &["r_sys"][..]),
    ] {
        let mut document = strict_text(&referenced_text(
            "",
            r#"<argumentElement xmi:type="sacm:Claim" xmi:id="sb"/><argumentElement xmi:type="sacm:AssertedInference" xmi:id="ib" source="sb" target="gb"/>"#,
        ));
        let shown = view(&document, "en");
        let own = add_acp(
            &mut document,
            &shown,
            line("ia", "ga", "sa"),
            kind,
            "Confidence ACP1",
        )
        .unwrap_or_else(|error| panic!("{kind:?}: {error}"))
        .element;
        assert!(!stands_for(&document, "sys").contains(&own), "{kind:?}");
        assert_eq!(
            named_by_link(&document, line("ib", "gb", "sb"), &own),
            expected,
            "{kind:?}"
        );
        let shown = view(&document, "en");
        link_acp(&mut document, &shown, line("ib", "gb", "sb"), &own)
            .unwrap_or_else(|error| panic!("{kind:?}: {error}"));
        assert!(stands_for(&document, "sys").contains(&own), "{kind:?}");
    }
}

#[test]
fn v16_a_confidence_module_made_before_the_mark_counts_as_it_did() {
    let old = strict_text(&referenced_text("", "").replace(
        r#"target="ga"/>"#,
        r#"target="ga" metaClaim="cg"/>"#,
    ).replace(
        "</argumentPackage>\n<argumentPackage xmi:id=\"b\">",
        r#"<argumentElement xmi:type="sacm:ArgumentPackage" xmi:id="conf"><name content="Confidence ACP1"/><argumentElement xmi:type="sacm:Claim" xmi:id="cg"/></argumentElement></argumentPackage>
<argumentPackage xmi:id="b">"#,
    ));
    let shown = view(&old, "en");
    assert_eq!(confidence_modules(&old, &shown), ["conf"]);
    assert_eq!(stands_for(&old, "conf"), ["cg"]);
    assert_eq!(stands_for(&old, "sys"), ["ga", "cg"]);
    // Nothing changes when its ACP goes, and nothing is said.
    let removal = acp_removal(&old, &shown, "ia", "cg").unwrap_or_else(|error| panic!("{error:?}"));
    assert_eq!(removal.references, [""; 0]);
}

#[test]
fn v16_a_goal_linked_to_an_acp_stays_a_top_goal_of_its_module() {
    // It was the module's before the link, and nothing marks it as made for
    // the ACP (W36).
    let mut document = referenced(r#"<argumentElement xmi:type="sacm:Claim" xmi:id="other"/>"#);
    assert_eq!(stands_for(&document, "a"), ["ga", "other"]);
    let shown = view(&document, "en");
    link_acp(&mut document, &shown, line("ia", "ga", "sa"), "other")
        .unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(stands_for(&document, "a"), ["ga", "other"]);
    assert_eq!(stands_for(&document, "sys"), ["ga", "other"]);
}
