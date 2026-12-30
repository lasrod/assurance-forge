//! What holds of a case and its review after any sequence of what a person
//! and an agent do (#1495), tried on made-up sequences: each a seed, which
//! chooses the actions, some of them ones that are refused. A sequence that
//! breaks a property is cut down to the actions that still break it, and
//! printed with its seed; `AF_PROPERTY_SEEDS=17` or `=0..5000` runs those
//! seeds instead of the ones run always.
//!
//! The properties (`docs/testing/properties.md`):
//!
//! - **C1** The case changes only by an edit, Undo, Redo or an accept, and
//!   never while a proposal is open: no finding, mark, request, proposal or
//!   rejection changes it, whoever made it.
//! - **C2** What is refused changes neither the case nor the review.
//! - **C3** An accept is one step: Undo gives exactly the case before it,
//!   Redo exactly the case it made.
//! - **C4** The document's revision never goes back.
//! - **C5** The review written as a report, and opened on the case as it is,
//!   is the same review.
//! - **C6** The recovery copy, restored on the file as it was opened, gives
//!   the same case and the same review.

use af_agent::{Answer, Request};
use af_api::contract::{
    EditResult, ElementKind, FindingShown, FindingStatus, OpenResult, ReviewOpened, ReviewResult,
    ReviewScope, ReviewWrite, TextField, WordShown, WriteResult,
};
use af_api::{AgentContext, Core, RecoveryCopy};
use af_layout::Style;

const AT: f64 = 1_764_000_000_000.0;
/// The seeds run always, and the actions tried in each.
const SEEDS: std::ops::Range<u64> = 0..70;
const ACTIONS: usize = 25;

/// SplitMix64: the same numbers for the same seed on every system.
struct Choices(u64);

impl Choices {
    fn below(&mut self, count: usize) -> usize {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut mixed = self.0;
        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        usize::try_from((mixed ^ (mixed >> 31)) % count.max(1) as u64).unwrap_or_default()
    }
}

/// What is done, naming what it is done to.
#[derive(Clone, Debug)]
enum Action {
    // On the case, or on the proposal open.
    Add(String, ElementKind),
    SetStatement(String, &'static str),
    Remove(String),
    Undo,
    Redo,
    // On the review.
    File(String),
    AgentPropose(String, Option<String>),
    EditFinding(String),
    Resolve(String),
    Reopen(String),
    Confirm(String),
    ConfirmGone(String),
    TakeBack(String),
    RemoveFinding(String),
    MarkNothing(String),
    RemoveMark(String),
    Ask(String),
    WithdrawRequest(String),
    Start(Option<String>),
    Open(String),
    Close,
    Reject(String),
    ReopenProposal(String),
    Remake(String),
    RemoveProposal(String),
    SetWhy(String),
    // The two ways from the review to the case.
    Accept(String),
    AcceptChain(Vec<String>),
}

fn sample() -> Vec<u8> {
    let path = format!(
        "{}/../../testdata/sacm/prechecks.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"))
}

fn opened(bytes: &[u8]) -> Core {
    let mut core = Core::without_fonts(Style::default(), "en");
    assert!(
        matches!(core.open(bytes), OpenResult::Opened { .. }),
        "setup"
    );
    core
}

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

/// The case as Save would write it.
fn case(core: &mut Core) -> String {
    match core.write() {
        WriteResult::Written { xmi, .. } => xmi,
        WriteResult::Refused { code } => panic!("the case is not written: {code}"),
    }
}

/// The review as the page is given it, without its revision.
fn review(core: &Core) -> serde_json::Value {
    let mut review = serde_json::to_value(core.review()).unwrap_or_default();
    if let Some(review) = review.as_object_mut() {
        review.remove("revision");
    }
    review
}

