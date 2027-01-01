//! The case's own name set through the core (W93, #1235): by a person, from
//! the Case Explorer, and by an agent's proposal, accepted or held stale.

use af_agent::{Answer, Refusal, Request};
use af_api::contract::{
    EditResult, ElementKind, OpenResult, ProposalState, ReviewProposal, WriteResult,
};
use af_api::{AgentContext, Core};
use af_layout::Style;

/// A case in English and Japanese, named in English.
const CASE: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name lang="en" content="New assurance case"/>
  <argumentPackage xmi:id="p"><name content="P"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G1">
      <name lang="ja" content="安全"/>
    </argumentElement>
  </argumentPackage>
</sacm:AssuranceCasePackage>"#;

fn opened(bytes: &[u8]) -> Core {
    let mut core = Core::without_fonts(Style::default(), "en");
    assert!(
        matches!(core.open(bytes), OpenResult::Opened { .. }),
        "setup"
    );
    core
}

fn written(core: &mut Core) -> String {
    match core.write() {
        WriteResult::Written { xmi, .. } => xmi,
        other => panic!("{other:?}"),
    }
}

fn applied(result: &EditResult) {
    assert!(matches!(result, EditResult::Applied { .. }), "{result:?}");
}

fn refused(result: &EditResult, code: &str) {
    assert!(
        matches!(result, EditResult::Refused { code: given } if given == code),
        "{code}: {result:?}"
    );
}

/// The case's row in the Case Explorer: its name and its language.
fn row(core: &Core) -> (Option<String>, Option<String>) {
    let case = core
        .packages()
        .into_iter()
        .find(|package| package.id == "case")
        .expect("the case's row");
    (case.name, case.name_language)
}

fn named(name: &str, language: Option<&str>) -> (Option<String>, Option<String>) {
    (Some(name.to_owned()), language.map(str::to_owned))
}

#[test]
fn issue_1235_the_case_is_named_in_one_undo_step_and_the_explorer_says_so() {
    let mut core = opened(CASE.as_bytes());
    let before = written(&mut core);
    let revision = core.revision();
    applied(&core.set_case_name("case", " Braking ", Some("en"), revision));
    assert_eq!(row(&core), named("Braking", Some("en")));
    assert_eq!(
        written(&mut core),
        before.replace("New assurance case", "Braking"),
        "the name alone changes"
    );
    // The same name again makes no undo step.
    let revision = core.revision();
    assert!(matches!(
        core.set_case_name("case", "Braking", Some("en"), revision),
        EditResult::Unchanged
    ));
    applied(&core.undo());
    assert_eq!(written(&mut core), before);
    assert!(!core.history().can_undo, "one step");
    applied(&core.redo());
    assert_eq!(row(&core), named("Braking", Some("en")));
    // LG6: typed in Japanese, it takes `ja`; with none named, its own stays.
    let revision = core.revision();
    applied(&core.set_case_name("case", "制動", Some("ja"), revision));
    assert_eq!(row(&core), named("制動", Some("ja")));
    let revision = core.revision();
    applied(&core.set_case_name("case", "制動装置", None, revision));
    assert_eq!(row(&core), named("制動装置", Some("ja")));
}

#[test]
fn a_case_name_is_refused_and_nothing_changes() {
    let mut core = opened(CASE.as_bytes());
    let before = written(&mut core);
    let revision = core.revision();
    refused(
        &core.set_case_name("case", "  ", Some("en"), revision),
        "AF-EDIT-131",
    );
    refused(
        &core.set_case_name("p", "Braking", None, revision),
        "AF-EDIT-130",
    );
    refused(
        &core.set_case_name("case", "Freins", Some("fr"), revision),
        "AF-EDIT-127",
    );
    refused(
        &core.set_case_name("case", "Braking", Some("en"), revision + 1),
        "AF-EDIT-009",
    );
    assert_eq!(core.revision(), revision);
    assert_eq!(written(&mut core), before);
    // A pattern's name is set with its description (W77).
    let pattern = CASE.replace(r#"xmi:id="case">"#, r#"xmi:id="case" isAbstract="true">"#);
    let mut core = opened(pattern.as_bytes());
    let revision = core.revision();
    refused(
        &core.set_case_name("case", "Braking", Some("en"), revision),
        "AF-EDIT-130",
    );
}

fn context() -> AgentContext<'static> {
    AgentContext {
        answerer: "file-1",
        case: "case.sacm.xmi",
        client: Some("Claude Code"),
        session: "s1",
        at: 1_764_000_000_000.0,
        mode: af_agent::modes::FILE,
    }
}

