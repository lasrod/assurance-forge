//! The contract table (GSN v3 §1:4.7.1, Table 2:9-1; contracts plan CA14,
//! K5): a contract module read as a table, each part as "The contract table" of
//! the mapping record reads it from SACM.

use af_gsn::ElementKind;
use af_gsn::commands::{add_away_linked, add_contract_module};
use af_gsn::contract_table::{Cited, ContractTable, contract_table};
use af_gsn::view::{EdgeKind, Linked, NodeKind, view};
use af_gsn::wellformed;
use sacm::model::Document;
use sacm::xmi::{self, Mode, ReadOptions};

const TABLE: &str = "contract-table.sacm.xmi";

fn read(bytes: &[u8], mode: Mode) -> Document {
    xmi::read(bytes, &ReadOptions::default().with_mode(mode))
        .unwrap_or_else(|error| panic!("the read refused it: {error:?}"))
        .document()
        .clone()
}

fn sample(name: &str) -> Document {
    let path = format!("{}/../../testdata/sacm/{name}", env!("CARGO_MANIFEST_DIR"));
    let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"));
    read(&bytes, Mode::Strict)
}

fn table(document: &Document, contract: &str) -> ContractTable {
    contract_table(document, &view(document, "en"), contract).expect("a contract table")
}

/// A cited element as `[module]identifier`, the way the tests compare them.
fn at(cited: &Cited) -> String {
    format!("[{}]{}", cited.module.identifier, cited.identifier)
}

fn matched(table: &ContractTable) -> Vec<(String, Option<String>)> {
    table
        .matched
        .iter()
        .map(|row| (at(&row.required), row.addressed.as_ref().map(at)))
        .collect()
}

#[test]
fn the_fixture_reads_strictly_and_its_one_problem_is_the_unresolved_reference() {
    let path = format!("{}/../../testdata/sacm/{TABLE}", env!("CARGO_MANIFEST_DIR"));
    let bytes = std::fs::read(&path).expect("setup");
    let read = xmi::read(&bytes, &ReadOptions::default().with_mode(Mode::Strict)).expect("read");
    assert!(read.diagnostics().is_empty(), "{:?}", read.diagnostics());
    let document = read.document();
    let validated = sacm::validation::validate(document);
    assert!(validated.is_empty(), "{validated:?}");
    let whole = view(document, "en");
    assert!(whole.findings.is_empty(), "{:?}", whole.findings);
    let found: Vec<(&str, Vec<String>)> = wellformed::check(document, &whole)
        .into_iter()
        .map(|finding| (finding.rule.code(), finding.nodes))
        .collect();
    assert_eq!(
        found,
        vec![("AF-GSN-016", vec!["s_away_market".to_owned()])],
        "the sensing module's reference to the vehicle's unpublished context"
    );
}

#[test]
fn the_participants_are_the_binding_s_interfaces_each_with_its_module() {
    let document = sample(TABLE);
    let table = table(&document, "contract_vehicle");
    assert_eq!(table.contract, "contract_vehicle");
    assert_eq!(table.identifier, "VehicleContract");
    let participants: Vec<(&str, bool, Option<&str>)> = table
        .participants
        .iter()
        .map(|participant| {
            (
                participant.identifier.as_str(),
                participant.interface,
                participant
                    .module
                    .as_ref()
                    .map(|module| module.identifier.as_str()),
            )
        })
        .collect();
    assert_eq!(
        participants,
        vec![
            ("VehicleInterface", true, Some("Vehicle")),
            ("BrakingInterface", true, Some("Braking")),
            ("SensingInterface", true, Some("Sensing")),
        ]
    );
}

#[test]
fn a_goal_requiring_support_is_matched_with_each_goal_addressing_it_and_one_with_none_stands_alone()
{
    let document = sample(TABLE);
    let table = table(&document, "contract_vehicle");
    assert_eq!(
        matched(&table),
        vec![
            ("[Vehicle]G2".to_owned(), Some("[Braking]G1".to_owned())),
            ("[Vehicle]G2".to_owned(), Some("[Sensing]G1".to_owned())),
            // Cited at the top, and nothing in the contract addresses it.
            ("[Vehicle]G3".to_owned(), None),
        ]
    );
    let first = &table.matched[0];
    assert_eq!(first.required.away, "away_v_G2");
    assert_eq!(
        first.required.element, "v_G2",
        "read through the interface (R20)"
    );
    assert_eq!(first.required.kind, NodeKind::Goal);
    assert_eq!(first.required.module.id, "pkg_vehicle");
    assert_eq!(
        first.required.statement.as_deref(),
        Some("Braking is acceptably safe.")
    );
    let addressed = first.addressed.as_ref().expect("addressed");
    assert_eq!(addressed.away, "away_b_G1");
    assert_eq!(addressed.element, "b_G1");
    assert_eq!(addressed.module.id, "pkg_braking");
    // Each away element of the contract is drawn in its diagram.
    assert_eq!(first.required.held.as_deref(), Some("contract_vehicle"));
    assert_eq!(addressed.held.as_deref(), Some("contract_vehicle"));
}

