//! A `state` a few revisions old (AU6 of `docs/roadmap/agent-authoring.md`):
//! an agent's `propose` from an earlier state of the same opening is made
//! against the case now by AU2's rule, or refused with AF-MCP-006 and why.
//! What a review found is never moved like that: from a packet read before
//! the case changed it is refused, and nothing of it is kept (MF13).

use af_agent::{Answer, Request};
use af_api::AgentContext;
use af_api::Core;
use af_api::contract::{
    EditResult, ElementKind, OpenResult, ProposalState, ReviewProposal, ReviewResult, TextField,
};
use af_layout::Style;

const AT: f64 = 1_764_000_000_000.0;

fn context() -> AgentContext<'static> {
    AgentContext {
        answerer: "app-1",
        case: "prechecks.sacm.xmi",
        client: Some("Claude Code"),
        session: "s1",
        at: AT,
        mode: af_agent::modes::APPLICATION,
    }
}

fn sample() -> Vec<u8> {
    let path = format!(
        "{}/../../testdata/sacm/prechecks.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"))
}

fn opened() -> Core {
    let mut core = Core::without_fonts(Style::default(), "en");
    assert!(
        matches!(core.open(&sample()), OpenResult::Opened { .. }),
        "setup"
    );
    core
}

fn state(core: &mut Core) -> String {
    match core.answer(Request::CaseOverview, context()) {
        Ok(Answer::Overview(overview)) => overview.of.state,
        other => panic!("{other:?}"),
    }
}

fn applied(result: &EditResult) {
    assert!(matches!(result, EditResult::Applied { .. }), "{result:?}");
}

fn added(result: EditResult) -> String {
    match result {
        EditResult::Applied {
            element: Some(element),
            ..
        } => element,
        other => panic!("not added: {other:?}"),
    }
}

/// A proposal's id, absent for a preview, and what each command created.
type Filed = (Option<String>, Vec<Vec<String>>);
/// A refusal's code and arguments.
type Refused = (String, Vec<String>);

/// An agent's `propose` of `commands` from `state`, built on `after` if
/// given.
fn propose(
    core: &mut Core,
    state: &str,
    commands: &serde_json::Value,
    after: Option<&str>,
    preview: bool,
) -> Result<Filed, Refused> {
    let commands = commands
        .as_array()
        .cloned()
        .unwrap_or_default()
        .into_iter()
        .map(|command| af_agent::ProposedCommand(command.as_object().cloned().unwrap_or_default()))
        .collect();
    match core.answer(
        Request::Propose(af_agent::ProposeRequest {
            commands,
            answers: None,
            state: state.to_owned(),
            preview: Some(preview),
            reviewer: None,
            after: after.map(str::to_owned),
            new_pattern: None,
            why: None,
        }),
        context(),
    ) {
        Ok(Answer::Proposed(proposed)) => Ok((proposed.proposal, proposed.created)),
        Ok(other) => panic!("{other:?}"),
        Err(refusal) => Err((refusal.code, refusal.arguments)),
    }
}

fn filed(result: Result<Filed, Refused>) -> (String, Vec<Vec<String>>) {
    match result {
        Ok((Some(id), created)) => (id, created),
        other => panic!("not filed: {other:?}"),
    }
}

fn of(core: &Core, id: &str) -> ReviewProposal {
    core.review()
        .and_then(|review| {
            review
                .proposals
                .into_iter()
                .find(|proposal| proposal.id == id)
        })
        .unwrap_or_else(|| panic!("no {id}"))
}

/// How many lines leave the node `id`, as an agent reads it.
fn below(core: &mut Core, id: &str) -> usize {
    match core.answer(
        Request::Element(af_agent::ElementRequest { id: id.to_owned() }),
        context(),
    ) {
        Ok(Answer::Element(element)) => element.below.len(),
        other => panic!("{other:?}"),
    }
}

fn proposals(core: &Core) -> usize {
    core.review().map_or(0, |review| review.proposals.len())
}

fn statement(core: &Core, id: &str) -> Option<String> {
    core.element(id).and_then(|element| element.statement)
}

