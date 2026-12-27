//! An agent in the challenge round (G2 of `docs/roadmap/challenge-round.md`):
//! the user's setting for when an agent may challenge and its two refusals
//! (CR11, AF-MCP-029 and AF-MCP-030), a challenge filed with its kind of
//! doubt under a challenge request (CR4), a node marked as challenged with
//! nothing found in place of a pass (CR6), the request's kind in
//! `review_request` (CR3), and a challenge's doubt and outcome in `review`
//! and `review_changes` (CR7).

use af_agent::{
    Answer, ChallengeSetting, Doubt, FileFinding, InApplication, MarkRequest, PacketRequest,
    ProposeRequest, ProposedCommand, Refusal, Request, ReviewRequest, WhichRequest,
};
use af_api::contract::{
    Doubt as PersonsDoubt, EditResult, OpenResult, OutlineRelation, RecordResult, ReviewScope,
};
use af_api::{AgentContext, Core};
use af_layout::Style;

const AT: f64 = 1_764_000_000_000.0;

fn context() -> AgentContext<'static> {
    context_as("s1", AT)
}

/// The af-mcp session `session` calling at `at`.
fn context_as(session: &'static str, at: f64) -> AgentContext<'static> {
    AgentContext {
        answerer: "app-1",
        case: "prechecks.sacm.xmi",
        client: Some("Claude Code"),
        session,
        at,
        mode: af_agent::modes::APPLICATION,
    }
}

/// prechecks.sacm.xmi: G1 argued over S1 into G2, G3 and G5; G4 under G2,
/// with Sn1 to Sn6 under it.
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

fn asked(core: &mut Core, request: Request) -> Result<Answer, (String, Vec<String>)> {
    asked_as(core, context(), request)
}

fn asked_as(
    core: &mut Core,
    context: AgentContext<'static>,
    request: Request,
) -> Result<Answer, (String, Vec<String>)> {
    core.answer(request, context)
        .map_err(|refusal: Refusal| (refusal.code, refusal.arguments))
}

/// The claim profile's pass that has SU.1, the guideline a challenge applies.
fn challenge_pass() -> String {
    let catalogue = af_sccg::built_in().unwrap_or_else(|error| panic!("{error:?}"));
    catalogue
        .review_profiles
        .iter()
        .find(|profile| profile.id == "claim_review")
        .and_then(|profile| {
            profile
                .review_passes
                .iter()
                .find(|pass| pass.guideline_ids.iter().any(|id| id == "SU.1"))
        })
        .map(|pass| pass.id.clone())
        .unwrap_or_else(|| panic!("setup: no pass with SU.1"))
}

fn packet(core: &mut Core, node: &str) -> String {
    match asked(
        core,
        Request::ReviewPacket(PacketRequest {
            node: node.to_owned(),
            intent: None,
            pass: None,
            passes_only: None,
        }),
    ) {
        Ok(Answer::Packet(packet)) => packet.packet_ref,
        other => panic!("{other:?}"),
    }
}

/// An agent's challenge on `node`: the finding's id, or the refusal.
fn challenge(
    core: &mut Core,
    node: &str,
    doubt: Option<Doubt>,
) -> Result<String, (String, Vec<String>)> {
    let packet = packet(core, node);
    match asked(
        core,
        Request::FileFinding(FileFinding {
            packet,
            pass: Some(challenge_pass()),
            guideline: "SU.1".to_owned(),
            problem: "The claim may not hold in rain.".to_owned(),
            repair: Some("Show the braking distance on a wet road.".to_owned()),
            reviewer: None,
            doubt,
        }),
    )? {
        Answer::Filed(filed) => Ok(filed.finding.unwrap_or_else(|| panic!("no id"))),
        other => panic!("{other:?}"),
    }
}

fn not_asked(setting: &str, node: &str) -> Result<String, (String, Vec<String>)> {
    Err((
        "AF-MCP-029".to_owned(),
        vec![setting.to_owned(), node.to_owned()],
    ))
}

fn ask_challenge(core: &mut Core, nodes: &[&str]) {
    assert!(
        matches!(
            core.ask_challenge(
                ReviewScope::Branch,
                nodes.iter().map(|node| (*node).to_owned()).collect(),
                None,
                AT,
            ),
            af_api::contract::ReviewResult::Done { .. }
        ),
        "setup"
    );
}

fn review(core: &mut Core) -> af_agent::Review {
    match asked(core, Request::Review(ReviewRequest::default())) {
        Ok(Answer::Review(review)) => review,
        other => panic!("{other:?}"),
    }
}

#[test]
fn cr11_when_i_ask_an_agents_challenge_is_taken_only_on_a_node_of_a_challenge_request() {
    let mut core = opened();
    assert_eq!(core.agent_challenges(), ChallengeSetting::WhenAsked);
    // No request: refused, nothing filed.
    assert_eq!(
        challenge(&mut core, "G3", Some(Doubt::Rebutting)),
        not_asked("whenAsked", "G3")
    );
    assert!(review(&mut core).findings.is_empty());
    // Under a challenge request of G3 and G4: taken on its nodes, with the
    // kind of doubt, and refused on another.
    ask_challenge(&mut core, &["G3", "G4"]);
    let id = challenge(&mut core, "G3", Some(Doubt::Undercutting))
        .unwrap_or_else(|refused| panic!("{refused:?}"));
    assert_eq!(
        challenge(&mut core, "G2", Some(Doubt::Rebutting)),
        not_asked("whenAsked", "G2")
    );
    // A finding with no doubt on another node is no challenge: taken.
    assert!(challenge(&mut core, "G2", None).is_ok());
    let read = review(&mut core);
    let filed = read
        .findings
        .iter()
        .find(|finding| finding.id == id)
        .unwrap_or_else(|| panic!("{id}"));
    assert_eq!(filed.doubt.as_deref(), Some("undercutting"));
    assert_eq!(filed.status, "open");
    // A review request replaces it: the agent's challenge is refused again.
    assert!(matches!(
        core.ask_review(ReviewScope::Element, vec!["G3".to_owned()], None, AT),
        af_api::contract::ReviewResult::Done { .. }
    ));
    assert_eq!(
        challenge(&mut core, "G3", Some(Doubt::Rebutting)),
        not_asked("whenAsked", "G3")
    );
}

#[test]
fn cr11_while_it_builds_takes_a_challenge_at_any_time_and_never_takes_none() {
    let mut core = opened();
    core.set_agent_challenges(ChallengeSetting::WhileBuilding);
    assert!(challenge(&mut core, "G3", Some(Doubt::Rebutting)).is_ok());
    core.set_agent_challenges(ChallengeSetting::Never);
    ask_challenge(&mut core, &["G2"]);
    assert_eq!(
        challenge(&mut core, "G2", Some(Doubt::Undermining)),
        not_asked("never", "G2")
    );
    // A person's challenge is never refused by the setting.
    let persons = core.file_challenge(
        "G5",
        &["SU.1".to_owned()],
        "It may be false.",
        None,
        PersonsDoubt::Rebutting,
        Some("Ana"),
        AT,
    );
    assert!(
        matches!(persons, af_api::contract::ReviewResult::Done { .. }),
        "{persons:?}"
    );
}

#[test]
fn cr11_an_agents_counter_goal_is_refused_unless_it_may_challenge_while_it_builds() {
    let mut core = opened();
    let propose = |core: &mut Core, preview: bool| {
        let state = match asked(core, Request::CaseOverview) {
            Ok(Answer::Overview(overview)) => overview.of.state,
            other => panic!("{other:?}"),
        };
        let commands = serde_json::json!([
            { "command": "setText", "element": "G3", "field": "Statement",
              "text": "Braking is commanded only by the driver.", "language": "en" },
            { "command": "challenge", "at": "G3", "line": null, "kind": "Goal" }
        ]);
        asked(
            core,
            Request::Propose(ProposeRequest {
                commands: commands
                    .as_array()
                    .cloned()
                    .unwrap_or_default()
                    .into_iter()
                    .map(|command| {
                        ProposedCommand(command.as_object().cloned().unwrap_or_default())
                    })
                    .collect(),
                answers: None,
                state,
                preview: Some(preview),
                reviewer: None,
                after: None,
                new_pattern: None,
                why: None,
            }),
        )
        .map(|_| ())
    };
    let refused = |setting: &str| {
        Err((
            "AF-MCP-030".to_owned(),
            vec![setting.to_owned(), "2".to_owned()],
        ))
    };
    // Under a challenge request too: a doubt is a finding (CR1).
    ask_challenge(&mut core, &["G3"]);
    assert_eq!(propose(&mut core, true), refused("whenAsked"));
    assert_eq!(propose(&mut core, false), refused("whenAsked"));
    core.set_agent_challenges(ChallengeSetting::Never);
    assert_eq!(propose(&mut core, false), refused("never"));
    assert!(review(&mut core).proposals.is_empty());
    core.set_agent_challenges(ChallengeSetting::WhileBuilding);
    assert_eq!(propose(&mut core, false), Ok(()));
    assert_eq!(review(&mut core).proposals.len(), 1);
}

#[test]
fn cr6_a_node_challenged_with_nothing_found_is_marked_in_place_of_a_pass() {
    let mut core = opened();
    ask_challenge(&mut core, &["G3"]);
    let at = packet(&mut core, "G3");
    let mark = |core: &mut Core, pass: Option<String>| {
        asked(
            core,
            Request::MarkNothingFound(MarkRequest {
                packet: at.clone(),
                pass,
                reviewer: None,
                challenge: Some(true),
            }),
        )
        .map(|_| ())
    };
    // With a pass too: which it is, is not clear.
    assert_eq!(
        mark(&mut core, Some(challenge_pass())),
        Err(("AF-MCP-011".to_owned(), vec!["pass".to_owned()]))
    );
    assert_eq!(mark(&mut core, None), Ok(()));
    let marks = review(&mut core).marks;
    assert_eq!(marks.len(), 1, "{marks:?}");
    assert!(marks[0].challenge);
    assert_eq!(
        (marks[0].node.id.as_str(), marks[0].pass.as_deref()),
        ("G3", None)
    );
    // A challenge then filed on it takes the mark away (CR6), and the node
    // is not marked while it is open (AF-REVIEW-049).
    challenge(&mut core, "G3", Some(Doubt::Rebutting)).unwrap_or_else(|r| panic!("{r:?}"));
    assert!(review(&mut core).marks.is_empty());
    assert!(matches!(mark(&mut core, None), Err((code, _)) if code == "AF-REVIEW-049"));
}

#[test]
fn cr3_review_request_gives_the_requests_kind() {
    let mut core = opened();
    let held = |id: &str| InApplication {
        asked: Some(af_agent::AskedReview {
            id: id.to_owned(),
            scope: "element".to_owned(),
            nodes: vec!["G3".to_owned()],
            at: 1_764_000_000_000,
        }),
        selected: None,
    };
    let kind = |core: &mut Core, id: &str| match asked(
        core,
        Request::ReviewRequest(held(id), WhichRequest::default()),
    ) {
        Ok(Answer::ReviewRequested(requested)) => requested
            .request
            .map(|request| request.kind)
            .unwrap_or_default(),
        other => panic!("{other:?}"),
    };
    assert!(matches!(
        core.ask_review(ReviewScope::Element, vec!["G3".to_owned()], None, AT),
        af_api::contract::ReviewResult::Done { .. }
    ));
    assert_eq!(kind(&mut core, "R1"), "review");
    ask_challenge(&mut core, &["G3"]);
    assert_eq!(kind(&mut core, "R2"), "challenge");
}

/// G1's PROPOSED 13, for an agent: a challenge recorded in the case whose
/// counter goal is gone is open again in `review`, as the user sees it.
#[test]
fn cr7_an_agent_reads_how_a_challenge_ended_and_one_recorded_open_again_once_its_counter_goal_is_gone()
 {
    let mut core = opened();
    ask_challenge(&mut core, &["G3"]);
    let id = challenge(&mut core, "G3", Some(Doubt::Rebutting)).unwrap_or_else(|r| panic!("{r:?}"));
    let since = review(&mut core).since;
    let revision = core.revision();
    let RecordResult::Recorded { counter_goal, .. } =
        core.record_challenge(&id, None, Some("Bo"), None, AT + 1.0, revision)
    else {
        panic!("recorded");
    };
    let read = |core: &mut Core| {
        review(core)
            .findings
            .into_iter()
            .find(|finding| finding.id == id)
            .unwrap_or_else(|| panic!("{id}"))
    };
    let recorded = read(&mut core);
    assert_eq!(
        (
            recorded.status.as_str(),
            recorded.outcome.as_deref(),
            recorded.counter_goal.as_deref(),
            recorded.counter_goal_gone
        ),
        (
            "resolved",
            Some("recorded"),
            Some(counter_goal.as_str()),
            false
        )
    );
    // review_changes says how it ended.
    let changes = match asked(
        &mut core,
        Request::ReviewChanges(af_agent::ReviewChangesRequest {
            since: since.clone(),
            wait: None,
        }),
    ) {
        Ok(Answer::ReviewChanges(changes)) => changes,
        other => panic!("{other:?}"),
    };
    let resolved = changes
        .resolved
        .iter()
        .find(|each| each.id == id)
        .unwrap_or_else(|| panic!("{changes:?}"));
    assert_eq!(
        (
            resolved.outcome.as_deref(),
            resolved.counter_goal.as_deref()
        ),
        (Some("recorded"), Some(counter_goal.as_str()))
    );
    // Undone, the counter goal is gone: open again.
    assert!(matches!(core.undo(), EditResult::Applied { .. }));
    let gone = read(&mut core);
    assert_eq!(
        (
            gone.status.as_str(),
            gone.outcome.as_deref(),
            gone.counter_goal_gone
        ),
        ("open", Some("recorded"), true)
    );
    // review_changes no longer says it was resolved: it is open again.
    match asked(
        &mut core,
        Request::ReviewChanges(af_agent::ReviewChangesRequest { since, wait: None }),
    ) {
        Ok(Answer::ReviewChanges(changes)) => assert!(
            changes.resolved.iter().all(|each| each.id != id),
            "{changes:?}"
        ),
        other => panic!("{other:?}"),
    }
}

/// CR6 under CR11: a node marked as challenged with nothing found is a
/// challenge too, taken as the setting says, as a finding with a doubt is.
#[test]
fn cr11_a_node_marked_as_challenged_is_taken_as_the_setting_says() {
    let mut core = opened();
    let mark = |core: &mut Core| {
        let packet = packet(core, "G3");
        asked(
            core,
            Request::MarkNothingFound(MarkRequest {
                packet,
                pass: None,
                reviewer: None,
                challenge: Some(true),
            }),
        )
        .map(|_| ())
    };
    let refused = |setting: &str| {
        Err((
            "AF-MCP-029".to_owned(),
            vec![setting.to_owned(), "G3".to_owned()],
        ))
    };
    assert_eq!(mark(&mut core), refused("whenAsked"));
    // A review request is not a challenge request.
    assert!(matches!(
        core.ask_review(ReviewScope::Element, vec!["G3".to_owned()], None, AT),
        af_api::contract::ReviewResult::Done { .. }
    ));
    assert_eq!(mark(&mut core), refused("whenAsked"));
    ask_challenge(&mut core, &["G3"]);
    core.set_agent_challenges(ChallengeSetting::Never);
    assert_eq!(mark(&mut core), refused("never"));
    assert!(review(&mut core).marks.is_empty());
    core.set_agent_challenges(ChallengeSetting::WhenAsked);
    assert_eq!(mark(&mut core), Ok(()));
}

/// `amend_finding` (#997) keeps a challenge's kind of doubt: it corrects
/// the text, and takes no doubt.
#[test]
fn an_amended_challenge_keeps_its_kind_of_doubt() {
    let mut core = opened();
    ask_challenge(&mut core, &["G3"]);
    let id = challenge(&mut core, "G3", Some(Doubt::Undermining))
        .unwrap_or_else(|refused| panic!("{refused:?}"));
    let amended = asked(
        &mut core,
        Request::AmendFinding(af_agent::AmendFinding {
            finding: id.clone(),
            problem: Some("The claim may not hold on ice.".to_owned()),
            repair: None,
            guideline: None,
        }),
    );
    assert!(matches!(amended, Ok(Answer::Filed(_))), "{amended:?}");
    let read = review(&mut core);
    let finding = read
        .findings
        .iter()
        .find(|finding| finding.id == id)
        .unwrap_or_else(|| panic!("{id}"));
    assert_eq!(
        (finding.problem.as_str(), finding.doubt.as_deref()),
        ("The claim may not hold on ice.", Some("undermining"))
    );
}

/// A refuted challenge recorded in the case (CR8) names its counter goal to
/// an agent, in `review` and in a packet, only while its counter goals are
/// in the case: undone, it stays refuted, naming nothing that is not there,
/// and is not open again.
#[test]
fn cr8_an_agent_is_told_a_refutations_counter_goal_only_while_it_is_there() {
    let mut core = opened();
    ask_challenge(&mut core, &["G3"]);
    let id = challenge(&mut core, "G3", Some(Doubt::Rebutting))
        .unwrap_or_else(|refused| panic!("{refused:?}"));
    let revision = core.revision();
    let RecordResult::Recorded { counter_goal, .. } = core.record_refutation(
        &id,
        None,
        Some("Bo"),
        Some("Ice is tested."),
        AT + 1.0,
        revision,
    ) else {
        panic!("recorded");
    };
    let told = |core: &mut Core| {
        let finding = review(core)
            .findings
            .into_iter()
            .find(|finding| finding.id == id)
            .unwrap_or_else(|| panic!("{id}"));
        let packet = match asked_as(
            core,
            context_as("s2", AT + 2.0),
            Request::ReviewPacket(PacketRequest {
                node: "G3".to_owned(),
                intent: None,
                pass: None,
                passes_only: None,
            }),
        ) {
            Ok(Answer::Packet(packet)) => packet.packet,
            other => panic!("{other:?}"),
        };
        let prior = packet["data_packages"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|package| package["id"] == "CHANGE_HISTORY")
            .flat_map(|package| package["data"]["prior_findings"].as_array().cloned())
            .flatten()
            .find(|finding| finding["finding_id"] == id.as_str())
            .unwrap_or_else(|| panic!("{id} not prior: {packet}"));
        (
            finding.status,
            finding.outcome,
            finding.counter_goal,
            finding.counter_goal_gone,
            prior["outcome"].as_str().map(str::to_owned),
            prior["counter_goal"].as_str().map(str::to_owned),
            prior.get("counter_goal_gone").cloned(),
        )
    };
    let refuted = Some("refuted".to_owned());
    assert_eq!(
        told(&mut core),
        (
            "resolved".to_owned(),
            refuted.clone(),
            Some(counter_goal.clone()),
            false,
            refuted.clone(),
            Some(counter_goal.clone()),
            None
        )
    );
    assert!(matches!(core.undo(), EditResult::Applied { .. }));
    assert_eq!(
        told(&mut core),
        (
            "resolved".to_owned(),
            refuted.clone(),
            None,
            false,
            refuted,
            None,
            None
        )
    );
}

/// A challenge in another session's packet, as SCCG's `prior_findings`
/// (V29): with its kind of doubt and how it ended. Recorded, it is not
/// cited; once its counter goal is gone it is open again there (G1's
/// PROPOSED 13, for an agent) and is cited as an open one is, and its
/// citation under a later challenge request checks the node (CR6).
#[test]
fn cr7_a_packet_gives_a_challenges_doubt_and_ending_and_one_open_again_is_cited() {
    let mut core = opened();
    ask_challenge(&mut core, &["G3"]);
    let id = challenge(&mut core, "G3", Some(Doubt::Rebutting))
        .unwrap_or_else(|refused| panic!("{refused:?}"));
    let revision = core.revision();
    let RecordResult::Recorded { counter_goal, .. } =
        core.record_challenge(&id, None, Some("Bo"), None, AT + 1.0, revision)
    else {
        panic!("recorded");
    };
    // G3's packet as another session reads it, and the challenge in it.
    let read = |core: &mut Core, at: f64| {
        let packet = match asked_as(
            core,
            context_as("s2", at),
            Request::ReviewPacket(PacketRequest {
                node: "G3".to_owned(),
                intent: None,
                pass: None,
                passes_only: None,
            }),
        ) {
            Ok(Answer::Packet(packet)) => packet,
            other => panic!("{other:?}"),
        };
        let prior = packet.packet["data_packages"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|package| package["id"] == "CHANGE_HISTORY")
            .flat_map(|package| package["data"]["prior_findings"].as_array().cloned())
            .flatten()
            .find(|finding| finding["finding_id"] == id.as_str())
            .unwrap_or_else(|| panic!("{id} not prior: {}", packet.packet));
        (packet.packet_ref, prior)
    };
    let cite = |core: &mut Core, packet: String, at: f64| {
        asked_as(
            core,
            context_as("s2", at),
            Request::CiteFinding(af_agent::CiteRequest {
                packet,
                pass: Some(challenge_pass()),
                finding: id.clone(),
                reviewer: None,
            }),
        )
        .map(|_| ())
    };
    let (packet, recorded) = read(&mut core, AT + 2.0);
    assert_eq!(recorded["status"], "resolved", "{recorded}");
    assert_eq!(recorded["doubt"], "rebutting", "{recorded}");
    assert_eq!(recorded["outcome"], "recorded", "{recorded}");
    assert_eq!(
        recorded["counter_goal"],
        counter_goal.as_str(),
        "{recorded}"
    );
    assert!(recorded.get("counter_goal_gone").is_none(), "{recorded}");
    assert_eq!(
        cite(&mut core, packet, AT + 2.0),
        Err(("AF-REVIEW-038".to_owned(), vec![id.clone()]))
    );
    // Undone, the counter goal is gone: open again, and cited.
    assert!(matches!(core.undo(), EditResult::Applied { .. }));
    assert!(matches!(
        core.ask_challenge(ReviewScope::Element, vec!["G3".to_owned()], None, AT + 10.0),
        af_api::contract::ReviewResult::Done { .. }
    ));
    let checked = |core: &mut Core| {
        core.review()
            .unwrap_or_else(|| panic!("review"))
            .request_nodes
            .iter()
            .map(|node| node.challenged)
            .collect::<Vec<_>>()
    };
    assert_eq!(checked(&mut core), [Some(false)]);
    let (packet, gone) = read(&mut core, AT + 11.0);
    assert_eq!(gone["status"], "open", "{gone}");
    assert_eq!(gone["counter_goal_gone"], true, "{gone}");
    // Citing a challenge checks the node: the setting says whether it is
    // taken, as for a filing (CR11).
    core.set_agent_challenges(ChallengeSetting::Never);
    assert_eq!(
        cite(&mut core, packet.clone(), AT + 11.0),
        Err((
            "AF-MCP-029".to_owned(),
            vec!["never".to_owned(), "G3".to_owned()]
        ))
    );
    assert_eq!(checked(&mut core), [Some(false)]);
    core.set_agent_challenges(ChallengeSetting::WhenAsked);
    assert_eq!(cite(&mut core, packet, AT + 11.0), Ok(()));
    assert_eq!(checked(&mut core), [Some(true)]);
}

#[test]
fn issue_832_saying_a_challenge_no_longer_holds_checks_the_node_as_the_setting_says() {
    let mut core = opened();
    ask_challenge(&mut core, &["G3"]);
    let id = challenge(&mut core, "G3", Some(Doubt::Rebutting))
        .unwrap_or_else(|refused| panic!("{refused:?}"));
    // Asked again later: G3 is not checked yet in the new request.
    assert!(matches!(
        core.ask_challenge(ReviewScope::Element, vec!["G3".to_owned()], None, AT + 10.0),
        af_api::contract::ReviewResult::Done { .. }
    ));
    let checked = |core: &mut Core| {
        core.review()
            .unwrap_or_else(|| panic!("review"))
            .request_nodes
            .iter()
            .map(|node| node.challenged)
            .collect::<Vec<_>>()
    };
    assert_eq!(checked(&mut core), [Some(false)]);
    // Another session, for which the challenge is prior.
    let packet = match asked_as(
        &mut core,
        context_as("s2", AT + 11.0),
        Request::ReviewPacket(PacketRequest {
            node: "G3".to_owned(),
            intent: None,
            pass: None,
            passes_only: None,
        }),
    ) {
        Ok(Answer::Packet(packet)) => packet.packet_ref,
        other => panic!("{other:?}"),
    };
    let say = |core: &mut Core| {
        asked_as(
            core,
            context_as("s2", AT + 11.0),
            Request::NoLongerApplies(af_agent::NoLongerAppliesRequest {
                packet: packet.clone(),
                pass: Some(challenge_pass()),
                finding: id.clone(),
                reason: "G3 now bounds the claim to dry roads.".to_owned(),
                reviewer: None,
            }),
        )
        .map(|_| ())
    };
    // Saying a challenge no longer holds checks the node, as citing it does:
    // the setting says whether it is taken (CR11).
    core.set_agent_challenges(ChallengeSetting::Never);
    assert_eq!(
        say(&mut core),
        Err((
            "AF-MCP-029".to_owned(),
            vec!["never".to_owned(), "G3".to_owned()]
        ))
    );
    assert_eq!(checked(&mut core), [Some(false)]);
    core.set_agent_challenges(ChallengeSetting::WhenAsked);
    assert_eq!(say(&mut core), Ok(()));
    assert_eq!(checked(&mut core), [Some(true)]);
}

/// review-packets.sacm.xmi: G1 with its Context C1 and Assumption A1,
/// argued over S1 with its Justification J1; CG1 a counter goal of G2.
fn opened_packets() -> Core {
    let path = format!(
        "{}/../../testdata/sacm/review-packets.sacm.xmi",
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

/// #1024: an agent challenges an Assumption, a Justification and a Context
/// of a challenge request: its packet's one pass carries SU.1, a challenge
/// is filed in it with no pass, a node is marked as challenged with nothing
/// found, and the request counts them checked. A counter goal is still not
/// challenged (AF-REVIEW-048).
#[test]
fn issue_1024_an_agent_challenges_an_assumption_a_justification_and_a_context() {
    let mut core = opened_packets();
    ask_challenge(&mut core, &["A1", "J1", "C1", "CG1"]);
    let packet_of = |core: &mut Core, node: &str| match asked(
        core,
        Request::ReviewPacket(PacketRequest {
            node: node.to_owned(),
            intent: None,
            pass: None,
            passes_only: None,
        }),
    ) {
        Ok(Answer::Packet(packet)) => packet,
        other => panic!("{other:?}"),
    };
    for (node, doubt) in [("A1", Doubt::Rebutting), ("J1", Doubt::Undercutting)] {
        let packet = packet_of(&mut core, node);
        let passes = packet.packet["passes"]
            .as_array()
            .cloned()
            .unwrap_or_default();
        assert_eq!(passes.len(), 1, "{node}");
        assert!(passes[0]["id"].is_null());
        assert!(
            passes[0]["guideline_ids"]
                .as_array()
                .is_some_and(|ids| ids.iter().any(|id| id == "SU.1")),
            "{node}"
        );
        let filed = asked(
            &mut core,
            Request::FileFinding(FileFinding {
                packet: packet.packet_ref,
                pass: None,
                guideline: "SU.1".to_owned(),
                problem: "It may not hold.".to_owned(),
                repair: Some("Show that it holds.".to_owned()),
                reviewer: None,
                doubt: Some(doubt),
            }),
        );
        assert!(matches!(filed, Ok(Answer::Filed(_))), "{node}: {filed:?}");
    }
    let mark = |core: &mut Core, node: &str| {
        let packet = packet_of(core, node).packet_ref;
        asked(
            core,
            Request::MarkNothingFound(MarkRequest {
                packet,
                pass: None,
                reviewer: None,
                challenge: Some(true),
            }),
        )
        .map(|_| ())
    };
    assert_eq!(mark(&mut core, "C1"), Ok(()));
    assert_eq!(
        mark(&mut core, "CG1"),
        Err((
            "AF-REVIEW-048".to_owned(),
            vec!["CG1".to_owned(), "challenge_review".to_owned()]
        ))
    );
    let checked: Vec<(String, Option<bool>)> = core
        .review()
        .unwrap_or_else(|| panic!("review"))
        .request_nodes
        .iter()
        .map(|node| (node.id.clone(), node.challenged))
        .collect();
    assert_eq!(
        checked,
        [
            ("A1".to_owned(), Some(true)),
            ("J1".to_owned(), Some(true)),
            ("C1".to_owned(), Some(true)),
            ("CG1".to_owned(), None),
        ]
    );
    // The guidelines tool gives the profile as the packet does.
    let listed = asked(
        &mut core,
        Request::Guidelines(af_agent::GuidelinesRequest {
            profile: Some("context_review".to_owned()),
            ..Default::default()
        }),
    );
    let Ok(Answer::Guidelines(listed)) = listed else {
        panic!("{listed:?}");
    };
    assert!(
        listed
            .guidelines
            .iter()
            .any(|guideline| guideline["id"] == "SU.1"),
        "{listed:?}"
    );
}

/// #1026: `argument_tree` names, on each row, the proposals waiting for the
/// user on its node or under it, by its support and context lines; a
/// proposal accepted or rejected waits no more. A While it builds round
/// skips such a node.
#[test]
fn issue_1026_the_tree_names_the_proposals_waiting_under_each_node() {
    let mut core = opened();
    core.set_agent_challenges(ChallengeSetting::WhileBuilding);
    let tree = |core: &mut Core| -> Vec<(String, Vec<String>)> {
        match asked(
            core,
            Request::ArgumentTree(af_agent::TreeRequest {
                depth: Some(6),
                ..Default::default()
            }),
        ) {
            Ok(Answer::Tree(tree)) => tree
                .rows
                .into_iter()
                .filter(|row| !row.reference)
                .map(|row| (row.node.id, row.proposals_waiting))
                .collect(),
            other => panic!("{other:?}"),
        }
    };
    let waiting = |rows: &[(String, Vec<String>)], node: &str| {
        rows.iter()
            .find(|(id, _)| id == node)
            .map(|(_, waiting)| waiting.clone())
            .unwrap_or_else(|| panic!("no row {node}"))
    };
    assert!(
        tree(&mut core)
            .iter()
            .all(|(_, waiting)| waiting.is_empty())
    );
    // An agent proposes a Solution under G3.
    let state = match asked(&mut core, Request::CaseOverview) {
        Ok(Answer::Overview(overview)) => overview.of.state,
        other => panic!("{other:?}"),
    };
    let add = serde_json::json!({
        "command": "add", "kind": "Solution", "parent": "G3", "package": null
    });
    let proposed = asked(
        &mut core,
        Request::Propose(ProposeRequest {
            commands: vec![ProposedCommand(
                add.as_object().cloned().unwrap_or_default(),
            )],
            answers: None,
            state,
            preview: None,
            reviewer: None,
            after: None,
            new_pattern: None,
            why: None,
        }),
    );
    assert!(proposed.is_ok(), "{proposed:?}");
    let rows = tree(&mut core);
    // G3 and what it is under wait; G2, beside it, and G4 under G2 do not.
    assert_eq!(waiting(&rows, "G3"), ["P1"]);
    assert_eq!(waiting(&rows, "G1"), ["P1"]);
    assert!(waiting(&rows, "G2").is_empty());
    assert!(waiting(&rows, "G4").is_empty());
    // Rejected, it waits no more.
    assert!(matches!(
        core.reject_proposal("P1", None, None, AT + 1.0),
        af_api::contract::ReviewResult::Done { .. }
    ));
    assert!(
        tree(&mut core)
            .iter()
            .all(|(_, waiting)| waiting.is_empty())
    );
    // A second parent for G4 (connect) and an away goal citing G4 change
    // what supports G3, not what is under G4: G3 and what it is under
    // wait; G4, G2 above it and Sn1 under it do not.
    let propose = |core: &mut Core, command: serde_json::Value| {
        let state = match asked(core, Request::CaseOverview) {
            Ok(Answer::Overview(overview)) => overview.of.state,
            other => panic!("{other:?}"),
        };
        let proposed = asked(
            core,
            Request::Propose(ProposeRequest {
                commands: vec![ProposedCommand(
                    command.as_object().cloned().unwrap_or_default(),
                )],
                answers: None,
                state,
                preview: None,
                reviewer: None,
                after: None,
                new_pattern: None,
                why: None,
            }),
        );
        assert!(proposed.is_ok(), "{command}: {proposed:?}");
    };
    propose(
        &mut core,
        serde_json::json!({ "command": "connect", "element": "G4", "to": "G3" }),
    );
    let rows = tree(&mut core);
    for node in ["G3", "S1", "G1"] {
        assert_eq!(waiting(&rows, node), ["P2"], "{node}");
    }
    for node in ["G4", "G2", "Sn1"] {
        assert!(waiting(&rows, node).is_empty(), "{node}");
    }
    // modular.sacm.xmi: an away goal under G1 citing BG2, which BG1 (of
    // the Braking module) is supported by: G1 waits, BG2 and BG1 do not.
    let path = format!(
        "{}/../../testdata/sacm/modular.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"));
    let mut modular = Core::without_fonts(Style::default(), "en");
    assert!(matches!(modular.open(&bytes), OpenResult::Opened { .. }));
    propose(
        &mut modular,
        serde_json::json!({
            "command": "addAway", "parent": "G1", "kind": "Goal", "cites": "BG2",
            "asContext": false
        }),
    );
    let rows = tree(&mut modular);
    assert_eq!(waiting(&rows, "G1"), ["P1"]);
    for node in ["BG1", "BG2"] {
        assert!(waiting(&rows, node).is_empty(), "{node}");
    }
    // A proposal that names a line by its relationship alone (here, its
    // declaration cleared): its parent end waits, not its child.
    // removal-described.sacm.xmi: G4 over G5 and G6 by I2, declared
    // assumed; G1 over G2 and G3 apart.
    let path = format!(
        "{}/../../testdata/sacm/removal-described.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"));
    let mut core = Core::without_fonts(Style::default(), "en");
    assert!(matches!(core.open(&bytes), OpenResult::Opened { .. }));
    let state = match asked(&mut core, Request::CaseOverview) {
        Ok(Answer::Overview(overview)) => overview.of.state,
        other => panic!("{other:?}"),
    };
    let clear = serde_json::json!({ "command": "clearDeclaration", "relationship": "I2" });
    let proposed = asked(
        &mut core,
        Request::Propose(ProposeRequest {
            commands: vec![ProposedCommand(
                clear.as_object().cloned().unwrap_or_default(),
            )],
            answers: None,
            state,
            preview: None,
            reviewer: None,
            after: None,
            new_pattern: None,
            why: None,
        }),
    );
    assert!(proposed.is_ok(), "{proposed:?}");
    let rows = tree(&mut core);
    assert_eq!(waiting(&rows, "G4"), ["P1"]);
    for node in ["G5", "G6", "G1", "G2", "G3"] {
        assert!(waiting(&rows, node).is_empty(), "{node}");
    }
}

#[test]
fn issue_1024_the_sccg_resources_serve_the_profiles_from_the_catalogue() {
    // sccg://profile/<id> and sccg://catalogue give an Assumption's, a
    // Justification's and a Context's profile SU.1, once, as their packets
    // and the guidelines tool do: one answer by resource as by tool, every
    // profile as SCCG publishes it, the catalogue whole as published.
    let read = |uri: &str| -> serde_json::Value {
        let text =
            af_api::agent_resource(uri).unwrap_or_else(|refusal| panic!("{uri}: {refusal:?}"));
        serde_json::from_str(&text).unwrap_or_else(|error| panic!("{uri}: {error}"))
    };
    let published: serde_json::Value =
        serde_json::from_str(af_sccg::built_in_source()).unwrap_or_else(|error| panic!("{error}"));
    let catalogue = read("sccg://catalogue");
    let su1 = |profile: &serde_json::Value| {
        profile["guideline_ids"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|id| *id == "SU.1")
            .count()
    };
    let of = |whole: &serde_json::Value, id: &str| {
        whole["review_profiles"]
            .as_array()
            .and_then(|profiles| profiles.iter().find(|profile| profile["id"] == id))
            .cloned()
            .unwrap_or_else(|| panic!("no {id}"))
    };
    for id in [
        "assumption_review",
        "justification_review",
        "context_review",
    ] {
        // SCCG 0.12.0 publishes SU.1 there itself (SCCG #44): served once,
        // as published; the application adds nothing (#1397, G4).
        assert_eq!(su1(&of(&published, id)), 1, "SCCG's {id}");
        let profile = read(&format!("sccg://profile/{id}"));
        assert_eq!(su1(&profile), 1, "{profile}");
        assert_eq!(profile, of(&catalogue, id), "{id}");
        assert_eq!(profile, of(&published, id), "{id}");
    }
    for id in [
        "claim_review",
        "strategy_review",
        "evidence_review",
        "challenge_review",
    ] {
        assert_eq!(
            read(&format!("sccg://profile/{id}")),
            of(&published, id),
            "{id}"
        );
    }
    assert_eq!(su1(&of(&catalogue, "challenge_review")), 0);
    assert_eq!(catalogue["guidelines"], published["guidelines"]);
    assert_eq!(catalogue, published);
}

/// #1291: the outline lists a challenger again under each other node it
/// challenges, so that the canvas reaches the line, but the agent's tree
/// lists it only where it is drawn: a branch is not widened by what
/// challenges it. A second parent's premise is still listed under both.
#[test]
fn issue_1291_the_tree_lists_a_challenger_only_where_it_is_drawn() {
    let text = r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="p"><name content="P"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="top"><name content="top"/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="m"><name content="m"/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="n"><name content="n"/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="s"><name content="s"/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="x"><name content="x"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="i1" source="m" target="top"><name content="i1"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="i2" source="n" target="top"><name content="i2"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="i3" source="s" target="m"><name content="i3"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="i4" source="s" target="n"><name content="i4"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="k1" source="x" target="m" isCounter="true"><name content="k1"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="k2" source="x" target="n" isCounter="true"><name content="k2"/></argumentElement>
  </argumentPackage>
</sacm:AssuranceCasePackage>"#;
    let mut core = Core::without_fonts(Style::default(), "en");
    assert!(
        matches!(core.open(text.as_bytes()), OpenResult::Opened { .. }),
        "setup"
    );
    let outline = core
        .outline()
        .unwrap_or_else(|| panic!("setup: no outline"));
    let listed = |id: &str| -> Vec<bool> {
        outline
            .rows
            .iter()
            .filter(|row| row.id == id)
            .map(|row| row.reference)
            .collect()
    };
    // The outline lists X again under N, so that the canvas reaches k2.
    assert_eq!(listed("x"), vec![false, true], "setup");
    assert_eq!(listed("s"), vec![false, true], "setup");
    let tree = match asked(
        &mut core,
        Request::ArgumentTree(af_agent::TreeRequest {
            depth: Some(6),
            ..Default::default()
        }),
    ) {
        Ok(Answer::Tree(tree)) => tree,
        other => panic!("{other:?}"),
    };
    let in_tree = |id: &str| -> Vec<bool> {
        tree.rows
            .iter()
            .filter(|row| row.node.id == id)
            .map(|row| row.reference)
            .collect()
    };
    assert_eq!(in_tree("x"), vec![false]);
    assert_eq!(in_tree("s"), vec![false, true]);
}

/// #1291: the outline lists a second line between the same two nodes, and a
/// node under itself, again, so that the canvas reaches each line; the
/// agent's tree lists neither, as before.
#[test]
fn issue_1291_the_tree_lists_no_node_again_under_itself_or_the_same_parent() {
    let text = r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="p"><name content="P"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="top"><name content="top"/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="m"><name content="m"/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="n"><name content="n"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="i1" source="m" target="top"><name content="i1"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="i2" source="m" target="top"><name content="i2"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="i3" source="n" target="top"><name content="i3"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="i4" source="n" target="n"><name content="i4"/></argumentElement>
  </argumentPackage>
</sacm:AssuranceCasePackage>"#;
    let mut core = Core::without_fonts(Style::default(), "en");
    assert!(
        matches!(core.open(text.as_bytes()), OpenResult::Opened { .. }),
        "setup"
    );
    let outline = core
        .outline()
        .unwrap_or_else(|| panic!("setup: no outline"));
    let listed = |id: &str| -> Vec<bool> {
        outline
            .rows
            .iter()
            .filter(|row| row.id == id)
            .map(|row| row.reference)
            .collect()
    };
    assert_eq!(listed("m"), vec![false, true], "setup");
    assert_eq!(listed("n"), vec![false, true], "setup");
    let tree = match asked(
        &mut core,
        Request::ArgumentTree(af_agent::TreeRequest {
            depth: Some(6),
            ..Default::default()
        }),
    ) {
        Ok(Answer::Tree(tree)) => tree,
        other => panic!("{other:?}"),
    };
    let in_tree = |id: &str| -> Vec<bool> {
        tree.rows
            .iter()
            .filter(|row| row.node.id == id)
            .map(|row| row.reference)
            .collect()
    };
    assert_eq!(in_tree("m"), vec![false]);
    assert_eq!(in_tree("n"), vec![false]);
}

/// #1291, review of #1368: a node that challenges another and is also its
/// context, the challenge first in the document, is listed under it by its
/// context, as before: the challenge's row, left out, does not take the
/// place of the context's.
#[test]
fn issue_1291_the_tree_lists_a_context_that_also_challenges_under_its_node() {
    let text = r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="p"><name content="P"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="top"><name content="top"/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="m"><name content="m"/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="n"><name content="n"/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="x"><name content="x"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="i1" source="m" target="top"><name content="i1"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="i2" source="n" target="top"><name content="i2"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedContext" xmi:id="c1" source="x" target="m"><name content="c1"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="k" source="x" target="n" isCounter="true"><name content="k"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedContext" xmi:id="c2" source="x" target="n"><name content="c2"/></argumentElement>
  </argumentPackage>
</sacm:AssuranceCasePackage>"#;
    let mut core = Core::without_fonts(Style::default(), "en");
    assert!(
        matches!(core.open(text.as_bytes()), OpenResult::Opened { .. }),
        "setup"
    );
    let outline = core
        .outline()
        .unwrap_or_else(|| panic!("setup: no outline"));
    // X under M by its context, then under N by the challenge first and by
    // its context after it.
    let under_n: Vec<_> = outline
        .rows
        .iter()
        .skip_while(|row| row.id != "n")
        .skip(1)
        .map(|row| (row.id.as_str(), row.reference, row.relation))
        .collect();
    assert_eq!(
        under_n,
        vec![
            ("x", true, Some(OutlineRelation::Challenges)),
            ("x", true, Some(OutlineRelation::InContextOf)),
        ],
        "setup"
    );
    let tree = match asked(
        &mut core,
        Request::ArgumentTree(af_agent::TreeRequest {
            depth: Some(6),
            ..Default::default()
        }),
    ) {
        Ok(Answer::Tree(tree)) => tree,
        other => panic!("{other:?}"),
    };
    let rows: Vec<(&str, u32, bool)> = tree
        .rows
        .iter()
        .map(|row| (row.node.id.as_str(), row.level, row.reference))
        .collect();
    assert_eq!(
        rows,
        vec![
            ("top", 1, false),
            ("m", 2, false),
            ("x", 3, false),
            ("n", 2, false),
            ("x", 3, true),
        ]
    );
}
