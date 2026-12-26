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
            context: false,
            challenge: false,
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

/// A file of `testdata/sacm`, read as the application reads it.
fn read(path: &std::path::Path) -> Option<Document> {
    let bytes = std::fs::read(path).unwrap_or_else(|error| panic!("{error}"));
    xmi::read(&bytes, &ReadOptions::default())
        .ok()
        .map(|output| output.into_document())
}

/// The CSE sample with `from` replaced by `to`, read strictly.
fn changed(from: &str, to: &str) -> Document {
    let path = format!(
        "{}/../../testdata/sacm/cse.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    let text = std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{error}"));
    assert!(text.contains(from), "setup: {from}");
    let text = text.replacen(from, to, 1);
    match xmi::read(text.as_bytes(), &ReadOptions::default()) {
        Ok(output) => output.into_document(),
        Err(error) => panic!("setup: {error:?}"),
    }
}

/// How many pieces of `rows` are `pairing`: its line, evidence and away
/// solution, in the row of its claim when that is a node.
fn rows_of(rows: &[Claim], pairing: &Pairing) -> usize {
    rows.iter()
        .filter(|claim| match &pairing.claim {
            Target::Node(node) => claim.node.id == node.id,
            _ => true,
        })
        .flat_map(|claim| &claim.evidence)
        .filter(|piece| {
            piece.line == pairing.line
                && piece.evidence.id == pairing.evidence.id
                && piece.away == pairing.away
                && piece.counter == pairing.counter
        })
        .count()
}

/// CA-2 (#1330): no piece of evidence is left out of the register, in
/// every file here. A pairing whose claim is a node is a piece of that
/// node's row; a challenge of a line is a piece of each row whose claim
/// rests on the line, and so may be in several, as the tab and the CSV list
/// it; the bar counts it once.
#[test]
fn ca2_every_pairing_is_a_piece_of_each_row_that_rests_on_it_in_every_sample() {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/sacm");
    let mut paired = 0;
    let mut challenged = 0;
    let entries = std::fs::read_dir(&folder).unwrap_or_else(|error| panic!("{error}"));
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.to_string_lossy().ends_with(".sacm.xmi") {
            continue;
        }
        let Some(document) = read(&path) else {
            continue;
        };
        let drawn = view(&document, "en");
        let found = pairings(&document, &drawn);
        let rows = claims(&document, &drawn, "en");
        for pairing in &found {
            let listed = rows_of(&rows, pairing);
            let expected = match &pairing.claim {
                Target::Node(_) => listed == 1,
                _ => listed >= 1,
            };
            assert!(
                expected,
                "{}: {} on {} in {listed} rows",
                path.display(),
                pairing.evidence.identifier,
                pairing.line.relationship
            );
        }
        // Each piece is a pairing: none made up.
        let mut distinct: Vec<String> = rows
            .iter()
            .flat_map(|claim| &claim.evidence)
            .map(|piece| {
                format!(
                    "{:?} {} {:?} {}",
                    piece.line, piece.evidence.id, piece.away, piece.counter
                )
            })
            .collect();
        distinct.sort();
        distinct.dedup();
        assert_eq!(distinct.len(), found.len(), "{}", path.display());
        // A challenge of a support's line is in the rows that list that
        // support, so the two are read together.
        for pairing in found.iter().filter(|pairing| pairing.counter) {
            let Target::Line { relationship, .. } = &pairing.claim else {
                continue;
            };
            let listing = |each: &dyn Fn(&af_registers::cse::Piece) -> bool| -> Vec<&str> {
                rows.iter()
                    .filter(|claim| claim.evidence.iter().any(each))
                    .map(|claim| claim.node.id.as_str())
                    .collect()
            };
            let supports =
                listing(&|piece| !piece.counter && piece.line.relationship == *relationship);
            if supports.is_empty() {
                continue;
            }
            let challenges = listing(&|piece| {
                piece.counter
                    && piece.line == pairing.line
                    && piece.evidence.id == pairing.evidence.id
            });
            assert_eq!(
                challenges,
                supports,
                "{}: {} on {relationship}",
                path.display(),
                pairing.evidence.identifier
            );
            challenged += 1;
        }
        paired += found.len();
    }
    assert!(paired > 100, "{paired} pairings read");
    assert!(challenged > 0, "no challenge of a support's line checked");
}

