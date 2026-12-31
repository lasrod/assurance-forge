//! Local names within one proposal (#999): a command that creates a node is
//! given a name with `as`, and later commands of the same proposal name that
//! node `$name` wherever they take an element's id, so a branch is proposed
//! in one call, with no preview per level.

use std::collections::BTreeMap;

use af_agent::{Answer, Proposed, Request};
use af_api::AgentContext;
use af_api::contract::{EditResult, ElementKind, NodeKind, OpenResult, ProposalState, TextField};
use af_api::{Core, RecoveryCopy};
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

fn state(core: &mut Core) -> String {
    match core.answer(Request::CaseOverview, context()) {
        Ok(Answer::Overview(overview)) => overview.of.state,
        other => panic!("{other:?}"),
    }
}

/// The answer to proposing `commands`, previewed or filed, built on
/// `after` if given; or the refusal's code and arguments.
fn propose(
    core: &mut Core,
    commands: &serde_json::Value,
    preview: bool,
    after: Option<&str>,
) -> Result<Proposed, (String, Vec<String>)> {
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
        Ok(Answer::Proposed(proposed)) => Ok(proposed),
        Ok(other) => panic!("{other:?}"),
        Err(refusal) => Err((refusal.code, refusal.arguments)),
    }
}

fn strings(list: &[&str]) -> Vec<String> {
    list.iter().map(|each| (*each).to_owned()).collect()
}

fn text(element: &str, text: &str) -> serde_json::Value {
    serde_json::json!({ "command": "setText", "element": element, "field": "Statement",
        "text": text, "language": "en" })
}

fn add(parent: &str, kind: &str, name: &str) -> serde_json::Value {
    serde_json::json!({ "command": "add", "parent": parent, "kind": kind, "package": null,
        "as": name })
}

fn add_solution(parent: &str) -> serde_json::Value {
    add(parent, "Solution", "e1")
}

/// A Strategy under G3, two Goals under it and a Solution under each, with
/// their texts: three levels, each named by the one before.
fn branch() -> serde_json::Value {
    serde_json::json!([
        add("G3", "Strategy", "s1"),
        text("$s1", "Argument over each braking function."),
        add("$s1", "Goal", "g1"),
        text("$g1", "Service braking is commanded only by the driver."),
        add("$s1", "Goal", "g2"),
        text("$g2", "Parking braking is commanded only by the driver."),
        add("$g1", "Solution", "e1"),
        text("$e1", "Service brake test report."),
        add("$g2", "Solution", "e2"),
        text("$e2", "Parking brake test report."),
    ])
}

/// The nodes directly under `id`, by the argument tree an agent reads.
fn under(core: &mut Core, id: &str) -> Vec<String> {
    match core.answer(
        Request::ArgumentTree(af_agent::TreeRequest {
            from: Some(id.to_owned()),
            depth: Some(1),
            ..af_agent::TreeRequest::default()
        }),
        context(),
    ) {
        Ok(Answer::Tree(tree)) => tree
            .rows
            .into_iter()
            .filter(|row| row.level == 2)
            .map(|row| row.node.id)
            .collect(),
        other => panic!("{other:?}"),
    }
}

fn has_edge(core: &mut Core, from: &str, to: &str) -> bool {
    under(core, from).iter().any(|id| id == to)
}

fn statement(core: &Core, id: &str) -> Option<String> {
    core.element(id).and_then(|element| element.statement)
}

#[test]
fn a_branch_of_three_levels_is_proposed_in_one_call_and_the_preview_names_each_id() {
    let mut core = opened();
    let preview = propose(&mut core, &branch(), true, None).unwrap_or_else(|r| panic!("{r:?}"));
    assert!(preview.proposal.is_none(), "a preview files nothing");
    let names: Vec<&str> = preview.named.keys().map(String::as_str).collect();
    assert_eq!(names, ["e1", "e2", "g1", "g2", "s1"], "{preview:?}");
    // Each name stands for the first id its command created.
    for (place, name) in [(0, "s1"), (2, "g1"), (4, "g2"), (6, "e1"), (8, "e2")] {
        assert_eq!(
            preview.named.get(name),
            preview.created[place].first(),
            "{name}: {preview:?}"
        );
    }
    // Filed, it gives the same ids, and accepted, the branch is on the case.
    let filed = propose(&mut core, &branch(), false, None).unwrap_or_else(|r| panic!("{r:?}"));
    assert_eq!(filed.named, preview.named);
    let id = filed.proposal.clone().unwrap_or_else(|| panic!("filed"));
    assert!(!matches!(
        core.accept_proposal(&id, None, None, AT),
        EditResult::Refused { .. }
    ));
    let at = |name: &str| filed.named[name].clone();
    let kind = |core: &Core, name: &str| core.element(&at(name)).map(|element| element.kind);
    assert_eq!(kind(&core, "s1"), Some(NodeKind::Strategy));
    assert_eq!(kind(&core, "g1"), Some(NodeKind::Goal));
    assert_eq!(kind(&core, "e2"), Some(NodeKind::Solution));
    assert!(has_edge(&mut core, "G3", &at("s1")));
    assert!(has_edge(&mut core, &at("s1"), &at("g1")));
    assert!(has_edge(&mut core, &at("s1"), &at("g2")));
    assert!(has_edge(&mut core, &at("g1"), &at("e1")));
    assert!(has_edge(&mut core, &at("g2"), &at("e2")));
    assert_eq!(
        statement(&core, &at("s1")).as_deref(),
        Some("Argument over each braking function.")
    );
    assert_eq!(
        statement(&core, &at("g2")).as_deref(),
        Some("Parking braking is commanded only by the driver.")
    );
    assert_eq!(
        statement(&core, &at("e1")).as_deref(),
        Some("Service brake test report.")
    );
}