/// What is kept of a review: not which proposal is open, nor what is of this
/// session alone: the revision an accept made, why a proposal is held, and
/// which ids it was given anew since it was filed.
fn kept(core: &Core) -> serde_json::Value {
    let mut review = review(core);
    if let Some(review) = review.as_object_mut() {
        review.remove("open");
    }
    for proposal in review["proposals"].as_array_mut().into_iter().flatten() {
        if let Some(status) = proposal["status"].as_object_mut() {
            status.remove("revision");
        }
        // An accepted one's comes of its revision, which is not kept (PP12).
        let accepted = proposal["status"]["status"] == "accepted";
        if let Some(proposal) = proposal.as_object_mut() {
            if accepted {
                proposal.remove("reopens");
            }
            proposal.remove("held");
            proposal.remove("renamed");
        }
    }
    review
}

fn applied(result: &EditResult) -> Option<bool> {
    match result {
        EditResult::Refused { .. } => None,
        EditResult::Unchanged => Some(false),
        _ => Some(true),
    }
}

fn reviewed(result: &ReviewResult) -> Option<bool> {
    matches!(result, ReviewResult::Done { .. }).then_some(true)
}

/// Does `action`: `None` when it was refused.
fn done(core: &mut Core, action: &Action) -> Option<bool> {
    let revision = core.revision();
    let guideline = ["CL.1".to_owned()];
    match action {
        Action::Add(parent, kind) => applied(&core.add(Some(parent), *kind, revision)),
        Action::SetStatement(node, text) => {
            applied(&core.set_text(node, TextField::Statement, text))
        }
        Action::Remove(node) => applied(&core.remove(node, revision)),
        Action::Undo => applied(&core.undo()),
        Action::Redo => applied(&core.redo()),
        Action::File(node) => {
            reviewed(&core.file_finding(node, &guideline, "Vague.", None, Some("Ana"), AT))
        }
        Action::AgentPropose(node, after) => {
            let state = match core.answer(Request::CaseOverview, context()) {
                Ok(Answer::Overview(overview)) => overview.of.state,
                other => panic!("{other:?}"),
            };
            let command = serde_json::json!({
                "command": "setText", "element": node, "field": "Statement",
                "text": "Proposed by an agent.", "language": "en"
            });
            let command = command.as_object().cloned().unwrap_or_default();
            core.answer(
                Request::Propose(af_agent::ProposeRequest {
                    commands: vec![af_agent::ProposedCommand(command)],
                    answers: None,
                    state,
                    preview: Some(false),
                    reviewer: None,
                    after: after.clone(),
                    new_pattern: None,
                    why: Some("It is clearer.".to_owned()),
                }),
                context(),
            )
            .is_ok()
            .then_some(true)
        }
        Action::EditFinding(id) => {
            reviewed(&core.edit_finding(id, None, &guideline, "Still vague.", Some("Say how."), AT))
        }
        Action::Resolve(id) => {
            reviewed(&core.resolve_finding(id, None, Some("Bo"), Some("Fixed."), AT))
        }
        Action::Reopen(id) => reviewed(&core.reopen_finding(id)),
        Action::Confirm(id) => reviewed(&core.confirm_finding(id, None)),
        Action::ConfirmGone(id) => {
            let shown = core.review().and_then(|review| {
                let finding = review
                    .findings
                    .into_iter()
                    .find(|finding| finding.id == *id)?;
                Some(FindingShown {
                    node: finding.node.id,
                    guidelines: finding.guidelines,
                    problem: finding.problem,
                    repair: finding.repair,
                    doubt: finding.doubt,
                    resolved: None,
                    no_longer_applies: finding.no_longer_applies.map(|said| WordShown {
                        at: said.at,
                        by: said.by,
                        client: said.client,
                        reason: said.reason,
                    }),
                })
            });
            shown
                .is_some_and(|shown| {
                    reviewed(&core.confirm_no_longer(id, &shown, Some("Bo"), AT)).is_some()
                })
                .then_some(true)
        }
        Action::TakeBack(id) => reviewed(&core.take_back_finding(id)),
        Action::RemoveFinding(id) => reviewed(&core.remove_finding(id)),
        Action::MarkNothing(node) => {
            reviewed(&core.mark_nothing_found(node, Some("wording"), Some("Ana"), AT))
        }
        Action::RemoveMark(node) => reviewed(&core.remove_mark(node, Some("wording"))),
        Action::Ask(node) => {
            reviewed(&core.ask_review(ReviewScope::Element, vec![node.clone()], Some("Ana"), AT))
        }
        Action::WithdrawRequest(id) => reviewed(&core.withdraw_review_request(id, AT)),
        Action::Start(answers) => {
            applied(&core.start_proposal(answers.as_deref(), Some("Ana"), AT))
        }
        Action::Open(id) => applied(&core.open_proposal(id)),
        Action::Close => applied(&core.close_proposal(AT)),
        Action::Reject(id) => reviewed(&core.reject_proposal(id, Some("Bo"), None, AT)),
        Action::ReopenProposal(id) => reviewed(&core.reopen_proposal(id)),
        Action::Remake(id) => reviewed(&core.remake_proposal(id, AT)),
        Action::RemoveProposal(id) => applied(&core.remove_proposal(id, AT)),
        Action::SetWhy(id) => reviewed(&core.set_proposal_why(id, Some("Because."))),
        Action::Accept(id) => applied(&core.accept_proposal(id, Some("Accepted."), Some("Bo"), AT)),
        Action::AcceptChain(ids) => {
            let notes = vec![Some("Accepted.".to_owned()); ids.len()];
            applied(&core.accept_chain(ids, &notes, Some("Bo"), AT))
        }
    }
}