/// CA-2 (#1330): counter evidence in a chain of challenges that comes back
/// on itself supports no claim the view draws; it is kept, in a row of the
/// relationship the chain ends at, rather than left out.
#[test]
fn ca2_counter_evidence_of_a_circle_of_challenges_is_a_row_of_its_relationship() {
    let at = r#"<argumentElement xmi:type="sacm:AssertedContext" xmi:id="AC1""#;
    let document = changed(
        at,
        &format!(
            r#"<argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="K9" source="Sn9" target="K8" isCounter="true"><name content="K9" /></argumentElement><argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="K8" source="Sn4" target="K9" isCounter="true"><name content="K8" /></argumentElement>{at}"#
        ),
    );
    let drawn = view(&document, "en");
    let found = pairings(&document, &drawn);
    let rows = claims(&document, &drawn, "en");
    for pairing in found.iter().filter(|pairing| pairing.counter) {
        assert_eq!(
            rows_of(&rows, pairing),
            1,
            "{} on {}",
            pairing.evidence.identifier,
            pairing.line.relationship
        );
    }
    let circle: Vec<(&str, Vec<&str>)> = rows
        .iter()
        .filter(|claim| claim.of_relationship)
        .map(|claim| {
            (
                claim.node.id.as_str(),
                claim
                    .evidence
                    .iter()
                    .map(|piece| piece.evidence.identifier.as_str())
                    .collect(),
            )
        })
        .collect();
    assert_eq!(
        circle.iter().map(|row| row.1.len()).sum::<usize>(),
        2,
        "{circle:?}"
    );
    assert!(
        rows.iter()
            .filter(|claim| claim.of_relationship)
            .all(|claim| claim.module.is_none() && claim.node.name.is_none())
    );
}

/// GSN v3 §1:6.3.13, §1:6.3.14 and §2:11.3.2 (#1330): a challenge of a
/// challenge counters it, and so restores what that challenge is against.
/// CE3 challenges K2, CE2's challenge of Sn2's support of G2: it is a piece
/// of G2's row, marked as countering the challenge by CE2, not as against G2.
#[test]
fn ca2_a_challenge_of_a_challenge_counters_it() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../testdata/sacm/evidence.sacm.xmi");
    let document = read(&path).unwrap_or_else(|| panic!("setup: evidence.sacm.xmi"));
    let drawn = view(&document, "en");
    let rows = claims(&document, &drawn, "en");
    let g2 = rows
        .iter()
        .find(|claim| claim.node.identifier == "G2")
        .unwrap_or_else(|| panic!("G2's row"));
    let against = |identifier: &str| {
        g2.evidence
            .iter()
            .find(|piece| piece.evidence.identifier == identifier)
            .and_then(|piece| piece.against.clone())
    };
    assert_eq!(
        against("CE3"),
        Some(Against {
            relationship: "K2".to_owned(),
            by: vec![reference("CE2")],
            defeated: false,
            context: false,
            challenge: true,
        })
    );
    // CE2 challenges a support, not a challenge.
    assert_eq!(against("CE2").map(|against| against.challenge), Some(false));
}

