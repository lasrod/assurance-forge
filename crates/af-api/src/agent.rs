//! An external agent's requests, answered on the open case (milestone 5,
//! step 1, MF1): the `af-agent` vocabulary over this core, so the desktop,
//! the web page and af-mcp on a file give the same answer to the same case.

use af_agent::{
    Acp, Answer, Argument, Assessment, Element, Filed, Finding, Guidelines, InApplication, Line,
    Mark, NodeRef, Of, Overview, Packet, Problem, Problems, Proposal, Proposed, Refusal, Request,
    Requested, RequestedNode, Review, ReviewRequested, Tree, TreeRow, WhichRequest, codes,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use crate::{Core, contract, convert};

/// Who asks, and of what: what an answer needs that the core does not hold.
#[derive(Clone, Copy, Debug)]
pub struct Context<'a> {
    /// Who answers, unique to its process: af-mcp on a file, or an
    /// application's instance (MF13).
    pub answerer: &'a str,
    /// The case's file name, as the answer names it.
    pub case: &'a str,
    /// The MCP client that asks, as it names itself (MF8): what it files
    /// is stamped with it, a blank name as `af_review::UNNAMED_CLIENT`
    /// (#965). An agent's is always `Some`; `None` files as a person's.
    pub client: Option<&'a str>,
    /// The af-mcp session that asks (DL14): what it filed in the review it
    /// is doing is not an earlier review's (MF17).
    pub session: &'a str,
    /// Now, by the shell's clock, in milliseconds since 1970.
    pub at: f64,
    /// Who answers (DL3): `af_agent::modes::FILE` or `APPLICATION`.
    pub mode: &'a str,
}

/// What one af-mcp session filed in the review it is doing (MF17). Its
/// reviewer of one pass is not shown what the other passes found (DI5):
/// `review_packet` and `element` leave it out, and `review` lists it with
/// the rest. The review ends when it is saved or a new review request
/// starts ([`Sessions::end`]); a finding a person resolved or edited is an
/// earlier review's at once ([`Sessions::as_filed`]).
#[derive(Clone, Debug, Default)]
pub(crate) struct Filings {
    /// The findings, by id, each as it was filed.
    findings: BTreeMap<String, af_review::Finding>,
    /// The marks, by node, pass and when (its bits): one marked again since,
    /// by a person or another session, is another.
    marks: BTreeSet<(String, Option<String>, u64)>,
    /// The nodes marked as challenged with nothing found (CR6), by node and
    /// when (its bits), as the marks are.
    challenged: BTreeSet<(String, u64)>,
    /// The guidelines assessed (D3), by node, guideline and when (its
    /// bits), as the marks are.
    assessments: BTreeSet<(String, String, u64)>,
    /// What it said of prior findings, that they still apply (MF18) or no
    /// longer do (#832), by finding and when (its bits), as the marks are.
    said: BTreeSet<(String, u64)>,
}

/// What the user is shown of the case, put aside while an agent's request is
/// answered in the interface language (#1690).
struct Reading {
    language: String,
    view: af_gsn::view::View,
    kept: crate::Kept,
}

impl Filings {
    /// What a read leaves out: the ids and the marks, not the findings as
    /// they were filed, which only [`Sessions::as_filed`] compares.
    fn current(&self) -> Current {
        Current {
            findings: self.findings.keys().cloned().collect(),
            marks: self.marks.clone(),
            challenged: self.challenged.clone(),
            assessments: self.assessments.clone(),
            said: self.said.clone(),
        }
    }
}

/// The review a session is doing, as a read leaves it out (MF17).
#[derive(Debug, Default)]
pub(crate) struct Current {
    /// The findings' ids.
    pub(crate) findings: BTreeSet<String>,
    /// The marks, by node, pass and when (its bits).
    marks: BTreeSet<(String, Option<String>, u64)>,
    /// The CR6 marks, by node and when (its bits).
    challenged: BTreeSet<(String, u64)>,
    /// The assessments, by node, guideline and when (its bits).
    assessments: BTreeSet<(String, String, u64)>,
    /// What was said of prior findings, by finding and when (its bits).
    said: BTreeSet<(String, u64)>,
}

impl Current {
    pub(crate) fn has_assessment(&self, assessment: &af_review::Assessment) -> bool {
        self.assessments.contains(&(
            assessment.node.clone(),
            assessment.guideline.clone(),
            assessment.at.to_bits(),
        ))
    }

    pub(crate) fn has_mark(&self, mark: &af_review::Mark) -> bool {
        self.marks
            .contains(&(mark.node.clone(), mark.pass.clone(), mark.at.to_bits()))
    }

    /// Whether this session said, `at` then, that `finding` still applies
    /// or no longer does.
    pub(crate) fn has_said(&self, finding: &af_review::Finding, at: f64) -> bool {
        self.said.contains(&(finding.id.clone(), at.to_bits()))
    }

    fn has_challenge_mark(&self, mark: &af_review::Mark) -> bool {
        self.challenged
            .contains(&(mark.node.clone(), mark.at.to_bits()))
    }

    /// Whether `problem` is one of these findings, as the problem list
    /// holds an open finding (FI10).
    fn has_problem(&self, problem: &contract::Problem) -> bool {
        problem.source == contract::ProblemSource::Review
            && problem.arguments.iter().any(|argument| {
                argument.name == "finding"
                    && self.findings.contains(&argument_value(&argument.value))
            })
    }
}

/// What each af-mcp session filed, by its session (DL14), and what the user
/// stopped: a review request cancelled, and the request each session took
/// (RP6, RP8 of `docs/roadmap/review-progress.md`). A report opened or a
/// recovery copy restored replaces the review, and starts these anew.
#[derive(Clone, Debug, Default)]
pub(crate) struct Sessions {
    filed: HashMap<String, Filings>,
    /// The states of the history in the packets sent of each node (#1788),
    /// each once: a reference comes back with one of them, or was altered.
    histories: HashMap<String, Vec<af_review::availability::Supplied>>,
    /// What agents were told of the review (AU7).
    told: Told,
    /// The review request the user cancelled, with its nodes, until they
    /// ask again (RP6): no session reads a packet of those nodes, or files
    /// on them, meanwhile.
    pub(crate) cancelled: Option<(String, BTreeSet<String>)>,
    /// The review request each session took with `review_request`, by its
    /// session (RP8): once the user asks again, a session on an earlier one
    /// is stopped until it takes the new one.
    pub(crate) taken: HashMap<String, String>,
    /// The nodes `review_packets` passed over (#1924): not left to give, and
    /// not done.
    pub(crate) passed_over: PassedOver,
}

/// The nodes of the active review request that `review_packets` passed over
/// in one state of the case (#1924): of another request or state, it says
/// nothing. It holds nodes of that request alone, so it is never larger.
#[derive(Clone, Debug, Default)]
pub(crate) struct PassedOver {
    request: String,
    state: String,
    nodes: HashSet<String>,
}

impl PassedOver {
    /// Whether `node` of `request` was passed over, in the case as `state`
    /// names it.
    pub(crate) fn has(&self, request: &str, state: &str, node: &str) -> bool {
        self.request == request && self.state == state && self.nodes.contains(node)
    }

    /// Records the nodes `given` and those `passed` over in `state`: those
    /// of `request` alone.
    pub(crate) fn keep<'a>(
        &mut self,
        request: &af_review::Request,
        state: &str,
        given: impl Iterator<Item = &'a str>,
        passed: Vec<String>,
    ) {
        if self.request != request.id || self.state != state {
            request.id.clone_into(&mut self.request);
            state.clone_into(&mut self.state);
            self.nodes.clear();
        }
        for node in given {
            self.nodes.remove(node);
        }
        self.nodes.extend(
            passed
                .into_iter()
                .filter(|node| request.nodes.contains(node)),
        );
    }
}

/// What agents were told of the review (AU7): each proposal and each
/// resolved finding as last looked at, with the place it last changed at.
/// The review is looked at when an agent reads it (`review`,
/// `review_changes`), never between: the core has no clock (R2). A report
/// opened or a recovery copy restored starts it anew, with another `epoch`.
#[derive(Clone, Debug, Default)]
pub(crate) struct Told {
    /// Which review this is of the core's: 0 until first looked at.
    epoch: u32,
    /// The place: counts the looks that found something changed.
    at: u32,
    proposals: BTreeMap<String, (Proposal, u32)>,
    resolved: BTreeMap<String, u32>,
    /// Proposals no longer in the review, by the place they went at: a
    /// proposal the user removed (PP6), or one closed with nothing in it.
    removed: BTreeMap<String, u32>,
    /// The review's revision and the case's state at the last look: while
    /// both stay, and no proposal waits to be made again, nothing an agent
    /// is told of can have changed (RS6).
    seen: Option<(u32, u32)>,
}

/// Whether a proposal read now differs from `was` in what `review_changes`
/// tells (AU7): its status, whether it is stale and why, or its ids.
fn decided_or_moved(was: &Proposal, now: &Proposal) -> bool {
    // Once decided, it is told of once: whether it would still run on the
    // case is not the agent's to follow.
    if now.status != "open" && was.status == now.status {
        return false;
    }
    was.status != now.status
        || was.state != now.state
        || was.stale_reason != now.stale_reason
        || was.created != now.created
        || was.renamed != now.renamed
}

impl Sessions {
    /// The reviews the sessions are doing end (MF17): saved by af-mcp on a
    /// file, a new review request started in the application, or the one
    /// active cancelled (RP7). What they filed is an earlier review's from
    /// now on, in the same session too.
    pub(crate) fn end(&mut self) {
        self.filed.clear();
    }

    /// The user cancelled the review request `id` of `nodes` (RP6, RP7):
    /// its review ends, and its nodes are refused to every session until a
    /// new request starts ([`Self::asked`]).
    pub(crate) fn cancelled(&mut self, id: &str, nodes: &[String]) {
        self.end();
        self.cancelled = Some((id.to_owned(), nodes.iter().cloned().collect()));
    }

    /// The user asked for a new review (MF17, RP6): the review before it
    /// ends, and a request cancelled no longer stops anything.
    pub(crate) fn asked(&mut self) {
        self.end();
        self.cancelled = None;
    }

    /// What the sessions filed, and the nodes of the request cancelled, go by
    /// what the review now says of an element taken back, whose id another
    /// was given (`gone`, #1782): they stay what they were of, and stop
    /// nothing of the other.
    pub(crate) fn named_anew(&mut self, gone: &HashMap<String, String>) {
        if gone.is_empty() {
            return;
        }
        let now = |node: String| gone.get(&node).cloned().unwrap_or(node);
        for filings in self.filed.values_mut() {
            for finding in filings.findings.values_mut() {
                finding.node = now(std::mem::take(&mut finding.node));
            }
            filings.marks = std::mem::take(&mut filings.marks)
                .into_iter()
                .map(|(node, pass, at)| (now(node), pass, at))
                .collect();
            filings.challenged = std::mem::take(&mut filings.challenged)
                .into_iter()
                .map(|(node, at)| (now(node), at))
                .collect();
            filings.assessments = std::mem::take(&mut filings.assessments)
                .into_iter()
                .map(|(node, guideline, at)| (now(node), guideline, at))
                .collect();
        }
        if let Some((_, nodes)) = self.cancelled.as_mut() {
            *nodes = std::mem::take(nodes).into_iter().map(now).collect();
        }
    }

    /// Keeps of each session's findings those still as they were filed in
    /// `review` (MF17): one a person resolved, edited, confirmed or removed
    /// since is an earlier review's from now on, even if opened again. An
    /// agent's word that it still applies (MF18) is not a person's
    /// judgement of it, and leaves it as filed.
    pub(crate) fn as_filed(&mut self, review: &af_review::Review) {
        for filings in self.filed.values_mut() {
            filings.findings.retain(|id, filed| {
                review.finding(id).is_some_and(|now| {
                    af_review::Finding {
                        still_applies: filed.still_applies.clone(),
                        no_longer_applies: filed.no_longer_applies.clone(),
                        ..now.clone()
                    } == *filed
                })
            });
        }
    }
}

/// The data package of a packet that holds the review's own history.
const HISTORY: &str = "CHANGE_HISTORY";

/// A packet written, read back: one that cannot be, or that lacks a field
/// every packet has, is refused, and no reference is made of nothing.
fn packet_read(json: &str) -> Result<Value, Refusal> {
    let is_packet = |packet: &Value| {
        let words = [
            &packet["sccg_version"],
            &packet["element"]["element_id"],
            &packet["profile"]["id"],
        ];
        let packages = packet["data_packages"].as_array();
        words
            .iter()
            .all(|word| word.as_str().is_some_and(|word| !word.is_empty()))
            && packet["passes"].is_array()
            && packages.is_some_and(|packages| {
                !packages.is_empty()
                    && (packages.iter())
                        .all(|each| each["id"].is_string() && each["state"].is_string())
            })
    };
    serde_json::from_str(json)
        .ok()
        .filter(is_packet)
        .ok_or_else(|| refused(crate::REVIEW_UNAVAILABLE, Vec::new()))
}

#[cfg(test)]
#[test]
fn what_is_no_packet_is_refused() {
    let whole = serde_json::json!({
        "sccg_version": "1.0.0",
        "element": { "element_id": "G1" },
        "profile": { "id": "claim_review" },
        "passes": [],
        "data_packages": [{ "id": "SELECTED_CLAIM", "state": "available" }],
    });
    let code = |json: &str| packet_read(json).map_err(|refusal| refusal.code);
    assert_eq!(code(&whole.to_string()), Ok(whole.clone()));
    let refused = Err(crate::REVIEW_UNAVAILABLE.to_owned());
    for json in ["", r#"{"element":"#, "null", "{}", "[]", "7", r#""G1""#] {
        assert_eq!(code(json), refused, "{json}");
    }
    for field in [
        "sccg_version",
        "element",
        "profile",
        "passes",
        "data_packages",
    ] {
        for with in [Value::Null, serde_json::json!({}), serde_json::json!([{}])] {
            let mut part = whole.clone();
            part[field] = with;
            // Passes are read as they are.
            if field != "passes" || !part[field].is_array() {
                assert_eq!(code(&part.to_string()), refused, "{part}");
            }
        }
    }
    let mut none = whole;
    none["data_packages"] = serde_json::json!([]);
    assert_eq!(code(&none.to_string()), refused);
}

/// The state the packet `packet` gives its history, if it has one.
fn history_sent(packet: &Value) -> Option<af_review::availability::Supplied> {
    let history = packet["data_packages"]
        .as_array()?
        .iter()
        .find(|package| package["id"] == HISTORY)?;
    let omitted = history.get("omitted").cloned();
    serde_json::from_value(serde_json::json!({
        "state": history["state"],
        "omitted": omitted.unwrap_or_else(|| serde_json::json!({})),
    }))
    .ok()
}

/// A packet reference: what a finding or mark filed from a packet gives
/// back, to be checked against the packet built again (PK9, MF7).
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct PacketRef {
    digest: String,
    node: String,
    sccg_version: String,
    state: String,
    /// The state of the history in the packet sent with it, which a review
    /// filed from it records (#1788): the digest leaves the history out.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    history: Option<af_review::availability::Supplied>,
}

/// The argument a packet reference that cannot be read is refused with:
/// `packet`, or `packet.` and the first field left out of one that is one
/// otherwise (#1849).
fn packet_argument(reference: &str) -> String {
    let fields = af_agent::meanings::PACKET_REF_FIELDS;
    let missing = serde_json::from_str::<serde_json::Map<String, Value>>(reference)
        .ok()
        .filter(|given| given.keys().any(|key| fields.contains(&key.as_str())))
        .and_then(|given| {
            // Whether there is a history to give is known from the packet.
            (fields.into_iter()).find(|field| *field != "history" && !given.contains_key(*field))
        });
    missing.map_or_else(|| "packet".to_owned(), |field| format!("packet.{field}"))
}

/// The node a packet reference names, to stop a filing on a request the
/// user cancelled (RP6); none for one that cannot be read, which is refused
/// as it is checked.
pub(crate) fn packet_node(reference: &str) -> Vec<String> {
    serde_json::from_str::<PacketRef>(reference)
        .map(|read| read.node)
        .into_iter()
        .collect()
}

/// The ball on a line as an agent reads it (R18, E13).
fn multiplicity(ball: &af_gsn::view::Multiplicity) -> af_agent::Multiplicity {
    af_agent::Multiplicity {
        kind: match ball.kind {
            af_gsn::view::MultiplicityKind::Many => "many",
            af_gsn::view::MultiplicityKind::Optional => "optional",
        }
        .to_owned(),
        label: ball.label.clone(),
    }
}

/// An away element as an agent reads it (MX19).
fn away(away: &af_gsn::view::Away) -> af_agent::Away {
    af_agent::Away {
        cites: away.cites.clone(),
        module: away.module.clone(),
        module_name: away.module_name.clone(),
        file: away.file.clone(),
    }
}

/// What a module or contract reference names, as an agent reads it (MX17).
fn names(reference: &af_gsn::view::Reference) -> af_agent::Names {
    af_agent::Names {
        id: reference.names.clone(),
        name: reference.identifier.clone(),
    }
}

/// The contract module a node is held in, as an agent reads it (R30): its
/// SACM id and the contract identifier GSN draws (R28).
fn contract_module(open_document: &sacm::model::Document, contract: &str) -> af_agent::Names {
    af_agent::Names {
        id: contract.to_owned(),
        name: af_gsn::view::module_identifier(open_document, contract)
            .unwrap_or_else(|| contract.to_owned()),
    }
}

/// One more of `name` in `counts`, in the order first met.
fn tally(counts: &mut Vec<af_agent::Count>, name: &str) {
    match counts.iter_mut().find(|count| count.name == name) {
        Some(count) => count.count += 1,
        None => counts.push(af_agent::Count {
            name: name.to_owned(),
            count: 1,
        }),
    }
}

/// A value of the contract in its one word, as its JSON says it.
pub(crate) fn word<T: Serialize>(value: &T) -> String {
    match serde_json::to_value(value) {
        Ok(Value::String(word)) => word,
        Ok(other) => other.to_string(),
        Err(_) => String::new(),
    }
}

/// The node `id` names in `view`, or the ACP's description (R17), with
/// whether it is one.
fn described<'v>(view: &'v af_gsn::view::View, id: &str) -> Option<(&'v af_gsn::view::Node, bool)> {
    view.nodes
        .iter()
        .find(|node| node.id == id)
        .map(|node| (node, false))
        .or_else(|| {
            view.descriptions
                .iter()
                .find(|node| node.id == id)
                .map(|node| (node, true))
        })
}

/// The proposals waiting under each node (#1026): those neither accepted
/// nor rejected, on the nodes their commands change and on every node
/// those are under, by support or by context.
struct Waiting<'a> {
    /// The open proposals waiting on or under each node.
    under: HashMap<&'a str, BTreeSet<&'a str>>,
}

