//! The review: findings, packets, requests, challenges and proposals.

use crate::{WasmCore, json, word};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
impl WasmCore {
    /// `Review` as JSON: the open case's findings with their states; `None`
    /// when nothing is open.
    pub fn review(&self) -> Result<Option<String>, JsError> {
        self.core.review().map(|review| json(&review)).transpose()
    }

    /// `Rebasing` as JSON: the next open proposal waiting made again on the
    /// case as it is, one a call (RS6); `None` when nothing is open.
    #[wasm_bindgen(js_name = rebaseNext)]
    pub fn rebase_next(&mut self) -> Result<Option<String>, JsError> {
        self.core
            .rebase_next()
            .map(|rebasing| json(&rebasing))
            .transpose()
    }

    /// `Rebasing` as JSON: proposal `id` made again on the case as it is, if
    /// it waits, before the others that do (RS6); `None` when nothing is
    /// open.
    #[wasm_bindgen(js_name = settleProposal)]
    pub fn settle_proposal(&mut self, id: &str) -> Result<Option<String>, JsError> {
        self.core
            .settle_proposal(id)
            .map(|rebasing| json(&rebasing))
            .transpose()
    }

    /// Files a finding on `node`, citing `guidelines`; `at` is milliseconds
    /// since 1970. `ReviewResult` as JSON.
    #[wasm_bindgen(js_name = fileFinding)]
    pub fn file_finding(
        &mut self,
        node: &str,
        guidelines: Vec<String>,
        problem: &str,
        repair: Option<String>,
        reviewer: Option<String>,
        at: f64,
    ) -> Result<String, JsError> {
        json(&self.core.file_finding(
            node,
            &guidelines,
            problem,
            repair.as_deref(),
            reviewer.as_deref(),
            at,
        ))
    }

    /// Changes what the finding `id` says, which said `shown`, a
    /// `FindingShown` as JSON. `ReviewResult` as JSON.
    #[wasm_bindgen(js_name = editFinding)]
    pub fn edit_finding(
        &mut self,
        id: &str,
        shown: &str,
        guidelines: Vec<String>,
        problem: &str,
        repair: Option<String>,
        at: f64,
    ) -> Result<String, JsError> {
        let shown = shown_of(shown)?;
        json(&self.core.edit_finding(
            id,
            Some(&shown),
            &guidelines,
            problem,
            repair.as_deref(),
            at,
        ))
    }

    /// Resolves the finding `id`, which said `shown`, a `FindingShown` as
    /// JSON. `ReviewResult` as JSON.
    #[wasm_bindgen(js_name = resolveFinding)]
    pub fn resolve_finding(
        &mut self,
        id: &str,
        shown: &str,
        by: Option<String>,
        note: Option<String>,
        at: f64,
    ) -> Result<String, JsError> {
        let shown = shown_of(shown)?;
        json(
            &self
                .core
                .resolve_finding(id, Some(&shown), by.as_deref(), note.as_deref(), at),
        )
    }

    /// Opens the finding `id` again. `ReviewResult` as JSON.
    #[wasm_bindgen(js_name = reopenFinding)]
    pub fn reopen_finding(&mut self, id: &str) -> Result<String, JsError> {
        json(&self.core.reopen_finding(id))
    }

    /// The finding `id`, which said `shown`, a `FindingShown` as JSON, still
    /// applies to its node as it is. `ReviewResult` as JSON.
    #[wasm_bindgen(js_name = confirmFinding)]
    pub fn confirm_finding(&mut self, id: &str, shown: &str) -> Result<String, JsError> {
        let shown = shown_of(shown)?;
        json(&self.core.confirm_finding(id, &shown))
    }

    /// The finding `id`, which said `shown`, a `FindingShown` as JSON, no
    /// longer applies, as the agent's word shown says (#1929).
    /// `ReviewResult` as JSON.
    #[wasm_bindgen(js_name = confirmNoLonger)]
    pub fn confirm_no_longer(
        &mut self,
        id: &str,
        shown: &str,
        by: Option<String>,
        at: f64,
    ) -> Result<String, JsError> {
        let shown = shown_of(shown)?;
        json(&self.core.confirm_no_longer(id, &shown, by.as_deref(), at))
    }

    /// The findings `each`, `FindingRead`s as JSON, no longer apply, as
    /// the agent's words shown say, all confirmed in one step (#1929).
    /// `ReviewResult` as JSON.
    #[wasm_bindgen(js_name = confirmTogether)]
    pub fn confirm_together(
        &mut self,
        each: &str,
        by: Option<String>,
        at: f64,
    ) -> Result<String, JsError> {
        let each = findings_read(each)?;
        json(&self.core.confirm_together(&each, by.as_deref(), at))
    }

