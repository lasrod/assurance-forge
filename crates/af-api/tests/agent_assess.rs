//! An agent's `assess` (D3 of the SCCG 0.12 plan, L6c): after filing in a
//! pass it records the pass's other guidelines in one call, a
//! `cannot_judge` with the package that stopped it, and the pass is
//! completed and not clean; `review` lists them, `element` leaves out what
//! the session itself recorded until its review ends (MF17), and a refusal
//! is the core's code.

use af_agent::{
    Answer, AssessGuideline, AssessRequest, ElementRequest, FileFinding, PacketRequest, Request,
    ReviewRequest,
};
use af_api::contract::{AssessmentCode, OpenResult};
use af_api::{AgentContext, Core};
use af_layout::Style;

const AT: f64 = 1_764_000_000_000.0;

fn context(session: &str) -> AgentContext<'_> {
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

fn ask(core: &mut Core, session: &str, request: Request) -> Result<Answer, (String, Vec<String>)> {
    core.answer(request, context(session))
        .map_err(|refusal| (refusal.code, refusal.arguments))
}

fn claim_pass() -> (String, Vec<String>) {
    let catalogue = af_sccg::built_in().unwrap_or_else(|error| panic!("{error:?}"));
    let profile = catalogue
        .review_profiles
        .iter()
        .find(|profile| profile.id == "claim_review")
        .unwrap_or_else(|| panic!("claim_review"));
    let pass = &profile.review_passes[0];
    (pass.id.clone(), pass.guideline_ids.clone())
}

fn assessed(guideline: &str, code: &str) -> AssessGuideline {
    AssessGuideline {
        guideline: guideline.to_owned(),
        code: code.to_owned(),
        package: None,
        reason: None,
    }
}

#[test]
fn d3_an_agent_files_then_assesses_the_rest_of_the_pass() {
    let mut core = opened();
    let (pass, ids) = claim_pass();
    assert!(ids.len() > 2, "setup");
    let Ok(Answer::Packet(packet)) = ask(
        &mut core,
        "s1",
        Request::ReviewPacket(PacketRequest {
            node: "G2".to_owned(),
            intent: None,
            pass: Some(pass.clone()),
            passes_only: None,
        }),
    ) else {
        panic!("packet");
    };
    let reference = packet.packet_ref;
    let filed = ask(
        &mut core,
        "s1",
        Request::FileFinding(FileFinding {
            packet: reference.clone(),
            pass: Some(pass.clone()),
            guideline: ids[0].clone(),
            problem: "Vague.".to_owned(),
            repair: None,
            reviewer: None,
            doubt: None,
        }),
    );
    let Ok(Answer::Filed(filed)) = filed else {
        panic!("{filed:?}");
    };
    let finding = filed.finding.unwrap_or_default();
    // Another session sees the new finding in the review history. Its
    // packet set changed, even though the case itself did not change.
    let stale = ask(
        &mut core,
        "s2",
        Request::Assess(AssessRequest {
            packet: reference.clone(),
            assessments: vec![assessed(&ids[1], "no_finding")],
            reviewer: None,
        }),
    );
    assert!(
        matches!(&stale, Err((code,_)) if code == "AF-MCP-006"),
        "{stale:?}"
    );
    // The finding's guideline is not assessed otherwise while it is open.
    assert_eq!(
        ask(
            &mut core,
            "s1",
            Request::Assess(AssessRequest {
                packet: reference.clone(),
                assessments: vec![assessed(&ids[0], "no_finding")],
                reviewer: None,
            }),
        )
        .map(|_| ()),
        Err(("AF-REVIEW-071".to_owned(), vec![ids[0].clone(), finding]))
    );
    // The rest in one call: one could not be judged.
    let mut rest: Vec<AssessGuideline> = ids[2..]
        .iter()
        .map(|id| assessed(id, "no_finding"))
        .collect();
    rest.push(AssessGuideline {
        guideline: ids[1].clone(),
        code: "cannot_judge".to_owned(),
        package: Some("DIRECT_CONTEXT".to_owned()),
        reason: Some("Cut at its limit.".to_owned()),
    });
    let done = ask(
        &mut core,
        "s1",
        Request::Assess(AssessRequest {
            packet: reference.clone(),
            assessments: rest,
            reviewer: Some("Ada".to_owned()),
        }),
    );
    assert!(matches!(done, Ok(Answer::Filed(_))), "{done:?}");
    // The pass is completed, and not clean.
    let review = core.review().unwrap_or_else(|| panic!("a review"));
    let g2 = review
        .coverage
        .unwrap_or_default()
        .into_iter()
        .find(|each| each.node == "G2")
        .unwrap_or_else(|| panic!("G2 covered"));
    let first = g2
        .passes
        .iter()
        .find(|each| each.pass.as_deref() == Some(&pass))
        .unwrap_or_else(|| panic!("the pass"));
    assert!(first.completed, "{first:?}");
    assert!(!first.clean);
    assert_eq!(first.guidelines[0].assessed, Some(AssessmentCode::Finding));
    assert_eq!(
        first.guidelines[1].assessed,
        Some(AssessmentCode::CannotJudge)
    );
    let recorded = review.assessments.unwrap_or_default();
    assert!(
        recorded
            .iter()
            .all(|each| each.client.as_deref() == Some("Claude Code")
                && each.by.as_deref() == Some("Ada"))
    );
    // review lists them, to the session that recorded them too.
    let Ok(Answer::Review(listed)) =
        ask(&mut core, "s1", Request::Review(ReviewRequest::default()))
    else {
        panic!("review");
    };
    assert_eq!(listed.assessments.len(), ids.len() - 1);
    assert_eq!(listed.snapshots.len(), 1);
    assert_eq!(
        listed.snapshots[0]["packageAvailability"]["SELECTED_CLAIM"]["state"],
        "available"
    );
    let stopped = listed
        .assessments
        .iter()
        .find(|each| each.code == "cannot_judge")
        .and_then(|each| each.cannot_judge.clone())
        .map(|each| (each.package, each.reason));
    assert_eq!(
        stopped,
        Some((
            "DIRECT_CONTEXT".to_owned(),
            Some("Cut at its limit.".to_owned())
        ))
    );
    // element leaves out the session's own until its review ends (MF17);
    // another session reads them.
    let element = |core: &mut Core, session: &str| match ask(
        core,
        session,
        Request::Element(ElementRequest {
            id: "G2".to_owned(),
        }),
    ) {
        Ok(Answer::Element(element)) => element.assessments.len(),
        other => panic!("{other:?}"),
    };
    assert_eq!(element(&mut core, "s1"), 0);
    assert_eq!(element(&mut core, "s2"), ids.len() - 1);
    // A refusal is the core's, and nothing is recorded.
    let before = core.review().map(|review| review.revision);
    assert_eq!(
        ask(
            &mut core,
            "s1",
            Request::Assess(AssessRequest {
                packet: reference,
                assessments: vec![assessed(&ids[1], "finding")],
                reviewer: None,
            }),
        )
        .map(|_| ()),
        Err(("AF-REVIEW-068".to_owned(), vec!["finding".to_owned()]))
    );
    assert_eq!(core.review().map(|review| review.revision), before);
}

