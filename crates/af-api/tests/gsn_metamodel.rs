//! GSN Metamodel files, opened read-only (GSN Metamodel files plan, GF-1;
//! GM2 to GM4): `testdata/sacm/gsn-metamodel.xmi`, written by hand from the
//! GSN Metamodel Specification v2.2, is read with the GSN classes declared,
//! drawn as the classes say with SupportedBy and InContextOf the right way
//! round, and never changed or saved: every edit is refused with
//! AF-EDIT-126, Save with AF-SAVE-013, an agent's proposal with AF-EDIT-126.

use af_api::contract::{EdgeKind, EditResult, NodeKind, OpenResult, TextField, WriteResult};
use af_api::{AgentContext, Core};
use af_layout::Style;

fn testdata(path: &str) -> Vec<u8> {
    let path = format!("{}/../../testdata/{path}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"))
}

fn opened() -> Core {
    opened_from("sacm/gsn-metamodel.xmi")
}

fn opened_from(path: &str) -> Core {
    let fonts = af_layout::Fonts::new(
        testdata("fonts/IBMPlexSans-Regular.ttf"),
        testdata("fonts/IBMPlexSans-SemiBold.ttf"),
        testdata("fonts/AFTestSansJP-Regular.ttf"),
        testdata("fonts/AFTestSansJP-SemiBold.ttf"),
        testdata("fonts/IBMPlexMono-Regular.ttf"),
    )
    .unwrap_or_else(|error| panic!("setup: {error:?}"));
    let mut core = Core::new(fonts, Style::default(), "en");
    let opened = core.open(&testdata(path));
    let OpenResult::Opened { read_only, .. } = opened else {
        panic!("not opened: {opened:?}");
    };
    assert_eq!(read_only.as_deref(), Some("AF-OPEN-005"));
    core
}

#[test]
fn a_gsn_metamodel_file_is_drawn_as_its_classes_say() {
    let mut core = opened();
    let kind = |id: &str| core.element(id).map(|details| details.kind);
    // R1 extended (GM3): the class, whatever the declaration v2.2 pins to
    // `asserted` says: A1 is an Assumption, J1 a Justification.
    assert_eq!(kind("G1"), Some(NodeKind::Goal));
    assert_eq!(kind("S1"), Some(NodeKind::Strategy));
    assert_eq!(kind("G2"), Some(NodeKind::Goal));
    assert_eq!(kind("Sn1"), Some(NodeKind::Solution));
    assert_eq!(kind("A1"), Some(NodeKind::Assumption));
    assert_eq!(kind("J1"), Some(NodeKind::Justification));
    for id in ["G1", "S1", "Sn1", "A1", "J1"] {
        let codes = core
            .element(id)
            .map(|details| details.codes)
            .unwrap_or_default();
        assert!(codes.is_empty(), "{id}: {codes:?}");
    }
    // GM3: the GSN attributes, read by value: G2 is undeveloped, S1
    // uninstantiated (v2.2 Figure 2; the attribute table, R3 and R13).
    let g2 = core.element("G2").expect("G2 is drawn");
    assert!(g2.undeveloped && !g2.uninstantiated);
    let s1 = core.element("S1").expect("S1 is drawn");
    assert!(s1.uninstantiated && !s1.undeveloped);
    for id in ["G1", "G3", "Sn1", "A1", "J1"] {
        let details = core.element(id).expect("drawn");
        assert!(!details.undeveloped && !details.uninstantiated, "{id}");
    }
    // GM3: C1, a Context, which has no SACM class, is drawn neutral with
    // its text and its code, and its line from G1 in context.
    let c1 = core.element("C1").expect("C1 is drawn");
    assert_eq!(c1.kind, NodeKind::Neutral);
    assert_eq!(
        c1.statement.as_deref(),
        Some("The vehicle's braking system.")
    );
    let codes: Vec<&str> = c1.codes.iter().map(|code| code.code.as_str()).collect();
    assert_eq!(codes, ["AF-VIEW-028"]);
    assert_eq!(
        edges_of(&mut core, "r7"),
        [("G1".to_owned(), "C1".to_owned(), "InContextOf".to_owned())]
    );
    let r7 = core.relationship("r7").expect("r7 is drawn");
    assert_eq!(r7.target.map(|end| end.id).as_deref(), Some("G1"));
    assert_eq!(
        r7.sources
            .iter()
            .map(|end| end.id.as_str())
            .collect::<Vec<_>>(),
        ["C1"]
    );
    assert!(r7.codes.is_empty(), "{:?}", r7.codes);
    // SupportedBy and InContextOf run from the conclusion to the premise in
    // GSN, and are drawn so: G1 is the top, S1 under it, G2 and G3 under S1.
    let outline = core.outline().unwrap_or_else(|| panic!("outline"));
    let rows: Vec<(&str, u32)> = outline
        .rows
        .iter()
        .map(|row| (row.id.as_str(), row.level))
        .collect();
    assert_eq!(
        rows,
        [
            ("G1", 1),
            ("A1", 2),
            ("C1", 2),
            ("S1", 2),
            ("J1", 3),
            ("G2", 3),
            ("G3", 3),
            ("Sn1", 4),
        ]
    );
    let edge = |id: &str| core.relationship(id).map(|details| details.kind);
    assert_eq!(edge("r1"), Some(EdgeKind::SupportedBy));
    assert_eq!(edge("r5"), Some(EdgeKind::InContextOf));
}