    /// Takes back the last decision on the finding `id` (#1929).
    /// `ReviewResult` as JSON.
    #[wasm_bindgen(js_name = takeBackFinding)]
    pub fn take_back_finding(&mut self, id: &str) -> Result<String, JsError> {
        json(&self.core.take_back_finding(id))
    }

    /// Removes the finding `id`. `ReviewResult` as JSON.
    #[wasm_bindgen(js_name = removeFinding)]
    pub fn remove_finding(&mut self, id: &str) -> Result<String, JsError> {
        json(&self.core.remove_finding(id))
    }

    /// The review packet of `node`, with the user's `intent` (PK1).
    /// `PacketResult` as JSON.
    pub fn packet(&mut self, node: &str, intent: Option<String>) -> Result<String, JsError> {
        json(&self.core.packet(node, intent.as_deref()))
    }

    /// Marks `pass` of `node` as having found nothing (PK7). `ReviewResult`
    /// as JSON.
    #[wasm_bindgen(js_name = markNothingFound)]
    pub fn mark_nothing_found(
        &mut self,
        node: &str,
        pass: Option<String>,
        by: Option<String>,
        at: f64,
    ) -> Result<String, JsError> {
        json(
            &self
                .core
                .mark_nothing_found(node, pass.as_deref(), by.as_deref(), at),
        )
    }

    /// Removes the mark of `pass` of `node` (PK7). `ReviewResult` as JSON.
    #[wasm_bindgen(js_name = removeMark)]
    pub fn remove_mark(&mut self, node: &str, pass: Option<String>) -> Result<String, JsError> {
        json(&self.core.remove_mark(node, pass.as_deref()))
    }

    /// Removes the assessment of `guideline` on `node` (D3). `ReviewResult`
    /// as JSON.
    #[wasm_bindgen(js_name = removeAssessment)]
    pub fn remove_assessment(&mut self, node: &str, guideline: &str) -> Result<String, JsError> {
        json(&self.core.remove_assessment(node, guideline))
    }

    /// Decides on the report `artifact` for the change file held (#1489):
    /// `stillValid`, with its reason, or `needsUpdate`, on the
    /// `question` its `ChangeReport` was shown with. `ReviewResult`
    /// as JSON.
    #[wasm_bindgen(js_name = decideChange)]
    pub fn decide_change(
        &mut self,
        artifact: &str,
        question: &str,
        verdict: &str,
        reason: Option<String>,
        by: Option<String>,
        at: f64,
    ) -> Result<String, JsError> {
        let verdict = word(verdict)?;
        json(&self.core.decide_change(
            artifact,
            question,
            verdict,
            reason.as_deref(),
            by.as_deref(),
            at,
        ))
    }

    /// Decides on the report `artifact` as the suggestion made at `made`
    /// says. `ReviewResult` as JSON.
    #[wasm_bindgen(js_name = acceptSuggestion)]
    pub fn accept_suggestion(
        &mut self,
        artifact: &str,
        question: &str,
        made: f64,
        by: Option<String>,
        at: f64,
    ) -> Result<String, JsError> {
        json(
            &self
                .core
                .accept_suggestion(artifact, question, made, by.as_deref(), at),
        )
    }

    /// Takes away the suggestion made at `made` on the report `artifact`.
    /// `ReviewResult` as JSON.
    #[wasm_bindgen(js_name = dismissSuggestion)]
    pub fn dismiss_suggestion(
        &mut self,
        artifact: &str,
        question: &str,
        made: f64,
    ) -> Result<String, JsError> {
        json(&self.core.dismiss_suggestion(artifact, question, made))
    }

    /// Takes back what was decided of the report `artifact` for the change
    /// file held. `ReviewResult` as JSON.
    #[wasm_bindgen(js_name = undecideChange)]
    pub fn undecide_change(&mut self, artifact: &str, question: &str) -> Result<String, JsError> {
        json(&self.core.undecide_change(artifact, question))
    }

    /// Asks the user's own agent to review `nodes` (DL16): a review
    /// request of `scope`, `element`, `branch` or `case`. `ReviewResult`
    /// as JSON.
    #[wasm_bindgen(js_name = askReview)]
    pub fn ask_review(
        &mut self,
        scope: &str,
        nodes: Vec<String>,
        by: Option<String>,
        at: f64,
    ) -> Result<String, JsError> {
        let scope = serde_json::from_value(serde_json::Value::String(scope.to_owned()))
            .map_err(|error| JsError::new(&error.to_string()))?;
        json(&self.core.ask_review(scope, nodes, by.as_deref(), at))
    }