/// What a command changes, for [`Waiting`]: the node it edits, or whose
/// support or context it changes (`At`), and, for a move, the parents the
/// node leaves (`ParentsOf`). Never a child a line already reaches, a node
/// a citation names, or the far end of a line: what is under those is not
/// changed.
enum Changed<'a> {
    At(&'a str),
    ParentsOf(&'a str),
}

/// Each id of `command` that [`Changed`] says, by the command's kind. A
/// line's own id or a node's part is read by [`Waiting::new`] as the node
/// it belongs to.
fn changed(command: &af_session::Command) -> Vec<Changed<'_>> {
    use Changed::{At, ParentsOf};
    use af_session::Command as C;
    match command {
        C::Add { parent, .. } => parent.iter().map(|parent| At(parent)).collect(),
        C::SetText { element, .. }
        | C::SetStatementLanguage { element, .. }
        | C::RemoveStatementText { element, .. }
        | C::AddDescription { element, .. }
        | C::SetDescriptionText { element, .. }
        | C::RemoveDescription { element, .. }
        | C::ClearAwayText { element }
        | C::Remove { element }
        | C::SetUndeveloped { element, .. }
        | C::SetUninstantiated { element, .. }
        | C::SetPublic { element, .. }
        | C::SetSupportedByContract { element, .. }
        | C::FoldStrategy { element }
        | C::AddChoice { element }
        | C::RemoveChoice { element }
        | C::ClearDeclaration {
            relationship: element,
        }
        | C::SetTermText { element, .. }
        | C::RemoveTerm { element }
        | C::SetCategoryName { element, .. }
        | C::SetGlossaryName { element, .. }
        | C::RemoveCategory { element }
        | C::RemoveResource { resource: element }
        | C::RemoveArtifact { artifact: element }
        | C::RenameModule { element, .. }
        | C::SetCaseName { element, .. }
        | C::SetPackageDescription { element, .. }
        | C::RemoveModule { element }
        | C::RemovePattern { element }
        | C::SetTermCategories { element, .. }
        | C::SetEvidenceLocation {
            evidence: element, ..
        }
        | C::SetEvidenceArtifact {
            evidence: element, ..
        }
        | C::CiteEvidence {
            evidence: element, ..
        }
        | C::StopCiting {
            evidence: element, ..
        }
        | C::SetCovers {
            artifact: element, ..
        }
        | C::AddTermContext { node: element, .. }
        | C::AddAway {
            parent: element, ..
        }
        | C::AddModuleReference {
            parent: element, ..
        }
        | C::Connect { to: element, .. }
        | C::MoveToModule { element, .. }
        | C::ConnectChild {
            parent: element, ..
        }
        | C::RepairJoin {
            relationship: element,
            ..
        }
        | C::Challenge { at: element, .. }
        | C::SetDefeated { at: element, .. }
        | C::RemoveAcp {
            relationship: element,
            ..
        } => vec![At(element)],
        C::Move { element, to } => std::iter::once(ParentsOf(element.as_str()))
            .chain(to.iter().map(|to| At(to)))
            .collect(),
        // The challenge it moves, and the line it moves it to, by the
        // line's parent end.
        C::MoveToLine { element, from, .. } => vec![At(element), At(from)],
        C::AddAcp { from, .. }
        | C::RemoveLine { from, .. }
        | C::SetMultiplicity { from, .. }
        | C::LinkAcp { from, .. } => vec![At(from)],
        C::UsePattern { goal, .. } => goal.iter().map(|goal| At(goal)).collect(),
        C::Renumber { elements } => elements.iter().map(|element| At(element)).collect(),
        // The branch it turns into a pattern's use, each element its
        // answers name with it.
        C::Instantiate {
            element,
            balls,
            choices,
            ..
        } => std::iter::once(At(element.as_str()))
            .chain(balls.iter().map(|ball| match ball {
                af_session::PatternBall::Many { element, .. }
                | af_session::PatternBall::Optional { element, .. } => At(element.as_str()),
            }))
            .chain(choices.iter().map(|choice| At(choice.element.as_str())))
            .collect(),
        C::AddModule { .. }
        | C::AddModuleInside { .. }
        | C::AddContractModule { .. }
        | C::AddTerm { .. }
        | C::AddCategory { .. }
        | C::AddGlossary { .. }
        | C::SetPatternText { .. }
        | C::DeclareParameter { .. }
        // A text's language, of the whole case: no node's support or
        // context changes (#1195).
        | C::TagUntagged { .. }
        | C::Restore
        | C::Relink { .. }
        | C::Accept { .. }
        | C::Undo { .. }
        | C::Redo { .. } => Vec::new(),
    }
}

impl<'a> Waiting<'a> {
    fn new(open: Option<&'a crate::Open>) -> Self {
        let mut under: HashMap<&str, BTreeSet<&str>> = HashMap::new();
        let Some(open) = open else {
            return Self { under };
        };
        let edges = &open.view.edges;
        let structural = |edge: &af_gsn::view::Edge| {
            matches!(
                edge.kind,
                af_gsn::view::EdgeKind::SupportedBy | af_gsn::view::EdgeKind::InContextOf
            ) && !edge.to_relationship
        };
        let nodes: HashSet<&str> = open
            .view
            .nodes
            .iter()
            .map(|node| node.id.as_str())
            .collect();
        let document = open.session.document();
        // A node; a line, by its parent end; or a part of a node, by the
        // node. An id a proposal it is built on (`after`) creates is in no
        // node yet: that one, waiting too, names the node.
        let resolve = |id: &str| -> Vec<&'a str> {
            if let Some(node) = nodes.get(id) {
                return vec![*node];
            }
            let ends: Vec<&str> = edges
                .iter()
                .filter(|edge| edge.relationship == id)
                .map(|edge| edge.from.as_str())
                .collect();
            if !ends.is_empty() {
                return ends;
            }
            let mut at = document.get(id).and_then(|found| found.parent());
            while let Some(element) = at {
                if let Some(node) = nodes.get(element.id().as_str()) {
                    return vec![*node];
                }
                at = element.parent();
            }
            Vec::new()
        };
        let mut named: HashMap<&str, BTreeSet<&str>> = HashMap::new();
        for proposal in open.review.proposals() {
            if proposal.status != af_review::ProposalStatus::Open || proposal.is_pattern() {
                continue;
            }
            for step in &proposal.steps {
                for change in changed(&step.command) {
                    let reached = match change {
                        Changed::At(id) => resolve(id),
                        Changed::ParentsOf(id) => edges
                            .iter()
                            .filter(|edge| structural(edge) && edge.to == id)
                            .map(|edge| edge.from.as_str())
                            .collect(),
                    };
                    for node in reached {
                        named.entry(node).or_default().insert(proposal.id.as_str());
                    }
                }
            }
        }
        if named.is_empty() {
            return Self { under };
        }
        // Up from each node a proposal changes, once: each node above it
        // by support or context has it under it.
        let mut parents: HashMap<&str, Vec<&str>> = HashMap::new();
        for edge in edges.iter().filter(|edge| structural(edge)) {
            parents
                .entry(edge.to.as_str())
                .or_default()
                .push(edge.from.as_str());
        }
        for (node, proposals) in named {
            let mut seen: HashSet<&str> = HashSet::new();
            let mut stack = vec![node];
            while let Some(at) = stack.pop() {
                if !seen.insert(at) {
                    continue;
                }
                under.entry(at).or_default().extend(&proposals);
                stack.extend(parents.get(at).into_iter().flatten());
            }
        }
        Self { under }
    }

    /// The proposals waiting on `node` or a node under it, in id order.
    fn under(&self, node: &str) -> Vec<String> {
        let Some(found) = self.under.get(node) else {
            return Vec::new();
        };
        let mut ids: Vec<String> = found.iter().map(|id| (*id).to_owned()).collect();
        // P2 before P10.
        ids.sort_by_key(|id| af_review::id_number('P', id).unwrap_or(u32::MAX));
        ids
    }
}

pub(crate) fn refused(code: &str, arguments: Vec<String>) -> Refusal {
    Refusal::new(code, arguments)
}

/// `case_overview`'s modules (contracts plan CA15): the architecture views
/// of K3 (CA9, CA10, CA11), the whole case's then each module of modules',
/// and each contract module's table (CA14). No views when the case has one
/// module and no contract module.
fn modules_overview(
    document: &sacm::model::Document,
    view: &af_gsn::view::View,
    language: &str,
) -> (
    Vec<af_agent::ArchitectureView>,
    Vec<af_agent::ContractTable>,
) {
    use af_gsn::architecture::{Relation, architecture};
    let relation = |relation: Relation| {
        if relation.composite() {
            "composite"
        } else if relation.support {
            "supportedBy"
        } else {
            "inContextOf"
        }
    };
    let names = |id: &str, name: &str| af_agent::Names {
        id: id.to_owned(),
        name: name.to_owned(),
    };
    let scopes = std::iter::once(None).chain(
        document
            .elements()
            .filter(|element| af_gsn::view::holds_modules(*element))
            .map(|element| Some(element.id().as_str())),
    );
    let mut views: Vec<af_agent::ArchitectureView> = scopes
        .filter_map(|scope| architecture(document, view, scope, language))
        .map(|shown| {
            let (contracts, modules): (Vec<_>, Vec<_>) =
                shown.symbols.iter().partition(|symbol| symbol.contract);
            af_agent::ArchitectureView {
                module: shown.of.as_deref().map(|id| {
                    names(
                        id,
                        &af_gsn::view::module_identifier(document, id)
                            .unwrap_or_else(|| id.to_owned()),
                    )
                }),
                modules: modules
                    .iter()
                    .map(|symbol| names(&symbol.id, &symbol.identifier))
                    .collect(),
                contracts: contracts
                    .iter()
                    .map(|symbol| names(&symbol.id, &symbol.identifier))
                    .collect(),
                relationships: shown
                    .links
                    .iter()
                    .map(|link| af_agent::ModuleRelationship {
                        from: link.from.clone(),
                        to: link.to.clone(),
                        kind: relation(link.forward).to_owned(),
                        back: link
                            .backward
                            .any()
                            .then(|| relation(link.backward).to_owned()),
                        interfaces: link
                            .at_from
                            .iter()
                            .chain(&link.at_to)
                            .map(|connector| connector.interface.clone())
                            .collect(),
                    })
                    .collect(),
            }
        })
        .collect();
    let modular = views.len() > 1
        || views.first().is_some_and(|whole| {
            whole.modules.len() + whole.contracts.len() > 1 || !whole.relationships.is_empty()
        });
    if !modular {
        views.clear();
    }
    let element = |cited: af_gsn::contract_table::Cited| af_agent::TableElement {
        away: cited.away,
        element: cited.element,
        identifier: cited.identifier,
        kind: word(&convert::node_kind(cited.kind)),
        module: names(&cited.module.id, &cited.module.identifier),
    };
    let contracts = document
        .elements()
        .filter(|element| af_gsn::view::is_contract_module(*element))
        .filter_map(|binding| {
            af_gsn::contract_table::contract_table(document, view, binding.id().as_str())
        })
        .map(|table| af_agent::ContractTable {
            contract: names(&table.contract, &table.identifier),
            participants: table
                .participants
                .into_iter()
                .map(|participant| af_agent::ContractParticipant {
                    interface: names(&participant.id, &participant.identifier),
                    module: participant
                        .module
                        .map(|module| names(&module.id, &module.identifier)),
                })
                .collect(),
            matched: table
                .matched
                .into_iter()
                .map(|row| af_agent::GoalMatch {
                    required: element(row.required),
                    addressed: row.addressed.map(element),
                })
                .collect(),
            consistent: table
                .consistent
                .into_iter()
                .map(|row| af_agent::HeldConsistent {
                    element: element(row.element),
                    of: row.of.into_iter().map(|of| of.away).collect(),
                })
                .collect(),
            references: table
                .cross_references
                .into_iter()
                .map(|row| af_agent::CrossReference {
                    element: element(row.element),
                    referenced_from: names(
                        &row.referenced_from.id,
                        &row.referenced_from.identifier,
                    ),
                    published: row.published,
                })
                .collect(),
        })
        .collect();
    (views, contracts)
}

/// Refused when the request the agent names is not the active one the
/// application holds (DL17): an id the user remembers from before they
/// asked again would have the agent review what they did not ask for.
fn the_active(held: &InApplication, which: WhichRequest) -> Result<(), Refusal> {
    if let Some(named) = which.request {
        let latest = held.asked.as_ref().map(|asked| asked.id.as_str());
        if latest != Some(named.as_str()) {
            let mut arguments = vec![named];
            arguments.extend(latest.map(str::to_owned));
            return Err(refused(codes::NOT_THE_LATEST_REQUEST, arguments));
        }
    } else if which.reading.is_some() {
        return Err(refused(codes::ARGUMENT, vec!["request".to_owned()]));
    }
    if let Some(node) = which.reading
        && held
            .asked
            .as_ref()
            .is_none_or(|ask| !ask.nodes.contains(&node))
    {
        return Err(refused(codes::ARGUMENT, vec!["reading".to_owned()]));
    }
    Ok(())
}

/// The rows of a page of `tool`: `limit` rows from the cursor, and the
/// next cursor, bound to the tool and `state`.
pub(crate) fn page<T: Clone>(
    tool: &str,
    rows: &[T],
    limit: Option<u32>,
    cursor: Option<&str>,
    state: &str,
) -> Result<(Vec<T>, Option<String>), Refusal> {
    let limit = af_agent::limit(limit)?;
    let from = af_agent::read_cursor(cursor, tool, state)?;
    let end = from.saturating_add(limit).min(rows.len());
    let shown = rows.get(from..end).map(<[T]>::to_vec).unwrap_or_default();
    let next = (end < rows.len()).then(|| af_agent::cursor(tool, state, end));
    Ok((shown, next))
}

/// The word of [`af_agent::since`] for why a proposal made on an earlier
/// state is stale now, from the code the rebase holds one with (AU2, AU6).
fn since_word(code: &str) -> String {
    use af_agent::since;
    let word = match code {
        af_review::PROPOSAL_CONFLICT => since::CONFLICT,
        af_review::PROPOSAL_REACHES => since::COMMAND,
        af_review::PROPOSAL_NOT_MADE => since::REFUSED,
        af_review::PROPOSAL_EMPTY => since::EMPTY,
        af_review::proposal::PROPOSAL_AFTER_GONE => since::AFTER,
        other => other,
    };
    word.to_owned()
}

/// The arguments of why a proposal is stale as an agent is given them: ids,
/// places and codes, never a node's identifier, which is the case's text
/// (MF10). AF-REVIEW-030 names the element both touch, and AF-REVIEW-031
/// the place of a command and the element it now reaches, each by its id
/// and then, for a node, its identifier, which is left out. `first` is
/// where they start: after the proposal's id, when it leads.
fn ids_only(code: &str, mut arguments: Vec<String>, first: usize) -> Vec<String> {
    let kept = match code {
        af_review::PROPOSAL_CONFLICT => first + 1,
        af_review::PROPOSAL_REACHES => first + 2,
        _ => arguments.len(),
    };
    arguments.truncate(kept);
    arguments
}

/// The severities a problem has, by the words an agent is given them in:
/// what `problems` takes as `severity`.
fn severity_words() -> Vec<String> {
    use contract::ProblemSeverity as S;
    let every = [S::Error, S::Warning, S::Info];
    // Exhaustive: a severity added stops this building until it is matched
    // here, and listed in `every` with it.
    for severity in every {
        match severity {
            S::Error | S::Warning | S::Info => {}
        }
    }
    every.iter().map(word).collect()
}

/// The sources of a problem, by the words an agent is given them in: what
/// `problems` takes as `source`.
fn source_words() -> Vec<String> {
    use contract::ProblemSource as S;
    let every = [
        S::Gsn,
        S::Sacm,
        S::Read,
        S::Diagram,
        S::Evidence,
        S::Glossary,
        S::Guidelines,
        S::Review,
    ];
    // Exhaustive: a source added stops this building until it is matched
    // here, and listed in `every` with it.
    for source in every {
        match source {
            S::Gsn
            | S::Sacm
            | S::Read
            | S::Diagram
            | S::Evidence
            | S::Glossary
            | S::Guidelines
            | S::Review => {}
        }
    }
    every.iter().map(word).collect()
}

/// An argument's value as text: a text as it is, a count in digits.
fn argument_value(value: &contract::ArgumentValue) -> String {
    match value {
        contract::ArgumentValue::Text(text) => text.clone(),
        contract::ArgumentValue::Count(count) => count.to_string(),
    }
}

/// Holds each of `steps` to the two languages the case is written in (LG7),
/// and names the language as the case holds it (`ja` for `ja-JP` in a case
/// that holds `ja`). Each is judged on `case` as the steps before it leave
/// it, as it is when the proposal is accepted
/// (`af_session::Session::replayed_given`): what one tags or writes may give
/// the case its second language (W92), and what one makes a later one finds
/// there (#1772).
///
/// # Errors
///
/// [`af_review::COMMAND_REFUSED`] with the step's place, and AF-EDIT-127 with
/// the language asked and the two, or AF-EDIT-129 for a tag that would give
/// the case a third.
fn in_the_two_languages(
    case: &sacm::model::Document,
    steps: &mut [af_session::Step],
    writing: &str,
) -> Result<(), Refusal> {
    let mut session = af_session::Session::unbounded(case.clone(), 0);
    let mut ids: HashMap<String, String> = HashMap::new();
    let last = steps.len();
    for (index, step) in steps.iter_mut().enumerate() {
        let place = (index + 1).to_string();
        let on = session.document();
        let two = af_terms::text::EditLanguages::of(on, writing);
        let mut command = step.command.with_ids(&ids);
        // Another language after the second is a third, refused at its own
        // step: a later step would be blamed for it otherwise (#1421).
        if let af_session::Command::TagUntagged { language: tagged } = &command
            && af_terms::text::is_well_formed_tag(tagged)
            && two.is_third(on, tagged)
        {
            return Err(Refusal::new(
                af_review::COMMAND_REFUSED,
                vec![
                    place,
                    af_gsn::commands::Refusal::LanguageThird.code().to_owned(),
                ],
            ));
        }
        // The name of a package it makes is in one of the two as well (#1772).
        let makes = command.package_made(on).is_some();
        let mut refused = None;
        for command in [&mut command, &mut step.command] {
            if let Some(asked) = command.package_language_mut().filter(|_| makes) {
                match two.written_in(asked) {
                    Some(written) => written.clone_into(asked),
                    None => refused = Some(asked.clone()),
                }
            }
        }
        // A name may keep the language it has (LG6).
        let written = refused.map_or_else(|| command.edit_language(on, &two), Err);
        match written {
            Ok(None) => {}
            Ok(Some(written)) => {
                for command in [&mut command, &mut step.command] {
                    if let Some(asked) = command.written_language_mut() {
                        asked.clone_from(&written);
                    }
                }
            }
            Err(asked) => {
                let mut arguments = vec![
                    place,
                    af_terms::text::LANGUAGE_NOT_EDITED.to_owned(),
                    // A tag, never text of the agent's (MF10).
                    if af_terms::text::is_tag(&asked) {
                        asked
                    } else {
                        String::new()
                    },
                    two.english,
                ];
                arguments.extend(two.second);
                return Err(Refusal::new(af_review::COMMAND_REFUSED, arguments));
            }
        }
        if index + 1 == last {
            break;
        }
        // A step the rules refuse: why is said where the steps are made, and
        // no later step is blamed before it.
        let Ok(record) = session.run(&command, writing) else {
            break;
        };
        if let Some(record) = record
            && let Some(made) = record.pairing(&step.created)
        {
            for (was, is) in step.created.iter().zip(made) {
                if was != is {
                    ids.insert(was.clone(), is.clone());
                }
            }
        }
    }
    Ok(())
}