#[test]
fn a_gsn_metamodel_file_is_never_changed_or_saved() {
    let mut core = opened();
    let revision = core.history().revision;
    assert_eq!(core.history().read_only.as_deref(), Some("AF-OPEN-005"));
    let refused = |result: EditResult| matches!(result, EditResult::Refused { ref code } if code == "AF-EDIT-126");
    assert!(refused(core.set_text(
        "G1",
        TextField::Statement,
        "Changed."
    )));
    assert!(refused(core.add(
        Some("G1"),
        af_api::contract::ElementKind::Goal,
        revision
    )));
    assert!(refused(core.remove("G3", revision)));
    // A further description is neither added, edited nor removed (#1364).
    assert!(refused(core.add_description("G3", "More.", "en")));
    assert!(refused(
        core.set_description_text("G3", "D1", "More.", "en")
    ));
    assert!(refused(core.remove_description("G3", "D1")));
    assert!(refused(core.set_undeveloped("G3", true, revision)));
    let case = core.packages()[0].id.clone();
    assert!(refused(core.set_case_name(&case, "Named", None, revision)));
    // Nor is a glossary added or renamed (#1602).
    assert!(refused(core.add_glossary("Terms", None)));
    assert!(refused(core.set_glossary_name("tp", "Terms", None)));
    assert!(refused(core.start_proposal(None, None, 1.0)));
    assert!(refused(core.undo()));
    // The details panel offers no edit: each refusal names the same code.
    let details = core.element("G3").expect("G3 is drawn");
    for refusal in [
        &details.edit_refusal,
        &details.undeveloped_refusal,
        &details.public_refusal,
        &details.participant_refusal,
        &details.descriptions_refusal,
    ] {
        assert_eq!(refusal.as_deref(), Some("AF-EDIT-126"));
    }
    // Nor in the Case Explorer: the module is neither removed nor added to.
    let module = core
        .packages()
        .into_iter()
        .find(|package| package.id == "m1")
        .expect("m1 listed");
    assert_eq!(module.removal_refusal.as_deref(), Some("AF-EDIT-126"));
    assert_eq!(module.inside_refusal.as_deref(), Some("AF-EDIT-126"));
    let line = core.relationship("r1").expect("r1 is drawn");
    assert_eq!(line.clear_refusal.as_deref(), Some("AF-EDIT-126"));
    assert_eq!(core.history().revision, revision);
    assert!(!core.history().modified);
    assert!(matches!(
        core.write(),
        WriteResult::Refused { ref code } if code == "AF-SAVE-013"
    ));
    // Save As to another folder too, and nothing is relinked in it.
    let moved = [af_api::contract::Relinked {
        from: "gsn-metamodel.xmi".to_owned(),
        to: "../gsn-metamodel.xmi".to_owned(),
    }];
    assert!(matches!(
        core.write_relinked(&moved),
        WriteResult::Refused { ref code } if code == "AF-SAVE-013"
    ));
    assert!(!core.mark_saved_relinked(core.history().revision, &moved, 0.0));
    // An agent's proposal is refused too (over MCP), with the same code.
    let state = match core.answer(af_agent::Request::CaseOverview, context()) {
        Ok(af_agent::Answer::Overview(overview)) => overview.of.state,
        other => panic!("{other:?}"),
    };
    let proposed = core.answer(
        af_agent::Request::Propose(af_agent::ProposeRequest {
            commands: vec![af_agent::ProposedCommand(
                serde_json::json!({ "command": "setText", "element": "G1", "field": "Statement",
                                    "text": "Changed.", "language": "en" })
                .as_object()
                .cloned()
                .unwrap_or_default(),
            )],
            answers: Vec::new(),
            state,
            preview: None,
            reviewer: None,
            after: None,
            new_pattern: None,
            why: None,
        }),
        context(),
    );
    assert!(
        matches!(proposed, Err(ref refusal) if refusal.code == "AF-EDIT-126"),
        "{proposed:?}"
    );
    // Each code has its meaning for an agent.
    for code in ["AF-OPEN-005", "AF-EDIT-126", "AF-SAVE-013"] {
        assert!(af_agent::meanings::meaning(code).is_some(), "{code}");
    }
}

#[test]
fn a_sacm_file_is_still_read_strictly_and_can_be_edited() {
    let mut core = Core::without_fonts(Style::default(), "en");
    let OpenResult::Opened { read_only, .. } =
        core.open(&testdata("sacm/sacm_example_core_argument.sacm.xmi"))
    else {
        panic!("not opened");
    };
    assert_eq!(read_only, None);
    assert_eq!(core.history().read_only, None);
    assert!(matches!(
        core.set_text("cl_top", TextField::Name, "Braking is safe"),
        EditResult::Applied { .. }
    ));
}

fn context() -> AgentContext<'static> {
    AgentContext {
        answerer: "file-1",
        case: "gsn-metamodel.xmi",
        client: Some("Claude Code"),
        session: "s1",
        at: 1_764_000_000_000.0,
        mode: af_agent::modes::FILE,
    }
}

/// What is checked: the file is a well-formed SACM model, so the only
/// errors are AF-GSN-007, a Strategy at the ends of SupportedBy as v2.2
/// draws one, which the mapping record makes the reasoning of an inference
/// (its fold, W, is an edit, and refused here).
#[test]
fn a_gsn_metamodel_file_is_checked_as_any_case() {
    let mut core = opened();
    let problems = core.problems().expect("problems");
    // None offers a repair: none is made on a read-only file.
    assert!(
        problems
            .problems
            .iter()
            .all(|problem| problem.repairs.is_empty())
    );
    let errors: std::collections::BTreeSet<(String, String)> = problems
        .problems
        .iter()
        .filter(|problem| format!("{:?}", problem.severity) == "Error")
        .map(|problem| {
            let element = problem.elements.first().map(|element| element.id.clone());
            (problem.code.clone(), element.unwrap_or_default())
        })
        .collect();
    assert_eq!(
        errors,
        [("AF-GSN-007".to_owned(), "S1".to_owned())]
            .into_iter()
            .collect()
    );
}

/// A review of a read-only file is kept after a crash (R2, FI12): its
/// recovery copy holds the review alone, since the document is never
/// changed, and Restore gives the findings back.
#[test]
fn a_review_of_a_gsn_metamodel_file_is_recovered() {
    let mut core = opened();
    let catalogue = af_sccg::built_in().unwrap_or_else(|error| panic!("{error:?}"));
    let Some(guideline) = catalogue
        .review_profiles
        .iter()
        .find(|profile| profile.id == "claim_review")
        .map(|profile| profile.review_passes[0].guideline_ids[0].clone())
    else {
        panic!("setup: claim_review")
    };
    let filed = core.file_finding("G3", &[guideline], "Vague.", None, None, 1.0);
    assert!(
        matches!(filed, af_api::contract::ReviewResult::Done { .. }),
        "{filed:?}"
    );
    let af_api::contract::RecoveryCopy::Keep { copy, .. } =
        core.recovery_copy("gsn-metamodel.xmi", 2.0)
    else {
        panic!("no copy kept")
    };
    let mut again = opened();
    assert!(matches!(
        again.read_recovery(copy.as_bytes()),
        af_api::contract::FoundRecovery::Found {
            findings: 1,
            base_matches: true,
            decisions: 0,
            suggestions: 0,
            review_of_other_file: false,
            ..
        }
    ));
    assert!(matches!(
        again.restore(copy.as_bytes()),
        EditResult::Reviewed { .. }
    ));
    let review = again.review().expect("a review");
    assert_eq!(review.findings.len(), 1);
    assert_eq!(again.history().revision, 1);
}

