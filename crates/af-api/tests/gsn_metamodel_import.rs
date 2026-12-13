//! Importing a GSN Metamodel file into a SACM 2.3 case (GSN Metamodel files
//! plan, GF-2; GM5, GM6): each Context, choice and away context decided by
//! the user, the GSN attributes carried by the mapping record's attribute
//! table, the case written as XMI that reads back strictly, and refused,
//! with nothing made, for a Strategy marked undeveloped (gap row 15), a GSN
//! attribute the table does not map, and anything the case would draw
//! otherwise than the file. The file open is never changed.

use af_api::Core;
use af_api::contract::{
    ImportClass, ImportDecided, ImportDecision, ImportQuestions, ImportRefusal, ImportResult,
    NodeKind, OpenResult, WriteResult,
};
use af_layout::Style;

fn testdata(path: &str) -> Vec<u8> {
    let path = format!("{}/../../testdata/{path}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"))
}

fn core() -> Core {
    let fonts = af_layout::Fonts::new(
        testdata("fonts/IBMPlexSans-Regular.ttf"),
        testdata("fonts/IBMPlexSans-SemiBold.ttf"),
        testdata("fonts/AFTestSansJP-Regular.ttf"),
        testdata("fonts/AFTestSansJP-SemiBold.ttf"),
        testdata("fonts/IBMPlexMono-Regular.ttf"),
    )
    .unwrap_or_else(|error| panic!("setup: {error:?}"));
    Core::new(fonts, Style::default(), "en")
}

fn opened_bytes(bytes: &[u8]) -> Core {
    let mut core = core();
    let opened = core.open(bytes);
    let OpenResult::Opened { read_only, .. } = opened else {
        panic!("not opened: {opened:?}");
    };
    assert_eq!(read_only.as_deref(), Some("AF-OPEN-005"));
    core
}

fn opened(path: &str) -> Core {
    opened_bytes(&testdata(path))
}

fn decided(pairs: &[(&str, ImportDecision)]) -> Vec<ImportDecided> {
    pairs
        .iter()
        .map(|(id, decision)| ImportDecided {
            id: (*id).to_owned(),
            decision: *decision,
        })
        .collect()
}

/// The decisions for `gsn-metamodel-import.xmi`, C1 as `c1`.
fn decisions(c1: ImportDecision) -> Vec<ImportDecided> {
    decided(&[
        ("C1", c1),
        ("C2", ImportDecision::Artifact),
        ("Ch1", ImportDecision::Choice),
        ("AC1", ImportDecision::AwayContext),
    ])
}

fn refusals(result: ImportResult) -> Vec<(String, String, Option<String>)> {
    match result {
        ImportResult::Refused { refusals } => refusals
            .into_iter()
            .map(
                |ImportRefusal {
                     code,
                     element,
                     detail,
                 }| (code, element, detail),
            )
            .collect(),
        ImportResult::Written { .. } => panic!("imported, where it should be refused"),
    }
}

fn written(result: ImportResult) -> String {
    match result {
        ImportResult::Written { xmi } => xmi,
        ImportResult::Refused { refusals } => panic!("refused: {refusals:?}"),
    }
}

/// The imported case, opened as a file: strictly, and editable.
fn reopened(xmi: &str) -> Core {
    let mut core = core();
    let opened = core.open(xmi.as_bytes());
    let OpenResult::Opened { read_only, .. } = opened else {
        panic!("the import does not open: {opened:?}");
    };
    assert_eq!(
        read_only, None,
        "the imported case is no GSN Metamodel file"
    );
    core
}

#[test]
fn the_questions_list_each_element_with_no_sacm_class() {
    let core = opened("sacm/gsn-metamodel-import.xmi");
    let ImportQuestions::Asked { refused, decide } = core.import_questions() else {
        panic!("no questions");
    };
    assert_eq!(refused, Vec::new());
    let listed: Vec<(&str, ImportClass, &[ImportDecision])> = decide
        .iter()
        .map(|item| (item.id.as_str(), item.class, item.offered.as_slice()))
        .collect();
    assert_eq!(
        listed,
        [
            ("Ch1", ImportClass::Choice, &[ImportDecision::Choice][..]),
            (
                "C1",
                ImportClass::Context,
                &[ImportDecision::Artifact, ImportDecision::Claim][..]
            ),
            (
                "AC1",
                ImportClass::AwayContext,
                &[ImportDecision::AwayContext][..]
            ),
            (
                "C2",
                ImportClass::Context,
                &[ImportDecision::Artifact, ImportDecision::Claim][..]
            ),
        ]
    );
    let c1 = decide.iter().find(|item| item.id == "C1").expect("C1");
    assert_eq!(
        c1.statement.as_deref(),
        Some("The vehicle's braking system.")
    );
    assert_eq!(c1.statement_language.as_deref(), Some("en"));
}