impl Core {
    /// Looks at the review for agents (AU7): each proposal and resolved
    /// finding that differs from when it was last looked at is recorded as
    /// changed at the next place. The first look records them as they are.
    /// A proposal not seen before is taken as having been open and current
    /// with the ids it has: filed since, it is told of once decided, made
    /// again or held stale.
    fn look_at_review(&mut self) {
        let proposals = self.agent_proposals();
        let Some(open) = self.open.as_mut() else {
            return;
        };
        let resolved: Vec<String> = open
            .review
            .findings()
            .iter()
            .filter(|finding| matches!(finding.status, af_review::Status::Resolved { .. }))
            .map(|finding| finding.id.clone())
            .collect();
        let told = &mut open.sessions.told;
        let first = told.epoch == 0;
        if first {
            self.told += 1;
            told.epoch = self.told;
        }
        let next = told.at + 1;
        let mut changed = false;
        // A proposal no longer in the review is told of as removed, once.
        let present: HashSet<&str> = proposals
            .iter()
            .map(|proposal| proposal.id.as_str())
            .collect();
        let gone: Vec<String> = told
            .proposals
            .keys()
            .filter(|id| !present.contains(id.as_str()))
            .cloned()
            .collect();
        for id in gone {
            told.proposals.remove(&id);
            told.removed.insert(id, next);
            changed = true;
        }
        told.removed.retain(|id, _| !present.contains(id.as_str()));
        for proposal in proposals {
            let moved = match told.proposals.get(&proposal.id) {
                Some((was, _)) => decided_or_moved(was, &proposal),
                None => proposal.status != "open" || proposal.state != "current",
            };
            let at = match told.proposals.get(&proposal.id) {
                _ if first => 0,
                Some((_, at)) if !moved => *at,
                None if !moved => 0,
                _ => {
                    changed = true;
                    next
                }
            };
            told.proposals.insert(proposal.id.clone(), (proposal, at));
        }
        told.resolved.retain(|id, _| resolved.contains(id));
        for id in resolved {
            if let std::collections::btree_map::Entry::Vacant(entry) = told.resolved.entry(id) {
                entry.insert(if first { 0 } else { next });
                changed |= !first;
            }
        }
        if changed {
            told.at = next;
        }
        told.seen = Some((open.review.revision(), open.session.state()));
    }

    /// The review's place now for `answerer` (AU7), looked at first:
    /// `review_changes` takes it as `since`.
    fn agent_since(&mut self, answerer: &str) -> String {
        self.look_at_review();
        let (epoch, at) = self.open.as_ref().map_or((0, 0), |open| {
            (open.sessions.told.epoch, open.sessions.told.at)
        });
        format!("{answerer}.{epoch}.{at}")
    }

    /// `review_changes` (AU7): what changed since the place `since`, as
    /// the review is now, each proposal by what it is now. Answered at
    /// once; af-mcp asks again while it waits. What follows a `~` is the
    /// application's, of the questions it asked, and not read here.
    fn agent_review_changes(
        &mut self,
        of: Of,
        since: &str,
        answerer: &str,
    ) -> Result<af_agent::ReviewChanges, Refusal> {
        self.look_at_review();
        self.told_since(of, since, answerer)
    }

    /// `review_changes` when nothing can have changed since the last look
    /// (AU7): the review's revision and the case's state as they were, and
    /// no proposal waiting to be made again. Answered from what was told,
    /// without putting the case in view or reading the proposals again, as
    /// af-mcp asks each second while it waits. `None` otherwise.
    fn review_changes_unmoved(
        &self,
        asked: &af_agent::ReviewChangesRequest,
        context: &Context<'_>,
    ) -> Option<Result<Answer, Refusal>> {
        let open = self.open.as_ref()?;
        // The case's own session, a proposal open or not (DL11).
        let case = open
            .proposed
            .as_ref()
            .map_or(&open.session, |proposed| &proposed.case);
        let unmoved = open.review.waiting() == 0
            && open.sessions.told.seen == Some((open.review.revision(), case.state()));
        unmoved.then(|| {
            let of = Of {
                case: context.case.to_owned(),
                state: format!("{}.{}", context.answerer, case.state()),
                mode: context.mode.to_owned(),
                waiting: false,
                read_only: open
                    .read_only
                    .then(|| crate::gsn_metamodel::READ_ONLY.to_owned()),
            };
            self.told_since(of, &asked.since, context.answerer)
                .map(Answer::ReviewChanges)
        })
    }

    /// What was told since the place `since`, as the last look left it.
    fn told_since(
        &self,
        of: Of,
        since: &str,
        answerer: &str,
    ) -> Result<af_agent::ReviewChanges, Refusal> {
        let open = self
            .open
            .as_ref()
            .ok_or_else(|| refused(codes::NO_CASE, Vec::new()))?;
        let told = &open.sessions.told;
        let now = format!("{answerer}.{}.{}", told.epoch, told.at);
        let place = since.split('~').next().unwrap_or_default();
        let from = place
            .rsplitn(3, '.')
            .collect::<Vec<_>>()
            .as_slice()
            .try_into()
            .ok()
            .and_then(|[at, epoch, of]: [&str; 3]| {
                let at: u32 = at.parse().ok()?;
                let epoch: u32 = epoch.parse().ok()?;
                (of == answerer && epoch == told.epoch && at <= told.at).then_some(at)
            })
            .ok_or_else(|| refused(codes::CURSOR, vec!["since".to_owned()]))?;
        let mut answer = af_agent::ReviewChanges {
            of,
            since: now,
            changed: false,
            accepted: Vec::new(),
            rejected: Vec::new(),
            rebased: Vec::new(),
            stale: Vec::new(),
            resolved: Vec::new(),
            removed: Vec::new(),
            answered: Vec::new(),
            // As it is now, whatever the place: not part of `changed`.
            save_state: self
                .save_state()
                .ok_or_else(|| refused(codes::NO_CASE, Vec::new()))?,
        };
        // In the review's order, as `review` lists them.
        for proposal in open.review.proposals() {
            let Some((proposal, at)) = told.proposals.get(&proposal.id) else {
                continue;
            };
            if *at <= from {
                continue;
            }
            let list = match (proposal.status.as_str(), proposal.state.as_str()) {
                ("accepted", _) => &mut answer.accepted,
                ("rejected", _) => &mut answer.rejected,
                (_, "stale") => &mut answer.stale,
                _ => &mut answer.rebased,
            };
            list.push(proposal.clone());
        }
        for finding in open.review.findings() {
            // A challenge recorded whose counter goal is gone again is open,
            // as `review` says (CR7): not reported as resolved.
            if told.resolved.get(&finding.id).is_some_and(|at| *at > from)
                && !finding.recorded_gone(&open.view)
                && let af_review::Status::Resolved { by, note, .. } = &finding.status
            {
                let (outcome, counter_goal) = outcome_words(finding, &open.view);
                answer.resolved.push(af_agent::Resolved {
                    id: finding.id.clone(),
                    node: finding.node.clone(),
                    by: by.clone(),
                    note: note.clone(),
                    outcome,
                    counter_goal,
                });
            }
        }
        answer.removed = told
            .removed
            .iter()
            .filter(|(_, at)| **at > from)
            .map(|(id, _)| id.clone())
            .collect();
        // Something to tell: a place moved by what is no longer there, a
        // finding reopened, is not.
        answer.changed = !(answer.accepted.is_empty()
            && answer.rejected.is_empty()
            && answer.rebased.is_empty()
            && answer.stale.is_empty()
            && answer.resolved.is_empty()
            && answer.removed.is_empty());
        Ok(answer)
    }

    /// Answers an agent's request on the open case (MF1, MF5).
    ///
    /// # Errors
    ///
    /// A refusal with its code: `AF-MCP-001` when nothing is open (but for
    /// `guidelines`, which is of the catalogue), an `AF-MCP-*` code of the
    /// request, or the core's own code.
    pub fn answer(&mut self, request: Request, context: Context<'_>) -> Result<Answer, Refusal> {
        self.answer_gated(request, context, &mut |_| Ok(()))
    }

    /// [`Core::answer`], with `gate` asked once a finding `file_finding`
    /// files, or the findings of one node of `record_reviews`, whose number
    /// it is given, have passed every check of the core's, just before they
    /// are filed (#1151, #1924): its refusal is the answer, for that node
    /// of several, and nothing of it is filed. The
    /// application's side counts an agent's findings there, so a finding
    /// refused anyway never asks the user for more.
    ///
    /// # Errors
    ///
    /// As [`Core::answer`], or `gate`'s refusal.
    pub fn answer_gated(
        &mut self,
        request: Request,
        context: Context<'_>,
        gate: &mut dyn FnMut(u32) -> Result<(), Refusal>,
    ) -> Result<Answer, Refusal> {
        // Asked each second while af-mcp waits (AU7): answered from what
        // was told while nothing has moved, the case not put in view.
        if let Request::ReviewChanges(asked) = &request
            && let Some(answer) = self.review_changes_unmoved(asked, &context)
        {
            return answer;
        }
        // While the user has a proposal open, the application shows the
        // case as it leaves it; an agent reads the case (DL11), and files
        // against it (AU5). The catalogue needs no case.
        let of_case = !matches!(request, Request::Guidelines(_));
        // Read in the interface language, whichever of the case's two the
        // user is reading it in (#1690): a swap on the screen changes nothing
        // an agent is told.
        let reading = if of_case {
            self.interface_in_view()
        } else {
            None
        };
        let shown = if of_case { self.case_in_view() } else { None };
        let before = self.open.as_ref().map(|open| open.review.revision());
        let answer = self.answer_on(request, context, gate);
        if let Some(shown) = shown {
            self.proposal_in_view(shown);
            // The proposal's problem list holds the review's open findings
            // (FI9): kept aside, it is made again once the review changed.
            if let Some(open) = self.open.as_mut()
                && Some(open.review.revision()) != before
            {
                open.problems = None;
            }
        }
        if let Some(reading) = reading {
            self.reading_in_view(reading);
        }
        answer
    }

    /// Puts the case read in the interface language in the place of the
    /// language it is shown in (#1690), and gives back what was shown, kept
    /// aside for [`Self::reading_in_view`]. `None` when it is read in that
    /// already: nothing is moved.
    fn interface_in_view(&mut self) -> Option<Reading> {
        let language = self.language.clone();
        let open = self.open.as_mut().filter(|open| open.reads != language)?;
        open.linked.draw(&language);
        // With a proposal open, the case's view is put in its place next
        // (`case_in_view`), in this language: this one is not read.
        let view = if open.proposed.is_some() {
            open.view.clone()
        } else {
            open.agents_view
                .take()
                .unwrap_or_else(|| open.linked.view(open.session.document(), &language))
        };
        let mut kept = std::mem::take(&mut open.kept);
        // The problem list and what it is made of are the same in every
        // language: they stay, but for a proposal's, which is not the case's.
        if open.proposed.is_none() {
            open.kept.listed = std::mem::take(&mut kept.listed);
        }
        Some(Reading {
            language: std::mem::replace(&mut open.reads, language),
            view: std::mem::replace(&mut open.view, view),
            kept,
        })
    }

    /// Puts back what [`Self::interface_in_view`] put aside.
    fn reading_in_view(&mut self, reading: Reading) {
        let Some(open) = self.open.as_mut() else {
            return;
        };
        let view = std::mem::replace(&mut open.view, reading.view);
        let listed = std::mem::take(&mut open.kept.listed);
        open.kept = reading.kept;
        if open.proposed.is_none() {
            open.agents_view = Some(view);
            open.kept.listed = listed;
        }
        open.reads = reading.language;
        open.linked.draw(&open.reads);
    }

    /// Puts the case's session in the place of the open proposal's, with
    /// the case's view, and gives back the proposal's view and problems,
    /// kept aside for [`Self::proposal_in_view`]. `None` when no proposal
    /// is open: nothing is moved.
    fn case_in_view(&mut self) -> Option<(af_gsn::view::View, Option<contract::Problems>)> {
        let open = self.open.as_mut()?;
        let proposed = open.proposed.as_mut()?;
        std::mem::swap(&mut open.session, &mut proposed.case);
        proposed.answering = true;
        open.kept = crate::Kept::default();
        let view = open.linked.view(open.session.document(), &open.reads);
        Some((
            std::mem::replace(&mut open.view, view),
            open.problems.take(),
        ))
    }

    /// Puts the open proposal's session back, with its view and problems.
    fn proposal_in_view(
        &mut self,
        (view, problems): (af_gsn::view::View, Option<contract::Problems>),
    ) {
        let Some(open) = self.open.as_mut() else {
            return;
        };
        let Some(proposed) = open.proposed.as_mut() else {
            return;
        };
        std::mem::swap(&mut open.session, &mut proposed.case);
        proposed.answering = false;
        open.view = view;
        open.problems = problems;
        open.kept = crate::Kept::default();
    }

    fn answer_on(
        &mut self,
        request: Request,
        context: Context<'_>,
        gate: &mut dyn FnMut(u32) -> Result<(), Refusal>,
    ) -> Result<Answer, Refusal> {
        match request {
            // The catalogue's, as its resources are: answered before a case
            // is open (MF14).
            Request::Guidelines(asked) => agent_guidelines(&asked).map(Answer::Guidelines),
            Request::CaseOverview => {
                let of = self.of(&context)?;
                self.overview(of).map(Answer::Overview)
            }
            Request::Element(asked) => {
                let of = self.of(&context)?;
                let current = self.filings(&context);
                self.agent_element(of, &asked.id, &current)
            }
            Request::ArgumentTree(asked) => {
                let of = self.of(&context)?;
                self.agent_tree(of, asked).map(Answer::Tree)
            }
            Request::Find(asked) => {
                let of = self.of(&context)?;
                // Each proposal is found as `review` gives it.
                self.settle(None, true);
                self.agent_find(of, &asked).map(Answer::Find)
            }
            Request::Problems(asked) => {
                let of = self.of(&context)?;
                self.agent_problems(of, asked).map(Answer::Problems)
            }
            Request::Review(asked) => {
                let of = self.of(&context)?;
                // An agent is told of each proposal as it is against the case
                // now: those waiting are made again first (RS6).
                // The case is in view here, a proposal open or not.
                self.settle(None, true);
                let since = self.agent_since(context.answerer);
                self.agent_review(of, asked, since).map(Answer::Review)
            }
            // What changed since an earlier place, at once: af-mcp waits
            // (AU7). Those waiting are made again first, as for `review`.
            Request::ReviewChanges(asked) => {
                let of = self.of(&context)?;
                self.settle(None, true);
                self.agent_review_changes(of, &asked.since, context.answerer)
                    .map(Answer::ReviewChanges)
            }
            Request::ReviewPacket(asked) => {
                let of = self.of(&context)?;
                self.not_stopped(&context, std::slice::from_ref(&asked.node))?;
                let current = self.filings(&context);
                let answer = self.agent_packet(of, &asked, &current)?;
                if let Answer::Packet(packet) = &answer {
                    self.packet_sent(&asked.node, &packet.packet);
                }
                Ok(answer)
            }
            Request::ReviewPackets(asked) => {
                let of = self.of(&context)?;
                self.agent_packets(of, asked, &context)
            }
            Request::RecordReviews(asked) => {
                let of = self.of(&context)?;
                self.agent_record(of, asked, &context, gate)
            }
            Request::FileFinding(asked) => {
                let of = self.of(&context)?;
                self.not_stopped(&context, &packet_node(&asked.packet))?;
                self.agent_file(of, asked, context, &mut || gate(1))
            }
            Request::MarkNothingFound(asked) => {
                let of = self.of(&context)?;
                self.not_stopped(&context, &packet_node(&asked.packet))?;
                self.agent_mark(of, asked, context)
            }
            Request::Assess(asked) => {
                let of = self.of(&context)?;
                self.not_stopped(&context, &packet_node(&asked.packet))?;
                self.agent_assess(of, asked, context)
            }
            Request::CiteFinding(asked) => {
                let of = self.of(&context)?;
                self.not_stopped(&context, &packet_node(&asked.packet))?;
                self.agent_cite(of, asked, &context)
            }
            Request::NoLongerApplies(asked) => {
                let of = self.of(&context)?;
                self.not_stopped(&context, &packet_node(&asked.packet))?;
                self.agent_no_longer(of, asked, &context)
            }
            Request::AmendFinding(asked) => {
                let of = self.of(&context)?;
                let id = asked.finding.clone();
                let amend = af_review::amend::Amend {
                    guidelines: asked.guideline.map(|id| cited(&id)),
                    problem: asked.problem,
                    repair: asked.repair,
                };
                self.agent_own(of, &id, &context, |review, case| {
                    review
                        .amend_by(case, &id, amend, context.client, context.at)
                        .map(|_| ())
                })
            }
            Request::WithdrawFinding(asked) => {
                let of = self.of(&context)?;
                let id = asked.finding.clone();
                self.agent_own(of, &id, &context, |review, _| {
                    review.withdraw_by(&id, context.at).map(|_| ())
                })
            }
            Request::Patterns => {
                let of = self.of(&context)?;
                Ok(Answer::Patterns(self.agent_patterns(of)))
            }
            // The location alone: the shell that has files reads it (#1025).
            Request::CitedFile(asked) => {
                let of = self.of(&context)?;
                self.agent_cited(of, &asked).map(Answer::Cited)
            }
            Request::ChangeImpact(asked) => {
                let of = self.of(&context)?;
                self.agent_impact(of, &asked)
                    .map(|impact| Answer::ChangeImpact(Box::new(impact)))
            }
            Request::SuggestDecision(asked) => {
                let of = self.of(&context)?;
                self.agent_suggest(of, asked, &context)
                    .map(Answer::SuggestionFiled)
            }
            Request::Pattern(asked) => {
                let of = self.of(&context)?;
                self.agent_pattern(of, &asked)
                    .map(|read| Answer::Pattern(Box::new(read)))
            }
            Request::Propose(asked) if asked.new_pattern.is_some() => {
                let of = self.of(&context)?;
                self.not_stopped(&context, &[])?;
                self.agent_propose_pattern(of, asked, &context)
            }
            Request::Propose(asked) => {
                let of = self.of(&context)?;
                // A GSN Metamodel file is read-only (GF-1, GM4): nothing is
                // proposed to change it.
                if self.open.as_ref().is_some_and(|open| open.read_only) {
                    return Err(Refusal::new(
                        crate::gsn_metamodel::EDIT_READ_ONLY,
                        Vec::new(),
                    ));
                }
                // A session on a request replaced is stopped whatever it
                // proposes (RP8); the nodes a proposal reaches are checked
                // once they are known (RP6).
                self.not_stopped(&context, &[])?;
                // Built on another, on that one as the case is now (RS6).
                if let Some(after) = asked.after.clone() {
                    self.settle(Some(&after), true);
                }
                self.agent_propose(of, asked, context)
            }
            Request::ReviewRequest(held, which) => {
                let of = self.of(&context)?;
                let all_nodes = which.all_nodes == Some(true);
                the_active(&held, which)?;
                // The request this session took: a later one stops it until
                // it takes that (RP8). Taking one does not lift a cancel
                // (RP6).
                if let Some(open) = self.open.as_mut() {
                    match &held.asked {
                        Some(asked) => {
                            open.sessions
                                .taken
                                .insert(context.session.to_owned(), asked.id.clone());
                        }
                        None => {
                            open.sessions.taken.remove(context.session);
                        }
                    }
                }
                Ok(Answer::ReviewRequested(
                    self.agent_review_request(of, held, all_nodes),
                ))
            }
        }
    }