/// DF4, DF10 (#1330): a piece whose relationship is defeated supports or
/// challenges nothing while the defeat stands; it is listed after the live
/// pieces of its row, still marked as defeated.
#[test]
fn ca2_a_defeated_piece_comes_after_the_live_ones() {
    let document = changed(
        r#"xmi:id="AE1" source="Sn1 Sn2" target="G2""#,
        r#"xmi:id="AE1" source="Sn1 Sn2" target="G2" assertionDeclaration="defeated""#,
    );
    let drawn = view(&document, "en");
    let rows = claims(&document, &drawn, "en");
    let g2 = rows
        .iter()
        .find(|claim| claim.node.identifier == "G2")
        .unwrap_or_else(|| panic!("G2's row"));
    let order: Vec<(&str, bool)> = g2
        .evidence
        .iter()
        .map(|piece| (piece.evidence.identifier.as_str(), piece.defeated))
        .collect();
    assert_eq!(
        order,
        [("CE1", false), ("CE2", false), ("Sn1", true), ("Sn2", true)]
    );
}

/// #1330: under a Strategy drawn beneath another Strategy, a support and the
/// challenge of its line are in one row, the Goal's above both. The view
/// draws no such chain from a file today, so the sample's view is changed:
/// Sn4 under S2 under S1, and CE1 challenging S2's line to Sn4.
#[test]
fn ca2_a_support_and_its_challenge_under_chained_strategies_share_a_row() {
    let (document, drawn) = chained();
    let rows = claims(&document, &drawn, "en");
    let listed: Vec<(&str, Vec<&str>)> = rows
        .iter()
        .map(|claim| {
            (
                claim.node.id.as_str(),
                claim
                    .evidence
                    .iter()
                    .map(|piece| piece.evidence.id.as_str())
                    .collect::<Vec<_>>(),
            )
        })
        .filter(|(_, pieces)| pieces.contains(&"Sn4") || pieces.contains(&"CE1"))
        .collect();
    assert_eq!(listed, [("G1", vec!["Sn4", "CE1"])]);
}

/// #1330: a challenge of a context line is said to be one, not a challenge
/// of a support (GSN v3 Table 1:6-2: a challenge may be of an InContextOf
/// relationship). In the challenges sample, ce_audit is made to challenge
/// the line that puts c_definition in g_top's context.
#[test]
fn ca2_a_challenge_of_a_context_line_says_so() {
    let path = format!(
        "{}/../../testdata/sacm/challenges.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    let text = std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{error}"));
    let from = r#"xmi:id="k_audit" source="ce_audit" target="c_definition""#;
    assert!(text.contains(from), "setup");
    let text = text.replacen(
        from,
        r#"xmi:id="k_audit" source="ce_audit" target="x_definition""#,
        1,
    );
    let document = match xmi::read(text.as_bytes(), &ReadOptions::default()) {
        Ok(output) => output.into_document(),
        Err(error) => panic!("setup: {error:?}"),
    };
    let drawn = view(&document, "en");
    let rows = claims(&document, &drawn, "en");
    let against: Vec<(&str, &str, bool, Vec<&str>)> = rows
        .iter()
        .flat_map(|claim| claim.evidence.iter().map(move |piece| (claim, piece)))
        .filter(|(_, piece)| piece.evidence.id == "ce_audit")
        .filter_map(|(claim, piece)| {
            piece.against.as_ref().map(|against| {
                (
                    claim.node.id.as_str(),
                    against.relationship.as_str(),
                    against.context,
                    against.by.iter().map(|node| node.id.as_str()).collect(),
                )
            })
        })
        .collect();
    assert_eq!(
        against,
        [("g_top", "x_definition", true, vec!["c_definition"])]
    );
    // A challenge of a support is not one of a context.
    let sample = claimed();
    assert!(
        sample
            .iter()
            .flat_map(|claim| &claim.evidence)
            .filter_map(|piece| piece.against.as_ref())
            .all(|against| !against.context)
    );
}