#[test]
fn a_file_with_each_decision_made_is_imported_whole() {
    let mut core = opened("sacm/gsn-metamodel-import.xmi");
    let before = core.diagram().expect("diagram");
    let xmi = written(core.import_gsn_metamodel(&decisions(ImportDecision::Artifact)));
    // The file open is not changed.
    assert_eq!(core.diagram().expect("diagram"), before);
    assert!(matches!(core.write(), WriteResult::Refused { code } if code == "AF-SAVE-013"));

    let imported = reopened(&xmi);
    let node = |id: &str| {
        imported
            .element(id)
            .unwrap_or_else(|| panic!("{id} is not drawn"))
    };
    for (id, kind) in [
        ("G1", NodeKind::Goal),
        ("S1", NodeKind::Strategy),
        ("G2", NodeKind::Goal),
        ("Ch1", NodeKind::Choice),
        ("A1", NodeKind::Assumption),
        ("J1", NodeKind::Justification),
        ("C1", NodeKind::Context),
        ("C2", NodeKind::Context),
        ("AC1", NodeKind::Context),
    ] {
        assert_eq!(node(id).kind, kind, "{id}");
    }
    assert!(node("G1").public);
    assert!(node("G2").undeveloped);
    assert!(node("G3").supported_by_contract);
    assert!(node("G5").uninstantiated);
    assert_eq!(
        node("G5").multiplicity,
        Some(af_api::contract::MultiplicityKind::Optional)
    );
    assert_eq!(node("Ch1").statement.as_deref(), Some("1 of 2"));
    // Every GSN class is gone: the file names no GSN namespace.
    assert!(!xmi.contains("scsc.acwg.gsn"), "{xmi}");
}

/// `gsn-metamodel-import.xmi` with `from` replaced by `to`.
fn variant(from: &str, to: &str) -> Vec<u8> {
    let text = String::from_utf8(testdata("sacm/gsn-metamodel-import.xmi")).expect("UTF-8");
    assert!(text.contains(from), "setup: {from}");
    text.replacen(from, to, 1).into_bytes()
}

#[test]
fn the_imported_case_reads_back_and_writes_as_it_was_written() {
    let core = opened("sacm/gsn-metamodel-import.xmi");
    let xmi = written(core.import_gsn_metamodel(&decisions(ImportDecision::Artifact)));
    let mut imported = reopened(&xmi);
    let WriteResult::Written { xmi: again, .. } = imported.write() else {
        panic!("the imported case does not write");
    };
    assert_eq!(again, xmi);
    // Nothing of the file is left preserved: it reads strictly with no
    // diagnostic of content kept.
    let read = sacm::xmi::read(
        xmi.as_bytes(),
        &sacm::xmi::ReadOptions::default().with_mode(sacm::xmi::Mode::Strict),
    )
    .expect("strict read");
    assert!(
        read.document()
            .elements()
            .all(|element| !element.has_preserved_content()),
        "{xmi}"
    );
}

#[test]
fn a_context_decided_as_a_claim_is_an_axiomatic_claim() {
    let core = opened("sacm/gsn-metamodel-import.xmi");
    let xmi = written(core.import_gsn_metamodel(&decisions(ImportDecision::Claim)));
    let imported = reopened(&xmi);
    let c1 = imported.element("C1").expect("C1 drawn");
    // R5: an axiomatic Claim is drawn as a Justification, its text kept.
    assert_eq!(c1.kind, NodeKind::Justification);
    assert_eq!(
        c1.statement.as_deref(),
        Some("The vehicle's braking system.")
    );
    let read =
        sacm::xmi::read(xmi.as_bytes(), &sacm::xmi::ReadOptions::default()).expect("strict read");
    let c1 = read.document().get("C1").expect("C1");
    assert_eq!(c1.kind(), sacm::model::ElementKind::Claim);
    assert_eq!(
        c1.assertion_declaration(),
        Some(sacm::model::AssertionDeclaration::Axiomatic)
    );
    // Its line keeps its id, from the Context to the Goal (SACM's way).
    let r10 = read.document().get("r10").expect("r10");
    assert_eq!(r10.kind(), sacm::model::ElementKind::AssertedContext);
    assert_eq!(
        r10.sources()
            .iter()
            .map(|id| id.as_str())
            .collect::<Vec<_>>(),
        ["C1"]
    );
    assert_eq!(r10.target().map(|id| id.as_str()), Some("G1"));
}