/// An action on what the core holds now, by `choices`.
fn action(core: &Core, choices: &mut Choices) -> Action {
    let nodes: Vec<String> = core
        .outline()
        .map(|outline| outline.rows.into_iter().map(|row| row.id).collect())
        .unwrap_or_default();
    let held = core.review();
    let proposals: Vec<String> = held
        .iter()
        .flat_map(|review| &review.proposals)
        .map(|proposal| proposal.id.clone())
        .collect();
    let findings = held.as_ref().map_or(0, |review| review.findings.len());
    let requests = held.as_ref().map_or(0, |review| review.requests.len());
    let mut of = |list: &[String]| match list.len() {
        0 => "not-there".to_owned(),
        count if choices.below(12) > 0 => list[choices.below(count)].clone(),
        _ => "not-there".to_owned(),
    };
    let (node, proposal, latest) = (
        of(&nodes),
        of(&proposals),
        proposals.last().cloned().unwrap_or_default(),
    );
    let finding = format!("F{}", choices.below(findings + 1) + 1);
    let request = format!("R{}", choices.below(requests + 1) + 1);
    let kind = [
        ElementKind::Goal,
        ElementKind::Strategy,
        ElementKind::Solution,
        ElementKind::Context,
    ][choices.below(4)];
    let text = ["The brake holds.", "", "The brake fades."][choices.below(3)];
    match choices.below(44) {
        0..=2 => Action::Add(node, kind),
        3..=5 => Action::SetStatement(node, text),
        6 => Action::Remove(node),
        7 | 8 => Action::Undo,
        9 => Action::Redo,
        10 | 11 => Action::File(node),
        12 | 13 => Action::AgentPropose(node, None),
        14 => Action::AgentPropose(node, Some(latest)),
        15 => Action::EditFinding(finding),
        16 => Action::Resolve(finding),
        17 => Action::Reopen(
            held.iter()
                .flat_map(|review| &review.findings)
                .find(|finding| matches!(finding.status, FindingStatus::Resolved { .. }))
                .map_or(finding, |resolved| resolved.id.clone()),
        ),
        18 => Action::Confirm(finding),
        42 => Action::ConfirmGone(finding),
        43 => Action::TakeBack(core.history().takes_back.unwrap_or(finding)),
        19 => Action::RemoveFinding(finding),
        20 | 39 => Action::MarkNothing(node),
        21 => Action::RemoveMark(
            held.iter()
                .flat_map(|review| &review.marks)
                .next()
                .map_or(node, |mark| mark.node.id.clone()),
        ),
        22 => Action::Ask(node),
        23 => Action::WithdrawRequest(request),
        24 => Action::Start((choices.below(2) == 0).then_some(finding)),
        25 | 26 => Action::Open(proposal),
        27 | 28 => Action::Close,
        29 => Action::Reject(proposal),
        40 | 41 => Action::ReopenProposal(
            held.iter()
                .flat_map(|review| &review.proposals)
                .find(|held| held.reopens)
                .map_or(proposal, |held| held.id.clone()),
        ),
        30 | 31 => Action::Remake(proposal),
        32 => Action::RemoveProposal(proposal),
        // A person's, where there is one: an agent's why is its own.
        33 | 34 => Action::SetWhy(
            held.iter()
                .flat_map(|review| &review.proposals)
                .find(|held| {
                    held.client.is_none()
                        && matches!(held.status, af_api::contract::ProposalStatus::Open)
                })
                .map_or(proposal, |held| held.id.clone()),
        ),
        35 | 36 => Action::AcceptChain(
            held.iter()
                .flat_map(|review| &review.proposals)
                .find(|held| held.id == proposal)
                .map(|held| held.chain.clone())
                .unwrap_or_default(),
        ),
        _ => Action::Accept(proposal),
    }
}

