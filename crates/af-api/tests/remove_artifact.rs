//! An `Artifact` nothing cites, removed (W103; issue #1380): removing a
//! Solution leaves what it cited, which becomes an AF-REG-005 problem whose
//! repair removes it, at the revision it was offered at, in one step undo
//! takes back; refused while anything refers to it; and proposed by an
//! agent.

use af_agent::{Answer, ProposeRequest, ProposedCommand, Request};
use af_api::contract::{EditResult, OpenResult, Problem, ProblemRepair, WriteResult};
use af_api::{AgentContext, Core};
use af_layout::Style;

/// Sn1 and Sn2 both cite `A_shared`; Sn2 alone cites `A_own`; `A_lone`
/// is cited by nothing, and `A_from` and `A_to` only by a relationship.
const CASE: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="p"><name content="P"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G1"><name content="G1"/><description><content><value lang="en" content="The brakes are safe."/></content></description></argumentElement>
    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="Sn1" referencedArtifactElement="A_shared"><name content="Sn1"/></argumentElement>
    <argumentElement xmi:type="sacm:ArtifactReference" xmi:id="Sn2" referencedArtifactElement="A_shared A_own"><name content="Sn2"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="AE1" source="Sn1" target="G1"><name content="AE1"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="AE2" source="Sn2" target="G1"><name content="AE2"/></argumentElement>
  </argumentPackage>
  <artifactPackage xmi:id="a"><name content="A"/>
    <artifactElement xmi:type="sacm:Artifact" xmi:id="A_shared" version="2"><name lang="en" content="Test report"/></artifactElement>
    <artifactElement xmi:type="sacm:Artifact" xmi:id="A_own" version="1"><name lang="en" content="Rig log"/><description><content><value lang="en" content="Kept for the audit."/></content></description></artifactElement>
    <artifactElement xmi:type="sacm:Artifact" xmi:id="A_lone"><name content=""/></artifactElement>
    <artifactElement xmi:type="sacm:Artifact" xmi:id="A_from"><name content="Plan"/></artifactElement>
    <artifactElement xmi:type="sacm:Artifact" xmi:id="A_to"><name content="Review"/></artifactElement>
    <artifactElement xmi:type="sacm:ArtifactAssetRelationship" xmi:id="rel" source="A_from" target="A_to"><name content="Reviewed by"/></artifactElement>
  </artifactPackage>
</sacm:AssuranceCasePackage>"#;

fn opened() -> Core {
    let mut core = Core::without_fonts(Style::default(), "en");
    let opened = core.open(CASE.as_bytes());
    assert!(matches!(opened, OpenResult::Opened { .. }), "{opened:?}");
    core
}

fn uncited(core: &mut Core) -> Vec<Problem> {
    core.problems()
        .unwrap_or_else(|| panic!("problems"))
        .problems
        .into_iter()
        .filter(|problem| problem.code == "AF-REG-005")
        .collect()
}

fn named(problems: &[Problem]) -> Vec<&str> {
    problems
        .iter()
        .map(|problem| problem.elements[0].id.as_str())
        .collect()
}

fn written(core: &mut Core) -> String {
    match core.write() {
        WriteResult::Written { xmi, .. } => xmi,
        other => panic!("{other:?}"),
    }
}

#[test]
fn w103_a_removed_solution_leaves_its_artifact_which_its_problem_removes() {
    let mut core = opened();
    // Only the one nothing cites: not the cited ones, nor those a
    // relationship names.
    assert_eq!(named(&uncited(&mut core)), ["A_lone"]);
    // Sn2 removed: A_own, which it alone cited, stays, now cited by
    // nothing; A_shared, which Sn1 still cites, is no problem.
    let revision = core.revision();
    let removed = core.remove("Sn2", revision);
    assert!(matches!(removed, EditResult::Applied { .. }), "{removed:?}");
    assert!(written(&mut core).contains("A_own"));
    let problems = uncited(&mut core);
    assert_eq!(named(&problems), ["A_own", "A_lone"]);
    let own = &problems[0];
    assert_eq!(
        own.repairs,
        [ProblemRepair::RemoveArtifact {
            artifact: "A_own".to_owned(),
            refusal: None,
        }]
    );
    let before = written(&mut core);
    // Made at the revision offered; at another, refused.
    let revision = core.revision();
    assert!(matches!(
        core.remove_artifact("A_own", revision + 1),
        EditResult::Refused { code } if code == "AF-EDIT-009"
    ));
    let EditResult::Applied { deleted, .. } = core.remove_artifact("A_own", revision) else {
        panic!("not removed");
    };
    // With what it holds.
    assert_eq!(deleted.len(), 2, "{deleted:?}");
    assert!(deleted.contains(&"A_own".to_owned()));
    let after = written(&mut core);
    assert!(!after.contains("A_own") && !after.contains("Kept for the audit."));
    assert_eq!(named(&uncited(&mut core)), ["A_lone"]);
    // Gone again, it is refused with why; one something cites is refused.
    assert!(matches!(
        core.remove_artifact("A_own", core.revision()),
        EditResult::Refused { code } if code == "AF-EVID-013"
    ));
    for cited in ["A_shared", "A_from", "A_to"] {
        assert!(matches!(
            core.remove_artifact(cited, core.revision()),
            EditResult::Refused { code } if code == "AF-EVID-014"
        ));
    }
    // One undo step gives the file back.
    assert!(!matches!(core.undo(), EditResult::Refused { .. }));
    assert_eq!(
        written(&mut core),
        before,
        "undo did not give back the file"
    );
}

