//! The description of a module, a contract module and the case through the
//! core (W102, #1358): read in the Case Explorer's packages, which Element
//! Properties shows with nothing selected, set by a person in one undo step
//! and by an agent's proposal, and refused as the core refuses an edit.

use af_agent::{Answer, Refusal, Request};
use af_api::contract::{EditResult, OpenResult, ReviewProposal, WriteResult};
use af_api::{AgentContext, Core};
use af_layout::Style;

/// Two modules, one with an interface, and the case described in English
/// and Japanese.
const CASE: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name lang="en" content="Brakes"/>
  <description xmi:id="d_case"><content><value lang="en" content="The braking system."/><value lang="ja" content="制動システム。"/></content></description>
  <argumentPackage xmi:id="vehicle"><name content="Vehicle"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G1"><name content="G1"/></argumentElement>
    <argumentElement xmi:type="sacm:ArgumentPackageInterface" xmi:id="api_vehicle" implements="vehicle"><name content="VehicleInterface"/></argumentElement>
  </argumentPackage>
  <argumentPackage xmi:id="braking"><name content="Braking"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G2"><name content="G2"/></argumentElement>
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

/// The package `id`'s description as the packages give it: each value's
/// `(lang, text)`, or `None` where it has no description to set.
fn description(core: &Core, id: &str) -> Option<Vec<(Option<String>, String)>> {
    let package = core
        .packages()
        .into_iter()
        .find(|package| package.id == id)
        .unwrap_or_else(|| panic!("no row {id}"));
    package.description.map(|text| {
        text.values
            .into_iter()
            .map(|value| (value.lang, value.text))
            .collect()
    })
}

fn pair(lang: &str, text: &str) -> (Option<String>, String) {
    (Some(lang.to_owned()), text.to_owned())
}

#[test]
fn w102_the_packages_give_each_describable_packages_description() {
    let core = opened(CASE.as_bytes());
    assert_eq!(
        description(&core, "case"),
        Some(vec![
            pair("en", "The braking system."),
            pair("ja", "制動システム。")
        ])
    );
    // No description yet: the empty fields, ready to type.
    assert_eq!(description(&core, "vehicle"), Some(Vec::new()));
    // An interface has none to set.
    assert_eq!(description(&core, "api_vehicle"), None);
}

#[test]
fn w102_a_modules_description_is_written_in_one_undo_step() {
    let mut core = opened(CASE.as_bytes());
    let before = written(&mut core);
    applied(&core.set_package_description("vehicle", "The vehicle, function by function.", "en"));
    assert_eq!(
        description(&core, "vehicle"),
        Some(vec![pair("en", "The vehicle, function by function.")])
    );
    // The same text again makes no undo step.
    assert!(matches!(
        core.set_package_description("vehicle", "The vehicle, function by function.", "en"),
        EditResult::Unchanged
    ));
    applied(&core.undo());
    assert_eq!(written(&mut core), before);
    assert!(!core.history().can_undo, "one step");
}

#[test]
fn w102_the_cases_japanese_is_written_beside_its_english_and_emptied_away() {
    let mut core = opened(CASE.as_bytes());
    // `ja-JP` is written as the case holds Japanese (LG7).
    applied(&core.set_package_description("case", "制動装置。", "ja-JP"));
    assert_eq!(
        description(&core, "case"),
        Some(vec![
            pair("en", "The braking system."),
            pair("ja", "制動装置。")
        ])
    );
    applied(&core.set_package_description("case", "", "ja"));
    applied(&core.set_package_description("case", "", "en"));
    // The last emptied removes it (#1307): no empty description is left.
    assert_eq!(description(&core, "case"), Some(Vec::new()));
    assert!(!written(&mut core).contains("d_case"));
}