fn goal_under(parent: &str) -> serde_json::Value {
    serde_json::json!({ "command": "add", "parent": parent, "kind": "Goal", "package": null })
}

fn statement_of(element: &str, text: &str) -> serde_json::Value {
    serde_json::json!({ "command": "setText", "element": element, "field": "Statement",
        "text": text, "language": "en" })
}

/// The ids an add of a Goal under `parent` creates on the case as it is
/// now, the Goal's first, by a preview from `state`.
fn previewed_goal(core: &mut Core, state: &str, parent: &str) -> Vec<String> {
    let (_, created) = propose(
        core,
        state,
        &serde_json::json!([goal_under(parent)]),
        None,
        true,
    )
    .unwrap_or_else(|refused| panic!("{refused:?}"));
    created[0].clone()
}

/// The state's revision, for a state of the answerer `app-1`.
fn revision(state: &str) -> u32 {
    state
        .strip_prefix("app-1.")
        .and_then(|revision| revision.parse().ok())
        .unwrap_or_else(|| panic!("{state}"))
}

#[test]
fn au6_from_a_state_before_an_unrelated_accept_it_is_made_against_the_case_now_with_its_ids_now() {
    let mut core = opened();
    let then = state(&mut core);
    // The agent reads the case and previews a Goal under S1 with its
    // statement, naming the new Goal by the id the preview gave.
    let made = previewed_goal(&mut core, &then, "S1");
    let goal = made[0].clone();
    let mut add = goal_under("S1");
    add["created"] = serde_json::json!(made);
    let commands = serde_json::json!([add, statement_of(&goal, "The agent's goal.")]);
    // Meanwhile the user accepts a Goal of their own under G3, which takes
    // that id: the case is at another state.
    let users = proposal_accepted(&mut core, |core| {
        let users = added(core.add(Some("G3"), ElementKind::Goal, core.revision()));
        applied(&core.set_text(&users, TextField::Statement, "The user's goal."));
    });
    assert_eq!(users, goal, "setup: the same id");
    let now = state(&mut core);
    assert_ne!(now, then);
    // A preview from the earlier state says what filing would, on the case
    // now.
    let (_, previewed) = propose(&mut core, &then, &commands, None, true)
        .unwrap_or_else(|refused| panic!("{refused:?}"));
    // Filed from the earlier state: made against the case now, its Goal
    // given another id (AU3), which the answer gives and its statement names.
    let (id, created) = filed(propose(&mut core, &then, &commands, None, false));
    assert_eq!(created, previewed);
    let is = created[0][0].clone();
    assert_ne!(is, goal);
    let proposal = of(&core, &id);
    assert_eq!(proposal.state, ProposalState::Current, "{proposal:?}");
    assert_eq!(proposal.changes[0].created[0], is);
    assert_eq!(proposal.changes[1].elements[0].id, is);
    assert!(!matches!(
        core.accept_proposal(&id, None, None, AT),
        EditResult::Refused { .. }
    ));
    assert_eq!(statement(&core, &is).as_deref(), Some("The agent's goal."));
    assert_eq!(
        statement(&core, &goal).as_deref(),
        Some("The user's goal."),
        "the user's Goal is untouched"
    );
}

/// A proposal made in the interface by `edit` and accepted: the element it
/// added first, if any.
fn proposal_accepted(core: &mut Core, edit: impl FnOnce(&mut Core)) -> String {
    let id = match core.start_proposal(None, None, AT) {
        EditResult::Shown {
            proposal: Some(id), ..
        } => id,
        other => panic!("not started: {other:?}"),
    };
    edit(core);
    assert!(matches!(core.close_proposal(AT), EditResult::Shown { .. }));
    let created = of(core, &id).changes[0].created.first().cloned();
    assert!(!matches!(
        core.accept_proposal(&id, None, None, AT),
        EditResult::Refused { .. }
    ));
    created.unwrap_or_default()
}

