//! The review: its findings, marks, packets and requests, and its proposals.

use crate::commands::telling_agents;
use crate::{Shared, lock};
use af_api::contract::{EditResult, OpenResult, SaveResult};

/// The open case's review: its findings with their states.
#[tauri::command]
pub(crate) fn review(state: Shared<'_>) -> Result<Option<af_api::contract::Review>, String> {
    Ok(lock(&state)?.core.review())
}

/// The next open proposal waiting made again on the case as it is, one a
/// call (RS6).
#[tauri::command]
pub(crate) fn rebase_next(state: Shared<'_>) -> Result<Option<af_api::contract::Rebasing>, String> {
    Ok(lock(&state)?.core.rebase_next())
}

/// The proposal `id` made again on the case as it is, if it waits, before
/// the others that do (RS6).
#[tauri::command]
pub(crate) fn settle_proposal(
    id: String,
    state: Shared<'_>,
) -> Result<Option<af_api::contract::Rebasing>, String> {
    Ok(lock(&state)?.core.settle_proposal(&id))
}

#[tauri::command]
pub(crate) fn file_finding(
    node: String,
    guidelines: Vec<String>,
    problem: String,
    repair: Option<String>,
    reviewer: Option<String>,
    at: f64,
    state: Shared<'_>,
) -> Result<af_api::contract::ReviewResult, String> {
    Ok(lock(&state)?.core.file_finding(
        &node,
        &guidelines,
        &problem,
        repair.as_deref(),
        reviewer.as_deref(),
        at,
    ))
}

#[tauri::command]
pub(crate) fn edit_finding(
    id: String,
    shown: af_api::contract::FindingShown,
    guidelines: Vec<String>,
    problem: String,
    repair: Option<String>,
    at: f64,
    state: Shared<'_>,
) -> Result<af_api::contract::ReviewResult, String> {
    Ok(lock(&state)?.core.edit_finding(
        &id,
        Some(&shown),
        &guidelines,
        &problem,
        repair.as_deref(),
        at,
    ))
}

#[tauri::command]
pub(crate) fn resolve_finding(
    id: String,
    shown: af_api::contract::FindingShown,
    by: Option<String>,
    note: Option<String>,
    at: f64,
    state: Shared<'_>,
) -> Result<af_api::contract::ReviewResult, String> {
    Ok(lock(&state)?
        .core
        .resolve_finding(&id, Some(&shown), by.as_deref(), note.as_deref(), at))
}

#[tauri::command]
pub(crate) fn reopen_finding(
    id: String,
    state: Shared<'_>,
) -> Result<af_api::contract::ReviewResult, String> {
    Ok(lock(&state)?.core.reopen_finding(&id))
}

#[tauri::command]
pub(crate) fn confirm_finding(
    id: String,
    shown: af_api::contract::FindingShown,
    state: Shared<'_>,
) -> Result<af_api::contract::ReviewResult, String> {
    Ok(lock(&state)?.core.confirm_finding(&id, &shown))
}

#[tauri::command]
pub(crate) fn confirm_no_longer(
    id: String,
    shown: af_api::contract::FindingShown,
    by: Option<String>,
    at: f64,
    state: Shared<'_>,
) -> Result<af_api::contract::ReviewResult, String> {
    Ok(lock(&state)?
        .core
        .confirm_no_longer(&id, &shown, by.as_deref(), at))
}

#[tauri::command]
pub(crate) fn confirm_together(
    each: Vec<af_api::contract::FindingRead>,
    by: Option<String>,
    at: f64,
    state: Shared<'_>,
) -> Result<af_api::contract::ReviewResult, String> {
    Ok(lock(&state)?
        .core
        .confirm_together(&each, by.as_deref(), at))
}

#[tauri::command]
pub(crate) fn take_back_finding(
    id: String,
    state: Shared<'_>,
) -> Result<af_api::contract::ReviewResult, String> {
    Ok(lock(&state)?.core.take_back_finding(&id))
}

#[tauri::command]
pub(crate) fn remove_finding(
    id: String,
    state: Shared<'_>,
) -> Result<af_api::contract::ReviewResult, String> {
    Ok(lock(&state)?.core.remove_finding(&id))
}

#[tauri::command]
pub(crate) fn packet(
    node: String,
    intent: Option<String>,
    state: Shared<'_>,
) -> Result<af_api::contract::PacketResult, String> {
    Ok(lock(&state)?.core.packet(&node, intent.as_deref()))
}

#[tauri::command]
pub(crate) fn mark_nothing_found(
    node: String,
    pass: Option<String>,
    by: Option<String>,
    at: f64,
    state: Shared<'_>,
) -> Result<af_api::contract::ReviewResult, String> {
    Ok(lock(&state)?
        .core
        .mark_nothing_found(&node, pass.as_deref(), by.as_deref(), at))
}

