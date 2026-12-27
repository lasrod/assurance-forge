//! Importing a GSN Metamodel file into a SACM 2.3 case (GSN Metamodel files
//! plan, GF-2; GM5, GM6): each Context as W5, choice as PT10 and away
//! context as MX7, a Solution's support as E3 (decided by the maintainer on
//! 13 December 2026), the GSN attributes carried by the mapping record's
//! attribute table, the case written as XMI that reads back strictly, and refused,
//! with nothing made, for a GSN attribute the table does not map, and anything the case would draw
//! otherwise than the file. The file open is never changed.

use af_api::Core;
use af_api::contract::{
    EditResult, ImportClass, ImportQuestions, ImportRefusal, ImportResult, NodeKind, OpenResult,
    WriteResult,
};
use af_layout::Style;
use sacm::model::ReferenceEnd;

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
fn the_questions_list_each_choice_and_away_context() {
    let core = opened("sacm/gsn-metamodel-import.xmi");
    let ImportQuestions::Asked { refused, listed } = core.import_questions() else {
        panic!("no questions");
    };
    assert_eq!(refused, Vec::new());
    // Contexts are each carried as W5 writes one, and not listed.
    let shown: Vec<(&str, ImportClass, Option<&str>)> = listed
        .iter()
        .map(|item| (item.id.as_str(), item.class, item.cites.as_deref()))
        .collect();
    assert_eq!(
        shown,
        [
            ("Ch1", ImportClass::Choice, None),
            ("AC1", ImportClass::AwayContext, Some("C2")),
        ]
    );
    let ac1 = &listed[1];
    assert_eq!(ac1.statement.as_deref(), Some("The road conditions."));
    assert_eq!(ac1.statement_language.as_deref(), Some("en"));
}

