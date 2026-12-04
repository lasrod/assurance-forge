//! A pattern file as the contract exposes it (pattern templates plan, T1:
//! TP2, TP3, TP19, TP20; R24, W64 and W65 of the mapping record): File ▸
//! New pattern opens one, the open result says what it is, and the pattern
//! editor's commands are taken there. In a case the menus' answers and the
//! commands refuse adding notation with AF-EDIT-069, and its problems are
//! repaired by removing it.

use af_api::Core;
use af_api::contract::{
    EditResult, MultiplicityKind, OpenResult, PatternFile, ProblemRepair, TextField, WriteResult,
};
use af_layout::Style;

fn testdata(name: &str) -> Vec<u8> {
    let path = format!("{}/../../testdata/sacm/{name}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"))
}

fn core() -> Core {
    Core::without_fonts(Style::default(), "en")
}

/// `text`'s root `AssuranceCasePackage` made abstract: a pattern file.
fn as_pattern(text: &str) -> String {
    let root = "<sacm:AssuranceCasePackage ";
    assert!(text.contains(root), "setup: a root case package");
    text.replacen(root, &format!("{root}isAbstract=\"true\" "), 1)
}

/// A file of one argument package: `g` supports `plain`, `concrete` (a
/// ball with no mark, another tool's) and `hollow` (a labelled hollow ball,
/// no mark).
const ARGUMENT: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="p"><name content="P"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="g"><name content="g"/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="plain"><name content="plain"/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="concrete"><name content="concrete"/><taggedValue xmi:id="tv_c"><key><value content="assuranceForge.gsn.multiplicity"/></key><content><value content="many"/></content></taggedValue></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="hollow"><name content="hollow"/><implementationConstraint xmi:id="ic_h"><content><value lang="en" content="one per hazard"/></content></implementationConstraint><taggedValue xmi:id="tv_h"><key><value content="assuranceForge.gsn.multiplicity"/></key><content><value content="optional"/></content></taggedValue><taggedValue xmi:id="tv_hl"><key><value content="assuranceForge.gsn.multiplicity.label"/></key><content><value content="ic_h"/></content></taggedValue></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="i_plain" source="plain" target="g"><name content="i_plain"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="i_concrete" source="concrete" target="g"><name content="i_concrete"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="i_hollow" source="hollow" target="g"><name content="i_hollow"/></argumentElement>
  </argumentPackage>
</sacm:AssuranceCasePackage>"#;

fn opened(core: &mut Core, bytes: &[u8]) -> Option<PatternFile> {
    match core.open(bytes) {
        OpenResult::Opened { pattern, .. } => pattern,
        refused => panic!("setup: {refused:?}"),
    }
}

fn refused_with(result: EditResult, code: &str) {
    assert!(
        matches!(&result, EditResult::Refused { code: given } if given == code),
        "{result:?}"
    );
}

/// The repairs the open document's problem `code` offers.
fn repairs(core: &mut Core, code: &str) -> Vec<ProblemRepair> {
    core.problems()
        .expect("open")
        .problems
        .into_iter()
        .filter(|problem| problem.code == code)
        .flat_map(|problem| problem.repairs)
        .collect()
}

fn codes(core: &mut Core) -> Vec<String> {
    core.problems()
        .expect("open")
        .problems
        .into_iter()
        .map(|problem| problem.code)
        .collect()
}

#[test]
fn a_new_pattern_opens_as_a_pattern_with_its_identifier_and_version() {
    let mut core = core();
    let made = core.new_pattern(
        "New pattern",
        "Main argument",
        "argument-over-each-item",
        "0.1",
    );
    let OpenResult::Opened {
        pattern,
        nodes,
        revision,
        ..
    } = made
    else {
        panic!("{made:?}");
    };
    assert_eq!(
        pattern,
        Some(PatternFile {
            name: Some("New pattern".to_owned()),
            identifier: Some("argument-over-each-item".to_owned()),
            version: Some("0.1".to_owned()),
        })
    );
    assert_eq!(nodes, 1, "W51's one Goal");
    assert!(core.is_pattern());
    // It opens saved, as a new case does (NC1).
    assert!(!core.history().modified);
    // What a save writes opens as the same pattern again.
    let WriteResult::Written { xmi, .. } = core.write() else {
        panic!("not written");
    };
    let mut again = Core::without_fonts(Style::default(), "en");
    assert_eq!(opened(&mut again, xmi.as_bytes()), pattern);
    assert!(
        !codes(&mut again)
            .iter()
            .any(|code| code.starts_with("SACM-"))
    );
    assert_eq!(revision, core.revision());
}

