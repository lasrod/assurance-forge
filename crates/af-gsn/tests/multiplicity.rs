//! Multiplicity and optionality read (R18 and E13 of
//! `docs/standards/sacm-gsn-mapping.md`; G2 of
//! `docs/roadmap/pattern-multiplicity.md`).

use af_gsn::view::{Code, Multiplicity, MultiplicityKind, View, of_package, view};
use sacm::model::Document;
use sacm::xmi::{self, Mode, ReadOptions, WriteOptions};

fn read(bytes: &[u8]) -> Document {
    match xmi::read(bytes, &ReadOptions::default().with_mode(Mode::Strict)) {
        Ok(output) => {
            assert!(
                output.diagnostics().is_empty(),
                "setup: the strict read reported {:?}",
                output.diagnostics()
            );
            output.document().clone()
        }
        Err(error) => panic!("setup: a strict read refused the file: {error:?}"),
    }
}

fn sample(name: &str) -> Document {
    let path = format!("{}/../../testdata/sacm/{name}", env!("CARGO_MANIFEST_DIR"));
    let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"));
    read(&bytes)
}

fn written(document: &Document) -> Document {
    let bytes = xmi::write(document, &WriteOptions::default().with_mode(Mode::Strict))
        .unwrap_or_else(|error| panic!("{error:?}"));
    read(bytes.as_bytes())
}

fn many(label: Option<&str>) -> Option<Multiplicity> {
    Some(Multiplicity {
        kind: MultiplicityKind::Many,
        label: label.map(str::to_owned),
    })
}

fn optional() -> Option<Multiplicity> {
    Some(Multiplicity {
        kind: MultiplicityKind::Optional,
        label: None,
    })
}

/// Each edge that carries a ball, as (from, to, ball).
fn balls(view: &View) -> Vec<(&str, &str, Multiplicity)> {
    view.edges
        .iter()
        .filter_map(|edge| {
            edge.multiplicity
                .clone()
                .map(|ball| (edge.from.as_str(), edge.to.as_str(), ball))
        })
        .collect()
}

fn codes(view: &View) -> Vec<(&str, Code)> {
    view.findings
        .iter()
        .map(|finding| (finding.element.as_str(), finding.code))
        .collect()
}

#[test]
fn r18_the_99_command_pattern_draws_its_balls_and_labels() {
    let document = sample("pattern.sacm.xmi");
    // A file libSACM finds nothing wrong with: each constraint is on an
    // abstract element (SACM-ABS-001).
    assert!(
        sacm::validation::validate(&document).is_empty(),
        "{:?}",
        sacm::validation::validate(&document)
    );
    let drawn = view(&document, "en");
    let expected = vec![
        ("S1", "G2", many(Some("one per command (99)")).unwrap()),
        ("G2", "C2", many(Some("one per threat")).unwrap()),
        ("G2", "G4", optional().unwrap()),
        ("G3", "Sn1", many(None).unwrap()),
    ];
    let mut found = balls(&drawn);
    found.sort_by_key(|(from, to, _)| (*from, *to));
    let mut expected_sorted = expected.clone();
    expected_sorted.sort_by_key(|(from, to, _)| (*from, *to));
    assert_eq!(found, expected_sorted);
    // Nothing the view does not draw: the constraint that is not the label
    // is the element's own rule, kept and not drawn, as any constraint is.
    assert!(drawn.findings.is_empty(), "{:?}", drawn.findings);
    assert!(drawn.unplaced.is_empty(), "{:?}", drawn.unplaced);
    // The pattern elements carry the uninstantiated mark (R13).
    let marked: Vec<&str> = drawn
        .nodes
        .iter()
        .filter(|node| node.uninstantiated)
        .map(|node| node.id.as_str())
        .collect();
    assert_eq!(marked, ["G2", "C2", "G3", "G4", "Sn1"]);

    // The label in the language shown (T3).
    let japanese = view(&document, "ja");
    assert!(balls(&japanese).contains(&(
        "S1",
        "G2",
        many(Some("コマンドごとに 1 つ (99)")).unwrap()
    )));
}

#[test]
fn r18_a_written_and_read_pattern_keeps_its_balls() {
    let document = sample("pattern.sacm.xmi");
    let again = written(&document);
    assert_eq!(view(&again, "en"), view(&document, "en"));
    let again = sample("multiplicity.sacm.xmi");
    assert_eq!(
        view(&written(&again), "en"),
        view(&again, "en"),
        "what is not drawn is kept as it was"
    );
}