#[test]
fn a_choice_is_the_reasoning_of_one_inference_to_the_goal_above() {
    let core = opened("sacm/gsn-metamodel-import.xmi");
    let xmi = written(core.import_gsn_metamodel(&decisions(ImportDecision::Artifact)));
    let read =
        sacm::xmi::read(xmi.as_bytes(), &sacm::xmi::ReadOptions::default()).expect("strict read");
    let document = read.document();
    let r5 = document
        .get("r5")
        .expect("the line into the choice keeps its id");
    assert_eq!(r5.kind(), sacm::model::ElementKind::AssertedInference);
    assert_eq!(r5.reasoning().map(|id| id.as_str()), Some("Ch1"));
    assert_eq!(
        r5.sources()
            .iter()
            .map(|id| id.as_str())
            .collect::<Vec<_>>(),
        ["G5", "G6"]
    );
    assert_eq!(r5.target().map(|id| id.as_str()), Some("G4"));
    assert!(document.get("r6").is_none() && document.get("r7").is_none());
    // "1 of 2" writes its bound (W84).
    let ch1 = document.get("Ch1").expect("Ch1");
    let tags: Vec<(String, String)> = ch1
        .tagged_values()
        .map(|tag| {
            let text = |value: Option<&sacm::model::MultiLangString>| {
                value
                    .and_then(|value| value.values().first())
                    .and_then(|value| value.content())
                    .unwrap_or_default()
                    .to_owned()
            };
            (text(tag.key()), text(tag.content()))
        })
        .collect();
    assert_eq!(
        tags,
        [
            ("assuranceForge.gsn.role".to_owned(), "Choice".to_owned()),
            ("upperBound".to_owned(), "1".to_owned()),
        ]
    );
}

#[test]
fn a_strategy_is_folded_into_the_inference_above_it() {
    let core = opened("sacm/gsn-metamodel-import.xmi");
    let xmi = written(core.import_gsn_metamodel(&decisions(ImportDecision::Artifact)));
    let read =
        sacm::xmi::read(xmi.as_bytes(), &sacm::xmi::ReadOptions::default()).expect("strict read");
    let r1 = read.document().get("r1").expect("r1");
    assert_eq!(r1.reasoning().map(|id| id.as_str()), Some("S1"));
    assert_eq!(
        r1.sources()
            .iter()
            .map(|id| id.as_str())
            .collect::<Vec<_>>(),
        ["G2", "G3", "G4"]
    );
    let mut imported = reopened(&xmi);
    let problems = imported.problems().expect("problems");
    assert!(
        !problems
            .problems
            .iter()
            .any(|problem| problem.code == "AF-GSN-007"),
        "{problems:?}"
    );
}

#[test]
fn a_file_with_an_undeveloped_strategy_is_refused_naming_it() {
    let mut core = opened("sacm/gsn-metamodel-attributes.xmi");
    let before = core.diagram().expect("diagram");
    let ImportQuestions::Asked { refused, .. } = core.import_questions() else {
        panic!("no questions");
    };
    assert!(
        refused
            .iter()
            .any(|one| one.code == "AF-IMPORT-001" && one.element == "S2"),
        "{refused:?}"
    );
    let all = decided(&[
        ("C1", ImportDecision::Artifact),
        ("Ch1", ImportDecision::Choice),
        ("AC1", ImportDecision::AwayContext),
    ]);
    let found = refusals(core.import_gsn_metamodel(&all));
    assert!(
        found.contains(&("AF-IMPORT-001".to_owned(), "S2".to_owned(), None)),
        "{found:?}"
    );
    // Refused, the file open is as it was.
    assert_eq!(core.diagram().expect("diagram"), before);
}