#[test]
fn w103_an_artifact_with_no_name_is_named_by_nothing_and_still_offered() {
    let mut core = opened();
    let problems = uncited(&mut core);
    assert_eq!(named(&problems), ["A_lone"]);
    // No name to quote: the interface words it by its id.
    assert!(
        problems[0].arguments.is_empty(),
        "{:?}",
        problems[0].arguments
    );
    assert_eq!(
        problems[0].repairs,
        [ProblemRepair::RemoveArtifact {
            artifact: "A_lone".to_owned(),
            refusal: None,
        }]
    );
}

#[test]
fn w103_metadata_naming_it_offers_the_removal_refused() {
    let body = CASE
        .find("?>")
        .map_or(CASE, |at| &CASE[at + 2..])
        .trim_start();
    let text = format!(
        r#"<xmi:XMI xmlns:xmi="http://www.omg.org/spec/XMI/20131001"><xmi:Add addition="A_lone"/>{body}</xmi:XMI>"#
    );
    let mut core = Core::without_fonts(Style::default(), "en");
    assert!(matches!(
        core.open(text.as_bytes()),
        OpenResult::Opened { .. }
    ));
    let offered: Vec<ProblemRepair> = uncited(&mut core)
        .into_iter()
        .flat_map(|problem| problem.repairs)
        .collect();
    assert_eq!(
        offered,
        [ProblemRepair::RemoveArtifact {
            artifact: "A_lone".to_owned(),
            refusal: Some("AF-EVID-014".to_owned()),
        }]
    );
    let revision = core.revision();
    assert!(matches!(
        core.remove_artifact("A_lone", revision),
        EditResult::Refused { code } if code == "AF-EVID-014"
    ));
    assert_eq!(core.revision(), revision);
}

fn context() -> AgentContext<'static> {
    AgentContext {
        answerer: "file-1",
        case: "artifacts.sacm.xmi",
        client: Some("Claude Code"),
        session: "s1",
        at: 1_764_000_000_000.0,
        mode: af_agent::modes::FILE,
    }
}

fn propose(
    core: &mut Core,
    command: serde_json::Value,
    preview: bool,
) -> Result<Answer, af_agent::Refusal> {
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
}

#[test]
fn w103_an_agent_proposes_removing_an_artifact_and_the_user_accepts_it() {
    let mut core = opened();
    let before = written(&mut core);
    let remove = serde_json::json!({ "command": "removeArtifact", "artifact": "A_lone" });
    let Ok(Answer::Proposed(filed)) = propose(&mut core, remove, false) else {
        panic!("filed");
    };
    let id = filed.proposal.unwrap_or_else(|| panic!("no proposal"));
    assert_eq!(written(&mut core), before);
    let accepted = core.accept_proposal(&id, None, None, 1_764_000_000_001.0);
    assert!(
        matches!(accepted, EditResult::Applied { .. }),
        "{accepted:?}"
    );
    assert!(!written(&mut core).contains("A_lone"));
    assert!(!matches!(core.undo(), EditResult::Refused { .. }));
    assert_eq!(written(&mut core), before);

    // One something cites is refused with the rule's code and its meaning.
    let refused = propose(
        &mut core,
        serde_json::json!({ "command": "removeArtifact", "artifact": "A_shared" }),
        true,
    )
    .err()
    .unwrap_or_else(|| panic!("answered"));
    assert_eq!(refused.code, "AF-REVIEW-028");
    let said = af_agent::refusal_meaning(&refused).unwrap_or_default();
    assert!(
        said.contains("AF-EVID-014: Something in the case refers to the artifact"),
        "{said}"
    );
}