#[test]
fn au6_from_a_state_before_a_change_to_what_it_names_it_is_refused_with_the_element() {
    let mut core = opened();
    let then = state(&mut core);
    applied(&core.set_text("G3", TextField::Name, "Braking"));
    let now = state(&mut core);
    // A Solution under G3, which the user has changed since.
    let solution = serde_json::json!([{ "command": "add", "parent": "G3", "kind": "Solution", "package": null }]);
    assert_eq!(
        propose(&mut core, &then, &solution, None, false),
        Err((
            "AF-MCP-006".to_owned(),
            vec![
                then.clone(),
                now.clone(),
                "conflict".to_owned(),
                // By its id: its identifier is the case's text (MF10).
                "G3".to_owned()
            ]
        ))
    );
    // A preview is refused alike, and nothing was filed.
    assert_eq!(
        propose(&mut core, &then, &solution, None, true).map_err(|(code, _)| code),
        Err("AF-MCP-006".to_owned())
    );
    assert_eq!(proposals(&core), 0);
    // A Solution elsewhere is taken from the same state.
    let elsewhere = serde_json::json!([{ "command": "add", "parent": "G1", "kind": "Solution", "package": null }]);
    let (id, _) = filed(propose(&mut core, &then, &elsewhere, None, false));
    assert_eq!(of(&core, &id).state, ProposalState::Current);
    // From the state now, the Solution under G3 is taken too.
    filed(propose(&mut core, &now, &solution, None, false));
}

#[test]
fn au6_a_command_refused_on_the_case_now_is_said_by_its_place() {
    let mut core = opened();
    let then = state(&mut core);
    // A first command that changes nothing then, which no step keeps.
    let name = core
        .element("G1")
        .and_then(|element| element.name)
        .unwrap_or_else(|| panic!("setup: G1's name"));
    let solution = serde_json::json!([
        { "command": "setText", "element": "G1", "field": "Name", "text": name, "language": "en" },
        statement_of("G1", "Top, reworded by the agent."),
        { "command": "add", "parent": "G3", "kind": "Solution", "package": null }
    ]);
    applied(&core.remove("G3", core.revision()));
    let now = state(&mut core);
    let (code, arguments) = propose(&mut core, &then, &solution, None, false)
        .err()
        .unwrap_or_else(|| panic!("filed"));
    assert_eq!(code, "AF-MCP-006");
    assert_eq!(
        arguments[..4],
        [then, now, "refused".to_owned(), "3".to_owned()],
        "{arguments:?}"
    );
}

#[test]
fn au6_a_state_of_another_answerer_or_opening_is_refused() {
    let mut core = opened();
    let then = state(&mut core);
    let rename = serde_json::json!([{ "command": "setText", "element": "G1", "field": "Name",
        "text": "Top", "language": "en" }]);
    // Another application's state, or this one's before it started again.
    let other = format!("app-2.{}", revision(&then));
    let now = state(&mut core);
    assert_eq!(
        propose(&mut core, &other, &rename, None, false),
        Err((
            "AF-MCP-006".to_owned(),
            vec![other, now.clone(), "answerer".to_owned()]
        ))
    );
    // The same case opened again: the state is of the earlier opening.
    assert!(matches!(core.open(&sample()), OpenResult::Opened { .. }));
    let now = state(&mut core);
    assert_eq!(
        propose(&mut core, &then, &rename, None, false),
        Err((
            "AF-MCP-006".to_owned(),
            vec![then.clone(), now.clone(), "opening".to_owned()]
        ))
    );
    assert_eq!(proposals(&core), 0);
    // A revision this opening never had, past the state now.
    let ahead = format!("app-1.{}", revision(&now) + 5);
    assert_eq!(
        propose(&mut core, &ahead, &rename, None, false),
        Err((
            "AF-MCP-006".to_owned(),
            vec![ahead, now, "history".to_owned()]
        ))
    );
}

