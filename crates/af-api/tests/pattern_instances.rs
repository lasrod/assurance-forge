//! The case's checks of a pattern's use through the contract (pattern
//! templates plan, T5; R36, W82 and AF-GSN-033 of the mapping record):
//! Element Properties of an instance names its pattern, version and
//! element; a token left in an instance is a problem; and the copy is
//! removed from the Case Explorer, or by a proposal, only while no
//! instance names it.

use af_agent::{Answer, Request};
use af_api::contract::{
    ArgumentValue, EditResult, OpenResult, PatternBall, PatternUseAsk, PatternValue,
    ProblemSeverity, TextField,
};
use af_api::{AgentContext, Core};
use af_layout::{Fonts, Style};

fn testdata(name: &str) -> String {
    let path = format!("{}/../../testdata/sacm/{name}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"))
}

fn fonts() -> Fonts {
    let font = |name: &str| {
        let path = format!("{}/../../testdata/fonts/{name}", env!("CARGO_MANIFEST_DIR"));
        std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"))
    };
    Fonts::new(
        font("IBMPlexSans-Regular.ttf"),
        font("IBMPlexSans-SemiBold.ttf"),
        font("AFTestSansJP-Regular.ttf"),
        font("AFTestSansJP-SemiBold.ttf"),
        font("IBMPlexMono-Regular.ttf"),
    )
    .unwrap_or_else(|error| panic!("setup: {error:?}"))
}

fn value(token: &str, value: &str) -> PatternValue {
    PatternValue {
        token: token.to_owned(),
        value: value.to_owned(),
    }
}

/// A new case, drawn with the fonts, with `pattern-use.sacm.xmi` used on its G1, with `commands`
/// as G2's instances and A1 included or not; the SACM ids of G1 and of the
/// copy.
fn used(commands: &[&str], assumption: bool) -> (Core, String, String) {
    used_of(&testdata("pattern-use.sacm.xmi"), commands, assumption)
}

/// As [`used`], with the pattern `pattern` in place of `pattern-use.sacm.xmi`.
fn used_of(pattern: &str, commands: &[&str], assumption: bool) -> (Core, String, String) {
    let mut core = Core::new(fonts(), Style::default(), "en");
    assert!(
        matches!(
            core.new_case("Shell case", "Main argument"),
            OpenResult::Opened { .. }
        ),
        "setup"
    );
    let goal = core
        .outline()
        .expect("open")
        .rows
        .first()
        .map(|row| row.id.clone())
        .expect("G1");
    let ask = PatternUseAsk {
        goal: Some(goal.clone()),
        values: vec![value("{list}", "the shell's command table")],
        balls: vec![
            PatternBall::Optional {
                element: "A1".to_owned(),
                within: Vec::new(),
                included: assumption,
            },
            PatternBall::Many {
                element: "G2".to_owned(),
                within: Vec::new(),
                instances: commands
                    .iter()
                    .map(|command| vec![value("{command}", command)])
                    .collect(),
            },
        ],
        choices: Vec::new(),
        take_statement: true,
        instantiate: false,
    };
    let revision = core.revision();
    assert!(
        matches!(
            core.use_pattern(pattern, &ask, revision),
            EditResult::Applied { .. }
        ),
        "used"
    );
    let copy = core
        .packages()
        .into_iter()
        .find(|package| package.pattern && package.kind == "AssuranceCasePackage")
        .map(|package| package.id)
        .expect("the copy");
    (core, goal, copy)
}

/// The SACM id of the row of the outline whose identifier is `identifier`.
fn row(core: &Core, identifier: &str) -> String {
    core.outline()
        .expect("open")
        .rows
        .into_iter()
        .find(|row| row.identifier == identifier)
        .map(|row| row.id)
        .unwrap_or_else(|| panic!("no {identifier}"))
}

fn copy_refusal(core: &Core, copy: &str) -> Option<String> {
    core.packages()
        .into_iter()
        .find(|package| package.id == copy)
        .expect("the copy's row")
        .removal_refusal
}

