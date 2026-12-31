//! A Strategy's placeholder in an agent's `propose` (issue #669): an Add
//! Strategy holds its first Goal's place in a Claim the diagram does not
//! draw (W2, R16), which the next Goal added under it becomes (W3). The
//! Claim is given in the `created` of the Goal's add, not the Strategy's,
//! so `created` names only what a later command can write to; made again
//! (AU3) or built on (AU4), the ids still pair.

use af_agent::{Answer, Request};
use af_api::AgentContext;
use af_api::Core;
use af_api::contract::{
    EditResult, ElementKind, OpenResult, ProposalState, ReviewProposal, TextField,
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

/// An agent's `propose` of `commands` from the state now, built on `after`
/// if given.
fn propose(
    core: &mut Core,
    commands: &serde_json::Value,
    after: Option<&str>,
    preview: bool,
) -> Result<Filed, Refused> {
    let state = state(core);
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
            answers: Vec::new(),
            state,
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

fn previewed(
    core: &mut Core,
    commands: &serde_json::Value,
    after: Option<&str>,
) -> Vec<Vec<String>> {
    propose(core, commands, after, true)
        .unwrap_or_else(|refused| panic!("{refused:?}"))
        .1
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

fn accepted(core: &mut Core, id: &str) {
    let result = core.accept_proposal(id, None, None, AT);
    assert!(!matches!(result, EditResult::Refused { .. }), "{result:?}");
}

fn statement(core: &Core, id: &str) -> Option<String> {
    core.element(id).and_then(|element| element.statement)
}

/// The ids of the nodes drawn below the node `id`, as an agent reads it.
fn below(core: &mut Core, id: &str) -> Vec<String> {
    match core.answer(
        Request::Element(af_agent::ElementRequest { id: id.to_owned() }),
        context(),
    ) {
        Ok(Answer::Element(element)) => {
            element.below.into_iter().map(|line| line.node.id).collect()
        }
        other => panic!("{other:?}"),
    }
}

fn add(parent: &str, kind: &str, created: &[String]) -> serde_json::Value {
    serde_json::json!({ "command": "add", "parent": parent, "kind": kind, "package": null,
        "created": created })
}

fn statement_of(element: &str, text: &str) -> serde_json::Value {
    serde_json::json!({ "command": "setText", "element": element, "field": "Statement",
        "text": text, "language": "en" })
}

/// A Strategy under `parent` and a Goal under it, as an agent writes them
/// after previewing: each add with the `created` its preview gave. The
/// Strategy's id and the Goal's.
fn strategy_and_goal(core: &mut Core, parent: &str) -> (Vec<String>, Vec<String>) {
    let strategy = previewed(
        core,
        &serde_json::json!([add(parent, "Strategy", &[])]),
        None,
    )
    .remove(0);
    let mut both = previewed(
        core,
        &serde_json::json!([
            add(parent, "Strategy", &strategy),
            add(&strategy[0], "Goal", &[])
        ]),
        None,
    );
    assert_eq!(both[0], strategy, "the same Strategy, previewed again");
    let goal = both.remove(1);
    (strategy, goal)
}

/// A proposal made in the interface by `edit` and accepted.
fn proposal_accepted(core: &mut Core, edit: impl FnOnce(&mut Core)) {
    let id = match core.start_proposal(None, None, AT) {
        EditResult::Shown {
            proposal: Some(id), ..
        } => id,
        other => panic!("not started: {other:?}"),
    };
    edit(core);
    assert!(matches!(core.close_proposal(AT), EditResult::Shown { .. }));
    accepted(core, &id);
}

/// The user adds a Strategy under `parent` and a Goal under it, in a
/// proposal they accept: the ids an agent's preview gave are taken.
fn users_strategy_and_goal(core: &mut Core, parent: &str) -> String {
    let mut goal = String::new();
    proposal_accepted(core, |core| {
        let strategy = added(core.add(Some(parent), ElementKind::Strategy, core.revision()));
        goal = added(core.add(Some(&strategy), ElementKind::Goal, core.revision()));
        applied(&core.set_text(&goal, TextField::Statement, "The user's goal."));
    });
    goal
}

#[test]
fn a_strategys_placeholder_is_given_by_the_goal_add_that_takes_it() {
    let mut core = opened();
    let (strategy, goal) = strategy_and_goal(&mut core, "G3");
    // The Goal's add gives its Claim first: the placeholder it takes, which
    // the Strategy's add does not give, since nothing can name it until then.
    let claim = goal[0].clone();
    assert!(!strategy.contains(&claim), "{strategy:?} {goal:?}");
    assert_eq!(goal.len(), 2, "the Claim and its identifier: {goal:?}");
    // Named by them, the Goal's statement is set in the same proposal.
    let commands = serde_json::json!([
        add("G3", "Strategy", &strategy),
        add(&strategy[0], "Goal", &goal),
        statement_of(&claim, "Each hazard is mitigated."),
        statement_of(&strategy[0], "Argument over each hazard."),
    ]);
    let (id, created) = filed(propose(&mut core, &commands, None, false));
    assert_eq!(created[..2], [strategy.clone(), goal.clone()]);
    let proposal = of(&core, &id);
    assert_eq!(proposal.state, ProposalState::Current, "{proposal:?}");
    assert_eq!(proposal.changes[1].created, goal);
    accepted(&mut core, &id);
    assert_eq!(
        statement(&core, &claim).as_deref(),
        Some("Each hazard is mitigated.")
    );
    assert_eq!(below(&mut core, &strategy[0]), std::slice::from_ref(&claim));
    assert!(below(&mut core, "G3").contains(&strategy[0]));
}

#[test]
fn a_strategys_placeholder_is_unknown_before_a_goal_takes_it() {
    let mut core = opened();
    // What the Strategy's add would make, the placeholder among it: the
    // agent cannot have read its id from `created`, and naming it is
    // refused as an id no command gave, not as a command the rules refuse.
    let strategy = previewed(
        &mut core,
        &serde_json::json!([add("G3", "Strategy", &[])]),
        None,
    )
    .remove(0);
    // The placeholder: the node a Goal added under the Strategy is drawn as.
    let both = serde_json::json!([
        add("G3", "Strategy", &strategy),
        add(&strategy[0], "Goal", &[])
    ]);
    let now = state(&mut core);
    let placeholder = match core.answer(
        Request::Propose(af_agent::ProposeRequest {
            commands: both
                .as_array()
                .cloned()
                .unwrap_or_default()
                .into_iter()
                .map(|command| {
                    af_agent::ProposedCommand(command.as_object().cloned().unwrap_or_default())
                })
                .collect(),
            answers: Vec::new(),
            state: now,
            preview: Some(true),
            reviewer: None,
            after: None,
            new_pattern: None,
            why: None,
        }),
        context(),
    ) {
        Ok(Answer::Proposed(proposed)) => proposed
            .added
            .into_iter()
            .find(|id| id != "G3" && *id != strategy[0] && core.element(id).is_none())
            .unwrap_or_else(|| panic!("setup: no Goal added")),
        other => panic!("{other:?}"),
    };
    assert!(!strategy.contains(&placeholder), "{strategy:?}");
    let commands = serde_json::json!([
        add("G3", "Strategy", &strategy),
        statement_of(&placeholder, "Too early."),
    ]);
    assert_eq!(
        propose(&mut core, &commands, None, true),
        Err((
            "AF-REVIEW-029".to_owned(),
            vec!["2".to_owned(), placeholder]
        ))
    );
}

#[test]
fn au3_made_again_after_an_unrelated_accept_its_placeholder_goal_is_paired() {
    let mut core = opened();
    let (strategy, goal) = strategy_and_goal(&mut core, "G3");
    let claim = goal[0].clone();
    let commands = serde_json::json!([
        add("G3", "Strategy", &strategy),
        add(&strategy[0], "Goal", &goal),
        statement_of(&claim, "The agent's goal."),
    ]);
    let (id, _) = filed(propose(&mut core, &commands, None, false));
    // The user accepts a Strategy and Goal of their own elsewhere, which
    // take the ids the agent's proposal gave: it is made again (AU3).
    let users = users_strategy_and_goal(&mut core, "G1");
    assert_eq!(users, claim, "setup: the same id");
    let proposal = of(&core, &id);
    assert_eq!(proposal.state, ProposalState::Current, "{proposal:?}");
    let is = proposal.changes[1].created[0].clone();
    assert_ne!(is, claim);
    assert!(!proposal.changes[0].created.contains(&is), "{proposal:?}");
    assert_eq!(proposal.changes[2].elements[0].id, is);
    assert!(
        proposal
            .renamed
            .iter()
            .any(|pair| pair.was == claim && pair.is == is),
        "{:?}",
        proposal.renamed
    );
    accepted(&mut core, &id);
    assert_eq!(statement(&core, &is).as_deref(), Some("The agent's goal."));
    assert_eq!(
        statement(&core, &claim).as_deref(),
        Some("The user's goal.")
    );
    let strategy_now = proposal.changes[1].elements[0].id.clone();
    assert_eq!(below(&mut core, &strategy_now), [is]);
}

#[test]
fn au4_a_goal_built_on_a_proposed_strategy_takes_its_placeholder_and_pairs_when_made_again() {
    let mut core = opened();
    // P1 adds the Strategy alone; P2, after it, the Goal and its statement.
    let strategy = previewed(
        &mut core,
        &serde_json::json!([add("G3", "Strategy", &[])]),
        None,
    )
    .remove(0);
    let (first, created) = filed(propose(
        &mut core,
        &serde_json::json!([add("G3", "Strategy", &strategy)]),
        None,
        false,
    ));
    assert_eq!(created, std::slice::from_ref(&strategy));
    let goal = previewed(
        &mut core,
        &serde_json::json!([add(&strategy[0], "Goal", &[])]),
        Some(&first),
    )
    .remove(0);
    let claim = goal[0].clone();
    assert!(!strategy.contains(&claim), "{strategy:?} {goal:?}");
    let (second, created) = filed(propose(
        &mut core,
        &serde_json::json!([
            add(&strategy[0], "Goal", &goal),
            statement_of(&claim, "The agent's goal."),
        ]),
        Some(&first),
        false,
    ));
    assert_eq!(created[0], goal);
    // The user's accept takes the ids: both are made again, the second on
    // what the first leaves now.
    let users = users_strategy_and_goal(&mut core, "G1");
    assert_eq!(users, claim, "setup: the same id");
    let (p1, p2) = (of(&core, &first), of(&core, &second));
    assert_eq!(p1.state, ProposalState::Current, "{p1:?}");
    assert_eq!(p2.state, ProposalState::Current, "{p2:?}");
    let is = p2.changes[0].created[0].clone();
    assert_ne!(is, claim);
    assert_eq!(p2.changes[0].elements[0].id, p1.changes[0].created[0]);
    assert_eq!(p2.changes[1].elements[0].id, is);
    accepted(&mut core, &first);
    accepted(&mut core, &second);
    assert_eq!(statement(&core, &is).as_deref(), Some("The agent's goal."));
    assert_eq!(
        statement(&core, &claim).as_deref(),
        Some("The user's goal.")
    );
}