#[test]
fn the_context_held_consistent_is_the_contract_s_away_context_then_its_away_solutions() {
    let document = sample(TABLE);
    let table = table(&document, "contract_vehicle");
    let consistent: Vec<(String, NodeKind, Vec<&str>)> = table
        .consistent
        .iter()
        .map(|row| {
            (
                at(&row.element),
                row.element.kind,
                row.of.iter().map(|of| of.away.as_str()).collect(),
            )
        })
        .collect();
    assert_eq!(
        consistent,
        vec![
            (
                "[Vehicle]A1".to_owned(),
                NodeKind::Assumption,
                vec!["away_v_G2"]
            ),
            (
                "[Braking]C1".to_owned(),
                NodeKind::Context,
                vec!["away_b_G1"]
            ),
            (
                "[Braking]Sn1".to_owned(),
                NodeKind::Solution,
                vec!["away_b_G1"]
            ),
        ]
    );
    // The vehicle's context C1, which the contract does not cite, is not
    // held to be consistent by it, though it is in scope of G2 in its module.
    assert!(
        table
            .consistent
            .iter()
            .all(|row| row.element.element != "v_C1")
    );
}

#[test]
fn a_cross_reference_between_participants_is_resolved_when_a_participant_interface_publishes_it() {
    let document = sample(TABLE);
    let table = table(&document, "contract_vehicle");
    let references: Vec<(String, &str, &str, bool)> = table
        .cross_references
        .iter()
        .map(|row| {
            (
                at(&row.element),
                row.element.away.as_str(),
                row.referenced_from.identifier.as_str(),
                row.published,
            )
        })
        .collect();
    assert_eq!(
        references,
        vec![
            ("[Braking]G1".to_owned(), "s_away_braking", "Sensing", true),
            ("[Vehicle]C1".to_owned(), "s_away_market", "Sensing", false),
        ]
    );
    // The away element is drawn in the module referring.
    assert!(
        table
            .cross_references
            .iter()
            .all(|row| row.element.held.as_deref() == Some("pkg_sensing"))
    );
}

#[test]
fn the_two_module_contract_reads_as_one_match_in_its_context_with_no_cross_reference() {
    let document = sample("contract.sacm.xmi");
    let table = table(&document, "contract_braking");
    assert_eq!(table.identifier, "BrakingContract");
    assert_eq!(table.participants.len(), 2);
    assert_eq!(
        matched(&table),
        vec![("[Vehicle]G2".to_owned(), Some("[Braking]BG1".to_owned()))]
    );
    let kinds: Vec<NodeKind> = table
        .consistent
        .iter()
        .map(|row| row.element.kind)
        .collect();
    assert_eq!(kinds, vec![NodeKind::Assumption, NodeKind::Context]);
    assert!(table.cross_references.is_empty());
}

#[test]
fn only_a_contract_module_has_a_table() {
    let document = sample(TABLE);
    let whole = view(&document, "en");
    for id in ["pkg_vehicle", "api_vehicle", "v_G1", "no_such_element"] {
        assert!(contract_table(&document, &whole, id).is_none(), "{id}");
    }
}