#[test]
fn element_properties_of_an_instance_name_its_pattern_version_and_element() {
    let (core, goal, copy) = used(&["open_case"], true);
    // G2, the instance of the copy's G2.
    let details = core.element(&row(&core, "G2")).expect("details");
    let instance = details.instance.expect("an instance");
    assert_eq!(instance.package, copy);
    assert_eq!(instance.name.as_deref(), Some("Argument over each command"));
    assert_eq!(
        instance.identifier.as_deref(),
        Some("argument-over-each-command")
    );
    assert_eq!(instance.version.as_deref(), Some("1.1"));
    assert_eq!(instance.element_identifier, "G2");
    // G1 stands for the pattern's concrete top: no instance.
    assert_eq!(core.element(&goal).expect("details").instance, None);
}

#[test]
fn a_token_left_in_an_instance_is_a_warning_with_no_repair() {
    let (mut core, _, _) = used(&["open_case"], true);
    let codes = |core: &mut Core| -> Vec<String> {
        core.problems()
            .expect("open")
            .problems
            .into_iter()
            .map(|problem| problem.code)
            .collect()
    };
    assert!(!codes(&mut core).contains(&"AF-GSN-033".to_owned()));
    let g2 = row(&core, "G2");
    assert!(matches!(
        core.set_text(
            &g2,
            TextField::Statement,
            "{command} checks its arguments and acts only on the open case."
        ),
        EditResult::Applied { .. }
    ));
    let problems = core.problems().expect("open").problems;
    let left = problems
        .iter()
        .find(|problem| problem.code == "AF-GSN-033")
        .expect("AF-GSN-033");
    assert_eq!(left.severity, ProblemSeverity::Warning);
    assert_eq!(left.requirement.as_deref(), Some("GSN3-PAT-014"));
    assert_eq!(left.elements[0].id, g2);
    assert_eq!(left.elements[0].identifier.as_deref(), Some("G2"));
    assert_eq!(left.arguments[0].name, "tokens");
    assert_eq!(
        left.arguments[0].value,
        ArgumentValue::Text("{command}".to_owned())
    );
    assert!(left.repairs.is_empty(), "{:?}", left.repairs);
}

#[test]
fn the_copy_is_removed_only_while_no_instance_names_it() {
    let (mut core, _, copy) = used(&["open_case"], true);
    assert_eq!(copy_refusal(&core, &copy).as_deref(), Some("AF-EDIT-106"));
    let revision = core.revision();
    assert_eq!(
        core.remove_pattern(&copy, revision),
        EditResult::Refused {
            code: "AF-EDIT-106".to_owned()
        }
    );
    assert_eq!(core.revision(), revision);

    // A use that builds no instance leaves the copy free.
    let (mut core, _, copy) = used(&[], false);
    assert_eq!(copy_refusal(&core, &copy), None);
    // The copy shown: after its removal, the case is.
    assert!(core.show_package(Some(&copy)));
    let revision = core.revision();
    assert_eq!(
        core.remove_pattern(&copy, revision + 1),
        EditResult::Refused {
            code: "AF-EDIT-009".to_owned()
        }
    );
    assert!(matches!(
        core.remove_pattern(&copy, revision),
        EditResult::Applied { .. }
    ));
    assert!(core.packages().iter().all(|package| !package.pattern));
    assert_eq!(core.diagram().expect("a diagram").package, None);
    // One undo step brings it back.
    assert!(matches!(core.undo(), EditResult::Applied { .. }));
    assert_eq!(copy_refusal(&core, &copy), None);
    // What is no pattern package is not removed as one.
    let case_row = core
        .packages()
        .into_iter()
        .find(|package| !package.pattern)
        .map(|package| package.id)
        .expect("the case's row");
    let revision = core.revision();
    assert_eq!(
        core.remove_pattern(&case_row, revision),
        EditResult::Refused {
            code: "AF-EDIT-107".to_owned()
        }
    );
}