    /// What the user asked to be reviewed and the node selected (DL16), as
    /// the shell holds them, each node read on the case: a node removed
    /// since has no identifier, kind or profile. The view's nodes and ACPs'
    /// descriptions are found by id once, as a whole case's request names
    /// every one; a description is marked (AD2 of #847).
    fn agent_review_request(
        &self,
        of: Of,
        held: InApplication,
        all_nodes: bool,
    ) -> ReviewRequested {
        let view = self.open.as_ref().map(|open| &open.view);
        let by_id: std::collections::HashMap<&str, (&af_gsn::view::Node, bool)> = view
            .map(|view| {
                // A node first, as `described` reads them: the later wins.
                let descriptions = view.descriptions.iter().map(|node| (node, true));
                let nodes = view.nodes.iter().map(|node| (node, false));
                descriptions
                    .chain(nodes)
                    .map(|(node, description)| (node.id.as_str(), (node, description)))
                    .collect()
            })
            .unwrap_or_default();
        let catalogue = af_sccg::built_in().ok();
        let requested = |id: &str| {
            let found = by_id.get(id).copied();
            let node = found.map(|(node, _)| node);
            let description = found.is_some_and(|(_, description)| description);
            RequestedNode {
                id: id.to_owned(),
                identifier: node.map(af_gsn::view::Node::shown_identifier),
                kind: node.map(|node| word(&convert::node_kind(node.kind))),
                profile: node
                    .zip(view)
                    .and_then(|(node, view)| af_sccg::role(view, node))
                    .zip(catalogue)
                    .and_then(|(role, catalogue)| af_sccg::profile_of(catalogue, role))
                    .map(|profile| profile.id.clone()),
                description,
                defeated: node.is_some_and(|node| node.defeated),
            }
        };
        let request = held.asked.map(|asked| {
            let nodes: Vec<RequestedNode> = asked.nodes.iter().map(|id| requested(id)).collect();
            let mut profiles: BTreeMap<String, u32> = BTreeMap::new();
            for profile in nodes.iter().filter_map(|node| node.profile.clone()) {
                *profiles.entry(profile).or_default() += 1;
            }
            let listed = all_nodes || nodes.len() <= af_agent::REQUEST_NODES_LISTED;
            Requested {
                count: u32::try_from(nodes.len()).unwrap_or(u32::MAX),
                profiles,
                nodes: if listed { nodes } else { Vec::new() },
                // The page tells the request; its kind is the review's (CR3).
                kind: self.request_kind(&asked.id).to_owned(),
                id: asked.id,
                scope: asked.scope,
                at: asked.at,
            }
        });
        ReviewRequested {
            of,
            request,
            selected: held.selected.map(|id| self.node_ref(&id)),
        }
    }

