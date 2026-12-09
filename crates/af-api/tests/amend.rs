//! A reviewer's own finding amended or withdrawn while the review is under
//! way (#997): only a finding this session filed in the review it is doing,
//! only until the person acts on it, recorded and never silent, with a
//! warning for a node identifier no node has; kept by the recovery copy.

use af_agent::{AmendFinding, Answer, FileFinding, Filed, PacketRequest, Request, WithdrawFinding};
use af_api::contract::{FindingStatus, OpenResult, ReviewResult};
use af_api::{AgentContext, Core, RecoveryCopy};
use af_layout::Style;

const AT: f64 = 1_764_000_000_000.0;

fn context(session: &'static str) -> AgentContext<'static> {
    AgentContext {
        answerer: "file-1",
        case: "prechecks.sacm.xmi",
        client: Some("Claude Code"),
        session,
        at: AT,
        mode: af_agent::modes::FILE,
    }
}

fn opened() -> Core {
    let path = format!(
        "{}/../../testdata/sacm/prechecks.sacm.xmi",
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

fn ask(
    core: &mut Core,
    session: &'static str,
    request: Request,
) -> Result<Filed, (String, Vec<String>)> {
    match core.answer(request, context(session)) {
        Ok(Answer::Filed(filed)) => Ok(filed),
        Ok(other) => panic!("{other:?}"),
        Err(refusal) => Err((refusal.code, refusal.arguments)),
    }
}

/// F<n> filed on G3 by `session`, saying `problem`.
fn file(core: &mut Core, session: &'static str, problem: &str) -> Filed {
    let catalogue = af_sccg::built_in().unwrap_or_else(|error| panic!("{error:?}"));
    let pass = catalogue
        .review_profiles
        .iter()
        .find(|profile| profile.id == "claim_review")
        .map(|profile| profile.review_passes[0].clone())
        .unwrap_or_else(|| panic!("claim_review"));
    let packet = match core.answer(
        Request::ReviewPacket(PacketRequest {
            node: "G3".to_owned(),
            intent: None,
            pass: None,
            passes_only: None,
        }),
        context(session),
    ) {
        Ok(Answer::Packet(packet)) => packet.packet_ref,
        other => panic!("{other:?}"),
    };
    ask(
        core,
        session,
        Request::FileFinding(FileFinding {
            packet,
            pass: Some(pass.id.clone()),
            guidelines: pass.guideline_ids[..1].to_vec(),
            problem: problem.to_owned(),
            repair: Some("Cite clippy.toml.".to_owned()),
            reviewer: None,
        }),
    )
    .unwrap_or_else(|refused| panic!("{refused:?}"))
}

fn amend(finding: &str, problem: &str) -> Request {
    Request::AmendFinding(AmendFinding {
        finding: finding.to_owned(),
        problem: Some(problem.to_owned()),
        repair: None,
        guidelines: None,
    })
}

fn withdraw(finding: &str) -> Request {
    Request::WithdrawFinding(WithdrawFinding {
        finding: finding.to_owned(),
    })
}

fn finding(core: &Core, id: &str) -> af_api::contract::ReviewFinding {
    core.review()
        .and_then(|review| review.findings.into_iter().find(|each| each.id == id))
        .unwrap_or_else(|| panic!("no {id}"))
}

fn open_findings(core: &mut Core) -> Vec<String> {
    core.problems()
        .map(|problems| problems.problems)
        .unwrap_or_default()
        .into_iter()
        .filter(|problem| problem.source == af_api::contract::ProblemSource::Review)
        .flat_map(|problem| problem.arguments)
        .filter(|argument| argument.name == "finding")
        .map(|argument| format!("{:?}", argument.value))
        .collect()
}

#[test]
fn a_finding_this_session_filed_is_amended_and_keeps_what_it_said() {
    let mut core = opened();
    let filed = file(&mut core, "s1", "Cites crates/sacm/clippy.toml.");
    let id = filed.finding.clone().unwrap_or_default();
    let amended = ask(
        &mut core,
        "s1",
        amend(&id, "Cites clippy.toml at the repository root."),
    )
    .unwrap_or_else(|refused| panic!("{refused:?}"));
    assert_eq!(amended.finding.as_deref(), Some(id.as_str()));
    assert!(amended.warnings.is_empty(), "{amended:?}");
    let shown = finding(&core, &id);
    assert_eq!(shown.problem, "Cites clippy.toml at the repository root.");
    assert_eq!(shown.status, FindingStatus::Open);
    assert_eq!(shown.amended.len(), 1);
    assert_eq!(shown.amended[0].problem, "Cites crates/sacm/clippy.toml.");
    assert_eq!(shown.amended[0].client.as_deref(), Some("Claude Code"));
    assert_eq!(shown.amended[0].at, AT);
    // Still this session's: amended again, and then withdrawn.
    assert!(ask(&mut core, "s1", amend(&id, "Third wording.")).is_ok());
    assert_eq!(finding(&core, &id).amended.len(), 2);
    assert!(ask(&mut core, "s1", withdraw(&id)).is_ok());
    assert!(matches!(
        finding(&core, &id).status,
        FindingStatus::Withdrawn { .. }
    ));
}

#[test]
fn a_withdrawn_finding_is_kept_and_not_counted_open() {
    let mut core = opened();
    let id = file(&mut core, "s1", "Filed by mistake.")
        .finding
        .unwrap_or_default();
    assert_eq!(open_findings(&mut core).len(), 1);
    let withdrawn = ask(&mut core, "s1", withdraw(&id)).unwrap_or_else(|r| panic!("{r:?}"));
    assert_eq!(withdrawn.finding.as_deref(), Some(id.as_str()));
    assert!(open_findings(&mut core).is_empty());
    let shown = finding(&core, &id);
    assert_eq!(shown.problem, "Filed by mistake.");
    assert_eq!(shown.status, FindingStatus::Withdrawn { at: AT });
    // Withdrawn, it is neither amended nor withdrawn again.
    assert_eq!(
        ask(&mut core, "s1", withdraw(&id)).map(|_| ()),
        Err(("AF-REVIEW-056".to_owned(), vec![id.clone()]))
    );
    assert_eq!(
        ask(&mut core, "s1", amend(&id, "Again.")).map(|_| ()),
        Err(("AF-REVIEW-056".to_owned(), vec![id]))
    );
}

#[test]
fn only_a_finding_this_session_filed_in_the_review_under_way_is_amended() {
    let mut core = opened();
    let id = file(&mut core, "s1", "Vague.").finding.unwrap_or_default();
    // Another session's.
    assert_eq!(
        ask(&mut core, "s2", amend(&id, "Not mine.")).map(|_| ()),
        Err(("AF-MCP-028".to_owned(), vec![id.clone()]))
    );
    assert_eq!(
        ask(&mut core, "s2", withdraw(&id)).map(|_| ()),
        Err(("AF-MCP-028".to_owned(), vec![id.clone()]))
    );
    // A person's finding.
    assert!(matches!(
        core.file_finding(
            "G3",
            &finding(&core, &id).guidelines,
            "Mine.",
            None,
            Some("Ada"),
            AT
        ),
        ReviewResult::Done { .. }
    ));
    assert_eq!(
        ask(&mut core, "s1", amend("F2", "Not the agent's.")).map(|_| ()),
        Err(("AF-MCP-028".to_owned(), vec!["F2".to_owned()]))
    );
    // Once the review is saved, an earlier review's.
    core.review_saved_by_agent();
    assert_eq!(
        ask(&mut core, "s1", amend(&id, "Too late.")).map(|_| ()),
        Err(("AF-MCP-028".to_owned(), vec![id]))
    );
    assert_eq!(
        ask(&mut core, "s1", amend("F9", "None.")).map(|_| ()),
        Err(("AF-REVIEW-009".to_owned(), vec!["F9".to_owned()]))
    );
}

#[test]
fn once_the_person_acted_on_a_finding_it_is_not_amended() {
    // Resolved: the review's code says so.
    let mut core = opened();
    let id = file(&mut core, "s1", "Vague.").finding.unwrap_or_default();
    assert!(matches!(
        core.resolve_finding(&id, Some("Bo"), Some("Done."), AT),
        ReviewResult::Done { .. }
    ));
    assert_eq!(
        ask(&mut core, "s1", amend(&id, "Late.")).map(|_| ()),
        Err(("AF-REVIEW-055".to_owned(), vec![id.clone()]))
    );
    // Edited by the person: no longer as this session filed it.
    let mut core = opened();
    let id = file(&mut core, "s1", "Vague.").finding.unwrap_or_default();
    let shown = finding(&core, &id);
    assert!(matches!(
        core.edit_finding(&id, &shown.guidelines, "Reworded by Bo.", None, AT),
        ReviewResult::Done { .. }
    ));
    assert_eq!(
        ask(&mut core, "s1", withdraw(&id)).map(|_| ()),
        Err(("AF-MCP-028".to_owned(), vec![id]))
    );
}

#[test]
fn an_identifier_no_node_has_is_warned_of_and_filed_as_asked() {
    let mut core = opened();
    // prechecks has Sn1 to Sn6: Sn15 is none of them.
    let filed = file(&mut core, "s1", "Sn15 is cited where G3 means Sn1.");
    assert_eq!(
        filed.warnings,
        vec![af_agent::Warning {
            code: "AF-REVIEW-058".to_owned(),
            arguments: vec!["Sn15".to_owned()]
        }]
    );
    let id = filed.finding.unwrap_or_default();
    assert_eq!(
        finding(&core, &id).problem,
        "Sn15 is cited where G3 means Sn1."
    );
    // Amended to name Sn5, which there is: no warning.
    let amended = ask(
        &mut core,
        "s1",
        amend(&id, "Sn5 is cited where G3 means Sn1."),
    )
    .unwrap_or_else(|r| panic!("{r:?}"));
    assert!(amended.warnings.is_empty(), "{amended:?}");
    let again = ask(&mut core, "s1", amend(&id, "G30 is not in the case."))
        .unwrap_or_else(|r| panic!("{r:?}"));
    assert_eq!(again.warnings[0].arguments, vec!["G30".to_owned()]);
}

#[test]
fn the_recovery_copy_keeps_a_finding_amended_and_one_withdrawn() {
    let mut core = opened();
    let first = file(&mut core, "s1", "Cites crates/sacm/clippy.toml.")
        .finding
        .unwrap_or_default();
    let second = file(&mut core, "s1", "Filed by mistake.")
        .finding
        .unwrap_or_default();
    assert!(ask(&mut core, "s1", amend(&first, "Cites clippy.toml.")).is_ok());
    assert!(ask(&mut core, "s1", withdraw(&second)).is_ok());
    let copy = match core.recovery_copy("case.sacm.xmi", AT) {
        RecoveryCopy::Keep { copy, .. } => copy,
        other => panic!("{other:?}"),
    };
    let value: serde_json::Value =
        serde_json::from_str(&copy).unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(value["version"], 14);
    let mut again = opened();
    assert!(!matches!(
        again.restore(copy.as_bytes()),
        af_api::contract::EditResult::Refused { .. }
    ));
    assert_eq!(
        finding(&again, &first).amended,
        finding(&core, &first).amended
    );
    assert_eq!(finding(&again, &first).problem, "Cites clippy.toml.");
    assert!(matches!(
        finding(&again, &second).status,
        FindingStatus::Withdrawn { .. }
    ));
}
