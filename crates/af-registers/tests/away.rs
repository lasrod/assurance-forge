//! An away solution (R25 of `docs/standards/sacm-gsn-mapping.md`; M4 of
//! `docs/roadmap/modular-extension.md`) is no evidence of its own module:
//! V1 lists no citation, so the evidence register leaves it out, and its
//! location, version and date are the cited solution's, refused on it
//! (AF-EVID-001, W45, W53, W101, W104), the document unchanged. The CSE register pairs
//! the cited evidence with the claim of the away solution's module through
//! its line, marked as away (MX20, M5).

use af_gsn::view::{NodeKind, view};
use af_registers::cse::{AwayLine, Line, claims, pairings};
use af_registers::edit::{
    ArtifactField, ArtifactPlace, LocationError, Place, Refusal, cite, set_artifact, set_location,
    stop_citing,
};
use af_registers::evidence::evidence;
use af_registers::evidence::{NodeRef, Target, ThroughAway};
use af_registers::problems::{Rule as RegisterRule, evidence as evidence_problems};
use sacm::model::Document;
use sacm::xmi::{self, Mode, ReadOptions, WriteOptions};

fn sample() -> Document {
    let path = format!(
        "{}/../../testdata/sacm/modular.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"));
    xmi::read(&bytes, &ReadOptions::default().with_mode(Mode::Strict))
        .unwrap_or_else(|error| panic!("setup: {error:?}"))
        .into_document()
}

fn written(document: &Document) -> String {
    xmi::write(document, &WriteOptions::default()).expect("written")
}

const AWAY: [&str; 2] = ["away_solution", "away_solution_interface"];

#[test]
fn v1_an_away_solution_is_not_listed_as_evidence() {
    let document = sample();
    let shown = view(&document, "en");
    for id in AWAY {
        let node = shown.nodes.iter().find(|node| node.id == id).expect(id);
        assert_eq!(node.kind, NodeKind::Solution, "setup: {id}");
        assert!(node.away.is_some(), "setup: {id}");
    }
    let rows: Vec<String> = evidence(&document, &shown, "en")
        .into_iter()
        .map(|row| row.id)
        .collect();
    assert_eq!(rows, ["BSn1"]);
    // No pairing has an away solution as its evidence (MX20).
    let paired: Vec<String> = pairings(&document, &shown)
        .into_iter()
        .map(|pairing| pairing.evidence.id)
        .collect();
    assert_eq!(paired, ["BSn1", "BSn1", "BSn1"]);
}

#[test]
fn mx20_the_cse_register_pairs_the_cited_evidence_with_the_local_claim_through_each_away_line() {
    let document = sample();
    let shown = view(&document, "en");
    let found = pairings(&document, &shown);
    let node = |id: &str| {
        Target::Node(NodeRef {
            id: id.into(),
            identifier: id.into(),
        })
    };
    // Its own line first, then each away solution's, in the view's order:
    // the second cites it through the braking module's interface, which its
    // compartment names (MX5, MX9).
    let read: Vec<(Line, Target, Option<AwayLine>)> = found
        .iter()
        .map(|pairing| {
            (
                pairing.line.clone(),
                pairing.claim.clone(),
                pairing.away.clone(),
            )
        })
        .collect();
    let line = |relationship: &str, from: &str, to: &str| Line {
        relationship: relationship.into(),
        from: from.into(),
        to: to.into(),
    };
    let away = |id: &str, module_name: &str| {
        Some(AwayLine {
            id: id.into(),
            module_name: module_name.into(),
        })
    };
    assert_eq!(
        read,
        [
            (line("ev_braking", "BG1", "BSn1"), node("BG1"), None),
            (
                line("ev_vehicle", "G1", "away_solution"),
                node("G1"),
                away("away_solution", "Braking")
            ),
            (
                line("ev_vehicle", "G1", "away_solution_interface"),
                node("G1"),
                away("away_solution_interface", "BrakingInterface")
            ),
        ]
    );
    // The evidence is the cited one, as it is where it is: its texts, and
    // its package.
    for pairing in &found {
        assert_eq!(pairing.evidence.id, "BSn1");
        assert_eq!(pairing.evidence.identifier, "BSn1");
        assert_eq!(
            pairing.evidence.statement.as_deref(),
            Some("Brake test report.")
        );
        assert_eq!(pairing.package.as_deref(), Some("pkg_braking"));
        assert!(!pairing.counter);
    }
    assert_eq!(found[1].claim_name.as_deref(), Some("VehicleSafe"));
}