#[test]
fn a_new_case_and_a_case_file_are_not_patterns() {
    let mut core = core();
    assert!(matches!(
        core.new_case("New assurance case", "Main argument"),
        OpenResult::Opened { pattern: None, .. }
    ));
    assert!(!core.is_pattern());
    assert_eq!(opened(&mut core, &testdata("pattern.sacm.xmi")), None);
    assert!(codes(&mut core).iter().any(|code| code == "AF-GSN-011"));
    let fixture = opened(&mut core, &testdata("pattern-file.sacm.xmi"));
    assert_eq!(
        fixture.and_then(|file| file.identifier),
        Some("argument-over-each-command".to_owned())
    );
    assert!(!codes(&mut core).iter().any(|code| code == "AF-GSN-011"));
}

#[test]
fn a_case_refuses_adding_notation_and_offers_only_its_removal() {
    let mut core = core();
    assert_eq!(opened(&mut core, ARGUMENT.as_bytes()), None);
    let revision = core.revision();
    // The node's menu: marking is refused, as the core says it would be.
    let plain = core.element("plain").expect("plain");
    assert_eq!(plain.uninstantiated_refusal.as_deref(), Some("AF-EDIT-069"));
    refused_with(
        core.set_uninstantiated("plain", true, revision),
        "AF-EDIT-069",
    );
    // The line's menu: None alone, and only where there is a ball.
    let bare = core
        .multiplicity_choices("i_plain", "g", "plain")
        .expect("open");
    assert!(!bare.removable);
    let balled = core
        .multiplicity_choices("i_concrete", "g", "concrete")
        .expect("open");
    assert!(balled.removable);
    for offered in [&bare, &balled] {
        let refusals: Vec<Option<&str>> = offered
            .choices
            .iter()
            .map(|choice| choice.refusal.as_deref())
            .collect();
        assert_eq!(refusals, [None, Some("AF-EDIT-069"), Some("AF-EDIT-069")]);
    }
    for kind in [MultiplicityKind::Many, MultiplicityKind::Optional] {
        refused_with(
            core.set_multiplicity("i_plain", "g", "plain", Some(kind), revision),
            "AF-EDIT-069",
        );
    }
    // Element Properties: no label is given.
    let concrete = core.element("concrete").expect("concrete");
    assert_eq!(
        concrete.multiplicity_label_refusal.as_deref(),
        Some("AF-EDIT-069")
    );
    refused_with(
        core.set_text("concrete", TextField::MultiplicityLabel, "one per item"),
        "AF-EDIT-069",
    );
    assert_eq!(core.revision(), revision, "nothing changed");
    assert!(!core.history().modified);
}

#[test]
fn a_cases_problems_are_repaired_by_removing_notation() {
    let mut core = core();
    opened(&mut core, ARGUMENT.as_bytes());
    let balls = repairs(&mut core, "AF-GSN-012");
    assert!(
        balls.contains(&ProblemRepair::RemoveBall {
            relationship: "i_hollow".to_owned(),
            from: "g".to_owned(),
            to: "hollow".to_owned(),
            labelled: true,
            refusal: None,
        }),
        "{balls:?}"
    );
    assert!(
        balls
            .iter()
            .all(|repair| matches!(repair, ProblemRepair::RemoveBall { .. })),
        "{balls:?}"
    );
    assert_eq!(
        repairs(&mut core, "AF-GSN-013"),
        [ProblemRepair::ClearLabel {
            element: "hollow".to_owned(),
            refusal: None,
        }]
    );
    // Made as the interface makes them: no node is marked.
    let revision = core.revision();
    assert!(matches!(
        core.set_text("hollow", TextField::MultiplicityLabel, ""),
        EditResult::Applied { .. }
    ));
    assert!(!repairs(&mut core, "AF-GSN-013").iter().any(|_| true));
    assert!(matches!(
        core.set_multiplicity("i_concrete", "g", "concrete", None, revision + 1),
        EditResult::Applied { .. }
    ));
    for id in ["plain", "concrete", "hollow"] {
        assert!(!core.element(id).expect("node").uninstantiated, "{id}");
    }
}