    /// The kind of the review request `id` as the review holds it, `review`
    /// or `challenge` (CR3); a review's when the review holds none of it.
    fn request_kind(&self, id: &str) -> &'static str {
        let challenge = self.open.as_ref().is_some_and(|open| {
            open.review.requests().iter().any(|request| {
                request.id == id && request.kind == af_review::RequestKind::Challenge
            })
        });
        if challenge { "challenge" } else { "review" }
    }

    /// A group of the editor's commands, previewed or filed as a proposal
    /// stamped with the client (DL9): run on a copy of the case, never on
    /// the case. The commands are read as a report's are (RR2); an id a
    /// command names as `created` is given to a later one that names it.
    fn agent_propose(
        &mut self,
        of: Of,
        asked: af_agent::ProposeRequest,
        context: Context<'_>,
    ) -> Result<Answer, Refusal> {
        // From an earlier state of this opening, made against the case now
        // by AU2's rule (AU6).
        let then = self.state_then(&asked.state, &of.state, context.answerer)?;
        let mut steps = Vec::with_capacity(asked.commands.len());
        // A local name each command gives with `as` (#999).
        let mut names: Vec<Option<String>> = Vec::with_capacity(asked.commands.len());
        for (index, af_agent::ProposedCommand(mut command)) in
            asked.commands.into_iter().enumerate()
        {
            let place = format!("commands.{}", index + 1);
            names.push(match command.remove("as") {
                None => None,
                Some(Value::String(name)) if local_name(&name) => Some(name),
                Some(_) => return Err(refused(codes::ARGUMENT, vec![format!("{place}.as")])),
            });
            command
                .entry("created")
                .or_insert_with(|| Value::Array(Vec::new()));
            let step = af_review::report::read_step(command).map_err(|error| {
                use af_review::report::StepError;
                let arguments = match error {
                    StepError::Unknown(name) => vec![format!("{place}.command"), name],
                    StepError::Malformed => vec![place.clone()],
                    StepError::Missing(field) | StepError::Extra(field) => {
                        vec![format!("{place}.{field}")]
                    }
                };
                refused(codes::ARGUMENT, arguments)
            })?;
            steps.push(step);
        }
        let language = self.language.clone();
        // What its texts are written in, and so what it is made with: the
        // interface language, or the second language the person chose for
        // the session (LG4, LG7, #1322). What is shown stays `language`.
        let writing = self.fallback();
        let (made, added, changed, removed, created, unpublished, reached, described) = {
            let open = self
                .open
                .as_ref()
                .ok_or_else(|| refused(codes::NO_CASE, Vec::new()))?;
            // What a preview says is what filing would do: the finding it
            // answers is checked first.
            open.review
                .answerable(asked.answers.as_deref())
                .map_err(|refusal| Refusal::new(refusal.code, refusal.arguments))?;
            let case = open.session.document();
            // Local names (#999): each `$name` given the id its element has
            // on the case the commands are made on, as copied from a preview.
            let mut steps = open
                .review
                .named(
                    steps,
                    &names,
                    asked.after.as_deref(),
                    then.as_ref(),
                    case,
                    &writing,
                )
                .map_err(|refusal| Refusal::new(refusal.code, refusal.arguments))?;
            // LG7: a text is written in English or the case's second
            // language, read as the page reads them (LG4), and named as the
            // case holds it (`ja` for `ja-JP` in a case that holds `ja`);
            // any other is refused before anything is made. After the local
            // names, so a name's own language is read from the element named.
            // Built on another (AU4), on the case as that one leaves it: it
            // may have given the case its second language (#1439).
            let review_refusal =
                |refusal: af_review::Refusal| Refusal::new(refusal.code, refusal.arguments);
            let left = match asked.after.as_deref() {
                Some(after) => open
                    .review
                    .leaves(after, case, &writing)
                    .map_err(review_refusal)?
                    .pop()
                    .map(|(_, document)| document),
                None => None,
            };
            let written_on = left.as_ref().unwrap_or(case);
            in_the_two_languages(written_on, &mut steps, &writing)?;
            // Built on another (AU4): on the case as that one leaves it. On
            // the one the user has open too, as it is now: an edit of it
            // after this holds this stale until made again (AF-REVIEW-034,
            // #974).
            // SF4: an element of a linked file is cited only as the away
            // dialog cites one, checked against the file read; made again
            // from its record, it is not read again.
            let linked = open.linked.linked();
            for (index, step) in steps.iter().enumerate() {
                if let af_session::Command::AddAway { kind, cites, .. } = &step.command
                    && let Some(refusal) =
                        af_gsn::commands::linked_cite_refused(case, &linked, *kind, cites)
                {
                    return Err(Refusal::new(
                        af_review::COMMAND_REFUSED,
                        vec![(index + 1).to_string(), refusal.code().to_owned()],
                    ));
                }
            }
            drop(linked);
            let (made, base, created, run) = match then {
                Some(then) => {
                    let since = open
                        .review
                        .made_since(&steps, asked.after.as_deref(), &then, case, &writing)
                        .map_err(|not| match not {
                            af_review::NotSince::Refused(refusal) => review_refusal(refusal),
                            af_review::NotSince::Held(held) => {
                                let mut arguments = vec![
                                    asked.state.clone(),
                                    of.state.clone(),
                                    since_word(&held.code),
                                ];
                                arguments.extend(ids_only(&held.code, held.arguments, 0));
                                refused(codes::STATE_CHANGED, arguments)
                            }
                        })?;
                    (since.made, since.on, since.created, since.run)
                }
                None => {
                    let (made, created, run) =
                        af_review::Review::made_run(written_on, &steps, &writing)
                            .map_err(review_refusal)?;
                    (made, left, created, run)
                }
            };
            let on = base.as_ref().unwrap_or(case);
            let on_view = base.as_ref().map(|base| open.linked.view(base, &language));
            let shown_view = open.linked.view(made.document(), &language);
            let on_view = on_view.as_ref().unwrap_or(&open.view);
            // W95 (#742): an element is cleared only where the view with
            // the linked files read draws it away, as the Problems panel
            // offers it: on the case, or on what the proposal it is built
            // on leaves (AU4); made again from its record, the files are
            // not read again, and its accept asks again.
            for (index, step) in steps.iter().enumerate() {
                if let af_session::Command::ClearAwayText { element } = &step.command
                    && on.get(element).is_some()
                    && let Err(refusal) = af_gsn::commands::away_text_clearing(on, on_view, element)
                {
                    return Err(Refusal::new(
                        af_review::COMMAND_REFUSED,
                        vec![(index + 1).to_string(), refusal.code().to_owned()],
                    ));
                }
            }
            // W62 (#1366): the steps were made on a view without the
            // linked files, which draws an away element of one neutral
            // (AF-VIEW-020), so a text of its own was not refused there. Each
            // text a step writes is checked against the view with the files
            // read, as the user's own edit is: of the node on the case, or
            // on what the proposal it is built on leaves, and of the node
            // the proposal leaves, an away element it adds among them, each
            // as its command ran, by the ids `made` or `made_since` gave it.
            // Only where a file is read: without one, the two views draw the
            // same away elements.
            if open.linked.any_read()
                && let Some((index, code)) = crate::own_text_refused(on, on_view, &shown_view, &run)
            {
                return Err(Refusal::new(
                    af_review::COMMAND_REFUSED,
                    vec![(index + 1).to_string(), code.to_owned()],
                ));
            }
            let (added, changed, removed) =
                crate::proposal_changes(on, made.document(), &shown_view, on_view);
            // MX16: what a first public mark narrows, which the application
            // asks the user about first.
            let before = af_gsn::wellformed::unpublished(on, on_view);
            let unpublished: Vec<String> =
                af_gsn::wellformed::unpublished(made.document(), &shown_view)
                    .into_iter()
                    .filter(|id| !before.contains(id))
                    .collect();
            // The nodes it reaches, to stop a proposal on a request the user
            // cancelled (RP6): those it changes or removes, the parent of
            // each it adds, both ends of each line it adds, changes or
            // removes, and the node of the finding it answers.
            let touched = |id: &String| added.contains(id) || changed.contains(id);
            let mut reached: Vec<String> = changed
                .iter()
                .cloned()
                .chain(removed.iter().map(|node| node.id.clone()))
                .chain(
                    shown_view
                        .edges
                        .iter()
                        .filter(|&edge| added.contains(&edge.to))
                        .map(|edge| edge.from.clone()),
                )
                .chain(
                    shown_view
                        .edges
                        .iter()
                        .filter(|&edge| touched(&edge.relationship))
                        .flat_map(|edge| [edge.from.clone(), edge.to.clone()]),
                )
                .chain(
                    on_view
                        .edges
                        .iter()
                        .filter(|&edge| removed.iter().any(|gone| gone.id == edge.relationship))
                        .flat_map(|edge| [edge.from.clone(), edge.to.clone()]),
                )
                .collect();
            reached.extend(
                asked
                    .answers
                    .as_deref()
                    .and_then(|id| open.review.finding(id))
                    .map(|finding| finding.node.clone()),
            );
            // #936: what the status line says of a removal in the
            // application, said to the agent of whatever its commands do.
            let described: Vec<af_agent::DescriptionKept> =
                af_review::kept_descriptions(on, made.document())
                    .into_iter()
                    .map(|(relationship, to)| af_agent::DescriptionKept {
                        code: af_review::DESCRIPTION_KEPT.to_owned(),
                        relationship,
                        to,
                    })
                    .collect();
            (
                made,
                added,
                changed,
                removed,
                created,
                unpublished,
                reached,
                described,
            )
        };
        self.not_stopped(&context, &reached)?;
        let removed: Vec<String> = removed.into_iter().map(|node| node.id).collect();
        // Each local name, to the id of what it stands for (#999).
        let named: BTreeMap<String, String> = names
            .iter()
            .zip(&created)
            .filter_map(|(name, made)| Some((name.clone()?, made.first()?.clone())))
            .collect();
        if asked.preview == Some(true) {
            return Ok(Answer::Proposed(Proposed {
                of,
                proposal: None,
                added,
                changed,
                removed,
                created,
                named,
                unpublished,
                described,
                pattern: None,
            }));
        }
        let answers = asked.answers;
        let reviewer = asked.reviewer;
        let after = asked.after;
        let why = asked.why;
        let result = self.reviewed(|review, case| {
            review
                .propose(
                    case.document,
                    &made,
                    answers.as_deref(),
                    reviewer.as_deref(),
                    context.client,
                    after.as_deref(),
                    why.as_deref(),
                    context.at,
                )
                .map(|proposal| Some(proposal.id.clone()))
        });
        match result {
            contract::ReviewResult::Done { finding, .. } => Ok(Answer::Proposed(Proposed {
                of,
                proposal: finding,
                added,
                changed,
                removed,
                created,
                named,
                unpublished,
                described,
                pattern: None,
            })),
            contract::ReviewResult::Refused { code, arguments } => Err(Refusal { code, arguments }),
        }
    }

    /// The case as it was in `given`, the `state` a `propose` was made
    /// from, when that is an earlier state of this opening than `now`
    /// (AU6); `None` when it is the case now, or a state with the same
    /// document.
    ///
    /// # Errors
    ///
    /// `AF-MCP-006` with the state given, the state now and why
    /// ([`af_agent::since`]): another answerer, another opening, or a state
    /// the history no longer holds.
    fn state_then(
        &self,
        given: &str,
        now: &str,
        answerer: &str,
    ) -> Result<Option<sacm::model::Document>, Refusal> {
        if given == now {
            return Ok(None);
        }
        let refuse = |why: &str| {
            refused(
                codes::STATE_CHANGED,
                vec![given.to_owned(), now.to_owned(), why.to_owned()],
            )
        };
        let session = &self
            .open
            .as_ref()
            .ok_or_else(|| refused(codes::NO_CASE, Vec::new()))?
            .session;
        let revision = given
            .strip_prefix(answerer)
            .and_then(|rest| rest.strip_prefix('.'))
            .ok_or_else(|| refuse(af_agent::since::ANSWERER))?;
        let revision: u32 = revision
            .parse()
            .map_err(|_| refuse(af_agent::since::HISTORY))?;
        // One revision counter runs over every opening of this core: a
        // state before this one's was made of another.
        if revision < session.opened() {
            return Err(refuse(af_agent::since::OPENING));
        }
        let then = session
            .document_at(revision)
            .ok_or_else(|| refuse(af_agent::since::HISTORY))?;
        Ok((then != session.document()).then(|| then.clone()))
    }

    /// Which case an answer is of (MF13).
    ///
    /// # Errors
    ///
    /// `AF-MCP-001` when nothing is open.
    /// Within [`Self::answer`], which has put the case in view.
    fn of(&self, context: &Context<'_>) -> Result<Of, Refusal> {
        let open = self
            .open
            .as_ref()
            .ok_or_else(|| refused(codes::NO_CASE, Vec::new()))?;
        Ok(case_of(context, open, &open.session))
    }

    /// Which case an answer the shell makes is of, outside
    /// [`Self::answer`]: the desktop's to `save_review` (#1129). The same
    /// [`case_of`] of the case's session, which while the user has a
    /// proposal open is put by in its `Proposed` (DL11), where
    /// `case_in_view` takes it from for an answer.
    ///
    /// # Errors
    ///
    /// `AF-MCP-001` when nothing is open.
    pub(crate) fn agent_of(&self, context: &Context<'_>) -> Result<Of, Refusal> {
        let open = self
            .open
            .as_ref()
            .ok_or_else(|| refused(codes::NO_CASE, Vec::new()))?;
        let case = open
            .proposed
            .as_ref()
            .map_or(&open.session, |proposed| &proposed.case);
        Ok(case_of(context, open, case))
    }

    /// Refused when the user stopped the review this call is part of (RP6,
    /// RP8 of `docs/roadmap/review-progress.md`), with AF-MCP-024: `nodes`
    /// are of the request the user cancelled, whichever session asks, until
    /// they ask again; or the session took a request with `review_request`
    /// and the user has asked again since, until it takes the new one. A
    /// session that never took one cannot be told from one on the new
    /// request, and is not refused for it. Reads that are not of a review,
    /// such as `element` and `argument_tree`, are not refused.
    pub(crate) fn not_stopped(
        &self,
        context: &Context<'_>,
        nodes: &[String],
    ) -> Result<(), Refusal> {
        let Some(open) = self.open.as_ref() else {
            return Ok(());
        };
        if let Some((id, cancelled)) = &open.sessions.cancelled
            && nodes.iter().any(|node| cancelled.contains(node))
        {
            return Err(refused(codes::REVIEW_STOPPED, vec![id.clone()]));
        }
        if let Some(taken) = open.sessions.taken.get(context.session) {
            let requests = open.review.requests();
            let at = requests.iter().position(|request| request.id == *taken);
            if let (Some(at), Some(latest)) = (at, requests.last())
                && at + 1 < requests.len()
            {
                return Err(refused(
                    codes::REVIEW_STOPPED,
                    vec![taken.clone(), latest.id.clone()],
                ));
            }
        }
        Ok(())
    }

    /// What the session asking filed in the review it is doing (MF17).
    pub(crate) fn filings(&self, context: &Context<'_>) -> Current {
        self.open
            .as_ref()
            .and_then(|open| open.sessions.filed.get(context.session))
            .map(Filings::current)
            .unwrap_or_default()
    }

    /// The review request the af-mcp session `session` took with
    /// `review_request` (RP8), if it took one: what its calls are for
    /// (step 2 of `docs/roadmap/review-progress.md`).
    pub(crate) fn request_taken(&self, session: &str) -> Option<&str> {
        self.open
            .as_ref()?
            .sessions
            .taken
            .get(session)
            .map(String::as_str)
    }

    /// The review af-mcp saved on a file (`save_review`) ends (MF17): what
    /// it filed is an earlier review's from now on, a prior finding in the
    /// packets of the same session.
    pub fn review_saved_by_agent(&mut self) {
        if let Some(open) = self.open.as_mut() {
            open.sessions.end();
        }
    }

    /// Records what the session filed, once it is filed.
    fn filed_by(&mut self, context: &Context<'_>, filed: impl FnOnce(&mut Filings)) {
        if let Some(open) = self.open.as_mut() {
            filed(
                open.sessions
                    .filed
                    .entry(context.session.to_owned())
                    .or_default(),
            );
        }
    }

    /// The node `id` names, or the ACP's description (R17), marked as one.
    fn node_ref(&self, id: &str) -> NodeRef {
        let (node, description) = self
            .open
            .as_ref()
            .and_then(|open| described(&open.view, id))
            .map_or((None, false), |(node, description)| {
                (Some(node), description)
            });
        NodeRef {
            id: id.to_owned(),
            identifier: node.map(af_gsn::view::Node::shown_identifier),
            kind: node.map(|node| word(&convert::node_kind(node.kind))),
            description,
            defeated: node.is_some_and(|node| node.defeated),
        }
    }

    /// `patterns`: the patterns used in the case, each by its copy, and
    /// those of the library the page told, each by its key (TP15; T8,
    /// #900). af-mcp adds the files of its folders.
    fn agent_patterns(&self, of: Of) -> af_agent::Patterns {
        let in_case = self
            .open
            .as_ref()
            .map(|open| {
                let document = open.session.document();
                af_terms::scope::pattern_packages(document)
                    .into_iter()
                    .map(|package| {
                        let id = package.id().as_str().to_owned();
                        let file = af_gsn::pattern::copy_as_pattern(document, &id)
                            .and_then(|taken| af_gsn::pattern::pattern(&taken, &self.language));
                        listed(Some(id), None, file)
                    })
                    .collect()
            })
            .unwrap_or_default();
        let library = self
            .library
            .iter()
            .map(|kept| {
                let mut entry = listed(
                    None,
                    None,
                    af_gsn::pattern::pattern(&kept.pattern, &self.language),
                );
                entry.library = Some(kept.key.clone());
                entry.source = Some(kept.source.clone());
                entry
            })
            .collect();
        af_agent::Patterns {
            of: Some(of),
            in_case,
            library,
            files: Vec::new(),
            more: false,
        }
    }

    /// `pattern` of a copy the case holds (TP15; T8): what a use of it asks,
    /// by the copy's own ids; or of a pattern of the library the page told,
    /// by its key, with its text (#900). A path is af-mcp's to read:
    /// refused here, as the application is allowed no folder (MF3).
    fn agent_pattern(
        &self,
        of: Of,
        asked: &af_agent::PatternRequest,
    ) -> Result<af_agent::PatternRead, Refusal> {
        let copy = match (&asked.copy, &asked.path, &asked.library) {
            (_, Some(_), _) => return Err(refused(codes::NOT_ALLOWED, Vec::new())),
            (Some(_), None, Some(_)) => {
                return Err(refused(codes::ARGUMENT, vec!["library".to_owned()]));
            }
            (None, None, Some(key)) => return self.library_pattern(of, key),
            (Some(copy), None, None) => copy,
            (None, None, None) => return Err(refused(codes::ARGUMENT, vec!["copy".to_owned()])),
        };
        let open = self
            .open
            .as_ref()
            .ok_or_else(|| refused(codes::NO_CASE, Vec::new()))?;
        let taken =
            af_gsn::pattern::copy_as_pattern(open.session.document(), copy).ok_or_else(|| {
                refused(
                    af_gsn::commands::Refusal::PatternSourceUnknown.code(),
                    vec![copy.clone()],
                )
            })?;
        let mut read = pattern_read(&taken, &self.language)?;
        read.of = Some(of);
        read.copy = Some(copy.clone());
        Ok(read)
    }

    /// `pattern` of the library's pattern `key` (TP15, #900): what a use of
    /// it asks, and its text, which `usePattern` carries as a file's.
    fn library_pattern(&self, of: Of, key: &str) -> Result<af_agent::PatternRead, Refusal> {
        let kept = self
            .library
            .iter()
            .find(|kept| kept.key == key)
            .ok_or_else(|| refused(codes::LIBRARY_UNKNOWN, vec![key.to_owned()]))?;
        let mut read = pattern_read(&kept.pattern, &self.language)?;
        read.of = Some(of);
        read.library = Some(kept.key.clone());
        read.text = Some(kept.text.clone());
        Ok(read)
    }

    /// `propose` of a new pattern (TP18 b; T8): its text read as a pattern
    /// file is opened, previewed as what it says of itself, or filed as a
    /// proposal that changes nothing in the case.
    fn agent_propose_pattern(
        &mut self,
        of: Of,
        asked: af_agent::ProposeRequest,
        context: &Context<'_>,
    ) -> Result<Answer, Refusal> {
        if !asked.commands.is_empty() {
            return Err(refused(codes::ARGUMENT, vec!["commands".to_owned()]));
        }
        if asked.after.is_some() {
            return Err(refused(codes::ARGUMENT, vec!["after".to_owned()]));
        }
        // Made of the case the agent read, as any proposal (MF13): a state
        // of another opening or answerer is refused, though a new pattern
        // changes nothing the case's edits since could touch.
        self.state_then(&asked.state, &of.state, context.answerer)?;
        let text = asked.new_pattern.unwrap_or_default();
        let pattern =
            read_pattern_file(&text).map_err(|refusal| refused(refusal.code(), Vec::new()))?;
        let summary = pattern_summary(&pattern, &self.language);
        if summary.is_none() && af_gsn::lines::too_many(&pattern) {
            let code = af_gsn::commands::Refusal::PatternLines.code();
            return Err(refused(code, Vec::new()));
        }
        if let Some(open) = self.open.as_ref() {
            open.review
                .answerable(asked.answers.as_deref())
                .map_err(|refusal| Refusal::new(refusal.code, refusal.arguments))?;
        }
        let proposed = |proposal| Proposed {
            of: of.clone(),
            proposal,
            added: Vec::new(),
            changed: Vec::new(),
            removed: Vec::new(),
            created: Vec::new(),
            named: BTreeMap::new(),
            unpublished: Vec::new(),
            described: Vec::new(),
            pattern: summary.clone(),
        };
        if asked.preview == Some(true) {
            return Ok(Answer::Proposed(proposed(None)));
        }
        let answers = asked.answers;
        let reviewer = asked.reviewer;
        let why = asked.why;
        let result = self.reviewed(|review, _| {
            review
                .propose_pattern(
                    &text,
                    answers.as_deref(),
                    reviewer.as_deref(),
                    context.client,
                    why.as_deref(),
                    context.at,
                )
                .map(|proposal| Some(proposal.id.clone()))
        });
        match result {
            contract::ReviewResult::Done { finding, .. } => Ok(Answer::Proposed(proposed(finding))),
            contract::ReviewResult::Refused { code, arguments } => Err(Refusal { code, arguments }),
        }
    }

    fn overview(&mut self, of: Of) -> Result<Overview, Refusal> {
        // Each by its name, its class and, when named, its id, which
        // propose names it by; and one held in an argument package by the
        // id of that package (MX21 a).
        let rows = self.packages();
        let packages = rows
            .into_iter()
            .map(|package| {
                let holder = self.open.as_ref().and_then(|open| {
                    open.session
                        .document()
                        .get(&package.id)
                        .and_then(|element| element.parent())
                        .filter(|holder| holder.kind() == sacm::model::ElementKind::ArgumentPackage)
                        .map(|holder| holder.id().as_str().to_owned())
                });
                let named = match package.name.filter(|name| !name.trim().is_empty()) {
                    Some(name) => format!("{name} ({}, id {}", package.kind, package.id),
                    None => format!("{} ({}", package.id, package.kind),
                };
                let held = match holder {
                    Some(holder) => format!(", in {holder})"),
                    None => ")".to_owned(),
                };
                af_agent::Count {
                    name: format!("{named}{held}"),
                    count: package.elements,
                }
            })
            .collect();
        let problems = self
            .problems()
            .map(|problems| problems.problems)
            .unwrap_or_default();
        let open = self
            .open
            .as_ref()
            .ok_or_else(|| refused(codes::NO_CASE, Vec::new()))?;
        let mut nodes: Vec<af_agent::Count> = Vec::new();
        let mut away: Vec<af_agent::Count> = Vec::new();
        for node in &open.view.nodes {
            let kind = word(&convert::node_kind(node.kind));
            if node.away.is_some() {
                tally(&mut away, &kind);
            }
            tally(&mut nodes, &kind);
        }
        let mut by_severity: Vec<af_agent::Count> = Vec::new();
        for problem in &problems {
            let severity = word(&problem.severity);
            match by_severity.iter_mut().find(|count| count.name == severity) {
                Some(count) => count.count += 1,
                None => by_severity.push(af_agent::Count {
                    name: severity,
                    count: 1,
                }),
            }
        }
        let findings = open.review.findings();
        let open_findings = findings
            .iter()
            .filter(|finding| finding.is_open_in(&open.view))
            .count();
        let (architecture, contracts) =
            modules_overview(open.session.document(), &open.view, &self.language);
        let languages = af_terms::text::languages(open.session.document());
        let own = af_terms::text::own_languages(open.session.document());
        Ok(Overview {
            of,
            packages,
            architecture,
            contracts,
            nodes,
            away,
            problems: by_severity,
            findings_open: crate::count(open_findings),
            findings_resolved: crate::count(findings.len() - open_findings),
            // A node challenged with nothing found (CR6) is a mark too, and
            // a pass assessed one guideline at a time.
            marks: crate::count(
                open.review.marks().len()
                    + open.review.challenge_marks().len()
                    + open.review.assessed_passes().len(),
            ),
            proposals: crate::count(open.review.proposals().len()),
            language: af_terms::text::read_language(&languages, &own, &self.language)
                .map(str::to_owned),
            languages,
            edit_languages: {
                // With the second language the person chose for the session
                // (#1322), which the agent's writes may then be in.
                let two =
                    af_terms::text::EditLanguages::of(open.session.document(), &self.fallback());
                std::iter::once(two.english).chain(two.second).collect()
            },
            pattern: summary_of(open.session.document(), &open.view, &self.language),
        })
    }

    /// The review's findings and marks, of `node` or all, but for those of
    /// `current`, the review the session is doing (MF17).
    fn agent_findings(&self, node: Option<&str>, current: &Current) -> (Vec<Finding>, Vec<Mark>) {
        let (Some(open), Ok(catalogue)) = (self.open.as_ref(), af_sccg::built_in()) else {
            return (Vec::new(), Vec::new());
        };
        let case = af_review::Case {
            document: open.session.document(),
            view: &open.view,
            catalogue,
        };
        let state = |state: af_review::State| match state {
            af_review::State::Current => "current",
            af_review::State::Stale(_) => "stale",
            af_review::State::Orphaned => "orphaned",
        };
        let findings = open
            .review
            .findings()
            .iter()
            .filter(|finding| node.is_none_or(|node| finding.node == node))
            .filter(|finding| !current.findings.contains(&finding.id))
            .map(|finding| {
                let (outcome, counter_goal) = outcome_words(finding, &open.view);
                Finding {
                    id: finding.id.clone(),
                    node: self.node_ref(&finding.node),
                    guidelines: finding.guidelines.clone(),
                    pass: finding.pass.clone(),
                    problem: finding.problem.clone(),
                    repair: finding.repair.clone(),
                    // A challenge recorded whose counter goal is gone is
                    // open again, as the user sees it (CR7).
                    status: match finding.status {
                        af_review::Status::Withdrawn { .. } => "withdrawn",
                        _ if finding.is_open_in(&open.view) => "open",
                        _ => "resolved",
                    }
                    .to_owned(),
                    state: state(open.review.state(case, finding)).to_owned(),
                    reviewer: finding.reviewer.clone(),
                    client: finding.client.clone(),
                    doubt: finding.doubt.map(|doubt| doubt_word(doubt).to_owned()),
                    outcome,
                    counter_goal,
                    counter_goal_gone: finding.recorded_gone(&open.view),
                    no_longer_applies: finding.no_longer_applies.as_ref().map(|said| {
                        af_agent::SaidNoLonger {
                            reason: said.reason.clone(),
                            at: said.at,
                            client: said.client.clone(),
                            reviewer: said.by.clone(),
                        }
                    }),
                }
            })
            .collect();
        let marks = open
            .review
            .marks()
            .iter()
            .filter(|mark| node.is_none_or(|node| mark.node == node))
            .filter(|mark| !current.has_mark(mark))
            .map(|mark| Mark {
                node: self.node_ref(&mark.node),
                pass: mark.pass.clone(),
                state: state(open.review.mark_state(case, mark)).to_owned(),
                client: mark.client.clone(),
                packet: mark.packet,
                challenge: false,
            })
            .chain(
                open.review
                    .challenge_marks()
                    .iter()
                    .filter(|mark| node.is_none_or(|node| mark.node == node))
                    .filter(|mark| !current.has_challenge_mark(mark))
                    .map(|mark| Mark {
                        node: self.node_ref(&mark.node),
                        pass: None,
                        state: state(open.review.challenge_mark_state(case, mark)).to_owned(),
                        client: mark.client.clone(),
                        packet: None,
                        challenge: true,
                    }),
            )
            .collect();
        (findings, marks)
    }

    /// The review's assessments (D3), of `node` or all, but for those of
    /// `current`, the review the session is doing (MF17).
    fn agent_assessments(&self, node: Option<&str>, current: &Current) -> Vec<Assessment> {
        let (Some(open), Ok(catalogue)) = (self.open.as_ref(), af_sccg::built_in()) else {
            return Vec::new();
        };
        let case = af_review::Case {
            document: open.session.document(),
            view: &open.view,
            catalogue,
        };
        open.review
            .assessments()
            .iter()
            .zip(
                open.review
                    .assessment_states(case, open.review.assessments()),
            )
            .filter(|(each, _)| node.is_none_or(|node| each.node == node))
            .filter(|(each, _)| !current.has_assessment(each))
            .map(|(each, state)| Assessment {
                node: self.node_ref(&each.node),
                pass: each.pass.clone(),
                guideline: each.guideline.clone(),
                code: each.code.word().to_owned(),
                cannot_judge: each
                    .cannot_judge
                    .as_ref()
                    .map(|stopped| af_agent::CannotJudge {
                        package: stopped.package.clone(),
                        state: stopped.state.clone(),
                        reason: stopped.reason.clone(),
                    }),
                state: match state {
                    af_review::State::Current => "current",
                    af_review::State::Stale(_) => "stale",
                    af_review::State::Orphaned => "orphaned",
                }
                .to_owned(),
                client: each.client.clone(),
                packet: each.packet,
            })
            .collect()
    }

    /// The problem list as an agent reads it, but for the findings of
    /// `current` (MF17).
    fn agent_problem_rows(&mut self, current: &Current) -> Vec<Problem> {
        self.problems()
            .map(|problems| problems.problems)
            .unwrap_or_default()
            .into_iter()
            .filter(|problem| !current.has_problem(problem))
            .map(|problem: contract::Problem| Problem {
                code: problem.code,
                severity: word(&problem.severity),
                source: word(&problem.source),
                template: problem.template,
                elements: problem
                    .elements
                    .into_iter()
                    .map(|element| element.id)
                    .collect(),
                arguments: problem
                    .arguments
                    .iter()
                    .map(|argument| Argument {
                        name: argument.name.clone(),
                        value: argument_value(&argument.value),
                    })
                    .collect(),
                meaning: None,
            })
            .collect()
    }

    /// `cited_file` (#1025): the location the Solution or Context `asked`
    /// names cites, for the shell that has files to read: of the resource
    /// named, or of the only one it cites with a location. An away
    /// solution or context gives the location of the element it repeats.
    /// A web address is refused here, before anything is asked of the
    /// user: nothing on this computer is read for it.
    fn agent_cited(
        &self,
        of: Of,
        asked: &af_agent::CitedFileRequest,
    ) -> Result<af_agent::CitedLocation, Refusal> {
        let open = self
            .open
            .as_ref()
            .ok_or_else(|| refused(codes::NO_CASE, Vec::new()))?;
        let id = asked.node.as_str();
        if linked_element(open.case().document(), id) {
            return Err(refused(codes::LINKED_ELEMENT, vec![id.to_owned()]));
        }
        let node = open
            .view
            .nodes
            .iter()
            .find(|node| node.id == id)
            .ok_or_else(|| refused(af_review::NODE_UNKNOWN, vec![id.to_owned()]))?;
        if !matches!(
            node.kind,
            af_gsn::view::NodeKind::Solution | af_gsn::view::NodeKind::Context
        ) {
            return Err(refused(codes::CITES_NO_FILE, vec![id.to_owned()]));
        }
        let document = open.session.document();
        // An away element's location is that of the element it repeats;
        // one of a linked file is not this case's to read (SF6).
        let source = match &node.away {
            Some(away) if document.get(&away.cites).is_none() => {
                return Err(refused(codes::LINKED_ELEMENT, vec![away.cites.clone()]));
            }
            Some(away) => away.cites.as_str(),
            None => id,
        };
        // The Resources it cites, each once, in order, with a location in
        // the language the case is read in, as the evidence register reads
        // a Solution's (V4).
        let mut seen = HashSet::new();
        let locations: Vec<(String, String)> = document
            .get(source)
            .map(|element| element.references(sacm::model::ReferenceEnd::ReferencedArtifactElement))
            .unwrap_or_default()
            .iter()
            .filter(|cited| seen.insert(cited.as_str().to_owned()))
            .filter_map(|cited| document.get(cited.as_str()))
            .filter(|cited| cited.kind() == sacm::model::ElementKind::Resource)
            .filter_map(|resource| {
                let values = resource.location()?;
                let text = af_terms::text::in_language(document, values.values(), &self.language)?;
                let text = text.trim();
                (!text.is_empty()).then(|| (resource.id().as_str().to_owned(), text.to_owned()))
            })
            .collect();
        let (resource, location) = match &asked.resource {
            Some(named) => locations
                .into_iter()
                .find(|(resource, _)| resource == named)
                .ok_or_else(|| refused(codes::NO_LOCATION, vec![id.to_owned(), named.clone()]))?,
            None if locations.len() > 1 => {
                let mut arguments = vec![id.to_owned()];
                arguments.extend(locations.into_iter().map(|(resource, _)| resource));
                return Err(refused(codes::SEVERAL_LOCATIONS, arguments));
            }
            None => locations
                .into_iter()
                .next()
                .ok_or_else(|| refused(codes::NO_LOCATION, vec![id.to_owned()]))?,
        };
        if af_agent::is_web_address(&location) {
            return Err(refused(codes::WEB_ADDRESS, vec![id.to_owned(), resource]));
        }
        Ok(af_agent::CitedLocation {
            of,
            node: id.to_owned(),
            resource,
            location,
            folder: None,
        })
    }

    /// A node as an agent reads it: its findings, marks and problems but
    /// for what the session filed (MF17).
    fn agent_element(&mut self, of: Of, id: &str, current: &Current) -> Result<Answer, Refusal> {
        let problems: Vec<Problem> = self
            .agent_problem_rows(current)
            .into_iter()
            .filter(|problem| problem.elements.iter().any(|element| element == id))
            .collect();
        let (findings, marks) = self.agent_findings(Some(id), current);
        let assessments = self.agent_assessments(Some(id), current);
        let open = self
            .open
            .as_ref()
            .ok_or_else(|| refused(codes::NO_CASE, Vec::new()))?;
        // SF6: an element of a linked file is not this case's to read.
        if linked_element(open.case().document(), id) {
            return Err(refused(codes::LINKED_ELEMENT, vec![id.to_owned()]));
        }
        // An ACP's description is read as a node (AD1 of #847): no line
        // reaches it (R17).
        let (node, _) = described(&open.view, id)
            .ok_or_else(|| refused(af_review::NODE_UNKNOWN, vec![id.to_owned()]))?;
        let line = |edge: &af_gsn::view::Edge, other: &str| Line {
            kind: word(&convert::edge_kind(edge.kind)),
            node: self.node_ref(other),
            relationship: edge.relationship.clone(),
            multiplicity: edge.multiplicity.as_ref().map(multiplicity),
            defeated: edge.defeated,
            // #940: what the diagram does not draw (AF-VIEW-008).
            declaration: af_gsn::commands::line_declaration(
                open.session.document(),
                &edge.relationship,
            )
            .and_then(|(declared, replaced)| {
                if declared == sacm::model::AssertionDeclaration::Defeated {
                    replaced
                } else {
                    Some(declared)
                }
            })
            .filter(|declared| *declared != sacm::model::AssertionDeclaration::Asserted)
            .map(|declared| declared.as_str().to_owned()),
            description: af_terms::text::in_language(
                open.session.document(),
                &af_gsn::commands::text_values(
                    open.session.document(),
                    &edge.relationship,
                    af_gsn::commands::TextField::Statement,
                ),
                &self.language,
            )
            .filter(|text| !text.is_empty())
            .map(str::to_owned),
        };
        let above = open
            .view
            .edges
            .iter()
            .filter(|edge| edge.to == id && !edge.to_relationship)
            .map(|edge| line(edge, &edge.from))
            .collect();
        let below = open
            .view
            .edges
            .iter()
            .filter(|edge| edge.from == id && !edge.to_relationship)
            .map(|edge| line(edge, &edge.to))
            .collect();
        let acp = |acp: &af_gsn::view::Acp| Acp {
            relationship: acp.relationship.clone(),
            kind: open
                .view
                .edges
                .iter()
                .find(|edge| {
                    edge.relationship == acp.relationship
                        && edge.from == acp.from
                        && edge.to == acp.to
                })
                .map(|edge| word(&convert::edge_kind(edge.kind)))
                .unwrap_or_default(),
            from: acp.from.clone(),
            to: acp.to.clone(),
            claim: acp.claim.clone(),
            label: acp.label.clone(),
            description: open
                .view
                .descriptions
                .iter()
                .any(|description| description.id == acp.claim),
        };
        let acps = open
            .view
            .acps
            .iter()
            .filter(|each| each.from == id || each.to == id)
            .map(acp)
            .collect();
        // A confidence claim: the ACPs that show it (GSN v3 §1:5, E11).
        let acp_of = open
            .view
            .acps
            .iter()
            .filter(|each| each.claim == id)
            .map(acp)
            .collect();
        // A11: the ACPs whose confidence argument it is part of.
        let confidence_for =
            open.view
                .confidence
                .iter()
                .find(|entry| entry.id == id)
                .map(|entry| {
                    entry
                        .acps
                        .iter()
                        .filter_map(|(relationship, claim)| {
                            open.view.acps.iter().find(|each| {
                                &each.relationship == relationship && &each.claim == claim
                            })
                        })
                        .map(acp)
                        .collect()
                })
                .unwrap_or_default();
        // What a Solution cites, as the evidence register reads it.
        let evidence = (node.kind == af_gsn::view::NodeKind::Solution)
            .then(|| {
                af_registers::evidence::evidence(
                    open.session.document(),
                    &open.view,
                    &self.language,
                )
                .into_iter()
                .find(|row| row.id == id)
            })
            .flatten()
            .map(|row| af_agent::Cites {
                resources: row
                    .locations
                    .into_iter()
                    .map(|location| af_agent::CitedResource {
                        id: location.resource,
                        location: location.text,
                    })
                    .collect(),
                artifacts: row
                    .artifacts
                    .into_iter()
                    .map(|artifact| af_agent::CitedArtifact {
                        id: artifact.artifact,
                        name: artifact.name,
                        version: artifact.version,
                        date: artifact.date,
                        owner: artifact.owner,
                        status: artifact.status,
                        covers: artifact
                            .covers
                            .into_iter()
                            .map(|covered| af_agent::CoveredInput {
                                key: covered.key,
                                name: covered.name,
                                version: covered.version,
                            })
                            .collect(),
                    })
                    .collect(),
            });
        // A pattern's tokens (TP18): what an instance replaces, with the
        // parameter that declares each. A case's braces are plain text, and
        // an away element's or a reference's texts are not its own.
        let document = open.session.document();
        let tokens = if af_gsn::pattern::is_pattern(document)
            && node.away.is_none()
            && node.reference.is_none()
        {
            af_gsn::parameters::node_tokens(document, id)
                .into_iter()
                .map(|token| {
                    let declared = af_gsn::parameters::declared(document, &token, &self.language);
                    af_agent::NodeToken {
                        term: declared.as_ref().map(|parameter| parameter.id.clone()),
                        definition: declared.and_then(|parameter| parameter.definition),
                        token,
                    }
                })
                .collect()
        } else {
            Vec::new()
        };
        // Its further descriptions (#1364), each read as T3 reads the
        // statement; an away element's are the cited element's (W62).
        // Each keeps its place, one with no text as an empty one.
        let texts_of = node.away.as_ref().map_or(id, |away| away.cites.as_str());
        let further_descriptions = af_gsn::commands::further_descriptions(document, texts_of)
            .iter()
            .map(|values| {
                af_terms::text::in_language(document, values, &self.language)
                    .unwrap_or_default()
                    .to_owned()
            })
            .collect();
        Ok(Answer::Element(Box::new(Element {
            of,
            node: self.node_ref(id),
            name: node.name.clone(),
            statement: node.statement.clone(),
            further_descriptions,
            undeveloped: node.undeveloped,
            defeated: node.defeated,
            supported_by_contract: node.supported_by_contract,
            uninstantiated: node.uninstantiated,
            public: node.public,
            public_in: self.open.as_ref().map_or_else(Vec::new, |open| {
                let document = open.session.document();
                let modules = af_gsn::commands::public_modules(document, id);
                if modules.len() < 2 {
                    return Vec::new();
                }
                modules
                    .iter()
                    .map(sacm::model::ElementId::as_str)
                    .filter(|module| af_gsn::commands::is_public_in(document, id, module))
                    .map(|module| af_agent::Names {
                        id: module.to_owned(),
                        name: af_gsn::view::module_identifier(document, module)
                            .unwrap_or_else(|| module.to_owned()),
                    })
                    .collect()
            }),
            above,
            below,
            acps,
            acp_of,
            confidence_for,
            problems,
            findings,
            marks,
            assessments,
            evidence,
            away: node.away.as_ref().map(away),
            names: node.reference.as_ref().map(names),
            contract_module: node.contract.as_deref().and_then(|contract| {
                let open = self.open.as_ref()?;
                Some(contract_module(open.session.document(), contract))
            }),
            tokens,
        })))
    }

    fn agent_tree(&self, of: Of, asked: af_agent::TreeRequest) -> Result<Tree, Refusal> {
        let depth = asked.depth.unwrap_or(3);
        if !(1..=af_agent::MAX_DEPTH).contains(&depth) {
            return Err(refused(
                codes::ARGUMENT,
                vec!["depth".to_owned(), depth.to_string()],
            ));
        }
        let (rows, placed) = self
            .outline_placed()
            .map(|(outline, placed)| (outline.rows, placed))
            .unwrap_or_default();
        let (start, base) = match asked.from.as_deref() {
            None => (0, 0),
            Some(from) => {
                let at = rows
                    .iter()
                    .position(|row| row.id == from && !row.reference)
                    .ok_or_else(|| {
                        // An ACP's description is in no outline (R17).
                        self.open.as_ref().map_or_else(
                            || refused(af_review::NODE_UNKNOWN, vec![from.to_owned()]),
                            |open| {
                                let refusal = af_review::not_a_node(&open.view, from);
                                Refusal::new(refusal.code, refusal.arguments)
                            },
                        )
                    })?;
                (at, rows[at].level.saturating_sub(1))
            }
        };
        // The marks the diagram draws on a node and on the line into it,
        // looked up once for every row.
        let view = self.open.as_ref().map(|open| &open.view);
        let uninstantiated: HashSet<&str> = view
            .into_iter()
            .flat_map(|view| &view.nodes)
            .filter(|node| node.uninstantiated)
            .map(|node| node.id.as_str())
            .collect();
        let public: HashSet<&str> = view
            .into_iter()
            .flat_map(|view| &view.nodes)
            .filter(|node| node.public)
            .map(|node| node.id.as_str())
            .collect();
        let by_contract: HashSet<&str> = view
            .into_iter()
            .flat_map(|view| &view.nodes)
            .filter(|node| node.supported_by_contract)
            .map(|node| node.id.as_str())
            .collect();
        // GSN's cross on the line that puts a row under the row above it
        // (DF10): the line the diagram places it by, or a reference's.
        let line_defeated = |index: usize| {
            placed
                .get(index)
                .copied()
                .flatten()
                .zip(view)
                .and_then(|(edge, view)| view.edges.get(edge))
                .is_some_and(|edge| edge.defeated)
        };
        let aways: HashMap<&str, &af_gsn::view::Away> = view
            .into_iter()
            .flat_map(|view| &view.nodes)
            .filter_map(|node| Some((node.id.as_str(), node.away.as_ref()?)))
            .collect();
        let references: HashMap<&str, &af_gsn::view::Reference> = view
            .into_iter()
            .flat_map(|view| &view.nodes)
            .filter_map(|node| Some((node.id.as_str(), node.reference.as_ref()?)))
            .collect();
        let contracts: HashMap<&str, &str> = view
            .into_iter()
            .flat_map(|view| &view.nodes)
            .filter_map(|node| Some((node.id.as_str(), node.contract.as_deref()?)))
            .collect();
        // Each contract module's names once, not once a row: they are read
        // off the whole document.
        let mut contract_names: HashMap<&str, af_agent::Names> = HashMap::new();
        if let Some(open) = self.open.as_ref() {
            for contract in contracts.values() {
                contract_names
                    .entry(contract)
                    .or_insert_with(|| contract_module(open.session.document(), contract));
            }
        }
        let mut balls: HashMap<&str, &af_gsn::view::Multiplicity> = HashMap::new();
        for edge in view.into_iter().flat_map(|view| &view.edges) {
            if let (false, Some(ball)) = (edge.to_relationship, &edge.multiplicity) {
                balls.entry(edge.to.as_str()).or_insert(ball);
            }
        }
        let waiting = Waiting::new(self.open.as_ref());
        // A challenger, or a node joined by a neutral line, is listed again
        // under what it points at only so that the canvas reaches its line
        // (#1291): the tree lists a second parent's premise or context
        // again, as it did, and these where they are drawn.
        let drawn_only = |row: &contract::OutlineRow| {
            row.reference
                && !matches!(
                    row.relation,
                    Some(
                        contract::OutlineRelation::Supports
                            | contract::OutlineRelation::InContextOf
                    )
                )
        };
        // A node under itself, or again under a parent that lists it, is in
        // the outline only for the canvas too: left out, as before. Judged
        // among the rows the tree may list, so that a challenge's row, left
        // out, does not take the place of a context's between the same two
        // nodes. A reference lists nothing under it, so leaving one out
        // moves no other row.
        let mut left_out: Vec<bool> = rows.iter().map(drawn_only).collect();
        let kept: Vec<usize> = (0..rows.len()).filter(|&index| !left_out[index]).collect();
        let again = af_layout::repeated(kept.iter().map(|&index| {
            let row = &rows[index];
            (row.id.as_str(), row.level as usize, row.reference)
        }));
        for (&index, again) in kept.iter().zip(again) {
            left_out[index] = again;
        }
        let mut chosen: Vec<TreeRow> = Vec::new();
        for (index, row) in rows.iter().enumerate().skip(start) {
            if index > start && asked.from.is_some() && row.level <= base + 1 {
                break;
            }
            // The start is level 1; `depth` levels below it.
            if row.level > base + 1 + depth {
                continue;
            }
            if left_out[index] {
                continue;
            }
            // The text as the navigator shows it, and the statement beside
            // it where the text is a name (MF16). A name is compared with
            // the identifier itself, not `[Module]G1` (MX22).
            let bare = row
                .module
                .as_deref()
                .and_then(|module| row.identifier.strip_prefix(&format!("[{module}]")))
                .unwrap_or(&row.identifier);
            let (said, statement) = match row.name.as_deref() {
                Some(name) if !name.trim().is_empty() && name.trim() != bare.trim() => {
                    (Some(name.to_owned()), row.statement.clone())
                }
                _ => (row.statement.clone(), None),
            };
            chosen.push(TreeRow {
                node: self.node_ref(&row.id),
                level: row.level - base,
                text: said,
                statement: statement.filter(|statement| !statement.trim().is_empty()),
                reference: row.reference,
                // The start row of a tree from a node has no row above it.
                line_defeated: !(asked.from.is_some() && index == start) && line_defeated(index),
                uninstantiated: uninstantiated.contains(row.id.as_str()),
                supported_by_contract: by_contract.contains(row.id.as_str()),
                public: public.contains(row.id.as_str()),
                multiplicity: balls.get(row.id.as_str()).map(|ball| multiplicity(ball)),
                away: aways.get(row.id.as_str()).map(|repeated| away(repeated)),
                names: references.get(row.id.as_str()).map(|named| names(named)),
                contract_module: contracts
                    .get(row.id.as_str())
                    .and_then(|contract| contract_names.get(contract).cloned()),
                proposals_waiting: waiting.under(&row.id),
            });
        }
        let (rows, next) = page(
            "argument_tree",
            &chosen,
            asked.limit,
            asked.cursor.as_deref(),
            &of.state,
        )?;
        Ok(Tree { of, rows, next })
    }

    fn agent_problems(
        &mut self,
        of: Of,
        asked: af_agent::ProblemsRequest,
    ) -> Result<Problems, Refusal> {
        // A word no problem has is refused (#592): filtered by it, the list
        // would be empty, and read as no such problem.
        for (argument, given, known) in [
            ("severity", &asked.severity, severity_words()),
            ("source", &asked.source, source_words()),
        ] {
            if let Some(unknown) = given.iter().flatten().find(|word| !known.contains(word)) {
                return Err(refused(
                    codes::ARGUMENT,
                    vec![argument.to_owned(), unknown.clone()],
                ));
            }
        }
        let rows: Vec<Problem> = self
            .agent_problem_rows(&Current::default())
            .into_iter()
            .filter(|problem| {
                asked
                    .severity
                    .as_ref()
                    .is_none_or(|wanted| wanted.contains(&problem.severity))
                    && asked
                        .source
                        .as_ref()
                        .is_none_or(|wanted| wanted.contains(&problem.source))
            })
            .collect();
        let (rows, next) = page(
            "problems",
            &rows,
            asked.limit,
            asked.cursor.as_deref(),
            &of.state,
        )?;
        Ok(Problems { of, rows, next })
    }

    /// The whole review, what the session filed with the rest: the
    /// reviewing agent's, not its pass reviewers' (DI6).
    /// Each proposal of the review as an agent reads it, against the case
    /// now (AU3): its ids now, why it is stale, who decided it and how.
    fn agent_proposals(&self) -> Vec<Proposal> {
        let Some(open) = self.open.as_ref() else {
            return Vec::new();
        };
        // Each case a proposal was made against compared with the case once.
        let now = open.review.case_now(open.session.document());
        open.review
            .proposals()
            .iter()
            .map(|proposal| Proposal {
                id: proposal.id.clone(),
                answers: proposal.answers.clone(),
                status: match proposal.status {
                    af_review::ProposalStatus::Open => "open",
                    af_review::ProposalStatus::Accepted { .. } => "accepted",
                    af_review::ProposalStatus::Rejected { .. } => "rejected",
                }
                .to_owned(),
                // Whether it still runs on the case is asked of one that
                // waits (PP2): once decided, the case is no longer the one it
                // was made against, and that says nothing of it (#973).
                state: match proposal.status {
                    af_review::ProposalStatus::Open => {
                        match open.review.state_now(proposal, &now) {
                            af_review::ProposalState::Current => "current",
                            af_review::ProposalState::Stale => "stale",
                        }
                    }
                    _ => "decided",
                }
                .to_owned(),
                commands: proposal
                    .steps
                    .iter()
                    .map(|step| {
                        serde_json::to_value(&step.command)
                            .ok()
                            .and_then(|value| {
                                value
                                    .get("command")
                                    .and_then(Value::as_str)
                                    .map(str::to_owned)
                            })
                            .unwrap_or_default()
                    })
                    .collect(),
                client: proposal.client.clone(),
                created: proposal
                    .steps
                    .iter()
                    .flat_map(|step| step.created.iter().cloned())
                    .filter(|id| !af_review::proposal::stands_in(id))
                    .collect(),
                renamed: proposal
                    .renamed
                    .iter()
                    .filter(|pair| !af_review::proposal::stands_in(&pair.is))
                    .map(|pair| af_agent::Renamed {
                        was: pair.was.clone(),
                        is: pair.is.clone(),
                        was_identifier: pair.was_identifier.clone(),
                        is_identifier: pair.is_identifier.clone(),
                    })
                    .collect(),
                // Only while it holds: undone back, it is current (PP2).
                stale_reason: open.review.stale_reason_now(proposal, &now).map(|held| {
                    af_agent::Reason {
                        arguments: ids_only(&held.code, held.arguments, 1),
                        code: held.code,
                        meaning: None,
                    }
                }),
                after: proposal.after.clone(),
                why: proposal.why.clone(),
                decided_by: match &proposal.status {
                    af_review::ProposalStatus::Open => None,
                    af_review::ProposalStatus::Accepted { by, .. }
                    | af_review::ProposalStatus::Rejected { by, .. } => by.clone(),
                },
                note: match &proposal.status {
                    af_review::ProposalStatus::Rejected { note, .. } => note.clone(),
                    _ => None,
                },
                new_pattern: proposal
                    .pattern
                    .as_deref()
                    .and_then(|text| read_pattern_file(text).ok())
                    .and_then(|pattern| pattern_summary(&pattern, &self.language)),
            })
            .collect()
    }

    fn agent_review(
        &self,
        of: Of,
        asked: af_agent::ReviewRequest,
        since: String,
    ) -> Result<Review, Refusal> {
        let (findings, marks) = self.agent_findings(None, &Current::default());
        let assessments = self.agent_assessments(None, &Current::default());
        let open = self
            .open
            .as_ref()
            .ok_or_else(|| refused(codes::NO_CASE, Vec::new()))?;
        let proposals = self.agent_proposals();
        // One sequence, findings then marks then assessments then
        // proposals, paged together.
        #[derive(Clone)]
        enum Item {
            Finding(Box<Finding>),
            Mark(Mark),
            Assessment(Box<Assessment>),
            Proposal(Box<Proposal>),
            Snapshot(Value),
        }
        let items: Vec<Item> = findings
            .into_iter()
            .map(|finding| Item::Finding(Box::new(finding)))
            .chain(marks.into_iter().map(Item::Mark))
            .chain(
                assessments
                    .into_iter()
                    .map(|each| Item::Assessment(Box::new(each))),
            )
            .chain(
                proposals
                    .into_iter()
                    .map(|proposal| Item::Proposal(Box::new(proposal))),
            )
            .chain(
                open.review
                    .snapshots()
                    .iter()
                    .map(|s| Item::Snapshot(serde_json::json!(s))),
            )
            .collect();
        // The review moves as findings are filed: its cursor is of the
        // review's revision too, so a page after a filing is read again.
        let review_state = format!("{}.r{}", of.state, open.review.revision());
        let (shown, next) = page(
            "review",
            &items,
            asked.limit,
            asked.cursor.as_deref(),
            &review_state,
        )?;
        let different_data = af_sccg::built_in().map_or_else(
            |_| Vec::new(),
            |catalogue| {
                let case = af_review::Case {
                    document: open.session.document(),
                    view: &open.view,
                    catalogue,
                };
                let data = open.review.packet_data();
                (open.review.coverages(case, &[]).iter())
                    .filter(|(_, _, passes)| data.differ(passes))
                    .map(|(node, _, _)| self.node_ref(node))
                    .collect()
            },
        );
        let mut answer = Review {
            of,
            sccg_version: af_sccg::built_in()
                .map(|catalogue| catalogue.sccg_version.clone())
                .unwrap_or_default(),
            findings: Vec::new(),
            marks: Vec::new(),
            assessments: Vec::new(),
            snapshots: Vec::new(),
            different_data,
            proposals: Vec::new(),
            next,
            since,
        };
        for item in shown {
            match item {
                Item::Finding(finding) => answer.findings.push(*finding),
                Item::Mark(mark) => answer.marks.push(mark),
                Item::Assessment(each) => answer.assessments.push(*each),
                Item::Snapshot(s) => answer.snapshots.push(s),
                Item::Proposal(proposal) => answer.proposals.push(*proposal),
            }
        }
        Ok(answer)
    }

    /// The packet of `node`, its history but for what the session filed
    /// (V29, MF17); of one pass, or its passes alone, when asked (#807).
    fn agent_packet(
        &self,
        of: Of,
        asked: &af_agent::PacketRequest,
        current: &Current,
    ) -> Result<Answer, Refusal> {
        let node = asked.node.as_str();
        let (mut whole, reference) = self.packet_read(
            &of,
            node,
            asked.intent.as_deref(),
            asked.pass.as_deref(),
            current,
        )?;
        if asked.passes_only == Some(true)
            && let Value::Object(fields) = &mut whole
        {
            fields.retain(|name, _| PASSES_ONLY.contains(&name.as_str()));
            // The scheduler reads pass names alone. Each actual
            // reviewer receives the rationales with the packages.
            if let Some(Value::Object(profile)) = fields.get_mut("profile") {
                profile.remove("data_rationale");
            }
        }
        let whole_asked = asked.pass.is_none() && asked.passes_only != Some(true);
        let passes = pass_ids(&whole);
        // The passes alone hold no data to review on: nothing is
        // filed from them, so no reference is given.
        let packet_ref = if asked.passes_only == Some(true) {
            String::new()
        } else {
            reference
        };
        let answer = Answer::Packet(Packet {
            packet_ref,
            packet: whole,
            guideline_fields: packet_guideline_fields(),
            of,
        });
        // One pass is never refused: it has no smaller part to ask for.
        if whole_asked && passes.len() > 1 {
            let size = answer.to_value().to_string().len();
            if size > af_agent::PACKET_BYTES_MAX {
                return Err(too_large(size, passes));
            }
        }
        Ok(answer)
    }

    /// The packet of `node` for an agent, each guideline abridged (MF14),
    /// and the reference what is filed from it gives back (MF7).
    pub(crate) fn packet_read(
        &self,
        of: &Of,
        node: &str,
        intent: Option<&str>,
        pass: Option<&str>,
        current: &Current,
    ) -> Result<(Value, String), Refusal> {
        // SF6: an element of a linked file is not reviewed in this case.
        if let Some(open) = self.open.as_ref()
            && linked_element(open.case().document(), node)
        {
            return Err(refused(codes::LINKED_ELEMENT, vec![node.to_owned()]));
        }
        match self.packet_for(node, intent, pass, &current.findings) {
            contract::PacketResult::Packet { packet, .. } => {
                let mut whole = packet_read(&packet.json)?;
                let reference = PacketRef {
                    digest: af_review::availability::packet_digest(
                        &whole["data_packages"],
                        &whole["element"],
                    ),
                    node: node.to_owned(),
                    sccg_version: packet.sccg_version.clone(),
                    state: of.state.clone(),
                    history: history_sent(&whole),
                };
                abridge_guidelines(&mut whole);
                Ok((whole, serde_json::to_string(&reference).unwrap_or_default()))
            }
            contract::PacketResult::Refused { code, arguments } => Err(Refusal { code, arguments }),
        }
    }

    /// Records that `packet` of `node` was sent: what is filed from it
    /// carries the state of its history (#1788).
    pub(crate) fn packet_sent(&mut self, node: &str, packet: &Value) {
        if let (Some(open), Some(sent)) = (self.open.as_mut(), history_sent(packet)) {
            let of_node = open.sessions.histories.entry(node.to_owned()).or_default();
            if !of_node.contains(&sent) {
                of_node.push(sent);
            }
        }
    }

    /// The packet a reference names, built again for the case as it is, and
    /// checked to be of this case and this catalogue (MF7, MF13).
    pub(crate) fn packet_again(
        &self,
        of: &Of,
        reference: &str,
        session: &str,
    ) -> Result<(String, af_review::Packet), Refusal> {
        let reference: PacketRef = serde_json::from_str(reference)
            .map_err(|_| refused(codes::ARGUMENT, vec![packet_argument(reference)]))?;
        if reference.state != of.state {
            return Err(refused(
                codes::STATE_CHANGED,
                vec![reference.state, of.state.clone()],
            ));
        }
        let (Some(open), Ok(catalogue)) = (self.open.as_ref(), af_sccg::built_in()) else {
            return Err(refused(codes::NO_CASE, Vec::new()));
        };
        let document = open.session.document();
        let glossary = af_terms::glossary(document, &self.language);
        let case = af_review::Case {
            document,
            view: &open.view,
            catalogue,
        };
        let current = open
            .sessions
            .filed
            .get(session)
            .map(Filings::current)
            .unwrap_or_default();
        let sources = af_review::Sources {
            glossary: &glossary,
            review: &open.review,
            current: &current.findings,
        };
        let mut packet = af_review::packet(case, sources, &reference.node, None)
            .map_err(|refusal| Refusal::new(refusal.code, refusal.arguments))?;
        // A packet with a history was sent with its state.
        let has_history = packet.data_packages.iter().any(|p| p.id == HISTORY);
        match reference.history {
            Some(sent)
                if (open.sessions.histories.get(&reference.node))
                    .is_some_and(|each| each.contains(&sent)) =>
            {
                packet.history_as_sent(sent);
            }
            None if !has_history => {}
            None => {
                return Err(refused(codes::ARGUMENT, vec!["packet.history".to_owned()]));
            }
            _ => return Err(refused(codes::ARGUMENT, vec!["packet".to_owned()])),
        }
        if reference.sccg_version != packet.sccg_version {
            return Err(refused(
                af_review::ANOTHER_VERSION,
                vec![reference.sccg_version, packet.sccg_version.clone()],
            ));
        }
        let snapshot = packet.snapshot();
        if snapshot.digest != reference.digest || snapshot.not_performed.is_some() {
            return Err(refused(
                codes::STATE_CHANGED,
                vec![reference.digest, snapshot.digest],
            ));
        }
        Ok((reference.node, packet))
    }

    fn agent_file(
        &mut self,
        of: Of,
        asked: af_agent::FileFinding,
        context: Context<'_>,
        gate: &mut dyn FnMut() -> Result<(), Refusal>,
    ) -> Result<Answer, Refusal> {
        let (node, packet) = self.packet_again(&of, &asked.packet, context.session)?;
        let found = af_agent::FoundProblem {
            pass: asked.pass,
            guideline: asked.guideline,
            problem: asked.problem,
            repair: asked.repair,
            doubt: asked.doubt,
        };
        let content = self.finding_checked(&node, &packet, found, &context)?;
        // Every check of the core's passed, the shell's own last word
        // before it is filed (#1151).
        gate()?;
        self.finding_filed(
            of,
            &node,
            &packet,
            content,
            asked.reviewer.as_deref(),
            &context,
        )
    }

    /// What `found` files on `node`, once it passed every check of the
    /// core's against `packet` and the review: nothing is filed yet.
    pub(crate) fn finding_checked(
        &self,
        node: &str,
        packet: &af_review::Packet,
        found: af_agent::FoundProblem,
        context: &Context<'_>,
    ) -> Result<af_review::Content, Refusal> {
        let (Some(open), Ok(catalogue)) = (self.open.as_ref(), af_sccg::built_in()) else {
            return Err(refused(codes::NO_CASE, Vec::new()));
        };
        let case = af_review::Case {
            document: open.session.document(),
            view: &open.view,
            catalogue,
        };
        let guidelines = cited(&found.guideline);
        af_review::check_from_packet(case, packet, node, found.pass.as_deref(), &guidelines)
            .map_err(|refusal| Refusal::new(refusal.code, refusal.arguments))?;
        let content = af_review::Content {
            guidelines,
            problem: found.problem,
            repair: found.repair,
            doubt: found.doubt.map(review_doubt),
        };
        open.review
            .may_file_by(case, node, &content, context.client)
            .map_err(|refusal| Refusal::new(refusal.code, refusal.arguments))?;
        Ok(content)
    }

    /// Files `content`, checked ([`Self::finding_checked`]), on `node`.
    pub(crate) fn finding_filed(
        &mut self,
        of: Of,
        node: &str,
        packet: &af_review::Packet,
        content: af_review::Content,
        reviewer: Option<&str>,
        context: &Context<'_>,
    ) -> Result<Answer, Refusal> {
        let result = self.reviewed(|review, case| {
            review
                .file_by(case, node, content, reviewer, context.client, context.at)
                .map(|finding| Some(finding.id.clone()))
                .inspect(|_| {
                    review.record_packet(packet.snapshot());
                })
        });
        let warnings = match &result {
            contract::ReviewResult::Done {
                finding: Some(id), ..
            } => {
                let finding = self
                    .open
                    .as_ref()
                    .and_then(|open| open.review.finding(id))
                    .cloned();
                let warnings = self.identifier_warnings(id);
                self.filed_by(context, |filings| {
                    filings.findings.extend(finding.map(|f| (f.id.clone(), f)));
                });
                warnings
            }
            _ => Vec::new(),
        };
        warned(filed(of, result), warnings)
    }

    /// `amend_finding` and `withdraw_finding` (#997): `change` to finding
    /// `id`, which this session filed in the review it is doing (MF17), and
    /// which the person has not acted on. What the person did is said
    /// first, by the review's code; then whether it is this session's. The
    /// finding changed is still as this session filed it: the session's
    /// record of it is the finding now.
    fn agent_own(
        &mut self,
        of: Of,
        id: &str,
        context: &Context<'_>,
        change: impl FnOnce(
            &mut af_review::Review,
            af_review::Case<'_>,
        ) -> Result<(), af_review::Refusal>,
    ) -> Result<Answer, Refusal> {
        let open = self
            .open
            .as_ref()
            .ok_or_else(|| refused(codes::NO_CASE, Vec::new()))?;
        open.review
            .amendable(id)
            .map_err(|refusal| Refusal::new(refusal.code, refusal.arguments))?;
        // The review it was filed in is over once the user cancelled its
        // request or asked again (RP6, RP8).
        let node = open.review.finding(id).map(|finding| finding.node.clone());
        self.not_stopped(context, node.as_slice())?;
        if !self.filings(context).findings.contains(id) {
            return Err(refused(codes::NOT_THIS_REVIEW, vec![id.to_owned()]));
        }
        let result =
            self.reviewed(|review, case| change(review, case).map(|()| Some(id.to_owned())));
        let mut warnings = Vec::new();
        if matches!(result, contract::ReviewResult::Done { .. }) {
            let finding = self
                .open
                .as_ref()
                .and_then(|open| open.review.finding(id))
                .cloned();
            if finding
                .as_ref()
                .is_some_and(|finding| finding.status == af_review::Status::Open)
            {
                warnings = self.identifier_warnings(id);
            }
            self.filed_by(context, |filings| {
                filings.findings.extend(finding.map(|f| (f.id.clone(), f)));
            });
        }
        warned(filed(of, result), warnings)
    }

    /// `AF-REVIEW-058` for each node identifier finding `id`'s problem or
    /// repair names that no node of the case has (#997): filed or amended as
    /// asked, and perhaps a slip.
    fn identifier_warnings(&self, id: &str) -> Vec<af_agent::Warning> {
        let Some(open) = self.open.as_ref() else {
            return Vec::new();
        };
        let Some(finding) = open.review.finding(id) else {
            return Vec::new();
        };
        let texts: Vec<&str> = std::iter::once(finding.problem.as_str())
            .chain(finding.repair.as_deref())
            .collect();
        af_review::unknown_identifiers(&open.view, &texts)
            .into_iter()
            .map(|identifier| af_agent::Warning {
                code: af_review::IDENTIFIER_UNKNOWN.to_owned(),
                arguments: vec![identifier],
            })
            .collect()
    }

    fn agent_mark(
        &mut self,
        of: Of,
        asked: af_agent::MarkRequest,
        context: Context<'_>,
    ) -> Result<Answer, Refusal> {
        // The packet is of this case (MF13); the pass is checked by the
        // core against the node's profile, as a person's mark is (PK7).
        let (node, packet) = self.packet_again(&of, &asked.packet, context.session)?;
        let reviewer = asked.reviewer;
        let pass = asked.pass;
        if asked.challenge == Some(true) {
            // CR6: in place of a pass.
            if pass.is_some() {
                return Err(refused(codes::ARGUMENT, vec!["pass".to_owned()]));
            }
            let result = self.reviewed(|review, case| {
                review
                    .mark_challenged_by(
                        case,
                        &node,
                        reviewer.as_deref(),
                        context.client,
                        context.at,
                    )
                    .map(|_| None)
            });
            if matches!(result, contract::ReviewResult::Done { .. }) {
                let mark = self.open.as_ref().and_then(|open| {
                    open.review
                        .challenge_marks()
                        .iter()
                        .find(|mark| mark.node == node)
                        .map(|mark| (mark.node.clone(), mark.at.to_bits()))
                });
                self.filed_by(&context, |filings| {
                    filings.challenged.extend(mark);
                });
            }
            return filed(of, result);
        }
        let result = self.reviewed(|review, case| {
            review
                .mark_nothing_found_by(
                    case,
                    &node,
                    pass.as_deref(),
                    reviewer.as_deref(),
                    context.client,
                    context.at,
                )
                .map(|_| None)
                .inspect(|_| review.record_packet_of_mark(packet.snapshot(), pass.as_deref()))
        });
        if matches!(result, contract::ReviewResult::Done { .. }) {
            let mark = self.open.as_ref().and_then(|open| {
                open.review
                    .marks()
                    .iter()
                    .find(|mark| mark.node == node && mark.pass == pass)
                    .map(|mark| (mark.node.clone(), mark.pass.clone(), mark.at.to_bits()))
            });
            self.filed_by(&context, |filings| {
                filings.marks.extend(mark);
            });
        }
        filed(of, result)
    }
}