/// V14 (#1397): an ACP's description is assessed as a node is. Its SACM id
/// is not its identifier here, so nothing can name it by the id unseen.
#[test]
fn an_acps_description_is_assessed_and_named_by_its_identifier() {
    let path = format!(
        "{}/../../testdata/sacm/acps.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    let text =
        std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"));
    let tag = r#"<taggedValue xmi:id="tv_ACP1_acp">"#;
    let identifier = r#"<taggedValue xmi:id="tv_ACP1_id"><key><value content="assuranceForge.gsn.identifier" /></key><content><value content="ACP1" /></content></taggedValue>"#;
    let text = text
        .replace(r#"xmi:id="ACP1""#, r#"xmi:id="_hazards""#)
        .replace(r#"metaClaim="ACP1""#, r#"metaClaim="_hazards""#)
        .replace(tag, &format!("{identifier}{tag}"));
    let mut core = Core::without_fonts(Style::default(), "en");
    assert!(
        matches!(core.open(text.as_bytes()), OpenResult::Opened { .. }),
        "setup"
    );
    let Ok(Answer::Packet(packet)) = ask(
        &mut core,
        "s1",
        Request::ReviewPacket(PacketRequest {
            node: "_hazards".to_owned(),
            intent: None,
            pass: None,
            passes_only: None,
        }),
    ) else {
        panic!("a packet");
    };
    let profile = af_sccg::built_in()
        .unwrap_or_else(|error| panic!("{error:?}"))
        .review_profiles
        .iter()
        .find(|profile| profile.id == "justification_review")
        .unwrap_or_else(|| panic!("justification_review"));
    let assessments = profile
        .guideline_ids
        .iter()
        .enumerate()
        .map(|(at, id)| {
            assessed(
                id,
                if at == 0 {
                    "not_applicable"
                } else {
                    "no_finding"
                },
            )
        })
        .collect();
    let done = ask(
        &mut core,
        "s1",
        Request::Assess(AssessRequest {
            packet: packet.packet_ref.clone(),
            assessments,
            reviewer: None,
        }),
    );
    assert!(matches!(done, Ok(Answer::Filed(_))), "{done:?}");
    let review = core.review().unwrap_or_else(|| panic!("a review"));
    let kept = review.assessments.unwrap_or_default();
    assert!(!kept.is_empty());
    for each in &kept {
        assert_eq!(each.state, af_api::contract::FindingState::Current);
        assert_eq!(each.node.identifier.as_deref(), Some("ACP1"));
    }
    let covered = review
        .coverage
        .unwrap_or_default()
        .into_iter()
        .find(|each| each.node == "_hazards")
        .unwrap_or_else(|| panic!("the description is covered"));
    assert!(covered.passes.iter().all(|pass| pass.completed));

    // A finding that names the ACP names what the case has, and its problem
    // is of the ACP, not of a SACM id.
    let filed = ask(
        &mut core,
        "s1",
        Request::FileFinding(FileFinding {
            packet: packet.packet_ref,
            pass: None,
            guideline: "SU.3".to_owned(),
            problem: "ACP1 names the HAZOP but not its report.".to_owned(),
            repair: None,
            reviewer: None,
            doubt: None,
        }),
    );
    let Ok(answered) = filed else {
        panic!("{filed:?}");
    };
    assert!(
        !format!("{answered:?}").contains(af_review::IDENTIFIER_UNKNOWN),
        "{answered:?}"
    );
    let named = core
        .problems()
        .unwrap_or_else(|| panic!("the problems"))
        .problems
        .into_iter()
        .flat_map(|problem| problem.elements)
        .find(|element| element.id == "_hazards")
        .unwrap_or_else(|| panic!("a problem of the description"));
    assert_eq!(named.identifier.as_deref(), Some("ACP1"));
    assert_eq!(named.kind, None);
}

#[test]
fn contract_five_rejects_a_state_even_when_the_reason_is_present() {
    assert!(
        serde_json::from_value::<AssessGuideline>(serde_json::json!({
            "guideline":"EV.1","code":"cannot_judge","package":"EVIDENCE_PATH",
            "state":"available","reason":"Missing module."
        }))
        .is_err()
    );
}