#[test]
fn a_file_with_each_decision_made_is_imported_whole() {
    let mut core = opened("sacm/gsn-metamodel-import.xmi");
    let before = core.diagram().expect("diagram");
    let xmi = written(core.import_gsn_metamodel());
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
    // The away context cites the Context the file's did (R25), in the case
    // as in the diagram.
    assert_eq!(
        node("AC1").away.map(|away| away.cites),
        Some("C2".to_owned())
    );
    let citing = &xmi[xmi.find(r#"xmi:id="AC1""#).expect("AC1")..];
    let citing = &citing[..citing.find('>').expect("AC1 ends")];
    assert!(citing.contains(r#"isCitation="true""#), "{citing}");
    assert!(citing.contains(r#"citedElement="C2""#), "{citing}");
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
    let xmi = written(core.import_gsn_metamodel());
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
fn a_choice_is_the_reasoning_of_one_inference_to_the_goal_above() {
    let core = opened("sacm/gsn-metamodel-import.xmi");
    let xmi = written(core.import_gsn_metamodel());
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
    let xmi = written(core.import_gsn_metamodel());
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
fn an_undeveloped_strategy_is_imported_with_its_mark() {
    // R39: the attribute becomes the tag, and the Strategy, with nothing
    // below it, holds the place of its first Goal (W39, #1636).
    let core = opened_bytes(&variant(
        "</argumentPackage>",
        r#"<argumentElement xsi:type="gsn_:Strategy" xmi:id="S90" undeveloped="true"><name content="S90"/></argumentElement>
    <argumentElement xsi:type="gsn_:SupportedBy" xmi:id="r90" assertionDeclaration="asserted" source="G1" target="S90"><name content="r90"/></argumentElement>
  </argumentPackage>"#,
    ));
    let xmi = written(core.import_gsn_metamodel());
    assert!(xmi.contains("assuranceForge.gsn.undeveloped"));
    let mut imported = reopened(&xmi);
    let strategy = imported.element("S90").expect("S90 drawn");
    assert_eq!(strategy.kind, NodeKind::Strategy);
    assert!(strategy.undeveloped);
    assert_eq!(strategy.undeveloped_refusal, None);
    let revision = imported.revision();
    let cleared = imported.set_undeveloped("S90", false, revision);
    assert!(matches!(cleared, EditResult::Applied { .. }), "{cleared:?}");
    assert!(!imported.element("S90").expect("S90 drawn").undeveloped);
}

#[test]
fn a_supported_by_to_a_solution_is_asserted_evidence() {
    // E3, as the editor writes a Solution under a Goal (decided by the
    // maintainer on 13 December 2026).
    let core = opened("sacm/gsn-metamodel.xmi");
    let xmi = written(core.import_gsn_metamodel());
    let read =
        sacm::xmi::read(xmi.as_bytes(), &sacm::xmi::ReadOptions::default()).expect("strict read");
    let r4 = read.document().get("r4").expect("r4 keeps its id");
    assert_eq!(r4.kind(), sacm::model::ElementKind::AssertedEvidence);
    assert_eq!(
        r4.sources()
            .iter()
            .map(|id| id.as_str())
            .collect::<Vec<_>>(),
        ["Sn1"]
    );
    assert_eq!(r4.target().map(|id| id.as_str()), Some("G3"));
    assert_eq!(r4.name().and_then(|name| name.content()), Some("r4"));
    let mut imported = reopened(&xmi);
    assert_eq!(
        imported.element("Sn1").expect("Sn1 drawn").kind,
        NodeKind::Solution
    );
    assert_eq!(
        imported.element("C1").expect("C1 drawn").kind,
        NodeKind::Context
    );
    let WriteResult::Written { xmi: again, .. } = imported.write() else {
        panic!("the imported case does not write");
    };
    assert_eq!(again, xmi);
}

#[test]
fn an_attribute_the_table_does_not_map_is_refused() {
    // isPublic is not an Assumption's (v2.2 Figure 2).
    let core = opened_bytes(&variant(
        r#"xmi:id="A1" assertionDeclaration="asserted""#,
        r#"xmi:id="A1" assertionDeclaration="asserted" isPublic="true""#,
    ));
    let found = refusals(core.import_gsn_metamodel());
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
    let found = refusals(core.import_gsn_metamodel());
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
    let found = refusals(core.import_gsn_metamodel());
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
fn a_second_name_the_import_would_not_carry_is_refused() {
    // A Context, a choice and an away context are each kept whole, so what
    // SACM allows once (its name) may stand there twice.
    for id in ["C1", "Ch1", "AC1"] {
        let core = opened_bytes(&variant(
            &format!(r#"<name content="{id}"/>"#),
            &format!(r#"<name content="{id}"/><name content="Another"/>"#),
        ));
        assert_eq!(
            refusals(core.import_gsn_metamodel()),
            [(
                "AF-IMPORT-003".to_owned(),
                id.to_owned(),
                Some("name".to_owned())
            )],
            "{id}"
        );
    }
}

#[test]
fn an_away_context_that_cites_nothing_is_refused() {
    let core = opened_bytes(&variant(r#" isCitation="true" citedElement="C2""#, ""));
    let found = refusals(core.import_gsn_metamodel());
    assert_eq!(
        found,
        [("AF-IMPORT-004".to_owned(), "AC1".to_owned(), None)]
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
    let found = refusals(core.import_gsn_metamodel());
    assert_eq!(
        found,
        [("AF-IMPORT-004".to_owned(), "AA1".to_owned(), None)]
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
    let found = refusals(core.import_gsn_metamodel());
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(
        (found[0].0.as_str(), found[0].1.as_str()),
        ("AF-IMPORT-005", "S1")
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
            code: "AF-IMPORT-007".to_owned()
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
        ImportQuestions::Refused { code } if code == "AF-IMPORT-007"
    ));
    let found = refusals(core.import_gsn_metamodel());
    assert_eq!(found, [("AF-IMPORT-007".to_owned(), String::new(), None)]);
}

#[test]
fn a_ball_on_the_line_into_a_choice_is_the_choices() {
    // G5-Q1: the choice's tag, and the choice abstract by it.
    let core = opened_bytes(&variant(
        r#"source="G4" target="Ch1">"#,
        r#"source="G4" target="Ch1" isMany="true">"#,
    ));
    let xmi = written(core.import_gsn_metamodel());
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
    let found = refusals(core.import_gsn_metamodel());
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
    let found = refusals(core.import_gsn_metamodel());
    assert_eq!(
        found,
        [("AF-IMPORT-004".to_owned(), "r13".to_owned(), None)]
    );
}

#[test]
fn a_ball_on_a_line_left_as_read_is_refused() {
    // A line to an element the file lacks is left in GSN's direction: its
    // source is the conclusion, and the ball is on no premise it could name.
    let core = opened_bytes(&variant(
        r#"<argumentElement xsi:type="gsn_:SupportedBy" xmi:id="r1""#,
        r#"<argumentElement xsi:type="gsn_:SupportedBy" xmi:id="r13" assertionDeclaration="asserted" source="G2" target="G99" isMany="true">
      <name content="r13"/>
    </argumentElement>
    <argumentElement xsi:type="gsn_:SupportedBy" xmi:id="r1""#,
    ));
    let found = refusals(core.import_gsn_metamodel());
    assert_eq!(
        found,
        [("AF-IMPORT-004".to_owned(), "r13".to_owned(), None)]
    );
}

#[test]
fn a_line_left_as_read_is_refused_with_no_ball_too() {
    // Left in GSN's direction, the case would say it the other way round:
    // that G2 is a premise. No diagram draws it, so nothing else would say so.
    let core = opened_bytes(&variant(
        r#"<argumentElement xsi:type="gsn_:SupportedBy" xmi:id="r1""#,
        r#"<argumentElement xsi:type="gsn_:SupportedBy" xmi:id="r13" assertionDeclaration="asserted" source="G2" target="G99">
      <name content="r13"/>
    </argumentElement>
    <argumentElement xsi:type="gsn_:SupportedBy" xmi:id="r1""#,
    ));
    let found = refusals(core.import_gsn_metamodel());
    assert_eq!(
        found,
        [("AF-IMPORT-004".to_owned(), "r13".to_owned(), None)]
    );
}

#[test]
fn a_line_made_again_that_holds_more_than_its_name_is_refused() {
    // The line to a Context and the one to a Solution are made again, as a
    // relationship of another class: what it holds besides its ends and its
    // name, such as the claim of its assurance claim point, would be lost.
    for more in [
        r#"metaClaim="G7""#,
        r#"gid="context-line""#,
        r#"xmi:uuid="u-10""#,
    ] {
        let core = opened_bytes(&variant(
            r#"xmi:id="r10" assertionDeclaration="asserted""#,
            &format!(r#"xmi:id="r10" assertionDeclaration="asserted" {more}"#),
        ));
        assert_eq!(
            refusals(core.import_gsn_metamodel()),
            [("AF-IMPORT-004".to_owned(), "r10".to_owned(), None)],
            "{more}"
        );
    }
    let solution = String::from_utf8(testdata("sacm/gsn-metamodel.xmi")).expect("UTF-8");
    let line = r#"xmi:id="r4" assertionDeclaration="asserted""#;
    assert!(solution.contains(line), "setup");
    let core = opened_bytes(
        solution
            .replacen(line, &format!(r#"{line} metaClaim="G2""#), 1)
            .as_bytes(),
    );
    let found = refusals(core.import_gsn_metamodel());
    assert!(
        found.contains(&("AF-IMPORT-004".to_owned(), "r4".to_owned(), None)),
        "{found:?}"
    );
}

/// A refused import's codes, each with its element and detail.
fn said(result: ImportResult) -> String {
    refusals(result)
        .into_iter()
        .map(|(code, element, detail)| match detail {
            Some(detail) => format!("{code} {element} {detail}"),
            None => format!("{code} {element}"),
        })
        .collect::<Vec<_>>()
        .join(", ")
}

/// The imported case as libSACM reads it.
fn document(xmi: &str) -> sacm::model::Document {
    sacm::xmi::read(xmi.as_bytes(), &sacm::xmi::ReadOptions::default())
        .unwrap_or_else(|error| panic!("the import does not read: {error:?}"))
        .into_document()
}

#[test]
fn no_line_loses_its_confidence_claim() {
    // On each line of the file: imported with it, on that line alone, or
    // refused, naming the line or the Strategy it joins.
    let mut found = Vec::new();
    for number in 1..=12 {
        let id = format!("r{number}");
        let line = format!(r#"xmi:id="{id}" assertionDeclaration="asserted""#);
        let core = opened_bytes(&variant(&line, &format!(r#"{line} metaClaim="G7""#)));
        found.push(match core.import_gsn_metamodel() {
            ImportResult::Written { xmi } => {
                let made = document(&xmi);
                let claimed: Vec<&str> = made
                    .elements()
                    .filter(|element| !element.meta_claims().is_empty())
                    .map(|element| {
                        let claims: Vec<&str> =
                            element.meta_claims().iter().map(|id| id.as_str()).collect();
                        assert_eq!(claims, ["G7"], "{id}");
                        element.id().as_str()
                    })
                    .collect();
                format!("{id}: on {}", claimed.join(" "))
            }
            refused @ ImportResult::Refused { .. } => {
                format!("{id}: refused, {}", said(refused))
            }
        });
    }
    assert_eq!(
        found,
        [
            "r1: refused, AF-IMPORT-005 S1 AF-EDIT-015",
            "r2: refused, AF-IMPORT-005 S1 AF-EDIT-015",
            "r3: refused, AF-IMPORT-005 S1 AF-EDIT-015",
            "r4: refused, AF-IMPORT-005 S1 AF-EDIT-015",
            "r5: refused, AF-IMPORT-004 r5",
            "r6: refused, AF-IMPORT-004 r6",
            "r7: refused, AF-IMPORT-004 r7",
            "r8: on r8",
            "r9: on r9",
            "r10: refused, AF-IMPORT-004 r10",
            "r11: refused, AF-IMPORT-004 r11",
            "r12: refused, AF-IMPORT-004 r12",
        ]
    );
}

#[test]
fn content_of_another_namespace_is_not_read_as_sacms() {
    // A name or a description of another tool's is not this Context's.
    for (from, to, named) in [
        (
            r#"<name content="C1"/>"#,
            r#"<name content="C1"/><vendor:description xmlns:vendor="urn:vendor"><content><value content="Internal note"/></content></vendor:description>"#,
            "description",
        ),
        (
            r#"<name content="C1"/>"#,
            r#"<vendor:name xmlns:vendor="urn:vendor" content="C1"/>"#,
            "name",
        ),
        (
            r#"<description><content><value lang="en" content="The vehicle's braking system."/></content></description>"#,
            r#"<description><vendor:content xmlns:vendor="urn:vendor"><value content="Internal note"/></vendor:content></description>"#,
            "description",
        ),
        (
            r#"<value lang="en" content="The vehicle's braking system."/>"#,
            r#"<vendor:value xmlns:vendor="urn:vendor" content="Internal note"/>"#,
            "description",
        ),
    ] {
        let core = opened_bytes(&variant(from, to));
        assert_eq!(
            refusals(core.import_gsn_metamodel()),
            [(
                "AF-IMPORT-003".to_owned(),
                "C1".to_owned(),
                Some(named.to_owned())
            )],
            "{to}"
        );
    }
}

#[test]
fn a_descriptions_id_is_kept() {
    let core = opened_bytes(&variant(
        r#"<description><content><value lang="en" content="The vehicle's braking system."/>"#,
        r#"<description xmi:id="supplier_review_427"><content><value lang="en" content="The vehicle's braking system."/>"#,
    ));
    let xmi = written(core.import_gsn_metamodel());
    let made = document(&xmi);
    let descriptions: Vec<(&str, Vec<&str>)> = made
        .get("C1")
        .expect("the Context")
        .descriptions()
        .map(|description| {
            let texts = description
                .content()
                .into_iter()
                .flat_map(|texts| texts.iter())
                .map(|text| text.content().unwrap_or_default());
            (description.id().as_str(), texts.collect())
        })
        .collect();
    assert_eq!(
        descriptions,
        [("supplier_review_427", vec!["The vehicle's braking system."])]
    );
    assert_eq!(
        reopened(&xmi)
            .element("C1")
            .and_then(|context| context.statement)
            .as_deref(),
        Some("The vehicle's braking system.")
    );
}

/// GF-2: the case is offered as `<stem>.sacm`, never the file's own name.
#[test]
fn the_case_is_offered_a_name_of_its_own() {
    use af_api::gsn_metamodel::import_name;
    assert_eq!(import_name("argument.xmi"), "argument.sacm");
    assert_eq!(import_name("argument.gsn.xmi"), "argument.gsn.sacm");
    assert_eq!(import_name("argument"), "argument.sacm");
    assert_eq!(import_name("argument.sacm"), "argument-imported.sacm");
    assert_eq!(import_name("Argument.SACM"), "Argument-imported.sacm");
    assert_eq!(import_name(".xmi"), ".xmi.sacm");
}

#[test]
fn no_line_loses_what_it_names_in_another_file() {
    // Each end of each line names an element of another file instead: the
    // imported case names it too, or the import is refused.
    let file = String::from_utf8(testdata("sacm/gsn-metamodel-import.xmi")).expect("UTF-8");
    let mut found = Vec::new();
    for number in 1..=12 {
        for end in ["source", "target"] {
            let id = format!("r{number}");
            let start = file.find(&format!(r#"xmi:id="{id}""#)).expect("the line");
            let (before, line) = file.split_at(start);
            let at = line.find(&format!(" {end}=\"")).expect("the end");
            let value = line[at + end.len() + 3..].find('"').expect("closed");
            let mut line = line.to_owned();
            line.replace_range(at..at + end.len() + 3 + value + 1, "");
            let name = format!(r#"<name content="{id}"/>"#);
            assert!(line.contains(&name), "setup: {id}");
            let line = line.replacen(&name, &format!(r#"{name}<{end} href="a%3Ab.xmi#G9"/>"#), 1);
            let core = opened_bytes(format!("{before}{line}").as_bytes());
            found.push(match core.import_gsn_metamodel() {
                ImportResult::Written { xmi } => {
                    let made = document(&xmi);
                    let mut named = Vec::new();
                    for element in made.elements() {
                        for at in [
                            ReferenceEnd::Source,
                            ReferenceEnd::Target,
                            ReferenceEnd::Reasoning,
                            ReferenceEnd::MetaClaim,
                        ] {
                            for href in element.hrefs(at) {
                                assert_eq!(href.as_str(), "a%3Ab.xmi#G9", "{id}");
                                named.push(format!("{} {at:?}", element.id().as_str()));
                            }
                        }
                    }
                    format!("{id} {end}: {}", named.join(" "))
                }
                refused @ ImportResult::Refused { .. } => {
                    format!("{id} {end}: refused, {}", said(refused))
                }
            });
        }
    }
    assert_eq!(
        found,
        [
            "r1 source: refused, AF-IMPORT-005 S1 AF-EDIT-041",
            "r1 target: refused, AF-IMPORT-005 S1 AF-EDIT-041",
            "r2 source: r2 Target",
            "r2 target: refused, AF-IMPORT-005 S1 AF-EDIT-015",
            "r3 source: r3 Target",
            "r3 target: refused, AF-IMPORT-005 S1 AF-EDIT-015",
            "r4 source: r4 Target",
            "r4 target: refused, AF-IMPORT-005 S1 AF-EDIT-015",
            "r5 source: refused, AF-IMPORT-004 r5",
            "r5 target: refused, AF-IMPORT-004 Ch1",
            "r6 source: r6 Target",
            "r6 target: refused, AF-IMPORT-004 r6",
            "r7 source: r7 Target",
            "r7 target: refused, AF-IMPORT-004 r7",
            "r8 source: r8 Target",
            "r8 target: r8 Source",
            "r9 source: r9 Target",
            "r9 target: r9 Source",
            "r10 source: refused, AF-IMPORT-004 r10",
            "r10 target: refused, AF-IMPORT-004 C1",
            "r11 source: refused, AF-IMPORT-004 r11",
            "r11 target: r11 Source",
            "r12 source: refused, AF-IMPORT-004 r12",
            "r12 target: refused, AF-IMPORT-004 AC1, AF-IMPORT-004 C2",
        ]
    );
}

#[test]
fn a_strategys_line_to_another_file_is_refused_not_folded() {
    let core = opened_bytes(&variant(
        r#"assertionDeclaration="asserted" source="S1" target="G2">
      <name content="r2"/>"#,
        r#"assertionDeclaration="asserted" source="S1">
      <name content="r2"/>
      <target href="a%3Ab.xmi#G9"/>"#,
    ));
    assert_eq!(
        refusals(core.import_gsn_metamodel()),
        [(
            "AF-IMPORT-005".to_owned(),
            "S1".to_owned(),
            Some("AF-EDIT-015".to_owned())
        )]
    );
}