    /// Asks the user's own agent to challenge `nodes` (CR3 of the challenge
    /// round), as `askReview` asks for a review. `ReviewResult` as JSON.
    #[wasm_bindgen(js_name = askChallenge)]
    pub fn ask_challenge(
        &mut self,
        scope: &str,
        nodes: Vec<String>,
        by: Option<String>,
        at: f64,
    ) -> Result<String, JsError> {
        let scope = word(scope)?;
        json(&self.core.ask_challenge(scope, nodes, by.as_deref(), at))
    }

    /// Files a challenge on `node`: a finding with its kind of doubt,
    /// `rebutting`, `undercutting` or `undermining` (CR4). `ReviewResult`
    /// as JSON.
    #[wasm_bindgen(js_name = fileChallenge)]
    #[allow(clippy::too_many_arguments)]
    pub fn file_challenge(
        &mut self,
        node: &str,
        guidelines: Vec<String>,
        problem: &str,
        repair: Option<String>,
        doubt: &str,
        reviewer: Option<String>,
        at: f64,
    ) -> Result<String, JsError> {
        let doubt = word(doubt)?;
        json(&self.core.file_challenge(
            node,
            &guidelines,
            problem,
            repair.as_deref(),
            doubt,
            reviewer.as_deref(),
            at,
        ))
    }

    /// Resolves the challenge `id` as `fixed` or `refuted` (CR7).
    /// `ReviewResult` as JSON.
    #[wasm_bindgen(js_name = resolveChallenge)]
    pub fn resolve_challenge(
        &mut self,
        id: &str,
        shown: &str,
        ending: &str,
        by: Option<String>,
        note: Option<String>,
        at: f64,
    ) -> Result<String, JsError> {
        let shown = shown_of(shown)?;
        let ending = word(ending)?;
        json(&self.core.resolve_challenge(
            id,
            Some(&shown),
            ending,
            by.as_deref(),
            note.as_deref(),
            at,
        ))
    }

    /// Records the challenge `id` in the case as a counter goal, one undo
    /// step (CR7), from the case of `revision`. `RecordResult` as JSON.
    #[wasm_bindgen(js_name = recordChallenge)]
    pub fn record_challenge(
        &mut self,
        id: &str,
        shown: &str,
        by: Option<String>,
        note: Option<String>,
        at: f64,
        revision: u32,
    ) -> Result<String, JsError> {
        let shown = shown_of(shown)?;
        json(&self.core.record_challenge(
            id,
            Some(&shown),
            by.as_deref(),
            note.as_deref(),
            at,
            revision,
        ))
    }

    /// Refutes the challenge `id` with `note` and records it in the case,
    /// one undo step (CR8): its counter goal, a counter goal stating the
    /// note that challenges its line, and that line marked defeated, from
    /// the case of `revision`. `RecordResult` as JSON.
    #[wasm_bindgen(js_name = recordRefutation)]
    pub fn record_refutation(
        &mut self,
        id: &str,
        shown: &str,
        by: Option<String>,
        note: Option<String>,
        at: f64,
        revision: u32,
    ) -> Result<String, JsError> {
        let shown = shown_of(shown)?;
        json(&self.core.record_refutation(
            id,
            Some(&shown),
            by.as_deref(),
            note.as_deref(),
            at,
            revision,
        ))
    }

    /// Withdraws the active review request `id` (DL16). `ReviewResult` as
    /// JSON.
    #[wasm_bindgen(js_name = withdrawReviewRequest)]
    pub fn withdraw_review_request(&mut self, id: &str, at: f64) -> Result<String, JsError> {
        json(&self.core.withdraw_review_request(id, at))
    }

    /// Dismisses the active review request `id`, every node checked
    /// (DL16). `ReviewResult` as JSON.
    #[wasm_bindgen(js_name = dismissReviewRequest)]
    pub fn dismiss_review_request(&mut self, id: &str, at: f64) -> Result<String, JsError> {
        json(&self.core.dismiss_review_request(id, at))
    }

    /// Starts a proposal and shows it (PP3). `EditResult` as JSON.
    #[wasm_bindgen(js_name = startProposal)]
    pub fn start_proposal(
        &mut self,
        answers: Option<String>,
        by: Option<String>,
        at: f64,
    ) -> Result<String, JsError> {
        json(
            &self
                .core
                .start_proposal(answers.as_deref(), by.as_deref(), at),
        )
    }

    /// Opens the proposal `id` and shows it. `EditResult` as JSON.
    #[wasm_bindgen(js_name = openProposal)]
    pub fn open_proposal(&mut self, id: &str) -> Result<String, JsError> {
        json(&self.core.open_proposal(id))
    }

    /// Closes the proposal open and shows the case. `EditResult` as JSON.
    #[wasm_bindgen(js_name = closeProposal)]
    pub fn close_proposal(&mut self, at: f64) -> Result<String, JsError> {
        json(&self.core.close_proposal(at))
    }

