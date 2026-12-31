//! A review the user stops (RP4 to RP9 of `docs/roadmap/review-progress.md`,
//! amending MF17): cancelling a review request ends its review, and every
//! af-mcp session is refused a packet of its nodes and a filing on them,
//! with AF-MCP-024, until the user asks again; a session that took a
//! request replaced since is refused until it takes the new one. What was
//! filed stays. And the page is given the passes of each requested node,
//! so it counts a node checked only once all of them have filed (RP2).

use af_agent::{
    Answer, CiteRequest, ElementRequest, FileFinding, InApplication, MarkRequest, PacketRequest,
    ProposeRequest, ProposedCommand, Refusal, Request, WhichRequest,
};
use af_api::contract::{OpenResult, ReviewResult, ReviewScope};
use af_api::{AgentContext, Core};
use af_layout::Style;

const AT: f64 = 1_764_000_000_000.0;
const STOPPED: &str = "AF-MCP-024";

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

fn in_session(session: &'static str) -> AgentContext<'static> {
    AgentContext {
        answerer: "app-1",
        case: "prechecks.sacm.xmi",
        client: Some("Claude Code"),
        session,
        at: AT,
        mode: af_agent::modes::APPLICATION,
    }
}

fn strings(list: &[&str]) -> Vec<String> {
    list.iter().map(|each| (*each).to_owned()).collect()
}

/// Asks for a review of `nodes`: the request's id.
fn ask(core: &mut Core, nodes: &[&str]) -> String {
    match core.ask_review(ReviewScope::Element, strings(nodes), None, AT) {
        ReviewResult::Done {
            finding: Some(id), ..
        } => id,
        other => panic!("{other:?}"),
    }
}

/// Cancels the active request, as Cancel review does.
fn cancel(core: &mut Core, id: &str) {
    assert!(matches!(
        core.withdraw_review_request(id, AT + 1.0),
        ReviewResult::Done { .. }
    ));
}

/// The refusal's code and arguments, or what was answered.
fn answered(
    core: &mut Core,
    session: &'static str,
    request: Request,
) -> Result<Answer, (String, Vec<String>)> {
    core.answer(request, in_session(session))
        .map_err(|Refusal { code, arguments }| (code, arguments))
}

fn packet(
    core: &mut Core,
    session: &'static str,
    node: &str,
) -> Result<Answer, (String, Vec<String>)> {
    answered(
        core,
        session,
        Request::ReviewPacket(PacketRequest {
            node: node.to_owned(),
            intent: None,
            pass: None,
            passes_only: None,
        }),
    )
}

fn packet_ref(core: &mut Core, session: &'static str, node: &str) -> (String, String) {
    match packet(core, session, node) {
        Ok(Answer::Packet(packet)) => (packet.packet_ref, packet.of.state),
        other => panic!("{other:?}"),
    }
}

/// The first pass of `claim_review`, with its guidelines.
fn claim_passes() -> Vec<(String, Vec<String>)> {
    let catalogue = af_sccg::built_in().unwrap_or_else(|error| panic!("{error:?}"));
    catalogue
        .review_profiles
        .iter()
        .find(|profile| profile.id == "claim_review")
        .unwrap_or_else(|| panic!("claim_review"))
        .review_passes
        .iter()
        .map(|pass| (pass.id.clone(), pass.guideline_ids.clone()))
        .collect()
}

fn file(
    core: &mut Core,
    session: &'static str,
    packet: String,
) -> Result<Answer, (String, Vec<String>)> {
    let (pass, guidelines) = claim_passes().remove(0);
    answered(
        core,
        session,
        Request::FileFinding(FileFinding {
            packet,
            pass: Some(pass),
            guideline: guidelines[0].clone(),
            problem: "Acceptably safe by whose measure?".to_owned(),
            repair: None,
            reviewer: None,
            doubt: None,
        }),
    )
}

/// `review_request` as the application answers it, holding `asked`.
fn take(core: &mut Core, session: &'static str, asked: Option<(&str, &[&str])>) {
    let held = InApplication {
        asked: asked.map(|(id, nodes)| af_agent::AskedReview {
            id: id.to_owned(),
            scope: "element".to_owned(),
            nodes: strings(nodes),
            at: 1,
        }),
        selected: None,
    };
    assert!(matches!(
        answered(
            core,
            session,
            Request::ReviewRequest(held, WhichRequest::default())
        ),
        Ok(Answer::ReviewRequested(_))
    ));
}

fn stopped(result: Result<Answer, (String, Vec<String>)>) -> Vec<String> {
    match result {
        Err((code, arguments)) if code == STOPPED => arguments,
        other => panic!("not stopped: {other:?}"),
    }
}

fn setting_g3(state: &str, answers: Option<&str>, preview: bool) -> Request {
    let command = serde_json::json!({
        "command": "setText", "element": "G3", "field": "Statement",
        "text": "Brakes stop the car.", "language": "en"
    });
    let serde_json::Value::Object(command) = command else {
        panic!("command");
    };
    Request::Propose(ProposeRequest {
        commands: vec![ProposedCommand(command)],
        answers: answers.map(str::to_owned).into_iter().collect(),
        state: state.to_owned(),
        preview: Some(preview),
        reviewer: None,
        after: None,
        new_pattern: None,
        why: None,
    })
}

fn connecting(state: &str, element: &str, to: &str) -> Request {
    let command = serde_json::json!({ "command": "connect", "element": element, "to": to });
    let serde_json::Value::Object(command) = command else {
        panic!("command");
    };
    Request::Propose(ProposeRequest {
        commands: vec![ProposedCommand(command)],
        answers: Vec::new(),
        state: state.to_owned(),
        preview: Some(true),
        reviewer: None,
        after: None,
        new_pattern: None,
        why: None,
    })
}

/// RP6, RP9: after a cancel, a packet of the request's nodes and every
/// filing on them is refused to every session, one that never called
/// `review_request` too, until the user asks again; `review_request` does
/// not lift it; plain reads and other nodes are answered; what was filed
/// stays.
#[test]
fn rp6_a_cancelled_requests_nodes_are_refused_to_every_session_until_a_new_request() {
    let mut core = opened();
    let r1 = ask(&mut core, &["G3"]);
    let (reference, state) = packet_ref(&mut core, "s1", "G3");
    let Ok(Answer::Filed(filed)) = file(&mut core, "s1", reference.clone()) else {
        panic!("filed");
    };
    let f1 = filed.finding.unwrap_or_default();
    // A pass reviewer in a process of its own, which never took a request,
    // holds a packet from before the cancel.
    let (other, _) = packet_ref(&mut core, "pass", "G3");
    cancel(&mut core, &r1);

    assert_eq!(
        stopped(packet(&mut core, "s1", "G3")),
        std::slice::from_ref(&r1)
    );
    assert_eq!(
        stopped(packet(&mut core, "pass", "G3")),
        std::slice::from_ref(&r1)
    );
    assert_eq!(
        stopped(file(&mut core, "pass", other.clone())),
        std::slice::from_ref(&r1)
    );
    let (pass, _) = claim_passes().remove(1);
    assert_eq!(
        stopped(answered(
            &mut core,
            "pass",
            Request::MarkNothingFound(MarkRequest {
                packet: other.clone(),
                pass: Some(pass.clone()),
                reviewer: None,
                challenge: None,
            })
        )),
        std::slice::from_ref(&r1)
    );
    assert_eq!(
        stopped(answered(
            &mut core,
            "pass",
            Request::CiteFinding(CiteRequest {
                packet: other.clone(),
                pass: Some(pass.clone()),
                finding: f1.clone(),
                reviewer: None,
            })
        )),
        std::slice::from_ref(&r1)
    );
    // Its counterpart, that it no longer applies (#832).
    assert_eq!(
        stopped(answered(
            &mut core,
            "pass",
            Request::NoLongerApplies(af_agent::NoLongerAppliesRequest {
                packet: other,
                pass: Some(pass),
                finding: f1.clone(),
                reason: "Fixed.".to_owned(),
                reviewer: None,
            })
        )),
        std::slice::from_ref(&r1)
    );
    // Its own finding, amended or withdrawn by the session that filed it
    // (#997): the review it was filed in is over.
    assert_eq!(
        stopped(answered(
            &mut core,
            "s1",
            Request::AmendFinding(af_agent::AmendFinding {
                finding: f1.clone(),
                problem: Some("Reworded.".to_owned()),
                repair: None,
                guideline: None,
            })
        )),
        std::slice::from_ref(&r1)
    );
    assert_eq!(
        stopped(answered(
            &mut core,
            "s1",
            Request::WithdrawFinding(af_agent::WithdrawFinding {
                finding: f1.clone()
            })
        )),
        std::slice::from_ref(&r1)
    );
    // A proposal on the node, previewed or answering a finding on it.
    assert_eq!(
        stopped(answered(&mut core, "s1", setting_g3(&state, None, true))),
        std::slice::from_ref(&r1)
    );
    assert_eq!(
        stopped(answered(
            &mut core,
            "s1",
            setting_g3(&state, Some(&f1), false)
        )),
        std::slice::from_ref(&r1)
    );
    // A line from it, or to it, between nodes already in the case.
    for (element, to) in [("Sn2", "G3"), ("G3", "G2")] {
        assert_eq!(
            stopped(answered(&mut core, "s1", connecting(&state, element, to))),
            std::slice::from_ref(&r1),
            "{element} to {to}"
        );
    }
    // Taking a request again does not lift it.
    take(&mut core, "s1", None);
    assert_eq!(
        stopped(packet(&mut core, "s1", "G3")),
        std::slice::from_ref(&r1)
    );
    // Plain reads, and another node's packet, are answered.
    assert!(matches!(
        answered(
            &mut core,
            "s1",
            Request::Element(ElementRequest {
                id: "G3".to_owned()
            })
        ),
        Ok(Answer::Element(_))
    ));
    assert!(matches!(
        packet(&mut core, "s1", "G2"),
        Ok(Answer::Packet(_))
    ));
    // What was filed stays as it was filed (RP9).
    let review = core.review().unwrap_or_else(|| panic!("review"));
    assert_eq!(review.findings.len(), 1);
    assert_eq!(review.findings[0].id, f1);
    assert_eq!(
        review.findings[0].problem,
        "Acceptably safe by whose measure?"
    );
    // A new request lifts it, for every session.
    ask(&mut core, &["G2"]);
    assert!(matches!(
        packet(&mut core, "s1", "G3"),
        Ok(Answer::Packet(_))
    ));
    let (fresh, _) = packet_ref(&mut core, "pass", "G3");
    assert!(matches!(
        file(&mut core, "pass", fresh),
        Ok(Answer::Filed(_))
    ));
}

/// RP8: once the user asks again, a session that took the earlier request
/// with `review_request` is refused, the new request named, on any node,
/// until it takes the new one. A session that never took one is not.
#[test]
fn rp8_a_replaced_requests_session_is_refused_until_it_takes_the_new_one() {
    let mut core = opened();
    let r1 = ask(&mut core, &["G3"]);
    take(&mut core, "s1", Some((&r1, &["G3"])));
    let (reference, _) = packet_ref(&mut core, "s1", "G3");
    let r2 = ask(&mut core, &["G3"]);
    assert_eq!(
        stopped(packet(&mut core, "s1", "G3")),
        [r1.clone(), r2.clone()]
    );
    assert_eq!(
        stopped(packet(&mut core, "s1", "G2")),
        [r1.clone(), r2.clone()]
    );
    assert_eq!(
        stopped(file(&mut core, "s1", reference)),
        [r1.clone(), r2.clone()]
    );
    // A session that never took a request cannot be told from one on R2.
    assert!(matches!(
        packet(&mut core, "s2", "G3"),
        Ok(Answer::Packet(_))
    ));
    // Named, R1 is refused as not the active one, and takes nothing.
    let held = InApplication {
        asked: Some(af_agent::AskedReview {
            id: r2.clone(),
            scope: "element".to_owned(),
            nodes: strings(&["G3"]),
            at: 2,
        }),
        selected: None,
    };
    let named = answered(
        &mut core,
        "s1",
        Request::ReviewRequest(
            held,
            WhichRequest {
                request: Some(r1.clone()),
                reading: None,
                all_nodes: None,
            },
        ),
    );
    assert!(matches!(named, Err((code, _)) if code == "AF-MCP-018"));
    assert_eq!(stopped(packet(&mut core, "s1", "G3")), [r1, r2.clone()]);
    // Taking R2 lifts it.
    take(&mut core, "s1", Some((&r2, &["G3"])));
    let (reference, _) = packet_ref(&mut core, "s1", "G3");
    assert!(matches!(
        file(&mut core, "s1", reference),
        Ok(Answer::Filed(_))
    ));
}

/// The findings of G3 as `element` gives them to the session.
fn g3_findings(core: &mut Core, session: &'static str) -> Vec<String> {
    match answered(
        core,
        session,
        Request::Element(ElementRequest {
            id: "G3".to_owned(),
        }),
    ) {
        Ok(Answer::Element(element)) => element.findings.into_iter().map(|f| f.id).collect(),
        other => panic!("{other:?}"),
    }
}

/// RP7, amending MF17: cancelling a request ends its review, so what a
/// session filed in it is an earlier review's from then on, in the same
/// session too.
#[test]
fn rp7_cancelling_a_request_ends_its_review() {
    let mut core = opened();
    let r1 = ask(&mut core, &["G3"]);
    let (reference, _) = packet_ref(&mut core, "s1", "G3");
    assert!(matches!(
        file(&mut core, "s1", reference),
        Ok(Answer::Filed(_))
    ));
    // Under way: the session's own finding is left out of its reads.
    assert_eq!(g3_findings(&mut core, "s1"), Vec::<String>::new());
    cancel(&mut core, &r1);
    assert_eq!(g3_findings(&mut core, "s1"), ["F1"]);
    // And stays an earlier review's once a new request starts.
    ask(&mut core, &["G3"]);
    let Ok(Answer::Packet(packet)) = packet(&mut core, "s1", "G3") else {
        panic!("packet");
    };
    let prior: Vec<&str> = packet.packet["data_packages"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|package| package["id"] == "CHANGE_HISTORY")
        .flat_map(|package| package["data"]["prior_findings"].as_array())
        .flatten()
        .filter_map(|finding| finding["finding_id"].as_str())
        .collect();
    assert_eq!(prior, ["F1"]);
}

/// RP4: Cancel review is taken while a proposal is open; asking and
/// dismissing still wait (PP8).
#[test]
fn rp4_a_request_is_cancelled_while_a_proposal_is_open() {
    let mut core = opened();
    let r1 = ask(&mut core, &["G3"]);
    assert!(!matches!(
        core.start_proposal(None, None, AT),
        af_api::contract::EditResult::Refused { .. }
    ));
    assert!(matches!(
        core.ask_review(ReviewScope::Element, strings(&["G2"]), None, AT),
        ReviewResult::Refused { .. }
    ));
    cancel(&mut core, &r1);
    assert!(matches!(packet(&mut core, "s1", "G3"), Err((code, _)) if code == STOPPED));
}

/// RP2: the page is given each requested node's profile and its passes,
/// read on the case: none for a node with no profile. None once no request
/// is active.
#[test]
fn rp2_the_review_gives_each_requested_nodes_passes() {
    let mut core = opened();
    let r1 = ask(&mut core, &["G3", "Sn1", "S1"]);
    let review = core.review().unwrap_or_else(|| panic!("review"));
    let nodes: Vec<(String, Option<String>, Vec<String>)> = review
        .request_nodes
        .into_iter()
        .map(|node| (node.id, node.profile, node.passes))
        .collect();
    let claim: Vec<String> = claim_passes().into_iter().map(|(id, _)| id).collect();
    assert!(claim.len() > 1, "claim_review has passes");
    assert_eq!(
        nodes[0],
        ("G3".to_owned(), Some("claim_review".to_owned()), claim)
    );
    assert_eq!(nodes[1].0, "Sn1");
    assert!(nodes[1].1.is_some(), "{nodes:?}");
    assert!(nodes[1].2.is_empty(), "a profile with no passes: {nodes:?}");
    assert_eq!(nodes[2].0, "S1");
    cancel(&mut core, &r1);
    let review = core.review().unwrap_or_else(|| panic!("review"));
    assert!(review.request_nodes.is_empty());
}