#[test]
fn r18_another_tools_file_draws_only_what_is_recorded() {
    let document = sample("multiplicity.sacm.xmi");
    let drawn = view(&document, "en");
    let mut found = balls(&drawn);
    found.sort_by_key(|(from, to, _)| (*from, *to));
    let mut expected = vec![
        ("G1", "Many", many(Some("one per hazard")).unwrap()),
        // No tag names its constraint as the label: no label is guessed
        // from it.
        ("G1", "Unlabelled", many(None).unwrap()),
        ("G1", "Optional", optional().unwrap()),
        ("G1", "Twice", many(None).unwrap()),
        // Not uninstantiated: drawn as the file says (a GSN check's, PT12).
        ("G1", "Concrete", many(None).unwrap()),
        ("G1", "Context", many(None).unwrap()),
        // AF-VIEW-018: the ball is drawn, the label is not.
        ("G1", "TwoLabels", many(None).unwrap()),
        ("G1", "OptionalLabelled", optional().unwrap()),
        ("G1", "Elsewhere", many(None).unwrap()),
        ("G1", "Blank", many(None).unwrap()),
    ];
    expected.sort_by_key(|(from, to, _)| (*from, *to));
    assert_eq!(found, expected);

    let mut codes = codes(&drawn);
    codes.retain(|(_, code)| {
        matches!(
            code,
            Code::MultiplicityNotDrawn
                | Code::MultiplicityAmbiguous
                | Code::MultiplicityLabelNotDrawn
        )
    });
    assert_eq!(
        codes,
        [
            ("Unknown", Code::MultiplicityNotDrawn),
            // No ball, so its label is not drawn either.
            ("Unknown", Code::MultiplicityLabelNotDrawn),
            ("Disagree", Code::MultiplicityNotDrawn),
            ("Alone", Code::MultiplicityNotDrawn),
            ("Cited", Code::MultiplicityNotDrawn),
            ("Shared", Code::MultiplicityAmbiguous),
            ("TwoLabels", Code::MultiplicityLabelNotDrawn),
            ("OptionalLabelled", Code::MultiplicityLabelNotDrawn),
            ("Elsewhere", Code::MultiplicityLabelNotDrawn),
            ("NoBall", Code::MultiplicityLabelNotDrawn),
            // A constraint with no text is no label.
            ("Blank", Code::MultiplicityLabelNotDrawn),
            // Not "Confidence": an assurance claim point's description
            // (R17) has its own code, and no line to decorate.
            ("I8", Code::MultiplicityNotDrawn),
        ]
    );
    assert!(
        drawn
            .unplaced
            .iter()
            .any(|unplaced| unplaced.id == "Confidence" && unplaced.code == Code::AcpDescription),
        "setup: Confidence is an assurance claim point's description: {:?}",
        drawn.unplaced
    );
    // The codes name no end.
    assert!(
        drawn
            .findings
            .iter()
            .filter(|finding| finding.code >= Code::MultiplicityNotDrawn)
            .all(|finding| finding.end.is_none())
    );
    // No line into an element the view could not decorate carries a ball.
    for id in ["Unknown", "Disagree", "Shared", "Cited", "NoBall"] {
        assert!(
            drawn
                .edges
                .iter()
                .filter(|edge| edge.to == id)
                .all(|edge| edge.multiplicity.is_none()),
            "{id}"
        );
    }
}

#[test]
fn r18_a_packages_diagram_keeps_the_ball_on_its_line() {
    let document = sample("pattern.sacm.xmi");
    let whole = view(&document, "en");
    let package = of_package(&document, &whole, "argpkg_pattern")
        .unwrap_or_else(|| panic!("setup: no package view"));
    assert_eq!(balls(&package), balls(&whole));
}

#[test]
fn the_multiplicity_codes_are_numbered_as_the_mapping_record_says() {
    assert_eq!(Code::MultiplicityNotDrawn.as_str(), "AF-VIEW-016");
    assert_eq!(Code::MultiplicityAmbiguous.as_str(), "AF-VIEW-017");
    assert_eq!(Code::MultiplicityLabelNotDrawn.as_str(), "AF-VIEW-018");
    let record = include_str!("../../../docs/standards/sacm-gsn-mapping.md");
    for code in Code::ALL {
        assert!(
            record.contains(&format!("| {} |", code.as_str())),
            "{} is not in the mapping record's table of codes",
            code.as_str()
        );
    }
}