#[test]
fn au6_a_state_the_history_no_longer_holds_is_refused() {
    let mut core = opened();
    let rename = serde_json::json!([{ "command": "setText", "element": "G1", "field": "Name",
        "text": "Top", "language": "en" }]);
    // A state undone and replaced by another change.
    applied(&core.set_text("G3", TextField::Name, "Braking"));
    let undone = state(&mut core);
    applied(&core.undo());
    applied(&core.set_text("G3", TextField::Name, "Brakes"));
    let now = state(&mut core);
    assert_eq!(
        propose(&mut core, &undone, &rename, None, false),
        Err((
            "AF-MCP-006".to_owned(),
            vec![undone, now, "history".to_owned()]
        ))
    );
    // A state undone, while redo holds it, is still the case's: the change
    // since is the undo, which G1 is not part of.
    applied(&core.set_text("G3", TextField::Name, "Braked"));
    let redoable = state(&mut core);
    applied(&core.undo());
    filed(propose(&mut core, &redoable, &rename, None, false));
    // More changes since than undo keeps.
    let then = state(&mut core);
    for index in 0..=af_session::HISTORY {
        applied(&core.set_text(
            "G3",
            TextField::Statement,
            &format!("Detected in {index} ms."),
        ));
    }
    let now = state(&mut core);
    assert_eq!(
        propose(&mut core, &then, &rename, None, false),
        Err((
            "AF-MCP-006".to_owned(),
            vec![then, now, "history".to_owned()]
        ))
    );
}

#[test]
fn au6_built_on_another_from_an_earlier_state_names_what_that_one_made_then() {
    let mut core = opened();
    let then = state(&mut core);
    // The agent proposes a Goal under S1, and reads its id from the answer.
    let (p1, created) = filed(propose(
        &mut core,
        &then,
        &serde_json::json!([goal_under("S1")]),
        None,
        false,
    ));
    let goal = created[0][0].clone();
    // The user adds a Goal of their own under G3, which takes that id: P1 is
    // made again with its Goal another id.
    let users = added(core.add(Some("G3"), ElementKind::Goal, core.revision()));
    assert_eq!(users, goal, "setup: the same id");
    let p1_now = of(&core, &p1);
    assert_eq!(p1_now.state, ProposalState::Current, "{p1_now:?}");
    let is = p1_now.changes[0].created[0].clone();
    assert_ne!(is, goal);
    // From the state it last read, the agent builds on P1 by the id P1's
    // answer gave it: it stands for P1's Goal, not the user's.
    let solution = serde_json::json!([{ "command": "add", "parent": goal, "kind": "Solution", "package": null }]);
    let (p2, _) = filed(propose(&mut core, &then, &solution, Some(&p1), false));
    let built = of(&core, &p2);
    assert_eq!(built.state, ProposalState::Current, "{built:?}");
    assert_eq!(built.after.as_deref(), Some(p1.as_str()));
    assert_eq!(built.changes[0].elements[0].id, is, "{built:?}");
    // Accepted as a chain: the Solution is under P1's Goal.
    assert!(!matches!(
        core.accept_chain(&[p1, p2], &[None, None], None, AT),
        EditResult::Refused { .. }
    ));
    assert_eq!(below(&mut core, &is), 1, "the Solution under P1's Goal");
    let users_under = below(&mut core, &users);
    assert_eq!(users_under, 0, "nothing under the user's Goal");
}

#[test]
fn au6_built_on_one_whose_own_was_accepted_since_is_refused_naming_it() {
    let mut core = opened();
    let then = state(&mut core);
    let (p1, created) = filed(propose(
        &mut core,
        &then,
        &serde_json::json!([goal_under("G3")]),
        None,
        false,
    ));
    let goal = created[0][0].clone();
    let (p2, created) = filed(propose(
        &mut core,
        &then,
        &serde_json::json!([{ "command": "add", "parent": goal, "kind": "Solution", "package": null }]),
        Some(&p1),
        false,
    ));
    let solution = created[0][0].clone();
    // P1 accepted alone: P2 is made against the case that left, built on
    // none, and no longer runs on the case as it was then.
    assert!(!matches!(
        core.accept_proposal(&p1, None, None, AT),
        EditResult::Refused { .. }
    ));
    assert_eq!(of(&core, &p2).after, None);
    let now = state(&mut core);
    let reword = serde_json::json!([statement_of(&solution, "Brake pedal test report.")]);
    assert_eq!(
        propose(&mut core, &then, &reword, Some(&p2), false),
        Err((
            "AF-MCP-006".to_owned(),
            vec![then, now.clone(), "after".to_owned(), p2.clone()]
        ))
    );
    // From the state now, it is taken.
    filed(propose(&mut core, &now, &reword, Some(&p2), false));
}