#[test]
fn a_name_used_before_its_as_is_refused() {
    let mut core = opened();
    let commands = serde_json::json!([text("$g1", "Too soon."), add("G3", "Goal", "g1"),]);
    assert_eq!(
        propose(&mut core, &commands, true, None).map(|_| ()),
        Err(("AF-REVIEW-052".to_owned(), strings(&["1", "$g1"])))
    );
    // A name no command gives is refused the same way.
    let commands = serde_json::json!([add("G3", "Goal", "g1"), text("$g2", "Never named.")]);
    assert_eq!(
        propose(&mut core, &commands, false, None).map(|_| ()),
        Err(("AF-REVIEW-052".to_owned(), strings(&["2", "$g2"])))
    );
}

#[test]
fn a_name_given_twice_is_refused() {
    let mut core = opened();
    let commands = serde_json::json!([add("G3", "Goal", "g1"), add("G3", "Goal", "g1")]);
    assert_eq!(
        propose(&mut core, &commands, true, None).map(|_| ()),
        Err(("AF-REVIEW-053".to_owned(), strings(&["2", "g1"])))
    );
}

#[test]
fn an_as_on_a_command_that_creates_nothing_is_refused() {
    let mut core = opened();
    let mut named = text("G3", "Named, but nothing made.");
    named["as"] = serde_json::json!("g1");
    assert_eq!(
        propose(&mut core, &serde_json::json!([named]), true, None).map(|_| ()),
        Err(("AF-REVIEW-054".to_owned(), strings(&["1", "g1"])))
    );
}

#[test]
fn an_as_that_is_not_a_name_is_refused() {
    let mut core = opened();
    for bad in [
        serde_json::json!("$g1"),
        serde_json::json!("1g"),
        serde_json::json!("g 1"),
        serde_json::json!(""),
        serde_json::json!("g".repeat(65)),
        serde_json::json!(7),
    ] {
        let mut named = add("G3", "Goal", "g1");
        named["as"] = bad.clone();
        assert_eq!(
            propose(&mut core, &serde_json::json!([named]), true, None).map(|_| ()),
            Err((
                af_agent::codes::ARGUMENT.to_owned(),
                strings(&["commands.1.as"])
            )),
            "{bad}"
        );
    }
    // The longest name it takes.
    let long = "g".repeat(64);
    let commands =
        serde_json::json!([add("G3", "Goal", &long), text(&format!("${long}"), "Long.")]);
    assert!(propose(&mut core, &commands, true, None).is_ok());
}

#[test]
fn a_command_refused_inside_the_branch_is_refused_at_its_place() {
    let mut core = opened();
    // A Strategy under a Solution: the second command is refused, and the
    // third, which names what the second would have made, is not reached.
    let commands = serde_json::json!([
        add("G3", "Solution", "e1"),
        add("$e1", "Strategy", "s1"),
        text("$s1", "Never made."),
    ]);
    let refused = propose(&mut core, &commands, true, None).map(|_| ());
    assert!(
        matches!(&refused, Err((code, arguments)) if code == "AF-REVIEW-028" && arguments[0] == "2"),
        "{refused:?}"
    );
}