/// A SupportedBy that cannot be turned round, its ends all elements (here
/// two conclusions, where SACM's target is one): drawn as read it would say
/// the premise supports the conclusion, so the file is not opened. The
/// refusal says why (#1027): AF-OPEN-006, naming the line and libSACM's
/// code, not the strict read's refusal of the GSN classes.
#[test]
fn a_line_that_cannot_be_turned_round_refuses_the_file() {
    let bytes = String::from_utf8(testdata("sacm/gsn-metamodel.xmi")).expect("UTF-8");
    let two = bytes.replace(
        r#"xmi:id="r2" assertionDeclaration="asserted" source="S1""#,
        r#"xmi:id="r2" assertionDeclaration="asserted" source="S1 G1""#,
    );
    assert_ne!(two, bytes, "setup");
    let Err(not_turned) = af_api::gsn_metamodel::read(two.as_bytes()) else {
        panic!("read as GSN")
    };
    assert_eq!(not_turned.relationship, "r2");
    let mut core = Core::without_fonts(Style::default(), "en");
    let OpenResult::Refused(refusal) = core.open(two.as_bytes()) else {
        panic!("opened")
    };
    assert_eq!(refusal.code, "AF-OPEN-006");
    let arguments: Vec<(&str, &af_api::contract::ArgumentValue)> = refusal
        .arguments
        .iter()
        .map(|argument| (argument.name.as_str(), &argument.value))
        .collect();
    assert_eq!(
        arguments,
        [
            (
                "relationship",
                &af_api::contract::ArgumentValue::Text("r2".to_owned())
            ),
            (
                "code",
                &af_api::contract::ArgumentValue::Text(not_turned.code.clone())
            ),
        ]
    );
    // libSACM refuses a second target by its multiplicity.
    assert_eq!(not_turned.code, "SACM-MULT-001");
    // Nothing is open after it.
    assert!(core.element("G1").is_none());
}

/// The edges the diagram draws for the relationship `id`: from, to and
/// kind.
fn edges_of(core: &mut Core, id: &str) -> Vec<(String, String, String)> {
    let diagram = core.diagram().expect("a diagram").diagram;
    diagram
        .edges
        .iter()
        .filter(|edge| edge.relationship == id)
        .map(|edge| {
            (
                edge.from.clone(),
                edge.to.clone(),
                format!("{:?}", edge.kind),
            )
        })
        .collect()
}