#[test]
fn a_supported_by_to_a_solution_is_refused() {
    let core = opened("sacm/gsn-metamodel.xmi");
    let found = refusals(core.import_gsn_metamodel(&decided(&[("C1", ImportDecision::Artifact)])));
    assert_eq!(found, [("AF-IMPORT-005".to_owned(), "r4".to_owned(), None)]);
}

#[test]
fn an_attribute_the_table_does_not_map_is_refused() {
    // isPublic is not an Assumption's (v2.2 Figure 2).
    let core = opened_bytes(&variant(
        r#"xmi:id="A1" assertionDeclaration="asserted""#,
        r#"xmi:id="A1" assertionDeclaration="asserted" isPublic="true""#,
    ));
    let found = refusals(core.import_gsn_metamodel(&decisions(ImportDecision::Artifact)));
    assert_eq!(
        found,
        [(
            "AF-IMPORT-002".to_owned(),
            "A1".to_owned(),
            Some("isPublic".to_owned())
        )]
    );
    // Nor one that is no boolean.
    let core = opened_bytes(&variant(
        r#"undeveloped="true">
      <name content="G2"/>"#,
        r#"undeveloped="yes">
      <name content="G2"/>"#,
    ));
    let found = refusals(core.import_gsn_metamodel(&decisions(ImportDecision::Artifact)));
    assert_eq!(
        found,
        [(
            "AF-IMPORT-002".to_owned(),
            "G2".to_owned(),
            Some("undeveloped".to_owned())
        )]
    );
}

#[test]
fn content_of_a_context_the_import_does_not_carry_is_refused() {
    let core = opened_bytes(&variant(
        r#"<name content="C1"/>"#,
        r#"<name content="C1"/><note>Ask the brake supplier.</note>"#,
    ));
    let found = refusals(core.import_gsn_metamodel(&decisions(ImportDecision::Artifact)));
    assert_eq!(
        found,
        [(
            "AF-IMPORT-003".to_owned(),
            "C1".to_owned(),
            Some("note".to_owned())
        )]
    );
}

#[test]
fn each_element_with_no_sacm_class_must_be_decided() {
    let core = opened("sacm/gsn-metamodel-import.xmi");
    let found = refusals(core.import_gsn_metamodel(&decided(&[
        ("C1", ImportDecision::Artifact),
        // Not offered for a choice.
        ("Ch1", ImportDecision::Claim),
        ("AC1", ImportDecision::AwayContext),
    ])));
    assert_eq!(
        found,
        [
            ("AF-IMPORT-004".to_owned(), "Ch1".to_owned(), None),
            ("AF-IMPORT-004".to_owned(), "C2".to_owned(), None),
        ]
    );
}

