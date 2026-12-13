//! GSN's choice through the contract (pattern plan G5; R37, E14 and W83 to
//! W85 of the mapping record): a Goal's menu offers Add choice in a pattern
//! file, the choice is drawn as a diamond with its label and no arrowhead
//! into it, Element Properties gives its label and bound, and its removal
//! is offered in a case too, where adding one is refused.

use af_api::Core;
use af_api::contract::{
    Arrowhead, Decorator, EditResult, NodeKind, OpenResult, Shape, TextField, WriteResult,
};
use af_layout::{Fonts, Style};

fn testdata(name: &str) -> String {
    let path = format!("{}/../../testdata/sacm/{name}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"))
}

fn font(name: &str) -> Vec<u8> {
    let path = format!("{}/../../testdata/fonts/{name}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"))
}

fn opened(text: &str) -> Core {
    let fonts = Fonts::new(
        font("IBMPlexSans-Regular.ttf"),
        font("IBMPlexSans-SemiBold.ttf"),
        font("AFTestSansJP-Regular.ttf"),
        font("AFTestSansJP-SemiBold.ttf"),
        font("IBMPlexMono-Regular.ttf"),
    )
    .unwrap_or_else(|error| panic!("setup: {error:?}"));
    let mut core = Core::new(fonts, Style::default(), "en");
    match core.open(text.as_bytes()) {
        OpenResult::Opened { .. } => core,
        refused => panic!("setup: {refused:?}"),
    }
}

fn refused_with(result: EditResult, code: &str) {
    assert!(
        matches!(&result, EditResult::Refused { code: given } if given == code),
        "{result:?}"
    );
}