/// The packet of a pass of `node`, as an agent reads it: its reference.
fn packet(core: &mut Core, node: &str, pass: &str) -> String {
    match core.answer(
        Request::ReviewPacket(af_agent::PacketRequest {
            node: node.to_owned(),
            intent: None,
            pass: Some(pass.to_owned()),
            passes_only: None,
        }),
        context(),
    ) {
        Ok(Answer::Packet(packet)) => packet.packet_ref,
        other => panic!("{other:?}"),
    }
}

/// The call of `tool` with `arguments`, read as af-mcp reads it.
fn call(tool: &str, arguments: &serde_json::Value) -> Request {
    match af_agent::call(tool, Some(arguments)) {
        Ok(af_agent::Call::Ask(request)) => request,
        other => panic!("{tool}: {other:?}"),
    }
}

/// Every call that records what a review found on a node from `packet`: its
/// tool and its arguments, `finding` an earlier review's on the node, of
/// the pass `other`.
fn results(packet: &str, finding: &str, other: &str, pass: &str, ids: &[String]) -> Vec<Request> {
    let assessed = serde_json::json!([{ "guideline": ids[1], "code": "no_finding" }]);
    [
        ("mark_nothing_found", serde_json::json!({ "packet": packet, "pass": pass })),
        ("mark_nothing_found", serde_json::json!({ "packet": packet, "challenge": true })),
        ("assess", serde_json::json!({ "packet": packet, "assessments": assessed })),
        (
            "file_finding",
            serde_json::json!({ "packet": packet, "pass": pass, "guideline": ids[0], "problem": "Vague." }),
        ),
        ("cite_finding", serde_json::json!({ "packet": packet, "pass": other, "finding": finding })),
        (
            "no_longer_applies",
            serde_json::json!({ "packet": packet, "pass": other, "finding": finding, "reason": "It is said now." }),
        ),
    ]
    .into_iter()
    .map(|(tool, arguments)| call(tool, &arguments))
    .collect()
}