#[test]
fn a_branch_built_on_another_proposal_names_what_that_one_made() {
    let mut core = opened();
    let first = propose(
        &mut core,
        &serde_json::json!([add("G3", "Strategy", "s1")]),
        false,
        None,
    )
    .unwrap_or_else(|r| panic!("{r:?}"));
    let p1 = first.proposal.clone().unwrap_or_else(|| panic!("filed"));
    let strategy = first.named["s1"].clone();
    let second = propose(
        &mut core,
        &serde_json::json!([
            add(&strategy, "Goal", "g1"),
            text("$g1", "Built on the first."),
            add("$g1", "Solution", "e1"),
        ]),
        false,
        Some(&p1),
    )
    .unwrap_or_else(|r| panic!("{r:?}"));
    let p2 = second.proposal.clone().unwrap_or_else(|| panic!("filed"));
    assert!(!matches!(
        core.accept_chain(&[p1, p2], &[None, None], None, AT),
        EditResult::Refused { .. }
    ));
    assert!(has_edge(&mut core, &strategy, &second.named["g1"]));
    assert!(has_edge(
        &mut core,
        &second.named["g1"],
        &second.named["e1"]
    ));
}

#[test]
fn a_branch_is_made_again_when_the_case_changes_and_read_back_from_the_copy() {
    let mut core = opened();
    let filed = propose(&mut core, &branch(), false, None).unwrap_or_else(|r| panic!("{r:?}"));
    let id = filed.proposal.clone().unwrap_or_else(|| panic!("filed"));
    // The user adds a Goal under G3, which takes the id the first Goal has.
    let users = match core.add(Some("G3"), ElementKind::Goal, core.revision()) {
        EditResult::Applied {
            element: Some(element),
            ..
        } => element,
        other => panic!("{other:?}"),
    };
    assert_eq!(users, filed.named["g1"], "setup: the same id");
    assert!(matches!(
        core.set_text(&users, TextField::Statement, "The user's goal."),
        EditResult::Applied { .. }
    ));
    let made = core
        .review()
        .and_then(|review| review.proposals.into_iter().find(|each| each.id == id))
        .unwrap_or_else(|| panic!("{id}"));
    assert_eq!(made.state, ProposalState::Current, "{made:?}");
    // Made again, the first Goal has another id, and what named it follows.
    assert_ne!(made.changes[2].created[0], users, "{made:?}");
    // What the recovery copy keeps, read back, is accepted whole.
    let copy = match core.recovery_copy("case.sacm.xmi", AT) {
        RecoveryCopy::Keep { copy, .. } => copy,
        other => panic!("{other:?}"),
    };
    let mut again = opened();
    assert!(!matches!(
        again.restore(copy.as_bytes()),
        EditResult::Refused { .. }
    ));
    assert!(!matches!(
        again.accept_proposal(&id, None, None, AT),
        EditResult::Refused { .. }
    ));
    let statements = |core: &mut Core, id: &str| -> BTreeMap<String, Option<String>> {
        under(core, id)
            .into_iter()
            .map(|each| {
                let text = statement(core, &each);
                (each, text)
            })
            .collect()
    };
    let at_g3 = statements(&mut again, "G3");
    assert!(
        at_g3
            .values()
            .any(|text| text.as_deref() == Some("The user's goal.")),
        "{at_g3:?}"
    );
    let strategy = at_g3
        .iter()
        .find(|(_, text)| text.as_deref() == Some("Argument over each braking function."))
        .map(|(id, _)| id.clone())
        .unwrap_or_else(|| panic!("{at_g3:?}"));
    let goals: Vec<Option<String>> = statements(&mut again, &strategy).into_values().collect();
    assert!(
        goals.contains(&Some(
            "Service braking is commanded only by the driver.".to_owned()
        )) && goals.contains(&Some(
            "Parking braking is commanded only by the driver.".to_owned()
        )),
        "{goals:?}"
    );
}

#[test]
fn a_branch_proposed_from_an_earlier_state_is_made_against_the_case_now() {
    let mut core = opened();
    let earlier = state(&mut core);
    // The user adds a Goal under G3 since, which takes the id the agent's
    // first Goal had on the earlier state.
    let users = match core.add(Some("G3"), ElementKind::Goal, core.revision()) {
        EditResult::Applied {
            element: Some(element),
            ..
        } => element,
        other => panic!("{other:?}"),
    };
    let commands = branch()
        .as_array()
        .cloned()
        .unwrap_or_default()
        .into_iter()
        .map(|command| af_agent::ProposedCommand(command.as_object().cloned().unwrap_or_default()))
        .collect();
    let answer = core.answer(
        Request::Propose(af_agent::ProposeRequest {
            commands,
            answers: Vec::new(),
            state: earlier,
            preview: Some(false),
            reviewer: None,
            after: None,
            new_pattern: None,
            why: None,
        }),
        context(),
    );
    let Ok(Answer::Proposed(filed)) = answer else {
        panic!("{answer:?}");
    };
    // Each name gives the id its node has on the case now.
    assert_ne!(filed.named["g1"], users, "{filed:?}");
    assert_eq!(filed.named.get("g1"), filed.created[2].first());
    let id = filed.proposal.clone().unwrap_or_else(|| panic!("filed"));
    assert!(!matches!(
        core.accept_proposal(&id, None, None, AT),
        EditResult::Refused { .. }
    ));
    assert!(has_edge(&mut core, &filed.named["s1"], &filed.named["g1"]));
    assert!(has_edge(&mut core, &filed.named["g1"], &filed.named["e1"]));
    assert_eq!(
        statement(&core, &filed.named["g1"]).as_deref(),
        Some("Service braking is commanded only by the driver.")
    );
}

