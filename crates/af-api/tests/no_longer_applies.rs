//! An agent says an open prior finding no longer applies, and why (#832):
//! the counterpart of `cite_finding` (MF18). The finding stays open for the
//! person to resolve; only a prior finding, of the packet's node and pass,
//! with a reason; kept by the recovery copy, read by an agent in `review`,
//! and told to the page as a filing.

use af_agent::{
    Answer, FileFinding, Filed, NoLongerAppliesRequest, PacketRequest, Request, ReviewRequest,
};
use af_api::contract::{FindingStatus, OpenResult, ReviewOpened, ReviewResult, ReviewWrite};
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

/// The first pass of a claim's profile: its id and guidelines.
fn first_pass() -> (String, Vec<String>) {
    let catalogue = af_sccg::built_in().unwrap_or_else(|error| panic!("{error:?}"));
    catalogue
        .review_profiles
        .iter()
        .find(|profile| profile.id == "claim_review")
        .map(|profile| {
            let pass = &profile.review_passes[0];
            (pass.id.clone(), pass.guideline_ids.clone())
        })
        .unwrap_or_else(|| panic!("claim_review"))
}

fn packet(core: &mut Core, session: &'static str, node: &str) -> String {
    match core.answer(
        Request::ReviewPacket(PacketRequest {
            node: node.to_owned(),
            intent: None,
            pass: None,
            passes_only: None,
        }),
        context(session),
    ) {
        Ok(Answer::Packet(packet)) => packet.packet_ref,
        other => panic!("{other:?}"),
    }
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

/// A finding filed on G3 by `session` in the first pass.
fn file(core: &mut Core, session: &'static str, problem: &str) -> String {
    let (pass, guidelines) = first_pass();
    let packet = packet(core, session, "G3");
    ask(
        core,
        session,
        Request::FileFinding(FileFinding {
            packet,
            pass: Some(pass),
            guideline: guidelines[0].clone(),
            problem: problem.to_owned(),
            repair: None,
            reviewer: None,
            doubt: None,
        }),
    )
    .unwrap_or_else(|refused| panic!("{refused:?}"))
    .finding
    .unwrap_or_default()
}

/// `no_longer_applies` on G3's `finding`, from G3's packet and the first
/// pass, by `session`.
fn no_longer(
    core: &mut Core,
    session: &'static str,
    finding: &str,
    reason: &str,
) -> Result<Filed, (String, Vec<String>)> {
    let (pass, _) = first_pass();
    let packet = packet(core, session, "G3");
    ask(
        core,
        session,
        Request::NoLongerApplies(NoLongerAppliesRequest {
            packet,
            pass: Some(pass),
            finding: finding.to_owned(),
            reason: reason.to_owned(),
            reviewer: Some("Ada".to_owned()),
        }),
    )
}

fn finding(core: &Core, id: &str) -> af_api::contract::ReviewFinding {
    core.review()
        .and_then(|review| review.findings.into_iter().find(|each| each.id == id))
        .unwrap_or_else(|| panic!("no {id}"))
}

#[test]
fn a_later_review_says_an_open_prior_finding_no_longer_applies_and_it_stays_open() {
    let mut core = opened();
    let revision = core.history().revision;
    let id = file(&mut core, "s1", "Vague.");
    // Before the review ends, it is this session's own: withdrawn, not
    // said no longer to apply.
    assert_eq!(
        no_longer(&mut core, "s1", &id, "Fixed."),
        Err(("AF-MCP-023".to_owned(), vec![id.clone()]))
    );
    core.review_saved_by_agent();
    let before = finding(&core, &id);

    // A reason is needed.
    assert_eq!(
        no_longer(&mut core, "s1", &id, " "),
        Err(("AF-REVIEW-059".to_owned(), vec![id.clone()]))
    );
    let said = no_longer(&mut core, "s1", &id, "G3 now names the stopping distance.")
        .unwrap_or_else(|refused| panic!("{refused:?}"));
    assert_eq!(said.finding.as_deref(), Some(id.as_str()));
    assert!(said.unmarked.is_empty());
    let now = finding(&core, &id);
    assert_eq!(
        now.no_longer_applies,
        Some(af_api::contract::NoLongerApplies {
            at: AT,
            by: Some("Ada".to_owned()),
            client: Some("Claude Code".to_owned()),
            reason: "G3 now names the stopping distance.".to_owned(),
        })
    );
    // Still open, nothing else of it changed, nor the case: the person
    // resolves it.
    assert!(matches!(now.status, FindingStatus::Open));
    assert_eq!(
        af_api::contract::ReviewFinding {
            no_longer_applies: None,
            ..now
        },
        before
    );
    assert_eq!(core.history().revision, revision);
    assert!(core.history().review_modified);

    // An agent reading the review sees the word, with why.
    let Ok(Answer::Review(review)) =
        core.answer(Request::Review(ReviewRequest::default()), context("s2"))
    else {
        panic!("review");
    };
    let read = review
        .findings
        .iter()
        .find(|each| each.id == id)
        .unwrap_or_else(|| panic!("{id}"));
    assert_eq!(read.status, "open");
    assert_eq!(
        read.no_longer_applies,
        Some(af_agent::SaidNoLonger {
            reason: "G3 now names the stopping distance.".to_owned(),
            at: AT,
            client: Some("Claude Code".to_owned()),
            reviewer: Some("Ada".to_owned()),
        })
    );

    // The person resolves it: the word stays, as what it was resolved on,
    // and no agent says it again.
    assert!(matches!(
        core.resolve_finding(&id, None, Some("Bo"), Some("Agreed."), AT + 1.0),
        ReviewResult::Done { .. }
    ));
    assert!(finding(&core, &id).no_longer_applies.is_some());
    assert_eq!(
        no_longer(&mut core, "s1", &id, "Fixed."),
        Err(("AF-REVIEW-038".to_owned(), vec![id.clone()]))
    );
    // Opened again, the person judges it applies: the word goes.
    assert!(matches!(
        core.reopen_finding(&id),
        ReviewResult::Done { .. }
    ));
    assert_eq!(finding(&core, &id).no_longer_applies, None);
}

/// Another agent's word that a finding no longer applies is not a person's
/// judgement of it: the finding stays the review of the session that filed
/// it, left out of what that session reads (MF17).
#[test]
fn another_sessions_word_leaves_a_finding_as_filed() {
    let mut core = opened();
    let id = file(&mut core, "s1", "Vague.");
    assert!(no_longer(&mut core, "s2", &id, "Fixed.").is_ok());
    // s1's review is still under way: it is still its own, so it amends or
    // withdraws it, and says nothing of it as a prior finding.
    assert_eq!(
        no_longer(&mut core, "s1", &id, "Fixed."),
        Err(("AF-MCP-023".to_owned(), vec![id]))
    );
}

/// A recovery copy keeps the word as version 15, and a build before it,
/// which would drop it, sets it aside.
#[test]
fn a_recovery_copy_keeps_the_word() {
    let mut core = opened();
    let id = file(&mut core, "s1", "Vague.");
    core.review_saved_by_agent();
    no_longer(&mut core, "s1", &id, "Fixed in G3.").unwrap_or_else(|refused| panic!("{refused:?}"));
    let copy = match core.recovery_copy("prechecks.sacm.xmi", AT + 1.0) {
        RecoveryCopy::Keep { copy, .. } => copy,
        other => panic!("{other:?}"),
    };
    let mut again = opened();
    assert!(!matches!(
        again.restore(copy.as_bytes()),
        af_api::contract::EditResult::Refused { .. }
    ));
    assert_eq!(
        finding(&again, &id)
            .no_longer_applies
            .map(|said| said.reason),
        Some("Fixed in G3.".to_owned())
    );
}

/// The page is told of the word as of a filing, by the code both shells
/// answer with, so the status bar says it.
#[test]
fn the_page_is_told_an_agent_said_a_finding_no_longer_applies() {
    use af_api::agents::{AgentEvent, AgentSide, Call, Reply};
    let mut core = opened();
    let id = file(&mut core, "s0", "Vague.");
    core.review_saved_by_agent();
    let mut side = AgentSide::default();
    let call = |core: &mut Core, side: &mut AgentSide, tool: &str, arguments: serde_json::Value| {
        let make = || Call {
            tool: tool.to_owned(),
            arguments: Some(arguments.clone()),
            client: Some("Claude Code".to_owned()),
            title: None,
            session: Some("s1".to_owned()),
            at: AT,
        };
        match side.reply(core, Some("prechecks.sacm.xmi"), "app-1", make()) {
            Reply::Refused {
                code,
                arguments: asked,
            } if code == "AF-MCP-004" || code == "AF-MCP-009" => {
                side.answer_ask(&asked[0], af_agent::grants::Answer::Once, false)
                    .unwrap_or_else(|refusal| panic!("{refusal:?}"));
                side.reply(core, Some("prechecks.sacm.xmi"), "app-1", make())
            }
            reply => reply,
        }
    };
    let packet = match call(
        &mut core,
        &mut side,
        "review_packet",
        serde_json::json!({ "node": "G3" }),
    ) {
        Reply::Answer { answer } => answer,
        refused => panic!("{refused:?}"),
    };
    side.take_events();
    let (pass, _) = first_pass();
    let said = call(
        &mut core,
        &mut side,
        "no_longer_applies",
        serde_json::json!({ "packet": packet["packet_ref"], "pass": pass,
                            "finding": id, "reason": "Fixed." }),
    );
    assert!(matches!(said, Reply::Answer { .. }), "{said:?}");
    let told: Vec<(String, Option<String>, Option<String>)> = side
        .take_events()
        .into_iter()
        .filter_map(|event| match event {
            AgentEvent::Filed(filed) => Some((filed.kind, filed.id, filed.node)),
            AgentEvent::Changed | AgentEvent::Saved(_) => None,
        })
        .collect();
    assert_eq!(
        told,
        [(
            "noLongerApplies".to_owned(),
            Some(id),
            Some("G3".to_owned())
        )]
    );
}

/// Assesses `guideline` on G3 from the packet `packet`, in the session
/// `second`.
fn assess(core: &mut Core, packet: &str, guideline: &str) -> Result<Filed, (String, Vec<String>)> {
    ask(
        core,
        "second",
        Request::Assess(af_agent::AssessRequest {
            packet: packet.to_owned(),
            assessments: vec![af_agent::AssessGuideline {
                guideline: guideline.to_owned(),
                code: "no_finding".to_owned(),
                package: None,
                reason: None,
            }],
            reviewer: None,
        }),
    )
}

/// A packet is still good after the review went on (#1788): the agent's
/// word that a finding no longer applies, and its own proposal, change the
/// history and not the case. What is recorded is the history it was sent.
#[test]
fn a_packet_is_good_after_the_agent_said_no_longer_applies_and_proposed() {
    let mut core = opened();
    let (pass, ids) = first_pass();
    let reference = packet(&mut core, "second", "G3");
    // Filed by another session after this one read its packet, which said
    // the history was empty.
    let prior = file(&mut core, "first", "Vague.");
    ask(
        &mut core,
        "second",
        Request::NoLongerApplies(NoLongerAppliesRequest {
            packet: reference.clone(),
            pass: Some(pass),
            finding: prior,
            reason: "Reworded since.".to_owned(),
            reviewer: None,
        }),
    )
    .unwrap_or_else(|refused| panic!("{refused:?}"));
    assess(&mut core, &reference, &ids[1]).unwrap_or_else(|refused| panic!("{refused:?}"));
    let state = serde_json::from_str::<serde_json::Value>(&reference)
        .ok()
        .and_then(|read| read["state"].as_str().map(str::to_owned))
        .unwrap_or_default();
    let command = serde_json::json!({
        "command": "setText", "element": "G3", "field": "Statement",
        "text": "The brake stops the car within 40 m.", "language": "en"
    });
    let proposed = core.answer(
        Request::Propose(af_agent::ProposeRequest {
            commands: vec![af_agent::ProposedCommand(
                command.as_object().cloned().unwrap_or_default(),
            )],
            answers: None,
            state,
            preview: Some(false),
            reviewer: None,
            after: None,
            new_pattern: None,
            why: None,
        }),
        context("second"),
    );
    assert!(matches!(proposed, Ok(Answer::Proposed(_))), "{proposed:?}");
    assess(&mut core, &reference, &ids[2]).unwrap_or_else(|refused| panic!("{refused:?}"));

    let history = |core: &Core| -> Vec<String> {
        core.review()
            .and_then(|review| review.snapshots)
            .unwrap_or_default()
            .iter()
            .flat_map(|snapshot| &snapshot.packages)
            .filter(|package| package.id == "CHANGE_HISTORY")
            .map(|package| package.state.clone())
            .collect()
    };
    assert_eq!(history(&core), ["empty"]);
    // Read again, with a history now, and not reviewed: what is filed from
    // the packet read first records that one's still.
    packet(&mut core, "second", "G3");
    assess(&mut core, &reference, &ids[2]).unwrap_or_else(|refused| panic!("{refused:?}"));
    assert_eq!(history(&core), ["empty"]);
    // A packet read now holds the history, and its review records that.
    let again = packet(&mut core, "second", "G3");
    assess(&mut core, &again, &ids[1]).unwrap_or_else(|refused| panic!("{refused:?}"));
    assert_eq!(history(&core), ["empty", "available"]);
}

/// A reference whose history says what no packet does is refused: recorded,
/// the review could not be read again once saved (#1788).
#[test]
fn a_reference_with_a_history_no_packet_has_is_refused() {
    let mut core = opened();
    let (_, ids) = first_pass();
    let reference = packet(&mut core, "second", "G3");
    let sent: serde_json::Value =
        serde_json::from_str(&reference).unwrap_or_else(|error| panic!("{error}"));
    for history in [
        serde_json::json!({ "state": "partial" }),
        serde_json::json!({ "state": "partial", "omitted": { "prior_findings": 100 } }),
        serde_json::json!({ "state": "partial", "omitted": { "no_such_field": 1 } }),
        serde_json::json!({ "state": "empty", "omitted": { "prior_findings": 1 } }),
    ] {
        let mut altered = sent.clone();
        altered["history"] = history;
        assert_eq!(
            assess(&mut core, &altered.to_string(), &ids[1]).err(),
            Some(("AF-MCP-011".to_owned(), vec!["packet".to_owned()]))
        );
    }
    let mut without = sent;
    if let Some(fields) = without.as_object_mut() {
        fields.remove("history");
    }
    assert_eq!(
        assess(&mut core, &without.to_string(), &ids[1]).err(),
        Some(("AF-MCP-011".to_owned(), vec!["packet.history".to_owned()]))
    );
    assess(&mut core, &reference, &ids[1]).unwrap_or_else(|refused| panic!("{refused:?}"));
}

/// SCCG 0.15.0 moved LF.5 to another pass: a finding filed before is said to
/// apply, or not to, in the pass that carries LF.5 now, which it keeps from
/// being marked as having found nothing (#1788).
#[test]
fn a_finding_whose_guideline_moved_is_cited_in_the_pass_that_has_it_now() {
    let mut core = opened();
    let sent = packet(&mut core, "first", "G3");
    let filed = ask(
        &mut core,
        "first",
        Request::FileFinding(FileFinding {
            packet: sent,
            pass: Some("sufficiency".to_owned()),
            guideline: "LF.5".to_owned(),
            problem: "Tested on dry roads alone.".to_owned(),
            repair: None,
            reviewer: None,
            doubt: None,
        }),
    );
    assert!(filed.is_ok(), "{filed:?}");
    // As SCCG 0.12.2 had it.
    let ReviewWrite::Written { json, .. } = core.write_review("prechecks.sacm.xmi", 2.0) else {
        panic!("setup: not written");
    };
    let mut report: serde_json::Value =
        serde_json::from_str(&json).unwrap_or_else(|error| panic!("{error}"));
    report["findings"][0]["pass"] = "reasoning".into();
    report["findings"][0]["sccgVersion"] = "0.12.2".into();
    let mut core = opened();
    let read = core.open_review(report.to_string().as_bytes(), 3.0);
    assert!(matches!(read, ReviewOpened::Opened { .. }), "{read:?}");

    // One saved citing two guidelines, now of two passes, is open in both.
    let mut two = report.clone();
    two["findings"][0]["guidelines"] = serde_json::json!(["LF.1", "LF.5"]);
    let mut both = opened();
    let read = both.open_review(two.to_string().as_bytes(), 3.0);
    assert!(matches!(read, ReviewOpened::Opened { .. }), "{read:?}");
    let sent = packet(&mut both, "second", "G3");
    for pass in ["reasoning", "sufficiency"] {
        let marked = ask(
            &mut both,
            "second",
            Request::MarkNothingFound(af_agent::MarkRequest {
                packet: sent.clone(),
                pass: Some(pass.to_owned()),
                reviewer: None,
                challenge: None,
            }),
        );
        assert_eq!(
            marked.err().map(|(code, _)| code),
            Some("AF-REVIEW-022".to_owned()),
            "{pass}"
        );
    }

    let reference = packet(&mut core, "second", "G3");
    let mark = |core: &mut Core, pass: &str| {
        ask(
            core,
            "second",
            Request::MarkNothingFound(af_agent::MarkRequest {
                packet: reference.clone(),
                pass: Some(pass.to_owned()),
                reviewer: None,
                challenge: None,
            }),
        )
    };
    assert_eq!(
        mark(&mut core, "sufficiency").err().map(|(code, _)| code),
        Some("AF-REVIEW-022".to_owned())
    );
    assert!(mark(&mut core, "reasoning").is_ok());
    let cite = |core: &mut Core, pass: &str| {
        ask(
            core,
            "second",
            Request::CiteFinding(af_agent::CiteRequest {
                packet: reference.clone(),
                pass: Some(pass.to_owned()),
                finding: "F1".to_owned(),
                reviewer: None,
            }),
        )
    };
    assert_eq!(
        cite(&mut core, "reasoning").err(),
        Some((
            "AF-REVIEW-039".to_owned(),
            vec!["F1".to_owned(), "sufficiency".to_owned()]
        ))
    );
    assert!(cite(&mut core, "sufficiency").is_ok());
}

/// #1849: an agent that wrote the reference anew and left a field out is
/// told which, and what to give back. `state` is the one agents left out:
/// without it a case changed since
/// would not be noticed, so the reference is refused and not completed.
#[test]
fn issue_1849_a_reference_with_a_field_left_out_is_refused_naming_it() {
    let mut core = opened();
    let (_, ids) = first_pass();
    let reference = packet(&mut core, "second", "G3");
    let whole: serde_json::Value =
        serde_json::from_str(&reference).unwrap_or_else(|error| panic!("{error}"));
    let said = |arguments: &[String]| {
        af_agent::refusal_meaning(&af_agent::Refusal::new("AF-MCP-011", arguments.to_vec()))
            .unwrap_or_default()
    };
    for field in af_agent::meanings::PACKET_REF_FIELDS {
        let mut without = whole.clone();
        without.as_object_mut().map(|fields| fields.remove(field));
        assert_ne!(without, whole, "setup: {field}");
        let Err((code, arguments)) = assess(&mut core, &without.to_string(), &ids[0]) else {
            panic!("{field}: taken");
        };
        assert_eq!(
            (code.as_str(), arguments.as_slice()),
            ("AF-MCP-011", &[format!("packet.{field}")][..])
        );
        let said = said(&arguments);
        assert!(
            said.contains(&format!("The reference has no {field}.")),
            "{said}"
        );
        assert!(said.contains("packet_ref"), "{said}");
    }
    // Not the reference at all.
    for other in ["packet_ref", "{}", "\"G3\""] {
        let Err((code, arguments)) = assess(&mut core, other, &ids[0]) else {
            panic!("{other}: taken");
        };
        assert_eq!(
            (code.as_str(), arguments.as_slice()),
            ("AF-MCP-011", &["packet".to_owned()][..])
        );
        assert!(said(&arguments).contains("packet_ref"));
        assert!(!said(&arguments).contains("The reference has no"));
    }
    assess(&mut core, &reference, &ids[0]).unwrap_or_else(|refused| panic!("{refused:?}"));
}