#[tauri::command]
pub(crate) fn remove_mark(
    node: String,
    pass: Option<String>,
    state: Shared<'_>,
) -> Result<af_api::contract::ReviewResult, String> {
    Ok(lock(&state)?.core.remove_mark(&node, pass.as_deref()))
}

#[tauri::command]
pub(crate) fn remove_assessment(
    node: String,
    guideline: String,
    state: Shared<'_>,
) -> Result<af_api::contract::ReviewResult, String> {
    Ok(lock(&state)?.core.remove_assessment(&node, &guideline))
}

#[tauri::command]
pub(crate) fn ask_review(
    scope: af_api::contract::ReviewScope,
    nodes: Vec<String>,
    by: Option<String>,
    at: f64,
    state: Shared<'_>,
) -> Result<af_api::contract::ReviewResult, String> {
    Ok(lock(&state)?
        .core
        .ask_review(scope, nodes, by.as_deref(), at))
}

#[tauri::command]
pub(crate) fn ask_challenge(
    scope: af_api::contract::ReviewScope,
    nodes: Vec<String>,
    by: Option<String>,
    at: f64,
    state: Shared<'_>,
) -> Result<af_api::contract::ReviewResult, String> {
    Ok(lock(&state)?
        .core
        .ask_challenge(scope, nodes, by.as_deref(), at))
}

#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub(crate) fn file_challenge(
    node: String,
    guidelines: Vec<String>,
    problem: String,
    repair: Option<String>,
    doubt: af_api::contract::Doubt,
    reviewer: Option<String>,
    at: f64,
    state: Shared<'_>,
) -> Result<af_api::contract::ReviewResult, String> {
    Ok(lock(&state)?.core.file_challenge(
        &node,
        &guidelines,
        &problem,
        repair.as_deref(),
        doubt,
        reviewer.as_deref(),
        at,
    ))
}

#[tauri::command]
pub(crate) fn resolve_challenge(
    id: String,
    shown: af_api::contract::FindingShown,
    ending: af_api::contract::ChallengeEnding,
    by: Option<String>,
    note: Option<String>,
    at: f64,
    state: Shared<'_>,
) -> Result<af_api::contract::ReviewResult, String> {
    Ok(lock(&state)?.core.resolve_challenge(
        &id,
        Some(&shown),
        ending,
        by.as_deref(),
        note.as_deref(),
        at,
    ))
}

#[tauri::command]
pub(crate) fn record_challenge(
    id: String,
    shown: af_api::contract::FindingShown,
    by: Option<String>,
    note: Option<String>,
    at: f64,
    revision: u32,
    state: Shared<'_>,
) -> Result<af_api::contract::RecordResult, String> {
    Ok(lock(&state)?.core.record_challenge(
        &id,
        Some(&shown),
        by.as_deref(),
        note.as_deref(),
        at,
        revision,
    ))
}

#[tauri::command]
pub(crate) fn record_refutation(
    id: String,
    shown: af_api::contract::FindingShown,
    by: Option<String>,
    note: Option<String>,
    at: f64,
    revision: u32,
    state: Shared<'_>,
) -> Result<af_api::contract::RecordResult, String> {
    Ok(lock(&state)?.core.record_refutation(
        &id,
        Some(&shown),
        by.as_deref(),
        note.as_deref(),
        at,
        revision,
    ))
}

#[tauri::command]
pub(crate) fn withdraw_review_request(
    id: String,
    at: f64,
    state: Shared<'_>,
) -> Result<af_api::contract::ReviewResult, String> {
    Ok(lock(&state)?.core.withdraw_review_request(&id, at))
}

#[tauri::command]
pub(crate) fn dismiss_review_request(
    id: String,
    at: f64,
    state: Shared<'_>,
) -> Result<af_api::contract::ReviewResult, String> {
    Ok(lock(&state)?.core.dismiss_review_request(&id, at))
}

#[tauri::command]
pub(crate) fn start_proposal(
    answers: Option<String>,
    by: Option<String>,
    at: f64,
    state: Shared<'_>,
) -> Result<EditResult, String> {
    Ok(lock(&state)?
        .core
        .start_proposal(answers.as_deref(), by.as_deref(), at))
}

#[tauri::command]
pub(crate) fn open_proposal(id: String, state: Shared<'_>) -> Result<EditResult, String> {
    Ok(lock(&state)?.core.open_proposal(&id))
}

#[tauri::command]
pub(crate) fn close_proposal(at: f64, state: Shared<'_>) -> Result<EditResult, String> {
    Ok(lock(&state)?.core.close_proposal(at))
}

#[tauri::command]
pub(crate) fn accept_proposal(
    id: String,
    resolve: Option<String>,
    findings: Vec<af_api::contract::FindingRead>,
    by: Option<String>,
    at: f64,
    state: Shared<'_>,
) -> Result<EditResult, String> {
    Ok(lock(&state)?
        .core
        .accept_chain_read(&[id], &[resolve], &findings, by.as_deref(), at))
}