#[test]
fn w102_a_package_description_is_refused_and_nothing_changes() {
    let mut core = opened(CASE.as_bytes());
    let before = written(&mut core);
    let revision = core.revision();
    refused(
        &core.set_package_description("api_vehicle", "Text.", "en"),
        "AF-EDIT-139",
    );
    refused(
        &core.set_package_description("G1", "Text.", "en"),
        "AF-EDIT-139",
    );
    refused(
        &core.set_package_description("vehicle", "Texte.", "fr"),
        "AF-EDIT-127",
    );
    assert_eq!(core.revision(), revision);
    assert_eq!(written(&mut core), before);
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

fn propose(core: &mut Core, command: &serde_json::Value) -> Result<af_agent::Proposed, Refusal> {
    propose_all(core, std::slice::from_ref(command))
}

fn propose_all(
    core: &mut Core,
    commands: &[serde_json::Value],
) -> Result<af_agent::Proposed, Refusal> {
    let state = match core.answer(Request::CaseOverview, context()) {
        Ok(Answer::Overview(overview)) => overview.of.state,
        other => panic!("{other:?}"),
    };
    let asked = af_agent::ProposeRequest {
        commands: commands
            .iter()
            .map(|command| {
                af_agent::ProposedCommand(command.as_object().cloned().unwrap_or_default())
            })
            .collect(),
        answers: Vec::new(),
        state,
        preview: Some(false),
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
fn w102_an_agent_proposes_a_modules_description_and_the_user_accepts_it() {
    let mut core = opened(CASE.as_bytes());
    let before = written(&mut core);
    let command = serde_json::json!({
        "command": "setPackageDescription", "element": "braking",
        "text": "制動、機能ごと。", "language": "ja-JP"
    });
    propose(&mut core, &command).expect("filed");
    assert_eq!(written(&mut core), before, "a proposal changes nothing");
    let filed = proposal(&core);
    let change = &filed.changes[0];
    assert_eq!(change.command, "setPackageDescription");
    assert_eq!(change.elements[0].id, "braking");
    assert_eq!(change.texts, ["制動、機能ごと。"]);
    assert_eq!(change.text_languages, [Some("ja".to_owned())]);
    applied(&core.accept_proposal(&filed.id, None, None, 2.0));
    assert_eq!(
        description(&core, "braking"),
        Some(vec![pair("ja", "制動、機能ごと。")])
    );
    applied(&core.undo());
    assert_eq!(written(&mut core), before);
}

#[test]
fn w102_an_agents_description_is_refused_as_a_persons_is() {
    let mut core = opened(CASE.as_bytes());
    let command = serde_json::json!({
        "command": "setPackageDescription", "element": "api_vehicle",
        "text": "Text.", "language": "en"
    });
    let refusal = propose(&mut core, &command).expect_err("refused");
    assert_eq!(refusal.code, "AF-REVIEW-028", "{refusal:?}");
    assert_eq!(
        refusal.arguments[..2],
        ["1".to_owned(), "AF-EDIT-139".to_owned()]
    );
    assert!(af_agent::meanings::meaning("AF-EDIT-139").is_some());
}

/// The change in words says a module or the case from the core's word, not
/// from whether the package has an identifier yet: a module the proposal
/// makes has none until it is accepted.
#[test]
fn w102_a_proposals_description_is_the_cases_only_for_the_case() {
    let mut core = opened(CASE.as_bytes());
    let commands = [
        serde_json::json!({ "command": "addModule", "beside": "vehicle", "name": "Steering", "as": "m" }),
        serde_json::json!({ "command": "setPackageDescription", "element": "$m",
            "text": "Steering.", "language": "en" }),
        serde_json::json!({ "command": "setPackageDescription", "element": "braking",
            "text": "Braking.", "language": "en" }),
        serde_json::json!({ "command": "setPackageDescription", "element": "case",
            "text": "The case.", "language": "en" }),
    ];
    propose_all(&mut core, &commands).expect("filed");
    let filed = proposal(&core);
    let the_case: Vec<_> = filed
        .changes
        .iter()
        .map(|change| (change.command.as_str(), change.the_case))
        .collect();
    assert_eq!(
        the_case,
        [
            ("addModule", false),
            ("setPackageDescription", false),
            ("setPackageDescription", false),
            ("setPackageDescription", true),
        ]
    );
}