/// A contract module that holds a Strategy of its own between its top away
/// goal and the away goals under it, which a file may hold (CA4, CA5; its
/// SACM-PKG-001 is libSACM's): the match goes through it to the nearest
/// away goals, and a lower away goal is no goal requiring support.
const THROUGH_A_STRATEGY: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <argumentPackage xmi:id="pkg_a">
    <name content="A" />
    <argumentElement xmi:type="sacm:Claim" xmi:id="a_G1"><name content="G1" /></argumentElement>
    <argumentElement xmi:type="sacm:ArgumentPackageInterface" xmi:id="api_a" implements="pkg_a">
      <argumentElement xmi:type="sacm:Claim" xmi:id="api_a_G1" isCitation="true" citedElement="a_G1" assertionDeclaration="asCited" />
    </argumentElement>
  </argumentPackage>
  <argumentPackage xmi:id="pkg_b">
    <name content="B" />
    <argumentElement xmi:type="sacm:Claim" xmi:id="b_G1"><name content="G1" /></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="b_G2"><name content="G2" /></argumentElement>
    <argumentElement xmi:type="sacm:ArgumentPackageInterface" xmi:id="api_b" implements="pkg_b">
      <argumentElement xmi:type="sacm:Claim" xmi:id="api_b_G1" isCitation="true" citedElement="b_G1" assertionDeclaration="asCited" />
      <argumentElement xmi:type="sacm:Claim" xmi:id="api_b_G2" isCitation="true" citedElement="b_G2" assertionDeclaration="asCited" />
    </argumentElement>
  </argumentPackage>
  <argumentPackage xmi:type="sacm:ArgumentPackageBinding" xmi:id="contract" participantPackage="api_a api_b">
    <name content="AB" />
    <argumentElement xmi:type="sacm:Claim" xmi:id="top" isCitation="true" citedElement="api_a_G1" assertionDeclaration="asCited" />
    <argumentElement xmi:type="sacm:ArgumentReasoning" xmi:id="S1"><name content="S1" /></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="lower" isCitation="true" citedElement="api_b_G1" assertionDeclaration="asCited" />
    <argumentElement xmi:type="sacm:Claim" xmi:id="lowest" isCitation="true" citedElement="api_b_G2" assertionDeclaration="asCited" />
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="inf_top" source="lower" target="top" reasoning="S1" />
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="inf_lower" source="lowest" target="lower" />
  </argumentPackage>
</sacm:AssuranceCasePackage>"#;

#[test]
fn a_match_goes_through_what_is_no_away_goal_and_an_away_goal_under_another_requires_support_too() {
    let document = read(THROUGH_A_STRATEGY.as_bytes(), Mode::Tolerant);
    let table = table(&document, "contract");
    assert_eq!(
        matched(&table),
        vec![
            ("[A]a_G1".to_owned(), Some("[B]b_G1".to_owned())),
            ("[B]b_G1".to_owned(), Some("[B]b_G2".to_owned())),
        ]
    );
}

/// A participant that is a module of modules, whose interface publishes a
/// goal of a module it holds (GSN v3 §1:4.6.5): the goal is declared by the
/// participant module, as the contract sees it, not by the module inside.
const NESTED_PARTICIPANT: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <argumentPackage xmi:id="pkg_a">
    <name content="A" />
    <argumentElement xmi:type="sacm:Claim" xmi:id="a_G1"><name content="G1" /></argumentElement>
    <argumentElement xmi:type="sacm:ArgumentPackageInterface" xmi:id="api_a" implements="pkg_a">
      <argumentElement xmi:type="sacm:Claim" xmi:id="api_a_G1" isCitation="true" citedElement="a_G1" assertionDeclaration="asCited" />
    </argumentElement>
  </argumentPackage>
  <argumentPackage xmi:id="pkg_platform">
    <name content="Platform" />
    <argumentElement xmi:type="sacm:ArgumentPackage" xmi:id="pkg_sensors">
      <name content="Sensors" />
      <argumentElement xmi:type="sacm:Claim" xmi:id="s_G1"><name content="SG1" /></argumentElement>
    </argumentElement>
    <argumentElement xmi:type="sacm:ArgumentPackageInterface" xmi:id="api_platform" implements="pkg_platform">
      <argumentElement xmi:type="sacm:Claim" xmi:id="api_platform_G1" isCitation="true" citedElement="s_G1" assertionDeclaration="asCited" />
    </argumentElement>
  </argumentPackage>
  <argumentPackage xmi:type="sacm:ArgumentPackageBinding" xmi:id="contract" participantPackage="api_a api_platform">
    <name content="AP" />
    <argumentElement xmi:type="sacm:Claim" xmi:id="top" isCitation="true" citedElement="api_a_G1" assertionDeclaration="asCited" />
    <argumentElement xmi:type="sacm:Claim" xmi:id="lower" isCitation="true" citedElement="api_platform_G1" assertionDeclaration="asCited" />
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="inf" source="lower" target="top" />
  </argumentPackage>
</sacm:AssuranceCasePackage>"#;

#[test]
fn a_goal_of_a_module_a_participant_holds_is_declared_by_the_participant() {
    let document = read(NESTED_PARTICIPANT.as_bytes(), Mode::Tolerant);
    let table = table(&document, "contract");
    let addressed = table.matched[0].addressed.as_ref().expect("addressed");
    assert_eq!(addressed.element, "s_G1");
    assert_eq!(
        (
            addressed.module.id.as_str(),
            addressed.module.identifier.as_str()
        ),
        ("pkg_platform", "Platform")
    );
}