#[test]
fn ids_copied_from_a_preview_are_taken_beside_names() {
    let mut core = opened();
    let goal =
        serde_json::json!([{ "command": "add", "parent": "G3", "kind": "Goal", "package": null }]);
    let preview = propose(&mut core, &goal, true, None).unwrap_or_else(|r| panic!("{r:?}"));
    let copied = preview.created[0].clone();
    // A command with the ids copied, named too, and one naming it by id.
    let mut add = goal[0].clone();
    add["created"] = serde_json::json!(copied);
    add["as"] = serde_json::json!("g1");
    let commands = serde_json::json!([
        add,
        text(&copied[0], "Named by the id copied."),
        add_solution("$g1"),
        text("$e1", "Named by its local name."),
    ]);
    let filed = propose(&mut core, &commands, false, None).unwrap_or_else(|r| panic!("{r:?}"));
    assert_eq!(filed.named.get("g1"), Some(&copied[0]), "{filed:?}");
    let id = filed.proposal.clone().unwrap_or_else(|| panic!("filed"));
    assert!(!matches!(
        core.accept_proposal(&id, None, None, AT),
        EditResult::Refused { .. }
    ));
    assert_eq!(
        statement(&core, &copied[0]).as_deref(),
        Some("Named by the id copied.")
    );
    assert!(has_edge(&mut core, &copied[0], &filed.named["e1"]));
}

#[test]
fn ids_given_that_do_not_pair_are_refused_beside_names_as_without() {
    let mut core = opened();
    // The Strategy's add given one id where it creates more, the id of a
    // node of the case: naming it later would change that node, unasked.
    let mut strategy = serde_json::json!({ "command": "add", "parent": "G3", "kind": "Strategy", "package": null });
    strategy["created"] = serde_json::json!(["G1"]);
    let commands = serde_json::json!([
        add("G3", "Goal", "g1"),
        strategy.clone(),
        text("G1", "Not this goal."),
        text("$g1", "This one."),
    ]);
    assert_eq!(
        propose(&mut core, &commands, true, None).map(|_| ()),
        Err(("AF-REVIEW-028".to_owned(), strings(&["2"])))
    );
    // Named, they are refused at once.
    strategy["as"] = serde_json::json!("s1");
    assert_eq!(
        propose(&mut core, &serde_json::json!([strategy]), true, None).map(|_| ()),
        Err(("AF-REVIEW-028".to_owned(), strings(&["1"])))
    );
}

#[test]
fn a_dollar_id_in_created_gives_no_name_and_the_first_problem_is_refused() {
    let mut core = opened();
    let mut goal =
        serde_json::json!({ "command": "add", "parent": "G3", "kind": "Goal", "package": null });
    let preview = propose(&mut core, &serde_json::json!([goal.clone()]), true, None)
        .unwrap_or_else(|r| panic!("{r:?}"));
    // As many ids as it creates, its node's given a `$`: it pairs, and
    // still names nothing.
    let mut created = preview.created[0].clone();
    created[0] = "$g1".to_owned();
    goal["created"] = serde_json::json!(created);
    assert_eq!(
        propose(
            &mut core,
            &serde_json::json!([goal, text("$g1", "Not a name.")]),
            true,
            None
        )
        .map(|_| ()),
        Err(("AF-REVIEW-052".to_owned(), strings(&["2", "$g1"])))
    );
    // A name never given, before a name given twice: the first is said.
    let commands = serde_json::json!([
        text("$x", "Unknown."),
        add("G3", "Goal", "g1"),
        add("G3", "Goal", "g1"),
    ]);
    assert_eq!(
        propose(&mut core, &commands, true, None).map(|_| ()),
        Err(("AF-REVIEW-052".to_owned(), strings(&["1", "$x"])))
    );
}
