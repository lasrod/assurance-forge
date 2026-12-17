//! The CSE register against `testdata/sacm/cse.sacm.xmi`, and V5 to V8 of
//! `docs/standards/sacm-gsn-mapping.md`: a pairing for each support line
//! ending at a Solution and each challenge line starting at one; a Solution
//! under a Strategy paired with the inference's target; the relationship
//! each is carried by; and its assurance claim points.

use af_gsn::view::view;
use af_registers::cse::{Acp, Against, Claim, Line, Pairing, claims, pairings};
use af_registers::evidence::{NodeRef, Target};
use sacm::model::Document;
use sacm::xmi::{self, Mode, ReadOptions};

fn sample() -> Document {
    let path = format!(
        "{}/../../testdata/sacm/cse.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"));
    match xmi::read(&bytes, &ReadOptions::default().with_mode(Mode::Strict)) {
        Ok(output) => {
            assert!(
                output.diagnostics().is_empty(),
                "{:?}",
                output.diagnostics()
            );
            output.into_document()
        }
        Err(error) => panic!("setup: a strict read refused the sample: {error:?}"),
    }
}

fn found() -> Vec<Pairing> {
    let document = sample();
    let drawn = view(&document, "en");
    pairings(&document, &drawn)
}

fn reference(id: &str) -> NodeRef {
    NodeRef {
        id: id.to_owned(),
        identifier: id.to_owned(),
    }
}

/// The pairings as evidence, claim and relationship.
fn summary(found: &[Pairing]) -> Vec<(String, String, String)> {
    found
        .iter()
        .map(|pairing| {
            let claim = match &pairing.claim {
                Target::Node(node) => node.identifier.clone(),
                Target::Line { relationship, .. } => format!("line {relationship}"),
                Target::Relationship { relationship } => format!("relationship {relationship}"),
            };
            (
                pairing.evidence.identifier.clone(),
                claim,
                pairing.line.relationship.clone(),
            )
        })
        .collect()
}

fn triple(evidence: &str, claim: &str, relationship: &str) -> (String, String, String) {
    (
        evidence.to_owned(),
        claim.to_owned(),
        relationship.to_owned(),
    )
}

#[test]
fn the_sample_is_valid_sacm() {
    assert_eq!(sacm::validation::validate(&sample()), []);
}

#[test]
fn v5_a_pairing_is_each_support_or_challenge_line_of_a_solution() {
    let found = found();
    assert_eq!(
        summary(&found),
        [
            // One relationship, two pieces of evidence (CS4).
            triple("Sn1", "G2", "AE1"),
            triple("Sn2", "G2", "AE1"),
            // A relationship has one target (§11.13): one claim.
            triple("Sn3", "G4", "AE2"),
            // Through the Strategy: the inference's target (CS3).
            triple("Sn4", "G1", "I1"),
            // Counter evidence of a node, and of a line (CS2).
            triple("CE1", "G2", "K1"),
            triple("CE2", "line AE1", "K2"),
        ]
    );
    // Linked to nothing (Sn9), a Context (C1): no pairing.
    assert!(
        found
            .iter()
            .all(|pairing| pairing.evidence.id != "Sn9" && pairing.evidence.id != "C1")
    );
}

#[test]
fn v5_a_pairing_says_what_its_evidence_and_its_claim_say() {
    let found = found();
    let sn1 = &found[0];
    assert_eq!(
        sn1.evidence.statement.as_deref(),
        Some("Fault injection results")
    );
    assert_eq!(
        sn1.claim_statement.as_deref(),
        Some("Loss of steering assist is mitigated.")
    );
    assert!(!sn1.counter);
    assert_eq!(sn1.package.as_deref(), Some("pkg_cse"));
    // A line claimed says nothing of its own.
    let ce2 = &found[5];
    assert!(ce2.counter);
    assert_eq!(ce2.claim_statement, None);
    assert_eq!(
        ce2.claim,
        Target::Line {
            relationship: "AE1".to_owned(),
            from: reference("G2"),
            to: Box::new(Target::Node(reference("Sn1"))),
        }
    );
}

#[test]
fn v6_a_solution_under_a_strategy_names_it() {
    let found = found();
    let sn4 = &found[3];
    assert_eq!(sn4.via, Some(reference("S1")));
    assert_eq!(
        sn4.claim_statement.as_deref(),
        Some("The steering function is acceptably safe.")
    );
    // Drawn as the line from the Strategy, which is the one selected (CS7).
    assert_eq!(
        sn4.line,
        Line {
            relationship: "I1".to_owned(),
            from: "S1".to_owned(),
            to: "Sn4".to_owned(),
        }
    );
    assert!(found.iter().filter(|pairing| pairing.via.is_some()).count() == 1);
}