/// Does `action`: whether it was done, or the property it broke.
fn step(core: &mut Core, action: &Action) -> Result<bool, String> {
    let (was, held, revision) = (case(core), review(core), core.revision());
    let open = core.proposing().is_some();
    let result = done(core, action);
    let now = case(core);
    let edits = matches!(
        action,
        Action::Add(..)
            | Action::SetStatement(..)
            | Action::Remove(..)
            | Action::Undo
            | Action::Redo
    ) && !open;
    let accepts = matches!(action, Action::Accept(_) | Action::AcceptChain(_));
    if now != was && !edits && !accepts {
        return Err(format!("C1: {action:?} changed the case (open: {open})"));
    }
    if result.is_none() {
        if now != was {
            return Err(format!("C2: {action:?}, refused, changed the case"));
        }
        if review(core) != held {
            return Err(format!(
                "C2: {action:?}, refused, changed the review:\n{held}\n{}",
                review(core)
            ));
        }
    }
    if core.revision() < revision {
        return Err(format!(
            "C4: {action:?}: revision {revision}, then {}",
            core.revision()
        ));
    }
    if accepts && result.is_some() {
        let _ = core.undo();
        if case(core) != was {
            return Err("C3: Undo gives another case than the one accepted on".to_owned());
        }
        let _ = core.redo();
        if case(core) != now {
            return Err("C3: Redo gives another case than the accept made".to_owned());
        }
    }
    Ok(result == Some(true))
}

/// C5 and C6, of the case and the review a sequence left.
fn whole(core: &mut Core, start: &[u8]) -> Result<(), String> {
    if core.proposing().is_some() {
        let _ = core.close_proposal(AT);
    }
    let (now, held) = (case(core), kept(core));
    let json = match core.write_review("prechecks.sacm.xmi", AT) {
        ReviewWrite::Written { json, .. } => json,
        ReviewWrite::Refused { code } => return Err(format!("C5: the report is refused: {code}")),
    };
    let mut again = opened(now.as_bytes());
    let read = again.open_review(json.as_bytes(), AT);
    if !matches!(read, ReviewOpened::Opened { .. }) {
        return Err(format!("C5: the report is not read: {read:?}"));
    }
    if kept(&again) != held {
        return Err(format!("C5: another review:\n{held}\n{}", kept(&again)));
    }
    let copy = match core.recovery_copy("prechecks.sacm.xmi", AT) {
        RecoveryCopy::Keep { copy, .. } => copy,
        // Everything is as saved.
        RecoveryCopy::Remove { .. } => return Ok(()),
        RecoveryCopy::Refused { code } => return Err(format!("C6: the copy is refused: {code}")),
    };
    let mut again = opened(start);
    let restored = again.restore(copy.as_bytes());
    if matches!(restored, EditResult::Refused { .. }) {
        return Err(format!("C6: the copy is not restored: {restored:?}"));
    }
    if case(&mut again) != now {
        return Err("C6: another case is restored".to_owned());
    }
    if kept(&again) != held {
        return Err(format!("C6: another review:\n{held}\n{}", kept(&again)));
    }
    Ok(())
}