/// The `pattern-choice` fixture as a case: its root not abstract.
fn as_case() -> String {
    testdata("pattern-choice.sacm.xmi").replacen(r#" isAbstract="true""#, "", 1)
}

#[test]
fn a_choice_is_drawn_and_described_as_the_file_says() {
    let mut core = opened(&testdata("pattern-choice.sacm.xmi"));
    let diagram = core.diagram().expect("open").diagram;
    let choice = diagram
        .nodes
        .iter()
        .find(|node| node.id == "Ch1")
        .expect("Ch1");
    assert_eq!(choice.kind, NodeKind::Choice);
    assert!(matches!(choice.shape, Shape::Diamond { .. }));
    assert!(choice.decorators.iter().any(
        |decorator| matches!(decorator, Decorator::ChoiceLabel { label } if label.text == "1 of 3")
    ));
    let into = diagram
        .edges
        .iter()
        .find(|edge| edge.from == "G1" && edge.to == "Ch1")
        .expect("G1 to Ch1");
    assert_eq!(into.arrowhead, Arrowhead::None);
    // Element Properties: the label is the statement, its bound 1; it can
    // be removed and labelled; no choice is added below it.
    let details = core.element("Ch1").expect("Ch1");
    assert_eq!(details.kind, NodeKind::Choice);
    assert_eq!(details.statement.as_deref(), Some("1 of 3"));
    assert_eq!(details.choice_bound, Some(1));
    assert_eq!(details.choice_removal_refusal, None);
    assert_eq!(details.choice_label_refusal, None);
    assert_eq!(details.choice_refusal.as_deref(), Some("AF-EDIT-114"));
    // G2 is over two Goals: offered. G3's line goes to evidence, and G4
    // has none: each says why not.
    assert_eq!(core.element("G2").expect("G2").choice_refusal, None);
    assert_eq!(
        core.element("G3").expect("G3").choice_refusal.as_deref(),
        Some("AF-EDIT-111")
    );
    assert_eq!(
        core.element("G4").expect("G4").choice_refusal.as_deref(),
        Some("AF-EDIT-110")
    );
    assert_eq!(
        core.element("Sn1").expect("Sn1").choice_refusal.as_deref(),
        Some("AF-EDIT-021")
    );
    // A Goal is only removed from the choice's own menu.
    assert_eq!(core.element("G2").expect("G2").choice_removal_refusal, None);
}

#[test]
fn a_choice_is_added_labelled_saved_and_undone_through_the_contract() {
    let mut core = opened(&testdata("pattern-choice.sacm.xmi"));
    let revision = core.revision();
    // Asked at another revision: refused.
    refused_with(core.add_choice("G2", revision + 1), "AF-EDIT-009");
    let choice = match core.add_choice("G2", revision) {
        EditResult::Applied {
            element: Some(element),
            ..
        } => element,
        other => panic!("{other:?}"),
    };
    assert_eq!(core.revision(), revision + 1);
    let details = core.element(&choice).expect("the choice");
    assert_eq!(details.kind, NodeKind::Choice);
    assert_eq!(details.choice_bound, None, "no label: any number");
    // Its label, "1 of 2": the bound 1.
    assert!(matches!(
        core.set_text(&choice, TextField::Statement, "1 of 2"),
        EditResult::Applied { .. }
    ));
    assert_eq!(core.element(&choice).expect("choice").choice_bound, Some(1));
    // Its identifier and name are not set.
    refused_with(
        core.set_text(&choice, TextField::Identifier, "C1"),
        "AF-EDIT-114",
    );
    // Saved: it reads back as a choice with its bound.
    let xmi = match core.write() {
        WriteResult::Written { xmi, .. } => xmi,
        refused => panic!("{refused:?}"),
    };
    assert!(xmi.contains(r#"content="upperBound""#), "{xmi}");
    let again = opened(&xmi);
    let read = again.element(&choice).expect("read back");
    assert_eq!(read.kind, NodeKind::Choice);
    assert_eq!(read.choice_bound, Some(1));
    assert_eq!(read.statement.as_deref(), Some("1 of 2"));
    // Each a step of its own: undone, the label, then the choice.
    assert!(matches!(core.undo(), EditResult::Applied { .. }));
    assert_eq!(core.element(&choice).expect("choice").statement, None);
    assert!(matches!(core.undo(), EditResult::Applied { .. }));
    assert!(core.element(&choice).is_none());
    assert_eq!(core.element("G2").expect("G2").choice_refusal, None);
}

#[test]
fn a_case_refuses_adding_a_choice_and_offers_only_its_removal() {
    let mut core = opened(&as_case());
    let revision = core.revision();
    // The Goal's menu: refused as pattern notation.
    assert_eq!(
        core.element("G2").expect("G2").choice_refusal.as_deref(),
        Some("AF-EDIT-069")
    );
    refused_with(core.add_choice("G2", revision), "AF-EDIT-069");
    // The choice's label: only removed; the choice: removed.
    let details = core.element("Ch1").expect("Ch1");
    assert_eq!(details.choice_label_refusal.as_deref(), Some("AF-EDIT-069"));
    assert_eq!(details.choice_removal_refusal, None);
    refused_with(
        core.set_text("Ch1", TextField::Statement, "2 of 3"),
        "AF-EDIT-069",
    );
    assert_eq!(core.revision(), revision, "nothing changed");
    assert!(matches!(
        core.set_text("Ch1", TextField::Statement, ""),
        EditResult::Applied { .. }
    ));
    assert_eq!(core.element("Ch1").expect("Ch1").choice_bound, None);
    assert!(matches!(
        core.remove_choice("Ch1", core.revision()),
        EditResult::Applied { .. }
    ));
    assert!(core.element("Ch1").is_none());
    // The generic removal does not take a choice: Remove choice does.
    let mut core = opened(&as_case());
    refused_with(core.remove("Ch1", core.revision()), "AF-EDIT-114");
}

/// Decision 3 of #1188 (W91): a choice's own menu never offers its mark,
/// even where the command would make it: AF-GSN-012's repair of a ball on a
/// choice the file did not mark is offered, and marks it.
#[test]
fn a_choice_with_a_ball_and_no_mark_is_marked_only_by_the_repair() {
    let text = testdata("pattern-choice-ball.sacm.xmi")
        .replacen(
            r#"xmi:id="Ch1" isAbstract="true""#,
            r#"xmi:id="Ch1""#,
            1,
        )
        .replacen(
            r#"<taggedValue xmi:id="tv_Ch1_label"><key><value content="assuranceForge.gsn.multiplicity.label" /></key><content><value content="ic_Ch1_label" /></content></taggedValue>"#,
            "",
            1,
        );
    let start = text
        .find(r#"<implementationConstraint xmi:id="ic_Ch1_label">"#)
        .expect("setup: the label");
    let end = text[start..]
        .find("</implementationConstraint>")
        .expect("setup")
        + start
        + "</implementationConstraint>".len();
    let text = format!("{}{}", &text[..start], &text[end..]);
    let mut core = opened(&text);
    let details = core.element("Ch1").expect("Ch1");
    assert!(!details.uninstantiated, "setup: not marked");
    assert_eq!(
        details.uninstantiated_refusal.as_deref(),
        Some("AF-EDIT-114")
    );
    let problems = core.problems().expect("problems");
    let repair = problems
        .problems
        .iter()
        .filter(|problem| problem.code == "AF-GSN-012")
        .flat_map(|problem| problem.repairs.clone())
        .find(|repair| {
            matches!(
                repair,
                af_api::contract::ProblemRepair::MarkUninstantiated { .. }
            )
        })
        .expect("the repair");
    assert_eq!(
        repair,
        af_api::contract::ProblemRepair::MarkUninstantiated {
            element: "Ch1".to_owned(),
            refusal: None
        }
    );
    let revision = core.revision();
    assert!(matches!(
        core.set_uninstantiated("Ch1", true, revision),
        EditResult::Applied { .. }
    ));
    assert!(core.element("Ch1").expect("Ch1").uninstantiated);
}