#[test]
fn v7_each_pairing_is_drawn_as_its_own_line() {
    let found = found();
    let lines: Vec<(&str, &str, &str)> = found
        .iter()
        .map(|pairing| {
            (
                pairing.line.relationship.as_str(),
                pairing.line.from.as_str(),
                pairing.line.to.as_str(),
            )
        })
        .collect();
    assert_eq!(
        lines,
        [
            ("AE1", "G2", "Sn1"),
            ("AE1", "G2", "Sn2"),
            ("AE2", "G4", "Sn3"),
            ("I1", "S1", "Sn4"),
            ("K1", "CE1", "G2"),
            // A challenge of a line points at its relationship.
            ("K2", "CE2", "AE1"),
        ]
    );
    // Each names an edge of the view, as the interface selects one.
    let document = sample();
    let drawn = view(&document, "en");
    for pairing in &found {
        assert!(
            drawn
                .edges
                .iter()
                .any(|edge| edge.relationship == pairing.line.relationship
                    && edge.from == pairing.line.from
                    && edge.to == pairing.line.to),
            "{:?}",
            pairing.line
        );
    }
}

#[test]
fn v8_a_pairing_has_the_assurance_claim_points_of_its_relationship() {
    let found = found();
    let acp = [Acp {
        claim: "ACP1".to_owned(),
        label: "ACP1".to_owned(),
    }];
    // Both pairings of AE1 share its ACP; the others have none.
    assert_eq!(found[0].acps, acp);
    assert_eq!(found[1].acps, acp);
    assert!(found[2..].iter().all(|pairing| pairing.acps.is_empty()));
}

#[test]
fn a_file_with_no_evidence_has_no_pairing() {
    let path = format!(
        "{}/../../testdata/sacm/terms.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"));
    let document = match xmi::read(&bytes, &ReadOptions::default().with_mode(Mode::Strict)) {
        Ok(output) => output.into_document(),
        Err(error) => panic!("setup: {error:?}"),
    };
    let drawn = view(&document, "en");
    assert!(pairings(&document, &drawn).is_empty());
}

#[test]
fn df10_a_pairing_says_whether_its_relationship_and_its_claim_are_defeated() {
    let path = format!(
        "{}/../../testdata/sacm/defeat.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"));
    let document = match xmi::read(&bytes, &ReadOptions::default().with_mode(Mode::Strict)) {
        Ok(output) => output.into_document(),
        Err(error) => panic!("setup: {error:?}"),
    };
    let drawn = view(&document, "en");
    let found = pairings(&document, &drawn);
    // Each pairing as evidence, relationship, and its two defeats.
    let read: Vec<(&str, &str, bool, bool)> = found
        .iter()
        .map(|pairing| {
            (
                pairing.evidence.identifier.as_str(),
                pairing.line.relationship.as_str(),
                pairing.defeated,
                pairing.claim_defeated,
            )
        })
        .collect();
    assert_eq!(
        read,
        [
            // Sn1's support of G6 is defeated (E1); G6 is not.
            ("Sn1", "E1", true, false),
            // CSn1 challenges the defeated inference I2: its claim is defeated.
            ("CSn1", "CH2", false, true),
        ]
    );
    // As a claim's row (#1330): CSn1 is in the row of G1, which I2
    // supports, and says the support it challenges is defeated.
    let rows = claims(&document, &drawn, "en");
    let g1 = rows
        .iter()
        .find(|claim| claim.node.identifier == "G1")
        .unwrap_or_else(|| panic!("G1's row"));
    let against = g1.evidence[0].against.as_ref().map(|against| {
        (
            against.relationship.as_str(),
            against
                .by
                .iter()
                .map(|node| node.identifier.as_str())
                .collect::<Vec<_>>(),
            against.defeated,
        )
    });
    assert_eq!(against, Some(("I2", vec!["G4"], true)));
    // A claim node defeated: evidence supporting a defeated goal.
    let text = String::from_utf8(bytes).unwrap_or_default().replacen(
        r#"xmi:id="E1" source="Sn1" target="G6" assertionDeclaration="defeated""#,
        r#"xmi:id="E1" source="Sn1" target="G2""#,
        1,
    );
    let document = match xmi::read(
        text.as_bytes(),
        &ReadOptions::default().with_mode(Mode::Strict),
    ) {
        Ok(output) => output.into_document(),
        Err(error) => panic!("setup: {error:?}"),
    };
    let drawn = view(&document, "en");
    let sn1 = pairings(&document, &drawn)
        .into_iter()
        .find(|pairing| pairing.evidence.identifier == "Sn1")
        .unwrap_or_else(|| panic!("no Sn1"));
    assert_eq!(
        (
            sn1.line.relationship.as_str(),
            sn1.defeated,
            sn1.claim_defeated
        ),
        ("E1", false, true)
    );
}