fn run(start: &[u8], actions: &[Action]) -> Result<(), String> {
    let mut core = opened(start);
    for action in actions {
        step(&mut core, action)?;
    }
    whole(&mut core, start)
}

/// The actions of `seed`, those done, and what they broke.
fn sequence(seed: u64, start: &[u8]) -> (Vec<Action>, Vec<Action>, Result<(), String>) {
    let mut choices = Choices(seed);
    let mut core = opened(start);
    let (mut actions, mut made) = (Vec::new(), Vec::new());
    while actions.len() < ACTIONS {
        let action = action(&core, &mut choices);
        actions.push(action.clone());
        match step(&mut core, &action) {
            Ok(true) => made.push(action),
            Ok(false) => {}
            Err(broken) => return (actions, made, Err(broken)),
        }
    }
    let result = whole(&mut core, start);
    (actions, made, result)
}

/// `actions` without each that is not needed to break what `broken` names.
fn cut_down(start: &[u8], mut actions: Vec<Action>, broken: &str) -> Vec<Action> {
    let property = broken.split(':').next().unwrap_or_default();
    let mut at = actions.len();
    while at > 0 {
        at -= 1;
        let mut fewer = actions.clone();
        fewer.remove(at);
        if run(start, &fewer).is_err_and(|broken| broken.starts_with(property)) {
            actions = fewer;
        }
    }
    actions
}

fn seeds() -> std::ops::Range<u64> {
    let Ok(asked) = std::env::var("AF_PROPERTY_SEEDS") else {
        return SEEDS;
    };
    let number = |text: &str| {
        text.parse::<u64>()
            .unwrap_or_else(|_| panic!("AF_PROPERTY_SEEDS: {asked}: a number, or two as 0..500"))
    };
    match asked.split_once("..") {
        Some((from, to)) => number(from)..number(to),
        None => number(&asked)..number(&asked) + 1,
    }
}

#[test]
fn every_sequence_of_actions_keeps_the_case_and_the_review_apart() {
    let start = sample();
    let mut broken = Vec::new();
    let (mut tried, mut kinds) = (0, std::collections::BTreeMap::<String, usize>::new());
    for seed in seeds() {
        let (actions, made, result) = sequence(seed, &start);
        tried += actions.len();
        for action in &made {
            let name = format!("{action:?}");
            let name = name.split('(').next().unwrap_or_default().to_owned();
            *kinds.entry(name).or_insert(0) += 1;
        }
        if let Err(what) = result {
            let actions = cut_down(&start, actions, &what);
            let what = run(&start, &actions).err().unwrap_or(what);
            broken.push(format!("seed {seed}: {what}\n{actions:#?}"));
        }
    }
    let made: usize = kinds.values().sum();
    println!("{made} of {tried} actions done, by kind: {kinds:?}");
    assert!(broken.is_empty(), "{}", broken.join("\n\n"));
    // Every kind of action is done by some sequence, so none of what is
    // said above is said of nothing.
    if seeds() == SEEDS {
        assert_eq!(kinds.len(), 26, "{kinds:?}");
    }
    assert!(made < tried, "none refused");
}

/// Sequences that broke a property once, cut down, each with its issue.
#[test]
fn what_broke_once_holds() {
    // #1536: P1 removes the solution P2 names, and its context was given
    // the solution's id once the review was opened again.
    let solution = || "artifact_reference_1".to_owned();
    let id_given_again = [
        Action::Add("G1".to_owned(), ElementKind::Solution),
        Action::Start(None),
        Action::AgentPropose(solution(), Some("P1".to_owned())),
        Action::Remove(solution()),
        Action::Add("G1".to_owned(), ElementKind::Context),
    ];
    assert_eq!(run(&sample(), &id_given_again), Ok(()));
}