/// #1330: a Strategy under two Goals, of two inferences with one reasoning
/// (GSN v3 §1:2.2.2 allows a second parent): each Goal rests on its own
/// inference's lines, and a challenge of one inference is in its Goal's row
/// alone. G9 is added under S1 by I9, and CE2 made to challenge I1.
#[test]
fn ca2_a_strategy_under_two_goals_gives_each_its_own_inference() {
    let text = std::fs::read_to_string(format!(
        "{}/../../testdata/sacm/cse.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap_or_else(|error| panic!("{error}"));
    let text = text
        .replacen(
            r#"<argumentElement xmi:type="sacm:Claim" xmi:id="G2">"#,
            r#"<argumentElement xmi:type="sacm:Claim" xmi:id="G9"><name content="G9" /></argumentElement><argumentElement xmi:type="sacm:Claim" xmi:id="G2">"#,
            1,
        )
        .replacen(
            r#"<argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="AE1""#,
            r#"<argumentElement xmi:type="sacm:AssertedInference" xmi:id="I9" source="G2 G3 Sn4" target="G9" reasoning="S1"><name content="I9" /></argumentElement><argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="AE1""#,
            1,
        )
        .replacen(
            r#"xmi:id="K2" source="CE2" target="AE1""#,
            r#"xmi:id="K2" source="CE2" target="I1""#,
            1,
        );
    let document = match xmi::read(text.as_bytes(), &ReadOptions::default()) {
        Ok(output) => output.into_document(),
        Err(error) => panic!("setup: {error:?}"),
    };
    let drawn = view(&document, "en");
    let rows = claims(&document, &drawn, "en");
    let listed: Vec<(&str, Vec<(&str, &str)>)> = rows
        .iter()
        .filter(|claim| claim.node.id == "G1" || claim.node.id == "G9")
        .map(|claim| {
            (
                claim.node.id.as_str(),
                claim
                    .evidence
                    .iter()
                    .map(|piece| (piece.evidence.id.as_str(), piece.line.relationship.as_str()))
                    .collect::<Vec<_>>(),
            )
        })
        .collect();
    assert_eq!(
        listed,
        [
            ("G1", vec![("Sn4", "I1"), ("CE2", "K2")]),
            ("G9", vec![("Sn4", "I9")]),
        ]
    );
}

/// The CSE sample's view changed to draw a Strategy under another, which no
/// file makes the view draw (GSN v3 Table 1:2-2): Sn4 under S2 under S1, by
/// I9, and CE1 challenging S2's line to Sn4.
fn chained() -> (Document, af_gsn::view::View) {
    let document = sample();
    let mut drawn = view(&document, "en");
    let mut s2 = drawn
        .nodes
        .iter()
        .find(|node| node.id == "S1")
        .cloned()
        .unwrap_or_else(|| panic!("setup: S1"));
    s2.id = "S2".to_owned();
    s2.identifier = "S2".to_owned();
    drawn.nodes.push(s2);
    for edge in &mut drawn.edges {
        if edge.relationship == "I1" && edge.to == "Sn4" {
            edge.to = "S2".to_owned();
            edge.relationship = "I9".to_owned();
        }
        if edge.relationship == "K1" {
            edge.to = "I9".to_owned();
            edge.to_relationship = true;
        }
    }
    let mut below = drawn
        .edges
        .iter()
        .find(|edge| edge.relationship == "I9")
        .cloned()
        .unwrap_or_else(|| panic!("setup: I9"));
    below.from = "S2".to_owned();
    below.to = "Sn4".to_owned();
    drawn.edges.push(below);
    (document, drawn)
}

/// #1330: the argument of a row includes that of each Strategy a piece
/// passes through: S1's Justification J2, and an ACP on S1's inference I1,
/// are in G1's row, with Sn4 through S1 then S2.
#[test]
fn ca3_a_chain_of_strategies_brings_each_ones_argument_to_the_row() {
    let (document, mut drawn) = chained();
    for acp in &mut drawn.acps {
        if acp.claim == "ACP1" {
            acp.relationship = "I1".to_owned();
        }
    }
    let rows = claims(&document, &drawn, "en");
    let g1 = rows
        .iter()
        .find(|claim| claim.node.id == "G1")
        .unwrap_or_else(|| panic!("G1's row"));
    let sn4 = g1
        .evidence
        .iter()
        .find(|piece| piece.evidence.id == "Sn4")
        .unwrap_or_else(|| panic!("Sn4"));
    assert_eq!(sn4.via, Some(reference("S2")));
    assert_eq!(sn4.through, [reference("S1")]);
    let justifications: Vec<(&str, &str)> = g1
        .justifications
        .iter()
        .map(|each| (each.node.id.as_str(), each.on.id.as_str()))
        .collect();
    assert_eq!(justifications, [("J2", "S1")]);
    let acps: Vec<(&str, &str, Vec<&str>)> = g1
        .acps
        .iter()
        .map(|acp| {
            (
                acp.claim.as_str(),
                acp.relationship.as_str(),
                acp.on.iter().map(|node| node.id.as_str()).collect(),
            )
        })
        .collect();
    assert_eq!(acps, [("ACP1", "I1", vec!["Sn4"])]);
}

/// However long a chain of challenges is, its counter evidence is of the
/// claim it leads to (#1772).
#[test]
fn ca2_counter_evidence_far_down_a_chain_of_challenges_is_of_its_claim() {
    let at = r#"<argumentElement xmi:type="sacm:AssertedContext" xmi:id="AC1""#;
    let mut chain = String::new();
    for n in 1..=20 {
        let target = if n == 1 {
            "AE1".to_owned()
        } else {
            format!("KC{}", n - 1)
        };
        chain.push_str(&format!(
            r#"<argumentElement xmi:type="sacm:ArtifactReference" xmi:id="CC{n}"><name content="" /></argumentElement><argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="KC{n}" source="CC{n}" target="{target}" isCounter="true"/>"#
        ));
    }
    let document = changed(at, &format!("{chain}{at}"));
    let drawn = view(&document, "en");
    let rows = claims(&document, &drawn, "en");
    let g2 = rows
        .iter()
        .find(|claim| claim.node.identifier == "G2")
        .unwrap_or_else(|| panic!("G2's row"));
    for n in 1..=20 {
        assert!(
            g2.evidence
                .iter()
                .any(|piece| piece.evidence.id == format!("CC{n}")),
            "CC{n} is left out"
        );
    }
    assert!(rows.iter().all(|claim| !claim.of_relationship));
}

/// A chain of thousands of challenges, in a file made so, does not hold up
/// the register: each is gone through once (#1681, #1772). Gone through
/// once for each piece, it takes minutes.
#[test]
fn ca2_a_chain_of_thousands_of_challenges_does_not_hold_up_the_register() {
    const LINKS: usize = 8_000;
    let document = sample();
    let mut drawn = view(&document, "en");
    let solution = drawn
        .nodes
        .iter()
        .find(|node| node.kind == af_gsn::view::NodeKind::Solution && node.away.is_none())
        .cloned()
        .unwrap_or_else(|| panic!("setup: a Solution"));
    // Last first, so that no answer is at hand for the first asked.
    for n in (1..=LINKS).rev() {
        let mut node = solution.clone();
        node.id = format!("CC{n}");
        drawn.nodes.push(node);
        drawn.edges.push(af_gsn::view::Edge {
            from: format!("CC{n}"),
            to: if n == 1 {
                "AE1".to_owned()
            } else {
                format!("KC{}", n - 1)
            },
            to_relationship: true,
            kind: af_gsn::view::EdgeKind::Challenge,
            relationship: format!("KC{n}"),
            multiplicity: None,
            defeated: false,
        });
    }
    let started = std::time::Instant::now();
    let rows = claims(&document, &drawn, "en");
    let took = started.elapsed();
    let g2 = rows.iter().find(|claim| claim.node.identifier == "G2");
    assert!(g2.is_some_and(|claim| claim.evidence.len() > LINKS));
    assert!(took.as_secs() < 15, "it took {took:?}");
}