#[test]
fn v32_the_evidence_register_lists_what_it_supports_through_each_away_solution() {
    // Decided on 5 December 2026: the Supports column agrees with the CSE
    // register and AF-REG-001, each marked as away with the module the away
    // solution is in.
    let document = sample();
    let shown = view(&document, "en");
    let rows = evidence(&document, &shown, "en");
    let [row] = rows.as_slice() else {
        panic!("{rows:?}")
    };
    let node = |id: &str| {
        Target::Node(NodeRef {
            id: id.into(),
            identifier: id.into(),
        })
    };
    assert_eq!(row.supports, [node("BG1")]);
    let through = |away: &str| ThroughAway {
        target: node("G1"),
        away: away.into(),
        module: "Vehicle".into(),
    };
    assert_eq!(
        row.away_supports,
        [through("away_solution"), through("away_solution_interface")]
    );
    assert_eq!(row.away_challenges, []);
    assert!(!row.counter);
}

#[test]
fn v32_an_away_solution_that_challenges_makes_what_it_cites_counter_evidence() {
    let document = modules(
        &[
            element("Claim", "g1", ""),
            element(
                "ArtifactReference",
                "against",
                r#" isCitation="true" citedElement="sn""#,
            ),
            element(
                "AssertedEvidence",
                "counter",
                r#" source="against" target="g1" isCounter="true""#,
            ),
        ]
        .concat(),
        &[
            element("Claim", "g", ""),
            element("ArtifactReference", "sn", ""),
            element("AssertedEvidence", "ev", r#" source="sn" target="g""#),
        ]
        .concat(),
    );
    let shown = view(&document, "en");
    let rows = evidence(&document, &shown, "en");
    let [row] = rows.as_slice() else {
        panic!("{rows:?}")
    };
    assert_eq!(row.away_supports, []);
    assert_eq!(
        row.away_challenges,
        [ThroughAway {
            target: Target::Node(NodeRef {
                id: "g1".into(),
                identifier: "g1".into(),
            }),
            away: "against".into(),
            module: "A".into(),
        }]
    );
    assert!(row.counter);
}

fn modules(a: &str, b: &str) -> Document {
    let text = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="a"><name content="A"/>{a}</argumentPackage>
  <argumentPackage xmi:id="b"><name content="B"/>{b}</argumentPackage>
</sacm:AssuranceCasePackage>"#
    );
    xmi::read(
        text.as_bytes(),
        &ReadOptions::default().with_mode(Mode::Strict),
    )
    .unwrap_or_else(|error| panic!("setup: {error:?}"))
    .into_document()
}

fn element(kind: &str, id: &str, attributes: &str) -> String {
    format!(
        r#"<argumentElement xmi:type="sacm:{kind}" xmi:id="{id}"{attributes}><name content="{id}"/></argumentElement>"#
    )
}

/// A pairing as evidence, claim, counter, the Strategy it is through and the
/// away solution it is through.
type Read = (String, String, bool, Option<String>, Option<String>);

