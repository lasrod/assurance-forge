//! A `Resource` nothing cites, removed (W52; issue #674): offered as the
//! repair of its AF-REG-003 problem, made at the revision it was offered at,
//! taken back by undo, written strictly, and proposed by an agent.

use af_agent::{Answer, ProposeRequest, ProposedCommand, Request};
use af_api::contract::{EditResult, OpenResult, Problem, ProblemRepair, WriteResult};
use af_api::{AgentContext, Core};
use af_layout::Style;

fn opened() -> Core {
    let path = format!(
        "{}/../../testdata/sacm/problems-registers.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"));
    let mut core = Core::without_fonts(Style::default(), "en");
    assert!(
        matches!(core.open(&bytes), OpenResult::Opened { .. }),
        "setup"
    );
    core
}

/// The sample, with `metadata` at the top of the file, under `xmi:XMI`.
fn opened_with(metadata: &str) -> Core {
    let path = format!(
        "{}/../../testdata/sacm/problems-registers.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    let text =
        std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"));
    let body = text
        .find("?>")
        .map_or(text.as_str(), |at| &text[at + 2..])
        .trim_start();
    let wrapped = format!(
        r#"<xmi:XMI xmlns:xmi="http://www.omg.org/spec/XMI/20131001">{metadata}{body}</xmi:XMI>"#
    );
    let mut core = Core::without_fonts(Style::default(), "en");
    assert!(
        matches!(core.open(wrapped.as_bytes()), OpenResult::Opened { .. }),
        "setup"
    );
    core
}

fn uncited(core: &mut Core) -> Vec<Problem> {
    core.problems()
        .unwrap_or_else(|| panic!("problems"))
        .problems
        .into_iter()
        .filter(|problem| problem.code == "AF-REG-003")
        .collect()
}

fn written(core: &mut Core) -> String {
    match core.write() {
        WriteResult::Written { xmi, .. } => xmi,
        other => panic!("{other:?}"),
    }
}

#[test]
fn w52_each_uncited_resource_offers_its_removal_which_undo_takes_back() {
    let mut core = opened();
    let before = written(&mut core);
    let problems = uncited(&mut core);
    let offered: Vec<&ProblemRepair> = problems
        .iter()
        .flat_map(|problem| &problem.repairs)
        .collect();
    assert_eq!(
        offered,
        ["RES_old", "RES_unnamed"]
            .map(|resource| ProblemRepair::RemoveResource {
                resource: resource.to_owned(),
                refusal: None,
            })
            .iter()
            .collect::<Vec<_>>()
    );
    // Made at the revision offered; at another, refused.
    let revision = core.revision();
    assert!(matches!(
        core.remove_resource("RES_old", revision + 1),
        EditResult::Refused { code } if code == "AF-EDIT-009"
    ));
    let EditResult::Applied { deleted, .. } = core.remove_resource("RES_old", revision) else {
        panic!("not removed");
    };
    assert_eq!(deleted, ["RES_old"]);
    let after = written(&mut core);
    assert!(!after.contains("RES_old") && !after.contains("reports/old.pdf"));
    let left: Vec<String> = uncited(&mut core)
        .into_iter()
        .map(|problem| problem.elements[0].id.clone())
        .collect();
    assert_eq!(left, ["RES_unnamed"]);
    // Gone again, it is refused with why.
    assert!(matches!(
        core.remove_resource("RES_old", core.revision()),
        EditResult::Refused { code } if code == "AF-EVID-006"
    ));
    // One something cites is refused, and offers nothing.
    assert!(matches!(
        core.remove_resource("RES_tests", core.revision()),
        EditResult::Refused { code } if code == "AF-EVID-007"
    ));
    assert!(!matches!(core.undo(), EditResult::Refused { .. }));
    assert_eq!(
        written(&mut core),
        before,
        "undo did not give back the file"
    );
}

fn context() -> AgentContext<'static> {
    AgentContext {
        answerer: "file-1",
        case: "problems-registers.sacm.xmi",
        client: Some("Claude Code"),
        session: "s1",
        at: 1_764_000_000_000.0,
        mode: af_agent::modes::FILE,
    }
}