#[test]
fn a_goal_two_participants_publish_is_the_one_s_it_is_cited_through() {
    // C6: BG1 is published by Braking's interface and, promoted, by the
    // system's, which holds Braking. The table names the one the user chose
    // (W72, #1771).
    let mut document = sample("nested-modules.sacm.xmi");
    let contract = add_contract_module(&mut document, "Brakes", &["pkg_system", "pkg_braking"])
        .expect("made")
        .element;
    for chosen in ["pkg_system", "pkg_braking"] {
        let mut made = document.clone();
        let shown = view(&made, "en");
        add_away_linked(
            &mut made,
            &shown,
            &Linked::default(),
            &contract,
            ElementKind::Goal,
            "BG1",
            false,
            Some(chosen),
        )
        .expect("added");
        let table = table(&made, &contract);
        assert_eq!(table.matched[0].required.element, "BG1");
        assert_eq!(table.matched[0].required.module.id, chosen);
        // Braking declares it, whichever it is cited through.
        assert_eq!(table.matched[0].required.declared.id, "pkg_braking");
    }
}

/// A contract module that holds goals of its own (CA4, CA5): an away goal
/// under one, with nothing under it; an away goal the contract gives
/// evidence alone, directly and through a goal of its own.
const OWN_GOALS: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <argumentPackage xmi:id="pkg_a">
    <name content="A" />
    <argumentElement xmi:type="sacm:Claim" xmi:id="a_G1"><name content="G1" /></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="a_G2"><name content="G2" /></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="a_G3"><name content="G3" /></argumentElement>
    <argumentElement xmi:type="sacm:ArgumentPackageInterface" xmi:id="api_a" implements="pkg_a">
      <argumentElement xmi:type="sacm:Claim" xmi:id="api_a_G1" isCitation="true" citedElement="a_G1" assertionDeclaration="asCited" />
      <argumentElement xmi:type="sacm:Claim" xmi:id="api_a_G2" isCitation="true" citedElement="a_G2" assertionDeclaration="asCited" />
      <argumentElement xmi:type="sacm:Claim" xmi:id="api_a_G3" isCitation="true" citedElement="a_G3" assertionDeclaration="asCited" />
    </argumentElement>
  </argumentPackage>
  <argumentPackage xmi:id="pkg_b">
    <name content="B" />
    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="b_Sn1"><name content="Sn1" /></argumentElement>
    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="b_Sn2"><name content="Sn2" /></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="b_G1"><name content="G1" /></argumentElement>
    <argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="b_ev1" source="b_Sn1" target="b_G1" />
    <argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="b_ev2" source="b_Sn2" target="b_G1" />
    <argumentElement xmi:type="sacm:ArgumentPackageInterface" xmi:id="api_b" implements="pkg_b">
      <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="api_b_Sn1" isCitation="true" citedElement="b_Sn1" />
      <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="api_b_Sn2" isCitation="true" citedElement="b_Sn2" />
    </argumentElement>
  </argumentPackage>
  <argumentPackage xmi:type="sacm:ArgumentPackageBinding" xmi:id="contract" participantPackage="api_a api_b">
    <name content="AB" />
    <argumentElement xmi:type="sacm:Claim" xmi:id="own_top"><name content="G9" /></argumentElement>
    <argumentElement xmi:type="sacm:ArgumentReasoning" xmi:id="S1"><name content="S1" /></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="under" isCitation="true" citedElement="api_a_G2" assertionDeclaration="asCited" />
    <argumentElement xmi:type="sacm:Claim" xmi:id="top" isCitation="true" citedElement="api_a_G1" assertionDeclaration="asCited" />
    <argumentElement xmi:type="sacm:Claim" xmi:id="own_G"><name content="G8" /></argumentElement>
    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="sol_own" isCitation="true" citedElement="api_b_Sn2" />
    <argumentElement xmi:type="sacm:Claim" xmi:id="evidenced" isCitation="true" citedElement="api_a_G3" assertionDeclaration="asCited" />
    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="sol" isCitation="true" citedElement="api_b_Sn1" />
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="inf_own" source="under" target="own_top" reasoning="S1" />
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="inf_top" source="own_G" target="top" />
    <argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="ev_own" source="sol_own" target="own_G" />
    <argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="ev" source="sol" target="evidenced" />
  </argumentPackage>
</sacm:AssuranceCasePackage>"#;