impl Core {
    /// `assess` (D3 of the SCCG 0.12 plan): guidelines of the packet's node
    /// assessed one by one, checked by the core against the node's profile
    /// and the catalogue, as a person's are; all recorded, or none.
    fn agent_assess(
        &mut self,
        of: Of,
        asked: af_agent::AssessRequest,
        context: Context<'_>,
    ) -> Result<Answer, Refusal> {
        let (node, packet) = self.packet_again(&of, &asked.packet, context.session)?;
        let items = asked_to_assess(asked.assessments);
        self.assessed(
            of,
            &node,
            &packet,
            &items,
            asked.reviewer.as_deref(),
            &context,
        )
    }

    /// Records `items` on `node`, all or none.
    pub(crate) fn assessed(
        &mut self,
        of: Of,
        node: &str,
        packet: &af_review::Packet,
        items: &[af_review::Assess],
        reviewer: Option<&str>,
        context: &Context<'_>,
    ) -> Result<Answer, Refusal> {
        let guidelines: Vec<String> = items.iter().map(|each| each.guideline.clone()).collect();
        let result = self.reviewed(|review, case| {
            review
                .assess_by(case, node, items, reviewer, context.client, context.at)
                .map(|()| None)
                .inspect(|_| review.record_packet_of_assessments(packet.snapshot(), &guidelines))
        });
        if matches!(result, contract::ReviewResult::Done { .. }) {
            let made: Vec<(String, String, u64)> = self
                .open
                .as_ref()
                .map(|open| {
                    open.review
                        .assessments()
                        .iter()
                        .filter(|each| each.node == node && guidelines.contains(&each.guideline))
                        .map(|each| (each.node.clone(), each.guideline.clone(), each.at.to_bits()))
                        .collect()
                })
                .unwrap_or_default();
            self.filed_by(context, |filings| {
                filings.assessments.extend(made);
            });
        }
        filed(of, result)
    }