#[test]
fn what_a_review_found_in_a_case_changed_since_is_refused_and_nothing_of_it_is_kept() {
    let catalogue = af_sccg::built_in().unwrap_or_else(|error| panic!("{error:?}"));
    let passes = catalogue
        .review_profiles
        .iter()
        .find(|profile| profile.id == "claim_review")
        .map(|profile| profile.review_passes.clone())
        .unwrap_or_else(|| panic!("claim_review"));
    let (pass, ids) = (&passes[0].id, &passes[0].guideline_ids);
    let other = &passes[1].id;
    // An open finding of an earlier review on G3, in another pass, to cite.
    let setup = || {
        let mut core = opened();
        assert!(
            matches!(
                core.file_finding(
                    "G3",
                    &[passes[1].guideline_ids[0].clone()],
                    "Earlier.",
                    None,
                    None,
                    AT
                ),
                ReviewResult::Done { .. }
            ),
            "setup"
        );
        core
    };

    // The user changes the node's text, or another node, after the agent
    // read the packet.
    for changed in ["G3", "G1"] {
        let mut core = setup();
        let read = packet(&mut core, "G3", pass);
        let read_too = packet(&mut core, "G2", pass);
        let then = state(&mut core);
        applied(&core.set_text(changed, TextField::Statement, "The user says it otherwise."));
        let now = state(&mut core);
        let before = core.review();
        assert!(before.is_some(), "setup");
        for request in results(&read, "F1", other, pass, ids) {
            let said = format!("{request:?}");
            match core.answer(request, context()) {
                Err(refusal) => assert_eq!(
                    (refusal.code.as_str(), &refusal.arguments),
                    ("AF-MCP-006", &vec![then.clone(), now.clone()]),
                    "{said}"
                ),
                Ok(answer) => panic!("taken: {said}: {answer:?}"),
            }
        }
        // Of several nodes at a time, each is refused by itself, one whose own
        // text is as it was too.
        let many = serde_json::json!({ "reviews": [
            { "packet": read, "others_no_finding": true },
            { "packet": read_too, "others_no_finding": true },
        ] });
        let answer = core.answer(call("record_reviews", &many), context());
        let Ok(Answer::Recorded(recorded)) = &answer else {
            panic!("{answer:?}");
        };
        let said = serde_json::to_value(recorded).unwrap_or_default();
        assert_eq!(said["reviews"].as_array().map(Vec::len), Some(2), "{said}");
        for each in 0..2 {
            assert_eq!(
                said["reviews"][each]["refused"]["code"], "AF-MCP-006",
                "{said}"
            );
        }
        assert_eq!(core.review(), before, "{changed}: the review is as it was");
    }

    // Several at a time, each on its own packet: the one read again is recorded,
    // the one from before the change is refused, in either order; and both are
    // recorded once both are read again.
    let recorded = |core: &mut Core, packets: &[&str]| {
        let reviews: Vec<_> = packets
            .iter()
            .map(|packet| serde_json::json!({ "packet": packet, "others_no_finding": true }))
            .collect();
        let answer = core.answer(
            call("record_reviews", &serde_json::json!({ "reviews": reviews })),
            context(),
        );
        let Ok(Answer::Recorded(recorded)) = &answer else {
            panic!("{answer:?}");
        };
        let said = serde_json::to_value(recorded).unwrap_or_default();
        let each = said["reviews"].as_array().cloned().unwrap_or_default();
        each.iter()
            .map(|each| {
                let node = each["node"].as_str().unwrap_or_default().to_owned();
                let code = each["refused"]["code"].as_str().map(str::to_owned);
                (node, code)
            })
            .collect::<Vec<_>>()
    };
    let assessed = |core: &Core| {
        let review = core.review().unwrap_or_else(|| panic!("a review"));
        let nodes: std::collections::BTreeSet<String> = (review.assessments.iter().flatten())
            .map(|each| each.node.id.clone())
            .chain(review.marks.iter().map(|each| each.node.id.clone()))
            .collect();
        nodes.into_iter().collect::<Vec<_>>()
    };
    let old = || Some("AF-MCP-006".to_owned());
    for fresh_first in [true, false] {
        let mut core = opened();
        let stale = packet(&mut core, "G3", pass);
        applied(&core.set_text("G1", TextField::Statement, "The user says it otherwise."));
        let fresh = packet(&mut core, "G2", pass);
        let (packets, told) = if fresh_first {
            (
                [&*fresh, &*stale],
                vec![("G2".to_owned(), None), ("G3".to_owned(), old())],
            )
        } else {
            (
                [&*stale, &*fresh],
                vec![("G3".to_owned(), old()), ("G2".to_owned(), None)],
            )
        };
        assert_eq!(recorded(&mut core, &packets), told);
        assert_eq!(assessed(&core), ["G2"]);
        let again = packet(&mut core, "G3", pass);
        assert_eq!(recorded(&mut core, &[&again]), [("G3".to_owned(), None)]);
        assert_eq!(assessed(&core), ["G2", "G3"]);
    }
    let mut core = opened();
    applied(&core.set_text("G1", TextField::Statement, "The user says it otherwise."));
    let (two, three) = (packet(&mut core, "G2", pass), packet(&mut core, "G3", pass));
    assert_eq!(
        recorded(&mut core, &[&two, &three]),
        [("G2".to_owned(), None), ("G3".to_owned(), None)]
    );
    assert_eq!(assessed(&core), ["G2", "G3"]);

    // Each is taken from the packet read again: it was refused for the
    // change alone.
    for each in 0..results("", "F1", other, pass, ids).len() {
        let mut core = setup();
        applied(&core.set_text("G3", TextField::Statement, "The user says it otherwise."));
        let read = packet(&mut core, "G3", pass);
        let request = results(&read, "F1", other, pass, ids).swap_remove(each);
        let said = format!("{request:?}");
        let answer = core.answer(request, context());
        assert!(matches!(answer, Ok(Answer::Filed(_))), "{said}: {answer:?}");
    }
}