#[test]
fn an_away_goal_no_away_goal_addresses_requires_support_and_evidence_gives_it() {
    let document = read(OWN_GOALS.as_bytes(), Mode::Tolerant);
    let table = table(&document, "contract");
    // Under the contract's own goal and its Strategy, with nothing under
    // it: not addressed. The two the contract gives evidence are not.
    assert_eq!(matched(&table), vec![("[A]a_G2".to_owned(), None)]);
    // Each solution is for the away goal above it, through the contract's
    // own goal too.
    let held: Vec<(String, Vec<String>)> = table
        .consistent
        .iter()
        .map(|row| (at(&row.element), row.of.iter().map(at).collect()))
        .collect();
    assert_eq!(
        held,
        vec![
            ("[B]b_Sn2".to_owned(), vec!["[A]a_G1".to_owned()]),
            ("[B]b_Sn1".to_owned(), vec!["[A]a_G3".to_owned()]),
        ]
    );
}

#[test]
fn an_ordinary_solution_of_the_contract_module_gives_no_evidence() {
    // SACM 2.3 §11.5 lets a binding hold only citations: such a Solution is
    // no participant's, step 2 does not list it, and the goal above it is
    // not addressed (#1771).
    let text = OWN_GOALS.replace(
        r#"xmi:id="sol" isCitation="true" citedElement="api_b_Sn1" />"#,
        r#"xmi:id="sol"><name content="Sn9" /></argumentElement>"#,
    );
    assert_ne!(text, OWN_GOALS, "setup");
    let document = read(text.as_bytes(), Mode::Tolerant);
    // It is drawn as a Solution of the contract module's own, under the goal.
    let whole = view(&document, "en");
    let sol = whole
        .nodes
        .iter()
        .find(|node| node.id == "sol")
        .expect("drawn");
    assert_eq!(sol.kind, NodeKind::Solution);
    assert!(sol.away.is_none());
    assert_eq!(sol.contract.as_deref(), Some("contract"));
    assert!(whole.edges.iter().any(|edge| {
        edge.kind == EdgeKind::SupportedBy && edge.from == "evidenced" && edge.to == "sol"
    }));
    let table = table(&document, "contract");
    assert_eq!(
        matched(&table),
        vec![("[A]a_G2".to_owned(), None), ("[A]a_G3".to_owned(), None)]
    );
    // The participant's own solution is still listed, and it alone.
    let held: Vec<String> = table
        .consistent
        .iter()
        .map(|row| at(&row.element))
        .collect();
    assert_eq!(held, vec!["[B]b_Sn2".to_owned()]);
}

#[test]
fn an_away_solution_whose_module_is_not_known_leaves_the_goal_not_addressed() {
    // Step 2 has no row for it, so step 1 does not count it either, or the
    // goal would be in neither table (#1771).
    let document = read(OWN_GOALS.as_bytes(), Mode::Tolerant);
    let mut whole = view(&document, "en");
    let sol = whole
        .nodes
        .iter_mut()
        .find(|node| node.id == "sol")
        .expect("drawn");
    let away = sol.away.as_mut().expect("an away solution");
    away.package = "other.sacm.xmi#pkg_b".to_owned();
    away.cites = "other.sacm.xmi#b_Sn1".to_owned();
    let table = contract_table(&document, &whole, "contract").expect("a contract table");
    let held: Vec<String> = table
        .consistent
        .iter()
        .map(|row| at(&row.element))
        .collect();
    assert_eq!(held, vec!["[B]b_Sn2".to_owned()]);
    assert_eq!(
        matched(&table),
        vec![("[A]a_G2".to_owned(), None), ("[A]a_G3".to_owned(), None)]
    );
}

#[test]
fn a_goal_that_supports_one_whose_module_is_not_known_is_in_the_table() {
    // Codex 8: `top` cites what this file does not hold, so it has no row;
    // `lower`, which supports it and is supported by nothing, has one.
    let document = read(NESTED_PARTICIPANT.as_bytes(), Mode::Tolerant);
    let mut whole = view(&document, "en");
    let top = whole
        .nodes
        .iter_mut()
        .find(|node| node.id == "top")
        .expect("drawn");
    let away = top.away.as_mut().expect("an away goal");
    away.package = "other.sacm.xmi#pkg_a".to_owned();
    away.cites = "other.sacm.xmi#a_G1".to_owned();
    let table = contract_table(&document, &whole, "contract").expect("a contract table");
    assert_eq!(table.matched.len(), 1);
    assert_eq!(table.matched[0].required.away, "lower");
    assert_eq!(table.matched[0].addressed, None);
}