#[test]
fn a_pattern_file_takes_the_pattern_editors_commands_and_repairs() {
    let mut core = core();
    assert!(opened(&mut core, as_pattern(ARGUMENT).as_bytes()).is_some());
    let plain = core.element("plain").expect("plain");
    assert_eq!(plain.uninstantiated_refusal, None);
    let choices = core
        .multiplicity_choices("i_plain", "g", "plain")
        .expect("open");
    assert!(
        choices
            .choices
            .iter()
            .all(|choice| choice.refusal.is_none())
    );
    // AF-GSN-012 marks the node, AF-GSN-013 sets the hollow ball again.
    assert!(
        repairs(&mut core, "AF-GSN-012")
            .iter()
            .all(|repair| matches!(
                repair,
                ProblemRepair::MarkUninstantiated { refusal: None, .. }
            ))
    );
    assert!(matches!(
        repairs(&mut core, "AF-GSN-013").as_slice(),
        [ProblemRepair::RemoveLabel { marks: true, .. }]
    ));
    let revision = core.revision();
    assert!(matches!(
        core.set_multiplicity(
            "i_plain",
            "g",
            "plain",
            Some(MultiplicityKind::Many),
            revision
        ),
        EditResult::Applied { .. }
    ));
    assert_eq!(
        core.element("plain")
            .expect("plain")
            .multiplicity_label_refusal,
        None
    );
    assert!(matches!(
        core.set_text("plain", TextField::MultiplicityLabel, "one per item"),
        EditResult::Applied { .. }
    ));
    assert!(matches!(
        core.set_uninstantiated("g", true, core.revision()),
        EditResult::Applied { .. }
    ));
    // Undo takes each back.
    for _ in 0..3 {
        assert!(matches!(core.undo(), EditResult::Applied { .. }));
    }
    assert!(!core.history().modified);
}

/// A recovery copy of `bytes` opened and edited: its JSON.
fn copy_of(bytes: &[u8]) -> Vec<u8> {
    let mut core = core();
    opened(&mut core, bytes);
    assert!(matches!(
        core.set_text("g", TextField::Name, "edited"),
        EditResult::Applied { .. }
    ));
    match core.recovery_copy("case.sacm.xmi", 0.0) {
        af_api::contract::RecoveryCopy::Keep { copy, .. } => copy.into_bytes(),
        other => panic!("setup: {other:?}"),
    }
}

#[test]
fn history_says_what_the_document_is_after_a_restore_an_undo_and_a_redo() {
    // A pattern's recovery copy restored over a case, and a case's over a
    // pattern: the history read with each revision follows (R24, TP19).
    let case = ARGUMENT.as_bytes().to_vec();
    let pattern = as_pattern(ARGUMENT).into_bytes();
    for (opened_as, restored, from, to) in [
        (&case, copy_of(&pattern), false, true),
        (&pattern, copy_of(&case), true, false),
    ] {
        let mut core = core();
        opened(&mut core, opened_as);
        assert_eq!(core.history().pattern.is_some(), from);
        assert!(matches!(
            core.restore(&restored),
            EditResult::Applied { .. }
        ));
        assert_eq!(core.history().pattern.is_some(), to, "restored");
        assert_eq!(core.is_pattern(), to);
        assert!(matches!(core.undo(), EditResult::Applied { .. }));
        assert_eq!(core.history().pattern.is_some(), from, "undone");
        assert!(matches!(core.redo(), EditResult::Applied { .. }));
        assert_eq!(core.history().pattern.is_some(), to, "redone");
    }
}

#[test]
fn a_new_pattern_has_nothing_to_undo_and_its_history_says_pattern() {
    let mut core = core();
    core.new_pattern("New pattern", "Main argument", "new-pattern", "0.1");
    let history = core.history();
    assert!(!history.can_undo);
    assert_eq!(
        history.pattern.and_then(|file| file.identifier),
        Some("new-pattern".to_owned())
    );
    // Undo is refused, and the pattern stays one.
    assert!(matches!(core.undo(), EditResult::Refused { .. }));
    assert!(core.history().pattern.is_some());
}