    /// Accepts the proposal `id` as one undo step (PP5), resolving those of
    /// the findings it answers in `findings`, `FindingRead`s as JSON.
    /// `EditResult` as JSON.
    #[wasm_bindgen(js_name = acceptProposal)]
    pub fn accept_proposal(
        &mut self,
        id: &str,
        resolve: Option<String>,
        findings: &str,
        by: Option<String>,
        at: f64,
    ) -> Result<String, JsError> {
        json(&self.core.accept_chain_read(
            &[id.to_owned()],
            &[resolve],
            &findings_read(findings)?,
            by.as_deref(),
            at,
        ))
    }

    /// Accepts the chain `ids` as one undo step (AU4), each finding answered
    /// resolved with its note in `resolve` (a JSON array of strings or
    /// nulls, in the same order), of those in `findings`. `EditResult` as
    /// JSON.
    #[wasm_bindgen(js_name = acceptChain)]
    pub fn accept_chain(
        &mut self,
        ids: Vec<String>,
        resolve: &str,
        findings: &str,
        by: Option<String>,
        at: f64,
    ) -> Result<String, JsError> {
        let resolve: Vec<Option<String>> = serde_json::from_str(resolve)?;
        json(&self.core.accept_chain_read(
            &ids,
            &resolve,
            &findings_read(findings)?,
            by.as_deref(),
            at,
        ))
    }

    /// Accepts a new pattern proposed (TP18 b; T8): `ReviewResult` as JSON.
    #[wasm_bindgen(js_name = acceptPatternProposal)]
    pub fn accept_pattern_proposal(
        &mut self,
        id: &str,
        resolve: Option<String>,
        findings: &str,
        by: Option<String>,
        at: f64,
    ) -> Result<String, JsError> {
        json(&self.core.accept_pattern_proposal(
            id,
            resolve.as_deref(),
            &findings_read(findings)?,
            by.as_deref(),
            at,
        ))
    }

    /// Opens the new pattern an accepted proposal holds, in place of the
    /// case (TP18 b; T8): `OpenResult` as JSON.
    #[wasm_bindgen(js_name = openProposedPattern)]
    pub fn open_proposed_pattern(&mut self, id: &str) -> Result<String, JsError> {
        // Refused with the case left open, which has not changed.
        if self.core.accepted_pattern(id).is_some() {
            self.case_changed();
        }
        json(&self.core.open_proposed_pattern(id))
    }

    /// Rejects the proposal `id`. `ReviewResult` as JSON.
    #[wasm_bindgen(js_name = rejectProposal)]
    pub fn reject_proposal(
        &mut self,
        id: &str,
        by: Option<String>,
        note: Option<String>,
        at: f64,
    ) -> Result<String, JsError> {
        json(
            &self
                .core
                .reject_proposal(id, by.as_deref(), note.as_deref(), at),
        )
    }

    /// Sets why the proposal `id` is proposed (AU8); empty clears it.
    /// `ReviewResult` as JSON.
    #[wasm_bindgen(js_name = setProposalWhy)]
    pub fn set_proposal_why(&mut self, id: &str, why: Option<String>) -> Result<String, JsError> {
        json(&self.core.set_proposal_why(id, why.as_deref()))
    }

    /// Opens the decided proposal `id` again (#1655). `ReviewResult` as JSON.
    #[wasm_bindgen(js_name = reopenProposal)]
    pub fn reopen_proposal(&mut self, id: &str) -> Result<String, JsError> {
        json(&self.core.reopen_proposal(id))
    }

    /// Makes the proposal `id` again on the case as it is (PP7).
    /// `ReviewResult` as JSON.
    #[wasm_bindgen(js_name = remakeProposal)]
    pub fn remake_proposal(&mut self, id: &str, at: f64) -> Result<String, JsError> {
        json(&self.core.remake_proposal(id, at))
    }

    /// Removes the proposal `id`. `EditResult` as JSON.
    #[wasm_bindgen(js_name = removeProposal)]
    pub fn remove_proposal(&mut self, id: &str, at: f64) -> Result<String, JsError> {
        json(&self.core.remove_proposal(id, at))
    }

    /// `Proposing` as JSON: the proposal open and what it changes; `None`
    /// when none is open.
    pub fn proposing(&self) -> Result<Option<String>, JsError> {
        self.core.proposing().as_ref().map(json).transpose()
    }
}

/// The findings a person decides on together, each as it was shown (#1929),
/// from their JSON.
fn findings_read(each: &str) -> Result<Vec<af_api::contract::FindingRead>, JsError> {
    serde_json::from_str(each).map_err(|_| JsError::new("core-serialize"))
}

/// What a finding said as it was shown (#1800), from its JSON.
fn shown_of(shown: &str) -> Result<af_api::contract::FindingShown, JsError> {
    serde_json::from_str(shown).map_err(|_| JsError::new("core-serialize"))
}
