//! A new case (W51), opened by the core as a file is: one top-level Goal G1
//! in an argument package of an assurance case package, saved until it is
//! changed, written as it was made, and answered to an agent as the open
//! case. A name the core cannot write refuses it with nothing left open.

use af_agent::{Answer, Request};
use af_api::contract::{EditResult, ElementKind, OpenResult, WriteResult};
use af_api::{AgentContext, Core};
use af_layout::Style;
use sacm::xmi::{self, Mode, ReadOptions};

/// A problem as listed: its code, its requirement and the identifiers it
/// is about.
type Listed<'a> = (&'a str, Option<&'a str>, Vec<Option<&'a str>>);

const CASE: &str = "New assurance case";
const PACKAGE: &str = "Main argument";

fn new_case() -> (Core, u32) {
    let mut core = Core::without_fonts(Style::default(), "en");
    match core.new_case(CASE, PACKAGE) {
        OpenResult::Opened {
            revision,
            nodes,
            edges,
            view_codes,
            ..
        } => {
            assert_eq!((nodes, edges, view_codes), (1, 0, 0));
            (core, revision)
        }
        OpenResult::Refused(refusal) => panic!("refused: {refusal:?}"),
    }
}

fn written(core: &mut Core) -> String {
    match core.write() {
        WriteResult::Written { xmi, .. } => xmi,
        WriteResult::Refused { code } => panic!("not written: {code}"),
    }
}

#[test]
fn a_new_case_opens_as_one_goal_g1_saved_until_it_changes() {
    let (core, revision) = new_case();
    let history = core.history();
    assert_eq!(history.revision, revision);
    assert!(!history.modified, "nothing to lose until it changes");
    assert!(!history.can_undo);
    let outline = core.outline().expect("an outline");
    assert_eq!(outline.rows.len(), 1);
    assert_eq!(outline.rows[0].identifier, "G1");
    let goal = outline.rows[0].id.clone();
    let details = core.element(&goal).expect("G1's details");
    assert_eq!(details.identifier, "G1");
    assert_eq!(details.name.as_deref().unwrap_or(""), "");
    assert_eq!(details.statement.as_deref().unwrap_or(""), "");
    // One argument package, named as the interface gave it.
    let packages = core.packages();
    assert!(
        packages
            .iter()
            .any(|package| package.name.as_deref() == Some(PACKAGE)),
        "{packages:?}"
    );
}

#[test]
fn a_new_case_has_no_problem_but_what_an_undeveloped_goal_has() {
    let (mut core, _) = new_case();
    let problems = core.problems().expect("a list");
    // libSACM read and validated it without a word, the diagram draws all
    // of it, and the GSN checks and the registers find nothing. What is
    // left is SCCG's pre-check candidate of a claim with nothing below it:
    // information, about G1, which building under it answers.
    let listed: Vec<Listed<'_>> = problems
        .problems
        .iter()
        .map(|problem| {
            (
                problem.code.as_str(),
                problem.requirement.as_deref(),
                problem
                    .elements
                    .iter()
                    .map(|element| element.identifier.as_deref())
                    .collect(),
            )
        })
        .collect();
    assert_eq!(
        listed,
        vec![("check-evidence-trace", Some("EV.1"), vec![Some("G1")])]
    );
    assert_eq!(
        (problems.counts.errors, problems.counts.warnings),
        (0, 0),
        "{:?}",
        problems.counts
    );
}

#[test]
fn a_new_case_writes_as_it_was_made_and_reads_back() {
    let (mut core, _) = new_case();
    let first = written(&mut core);
    let read = xmi::read(
        first.as_bytes(),
        &ReadOptions::default().with_mode(Mode::Strict),
    )
    .unwrap_or_else(|error| panic!("{error:?}"));
    assert!(read.diagnostics().is_empty());
    // Opened again from what was written, it writes the same bytes.
    let mut again = Core::without_fonts(Style::default(), "en");
    assert!(matches!(
        again.open(first.as_bytes()),
        OpenResult::Opened { .. }
    ));
    assert_eq!(written(&mut again), first);
    // Two new cases are the same case.
    let (mut other, _) = new_case();
    assert_eq!(written(&mut other), first);
}

#[test]
fn the_user_builds_under_g1_and_undo_takes_it_back() {
    let (mut core, revision) = new_case();
    let goal = core.outline().expect("outline").rows[0].id.clone();
    let added = core.add(Some(&goal), ElementKind::Strategy, revision);
    assert!(matches!(added, EditResult::Applied { .. }), "{added:?}");
    assert!(core.history().modified);
    assert!(matches!(core.undo(), EditResult::Applied { .. }));
    assert!(!core.history().modified, "back to the new case");
}

#[test]
fn an_agent_sees_the_new_case_as_the_open_case() {
    let (mut core, _) = new_case();
    let context = AgentContext {
        answerer: "app-1",
        case: "New case.sacm.xmi",
        client: Some("Claude Code"),
        session: "s1",
        at: 1_764_000_000_000.0,
        mode: af_agent::modes::APPLICATION,
    };
    let Ok(Answer::Overview(overview)) = core.answer(Request::CaseOverview, context) else {
        panic!("no overview");
    };
    assert_eq!(overview.of.case, "New case.sacm.xmi");
    assert!(
        overview
            .nodes
            .iter()
            .any(|count| count.name == "goal" && count.count == 1),
        "{:?}",
        overview.nodes
    );
    assert_eq!(overview.findings_open, 0);
}

#[test]
fn a_name_the_core_cannot_write_refuses_the_new_case_and_leaves_nothing_open() {
    let mut core = Core::without_fonts(Style::default(), "en");
    assert!(matches!(
        core.new_case(CASE, PACKAGE),
        OpenResult::Opened { .. }
    ));
    let before = core.revision();
    // U+0001 is no character an XML 1.0 file can hold.
    match core.new_case("New\u{1}case", PACKAGE) {
        OpenResult::Refused(refusal) => {
            assert_eq!(refusal.code, "AF-NEW-001");
            // Why, as a code: a character a file cannot hold.
            assert_eq!(refusal.arguments.len(), 1);
            assert_eq!(refusal.arguments[0].name, "cause");
            assert_eq!(
                refusal.arguments[0].value,
                af_api::contract::ArgumentValue::Text("AF-EDIT-045".to_owned())
            );
        }
        OpenResult::Opened { .. } => panic!("opened"),
    }
    assert!(
        !core.is_open(),
        "what was open is closed, as a refused file"
    );
    assert!(core.revision() > before);
}