    /// `cite_finding` (MF18): an open prior finding of the packet's node, in
    /// the pass named, still applies. Only a prior finding: one this session
    /// filed in the review it is doing is refused, as its reads leave it out
    /// (MF17). Not counted among what the session filed: the finding is an
    /// earlier review's, and stays one.
    fn agent_cite(
        &mut self,
        of: Of,
        asked: af_agent::CiteRequest,
        context: &Context<'_>,
    ) -> Result<Answer, Refusal> {
        let (node, packet) = self.packet_again(&of, &asked.packet, context.session)?;
        if self.filings(context).findings.contains(&asked.finding) {
            return Err(refused(codes::NOT_PRIOR, vec![asked.finding]));
        }
        let pass = asked.pass;
        let reviewer = asked.reviewer;
        // A challenge recorded whose counter goal is gone is open again,
        // and cited as one (CR7).
        let result = self.reviewed(|review, case| {
            let pass = review.pass_as_filed(case, &asked.finding, pass.as_deref())?;
            review
                .still_applies_in(
                    case.view,
                    &asked.finding,
                    &node,
                    pass.as_deref(),
                    reviewer.as_deref(),
                    context.client,
                    context.at,
                )
                .map(|finding| Some(finding.id.clone()))
                .inspect(|_| {
                    review.record_packet(packet.snapshot());
                })
        });
        if matches!(result, contract::ReviewResult::Done { .. }) {
            self.filed_by(context, |filings| {
                (filings.said).insert((asked.finding, context.at.to_bits()));
            });
        }
        filed(of, result)
    }
}

impl Core {
    /// `no_longer_applies` (#832): an open prior finding of the packet's
    /// node, in the pass named, no longer applies, and why: the counterpart
    /// of `cite_finding`, refused as it is for a finding this session filed
    /// in the review it is doing (MF17), which it withdraws instead. The
    /// finding stays open for the person to resolve. Said of a challenge, it
    /// checks a challenge request's node as a citation does. Not counted
    /// among what the session filed: the finding is an earlier review's.
    fn agent_no_longer(
        &mut self,
        of: Of,
        asked: af_agent::NoLongerAppliesRequest,
        context: &Context<'_>,
    ) -> Result<Answer, Refusal> {
        let (node, packet) = self.packet_again(&of, &asked.packet, context.session)?;
        if self.filings(context).findings.contains(&asked.finding) {
            return Err(refused(codes::NOT_PRIOR, vec![asked.finding]));
        }
        let pass = asked.pass;
        let reviewer = asked.reviewer;
        // A challenge recorded whose counter goal is gone is open again,
        // and said no longer to hold as one (CR7).
        let result = self.reviewed(|review, case| {
            let pass = review.pass_as_filed(case, &asked.finding, pass.as_deref())?;
            review
                .no_longer_applies_by(
                    case,
                    &asked.finding,
                    &node,
                    pass.as_deref(),
                    &asked.reason,
                    reviewer.as_deref(),
                    context.client,
                    context.at,
                )
                .map(|finding| Some(finding.id.clone()))
                .inspect(|_| {
                    review.record_packet(packet.snapshot());
                })
        });
        if matches!(result, contract::ReviewResult::Done { .. }) {
            self.filed_by(context, |filings| {
                (filings.said).insert((asked.finding, context.at.to_bits()));
            });
        }
        filed(of, result)
    }
}

/// `answer`, filed, with `warnings` (#997).
fn warned(
    answer: Result<Answer, Refusal>,
    warnings: Vec<af_agent::Warning>,
) -> Result<Answer, Refusal> {
    answer.map(|answer| match answer {
        Answer::Filed(mut filed) => {
            filed.warnings = warnings;
            Answer::Filed(filed)
        }
        other => other,
    })
}

