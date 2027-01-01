//! An agent says an open prior finding no longer applies, and why (#832):
//! the counterpart of `cite_finding` (MF18). The finding stays open for the
//! person to resolve; only a prior finding, of the packet's node and pass,
//! with a reason; kept by the recovery copy, read by an agent in `review`,
//! and told to the page as a filing.

mod shown;

use af_agent::{
    Answer, FileFinding, Filed, NoLongerAppliesRequest, PacketRequest, Request, ReviewRequest,
};
use af_api::contract::{
    FindingShown, FindingStatus, OpenResult, ReviewOpened, ReviewResult, ReviewWrite, TextField,
};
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
    let against = (now.no_longer_applies.as_ref()).and_then(|word| word.against.clone());
    assert!(against.is_some());
    assert_eq!(
        now.no_longer_applies,
        Some(af_api::contract::NoLongerApplies {
            at: AT,
            by: Some("Ada".to_owned()),
            client: Some("Claude Code".to_owned()),
            reason: "G3 now names the stopping distance.".to_owned(),
            against,
            standing: af_api::contract::WordStanding::Current,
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

/// A finding on G3 an agent said no longer applies, as a later review does.
fn to_confirm() -> (Core, String) {
    let mut core = opened();
    let id = file(&mut core, "s1", "Vague.");
    core.review_saved_by_agent();
    no_longer(&mut core, "s1", &id, "Fixed in G3.").unwrap_or_else(|refused| panic!("{refused:?}"));
    (core, id)
}

/// The finding `id` as the page shows it, for what decides on it.
fn shown(core: &Core, id: &str) -> FindingShown {
    shown::shown(core, id).unwrap_or_else(|| panic!("no {id}"))
}

fn done(result: ReviewResult) {
    assert!(matches!(result, ReviewResult::Done { .. }), "{result:?}");
}

/// Only a person confirms the word (#1929): whatever an agent asks of the
/// finding by any tool that takes one, it stays open. A new tool that takes
/// a finding is one more to be shown so here.
#[test]
fn no_tool_of_an_agent_confirms_that_a_finding_no_longer_applies() {
    let taking: Vec<&str> = af_agent::TOOLS
        .iter()
        .filter(|tool| {
            let schema = serde_json::to_value((tool.input)()).unwrap_or_default();
            ["finding", "answers"]
                .iter()
                .any(|field| schema["properties"].get(field).is_some())
        })
        .map(|tool| tool.name)
        .collect();
    let mut asked = Vec::new();
    for session in ["s1", "s2"] {
        let (mut core, id) = to_confirm();
        let packet = packet(&mut core, session, "G3");
        let state = serde_json::from_str::<serde_json::Value>(&packet)
            .map(|read| read["state"].clone())
            .unwrap_or_default();
        let (pass, _) = first_pass();
        for (tool, arguments) in [
            (
                "amend_finding",
                serde_json::json!({ "finding": id, "problem": "Fixed." }),
            ),
            ("withdraw_finding", serde_json::json!({ "finding": id })),
            (
                "no_longer_applies",
                serde_json::json!({ "packet": packet, "pass": pass, "finding": id, "reason": "Fixed." }),
            ),
            (
                "propose",
                serde_json::json!({
                    "commands": [{ "command": "setText", "element": "G3", "field": "Statement",
                                   "text": "It stops within 40 m.", "language": "en" }],
                    "answers": id, "state": state,
                }),
            ),
            (
                "cite_finding",
                serde_json::json!({ "packet": packet, "pass": pass, "finding": id }),
            ),
        ] {
            let request = match af_agent::call(tool, Some(&arguments)) {
                Ok(af_agent::Call::Ask(request)) => request,
                Ok(af_agent::Call::Propose(request)) => Request::Propose(request),
                other => panic!("{tool}: {other:?}"),
            };
            let answered = core.answer(request, context(session)).map(|_| ());
            // Each reached the core: only a finding's own reviewer changes
            // or withdraws it, and none here is (MF20).
            let expected = match tool {
                "amend_finding" | "withdraw_finding" => Some("AF-MCP-028"),
                _ => None,
            };
            assert_eq!(
                answered.as_ref().err().map(|refused| refused.code.as_str()),
                expected,
                "{tool} by {session}"
            );
            let now = finding(&core, &id);
            assert!(
                matches!(now.status, FindingStatus::Open),
                "{tool} by {session}: {now:?}"
            );
            asked.push(tool);
        }
    }
    asked.sort_unstable();
    asked.dedup();
    let mut taking = taking;
    taking.sort_unstable();
    assert_eq!(taking, asked);
}

/// A person confirms it, takes that back with the word, and the recovery
/// copy keeps the outcome and what the word was given of.
#[test]
fn a_person_confirms_the_word_and_takes_it_back() {
    use af_api::contract::{ChallengeOutcome, WordStanding};
    let (mut core, id) = to_confirm();
    let before = finding(&core, &id);
    let takes_back = |core: &Core| core.history().takes_back;
    assert_eq!(takes_back(&core), None);
    done(core.confirm_no_longer(&id, &shown(&core, &id), Some("Bo"), AT + 1.0));
    assert_eq!(takes_back(&core), Some(id.clone()));
    let confirmed = finding(&core, &id);
    assert!(
        matches!(
            confirmed.status,
            FindingStatus::Resolved {
                outcome: Some(ChallengeOutcome::NoLongerApplies),
                ..
            }
        ),
        "{confirmed:?}"
    );
    // An agent reads that a person confirmed it.
    let Ok(Answer::Review(read)) =
        core.answer(Request::Review(ReviewRequest::default()), context("s2"))
    else {
        panic!("review");
    };
    assert_eq!(
        read.findings
            .iter()
            .find(|each| each.id == id)
            .and_then(|each| each.outcome.clone())
            .as_deref(),
        Some("no_longer_applies")
    );
    let copy = match core.recovery_copy("prechecks.sacm.xmi", AT + 2.0) {
        RecoveryCopy::Keep { copy, .. } => copy,
        other => panic!("{other:?}"),
    };
    let mut again = opened();
    assert!(!matches!(
        again.restore(copy.as_bytes()),
        af_api::contract::EditResult::Refused { .. }
    ));
    assert_eq!(finding(&again, &id), confirmed);
    assert_eq!(
        confirmed.no_longer_applies.map(|said| said.standing),
        Some(WordStanding::Current)
    );
    assert_eq!(takes_back(&again), None);

    done(core.take_back_finding(&id));
    assert_eq!(finding(&core, &id), before);
    assert_eq!(takes_back(&core), None);
}

/// The word is out of date once G3 is reworded, and the finding is not
/// confirmed: AF-REVIEW-079.
#[test]
fn a_word_out_of_date_is_told_and_not_confirmed() {
    use af_api::contract::{TextField, WordStanding};
    let (mut core, id) = to_confirm();
    core.set_text("G3", TextField::Statement, "The brake holds.");
    assert_eq!(
        finding(&core, &id)
            .no_longer_applies
            .map(|said| said.standing),
        Some(WordStanding::OutOfDate)
    );
    let refused = core.confirm_no_longer(&id, &shown(&core, &id), Some("Bo"), AT + 1.0);
    let ReviewResult::Refused { code, arguments } = refused else {
        panic!("{refused:?}");
    };
    assert_eq!((code.as_str(), arguments), ("AF-REVIEW-079", vec![id]));
    // An agent can meet it, so its meaning is told.
    assert!(af_agent::meaning("AF-REVIEW-079").is_some());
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
            answers: Vec::new(),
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

/// Still applies is of the word shown: one said since stays, to be read
/// (AF-REVIEW-076).
#[test]
fn still_applies_takes_away_only_the_word_shown() {
    let (mut core, id) = to_confirm();
    let read = shown(&core, &id);
    no_longer(&mut core, "s2", &id, "The requirement is gone.")
        .unwrap_or_else(|refused| panic!("{refused:?}"));
    let now = finding(&core, &id);
    let ReviewResult::Refused { code, .. } = core.confirm_finding(&id, &read) else {
        panic!("taken away unread");
    };
    assert_eq!(code, "AF-REVIEW-076");
    assert_eq!(finding(&core, &id), now);
    done(core.confirm_finding(&id, &shown(&core, &id)));
    assert_eq!(finding(&core, &id).no_longer_applies, None);
}

/// A person says how they resolved it, whatever the page asks for:
/// AF-REVIEW-080. Confirming the agent's word says it.
#[test]
fn a_person_says_how_a_finding_was_resolved() {
    for note in [None, Some(" ")] {
        let (mut core, id) = to_confirm();
        let before = finding(&core, &id);
        let ReviewResult::Refused { code, arguments } =
            core.resolve_finding(&id, None, None, note, AT)
        else {
            panic!("resolved with {note:?}");
        };
        assert_eq!(
            (code.as_str(), arguments),
            ("AF-REVIEW-080", vec![id.clone()])
        );
        assert_eq!(finding(&core, &id), before);
        done(core.resolve_finding(&id, None, None, Some("Reworded."), AT));
    }
}

/// Undo of the case and of the decisions on findings go back in the order
/// they were made, a proposal looked at meanwhile or not.
#[test]
fn decisions_and_changes_of_the_case_are_undone_the_last_first() {
    use af_api::contract::TextField;
    let (mut core, first) = to_confirm();
    let second = file(&mut core, "s3", "Two claims.");
    core.set_text("G1", TextField::Statement, "The brake holds.");
    done(core.confirm_no_longer(&first, &shown(&core, &first), None, AT));
    done(core.resolve_finding(&second, None, None, Some("Split."), AT));
    core.set_text("G1", TextField::Statement, "The brake stops the car.");
    assert_eq!(core.history().takes_back, None);
    core.undo();
    assert_eq!(core.history().takes_back, Some(second.clone()));
    // A proposal shown: Undo is of its own changes. Closed, as it was.
    assert!(!matches!(
        core.start_proposal(None, None, AT),
        af_api::contract::EditResult::Refused { .. }
    ));
    assert_eq!(core.history().takes_back, None);
    core.close_proposal(AT);
    assert_eq!(core.history().takes_back, Some(second.clone()));
    done(core.take_back_finding(&second));
    assert_eq!(core.history().takes_back, Some(first.clone()));
    done(core.take_back_finding(&first));
    assert_eq!(core.history().takes_back, None);
    assert!(core.history().can_undo);
    let open = |id: &str| matches!(finding(&core, id).status, FindingStatus::Open);
    assert!(open(&first) && open(&second));
}

/// An edit of an open finding takes an agent's word on it away: not one
/// said since the edit began, which is read first (AF-REVIEW-076). One of a
/// finding confirmed on its word is refused until it is opened again.
#[test]
fn an_edit_takes_away_no_word_unread_and_changes_nothing_confirmed() {
    let (mut core, id) = to_confirm();
    let read = shown(&core, &id);
    let edit = |core: &mut Core, read: &FindingShown| {
        core.edit_finding(&id, Some(read), &read.guidelines, "Reworded.", None, AT)
    };
    let refused = |result: ReviewResult| match result {
        ReviewResult::Refused { code, arguments } => (code, arguments),
        done => panic!("not refused: {done:?}"),
    };
    no_longer(&mut core, "s2", &id, "The requirement is gone.")
        .unwrap_or_else(|refused| panic!("{refused:?}"));
    let now = finding(&core, &id);
    assert_eq!(
        refused(edit(&mut core, &read)),
        ("AF-REVIEW-076".to_owned(), vec![id.clone()])
    );
    assert_eq!(finding(&core, &id), now);

    let read = shown(&core, &id);
    done(core.confirm_no_longer(&id, &read, None, AT));
    let (now, read) = (finding(&core, &id), shown(&core, &id));
    assert_eq!(
        refused(edit(&mut core, &read)),
        ("AF-REVIEW-081".to_owned(), vec![id.clone()])
    );
    assert_eq!(finding(&core, &id), now);
    done(core.take_back_finding(&id));
    let read = shown(&core, &id);
    done(edit(&mut core, &read));
    assert_eq!(finding(&core, &id).no_longer_applies, None);
}

/// A recovery copy that says confirmed in a way none is, is none of this
/// build's: with no word, a blank one, or as a challenge's that is not one.
#[test]
fn a_recovery_copy_that_says_confirmed_as_none_is_is_refused() {
    let (mut core, id) = to_confirm();
    done(core.confirm_no_longer(&id, &shown(&core, &id), None, AT));
    let RecoveryCopy::Keep { copy, .. } = core.recovery_copy("prechecks.sacm.xmi", AT) else {
        panic!("no copy");
    };
    let restored = |change: &dyn Fn(&mut serde_json::Value)| {
        let mut value: serde_json::Value =
            serde_json::from_str(&copy).unwrap_or_else(|error| panic!("{error}"));
        change(&mut value["review"]["findings"][0]);
        let result = opened().restore(value.to_string().as_bytes());
        !matches!(result, af_api::contract::EditResult::Refused { .. })
    };
    let fixed = serde_json::json!({"how": "fixed", "confirmed": true});
    assert!(restored(&|_| ()), "setup");
    assert!(!restored(&|finding| {
        let word = finding.as_object_mut();
        assert!(
            word.and_then(|finding| finding.remove("noLongerApplies"))
                .is_some()
        );
    }));
    assert!(!restored(&|finding| {
        finding["noLongerApplies"]["reason"] = " ".into();
    }));
    let outcome = |finding: &mut serde_json::Value| {
        assert_eq!(finding["outcome"]["how"], "noLongerApplies");
        finding["outcome"] = fixed.clone();
    };
    assert!(!restored(&outcome));
    assert!(!restored(&|finding| finding["doubt"] = "rebutting".into()));
    assert!(restored(&|finding| {
        outcome(finding);
        finding["doubt"] = "rebutting".into();
    }));
}

/// Several are confirmed in one step, each said to be so together, and one
/// Undo takes them all back, the agents' words with them; a recovery copy
/// and a report keep that they were together.
#[test]
fn issue_1929_several_are_confirmed_in_one_step_and_undone_in_one() {
    let (mut core, all) = two_to_confirm();
    let before: Vec<_> = all.iter().map(|id| finding(&core, id)).collect();
    done(core.confirm_together(&chosen(&core, &all), Some("Bo"), AT + 1.0));
    let confirmed: Vec<_> = all.iter().map(|id| finding(&core, id)).collect();
    for each in &confirmed {
        let FindingStatus::Resolved {
            at, by, together, ..
        } = &each.status
        else {
            panic!("{each:?}");
        };
        assert_eq!((at, by.as_deref()), (&(AT + 1.0), Some("Bo")));
        assert_eq!(*together, Some(2));
    }
    assert_eq!(core.history().takes_back.as_ref(), Some(&all[0]));
    let copy = match core.recovery_copy("prechecks.sacm.xmi", AT + 2.0) {
        RecoveryCopy::Keep { copy, .. } => copy,
        other => panic!("{other:?}"),
    };
    let mut again = opened();
    assert!(!matches!(
        again.restore(copy.as_bytes()),
        af_api::contract::EditResult::Refused { .. }
    ));
    let kept: Vec<_> = all.iter().map(|id| finding(&again, id)).collect();
    assert_eq!(kept, confirmed);

    let taken = core.take_back_finding(&all[0]);
    assert!(
        matches!(
            taken,
            ReviewResult::Done {
                taken_back: Some(2),
                ..
            }
        ),
        "{taken:?}"
    );
    let after: Vec<_> = all.iter().map(|id| finding(&core, id)).collect();
    assert_eq!(after, before);
    assert_eq!(core.history().takes_back, None);
}

/// One that needs work, as no agent has said that it no longer applies, is
/// not closed with the others: it is named and nothing is confirmed.
#[test]
fn issue_1929_one_that_needs_work_is_not_closed_with_the_others() {
    let (mut core, all) = two_to_confirm();
    let work = file(&mut core, "s4", "Two claims.");
    let open = |core: &Core, id: &str| matches!(finding(core, id).status, FindingStatus::Open);
    let with = [all.clone(), vec![work.clone()]].concat();
    let ReviewResult::Refused { code, arguments } =
        core.confirm_together(&chosen(&core, &with), Some("Bo"), AT + 1.0)
    else {
        panic!("confirmed");
    };
    assert_eq!(
        (code.as_str(), arguments),
        ("AF-REVIEW-079", vec![work.clone()])
    );
    assert!(with.iter().all(|id| open(&core, id)));
    assert_eq!(core.history().takes_back, None);
    // The first that would be refused alone is the one named, whatever is
    // wrong with a later one: here the second needs work, and the third says
    // another thing than was read.
    let mut each = chosen(&core, &[all[0].clone(), work.clone(), all[1].clone()]);
    each[2].shown.problem = "Something else.".to_owned();
    let ReviewResult::Refused { code, arguments } = core.confirm_together(&each, None, AT + 1.0)
    else {
        panic!("confirmed");
    };
    assert_eq!(
        (code.as_str(), arguments),
        ("AF-REVIEW-079", vec![work.clone()])
    );
    // Nor is one confirmed whose element changed since the word was said,
    // though the page showed the word as it is; and it is the one named,
    // before a later one that says another thing than was read.
    let mut read = chosen(&core, &all);
    read[1].shown.problem = "Something else.".to_owned();
    assert!(matches!(
        core.set_text("G3", TextField::Statement, "The brake stops the car."),
        af_api::contract::EditResult::Applied { .. }
    ));
    let before = core
        .review()
        .map(|review| (review.revision, review.findings));
    let ReviewResult::Refused { code, arguments } = core.confirm_together(&read, None, AT + 1.0)
    else {
        panic!("confirmed");
    };
    assert_eq!(
        (code.as_str(), arguments),
        ("AF-REVIEW-079", vec![all[0].clone()])
    );
    let after = core
        .review()
        .map(|review| (review.revision, review.findings));
    assert_eq!(after, before);
    core.undo();
    // Without it, the others are, and it stays open.
    done(core.confirm_together(&chosen(&core, &all), Some("Bo"), AT + 1.0));
    assert!(open(&core, &work));
    // The same one twice is no choice of two.
    let (mut core, all) = two_to_confirm();
    let twice = [all[0].clone(), all[0].clone()];
    assert!(matches!(
        core.confirm_together(&chosen(&core, &twice), None, AT),
        ReviewResult::Refused { .. }
    ));
    // Of none, nothing is done; of one, it is as confirmed alone.
    done(core.confirm_together(&[], None, AT));
    assert!(all.iter().all(|id| open(&core, id)));
    done(core.confirm_together(&chosen(&core, &all[..1]), None, AT));
    assert!(matches!(
        finding(&core, &all[0]).status,
        FindingStatus::Resolved { together: None, .. }
    ));
}

/// Two findings on G3 an agent said no longer apply.
fn two_to_confirm() -> (Core, Vec<String>) {
    let (mut core, first) = to_confirm();
    let second = file(&mut core, "s2", "Names no hazard.");
    core.review_saved_by_agent();
    no_longer(&mut core, "s2", &second, "It names it now.")
        .unwrap_or_else(|refused| panic!("{refused:?}"));
    (core, vec![first, second])
}

/// Those `ids`, as the page shows them, to confirm together.
fn chosen(core: &Core, ids: &[String]) -> Vec<af_api::contract::FindingRead> {
    ids.iter()
        .map(|id| af_api::contract::FindingRead {
            id: id.clone(),
            shown: shown(core, id),
        })
        .collect()
}

/// An agent's `propose` rewording G3, with `answers` as given in JSON: the
/// id of what it filed, or the refusal.
fn propose_answering(
    core: &mut Core,
    answers: serde_json::Value,
) -> Result<String, (String, Vec<String>)> {
    let state = match core.answer(Request::CaseOverview, context("s9")) {
        Ok(Answer::Overview(overview)) => overview.of.state,
        other => panic!("{other:?}"),
    };
    let asked: af_agent::ProposeRequest = serde_json::from_value(serde_json::json!({
        "commands": [{
            "command": "setText", "element": "G3", "field": "Statement",
            "text": "The brake stops the car within 40 m.", "language": "en"
        }],
        "state": state,
        "answers": answers,
    }))
    .unwrap_or_else(|error| panic!("{error}"));
    match core.answer(Request::Propose(asked), context("s9")) {
        Ok(Answer::Proposed(proposed)) => Ok(proposed
            .proposal
            .unwrap_or_else(|| panic!("filed as no proposal"))),
        Ok(other) => panic!("{other:?}"),
        Err(refusal) => Err((refusal.code, refusal.arguments)),
    }
}

/// What `review` tells an agent the proposal `id` answers.
fn told_answers(core: &mut Core, id: &str) -> Vec<String> {
    match core.answer(Request::Review(ReviewRequest::default()), context("s9")) {
        Ok(Answer::Review(review)) => review
            .proposals
            .into_iter()
            .find(|proposal| proposal.id == id)
            .map(|proposal| proposal.answers)
            .unwrap_or_else(|| panic!("no {id}")),
        other => panic!("{other:?}"),
    }
}

#[test]
fn issue_1929_an_agents_proposal_answers_several_and_the_user_leaves_one_open() {
    let mut core = opened();
    let all = ["Vague.", "Names no hazard.", "States no speed."]
        .map(|problem| file(&mut core, "s1", problem));
    let id = propose_answering(&mut core, serde_json::json!(all))
        .unwrap_or_else(|refused| panic!("{refused:?}"));
    assert_eq!(told_answers(&mut core, &id), all);
    // The user sees each before accepting.
    let shown = core.review().unwrap_or_else(|| panic!("a review"));
    assert_eq!(shown.proposals[0].answers, all);
    assert!(matches!(
        core.accept_chain_read(
            std::slice::from_ref(&id),
            &[Some("Accepted.".to_owned())],
            &chosen(&core, &[all[0].clone(), all[2].clone()]),
            Some("Ada"),
            AT,
        ),
        af_api::contract::EditResult::Applied { .. }
    ));
    let waits = all
        .clone()
        .map(|id| matches!(finding(&core, &id).status, FindingStatus::Open));
    assert_eq!(waits, [false, true, false]);
    // The one left open is as any open finding: its agent may amend it.
    amended(&mut core, &all[1], "Names no hazard of the brake.")
        .unwrap_or_else(|refused| panic!("{refused:?}"));
    assert_eq!(
        amended(&mut core, &all[0], "x").err(),
        Some(("AF-REVIEW-057".to_owned(), vec![all[0].clone(), id]))
    );
}

/// The agent of session `s1` amends what `finding` says to `problem`.
fn amended(core: &mut Core, finding: &str, problem: &str) -> Result<(), (String, Vec<String>)> {
    let asked = af_agent::AmendFinding {
        finding: finding.to_owned(),
        problem: Some(problem.to_owned()),
        repair: None,
        guideline: None,
    };
    match core.answer(Request::AmendFinding(asked), context("s1")) {
        Ok(_) => Ok(()),
        Err(refusal) => Err((refusal.code, refusal.arguments)),
    }
}

/// An agent may amend a finding between the user reading it and Accept: what
/// was read is what is decided on, so nothing is accepted (#1929).
#[test]
fn issue_1929_a_finding_amended_since_it_was_read_refuses_the_accept() {
    let mut core = opened();
    let all = ["Vague.", "Names no hazard."].map(|problem| file(&mut core, "s1", problem));
    let id = propose_answering(&mut core, serde_json::json!(all))
        .unwrap_or_else(|refused| panic!("{refused:?}"));
    let ids = std::slice::from_ref(&id);
    let note = [Some("Accepted.".to_owned())];
    let read = chosen(&core, &all);
    amended(&mut core, &all[1], "Another thing.").unwrap_or_else(|refused| panic!("{refused:?}"));
    let state = |core: &Core| (core.revision(), core.review().map(|review| review.revision));
    let before = state(&core);
    let accept = |core: &mut Core, read: &[_]| core.accept_chain_read(ids, &note, read, None, AT);
    // The one that changed is named.
    let changed = af_api::contract::EditResult::RefusedFor {
        code: "AF-REVIEW-076".to_owned(),
        finding: all[1].clone(),
    };
    assert_eq!(accept(&mut core, &read), changed);
    assert_eq!(state(&core), before);
    let read = chosen(&core, &all);
    // One the user leaves open is not asked about.
    let mut left = read.clone();
    left.truncate(1);
    amended(&mut core, &all[1], "A third.").unwrap_or_else(|refused| panic!("{refused:?}"));
    assert_eq!(accept(&mut core, &read), changed);
    assert!(matches!(
        accept(&mut core, &left),
        af_api::contract::EditResult::Applied { .. }
    ));
}

/// Withdrawn by its agent, resolved or removed since it was read, a finding
/// is not as it was read either, though it may say the same (#1929).
#[test]
fn issue_1929_a_finding_withdrawn_resolved_or_removed_since_refuses_the_accept() {
    type Since = fn(&mut Core, &str);
    let since: [(&str, Since); 3] = [
        ("withdrawn", |core, id| {
            let asked = af_agent::WithdrawFinding {
                finding: id.to_owned(),
            };
            core.answer(Request::WithdrawFinding(asked), context("s1"))
                .unwrap_or_else(|refused| panic!("{refused:?}"));
        }),
        ("resolved", |core, id| {
            done(core.resolve_finding(id, None, None, Some("Reworded."), AT));
        }),
        ("removed", |core, id| done(core.remove_finding(id))),
    ];
    for (said, change) in since {
        let mut core = opened();
        let all = ["Vague.", "Names no hazard."].map(|problem| file(&mut core, "s1", problem));
        let id = propose_answering(&mut core, serde_json::json!(all))
            .unwrap_or_else(|refused| panic!("{refused:?}"));
        let read = chosen(&core, &all);
        change(&mut core, &all[1]);
        let state = |core: &Core| {
            let review = core.review().unwrap_or_else(|| panic!("a review"));
            (core.revision(), review.revision, review.findings)
        };
        let before = state(&core);
        let note = [Some("Accepted.".to_owned())];
        assert_eq!(
            core.accept_chain_read(&[id], &note, &read, None, AT),
            af_api::contract::EditResult::RefusedFor {
                code: "AF-REVIEW-076".to_owned(),
                finding: all[1].clone(),
            },
            "{said}"
        );
        assert_eq!(state(&core), before, "{said}");
    }
}

#[test]
fn issue_1929_an_agent_may_still_name_one_finding_as_a_text_or_none() {
    let mut core = opened();
    let finding = file(&mut core, "s1", "Vague.");
    let refused = propose_answering(&mut core, serde_json::json!([&finding, "F9"])).err();
    assert_eq!(
        refused,
        Some(("AF-REVIEW-009".to_owned(), vec!["F9".to_owned()]))
    );
    let one = propose_answering(&mut core, serde_json::json!(&finding))
        .unwrap_or_else(|refused| panic!("{refused:?}"));
    assert_eq!(told_answers(&mut core, &one), [finding]);
    let none = propose_answering(&mut core, serde_json::Value::Null)
        .unwrap_or_else(|refused| panic!("{refused:?}"));
    assert!(told_answers(&mut core, &none).is_empty());
}

/// Two decisions on one finding are told apart, for what the shell puts
/// between them (#2023), and the first is named again once the second is
/// taken back.
#[test]
fn issue_2023_two_decisions_on_one_finding_are_at_two_places() {
    let (mut core, id) = to_confirm();
    let at = |core: &Core| (core.history().takes_back, core.history().takes_back_at);
    assert_eq!(at(&core), (None, None));
    done(core.confirm_no_longer(&id, &shown(&core, &id), Some("Bo"), AT + 1.0));
    assert_eq!(at(&core), (Some(id.clone()), Some(0)));
    done(core.reopen_finding(&id));
    assert_eq!(at(&core), (Some(id.clone()), Some(1)));
    done(core.take_back_finding(&id));
    assert_eq!(at(&core), (Some(id.clone()), Some(0)));
}