/// GM3 on `gsn-metamodel-attributes.xmi`: each GSN attribute of v2.2
/// Figure 2 drawn as the attribute table reads it, and the three classes
/// with no SACM class drawn neutral with their text, code and lines.
#[test]
fn the_gsn_attributes_and_the_classes_with_no_sacm_class_are_drawn() {
    let mut core = opened_from("sacm/gsn-metamodel-attributes.xmi");
    let details = |core: &Core, id: &str| {
        core.element(id)
            .unwrap_or_else(|| panic!("{id} is not drawn"))
    };
    // isPublic (R26), toBeSupportedByContract (R29), a Strategy's
    // undeveloped, uninstantiated (R13).
    let g1 = details(&core, "G1");
    assert!(g1.public && !g1.undeveloped && !g1.supported_by_contract);
    let g3 = details(&core, "G3");
    assert!(g3.supported_by_contract && !g3.undeveloped && !g3.public);
    let s2 = details(&core, "S2");
    assert_eq!(s2.kind, NodeKind::Strategy);
    assert!(s2.undeveloped && !s2.uninstantiated);
    let sn1 = details(&core, "Sn1");
    assert_eq!(sn1.kind, NodeKind::Solution);
    assert!(sn1.public && sn1.uninstantiated);
    // isMany and isOptional: the ball on the line into the premise (R18).
    assert_eq!(
        sn1.multiplicity,
        Some(af_api::contract::MultiplicityKind::Many)
    );
    assert_eq!(
        details(&core, "G2").multiplicity,
        Some(af_api::contract::MultiplicityKind::Optional)
    );
    assert_eq!(details(&core, "G3").multiplicity, None);
    // The three classes with no SACM class: neutral, their text and code.
    for (id, code, statement) in [
        ("C1", "AF-VIEW-028", "The vehicle's steering system."),
        ("Ch1", "AF-VIEW-029", "1 of 2"),
        (
            "AC1",
            "AF-VIEW-030",
            "The road conditions of the operating domain.",
        ),
    ] {
        let kept = details(&core, id);
        assert_eq!(kept.kind, NodeKind::Neutral, "{id}");
        assert_eq!(kept.statement.as_deref(), Some(statement), "{id}");
        assert_eq!(kept.name.as_deref(), Some(id), "{id}");
        let codes: Vec<&str> = kept.codes.iter().map(|each| each.code.as_str()).collect();
        assert_eq!(codes, [code], "{id}");
    }
    // A Context's isPublic is drawn too.
    assert!(details(&core, "C1").public);
    // An away assumption that is no citation is drawn neutral, not as the
    // Goal its pinned declaration would make it (R1, AF-VIEW-001).
    let aa1 = details(&core, "AA1");
    assert_eq!(aa1.kind, NodeKind::Neutral);
    assert!(aa1.codes.iter().any(|code| code.code == "AF-VIEW-001"));
    // The lines, each from the conclusion to the premise: through the
    // choice, and in context of the Context, the away context and AA1. r6
    // names its ends by EMF's fragment paths.
    let line =
        |from: &str, to: &str, kind: &str| vec![(from.to_owned(), to.to_owned(), kind.to_owned())];
    assert_eq!(edges_of(&mut core, "r1"), line("G1", "Ch1", "SupportedBy"));
    assert_eq!(edges_of(&mut core, "r2"), line("Ch1", "G2", "SupportedBy"));
    assert_eq!(edges_of(&mut core, "r3"), line("Ch1", "G3", "SupportedBy"));
    assert_eq!(edges_of(&mut core, "r4"), line("G2", "Sn1", "SupportedBy"));
    assert_eq!(edges_of(&mut core, "r5"), line("G1", "S2", "SupportedBy"));
    assert_eq!(edges_of(&mut core, "r6"), line("G1", "C1", "InContextOf"));
    assert_eq!(edges_of(&mut core, "r7"), line("G1", "AC1", "InContextOf"));
    assert_eq!(edges_of(&mut core, "r8"), line("G1", "AA1", "InContextOf"));
    // Drawn in the module's own diagram too, as nodes of it.
    assert!(core.show_package(Some("m1")));
    let shown = core.diagram().expect("m1's diagram");
    assert_eq!(shown.package.as_deref(), Some("m1"));
    for id in ["C1", "Ch1", "AC1"] {
        let node = shown
            .diagram
            .nodes
            .iter()
            .find(|node| node.id == id)
            .unwrap_or_else(|| panic!("{id} is not in m1's diagram"));
        assert_eq!(node.package, None, "{id} is m1's own");
    }
    // Every element appears once (D4): nothing is left unplaced.
    let outline = core.outline().expect("outline");
    let mut ids: Vec<&str> = outline.rows.iter().map(|row| row.id.as_str()).collect();
    ids.sort_unstable();
    assert_eq!(
        ids,
        ["AA1", "AC1", "C1", "Ch1", "G1", "G2", "G3", "S2", "Sn1"]
    );
    // Checked as any case: the only error is S2 at the ends of SupportedBy
    // (AF-GSN-007), as v2.2 has every Strategy. The undeveloped Strategy is
    // not said to support nothing (AF-GSN-008): the mark says so on purpose
    // (GSN v3 Table 1:2-1).
    let problems = core.problems().expect("problems").problems;
    let said = |code: &str| {
        problems
            .iter()
            .filter(|problem| problem.code == code)
            .map(|problem| {
                problem
                    .elements
                    .first()
                    .map(|element| element.id.clone())
                    .unwrap_or_default()
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(said("AF-GSN-007"), ["S2"]);
    assert!(said("AF-GSN-008").is_empty(), "{:?}", said("AF-GSN-008"));
    let errors: Vec<&str> = problems
        .iter()
        .filter(|problem| format!("{:?}", problem.severity) == "Error")
        .map(|problem| problem.code.as_str())
        .collect();
    assert_eq!(errors, ["AF-GSN-007"]);
}

/// A line with an end in another file, by `href`: turned round with its
/// cross-document references, which a swap of ids alone would drop, or
/// refuse and so refuse the file.
#[test]
fn a_line_turned_round_keeps_its_references_to_other_files() {
    let bytes = String::from_utf8(testdata("sacm/gsn-metamodel.xmi")).expect("UTF-8");
    let cited = bytes.replace(
        r#"source="G3" target="Sn1">"#,
        r#"source="G3"><target href="evidence.xmi#Sn9"/>"#,
    );
    assert_ne!(cited, bytes, "setup");
    let read = af_api::gsn_metamodel::read(cited.as_bytes())
        .ok()
        .flatten()
        .expect("read as GSN");
    let r4 = read.document.get("r4").expect("r4");
    let hrefs = |end| {
        r4.hrefs(end)
            .iter()
            .map(|href| href.as_str().to_owned())
            .collect::<Vec<_>>()
    };
    assert_eq!(
        hrefs(sacm::model::ReferenceEnd::Source),
        ["evidence.xmi#Sn9"]
    );
    assert!(hrefs(sacm::model::ReferenceEnd::Target).is_empty());
    assert_eq!(r4.target().map(|id| id.as_str()), Some("G3"));
    assert!(r4.sources().is_empty());
    let mut core = Core::without_fonts(Style::default(), "en");
    let OpenResult::Opened { read_only, .. } = core.open(cited.as_bytes()) else {
        panic!("not opened")
    };
    assert_eq!(read_only.as_deref(), Some("AF-OPEN-005"));
}

/// A recovery copy that holds changes to a case, made of another file of
/// the same name opened editable, is not restored onto a read-only file:
/// its review alone would be, and the changes dropped unsaid. It is
/// refused with AF-RECOVER-006, and the file and its review are unchanged.
#[test]
fn a_copy_with_changes_is_not_restored_onto_a_read_only_file() {
    let mut editable = Core::without_fonts(Style::default(), "en");
    assert!(matches!(
        editable.open(&testdata("sacm/sacm_example_core_argument.sacm.xmi")),
        OpenResult::Opened { .. }
    ));
    assert!(matches!(
        editable.set_text("cl_top", TextField::Name, "Braking is safe"),
        EditResult::Applied { .. }
    ));
    let af_api::contract::RecoveryCopy::Keep { copy, .. } =
        editable.recovery_copy("gsn-metamodel.xmi", 2.0)
    else {
        panic!("no copy kept")
    };
    let mut core = opened();
    assert!(matches!(
        core.restore(copy.as_bytes()),
        EditResult::Refused { ref code } if code == "AF-RECOVER-006"
    ));
    assert_eq!(core.history().revision, 1);
    assert!(core.element("G1").is_some());
    // The copy is kept as it is: neither removed nor written over by a copy
    // of this file's review.
    assert!(matches!(
        core.recovery_copy("gsn-metamodel.xmi", 3.0),
        af_api::contract::RecoveryCopy::Refused { ref code } if code == "AF-RECOVER-006"
    ));
}

/// A line left as read because an id of it names nothing is drawn in GSN's
/// direction, from the conclusion to the premise, for the ends that name
/// elements: never the premise supporting the conclusion.
#[test]
fn a_line_left_as_read_is_drawn_from_the_conclusion() {
    let bytes = String::from_utf8(testdata("sacm/gsn-metamodel.xmi")).expect("UTF-8");
    let dangling = bytes.replace(
        r#"xmi:id="r4" assertionDeclaration="asserted" source="G3""#,
        r#"xmi:id="r4" assertionDeclaration="asserted" source="G3 G9""#,
    );
    assert_ne!(dangling, bytes, "setup");
    let fonts = af_layout::Fonts::new(
        testdata("fonts/IBMPlexSans-Regular.ttf"),
        testdata("fonts/IBMPlexSans-SemiBold.ttf"),
        testdata("fonts/AFTestSansJP-Regular.ttf"),
        testdata("fonts/AFTestSansJP-SemiBold.ttf"),
        testdata("fonts/IBMPlexMono-Regular.ttf"),
    )
    .unwrap_or_else(|error| panic!("setup: {error:?}"));
    let mut core = Core::new(fonts, Style::default(), "en");
    assert!(matches!(
        core.open(dangling.as_bytes()),
        OpenResult::Opened { .. }
    ));
    assert_eq!(
        edges_of(&mut core, "r4"),
        [("G3".to_owned(), "Sn1".to_owned(), "SupportedBy".to_owned())]
    );
    let r4 = core.relationship("r4").expect("r4 is drawn");
    assert!(
        r4.codes
            .iter()
            .any(|code| code.code == "AF-VIEW-009" && code.end.as_deref() == Some("G9")),
        "{:?}",
        r4.codes
    );
}

/// An away goal that cites a goal of another module, and a module
/// reference, are drawn as R19 and R27 draw them: the GSN class they are
/// read as is not said to be a recorded type that is not used (AF-VIEW-001).
/// Only an away class that is no citation is.
#[test]
fn an_away_goal_and_a_module_reference_are_not_said_to_be_unused_types() {
    let bytes = String::from_utf8(testdata("sacm/gsn-metamodel-attributes.xmi")).expect("UTF-8");
    let anchor = r#"    <argumentElement xsi:type="gsn_:AwayAssumption" xmi:id="AA1""#;
    let with = bytes
        .replacen(
            anchor,
            &format!(
                "    <argumentElement xsi:type=\"gsn_:AwayGoal\" xmi:id=\"AG1\" assertionDeclaration=\"asserted\" isCitation=\"true\" citedElement=\"G9\"><name content=\"AG1\"/></argumentElement>\n    <argumentElement xsi:type=\"gsn_:ModuleReference\" xmi:id=\"MR1\" referencedArtifactElement=\"m2\"><name content=\"MR1\"/></argumentElement>\n{anchor}"
            ),
            1,
        )
        .replacen(
            "  </argumentPackage>",
            "  </argumentPackage>\n  <argumentPackage xsi:type=\"gsn_:Module\" xmi:id=\"m2\">\n    <name content=\"Column argument\"/>\n    <argumentElement xsi:type=\"gsn_:Goal\" xmi:id=\"G9\" assertionDeclaration=\"asserted\" isPublic=\"true\"><name content=\"G9\"/></argumentElement>\n  </argumentPackage>",
            1,
        );
    assert_eq!(with.matches("AG1").count(), 2, "setup");
    assert_eq!(with.matches("xmi:id=\"m2\"").count(), 1, "setup");
    let fonts = af_layout::Fonts::new(
        testdata("fonts/IBMPlexSans-Regular.ttf"),
        testdata("fonts/IBMPlexSans-SemiBold.ttf"),
        testdata("fonts/AFTestSansJP-Regular.ttf"),
        testdata("fonts/AFTestSansJP-SemiBold.ttf"),
        testdata("fonts/IBMPlexMono-Regular.ttf"),
    )
    .unwrap_or_else(|error| panic!("setup: {error:?}"));
    let mut core = Core::new(fonts, Style::default(), "en");
    assert!(matches!(
        core.open(with.as_bytes()),
        OpenResult::Opened { .. }
    ));
    let mut unused: Vec<String> = core
        .problems()
        .expect("problems")
        .problems
        .iter()
        .filter(|problem| problem.code == "AF-VIEW-001")
        .filter_map(|problem| problem.elements.first().map(|element| element.id.clone()))
        .collect();
    unused.sort_unstable();
    assert_eq!(unused, ["AA1"]);
    // Both are drawn, the away goal as an away goal.
    let ag1 = core.element("AG1").expect("AG1 is drawn");
    assert_eq!(ag1.kind, NodeKind::Goal, "{:?}", ag1.codes);
    assert!(core.element("MR1").is_some(), "MR1 is drawn");
}

/// A cited line to an element kept whole, left as read, is drawn neutral in
/// GSN's direction (E9): never the other way round, nor left out.
#[test]
fn a_cited_line_to_an_away_context_is_drawn_neutral_from_the_conclusion() {
    let bytes = String::from_utf8(testdata("sacm/gsn-metamodel-attributes.xmi")).expect("UTF-8");
    let cited = bytes.replace(
        r#"xmi:id="r7" assertionDeclaration="asserted" source="G1""#,
        r#"xmi:id="r7" assertionDeclaration="asserted" isCitation="true" source="G1""#,
    );
    assert_ne!(cited, bytes, "setup");
    let fonts = af_layout::Fonts::new(
        testdata("fonts/IBMPlexSans-Regular.ttf"),
        testdata("fonts/IBMPlexSans-SemiBold.ttf"),
        testdata("fonts/AFTestSansJP-Regular.ttf"),
        testdata("fonts/AFTestSansJP-SemiBold.ttf"),
        testdata("fonts/IBMPlexMono-Regular.ttf"),
    )
    .unwrap_or_else(|error| panic!("setup: {error:?}"));
    let mut core = Core::new(fonts, Style::default(), "en");
    assert!(matches!(
        core.open(cited.as_bytes()),
        OpenResult::Opened { .. }
    ));
    assert_eq!(
        edges_of(&mut core, "r7"),
        [("G1".to_owned(), "AC1".to_owned(), "Neutral".to_owned())]
    );
}

/// A cited line is drawn neutral (E9), so it carries no assurance claim
/// point (E11, AF-VIEW-012) and reaches nothing (R11), left as read or not.
#[test]
fn a_cited_line_left_as_read_carries_no_claim_point_and_reaches_nothing() {
    let added = |cited: &str| {
        opened_changed(
            "gsn-metamodel-attributes.xmi",
            r#"    <argumentElement xsi:type="gsn_:AwayAssumption" xmi:id="AA1""#,
            &format!(
                "    <argumentElement xsi:type=\"sacm:ArtifactReference\" xmi:id=\"X1\"><name content=\"X1\"/></argumentElement>\n    <argumentElement xsi:type=\"gsn_:InContextOf\" xmi:id=\"x9\" assertionDeclaration=\"asserted\"{cited} source=\"Ch1\" target=\"X1\" metaClaim=\"G2\"><name content=\"x9\"/></argumentElement>\n    <argumentElement xsi:type=\"gsn_:AwayAssumption\" xmi:id=\"AA1\""
            ),
        )
    };
    let read = |core: &mut Core| {
        let edges = edges_of(core, "x9");
        let codes: Vec<String> = core
            .relationship("x9")
            .expect("x9 is drawn")
            .codes
            .into_iter()
            .map(|code| code.code)
            .collect();
        let points: Vec<String> = core
            .diagram()
            .expect("the diagram")
            .diagram
            .edges
            .iter()
            .filter(|edge| !edge.acps.is_empty())
            .map(|edge| edge.relationship.clone())
            .collect();
        let kind = core.element("X1").expect("X1 is drawn").kind;
        (edges[0].2.clone(), codes, points, kind)
    };
    // Not cited, as E4 and E11 read a line of the argument.
    let (kind, codes, points, reached) = read(&mut added(""));
    assert_eq!(kind, "InContextOf");
    assert!(codes.is_empty(), "{codes:?}");
    assert_eq!(points, ["x9"]);
    assert_eq!(reached, NodeKind::Context);
    // Cited.
    let (kind, codes, points, reached) = read(&mut added(r#" isCitation="true""#));
    assert_eq!(kind, "Neutral");
    assert!(codes.contains(&"AF-VIEW-012".to_owned()), "{codes:?}");
    assert!(points.is_empty(), "{points:?}");
    assert_eq!(reached, NodeKind::Neutral);
}

/// R19: an away goal repeats the undeveloped mark of the goal it cites, and
/// R29's of support by contract, where the cited goal's is a GSN attribute.
#[test]
fn an_away_goal_repeats_the_marks_its_goals_gsn_attributes_give() {
    let marked = |attribute: &str| {
        let core = opened_changed(
            "gsn-metamodel-attributes.xmi",
            r#"    <argumentElement xsi:type="gsn_:AwayAssumption" xmi:id="AA1""#,
            &format!(
                "    <argumentElement xsi:type=\"gsn_:AwayGoal\" xmi:id=\"AG1\" assertionDeclaration=\"asserted\" isCitation=\"true\" citedElement=\"G9\"><name content=\"AG1\"/></argumentElement>\n    <argumentElement xsi:type=\"sacm:ArgumentPackage\" xmi:id=\"m2\"><name content=\"Column\"/><argumentElement xsi:type=\"gsn_:Goal\" xmi:id=\"G9\" assertionDeclaration=\"asserted\"{attribute}><name content=\"G9\"/></argumentElement></argumentElement>\n    <argumentElement xsi:type=\"gsn_:AwayAssumption\" xmi:id=\"AA1\""
            ),
        );
        let marks = |id: &str| {
            let node = core
                .element(id)
                .unwrap_or_else(|| panic!("{id} is not drawn"));
            assert_eq!(node.kind, NodeKind::Goal, "{id}: {:?}", node.codes);
            (node.undeveloped, node.supported_by_contract)
        };
        assert_eq!(marks("AG1"), marks("G9"), "{attribute}");
        marks("AG1")
    };
    assert_eq!(marked(""), (false, false));
    assert_eq!(marked(r#" undeveloped="true""#), (true, false));
    assert_eq!(marked(r#" toBeSupportedByContract="true""#), (false, true));
}

/// #1027 (1): a line left as read, in GSN's direction, with two sources has
/// two conclusions. Its details tell both as targets, as SACM would name a
/// conclusion, and the premise alone as its source: never the second
/// conclusion as a premise.
#[test]
fn a_line_left_as_read_with_two_conclusions_tells_both_as_targets() {
    let bytes = String::from_utf8(testdata("sacm/gsn-metamodel-attributes.xmi")).expect("UTF-8");
    let two = bytes.replace(
        r#"xmi:id="r7" assertionDeclaration="asserted" source="G1""#,
        r#"xmi:id="r7" assertionDeclaration="asserted" source="G1 G2""#,
    );
    assert_ne!(two, bytes, "setup");
    let fonts = af_layout::Fonts::new(
        testdata("fonts/IBMPlexSans-Regular.ttf"),
        testdata("fonts/IBMPlexSans-SemiBold.ttf"),
        testdata("fonts/AFTestSansJP-Regular.ttf"),
        testdata("fonts/AFTestSansJP-SemiBold.ttf"),
        testdata("fonts/IBMPlexMono-Regular.ttf"),
    )
    .unwrap_or_else(|error| panic!("setup: {error:?}"));
    let mut core = Core::new(fonts, Style::default(), "en");
    assert!(matches!(
        core.open(two.as_bytes()),
        OpenResult::Opened { .. }
    ));
    // Drawn from each conclusion to the AwayContext.
    let mut drawn = edges_of(&mut core, "r7");
    drawn.sort_unstable();
    assert_eq!(
        drawn,
        [
            ("G1".to_owned(), "AC1".to_owned(), "InContextOf".to_owned()),
            ("G2".to_owned(), "AC1".to_owned(), "InContextOf".to_owned()),
        ]
    );
    let r7 = core.relationship("r7").expect("r7 is drawn");
    let ids = |ends: &[af_api::contract::RelationshipEnd]| {
        ends.iter().map(|end| end.id.clone()).collect::<Vec<_>>()
    };
    assert_eq!(r7.target.map(|end| end.id).as_deref(), Some("G1"));
    assert_eq!(ids(&r7.other_targets), ["G2"]);
    assert_eq!(ids(&r7.sources), ["AC1"]);
}

/// #1027 (2): a recovery copy made of a read-only file holds its review
/// alone, no SACM. Found for a file of the same name later opened editable
/// (the browser keys copies by name), its review is offered, saying it is
/// of another file, and restored, and the document is left as it is: it is
/// not set aside as AF-RECOVER-003.
#[test]
fn a_read_only_files_copy_offers_its_review_to_an_editable_file() {
    let mut core = opened();
    let catalogue = af_sccg::built_in().unwrap_or_else(|error| panic!("{error:?}"));
    let Some(guideline) = catalogue
        .review_profiles
        .iter()
        .find(|profile| profile.id == "claim_review")
        .map(|profile| profile.review_passes[0].guideline_ids[0].clone())
    else {
        panic!("setup: claim_review")
    };
    let filed = core.file_finding("G3", &[guideline], "Vague.", None, None, 1.0);
    assert!(
        matches!(filed, af_api::contract::ReviewResult::Done { .. }),
        "{filed:?}"
    );
    let af_api::contract::RecoveryCopy::Keep { copy, .. } =
        core.recovery_copy("case.sacm.xmi", 2.0)
    else {
        panic!("no copy kept")
    };
    let mut editable = Core::without_fonts(Style::default(), "en");
    let sample = testdata("sacm/sacm_example_core_argument.sacm.xmi");
    assert!(matches!(editable.open(&sample), OpenResult::Opened { .. }));
    let found = editable.read_recovery(copy.as_bytes());
    assert!(
        matches!(
            found,
            af_api::contract::FoundRecovery::Found {
                findings: 1,
                base_matches: false,
                decisions: 0,
                suggestions: 0,
                review_of_other_file: true,
                ..
            }
        ),
        "{found:?}"
    );
    assert!(matches!(
        editable.restore(copy.as_bytes()),
        EditResult::Reviewed { .. }
    ));
    assert_eq!(editable.review().expect("a review").findings.len(), 1);
    let history = editable.history();
    assert_eq!(history.revision, 1);
    assert!(!history.modified);
    assert_eq!(history.read_only, None);
    // The document is the file's, unchanged: it is written as it was read.
    let WriteResult::Written { xmi, .. } = editable.write() else {
        panic!("not written")
    };
    let mut again = Core::without_fonts(Style::default(), "en");
    assert!(matches!(again.open(&sample), OpenResult::Opened { .. }));
    let WriteResult::Written { xmi: before, .. } = again.write() else {
        panic!("not written")
    };
    assert_eq!(xmi, before);
}

/// The problems of `core` that are errors or warnings, by code and template,
/// with the ids they name.
fn marking(core: &mut Core) -> Vec<(String, Option<String>, Vec<String>)> {
    core.problems()
        .expect("problems")
        .problems
        .into_iter()
        .filter(|problem| format!("{:?}", problem.severity) != "Info")
        .map(|problem| {
            let ids = problem.elements.iter().map(|element| element.id.clone());
            (problem.code, problem.template, ids.collect())
        })
        .collect()
}

/// The nodes of the diagram of `core` that an error or a warning names, as
/// the canvas marks them (PL4), and how many nodes it draws.
fn marked_nodes(core: &mut Core) -> (Vec<String>, usize) {
    let drawn: Vec<String> = core
        .diagram()
        .expect("open")
        .diagram
        .nodes
        .iter()
        .map(|node| node.id.clone())
        .collect();
    let marking = marking(core);
    let mut marked: Vec<String> = drawn
        .iter()
        .filter(|id| marking.iter().any(|(_, _, ids)| ids.contains(id)))
        .cloned()
        .collect();
    marked.sort();
    (marked, drawn.len())
}

/// `sacm/<name>` with `from` replaced by `to`, once, opened.
fn opened_changed(name: &str, from: &str, to: &str) -> Core {
    let text = String::from_utf8(testdata(&format!("sacm/{name}"))).expect("setup: UTF-8");
    assert!(text.contains(from), "setup: {from}");
    let fonts = af_layout::Fonts::new(
        testdata("fonts/IBMPlexSans-Regular.ttf"),
        testdata("fonts/IBMPlexSans-SemiBold.ttf"),
        testdata("fonts/AFTestSansJP-Regular.ttf"),
        testdata("fonts/AFTestSansJP-SemiBold.ttf"),
        testdata("fonts/IBMPlexMono-Regular.ttf"),
    )
    .unwrap_or_else(|error| panic!("setup: {error:?}"));
    let mut core = Core::new(fonts, Style::default(), "en");
    let opened = core.open(text.replacen(from, to, 1).as_bytes());
    assert!(matches!(opened, OpenResult::Opened { .. }), "{opened:?}");
    core
}

/// #1023: on a file open read-only as a GSN Metamodel file, the notes about
/// its format that the view fully accounts for are Information, and mark no
/// node: of the three samples, only the Strategies are marked, for
/// AF-GSN-007, which is about the argument and stays an Error, and AA1 of
/// the attributes sample, an AwayAssumption that is no citation, which the
/// view draws neutral (AF-VIEW-001), not as its class: its class kept is
/// content not drawn, and keeps its Warning. The notes stay in the list,
/// with their element and line.
#[test]
fn only_the_strategies_of_a_gsn_metamodel_file_are_marked() {
    for (name, nodes, strategy, neutral) in [
        ("sacm/gsn-metamodel.xmi", 8, "S1", None),
        ("sacm/gsn-metamodel-attributes.xmi", 9, "S2", Some("AA1")),
        ("sacm/gsn-metamodel-import.xmi", 14, "S1", None),
    ] {
        let mut core = opened_from(name);
        let mut marked: Vec<String> = neutral.into_iter().map(str::to_owned).collect();
        marked.push(strategy.to_owned());
        assert_eq!(marked_nodes(&mut core), (marked, nodes), "{name}");
        let problems = core.problems().expect("problems").problems;
        for template in [
            "SACM-XMI-010/xsi-type",
            "SACM-XMI-003/subclass-type-kept",
            "SACM-REF-003/preserved-target",
        ] {
            let notes: Vec<_> = problems
                .iter()
                .filter(|problem| problem.template.as_deref() == Some(template))
                .collect();
            assert!(!notes.is_empty(), "{name}: {template}");
            for note in notes {
                let about = note.elements.first().map(|element| element.id.as_str());
                let expected = if template == "SACM-XMI-003/subclass-type-kept"
                    && about.is_some()
                    && about == neutral
                {
                    "Warning"
                } else {
                    "Info"
                };
                assert_eq!(
                    format!("{:?}", note.severity),
                    expected,
                    "{name}: {template}"
                );
                assert!(!note.elements.is_empty(), "{name}: {template}");
                if template != "SACM-REF-003/preserved-target" {
                    assert!(note.line.is_some(), "{name}: {template}");
                }
            }
        }
        let kept = problems
            .iter()
            .filter(|problem| problem.template.as_deref() == Some("SACM-XMI-003/attribute-kept"));
        for note in kept {
            assert_eq!(format!("{:?}", note.severity), "Info", "{name}");
        }
        let errors: Vec<(&str, &str)> = problems
            .iter()
            .filter(|problem| format!("{:?}", problem.severity) == "Error")
            .map(|problem| (problem.code.as_str(), problem.elements[0].id.as_str()))
            .collect();
        assert!(!errors.is_empty(), "{name}");
        assert!(
            errors
                .iter()
                .all(|error| *error == ("AF-GSN-007", strategy)),
            "{name}: {errors:?}"
        );
    }
}

/// #1023: an attribute the view does not read, or reads as no boolean, is
/// content not drawn: its SACM-XMI-003 keeps libSACM's Warning, and marks
/// its node.
#[test]
fn an_attribute_the_view_does_not_draw_keeps_its_warning() {
    let kept_on = |core: &mut Core, id: &str| {
        marking(core)
            .into_iter()
            .filter(|(_, template, ids)| {
                template.as_deref() == Some("SACM-XMI-003/attribute-kept")
                    && ids.first().map(String::as_str) == Some(id)
            })
            .count()
    };
    // A Solution has no `undeveloped` (v2.2 Figure 2).
    let mut core = opened_changed(
        "gsn-metamodel.xmi",
        r#"xsi:type="gsn_:Solution" xmi:id="Sn1""#,
        r#"xsi:type="gsn_:Solution" xmi:id="Sn1" undeveloped="true""#,
    );
    assert_eq!(kept_on(&mut core, "Sn1"), 1);
    assert_eq!(marked_nodes(&mut core).0, ["S1", "Sn1"]);
    // `isPublic` on a Goal, but no boolean.
    let mut core = opened_changed(
        "gsn-metamodel-attributes.xmi",
        r#"isPublic="true">"#,
        r#"isPublic="yes">"#,
    );
    assert_eq!(kept_on(&mut core, "G1"), 1);
    assert_eq!(marked_nodes(&mut core).0, ["AA1", "G1", "S2"]);
    // A Goal's `undeveloped` beside its `toBeSupportedByContract`, which
    // excludes it (R29): not drawn.
    let mut core = opened_changed(
        "gsn-metamodel-attributes.xmi",
        r#"toBeSupportedByContract="true">"#,
        r#"toBeSupportedByContract="true" undeveloped="true">"#,
    );
    assert_eq!(kept_on(&mut core, "G3"), 1);
    assert_eq!(marked_nodes(&mut core).0, ["AA1", "G3", "S2"]);
}

/// #1023: a line into an element libSACM keeps that is not a Context, a
/// Choice or an AwayContext is not drawn into one: its SACM-REF-003 keeps
/// libSACM's Warning.
#[test]
fn a_line_into_other_kept_content_keeps_its_warning() {
    let mut core = opened_changed(
        "gsn-metamodel.xmi",
        r#"xsi:type="gsn_:Context" xmi:id="C1""#,
        r#"xsi:type="gsn_:Note" xmi:id="C1""#,
    );
    let preserved: Vec<Vec<String>> = marking(&mut core)
        .into_iter()
        .filter(|(_, template, _)| template.as_deref() == Some("SACM-REF-003/preserved-target"))
        .map(|(_, _, ids)| ids)
        .collect();
    assert_eq!(preserved, [["r7".to_owned(), "C1".to_owned()]]);
}

/// #1023: an attribute is Information only when the view drew it, read
/// from what the view drew, not from its rules: a Goal's `undeveloped` the
/// view clears, since the SACM tag of R29 marks the Goal to be supported by
/// contract, and the ball of a line the view does not draw, each keep
/// libSACM's Warning.
#[test]
fn an_attribute_the_view_drew_otherwise_keeps_its_warning() {
    let kept = |core: &mut Core, id: &str| {
        marking(core)
            .into_iter()
            .filter(|(_, template, ids)| {
                template.as_deref() == Some("SACM-XMI-003/attribute-kept")
                    && ids.first().map(String::as_str) == Some(id)
            })
            .count()
    };
    // G2's `undeveloped`, declared `needsSupport` with R29's tag: drawn to
    // be supported by contract, not undeveloped.
    let mut core = opened_changed(
        "gsn-metamodel.xmi",
        r#"xmi:id="G2" assertionDeclaration="asserted" undeveloped="true">
      <name content="G2"/>"#,
        r#"xmi:id="G2" assertionDeclaration="needsSupport" undeveloped="true">
      <name content="G2"/>
      <taggedValue xmi:id="tv_G2_contract"><key><value content="assuranceForge.gsn.supportedByContract"/></key><content><value content="true"/></content></taggedValue>"#,
    );
    let g2 = core.element("G2").expect("G2 is drawn");
    assert!(g2.supported_by_contract && !g2.undeveloped);
    assert_eq!(kept(&mut core, "G2"), 1);
    assert!(marked_nodes(&mut core).0.contains(&"G2".to_owned()));
    // r4's `isMany`, its premise naming nothing: no line is drawn, so no
    // ball. Its warning is about the line, which marks no node.
    let mut core = opened_changed(
        "gsn-metamodel.xmi",
        r#"xmi:id="r4" assertionDeclaration="asserted" source="G3" target="Sn1""#,
        r#"xmi:id="r4" assertionDeclaration="asserted" isMany="true" source="G3" target="Nowhere""#,
    );
    let drawn = core.diagram().expect("open").diagram;
    assert!(
        drawn
            .edges
            .iter()
            .all(|edge| !(edge.from == "G3" && edge.to == "Sn1")),
        "r4 is drawn"
    );
    assert_eq!(kept(&mut core, "r4"), 1);
}

/// The templates of the problems of `core`, with their severity and the id
/// each is first about.
fn graded(core: &mut Core, template: &str) -> Vec<(String, String)> {
    core.problems()
        .expect("problems")
        .problems
        .into_iter()
        .filter(|problem| problem.template.as_deref() == Some(template))
        .map(|problem| {
            let first = problem.elements.first().map(|element| element.id.clone());
            (format!("{:?}", problem.severity), first.unwrap_or_default())
        })
        .collect()
}

/// #1023: a line into a Context is Information only as a line's end the
/// view draws into it: the same id as a line's reasoning is drawn nowhere,
/// and keeps libSACM's Warning.
#[test]
fn a_reference_to_a_context_that_is_no_line_drawn_keeps_its_warning() {
    let mut core = opened_changed(
        "gsn-metamodel.xmi",
        r#"xmi:id="r2" assertionDeclaration="asserted""#,
        r#"xmi:id="r2" assertionDeclaration="asserted" reasoning="C1""#,
    );
    let preserved = graded(&mut core, "SACM-REF-003/preserved-target");
    assert!(
        preserved.contains(&("Warning".to_owned(), "r2".to_owned())),
        "{preserved:?}"
    );
    // r7, the InContextOf drawn from G1 into C1, is still Information.
    assert!(
        preserved.contains(&("Info".to_owned(), "r7".to_owned())),
        "{preserved:?}"
    );
}

/// #1023: an element's GSN class kept is Information only when the view
/// draws it as that class: an away goal whose citation names nothing is
/// drawn neutral, and keeps libSACM's Warning, marking its node.
#[test]
fn a_class_the_view_draws_otherwise_keeps_its_warning() {
    let mut core = opened_changed(
        "gsn-metamodel.xmi",
        "  </argumentPackage>",
        r#"    <argumentElement xsi:type="gsn_:AwayGoal" xmi:id="AG1" assertionDeclaration="asserted" isCitation="true" citedElement="Nowhere"><name content="AG1"/></argumentElement>
  </argumentPackage>"#,
    );
    let drawn = core.diagram().expect("open").diagram;
    let ag1 = drawn
        .nodes
        .iter()
        .find(|node| node.id == "AG1")
        .expect("AG1 is drawn");
    assert_eq!(format!("{:?}", ag1.kind), "Neutral");
    let kept = graded(&mut core, "SACM-XMI-003/subclass-type-kept");
    assert!(
        kept.contains(&("Warning".to_owned(), "AG1".to_owned())),
        "{kept:?}"
    );
    assert!(
        kept.contains(&("Info".to_owned(), "G1".to_owned())),
        "{kept:?}"
    );
    assert!(marked_nodes(&mut core).0.contains(&"AG1".to_owned()));
}

/// #1023: every form of SACM-XMI-010 is read as xmi:type, with nothing lost:
/// one on a proxy to another file, an element of a module held in another
/// file (SACM23-XMI-029), is Information as one on an element is. Typed
/// with a SACM class: libSACM keeps one typed with a declared GSN class
/// whole (LIB-COMPAT-017), as SACM-XMI-003.
#[test]
fn an_xsi_type_on_a_proxy_is_information() {
    let mut core = opened_changed(
        "gsn-metamodel.xmi",
        "  </argumentPackage>",
        r#"    <argumentElement xsi:type="sacm:Claim" href="other.xmi#G9"/>
  </argumentPackage>"#,
    );
    let on_proxy = graded(&mut core, "SACM-XMI-010/xsi-type-on-proxy");
    assert!(!on_proxy.is_empty());
    assert!(
        on_proxy.iter().all(|(severity, _)| severity == "Info"),
        "{on_proxy:?}"
    );
}

/// V40: a packet types what the view draws neutral as the file states it: a
/// Context and a Choice kept whole by their names, and an AwayAssumption
/// that cites nothing, which SCCG has no name for, by its own.
#[test]
fn v40_a_packet_types_the_elements_a_metamodel_file_keeps_whole() {
    let mut core = opened_from("sacm/gsn-metamodel-attributes.xmi");
    let packet = match core.packet("G1", None) {
        af_api::contract::PacketResult::Packet { packet, .. } => *packet,
        refused @ af_api::contract::PacketResult::Refused { .. } => panic!("{refused:?}"),
    };
    let json: serde_json::Value =
        serde_json::from_str(&packet.json).unwrap_or_else(|error| panic!("{error}"));
    // Each element, wherever a package lists it.
    let mut seen: std::collections::BTreeMap<&str, Vec<(&str, Option<&serde_json::Value>)>> =
        std::collections::BTreeMap::new();
    let mut stack = vec![&json["data_packages"]];
    while let Some(at) = stack.pop() {
        if let (Some(id), Some(kind)) = (at["element_id"].as_str(), at["element_type"].as_str()) {
            seen.entry(id)
                .or_default()
                .push((kind, at.get("source_type")));
        }
        match at {
            serde_json::Value::Array(items) => stack.extend(items),
            serde_json::Value::Object(fields) => stack.extend(fields.values()),
            _ => {}
        }
    }
    let stated = serde_json::json!("{http://scsc.acwg.gsn/2.0}AwayAssumption");
    for (id, expected) in [
        ("Ch1", ("GSN Choice", None)),
        ("C1", ("GSN Context", None)),
        ("AC1", ("GSN Context", None)),
        ("AA1", ("Other", Some(&stated))),
    ] {
        let found = seen.get(id).unwrap_or_else(|| panic!("no {id}"));
        assert!(
            found.iter().all(|each| *each == expected),
            "{id}: {found:?}"
        );
    }
}