#[test]
fn an_away_context_that_cites_nothing_is_refused() {
    let core = opened_bytes(&variant(r#" isCitation="true" citedElement="C2""#, ""));
    let found = refusals(core.import_gsn_metamodel(&decisions(ImportDecision::Artifact)));
    assert_eq!(
        found,
        [("AF-IMPORT-006".to_owned(), "AC1".to_owned(), None)]
    );
    // Nor one citing a Context made a Claim (MX7 cites an ArtifactReference).
    let core = opened("sacm/gsn-metamodel-import.xmi");
    let found = refusals(core.import_gsn_metamodel(&decided(&[
        ("C1", ImportDecision::Artifact),
        ("C2", ImportDecision::Claim),
        ("Ch1", ImportDecision::Choice),
        ("AC1", ImportDecision::AwayContext),
    ])));
    assert_eq!(
        found,
        [("AF-IMPORT-006".to_owned(), "AC1".to_owned(), None)]
    );
}

#[test]
fn what_the_case_would_draw_otherwise_is_refused() {
    // An away assumption that is no citation is drawn neutral (R1): made a
    // Claim, it would be drawn as a Goal.
    let core = opened_bytes(&variant(
        r#"<argumentElement xsi:type="gsn_:SupportedBy" xmi:id="r1""#,
        r#"<argumentElement xsi:type="gsn_:AwayAssumption" xmi:id="AA1" assertionDeclaration="asserted">
      <name content="AA1"/>
    </argumentElement>
    <argumentElement xsi:type="gsn_:InContextOf" xmi:id="r13" assertionDeclaration="asserted" source="G1" target="AA1">
      <name content="r13"/>
    </argumentElement>
    <argumentElement xsi:type="gsn_:SupportedBy" xmi:id="r1""#,
    ));
    let found = refusals(core.import_gsn_metamodel(&decisions(ImportDecision::Artifact)));
    assert_eq!(
        found,
        [("AF-IMPORT-006".to_owned(), "AA1".to_owned(), None)]
    );
}

#[test]
fn a_strategy_w39_does_not_fold_is_refused() {
    // S1 supports two Goals: there is no one inference to fold it into.
    let core = opened_bytes(&variant(
        r#"<argumentElement xsi:type="gsn_:InContextOf" xmi:id="r12""#,
        r#"<argumentElement xsi:type="gsn_:SupportedBy" xmi:id="r13" assertionDeclaration="asserted" source="G7" target="S1">
      <name content="r13"/>
    </argumentElement>
    <argumentElement xsi:type="gsn_:InContextOf" xmi:id="r12""#,
    ));
    let found = refusals(core.import_gsn_metamodel(&decisions(ImportDecision::Artifact)));
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(
        (found[0].0.as_str(), found[0].1.as_str()),
        ("AF-IMPORT-007", "S1")
    );
    assert!(
        found[0]
            .2
            .as_deref()
            .is_some_and(|code| code.starts_with("AF-EDIT-"))
    );
}

#[test]
fn only_a_gsn_metamodel_file_is_imported() {
    let mut core = core();
    assert_eq!(
        core.import_questions(),
        ImportQuestions::Refused {
            code: "AF-IMPORT-009".to_owned()
        }
    );
    let opened = core.open(&testdata("sacm/sacm_example_core_argument.sacm.xmi"));
    assert!(matches!(
        opened,
        OpenResult::Opened {
            read_only: None,
            ..
        }
    ));
    assert!(matches!(
        core.import_questions(),
        ImportQuestions::Refused { code } if code == "AF-IMPORT-009"
    ));
    let found = refusals(core.import_gsn_metamodel(&[]));
    assert_eq!(found, [("AF-IMPORT-009".to_owned(), String::new(), None)]);
}

#[test]
fn a_ball_on_the_line_into_a_choice_is_the_choices() {
    // G5-Q1: the choice's tag, and the choice abstract by it.
    let core = opened_bytes(&variant(
        r#"source="G4" target="Ch1">"#,
        r#"source="G4" target="Ch1" isMany="true">"#,
    ));
    let xmi = written(core.import_gsn_metamodel(&decisions(ImportDecision::Artifact)));
    let imported = reopened(&xmi);
    let ch1 = imported.element("Ch1").expect("Ch1 drawn");
    assert_eq!(ch1.kind, NodeKind::Choice);
    assert!(ch1.uninstantiated);
    assert_eq!(
        ch1.multiplicity,
        Some(af_api::contract::MultiplicityKind::Many)
    );
}

#[test]
fn a_context_with_no_id_is_refused() {
    // Nothing names it and it is not listed: discarded, it would go unseen.
    let core = opened_bytes(&variant(
        r#"<argumentElement xsi:type="gsn_:SupportedBy" xmi:id="r1""#,
        r#"<argumentElement xsi:type="gsn_:Context"><name content="C9"/></argumentElement>
    <argumentElement xsi:type="gsn_:SupportedBy" xmi:id="r1""#,
    ));
    let found = refusals(core.import_gsn_metamodel(&decisions(ImportDecision::Artifact)));
    assert_eq!(
        found,
        [(
            "AF-IMPORT-003".to_owned(),
            "m1".to_owned(),
            Some("argumentElement".to_owned())
        )]
    );
}

#[test]
fn a_context_of_an_away_context_is_refused_as_not_carried() {
    // A line between two elements with no SACM class: the Context is made
    // before the away context its line would end at.
    let core = opened_bytes(&variant(
        r#"<argumentElement xsi:type="gsn_:SupportedBy" xmi:id="r1""#,
        r#"<argumentElement xsi:type="gsn_:InContextOf" xmi:id="r13" assertionDeclaration="asserted" source="AC1" target="C1">
      <name content="r13"/>
    </argumentElement>
    <argumentElement xsi:type="gsn_:SupportedBy" xmi:id="r1""#,
    ));
    let found = refusals(core.import_gsn_metamodel(&decisions(ImportDecision::Artifact)));
    assert_eq!(
        found,
        [("AF-IMPORT-006".to_owned(), "r13".to_owned(), None)]
    );
}