/// A review change's result as an agent's answer.
fn filed(of: Of, result: contract::ReviewResult) -> Result<Answer, Refusal> {
    match result {
        contract::ReviewResult::Done {
            finding, unmarked, ..
        } => Ok(Answer::Filed(Filed {
            of,
            finding,
            unmarked: unmarked
                .into_iter()
                // A node challenged with nothing found (CR6) has no pass.
                .map(|mark| {
                    if mark.challenge == Some(true) {
                        format!("{}/challenge", mark.node)
                    } else {
                        format!("{}/{}", mark.node, mark.pass.unwrap_or_default())
                    }
                })
                .collect(),
            warnings: Vec::new(),
        })),
        contract::ReviewResult::Refused { code, arguments } => Err(Refusal { code, arguments }),
    }
}

/// The resource at `uri` (MF11), as JSON text: the catalogue built in,
/// whole as SCCG publishes it, or one guideline or review profile of it,
/// as published ([`published_catalogue`]).
/// Readable before anything is open; nothing of a case is in it.
///
/// # Errors
///
/// [`af_review::GUIDELINE_UNKNOWN`] or [`af_review::NO_PROFILE`] for an id
/// the catalogue has not; [`codes::ARGUMENT`] (`uri`) for another URI.
pub fn resource(uri: &str) -> Result<String, Refusal> {
    if uri == "sccg://catalogue" {
        return Ok(published_catalogue()?.to_string());
    }
    let (list, id, unknown) = if let Some(id) = uri.strip_prefix("sccg://guideline/") {
        ("guidelines", id, af_review::GUIDELINE_UNKNOWN)
    } else if let Some(id) = uri.strip_prefix("sccg://profile/") {
        ("review_profiles", id, af_review::NO_PROFILE)
    } else {
        return Err(refused(codes::ARGUMENT, vec!["uri".to_owned()]));
    };
    let catalogue = published_catalogue()?;
    catalogue[list]
        .as_array()
        .and_then(|items| items.iter().find(|item| item["id"] == id))
        .map(serde_json::Value::to_string)
        .ok_or_else(|| refused(unknown, vec![id.to_owned()]))
}

/// The catalogue built in, whole as SCCG publishes it: the one answer an
/// agent gets, by resource as by tool.
fn published_catalogue() -> Result<Value, Refusal> {
    serde_json::from_str(af_sccg::built_in_source())
        .map_err(|_| refused(crate::REVIEW_UNAVAILABLE, Vec::new()))
}

/// What a packet asked for with `passes_only` keeps (#807): enough to start
/// one reviewer per pass and to merge what they found, and what each
/// returns (`review_result`, G5 of the SCCG 0.12 plan).
const PASSES_ONLY: &[&str] = &[
    "status",
    "reason",
    "sccg_version",
    "schema_version",
    "element",
    "profile",
    "review_pass_merge",
    "review_result",
    "passes",
];

/// Keeps of each guideline in `packet` only the fields an agent's packet
/// carries (MF14). The packet's other parts are as the core built them.
fn abridge_guidelines(packet: &mut Value) {
    if let Some(guidelines) = packet.get_mut("guidelines").and_then(Value::as_array_mut) {
        guidelines.iter_mut().for_each(abridge);
    }
}

/// The ids of the passes `packet` names.
pub(crate) fn pass_ids(packet: &Value) -> Vec<String> {
    packet["passes"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|pass| pass["id"].as_str().map(str::to_owned))
        .collect()
}

/// A packet of `size` bytes that is not sent whole: its passes are what to
/// ask for (#1788).
pub(crate) fn too_large(size: usize, passes: Vec<String>) -> Refusal {
    let mut arguments = vec![size.to_string()];
    arguments.extend(passes);
    refused(codes::PACKET_TOO_LARGE, arguments)
}

/// The guidelines an agent assessed, as the review takes them.
fn asked_to_assess(assessments: Vec<af_agent::AssessGuideline>) -> Vec<af_review::Assess> {
    assessments
        .into_iter()
        .map(|each| af_review::Assess {
            guideline: each.guideline,
            code: each.code,
            package: each.package,
            reason: each.reason,
        })
        .collect()
}

/// The one guideline an agent's finding cites (D1 of the SCCG 0.12 plan),
/// as the core takes it: none when blank, so refused as none given
/// (`AF-REVIEW-007`).
fn cited(guideline: &str) -> Vec<String> {
    if guideline.trim().is_empty() {
        Vec::new()
    } else {
        vec![guideline.to_owned()]
    }
}

/// The guidelines asked for: by id, whole, as the catalogue publishes them;
/// otherwise each with the fields a packet gives it (MF14).
fn agent_guidelines(asked: &af_agent::GuidelinesRequest) -> Result<Guidelines, Refusal> {
    // Counted once each: an id given twice is one guideline.
    let asked_for = asked.ids.as_ref().map_or(0, |ids| {
        ids.iter().collect::<std::collections::BTreeSet<_>>().len()
    });
    if asked_for > af_agent::MAX_WHOLE_GUIDELINES {
        return Err(refused(
            codes::ARGUMENT,
            vec!["ids".to_owned(), asked_for.to_string()],
        ));
    }
    let whole = asked.ids.is_some();
    let catalogue =
        af_sccg::built_in().map_err(|_| refused(crate::REVIEW_UNAVAILABLE, Vec::new()))?;
    let mut wanted: Option<Vec<String>> = asked.ids.clone();
    if let Some(profile) = &asked.profile {
        let found = catalogue
            .review_profiles
            .iter()
            .find(|each| each.id == *profile)
            .ok_or_else(|| refused(af_review::NO_PROFILE, vec![profile.clone()]))?;
        let ids = match &asked.pass {
            None => found.guideline_ids.clone(),
            Some(pass) => found
                .review_passes
                .iter()
                .find(|each| each.id == *pass)
                .map(|each| each.guideline_ids.clone())
                .ok_or_else(|| {
                    refused(af_review::PASS_UNKNOWN, vec![pass.clone(), profile.clone()])
                })?,
        };
        wanted = Some(match wanted {
            Some(given) => given.into_iter().filter(|id| ids.contains(id)).collect(),
            None => ids,
        });
    } else if asked.pass.is_some() {
        return Err(refused(codes::ARGUMENT, vec!["pass".to_owned()]));
    }
    let guidelines = catalogue
        .guidelines
        .iter()
        .filter(|guideline| {
            wanted
                .as_ref()
                .is_none_or(|ids| ids.contains(&guideline.id))
        })
        .filter_map(|guideline| serde_json::to_value(guideline).ok())
        .map(|mut guideline| {
            if !whole {
                abridge(&mut guideline);
            }
            guideline
        })
        .collect();
    Ok(Guidelines {
        sccg_version: catalogue.sccg_version.clone(),
        whole,
        guideline_fields: if whole {
            Vec::new()
        } else {
            packet_guideline_fields()
        },
        guidelines,
    })
}

pub(crate) fn packet_guideline_fields() -> Vec<String> {
    af_agent::PACKET_GUIDELINE_FIELDS
        .iter()
        .map(|field| (*field).to_owned())
        .collect()
}

/// Keeps of `guideline` only the fields an agent's packet gives it (MF14).
fn abridge(guideline: &mut Value) {
    if let Value::Object(fields) = guideline {
        fields.retain(|name, _| af_agent::PACKET_GUIDELINE_FIELDS.contains(&name.as_str()));
    }
}

/// What a pattern file says of itself (TP3, TP4; TP18 a), as
/// `case_overview` gives it; `None` for a document that is no pattern.
fn summary_of(
    document: &sacm::model::Document,
    view: &af_gsn::view::View,
    language: &str,
) -> Option<af_agent::PatternSummary> {
    af_gsn::pattern::pattern(document, language).map(|file| af_agent::PatternSummary {
        description: file
            .description
            .iter()
            .map(|(topic, text)| af_agent::PatternText {
                topic: *topic,
                text: text.clone(),
            })
            .collect(),
        parameters: af_gsn::parameters::listed(document, view, language)
            .into_iter()
            .map(|row| af_agent::PatternParameter {
                term: row.parameter.as_ref().map(|parameter| parameter.id.clone()),
                definition: row.parameter.and_then(|parameter| parameter.definition),
                token: row.token,
                nodes: row.nodes,
            })
            .collect(),
        name: file.name,
        identifier: file.identifier,
        version: file.version,
    })
}

/// [`summary_of`] a pattern read, with its own view; none for one of more
/// lines than a file is opened with, whose view is not made.
fn pattern_summary(
    pattern: &sacm::model::Document,
    language: &str,
) -> Option<af_agent::PatternSummary> {
    if af_gsn::lines::too_many(pattern) {
        return None;
    }
    let view = af_gsn::view::view(pattern, language);
    summary_of(pattern, &view, language)
}

/// A pattern of the library the page told (TP15, #900): its key, where it
/// comes from, its text, and the text read as a pattern file, once.
#[derive(Clone, Debug)]
pub(crate) struct Kept {
    pub key: String,
    pub source: String,
    pub text: String,
    pub pattern: sacm::model::Document,
}

/// The largest text kept as a pattern of the library, in characters, as
/// af-mcp reads no larger file from a folder and the page none from a file
/// (SD14): a file of at most this many bytes, decoded, has at most this
/// many characters, though a byte not UTF-8 grows to three as U+FFFD.
const LIBRARY_TEXT_MAX: usize = 4 * 1024 * 1024;

/// Whether `source` is one the page names: `shipped`, `picked`, or
/// `folder` and its place from 1.
fn known_source(source: &str) -> bool {
    match source.strip_prefix("folder") {
        Some(number) => {
            !number.is_empty()
                && !number.starts_with('0')
                && number.len() <= 4
                && number.chars().all(|c| c.is_ascii_digit())
        }
        None => matches!(source, "shipped" | "picked"),
    }
}

/// Whether `name` is a file's name alone: not empty, no folder in it.
fn bare_name(name: &str) -> bool {
    !name.trim().is_empty()
        && name != "."
        && name != ".."
        && !name.contains(['/', '\\'])
        && !name.chars().any(char::is_control)
}

/// The library's patterns keyed `source/name@digest` (TP15, #900), the
/// digest the first 12 hex digits of the SHA-256 of the text: a key names
/// one text, so one kept from an earlier listing reads that text or is
/// refused, never another file that took its folder's number or its name.
/// One of an unknown source, with a name that is not bare, over its cap or
/// that is no pattern file, is left out, as is a second with the key of
/// one before (the same text). A key `before` holds is taken from there,
/// its text not read again.
pub(crate) fn keyed(
    patterns: Vec<crate::contract::LibraryPattern>,
    mut before: Vec<Kept>,
) -> Vec<Kept> {
    use sha2::{Digest as _, Sha256};
    let mut kept: Vec<Kept> = Vec::new();
    for pattern in patterns {
        // Bytes first: no text of more than four bytes a character is
        // counted.
        if !known_source(&pattern.source)
            || !bare_name(&pattern.name)
            || pattern.text.len() > 4 * LIBRARY_TEXT_MAX
            || pattern.text.chars().count() > LIBRARY_TEXT_MAX
        {
            continue;
        }
        let digest: String = Sha256::digest(pattern.text.as_bytes())
            .iter()
            .take(6)
            .map(|byte| format!("{byte:02x}"))
            .collect();
        let key = format!("{}/{}@{digest}", pattern.source, pattern.name);
        if kept.iter().any(|other| other.key == key) {
            continue;
        }
        if let Some(at) = before.iter().position(|other| other.key == key) {
            kept.push(before.swap_remove(at));
            continue;
        }
        let Ok(read) = read_pattern_file(&pattern.text) else {
            continue;
        };
        kept.push(Kept {
            key,
            source: pattern
                .source
                .trim_end_matches(|c: char| c.is_ascii_digit())
                .to_owned(),
            text: pattern.text,
            pattern: read,
        });
    }
    kept
}

/// A pattern as `patterns` lists it: by its copy or its path, with its
/// name, identifier, version and intent.
fn listed(
    copy: Option<String>,
    path: Option<String>,
    file: Option<af_gsn::pattern::PatternFile>,
) -> af_agent::PatternListed {
    let intent = file
        .as_ref()
        .and_then(|file| file.text(af_gsn::pattern::PatternTopic::Intent))
        .map(str::to_owned);
    af_agent::PatternListed {
        copy,
        path,
        library: None,
        source: None,
        intent,
        name: file.as_ref().and_then(|file| file.name.clone()),
        identifier: file.as_ref().and_then(|file| file.identifier.clone()),
        version: file.and_then(|file| file.version),
    }
}

/// The text `text` read strictly as a file is opened, if it is a pattern
/// file (TP2); else why not: over a limit, or no pattern.
fn read_pattern_file(text: &str) -> Result<sacm::model::Document, af_gsn::commands::Refusal> {
    use af_gsn::commands::Refusal::{NotAPattern, PatternLines};
    use sacm::xmi::{self, Mode, ReadOptions};
    if af_gsn::lines::ids(text.as_bytes()) > af_gsn::lines::IDS_MAX {
        return Err(PatternLines);
    }
    let read = xmi::read(
        text.as_bytes(),
        &ReadOptions::default().with_mode(Mode::Strict),
    )
    .map_err(|_| NotAPattern)?
    .into_document();
    if af_gsn::pattern::is_pattern(&read) {
        Ok(read)
    } else {
        Err(NotAPattern)
    }
}

/// The pattern file whose text is `text` as `patterns` lists it, at `path`;
/// `None` for a text that is no pattern file (TP15; T8). af-mcp lists the
/// files of its folders so.
pub fn pattern_listed(text: &str, path: &str, language: &str) -> Option<af_agent::PatternListed> {
    let pattern = read_pattern_file(text).ok()?;
    Some(listed(
        None,
        Some(path.to_owned()),
        af_gsn::pattern::pattern(&pattern, language),
    ))
}

/// The pattern file whose text is `text`, at `path`, as `pattern` answers
/// it (TP15; T8): what a use asks, and the text itself, which `usePattern`
/// carries. af-mcp reads the files of its folders so.
///
/// # Errors
///
/// AF-EDIT-094 for a text that is no pattern file, and AF-EDIT-146 for one
/// over a limit; what Use pattern… refuses of the pattern (AF-EDIT-095 to
/// 100).
pub fn pattern_file_read(
    text: &str,
    path: &str,
    language: &str,
) -> Result<af_agent::PatternRead, Refusal> {
    let pattern = read_pattern_file(text).map_err(|refusal| refused(refusal.code(), Vec::new()))?;
    let mut read = pattern_read(&pattern, language)?;
    read.path = Some(path.to_owned());
    read.text = Some(text.to_owned());
    Ok(read)
}

/// What a use of `pattern` asks (TP11), as `pattern` gives it.
fn pattern_read(
    pattern: &sacm::model::Document,
    language: &str,
) -> Result<af_agent::PatternRead, Refusal> {
    let form = af_gsn::commands::pattern_form(pattern, language)
        .map_err(|refusal| refused(refusal.code(), Vec::new()))?;
    let parameter = |each: af_gsn::commands::FormParameter| af_agent::FormParameter {
        token: each.token,
        definition: each.definition,
    };
    Ok(af_agent::PatternRead {
        of: None,
        copy: None,
        path: None,
        library: None,
        pattern: pattern_summary(pattern, language).unwrap_or(af_agent::PatternSummary {
            name: form.name.clone(),
            identifier: Some(form.identifier.clone()),
            version: Some(form.version.clone()),
            description: Vec::new(),
            parameters: Vec::new(),
        }),
        top: form.top,
        top_statement: form.top_statement,
        values: form.parameters.into_iter().map(parameter).collect(),
        balls: form
            .balls
            .into_iter()
            .map(|ball| af_agent::FormBall {
                element: ball.element,
                identifier: ball.identifier,
                kind: match ball.kind {
                    af_gsn::view::MultiplicityKind::Many => "many",
                    af_gsn::view::MultiplicityKind::Optional => "optional",
                }
                .to_owned(),
                statement: ball.statement,
                label: ball.label,
                columns: ball.parameters.into_iter().map(parameter).collect(),
                within: ball.within,
                alternative: ball.alternative,
                choice: ball.choice,
            })
            .collect(),
        choices: form
            .choices
            .into_iter()
            .map(|choice| af_agent::FormChoice {
                element: choice.element,
                goal: choice.goal,
                label: choice.label,
                bound: choice.bound,
                alternatives: choice
                    .alternatives
                    .into_iter()
                    .map(|each| af_agent::FormAlternative {
                        element: each.element,
                        identifier: each.identifier,
                        statement: each.statement,
                    })
                    .collect(),
                within: choice.within,
                alternative: choice.alternative,
            })
            .collect(),
        text: None,
    })
}

/// Whether `id` is qualified `file#id`, naming an element of a file the
/// case `document` cites by `href` (module files plan SF6), as an away
/// element's `cites` gives one.
fn linked_element(document: &sacm::model::Document, id: &str) -> bool {
    document.get(id).is_none()
        && id.split_once('#').is_some_and(|(part, _)| {
            crate::linked::cited(document)
                .iter()
                .any(|(cited, _)| cited == part)
        })
}

/// Whether `name` may be a local name of a proposal's command (#999): a
/// letter, then letters, digits, `_` or `-`, at most 64 in all.
fn local_name(name: &str) -> bool {
    name.len() <= 64
        && name
            .chars()
            .next()
            .is_some_and(|first| first.is_ascii_alphabetic())
        && name
            .chars()
            .all(|each| each.is_ascii_alphanumeric() || each == '_' || each == '-')
}

/// The kind of doubt an agent gave, as the review keeps it (CR4).
fn review_doubt(doubt: af_agent::Doubt) -> af_review::Doubt {
    match doubt {
        af_agent::Doubt::Rebutting => af_review::Doubt::Rebutting,
        af_agent::Doubt::Undercutting => af_review::Doubt::Undercutting,
        af_agent::Doubt::Undermining => af_review::Doubt::Undermining,
    }
}

/// A kind of doubt's word, as an agent reads it.
fn doubt_word(doubt: af_review::Doubt) -> &'static str {
    match doubt {
        af_review::Doubt::Rebutting => "rebutting",
        af_review::Doubt::Undercutting => "undercutting",
        af_review::Doubt::Undermining => "undermining",
    }
}

/// How a challenge ended, as an agent reads it (CR7): `fixed`, `refuted` or
/// `recorded`; `no_longer_applies` for a finding a person confirmed so
/// (#1929); and for one recorded, or refuted and recorded in the case
/// (CR8), its counter goal's SACM id.
/// How a challenge ended, and the counter goal it names in `view`
/// ([`af_review::Finding::counter_goal_in`]).
fn outcome_words(
    finding: &af_review::Finding,
    view: &af_gsn::view::View,
) -> (Option<String>, Option<String>) {
    match &finding.status {
        af_review::Status::Resolved {
            outcome: Some(outcome),
            ..
        } => (
            Some(outcome.word().to_owned()),
            finding.counter_goal_in(view).map(str::to_owned),
        ),
        _ => (None, None),
    }
}

/// Which case an answer is of (MF13), `case` the case's session. Its
/// `state` for the answerer changes when the case changes or another is
/// opened, not with the review: the case's own state, the revision of the
/// command that made its document (`Session::state`), read from the case,
/// never from a proposal open (DL11), so opening, editing or closing a
/// proposal does not move it and an agent's packets and state stay good
/// while the user looks (AU5).
fn case_of(context: &Context<'_>, open: &crate::Open, case: &af_session::Session) -> Of {
    Of {
        case: context.case.to_owned(),
        state: format!("{}.{}", context.answerer, case.state()),
        mode: context.mode.to_owned(),
        waiting: false,
        read_only: open
            .read_only
            .then(|| crate::gsn_metamodel::READ_ONLY.to_owned()),
    }
}