#[test]
fn w103_a_case_linked_with_another_file_reports_no_artifact_and_refuses_the_removal() {
    // Sn3 cites a report in another file, which may cite this case's
    // artifacts back by href, read or not: nothing here can show it does
    // not (SF5).
    let linked = CASE.replace(
        r#"<argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="AE1""#,
        r#"<argumentElement xmi:type="sacm:ArtifactReference" xmi:id="Sn3"><name content="Sn3"/><referencedArtifactElement href="standards.sacm.xmi#iso26262"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="AE1""#,
    );
    let mut core = Core::without_fonts(Style::default(), "en");
    assert!(matches!(
        core.open(linked.as_bytes()),
        OpenResult::Opened { .. }
    ));
    assert!(uncited(&mut core).is_empty());
    let revision = core.revision();
    assert!(matches!(
        core.remove_artifact("A_lone", revision),
        EditResult::Refused { code } if code == "AF-EVID-015"
    ));
    assert_eq!(core.revision(), revision);
}

#[test]
fn w103_an_agent_reads_that_nothing_in_this_file_cites_it_not_that_nothing_does() {
    // A file others cite by reference but that links none itself reads as
    // alone: the words say only what this file knows (#1407).
    let said = af_agent::meanings::meaning("AF-REG-005").unwrap_or_default();
    assert!(
        said.starts_with("Nothing in this file cites the artifact"),
        "{said}"
    );
    assert!(
        said.contains("Another file may still cite it by reference"),
        "{said}"
    );
    assert!(!said.contains("cited by nothing"), "{said}");
}

#[test]
fn w103_a_one_file_case_made_public_still_offers_the_removal() {
    // Make Public writes an interface in this file (W67), which names no
    // other: every citation is seen here, so the problem and its repair
    // stay (#1407).
    let mut core = opened();
    let made = core.set_public("G1", true, None, core.revision());
    assert!(matches!(made, EditResult::Applied { .. }), "{made:?}");
    assert!(
        written(&mut core).contains("ArgumentPackageInterface"),
        "setup"
    );
    let problems = uncited(&mut core);
    assert_eq!(named(&problems), ["A_lone"]);
    assert_eq!(
        problems[0].repairs,
        [ProblemRepair::RemoveArtifact {
            artifact: "A_lone".to_owned(),
            refusal: None,
        }]
    );
    let removed = core.remove_artifact("A_lone", core.revision());
    assert!(matches!(removed, EditResult::Applied { .. }), "{removed:?}");
    assert!(uncited(&mut core).is_empty());
}

#[test]
fn w103_w52_an_xpointer_into_the_file_keeps_its_artifacts_and_resources_unreported() {
    // Sn3 cites by an XPointer into this same file, which libSACM holds
    // and never evaluates: it may name A_lone or R_lone, which the index of
    // references does not show, so neither is reported or removed (#1407).
    let pointed = CASE
        .replace(
            r#"<argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="AE1""#,
            r##"<argumentElement xmi:type="sacm:ArtifactReference" xmi:id="Sn3"><name content="Sn3"/><referencedArtifactElement href="#xpointer(id('A_lone'))"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedEvidence" xmi:id="AE1""##,
        )
        .replace(
            r#"<artifactElement xmi:type="sacm:Artifact" xmi:id="A_from">"#,
            r#"<artifactElement xmi:type="sacm:Resource" xmi:id="R_lone"><name lang="en" content="Old log"/></artifactElement>
    <artifactElement xmi:type="sacm:Artifact" xmi:id="A_from">"#,
        );
    let mut core = Core::without_fonts(Style::default(), "en");
    assert!(matches!(
        core.open(pointed.as_bytes()),
        OpenResult::Opened { .. }
    ));
    let codes: Vec<String> = core
        .problems()
        .unwrap_or_else(|| panic!("problems"))
        .problems
        .into_iter()
        .map(|problem| problem.code)
        .collect();
    assert!(
        !codes
            .iter()
            .any(|code| code == "AF-REG-005" || code == "AF-REG-003"),
        "{codes:?}"
    );
    let revision = core.revision();
    assert!(matches!(
        core.remove_artifact("A_lone", revision),
        EditResult::Refused { code } if code == "AF-EVID-015"
    ));
    assert!(matches!(
        core.remove_resource("R_lone", revision),
        EditResult::Refused { code } if code == "AF-EVID-016"
    ));
    assert_eq!(core.revision(), revision);
}