#[tauri::command]
pub(crate) fn accept_chain(
    ids: Vec<String>,
    resolve: Vec<Option<String>>,
    findings: Vec<af_api::contract::FindingRead>,
    by: Option<String>,
    at: f64,
    state: Shared<'_>,
) -> Result<EditResult, String> {
    Ok(lock(&state)?
        .core
        .accept_chain_read(&ids, &resolve, &findings, by.as_deref(), at))
}

/// An accept followed by File ▸ Save (SG9 of the agent save plan): what
/// the accept made, and the save's outcome, `None` when the accept was not
/// applied and nothing was saved.
#[derive(serde::Serialize)]
pub(crate) struct AcceptedSaved {
    edit: EditResult,
    save: Option<SaveResult>,
}

/// Accepts the proposal `id`, then saves the case and its review with no
/// dialog, in one call (SG9 of the agent save plan): the page's setting
/// Save when I accept a proposal.
#[tauri::command]
pub(crate) fn accept_proposal_saving(
    id: String,
    resolve: Option<String>,
    findings: Vec<af_api::contract::FindingRead>,
    by: Option<String>,
    at: f64,
    state: Shared<'_>,
) -> Result<AcceptedSaved, String> {
    let mut desktop = lock(&state)?;
    let edit = desktop
        .core
        .accept_chain_read(&[id], &[resolve], &findings, by.as_deref(), at);
    let save = desktop.save_after_accept(&edit);
    Ok(AcceptedSaved { edit, save })
}

/// Accepts the chain `ids`, then saves as [`accept_proposal_saving`] does.
#[tauri::command]
pub(crate) fn accept_chain_saving(
    ids: Vec<String>,
    resolve: Vec<Option<String>>,
    findings: Vec<af_api::contract::FindingRead>,
    by: Option<String>,
    at: f64,
    state: Shared<'_>,
) -> Result<AcceptedSaved, String> {
    let mut desktop = lock(&state)?;
    let edit = desktop
        .core
        .accept_chain_read(&ids, &resolve, &findings, by.as_deref(), at);
    let save = desktop.save_after_accept(&edit);
    Ok(AcceptedSaved { edit, save })
}

/// Accepts a new pattern proposed (TP18 b; T8): the case unchanged.
#[tauri::command]
pub(crate) fn accept_pattern_proposal(
    id: String,
    resolve: Option<String>,
    findings: Vec<af_api::contract::FindingRead>,
    by: Option<String>,
    at: f64,
    state: Shared<'_>,
) -> Result<af_api::contract::ReviewResult, String> {
    Ok(lock(&state)?.core.accept_pattern_proposal(
        &id,
        resolve.as_deref(),
        &findings,
        by.as_deref(),
        at,
    ))
}

/// Opens the new pattern an accepted proposal holds, with no file yet,
/// named `name` (TP18 b; T8).
#[tauri::command]
pub(crate) fn open_proposed_pattern(
    app: tauri::AppHandle,
    name: String,
    id: String,
    state: Shared<'_>,
) -> Result<OpenResult, String> {
    telling_agents(&app, &state, |desktop| {
        desktop.open_proposed_pattern(name, &id)
    })
}

#[tauri::command]
pub(crate) fn reject_proposal(
    id: String,
    by: Option<String>,
    note: Option<String>,
    at: f64,
    state: Shared<'_>,
) -> Result<af_api::contract::ReviewResult, String> {
    Ok(lock(&state)?
        .core
        .reject_proposal(&id, by.as_deref(), note.as_deref(), at))
}

#[tauri::command]
pub(crate) fn set_proposal_why(
    id: String,
    why: Option<String>,
    state: Shared<'_>,
) -> Result<af_api::contract::ReviewResult, String> {
    Ok(lock(&state)?.core.set_proposal_why(&id, why.as_deref()))
}

#[tauri::command]
pub(crate) fn reopen_proposal(
    id: String,
    state: Shared<'_>,
) -> Result<af_api::contract::ReviewResult, String> {
    Ok(lock(&state)?.core.reopen_proposal(&id))
}

#[tauri::command]
pub(crate) fn remake_proposal(
    id: String,
    at: f64,
    state: Shared<'_>,
) -> Result<af_api::contract::ReviewResult, String> {
    Ok(lock(&state)?.core.remake_proposal(&id, at))
}

#[tauri::command]
pub(crate) fn remove_proposal(
    id: String,
    at: f64,
    state: Shared<'_>,
) -> Result<EditResult, String> {
    Ok(lock(&state)?.core.remove_proposal(&id, at))
}

#[tauri::command]
pub(crate) fn proposing(state: Shared<'_>) -> Result<Option<af_api::contract::Proposing>, String> {
    Ok(lock(&state)?.core.proposing())
}