fn propose(
    core: &mut Core,
    command: &serde_json::Value,
    preview: bool,
) -> Result<af_agent::Proposed, Refusal> {
    let state = match core.answer(Request::CaseOverview, context()) {
        Ok(Answer::Overview(overview)) => {
            // Where an agent reads the id it names.
            assert!(
                overview
                    .packages
                    .iter()
                    .any(|package| package.name.ends_with("(AssuranceCasePackage, id case)")),
                "{:?}",
                overview.packages
            );
            overview.of.state
        }
        other => panic!("{other:?}"),
    };
    let asked = af_agent::ProposeRequest {
        commands: vec![af_agent::ProposedCommand(
            command.as_object().cloned().unwrap_or_default(),
        )],
        answers: Vec::new(),
        state,
        preview: Some(preview),
        reviewer: None,
        after: None,
        new_pattern: None,
        why: None,
    };
    match core.answer(Request::Propose(asked), context())? {
        Answer::Proposed(proposed) => Ok(proposed),
        other => panic!("{other:?}"),
    }
}

fn proposal(core: &Core) -> ReviewProposal {
    core.review().expect("a review").proposals.remove(0)
}

#[test]
fn an_agent_proposes_the_cases_name_and_the_user_accepts_it() {
    let mut core = opened(CASE.as_bytes());
    let before = written(&mut core);
    let command = serde_json::json!({
        "command": "setCaseName", "element": "case", "name": "制動", "language": "ja-JP"
    });
    let preview = propose(&mut core, &command, true).expect("previewed");
    // Nodes and lines alone are listed, as for a module renamed.
    assert!(preview.added.is_empty() && preview.changed.is_empty());
    assert!(core.review().expect("a review").proposals.is_empty());

    propose(&mut core, &command, false).expect("filed");
    assert_eq!(written(&mut core), before, "a proposal changes nothing");
    let filed = proposal(&core);
    let change = &filed.changes[0];
    assert_eq!(change.command, "setCaseName");
    assert_eq!(change.elements[0].id, "case");
    assert_eq!(change.texts, ["制動"]);
    // As the case writes its Japanese (LG7).
    assert_eq!(change.text_languages, [Some("ja".to_owned())]);

    applied(&core.accept_proposal(&filed.id, None, None, 2.0));
    assert_eq!(row(&core), named("制動", Some("ja")));
    applied(&core.undo());
    assert_eq!(written(&mut core), before);
}

#[test]
fn an_agents_name_for_the_case_is_refused_as_a_persons_is() {
    let mut core = opened(CASE.as_bytes());
    for (command, code) in [
        (
            serde_json::json!({ "command": "setCaseName", "element": "case", "name": " " }),
            "AF-EDIT-131",
        ),
        (
            serde_json::json!({ "command": "setCaseName", "element": "p", "name": "Braking" }),
            "AF-EDIT-130",
        ),
        (
            serde_json::json!({ "command": "setCaseName", "element": "case", "name": "Freins", "language": "fr" }),
            "AF-EDIT-127",
        ),
    ] {
        let refusal = propose(&mut core, &command, false).expect_err("refused");
        assert_eq!(refusal.code, "AF-REVIEW-028", "{refusal:?}");
        assert_eq!(refusal.arguments[..2], ["1".to_owned(), code.to_owned()]);
        assert!(af_agent::meanings::meaning(code).is_some(), "{code}");
    }
}

/// AU2: a proposal of the case's name is made again over a change of what
/// the case holds, and held stale over another name given it since.
#[test]
fn a_proposed_case_name_is_stale_only_when_the_case_was_named_since() {
    let mut core = opened(CASE.as_bytes());
    let command = serde_json::json!({
        "command": "setCaseName", "element": "case", "name": "Braking"
    });
    propose(&mut core, &command, false).expect("filed");
    let revision = core.revision();
    applied(&core.add(Some("G1"), ElementKind::Strategy, revision));
    assert_eq!(proposal(&core).state, ProposalState::Current);
    let revision = core.revision();
    applied(&core.set_case_name("case", "Brakes", None, revision));
    let held = proposal(&core);
    assert_eq!(held.state, ProposalState::Stale);
    assert_eq!(
        held.held.map(|held| held.code).as_deref(),
        Some("AF-REVIEW-030")
    );
}