fn propose(core: &mut Core, command: serde_json::Value, preview: bool) -> Answer {
    let Ok(Answer::Overview(overview)) = core.answer(Request::CaseOverview, context()) else {
        panic!("overview");
    };
    let commands = vec![ProposedCommand(
        command.as_object().cloned().unwrap_or_default(),
    )];
    core.answer(
        Request::Propose(ProposeRequest {
            commands,
            answers: Vec::new(),
            state: overview.of.state,
            preview: Some(preview),
            reviewer: None,
            after: None,
            new_pattern: None,
            why: None,
        }),
        context(),
    )
    .unwrap_or_else(|refusal| panic!("{refusal:?}"))
}

#[test]
fn w52_an_agent_proposes_removing_a_resource_and_the_user_accepts_it() {
    let mut core = opened();
    let before = written(&mut core);
    let remove = serde_json::json!({ "command": "removeResource", "resource": "RES_old" });
    let Answer::Proposed(preview) = propose(&mut core, remove.clone(), true) else {
        panic!("preview");
    };
    assert_eq!(preview.proposal, None);
    assert_eq!(preview.created, [Vec::<String>::new()]);
    let Answer::Proposed(filed) = propose(&mut core, remove, false) else {
        panic!("filed");
    };
    let id = filed.proposal.unwrap_or_else(|| panic!("no proposal"));
    // Nothing is applied until the user accepts.
    assert_eq!(written(&mut core), before);
    let accepted = core.accept_proposal(&id, None, None, 1_764_000_000_001.0);
    assert!(
        matches!(accepted, EditResult::Applied { .. }),
        "{accepted:?}"
    );
    assert!(!written(&mut core).contains("RES_old"));
    assert!(!matches!(core.undo(), EditResult::Refused { .. }));
    assert_eq!(written(&mut core), before);
}

#[test]
fn w52_a_proposal_removing_a_cited_resource_is_refused_with_the_rules_code() {
    let mut core = opened();
    let Ok(Answer::Overview(overview)) = core.answer(Request::CaseOverview, context()) else {
        panic!("overview");
    };
    // Sn1 cites RES_tests.
    let refused = core
        .answer(
            Request::Propose(ProposeRequest {
                commands: vec![ProposedCommand(
                    serde_json::json!({ "command": "removeResource", "resource": "RES_tests" })
                        .as_object()
                        .cloned()
                        .unwrap_or_default(),
                )],
                answers: Vec::new(),
                state: overview.of.state,
                preview: Some(true),
                reviewer: None,
                after: None,
                new_pattern: None,
                why: None,
            }),
            context(),
        )
        .err()
        .unwrap_or_else(|| panic!("answered"));
    assert_eq!(refused.code, "AF-REVIEW-028");
    assert!(
        refused
            .arguments
            .iter()
            .any(|argument| argument == "AF-EVID-007"),
        "{refused:?}"
    );
    let said = af_agent::refusal_meaning(&refused).unwrap_or_default();
    assert!(
        said.contains("AF-EVID-007: Something in the case refers to the resource"),
        "{said}"
    );
}

#[test]
fn w52_a_resource_xmi_metadata_names_is_offered_refused_as_its_removal_is() {
    // #802: the repair the problem list offers says what the removal says.
    let mut core = opened_with(r#"<xmi:Add addition="RES_old"/>"#);
    let offered: Vec<ProblemRepair> = uncited(&mut core)
        .into_iter()
        .flat_map(|problem| problem.repairs)
        .collect();
    assert_eq!(
        offered,
        [
            ProblemRepair::RemoveResource {
                resource: "RES_old".to_owned(),
                refusal: Some("AF-EVID-007".to_owned()),
            },
            ProblemRepair::RemoveResource {
                resource: "RES_unnamed".to_owned(),
                refusal: None,
            },
        ]
    );
    let revision = core.revision();
    assert!(matches!(
        core.remove_resource("RES_old", revision),
        EditResult::Refused { code } if code == "AF-EVID-007"
    ));
    assert_eq!(core.revision(), revision);
    assert!(matches!(
        core.remove_resource("RES_unnamed", revision),
        EditResult::Applied { .. }
    ));
}