#[test]
fn mx20_an_away_solution_under_a_strategy_pairs_its_claim_and_one_that_challenges_is_counter() {
    // As a Solution's own lines are paired (CS2, CS3).
    let document = modules(
        &[
            element("Claim", "g1", ""),
            element("Claim", "g2", ""),
            element("ArgumentReasoning", "s", ""),
            element(
                "ArtifactReference",
                "away",
                r#" isCitation="true" citedElement="sn""#,
            ),
            element(
                "AssertedInference",
                "through",
                r#" source="away" target="g1" reasoning="s""#,
            ),
            element(
                "ArtifactReference",
                "against",
                r#" isCitation="true" citedElement="sn""#,
            ),
            element(
                "AssertedEvidence",
                "counter",
                r#" source="against" target="g2" isCounter="true""#,
            ),
        ]
        .concat(),
        &[
            element("Claim", "g", ""),
            element("ArtifactReference", "sn", ""),
            element("AssertedEvidence", "ev", r#" source="sn" target="g""#),
        ]
        .concat(),
    );
    let shown = view(&document, "en");
    for id in ["away", "against"] {
        let node = shown.nodes.iter().find(|node| node.id == id).expect(id);
        assert_eq!(node.kind, NodeKind::Solution, "setup: {id}");
        assert!(node.away.is_some(), "setup: {id}");
    }
    let read: Vec<Read> = pairings(&document, &shown)
        .into_iter()
        .map(|pairing| {
            let claim = match pairing.claim {
                Target::Node(node) => node.id,
                other => panic!("{other:?}"),
            };
            (
                pairing.evidence.id,
                claim,
                pairing.counter,
                pairing.via.map(|via| via.id),
                pairing.away.map(|away| away.id),
            )
        })
        .collect();
    let row = |claim: &str, counter: bool, via: Option<&str>, away: Option<&str>| {
        (
            "sn".to_owned(),
            claim.to_owned(),
            counter,
            via.map(str::to_owned),
            away.map(str::to_owned),
        )
    };
    assert_eq!(
        read,
        [
            row("g", false, None, None),
            row("g1", false, Some("s"), Some("away")),
            row("g2", true, None, Some("against")),
        ]
    );
}

#[test]
fn mx20_af_reg_001_evidence_an_away_solution_supports_with_is_evidence_for_something() {
    // The CSE register pairs it with the away solution's claim; the problem
    // list does not call it evidence for nothing. An away solution with no
    // line makes nothing of it.
    let case = |line: &str| {
        modules(
            &[
                element("Claim", "g", ""),
                element(
                    "ArtifactReference",
                    "away",
                    r#" isCitation="true" citedElement="sn""#,
                ),
                line.to_owned(),
            ]
            .concat(),
            // Recorded as a Solution: no line in its own module places it.
            r#"<argumentElement xmi:type="sacm:ArtifactReference" xmi:id="sn"><name content="sn"/><taggedValue xmi:id="tv_sn"><key><value content="sacm.import.extensionType"/></key><content><value content="{http://acwg.org/3.0/gsn}Solution"/></content></taggedValue></argumentElement>"#,
        )
    };
    let for_nothing = |document: &Document| -> Vec<String> {
        let shown = view(document, "en");
        assert!(
            shown
                .nodes
                .iter()
                .any(|node| node.id == "away" && node.away.is_some()),
            "setup: an away solution"
        );
        evidence_problems(document, &shown)
            .into_iter()
            .filter(|finding| finding.rule == RegisterRule::EvidenceForNothing)
            .map(|finding| finding.element)
            .collect()
    };
    let supported = case(&element(
        "AssertedEvidence",
        "ev",
        r#" source="away" target="g""#,
    ));
    assert_eq!(pairings(&supported, &view(&supported, "en")).len(), 1);
    assert_eq!(for_nothing(&supported), Vec::<String>::new());
    assert_eq!(for_nothing(&case("")), ["sn"]);
}

#[test]
fn af_evid_001_an_away_solution_s_location_version_and_date_are_the_cited_one_s() {
    let mut document = sample();
    let before = written(&document);
    let shown = view(&document, "en");
    for id in AWAY {
        let place = Place {
            resource: None,
            new_package_name: "Evidence",
            new_package_language: None,
        };
        assert!(
            matches!(
                set_location(&mut document, &shown, id, place, "report.pdf", "en"),
                Err(LocationError::Refused(Refusal::NotEvidence))
            ),
            "{id}"
        );
        for field in [
            ArtifactField::Name,
            ArtifactField::Version,
            ArtifactField::Date,
        ] {
            let place = ArtifactPlace {
                artifact: None,
                new_package_name: "Evidence",
                new_package_language: None,
            };
            assert!(
                matches!(
                    set_artifact(&mut document, &shown, id, place, field, "1", Some("en")),
                    Err(LocationError::Refused(Refusal::NotEvidence))
                ),
                "{id} {field:?}"
            );
        }
        // Nor does it cite more: what it cites is the cited one's (W101).
        assert!(
            matches!(
                cite(&mut document, &shown, id, "BSn1"),
                Err(LocationError::Refused(Refusal::NotEvidence))
            ),
            "{id} cite"
        );
        // Nor stops citing: what it cites is the cited one's (W104).
        assert!(
            matches!(
                stop_citing(&mut document, &shown, id, "BSn1"),
                Err(LocationError::Refused(Refusal::NotEvidence))
            ),
            "{id} stop citing"
        );
        assert_eq!(written(&document), before, "{id}");
    }
    // The cited solution takes a location as any does.
    let place = Place {
        resource: None,
        new_package_name: "Evidence",
        new_package_language: None,
    };
    set_location(&mut document, &shown, "BSn1", place, "report.pdf", "en").expect("BSn1");
}

/// A claim's row as its identifier, its module and its pieces' away modules.
type Row<'a> = (&'a str, Option<&'a str>, Vec<Option<&'a str>>);

/// CA-2 and CA-4 (#1330): in a case with modules, a claim's row names the
/// module that draws it, which choosing the row shows; a piece cited through
/// two away solutions is two lines of that row, each marked as away.
#[test]
fn ca2_a_claim_of_a_modular_case_names_its_module_and_its_away_pieces() {
    let document = sample();
    let shown = view(&document, "en");
    let found = claims(&document, &shown, "en");
    let rows: Vec<Row<'_>> = found
        .iter()
        .map(|claim| {
            (
                claim.node.identifier.as_str(),
                claim.module_name.as_deref(),
                claim
                    .evidence
                    .iter()
                    .map(|piece| piece.away.as_ref().map(|away| away.module_name.as_str()))
                    .collect(),
            )
        })
        .collect();
    assert_eq!(
        rows,
        [
            (
                "G1",
                Some("Vehicle"),
                vec![Some("Braking"), Some("BrakingInterface")]
            ),
            ("BG1", Some("Braking"), vec![None]),
        ]
    );
    let modules: Vec<Option<&str>> = found.iter().map(|claim| claim.module.as_deref()).collect();
    assert_eq!(modules, [Some("pkg_vehicle"), Some("pkg_braking")]);
}