/// #880 (b): the Goal a use was made on, standing for the pattern's
/// uninstantiated top, does not keep the copy: the Case Explorer offers
/// Remove Pattern, which unlinks the Goal in the same step, and one undo
/// links it again.
#[test]
fn the_goal_standing_for_the_top_does_not_keep_the_copy() {
    let pattern = testdata("pattern-use.sacm.xmi").replacen(
        r#"xmi:id="G1">"#,
        r#"xmi:id="G1" isAbstract="true">"#,
        1,
    );
    let (mut core, goal, copy) = used_of(&pattern, &[], false);
    assert!(
        core.element(&goal).expect("details").instance.is_some(),
        "setup: G1 an instance of the copy's top"
    );
    assert_eq!(copy_refusal(&core, &copy), None);
    let revision = core.revision();
    let EditResult::Applied {
        changed, deleted, ..
    } = core.remove_pattern(&copy, revision)
    else {
        panic!("removed");
    };
    assert!(changed.contains(&goal), "{changed:?}");
    assert!(deleted.contains(&copy), "{deleted:?}");
    assert!(core.packages().iter().all(|package| !package.pattern));
    assert!(core.element(&goal).expect("details").instance.is_none());
    assert!(matches!(core.undo(), EditResult::Applied { .. }));
    assert!(core.element(&goal).expect("details").instance.is_some());
    assert_eq!(copy_refusal(&core, &copy), None);
}

fn context() -> AgentContext<'static> {
    AgentContext {
        answerer: "file-1",
        case: "shell.sacm",
        client: Some("Claude Code"),
        session: "s1",
        at: 1_764_000_000_000.0,
        mode: af_agent::modes::FILE,
    }
}

#[test]
fn an_agent_proposes_the_copys_removal_named_by_its_pattern() {
    let (mut core, _, copy) = used(&[], false);
    let Ok(Answer::Overview(overview)) = core.answer(Request::CaseOverview, context()) else {
        panic!("overview");
    };
    let command = serde_json::json!({ "command": "removePattern", "element": copy });
    let proposed = core.answer(
        Request::Propose(af_agent::ProposeRequest {
            commands: vec![af_agent::ProposedCommand(
                command.as_object().cloned().unwrap_or_default(),
            )],
            answers: Vec::new(),
            state: overview.of.state,
            preview: Some(false),
            reviewer: None,
            after: None,
            new_pattern: None,
            why: None,
        }),
        context(),
    );
    let Ok(Answer::Proposed(filed)) = proposed else {
        panic!("{proposed:?}");
    };
    let id = filed.proposal.expect("filed");
    assert!(core.packages().iter().any(|package| package.pattern));
    let review = core.review().expect("a review");
    let change = &review.proposals[0].changes[0];
    assert_eq!(change.command, "removePattern");
    assert_eq!(change.texts, ["Argument over each command", "1.1"]);
    assert!(matches!(
        core.accept_proposal(&id, None, None, 1_764_000_000_001.0),
        EditResult::Applied { .. }
    ));
    assert!(core.packages().iter().all(|package| !package.pattern));
}

/// #1770: a token left in a line's description is the line's, named by the
/// nodes it joins, whose relationship has no identifier.
#[test]
fn issue_1770_a_line_with_a_token_left_is_named_by_its_nodes() {
    let (mut core, _, _) = used(&["open_case"], true);
    let g2 = row(&core, "G2");
    let line = core
        .diagram()
        .expect("open")
        .diagram
        .edges
        .iter()
        .find(|edge| edge.to == g2)
        .map(|edge| edge.relationship.clone())
        .expect("a line");
    assert!(matches!(
        core.set_text_in(&line, TextField::Statement, "Complete by {list}.", "en"),
        EditResult::Applied { .. }
    ));
    let problems = core.problems().expect("open").problems;
    let left = problems
        .iter()
        .find(|problem| problem.code == "AF-GSN-033")
        .expect("AF-GSN-033");
    assert_eq!(left.elements[0].id, line);
    assert_eq!(left.elements[0].identifier.as_deref(), Some("G1 – S1, G2"));
}