fn claimed() -> Vec<Claim> {
    let document = sample();
    let drawn = view(&document, "en");
    claims(&document, &drawn, "en")
}

/// Each claim's pieces as evidence identifier and stance.
fn pieces(claim: &Claim) -> Vec<(&str, bool)> {
    claim
        .evidence
        .iter()
        .map(|piece| (piece.evidence.identifier.as_str(), piece.counter))
        .collect()
}

/// CA-2 (#1330): a row is a claim, its evidence listed in it, supporting
/// pieces first; counter evidence of a line is in the row of the claim the
/// line supports, and says which support it challenges.
#[test]
fn ca2_a_row_is_a_claim_with_all_of_its_evidence() {
    let found = claimed();
    let rows: Vec<(&str, Vec<(&str, bool)>)> = found
        .iter()
        .map(|claim| (claim.node.identifier.as_str(), pieces(claim)))
        .collect();
    assert_eq!(
        rows,
        [
            // In the view's order: G1 through the Strategy.
            ("G1", vec![("Sn4", false)]),
            // One row for G2: both pieces of AE1, the challenge of G2 and
            // the challenge of the line to Sn1.
            (
                "G2",
                vec![("Sn1", false), ("Sn2", false), ("CE1", true), ("CE2", true)]
            ),
            ("G4", vec![("Sn3", false)]),
        ]
    );
    let g2 = &found[1];
    assert_eq!(
        g2.node.statement.as_deref(),
        Some("Loss of steering assist is mitigated.")
    );
    assert_eq!(g2.evidence[2].against, None, "CE1 challenges G2 itself");
    assert_eq!(
        g2.evidence[3].against,
        Some(Against {
            relationship: "AE1".to_owned(),
            by: vec![reference("Sn1"), reference("Sn2")],
            defeated: false,
        })
    );
    // Each piece keeps its line, which choosing it selects, and its Strategy.
    assert_eq!(
        found[0].evidence[0].line,
        Line {
            relationship: "I1".to_owned(),
            from: "S1".to_owned(),
            to: "Sn4".to_owned(),
        }
    );
    assert_eq!(found[0].evidence[0].via, Some(reference("S1")));
    // Its module, which choosing the row shows (CA-4).
    assert!(
        found
            .iter()
            .all(|claim| claim.module.as_deref() == Some("pkg_cse"))
    );
    assert!(
        found
            .iter()
            .all(|claim| claim.module_name.as_deref() == Some("CseArgument"))
    );
}

/// CA-3 (#1330): a row gives the argument the case gives for it: the
/// Justifications in the claim's context and its Strategy's, and the ACPs on
/// its evidence lines, each once, with the pieces it is on and its text.
#[test]
fn ca3_a_row_shows_its_justifications_and_its_acps() {
    let found = claimed();
    let justified: Vec<(&str, Vec<(&str, &str)>)> = found
        .iter()
        .map(|claim| {
            (
                claim.node.identifier.as_str(),
                claim
                    .justifications
                    .iter()
                    .map(|each| (each.node.identifier.as_str(), each.on.identifier.as_str()))
                    .collect(),
            )
        })
        .collect();
    assert_eq!(
        justified,
        [
            ("G1", vec![("J2", "S1")]),
            ("G2", vec![("J1", "G2")]),
            ("G4", vec![]),
        ]
    );
    assert_eq!(
        found[1].justifications[0].node.statement.as_deref(),
        Some("Fault injection covers the assist's failure modes.")
    );
    let g2 = &found[1];
    assert_eq!(g2.acps.len(), 1, "ACP1 once, on both pieces of AE1");
    let acp = &g2.acps[0];
    assert_eq!(
        (acp.label.as_str(), acp.relationship.as_str()),
        ("ACP1", "AE1")
    );
    assert_eq!(acp.on, [reference("Sn1"), reference("Sn2")]);
    assert_eq!(
        acp.statement.as_deref(),
        Some("The tests cover every fault of the FMEA.")
    );
    assert!(found[0].acps.is_empty() && found[2].acps.is_empty());
}
