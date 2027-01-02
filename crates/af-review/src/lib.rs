//! Review findings (milestone 4, step 1; "Review findings" in `ARCHITECTURE.md`).
//!
//! A [`Finding`] names one node of the case and cites one or more guidelines
//! of that node's SCCG review profile, all from one pass where the profile
//! has passes (FI1, FI2). It says what is wrong and, if the reviewer wants,
//! how to repair it. Filing and editing are checked against the catalogue
//! and the node (FI3, RA4), and each refusal is a code. A finding is open
//! until it is resolved.
//!
//! A [`Review`] holds the findings of one open case. They are not part of
//! the SACM document: a change to them has a revision of its own and is not
//! in the document's undo history (FI6). Whether a finding is current, stale
//! or orphaned is worked out from the case as it is ([`Review::state`],
//! FI4), never stored, so undoing a change to its node makes it current
//! again.
//!
//! A review also holds proposals: changes to the case, made by editing in
//! a copy of it, accepted as one undo step or rejected (milestone 4, step
//! 2; [`proposal`]); and marks that a pass of a node found nothing, which
//! are meaningful against the node's review packet (milestone 4, step 3;
//! [`mod@packet`], [`Mark`]).
//!
//! A finding may say which kind of doubt it is (CR4 of
//! `docs/roadmap/challenge-round.md`): it is then a challenge, resolved as
//! fixed, refuted or recorded in the case, and a node a challenge looked at
//! and found nothing in is marked so ([`challenge`]).
//!
//! It does no I/O and has no clock: every time is given by the caller, in
//! milliseconds since 1970.

use std::collections::{BTreeSet, HashSet};

pub mod amend;
pub mod assess;
pub mod availability;
pub mod challenge;
pub mod confirm;
pub mod decision;
pub mod packet;
pub mod proposal;
pub mod report;
pub mod request;
pub use amend::{
    Amendment, FINDING_ANSWERED, FINDING_RESOLVED, FINDING_WITHDRAWN, IDENTIFIER_UNKNOWN,
    unknown_identifiers,
};
pub use assess::{
    ASSESSMENT_CODE_UNKNOWN, ASSESSMENT_UNKNOWN, Assess, Assessed, Assessment,
    CANNOT_JUDGE_PACKAGE, CannotJudge, Code as AssessmentCode, Covered, GUIDELINE_HAS_FINDING,
    GUIDELINE_TWICE, Looked, NOTHING_ASSESSED, PACKAGE_UNKNOWN, PassCoverage, Unassessed,
};
pub use challenge::{
    CHALLENGE_GUIDELINE, CHALLENGE_OPEN, DOUBT_NEEDED, Doubt, NO_CHALLENGE_GUIDELINE,
    NOT_CHALLENGEABLE, OUTCOME_NOT_OF_FINDING, Origin, Outcome, RECORDED_ALREADY,
    REFUTED_WITHOUT_NOTE, Refutation, challenged,
};
pub use confirm::{NOT_TO_CONFIRM, RESOLVED_WITHOUT_NOTE, Said, Standing};
pub use decision::{
    ChangedInput, DECIDED_ALREADY, DECIDED_ON_OTHER, DECISION_UNKNOWN, Decision, NOTHING_TO_DECIDE,
    SUGGESTED_WITHOUT_REASON, SUGGESTION_UNKNOWN, Suggestion, VALID_WITHOUT_REASON, Verdict,
    question,
};
pub use packet::{
    ANOTHER_VERSION, AcpOf, Availability, NO_CARRIER, NO_PACKET, NOT_IN_THE_PASS,
    NOT_THE_PACKETS_NODE, Packet, PacketPackage, PacketPass, PacketReviewResult, PrecheckOutcome,
    PrecheckResult, Sources, check_from_packet, packet,
};
pub use proposal::{
    COMMAND_REFUSED, CaseNow, DESCRIPTION_KEPT, ELEMENT_UNKNOWN, Held, JudgedNow,
    LOCAL_NAME_NOTHING, LOCAL_NAME_TWICE, LOCAL_NAME_UNKNOWN, LinkedDigest, Made, NotSince,
    PROPOSAL_CITED_UNNAMED, PROPOSAL_CONFLICT, PROPOSAL_DECIDED, PROPOSAL_EMPTY,
    PROPOSAL_LINKED_CHANGED, PROPOSAL_NOT_MADE, PROPOSAL_OPEN, PROPOSAL_PATTERN, PROPOSAL_REACHES,
    PROPOSAL_STALE, PROPOSAL_UNKNOWN, PROPOSAL_WHY_AGENTS, PROPOSING, Proposal, ProposalState,
    ProposalStatus, Rebased, Renamed, Since, kept_descriptions,
};
pub use request::{
    REQUEST_EMPTY, REQUEST_ENDED, REQUEST_UNKNOWN, Request, RequestKind, RequestStatus,
    Scope as RequestScope,
};

use af_gsn::view::{Node, View};
use af_sccg::catalogue::Profile;
use af_sccg::{Catalogue, Role, profile_of, role};
use sacm::model::Document;
use serde::{Deserialize, Serialize};

/// No node with this id in the case.
pub const NODE_UNKNOWN: &str = "AF-REVIEW-001";
/// The node has no SCCG profile (SG3).
pub const NO_PROFILE: &str = "AF-REVIEW-002";
/// A guideline id the catalogue does not publish.
pub const GUIDELINE_UNKNOWN: &str = "AF-REVIEW-003";
/// A retired guideline; its replacements follow it in the arguments.
pub const GUIDELINE_RETIRED: &str = "AF-REVIEW-004";
/// A guideline not in the node's profile.
pub const GUIDELINE_NOT_IN_PROFILE: &str = "AF-REVIEW-005";
/// Guidelines of more than one pass, in a profile that has passes.
pub const PASSES_MIXED: &str = "AF-REVIEW-006";
/// No guideline.
pub const NO_GUIDELINE: &str = "AF-REVIEW-007";
/// The problem is blank.
pub const NO_PROBLEM: &str = "AF-REVIEW-008";
/// No finding with this id.
pub const FINDING_UNKNOWN: &str = "AF-REVIEW-009";
/// The finding says something else, or is on another node, than what was
/// shown to who decided on it: nothing is decided until they have read it as
/// it is (#1800). The finding is the argument.
pub const FINDING_CHANGED: &str = "AF-REVIEW-076";
/// Edited while resolved as confirmed no longer to apply (#1929): the word it
/// was confirmed on is of what it said, so it is opened again first. The
/// finding is the argument.
pub const CONFIRMED_NOT_EDITED: &str = "AF-REVIEW-081";
/// The finding was filed on its node as an element of another profile: it is
/// not said to still apply (FI4, #1853).
pub const FILED_AS_ANOTHER: &str = "AF-REVIEW-078";
/// More than one guideline given: a finding cites one (D1 of the SCCG 0.12
/// plan), and a finding saved citing several, from before SCCG 0.12, is
/// edited to cite one of them (D2). The guidelines given, each once, are the
/// arguments.
pub const SEVERAL_GUIDELINES: &str = "AF-REVIEW-060";
/// Nothing found refused: the pass has an open finding on the node (PK7).
pub const PASS_HAS_FINDINGS: &str = "AF-REVIEW-022";
/// No such mark (PK7).
pub const MARK_UNKNOWN: &str = "AF-REVIEW-023";
/// A resolved finding is not cited as still applying: its problem, back,
/// is filed again (MF18). The finding's id is the argument.
pub const CITED_RESOLVED: &str = "AF-REVIEW-038";
/// A finding cited from another pass than its own (MF18): its id and its
/// pass are the arguments.
pub const CITED_ANOTHER_PASS: &str = "AF-REVIEW-039";
/// A finding said no longer to apply with no reason, or a blank one
/// (#832): the person reads why to judge it.
pub const NO_REASON: &str = "AF-REVIEW-059";
/// A pass the node's profile does not have, or none named where it has
/// passes (PK7).
pub const PASS_UNKNOWN: &str = "AF-REVIEW-027";
/// An ACP's description (R17) asked for as a row of the argument's outline,
/// where only nodes are: it is reviewed as a node is (V14, D4 of the SCCG
/// 0.12 plan), but stands under none. Its id, then each relationship it is
/// the ACP of, are the arguments.
pub const ACP_DESCRIPTION: &str = "AF-REVIEW-040";

/// Why a filing or a change was not made: a code, and what it names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refusal {
    pub code: &'static str,
    pub arguments: Vec<String>,
}

impl Refusal {
    fn new(code: &'static str, arguments: Vec<String>) -> Self {
        Self { code, arguments }
    }
}

/// The case a finding is about: the document, its view (of the whole case)
/// and the catalogue.
#[derive(Clone, Copy)]
pub struct Case<'a> {
    pub document: &'a Document,
    pub view: &'a View,
    pub catalogue: &'a Catalogue,
}

impl<'a> Case<'a> {
    /// The node `id`, or the ACP's description (R17), which is reviewed as
    /// a node is (V14).
    fn node(&self, id: &str) -> Option<&'a Node> {
        reviewed(self.view, id)
    }

    /// Why `id` is not a node of the case, as [`not_a_node`] says.
    pub fn not_a_node(&self, id: &str) -> Refusal {
        not_a_node(self.view, id)
    }
}

/// What a review may be of in `view`: the node `id`, or the ACP's
/// description, a confidence argument written as text (V14).
pub fn reviewed<'a>(view: &'a View, id: &str) -> Option<&'a Node> {
    all_reviewed(view).find(|node| node.id == id)
}

/// Each thing [`reviewed`] finds: the nodes, then the ACPs' descriptions.
pub fn all_reviewed(view: &View) -> impl Iterator<Item = &Node> {
    view.nodes.iter().chain(&view.descriptions)
}

/// Why `id` is not a node of `view`: an ACP's description, named with the
/// relationships it is the ACP of (AF-REVIEW-040), or nothing the case has
/// (AF-REVIEW-001). For an id asked about, not a finding's node: a finding
/// on a claim that is a description now is orphaned, as one whose node is
/// gone, and keeps AF-REVIEW-001.
pub fn not_a_node(view: &View, id: &str) -> Refusal {
    if !view
        .descriptions
        .iter()
        .any(|description| description.id == id)
    {
        return Refusal::new(NODE_UNKNOWN, vec![id.to_owned()]);
    }
    let mut arguments = vec![id.to_owned()];
    for acp in view.acps.iter().filter(|acp| acp.claim == id) {
        if !arguments.contains(&acp.relationship) {
            arguments.push(acp.relationship.clone());
        }
    }
    Refusal::new(ACP_DESCRIPTION, arguments)
}

/// A text in one language, as the file holds it (`lang` is `None` for a
/// text the file gave no language).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Text {
    pub lang: Option<String>,
    pub text: String,
}

/// A finding an accepted proposal resolved: that proposal, and the finding
/// before the accept and after it.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct AcceptedWith {
    pub(crate) proposal: String,
    pub(crate) before: Finding,
    pub(crate) after: Finding,
}

/// The node as it was when a finding was filed (FI1): what tells whether it
/// has changed since (FI4).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FiledAgainst {
    /// Its SCCG element role, as the catalogue writes it.
    pub role: String,
    pub identifier: String,
    /// Its statement, in each language the file holds.
    pub statement: Vec<Text>,
}

impl FiledAgainst {
    /// `node` as it is in `case`, if it has a role.
    fn read(case: Case<'_>, node: &Node) -> Option<Self> {
        let role = role(case.view, node)?;
        Some(Self {
            role: role.as_str().to_owned(),
            identifier: node.identifier.clone(),
            statement: statement(case.document, &node.id),
        })
    }
}

/// The node's own statement, in every language: the first description's
/// values, an expression read as its value. A term context with no
/// statement of its own has none here; its term's definition is the
/// glossary's, not the node's.
fn statement(document: &Document, id: &str) -> Vec<Text> {
    let Some(content) = document
        .get(id)
        .and_then(|element| element.descriptions().next())
        .and_then(|description| description.content())
    else {
        return Vec::new();
    };
    content
        .values()
        .iter()
        .filter_map(|value| {
            af_terms::text::value_text(document, value).map(|text| Text {
                lang: value.lang().map(str::to_owned),
                text: text.to_owned(),
            })
        })
        .collect()
}

/// Whether a finding is open.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "camelCase")]
pub enum Status {
    Open,
    /// Resolved at `at`, by `by`, with an optional note of how; a
    /// challenge with how it ended (CR7), and a finding with no `doubt` with
    /// [`Outcome::NoLongerApplies`] when a person confirmed an agent's word
    /// (#1929), or none.
    Resolved {
        at: f64,
        by: Option<String>,
        note: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        outcome: Option<Outcome>,
        /// How many were confirmed as no longer applying together, this one
        /// with them (#1929), at least two; `None` for one decided alone.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        together: Option<u32>,
    },
    /// Withdrawn at `at` by the reviewer that filed it, through the MCP
    /// client it was filed by (#997): kept, shown as withdrawn with what is
    /// done, and never counted open.
    Withdrawn {
        at: f64,
    },
}

/// A finding (FI1).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Finding {
    /// `F1`, `F2`, …: never reused in a review.
    pub id: String,
    /// The node's SACM id.
    pub node: String,
    /// The guideline ids cited, in the profile's order.
    pub guidelines: Vec<String>,
    /// The pass of the profile that carries them; `None` where the profile
    /// has no passes.
    pub pass: Option<String>,
    /// What is wrong, as the reviewer wrote it.
    pub problem: String,
    /// How to repair it, if the reviewer said.
    pub repair: Option<String>,
    /// Who filed it, if they gave a name.
    pub reviewer: Option<String>,
    pub filed_at: f64,
    pub edited_at: Option<f64>,
    /// The catalogue's version the guidelines are cited from.
    pub sccg_version: String,
    pub filed_against: FiledAgainst,
    #[serde(flatten)]
    pub status: Status,
    /// The MCP client that filed it for its user's agent (MF8, RA16), as
    /// it names itself, [`UNNAMED_CLIENT`] for one
    /// with no name (#965); `None` for a person's, filed in the interface.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub client: Option<String>,
    /// The last time a later review's agent said it still applies, citing
    /// it instead of filing it again (MF18); `None` until one does, and
    /// again after an edit of what it says.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub still_applies: Option<StillApplies>,
    /// The last time a later review's agent said it no longer applies,
    /// with why (#832), for the person to resolve; kept once they resolve
    /// it, as what they resolved it on; `None` until one says it, and
    /// again once the person opens it again, edits it or says it still
    /// applies, or an agent says it still applies. Never resolves it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub no_longer_applies: Option<NoLongerApplies>,
    /// The kind of doubt it is, which makes it a challenge (CR4); `None`
    /// for a finding as FI1 has it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub doubt: Option<Doubt>,
    /// What it said before each amendment by its reviewer (#997), oldest
    /// first: the text as filed, and the latest before each since, at most
    /// [`amend::KEPT`].
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub amended: Vec<Amendment>,
}

/// An agent's word that an open finding of an earlier review still applies
/// (MF18): a re-check of the finding, not a change to it or to the case.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StillApplies {
    pub at: f64,
    /// The reviewer's name, if the agent's user gave one.
    pub by: Option<String>,
    /// The MCP client that said it (MF8), as it names itself,
    /// [`UNNAMED_CLIENT`] for one with no name.
    pub client: Option<String>,
}

/// An agent's word that an open finding of an earlier review no longer
/// applies, and why (#832): the counterpart of [`StillApplies`], for the
/// person to judge. It changes neither the finding's status nor the case.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NoLongerApplies {
    pub at: f64,
    /// The reviewer's name, if the agent's user gave one.
    pub by: Option<String>,
    /// The MCP client that said it (MF8), as it names itself,
    /// [`UNNAMED_CLIENT`] for one with no name.
    pub client: Option<String>,
    /// Why it no longer applies, as the agent wrote it: never blank.
    pub reason: String,
    /// The element as it was when the word was given, which tells whether
    /// the word is out of date ([`Review::standing`], #1929); `None` for a
    /// word an earlier build recorded.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub said_against: Option<FiledAgainst>,
}

/// What a finding says: the guidelines it cites, its problem and repair,
/// and the kind of doubt it is, if it is a challenge (CR4).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Content {
    pub guidelines: Vec<String>,
    pub problem: String,
    pub repair: Option<String>,
    pub doubt: Option<Doubt>,
}

/// Why a finding is stale (FI4).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Change {
    /// The node's role is another: it is reviewed under another profile.
    Role,
    /// Its identifier is another.
    Identifier,
    /// Its statement is another, in some language.
    Statement,
    /// The catalogue does not publish a guideline it cites; for a retired
    /// one, what replaced it.
    Guideline {
        id: String,
        replaced_by: Vec<String>,
    },
    /// A guideline it cites is published, but not in the profile of the
    /// node's role.
    Profile { id: String },
    /// Its guidelines are in another pass of the profile now, or in several.
    /// For a mark: its pass is not the profile's, or holds guidelines it did
    /// not hold in the catalogue the mark was made against (R1 of
    /// `docs/roadmap/sccg-0.12.md`).
    Pass,
}

/// A guideline a version added to a pass: the profile, the pass (`None`
/// for a profile without passes), the guideline.
pub type Added = (&'static str, Option<&'static str>, &'static str);

/// The SCCG versions whose passes this knows, oldest first, the built-in
/// catalogue's last; and, for each but the first, what it added to a pass
/// of a profile as the application reviewed it: the profile, the pass
/// (`None` for a profile without passes), the guideline. SCCG 0.12.0 moved
/// and retired none (`docs/roadmap/sccg-0.12.md`). Its SU.1 in the
/// assumption, justification and context profiles is not here: under
/// 0.11.0 the application added SU.1 to them itself (#1024), so their pass
/// is as it was. SCCG 0.12.1 through 0.14.0 changed packages and text,
/// not a pass's guidelines; 0.15.0 moved LF.5 and LF.7 from the claim's
/// reasoning pass, which lost guidelines and so stays marked; 0.16.0 added
/// AR.2 to its structure pass. 0.17.0 changed text alone: AR.2 asks no more
/// of a claim than it did, so a pass that found nothing still holds. 0.18.0
/// asks of evidence that challenges something whether the challenge is
/// resolved (SU.11). 0.19.0, 0.20.0 and 0.21.0 changed packages alone. A mark
/// of a version not here is of a pass not known, so stale.
pub const PASS_HISTORY: [(&str, &[Added]); 12] = [
    ("0.11.0", &[]),
    (
        "0.12.0",
        &[
            ("claim_review", Some("structure"), "EV.10"),
            ("claim_review", Some("sufficiency"), "SU.7"),
            ("strategy_review", None, "EV.10"),
            ("evidence_review", None, "EV.10"),
        ],
    ),
    ("0.12.1", &[]),
    ("0.12.2", &[]),
    ("0.14.0", &[]),
    (
        "0.15.0",
        &[
            ("claim_review", Some("sufficiency"), "LF.5"),
            ("claim_review", Some("sufficiency"), "LF.7"),
        ],
    ),
    ("0.16.0", &[("claim_review", Some("structure"), "AR.2")]),
    ("0.17.0", &[]),
    ("0.18.0", &[("evidence_review", None, "SU.11")]),
    ("0.19.0", &[]),
    ("0.20.0", &[]),
    ("0.21.0", &[]),
];

/// Whether the pass `pass` of `profile` holds guidelines now, in the
/// catalogue of version `now`, that it did not in version `then` (R1).
/// Unknown versions are taken to differ, as nothing says they do not.
pub fn pass_changed_since(then: &str, now: &str, profile: &str, pass: Option<&str>) -> bool {
    if then == now {
        return false;
    }
    let at = |version: &str| PASS_HISTORY.iter().position(|(each, _)| *each == version);
    let (Some(from), Some(to)) = (at(then), at(now)) else {
        return true;
    };
    if from > to {
        return true;
    }
    PASS_HISTORY[from + 1..=to]
        .iter()
        .flat_map(|(_, added)| added.iter())
        .any(|(each, at_pass, _)| *each == profile && *at_pass == pass)
}

/// A finding against the case as it is (FI4).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum State {
    Current,
    /// Its node has changed since it was filed, or its catalogue has: each
    /// change, in the order of [`Change`].
    Stale(Vec<Change>),
    /// Its node is not in the case.
    Orphaned,
}

/// A reviewer's mark that a pass of a node found nothing (PK7): meaningful
/// against what the pass was given, the node's packet. Stale when the node
/// changes, as a finding is ([`Review::mark_state`]).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Mark {
    /// The node's SACM id.
    pub node: String,
    /// The pass; `None` where the profile has no passes.
    pub pass: Option<String>,
    /// Who marked it, if they gave a name.
    pub by: Option<String>,
    pub at: f64,
    /// The catalogue's version the pass is of.
    pub sccg_version: String,
    pub filed_against: FiledAgainst,
    /// The MCP client that filed it for its user's agent (MF8, RA16), as
    /// it names itself, [`UNNAMED_CLIENT`] for one
    /// with no name (#965); `None` for a person's, filed in the interface.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub client: Option<String>,
    /// The packet it was judged from (#1834): the number of one of the
    /// review's snapshots; `None` for a person's, and for one filed before
    /// it was recorded.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub packet: Option<u32>,
}

/// The findings and proposals of one open case, and the revision of the
/// review.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Review {
    findings: Vec<Finding>,
    /// The number of the last id given: the next is one more, so an id is
    /// never given twice, also after a review is restored.
    last: u32,
    /// The proposals, in the order they were made (PP1). Not written when
    /// there are none, so a copy of findings alone is as step 1 wrote it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    proposals: Vec<Proposal>,
    /// The number of the last proposal id given, as `last` is of findings.
    #[serde(default, skip_serializing_if = "is_zero")]
    last_proposal: u32,
    /// The passes marked as having found nothing (PK7), in the order
    /// marked. Not written when there are none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    marks: Vec<Mark>,
    /// The user's review requests (DL16), in the order asked. Not written
    /// when there are none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    requests: Vec<Request>,
    /// The number of the last request id given, as `last` is of findings.
    #[serde(default, skip_serializing_if = "is_zero")]
    last_request: u32,
    /// The nodes a challenge looked at and found nothing in (CR6), in the
    /// order marked, each a mark with no pass. Not written when there are
    /// none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    challenged: Vec<Mark>,
    /// The guidelines assessed one by one (D3 of the SCCG 0.12 plan), in
    /// the order assessed, one at most for each node and guideline. Not
    /// written when there are none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    assessments: Vec<Assessment>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    snapshots: Vec<availability::Snapshot>,
    /// What was decided of the reports a change affects (WC9, #1489), in the
    /// order first decided. Not written when there are none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    decisions: Vec<Decision>,
    /// What agents suggested be decided (WC11), in the order first
    /// suggested. Not written when there are none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    suggestions: Vec<Suggestion>,
    /// The proposal open, if one is (PP8). Not kept.
    #[serde(skip)]
    open: Option<String>,
    /// Whether the open proposal was started in this opening, not opened
    /// again: only such a one is dropped at close when it changes nothing.
    #[serde(skip)]
    started: bool,
    /// The open proposal's commands when it was opened: a close after a
    /// change to them is an edit, at the time the close is given.
    #[serde(skip)]
    opened_steps: Vec<af_session::Step>,
    /// The proposals built on the open one while it was open (#974), each
    /// with the open one's commands when it was made: a close holds one
    /// stale only when they changed since, not since the opening. Not
    /// kept.
    #[serde(skip)]
    built_while_open: Vec<(String, Vec<af_session::Step>)>,
    /// Not kept: a review read back is taken through [`Review::restore`].
    #[serde(skip)]
    revision: u32,
    /// How many of those went up for which proposal is open alone: one
    /// opened, or closed with nothing in it changed (RT9). Not kept.
    #[serde(skip)]
    shown: u32,
    /// The open proposals waiting to be made again on the case as it is,
    /// one a slice (RS6 of `docs/roadmap/responsiveness.md`). Not kept.
    #[serde(skip)]
    rebasing: proposal::Rebase,
    /// The linked files read now, with their digests (SF6). Not kept.
    #[serde(skip)]
    linked_now: Vec<LinkedDigest>,
    /// The linked files a report opened or a copy restored recorded (SF6).
    /// Not kept here: the report and the copy write their own.
    #[serde(skip)]
    linked_recorded: Vec<LinkedDigest>,
    /// The session revision of each counter goal's recording in this
    /// opening, by finding and counter goal ([`Review::recording`], #1092),
    /// and when the finding was filed. Not kept, and kept across a report
    /// opened: the same finding naming the same counter goal is the same
    /// record.
    #[serde(skip)]
    recordings: std::collections::BTreeMap<(String, String), (u32, f64)>,
    /// Those of `recordings` whose counter goal is in the case, as
    /// [`Review::retake`] last found it, whatever the finding says now: one
    /// Undo or Redo brought back stands there still (#1753). Not kept.
    #[serde(skip)]
    standing: Vec<(String, String)>,
    /// The findings resolved by accepting a proposal, each with that
    /// proposal and what the accept made of it, until anything else resolves
    /// them: which of them [`Review::reopen_proposal`] puts back (#1800).
    /// Not kept, as an accept read back is not known to be undone.
    #[serde(skip)]
    resolved_with: std::collections::BTreeMap<String, AcceptedWith>,
    /// The findings a node not their counter goal took recorded from
    /// ([`Review::retake`]), with the status and agent's word they had.
    /// Not kept.
    #[serde(skip)]
    taken: std::collections::BTreeMap<String, (Status, Option<NoLongerApplies>)>,
    /// The recorded challenges [`Review::retake`] last found open again,
    /// their counter goal gone; `None` for a review read back, not yet
    /// looked at. Not kept.
    #[serde(skip)]
    gone: Gone,
    /// The findings removed in this opening that a counter goal was recorded
    /// for, each given back by [`Review::retake`] with it (#1854). Not kept.
    #[serde(skip)]
    removed: Vec<Finding>,
    /// Each counter goal a finding's status has named since the review was
    /// read, by finding and when it was filed: one opened again, or resolved
    /// otherwise, names it no longer (#1854). Not kept.
    #[serde(skip)]
    named: BTreeSet<(String, u64, String)>,
    /// The decisions a person made on findings in this opening, the last at
    /// the end, for [`Review::take_back`] (#1929). Not kept.
    #[serde(skip)]
    decided: Vec<confirm::Decided>,
    /// The case's last change Undo can take back, by its revision, when the
    /// next decision is made ([`Review::at_step`]). Not kept.
    #[serde(skip)]
    step: u32,
}

/// Which recorded challenges are open again, as last found: a new review has
/// none, one read back is not known yet.
#[derive(Clone, Debug, PartialEq)]
enum Gone {
    Unread,
    Found(BTreeSet<String>),
}

impl Default for Gone {
    fn default() -> Self {
        Self::Found(BTreeSet::new())
    }
}

fn is_zero(number: &u32) -> bool {
    *number == 0
}

/// The highest number an id of a finding, a proposal or a request ends in.
/// Every id is one more than the last, so none is given twice; a report
/// numbered higher is refused (RR3), or the next one would have no number of
/// its own.
pub const ID_MAX: u32 = 999_999_999;

/// The id given after the one numbered `last`: `prefix` and one more; past
/// [`ID_MAX`], the lowest number no id of `held` has. With it, the number
/// that is the last then.
fn next_id<'a>(prefix: char, last: u32, held: impl Iterator<Item = &'a str>) -> (String, u32) {
    if let Some(next) = last.checked_add(1).filter(|next| *next <= ID_MAX) {
        return (format!("{prefix}{next}"), next);
    }
    let held: HashSet<&str> = held.collect();
    let free = (1u64..)
        .map(|number| format!("{prefix}{number}"))
        .find(|id| !held.contains(id.as_str()))
        .unwrap_or_default();
    (free, last)
}

/// The number of `id`, as every id of a finding (`F`), a proposal (`P`) or a
/// request (`R`) is given: `prefix`, then a number from 1 to [`ID_MAX`] in
/// digits alone, with no sign and no zero before it. `None` for any other,
/// such as `R+5` or `R01`, which a report is refused for. It is the one
/// reading of such an id, so none is taken in one place and not in another.
pub fn id_number(prefix: char, id: &str) -> Option<u32> {
    let digits = id.strip_prefix(prefix)?;
    if digits.starts_with('0') || !digits.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    digits.parse().ok().filter(|number| *number <= ID_MAX)
}

/// The highest number of `ids`, 0 for none.
fn highest<'a>(prefix: char, ids: impl Iterator<Item = &'a str>) -> u32 {
    ids.filter_map(|id| id_number(prefix, id))
        .max()
        .unwrap_or(0)
}

impl Review {
    pub fn new() -> Self {
        Self::default()
    }

    /// The findings, in the order they were filed.
    pub fn findings(&self) -> &[Finding] {
        &self.findings
    }

    /// The finding `id`.
    pub fn finding(&self, id: &str) -> Option<&Finding> {
        self.findings.iter().find(|finding| finding.id == id)
    }

    /// Whether it holds no finding, mark, request, decision or proposal.
    /// A proposal started and not yet changed is not counted: closed, it
    /// is dropped, so nothing would be lost (PP8).
    pub fn is_empty(&self) -> bool {
        self.findings.is_empty()
            && self.marks.is_empty()
            && self.assessments.is_empty()
            && self.snapshots.is_empty()
            && self.challenged.is_empty()
            && self.requests.is_empty()
            && self.decisions.is_empty()
            && self.suggestions.is_empty()
            && self.held().next().is_none()
    }

    /// The passes marked as having found nothing (PK7).
    pub fn marks(&self) -> &[Mark] {
        &self.marks
    }

    /// Marks `pass` of `node` as having found nothing (PK7), by `by`: the
    /// pass's id, or `None` for a profile without passes. Marked again, the
    /// mark is taken against the node as it is now. Refused while the node
    /// has an open finding in the pass.
    pub fn mark_nothing_found(
        &mut self,
        case: Case<'_>,
        node: &str,
        pass: Option<&str>,
        by: Option<&str>,
        at: f64,
    ) -> Result<Mark, Refusal> {
        self.not_proposing(PROPOSING)?;
        self.mark_nothing_found_by(case, node, pass, by, None, at)
    }

    /// [`Review::mark_nothing_found`] for an agent: the mark names the MCP
    /// `client` that made it (MF8). Taken while a proposal is open (AU5):
    /// `case` is the case an agent reads (DL11), not the proposal shown.
    pub fn mark_nothing_found_by(
        &mut self,
        case: Case<'_>,
        node: &str,
        pass: Option<&str>,
        by: Option<&str>,
        client: Option<&str>,
        at: f64,
    ) -> Result<Mark, Refusal> {
        let at_node = case.node(node).ok_or_else(|| case.not_a_node(node))?;
        let filed_against = FiledAgainst::read(case, at_node)
            .ok_or_else(|| Refusal::new(NO_PROFILE, vec![node.to_owned()]))?;
        let profile = role(case.view, at_node)
            .and_then(|found| profile_of(case.catalogue, found))
            .ok_or_else(|| Refusal::new(NO_PROFILE, vec![node.to_owned()]))?;
        let known = if profile.review_passes.is_empty() {
            pass.is_none()
        } else {
            pass.is_some_and(|id| profile.review_passes.iter().any(|each| each.id == id))
        };
        if !known {
            return Err(Refusal::new(
                PASS_UNKNOWN,
                vec![pass.unwrap_or_default().to_owned(), profile.id.clone()],
            ));
        }
        if let Some(open) = self.findings.iter().find(|finding| {
            finding.node == node
                && (self.passes_now(case, finding).iter()).any(|each| each.as_deref() == pass)
                && finding.is_open_in(case.view)
        }) {
            return Err(Refusal::new(PASS_HAS_FINDINGS, vec![open.id.clone()]));
        }
        let mark = Mark {
            node: node.to_owned(),
            pass: pass.map(str::to_owned),
            by: text(by),
            at,
            sccg_version: case.catalogue.sccg_version.clone(),
            filed_against,
            client: client_of(client),
            packet: None,
        };
        let index = match self
            .marks
            .iter()
            .position(|each| each.node == node && each.pass.as_deref() == pass)
        {
            Some(index) => {
                self.marks[index] = mark;
                index
            }
            None => {
                self.marks.push(mark);
                self.marks.len() - 1
            }
        };
        let mark = self.marks[index].clone();
        self.drop_superseded(case, node);
        self.revision += 1;
        Ok(mark)
    }

    /// Removes the mark of `pass` of `node`; where it has none, what was
    /// assessed of the pass one guideline at a time (D3), so that a pass an
    /// agent found nothing in either way can be set back.
    pub fn remove_mark(&mut self, node: &str, pass: Option<&str>) -> Result<(), Refusal> {
        self.not_proposing(PROPOSING)?;
        let (marks, assessments) = (self.marks.len(), self.assessments.len());
        self.marks
            .retain(|each| !(each.node == node && each.pass.as_deref() == pass));
        if self.marks.len() == marks {
            self.assessments
                .retain(|each| !(each.node == node && each.pass.as_deref() == pass));
            if self.assessments.len() == assessments {
                return Err(Refusal::new(
                    MARK_UNKNOWN,
                    vec![node.to_owned(), pass.unwrap_or_default().to_owned()],
                ));
            }
        }
        self.revision += 1;
        Ok(())
    }

    /// `mark` against the case as it is: as a finding's state (FI4), its
    /// pass no longer the profile's being a change of pass.
    pub fn mark_state(&self, case: Case<'_>, mark: &Mark) -> State {
        pass_state(
            case,
            &mark.node,
            mark.pass.as_deref(),
            &mark.sccg_version,
            &mark.filed_against,
        )
    }

    /// The first of its ids that is not one the application gives
    /// ([`id_number`]), or the count of the kind (`next.finding`,
    /// `next.proposal`, `next.request`) that is above [`ID_MAX`].
    fn misnumbered(&self) -> Option<String> {
        let findings = self.findings.iter().map(|each| ('F', &each.id));
        let proposals = self.proposals.iter().map(|each| ('P', &each.id));
        let requests = self.requests.iter().map(|each| ('R', &each.id));
        [
            ("next.finding", self.last),
            ("next.proposal", self.last_proposal),
            ("next.request", self.last_request),
        ]
        .into_iter()
        .find(|(_, last)| *last > ID_MAX)
        .map(|(kind, _)| kind.to_owned())
        .or_else(|| {
            findings
                .chain(proposals)
                .chain(requests)
                .find(|(prefix, id)| id_number(*prefix, id).is_none())
                .map(|(_, id)| id.clone())
        })
    }

    /// The id of the next proposal, counted.
    fn new_proposal_id(&mut self) -> String {
        let held = self.proposals.iter().map(|each| each.id.as_str());
        let (id, last) = next_id('P', self.last_proposal, held);
        self.last_proposal = last;
        id
    }

    /// Goes up with every change to the findings or the proposals, or to
    /// which proposal is open, and only then.
    pub fn revision(&self) -> u32 {
        self.revision
    }

    /// Goes up with every change to the findings or the proposals, and not
    /// with which proposal is open: a proposal opened and closed with
    /// nothing in it changed leaves it as it was, so that choosing one in
    /// the Review tab, which previews it (RT9), is not a change to save
    /// (RR8).
    pub fn kept_revision(&self) -> u32 {
        self.revision - self.shown
    }

    /// Takes the findings and proposals of `kept`, a review read back (the
    /// recovery copy, FI12, PP11), in place of these: a change, so the
    /// revision goes up from this review's, never back to the one `kept` was
    /// written at. The next id is above every id `kept` holds, whatever it
    /// says its last was; or, where there is none up to [`ID_MAX`], one it
    /// does not hold: a copy an earlier build kept of a report it should have
    /// refused is restored, as the case's edits are in it. `case` is the case restored with it: a proposal
    /// current when the copy was made is made against it; any other is
    /// stale until made again. Nothing is open after it.
    pub fn restore(&mut self, mut kept: Review, case: &Document) {
        self.restore_proposals(&mut kept, case);
        self.linked_recorded = std::mem::take(&mut kept.linked_recorded);
        self.restore_requests(&mut kept);
        let highest = highest('F', kept.findings.iter().map(|each| each.id.as_str()));
        self.last = kept.last.max(highest).max(self.last).min(ID_MAX);
        self.findings = kept.findings;
        self.taken.clear();
        self.removed.clear();
        self.named.clear();
        self.gone = Gone::Unread;
        self.resolved_with.clear();
        self.decided.clear();
        self.marks = kept.marks;
        self.assessments = kept.assessments;
        self.snapshots = kept.snapshots;
        self.challenged = kept.challenged;
        self.decisions = kept.decisions;
        self.suggestions = kept.suggestions;
        self.revision += 1;
    }

    /// Takes the review a report holds in place of this one (RR6): as
    /// [`Review::restore`], but the next ids follow the report's, not this
    /// review's.
    pub fn replace(&mut self, kept: Review, case: &Document) {
        self.last = 0;
        self.last_proposal = 0;
        self.last_request = 0;
        self.restore(kept, case);
    }

    /// Files a finding on `node` (FI3): checked against the catalogue and
    /// the node's profile, refused with a code if it does not pass.
    pub fn file(
        &mut self,
        case: Case<'_>,
        node: &str,
        content: Content,
        reviewer: Option<&str>,
        at: f64,
    ) -> Result<&Finding, Refusal> {
        self.not_proposing(PROPOSING)?;
        self.file_by(case, node, content, reviewer, None, at)
    }

    /// [`Review::file`] for an agent: the finding names the MCP `client`
    /// that filed it (MF8), beside the reviewer's name if it gave one.
    /// Taken while a proposal is open (AU5): `case` is the case an agent
    /// reads (DL11), not the proposal shown.
    pub fn file_by(
        &mut self,
        case: Case<'_>,
        node: &str,
        content: Content,
        reviewer: Option<&str>,
        client: Option<&str>,
        at: f64,
    ) -> Result<&Finding, Refusal> {
        let at_node = case.node(node).ok_or_else(|| case.not_a_node(node))?;
        let filed_against = FiledAgainst::read(case, at_node)
            .ok_or_else(|| Refusal::new(NO_PROFILE, vec![node.to_owned()]))?;
        let (guidelines, pass) = checked_one(case, at_node, &content.guidelines)?;
        let problem = problem(&content.problem)?;
        // CR4: an agent filing on a node of the challenge request active
        // says which kind of doubt it is.
        if client.is_some() && content.doubt.is_none() {
            self.doubt_needed(node)?;
        }
        let held = self.findings.iter().map(|each| each.id.as_str());
        let (id, last) = next_id('F', self.last, held);
        self.last = last;
        self.findings.push(Finding {
            id,
            node: node.to_owned(),
            guidelines,
            pass,
            problem,
            repair: text(content.repair.as_deref()),
            reviewer: text(reviewer),
            filed_at: at,
            edited_at: None,
            sccg_version: case.catalogue.sccg_version.clone(),
            filed_against,
            status: Status::Open,
            client: client_of(client),
            still_applies: None,
            no_longer_applies: None,
            doubt: content.doubt,
            amended: Vec::new(),
        });
        self.revision += 1;
        let index = self.findings.len() - 1;
        self.unmark(case, index);
        Ok(&self.findings[index])
    }

    /// Whether [`Review::file_by`] would file `content` on `node`, by
    /// `client`, refused with the same code if not, filing nothing: what
    /// an application checks before counting an agent's finding (#1151).
    ///
    /// # Errors
    ///
    /// As [`Review::file_by`].
    pub fn may_file_by(
        &self,
        case: Case<'_>,
        node: &str,
        content: &Content,
        client: Option<&str>,
    ) -> Result<(), Refusal> {
        let at_node = case.node(node).ok_or_else(|| case.not_a_node(node))?;
        FiledAgainst::read(case, at_node)
            .ok_or_else(|| Refusal::new(NO_PROFILE, vec![node.to_owned()]))?;
        checked_one(case, at_node, &content.guidelines)?;
        problem(&content.problem)?;
        // CR4: an agent filing on a node of the challenge request active
        // says which kind of doubt it is.
        if client.is_some() && content.doubt.is_none() {
            self.doubt_needed(node)?;
        }
        Ok(())
    }

    /// Changes what finding `id` says (FI3). New guidelines are checked
    /// against its node as it is now, so they cannot be changed while the
    /// node is gone; a change of the texts alone is always accepted, so the
    /// words of a stale or orphaned finding can be corrected. Guidelines
    /// checked again are cited from the catalogue built in, whose version
    /// the finding then carries. The node it was filed against is kept:
    /// **Still applies** ([`Review::confirm`]) takes the node as it is.
    ///
    /// A finding cites one guideline (D1 of the SCCG 0.12 plan): one saved
    /// citing several, from before SCCG 0.12, is kept as it is until an edit,
    /// which chooses one of them, or another (D2).
    ///
    /// # Errors
    ///
    /// `AF-REVIEW-060` for more than one guideline, also when they are the
    /// several the finding cites; otherwise what [`Review::file`] refuses.
    pub fn edit(
        &mut self,
        case: Case<'_>,
        id: &str,
        content: Content,
        at: f64,
    ) -> Result<&Finding, Refusal> {
        self.not_proposing(PROPOSING)?;
        let index = self.index(id)?;
        one(&content.guidelines)?;
        let finding = &self.findings[index];
        let cited: BTreeSet<&str> = finding.guidelines.iter().map(String::as_str).collect();
        let asked: BTreeSet<&str> = content.guidelines.iter().map(String::as_str).collect();
        let (guidelines, pass, version, filed_as) = if asked == cited {
            (
                finding.guidelines.clone(),
                finding.pass.clone(),
                finding.sccg_version.clone(),
                finding.filed_against.role.clone(),
            )
        } else {
            let at_node = case
                .node(&finding.node)
                .ok_or_else(|| Refusal::new(NODE_UNKNOWN, vec![finding.node.clone()]))?;
            let Some(role) = role(case.view, at_node) else {
                return Err(Refusal::new(NO_PROFILE, vec![finding.node.clone()]));
            };
            let (guidelines, pass) = checked_one(case, at_node, &content.guidelines)?;
            // Chosen for the element it is now, as whose finding it can be
            // said to still apply (#1853); its words are as they were.
            (
                guidelines,
                pass,
                case.catalogue.sccg_version.clone(),
                role.as_str().to_owned(),
            )
        };
        let problem = problem(&content.problem)?;
        let repair = text(content.repair.as_deref());
        let finding = &mut self.findings[index];
        // A challenge resolved ended one of CR7's ways, which a finding with
        // no doubt does not: whether it is one is not changed once resolved.
        if finding.status != Status::Open && finding.doubt.is_some() != content.doubt.is_some() {
            return Err(Refusal::new(OUTCOME_NOT_OF_FINDING, vec![id.to_owned()]));
        }
        if finding.guidelines == guidelines
            && finding.problem == problem
            && finding.repair == repair
            && finding.sccg_version == version
            && finding.doubt == content.doubt
        {
            return Ok(&self.findings[index]);
        }
        if finding.confirmed() {
            return Err(Refusal::new(CONFIRMED_NOT_EDITED, vec![id.to_owned()]));
        }
        finding.doubt = content.doubt;
        finding.sccg_version = version;
        finding.filed_against.role = filed_as;
        finding.guidelines = guidelines;
        finding.pass = pass;
        finding.problem = problem;
        finding.repair = repair;
        finding.edited_at = Some(at);
        // What was said to still apply, or no longer to, is of what it said
        // before; but not of one resolved, whose word it was resolved on.
        finding.still_applies = None;
        if finding.status == Status::Open {
            finding.no_longer_applies = None;
        }
        self.revision += 1;
        self.unmark(case, index);
        Ok(&self.findings[index])
    }

    /// Resolves finding `id`, by `by`, with an optional note of how. A
    /// resolved finding is resolved again with the new note. An agent's
    /// word that it still applies (MF18) goes: it was given before. One
    /// that it no longer applies (#832) stays, as what the person resolved
    /// it on, and when, which a request's progress counts; it goes when
    /// the finding is opened again.
    ///
    /// # Errors
    ///
    /// `AF-REVIEW-050` for a challenge, which is resolved one of CR7's
    /// ways ([`Review::resolve_challenge`], [`Review::recorded`]), and
    /// `AF-REVIEW-056` for one its reviewer withdrew (#997, #1753).
    pub fn resolve(
        &mut self,
        id: &str,
        by: Option<&str>,
        note: Option<&str>,
        at: f64,
    ) -> Result<&Finding, Refusal> {
        self.not_proposing(PROPOSING)?;
        let index = self.index(id)?;
        if self.findings[index].doubt.is_some() {
            return Err(Refusal::new(OUTCOME_NOT_OF_FINDING, vec![id.to_owned()]));
        }
        self.not_withdrawn(index)?;
        Ok(self.decide_at(index, by, note, None, at))
    }

    /// Resolves the finding at `index` with `outcome`, as
    /// [`Review::resolve`] says.
    pub(crate) fn resolve_at(
        &mut self,
        index: usize,
        by: Option<&str>,
        note: Option<&str>,
        outcome: Option<Outcome>,
        at: f64,
    ) -> &Finding {
        let (by, note) = (text(by), text(note));
        let finding = &mut self.findings[index];
        // An accept's is the person's own from now, given now (#1800).
        let accepted = self.resolved_with.remove(&finding.id).is_some();
        // Resolved already, by the same, with the same note and outcome: no
        // change.
        if accepted
            || !matches!(&finding.status, Status::Resolved { by: was_by, note: was_note, outcome: was, .. } if *was_by == by && *was_note == note && *was == outcome)
        {
            finding.status = Status::Resolved {
                at,
                by,
                note,
                outcome,
                together: None,
            };
            finding.still_applies = None;
            self.revision += 1;
        }
        &self.findings[index]
    }

    /// Refused with [`amend::FINDING_WITHDRAWN`] when the finding at `index`
    /// was withdrawn by its reviewer (#997): it stays so, and the person
    /// files their own if they disagree.
    pub(crate) fn not_withdrawn(&self, index: usize) -> Result<(), Refusal> {
        let finding = &self.findings[index];
        match finding.status {
            Status::Withdrawn { .. } => Err(Refusal::new(
                amend::FINDING_WITHDRAWN,
                vec![finding.id.clone()],
            )),
            _ => Ok(()),
        }
    }

    /// Opens finding `id` again, against `case` as it is: not a
    /// challenge recorded in it, or refuted and recorded, while its counter
    /// goal stands there, which would be named by no finding (#1753).
    ///
    /// # Errors
    ///
    /// `AF-REVIEW-018` while a proposal is open, `AF-REVIEW-009` for no such
    /// finding, `AF-REVIEW-056` for one its reviewer withdrew, and
    /// `AF-REVIEW-051` as [`Review::recordable`] says.
    pub fn reopen_in(&mut self, case: Case<'_>, id: &str) -> Result<&Finding, Refusal> {
        if self.findings[self.index(id)?].doubt.is_some() {
            self.recordable(case.view, id)?;
        }
        let index = self.index(id)?;
        let deciding = self.deciding(index);
        self.reopen(case, id)?;
        self.decided_on(index, deciding);
        Ok(&self.findings[index])
    }

    /// Opens finding `id` again, whatever `case` holds of it: outside this
    /// crate, [`Review::reopen_in`] does.
    pub(crate) fn reopen(&mut self, case: Case<'_>, id: &str) -> Result<&Finding, Refusal> {
        self.not_proposing(PROPOSING)?;
        let index = self.index(id)?;
        self.not_withdrawn(index)?;
        if self.findings[index].status != Status::Open {
            self.findings[index].status = Status::Open;
            // Said no longer to apply before it was resolved: opened again,
            // the person judges it applies (#832).
            self.findings[index].no_longer_applies = None;
            self.revision += 1;
            self.unmark(case, index);
        }
        Ok(&self.findings[index])
    }

    /// The reviewer says finding `id` still applies to its node as it is
    /// now (FI4): it is filed against the node's present text and role. Its
    /// guidelines are checked against that role's profile. One filed on the
    /// node as an element of another profile is refused, also where both
    /// profiles have its guideline (#1853): it is given another guideline,
    /// or resolved. An agent's word that it still applies (MF18), of
    /// the node as it was, goes; an agent's word that it no longer applies
    /// (#832) goes whatever the node is: the person says it still does. Not
    /// from one resolved on that word (#1929), which it is the reason of.
    pub fn confirm(&mut self, case: Case<'_>, id: &str) -> Result<&Finding, Refusal> {
        self.not_proposing(PROPOSING)?;
        let index = self.index(id)?;
        let node = self.findings[index].node.clone();
        let at_node = case
            .node(&node)
            .ok_or_else(|| Refusal::new(NODE_UNKNOWN, vec![node.clone()]))?;
        let filed_against = FiledAgainst::read(case, at_node)
            .ok_or_else(|| Refusal::new(NO_PROFILE, vec![node.clone()]))?;
        let (guidelines, pass) = checked(case, at_node, &self.findings[index].guidelines)?;
        let then = &self.findings[index].filed_against.role;
        if *then != filed_against.role
            && profile_as_filed(case.catalogue, then)
                != profile_as_filed(case.catalogue, &filed_against.role)
        {
            return Err(Refusal::new(FILED_AS_ANOTHER, vec![id.to_owned()]));
        }
        let deciding = self.deciding(index);
        let finding = &mut self.findings[index];
        let kept = finding.confirmed();
        let version = &case.catalogue.sccg_version;
        if finding.filed_against != filed_against
            || finding.guidelines != guidelines
            || finding.pass != pass
            || finding.sccg_version != *version
        {
            finding.filed_against = filed_against;
            finding.guidelines = guidelines;
            finding.pass = pass;
            finding.sccg_version = version.clone();
            finding.still_applies = None;
            if !kept {
                finding.no_longer_applies = None;
            }
            self.revision += 1;
            self.unmark(case, index);
        } else if !kept && finding.no_longer_applies.take().is_some() {
            self.revision += 1;
        }
        self.decided_on(index, deciding);
        Ok(&self.findings[index])
    }

    /// An agent says that finding `id`, open, of `node` and in `pass`, still
    /// applies (MF18): a later review cites it instead of filing it again.
    /// The finding's text, status and the node it was filed against stay as
    /// they are, so a stale one stays stale for its person to judge (FI4);
    /// only who said it and when are kept, the last time. An earlier word
    /// that it no longer applies (#832) goes. Taken while a proposal is
    /// open, as an agent's filing is (AU5).
    ///
    /// # Errors
    ///
    /// `AF-REVIEW-009` for no such finding, `AF-REVIEW-024` for one of
    /// another node, `AF-REVIEW-039` for one of another pass,
    /// `AF-REVIEW-056` for one withdrawn, and `AF-REVIEW-038` for one
    /// resolved.
    pub fn still_applies_by(
        &mut self,
        id: &str,
        node: &str,
        pass: Option<&str>,
        by: Option<&str>,
        client: Option<&str>,
        at: f64,
    ) -> Result<&Finding, Refusal> {
        self.still_applies(None, id, node, pass, by, client, at)
    }

    /// As [`Review::still_applies_by`], against `view`, the case as it is:
    /// a challenge recorded whose counter goal is not a node of it is open
    /// again (CR7, [`Finding::is_open_in`]), and is cited as an open one is.
    ///
    /// # Errors
    ///
    /// As [`Review::still_applies_by`].
    #[allow(clippy::too_many_arguments)]
    pub fn still_applies_in(
        &mut self,
        view: &View,
        id: &str,
        node: &str,
        pass: Option<&str>,
        by: Option<&str>,
        client: Option<&str>,
        at: f64,
    ) -> Result<&Finding, Refusal> {
        self.still_applies(Some(view), id, node, pass, by, client, at)
    }

    #[allow(clippy::too_many_arguments)]
    fn still_applies(
        &mut self,
        view: Option<&View>,
        id: &str,
        node: &str,
        pass: Option<&str>,
        by: Option<&str>,
        client: Option<&str>,
        at: f64,
    ) -> Result<&Finding, Refusal> {
        let index = self.said_of(view, id, node, pass)?;
        let finding = &mut self.findings[index];
        finding.still_applies = Some(StillApplies {
            at,
            by: text(by),
            client: client_of(client),
        });
        // The later word holds: it applies again.
        finding.no_longer_applies = None;
        self.revision += 1;
        Ok(&self.findings[index])
    }

    /// An agent says that finding `id`, open, of `node` and in `pass`, no
    /// longer applies, and why (#832): the counterpart of
    /// [`Review::still_applies_in`]. The finding stays open, with its text
    /// and what it was filed against, for the person to confirm
    /// ([`Review::confirm_no_longer`]) or not; only the word is kept, the
    /// last time, with who said it, when and why, and the element as it is
    /// in `case` (#1929). An earlier word that it still applies goes. Taken
    /// while a proposal is open, as an agent's filing is (AU5). A challenge
    /// recorded whose counter goal is not a node of the case is open again
    /// (CR7), and is said so as an open one is.
    ///
    /// # Errors
    ///
    /// As [`Review::still_applies_by`], and [`NO_REASON`] for a blank
    /// reason.
    #[allow(clippy::too_many_arguments)]
    pub fn no_longer_applies_by(
        &mut self,
        case: Case<'_>,
        id: &str,
        node: &str,
        pass: Option<&str>,
        reason: &str,
        by: Option<&str>,
        client: Option<&str>,
        at: f64,
    ) -> Result<&Finding, Refusal> {
        let index = self.said_of(Some(case.view), id, node, pass)?;
        if reason.trim().is_empty() {
            return Err(Refusal::new(NO_REASON, vec![id.to_owned()]));
        }
        let finding = &mut self.findings[index];
        finding.no_longer_applies = Some(NoLongerApplies {
            at,
            by: text(by),
            client: client_of(client),
            reason: reason.to_owned(),
            said_against: FiledAgainst::now(case, node),
        });
        // The later word holds: it no longer applies.
        finding.still_applies = None;
        self.revision += 1;
        Ok(&self.findings[index])
    }

    /// The index of finding `id`, if an agent may say of it, from `node`'s
    /// packet and `pass`, that it still applies or no longer does: open
    /// (against `view` when given, CR7), of that node and pass, and not
    /// withdrawn.
    fn said_of(
        &self,
        view: Option<&View>,
        id: &str,
        node: &str,
        pass: Option<&str>,
    ) -> Result<usize, Refusal> {
        let index = self.index(id)?;
        let finding = &self.findings[index];
        if finding.node != node {
            return Err(Refusal::new(
                packet::NOT_THE_PACKETS_NODE,
                vec![finding.node.clone(), node.to_owned()],
            ));
        }
        if finding.pass.as_deref() != pass {
            return Err(Refusal::new(
                CITED_ANOTHER_PASS,
                vec![id.to_owned(), finding.pass.clone().unwrap_or_default()],
            ));
        }
        if matches!(finding.status, Status::Withdrawn { .. }) {
            return Err(Refusal::new(amend::FINDING_WITHDRAWN, vec![id.to_owned()]));
        }
        let open = match view {
            Some(view) => finding.is_open_in(view),
            None => finding.status == Status::Open,
        };
        if !open {
            return Err(Refusal::new(CITED_RESOLVED, vec![id.to_owned()]));
        }
        Ok(index)
    }

    /// Removes finding `id`: one filed by mistake. Its id is not given again
    /// while there is a higher number to give: past [`ID_MAX`], which only a
    /// report numbered so high by hand comes near, the lowest number that no
    /// finding has is given, and this may be it.
    ///
    /// # Errors
    ///
    /// `AF-REVIEW-018` while a proposal is open, `AF-REVIEW-009` for no such
    /// finding, and `AF-REVIEW-051` for a challenge recorded, or refuted and
    /// recorded, while its counter goal stands in `view`, the case as it is:
    /// it would be explained by no finding (#1853).
    pub fn remove_in(&mut self, view: &View, id: &str) -> Result<Finding, Refusal> {
        self.not_proposing(PROPOSING)?;
        let index = self.index(id)?;
        self.not_standing(view, index)?;
        self.revision += 1;
        let finding = self.findings.remove(index);
        // Undo or Redo may bring its counter goal back (#1854).
        if self.recorded_as(&finding).next().is_some() {
            self.removed.push(finding.clone());
        }
        Ok(finding)
    }

    /// The pass that carries `finding`'s guideline now: a release of SCCG may
    /// have moved it since the finding was filed ([`PASS_HISTORY`]). The pass
    /// it was filed in, where its guidelines are of no one pass now.
    pub fn pass_now(&self, case: Case<'_>, finding: &Finding) -> Option<String> {
        case.node(&finding.node)
            .and_then(|node| checked(case, node, &finding.guidelines).ok())
            .map_or_else(|| finding.pass.clone(), |(_, pass)| pass)
    }

    /// The passes `finding` is of now: [`Review::pass_now`], and for one
    /// saved citing several guidelines, before SCCG 0.12, each that carries
    /// one of them. Open, it is open in each (PK7).
    fn passes_now(&self, case: Case<'_>, finding: &Finding) -> Vec<Option<String>> {
        let mut passes = vec![self.pass_now(case, finding)];
        let profile = case
            .node(&finding.node)
            .and_then(|node| role(case.view, node))
            .and_then(|role| profile_of(case.catalogue, role));
        for each in profile.iter().flat_map(|profile| &profile.review_passes) {
            let pass = Some(each.id.clone());
            if !passes.contains(&pass)
                && (finding.guidelines.iter()).any(|id| each.guideline_ids.contains(id))
            {
                passes.push(pass);
            }
        }
        passes
    }

    /// The pass finding `id` holds, for a reviewer who names it by `pass`,
    /// the one that carries its guideline now ([`Review::pass_now`]);
    /// refused as [`Review::still_applies_in`] refuses another pass.
    pub fn pass_as_filed(
        &self,
        case: Case<'_>,
        id: &str,
        pass: Option<&str>,
    ) -> Result<Option<String>, Refusal> {
        let finding = &self.findings[self.index(id)?];
        let now = self.pass_now(case, finding);
        if now == finding.pass {
            return Ok(pass.map(str::to_owned));
        }
        if now.as_deref() != pass {
            return Err(Refusal::new(
                CITED_ANOTHER_PASS,
                vec![id.to_owned(), now.unwrap_or_default()],
            ));
        }
        Ok(finding.pass.clone())
    }

    /// Finding `id` against the case as it is (FI4).
    pub fn state(&self, case: Case<'_>, finding: &Finding) -> State {
        let Some(node) = case.node(&finding.node) else {
            return State::Orphaned;
        };
        let mut changes = element_changes(case, node, &finding.filed_against);
        for id in &finding.guidelines {
            if case
                .catalogue
                .guidelines
                .iter()
                .any(|guideline| guideline.id == *id)
            {
                continue;
            }
            let replaced_by = case
                .catalogue
                .retired_guidelines
                .iter()
                .find(|retired| retired.id == *id)
                .map(|retired| retired.replaced_by.clone())
                .unwrap_or_default();
            changes.push(Change::Guideline {
                id: id.clone(),
                replaced_by,
            });
        }
        // The role unchanged, the catalogue may have moved a guideline out
        // of its profile, or into another pass (a review restored from a copy
        // another build wrote).
        if !changes.contains(&Change::Role)
            && !changes
                .iter()
                .any(|change| matches!(change, Change::Guideline { .. }))
        {
            match checked(case, node, &finding.guidelines) {
                Err(refusal) if refusal.code == GUIDELINE_NOT_IN_PROFILE => {
                    changes.push(Change::Profile {
                        id: refusal.arguments.first().cloned().unwrap_or_default(),
                    });
                }
                Err(refusal) if refusal.code == PASSES_MIXED => changes.push(Change::Pass),
                Ok((_, pass)) if pass != finding.pass => changes.push(Change::Pass),
                _ => {}
            }
        }
        if changes.is_empty() {
            State::Current
        } else {
            State::Stale(changes)
        }
    }

    /// Takes away the mark of each pass finding `index` is open in (PK7): a
    /// pass with an open finding has not found nothing. The pass is the one
    /// that carries its guideline now, not the one it was filed in (#1853).
    /// A challenge open on a node takes away its mark of CR6 too.
    pub(crate) fn unmark(&mut self, case: Case<'_>, index: usize) {
        let finding = &self.findings[index];
        if finding.status != Status::Open {
            return;
        }
        if finding.doubt.is_some() {
            let node = finding.node.clone();
            self.challenged.retain(|mark| mark.node != node);
        }
        self.unmark_passes(case, index);
    }

    /// Takes away the mark of each pass finding `index` is of, and what was
    /// assessed of its guidelines; whether there was any. Not the mark of
    /// CR6, which a challenge open again leaves (FI14).
    fn unmark_passes(&mut self, case: Case<'_>, index: usize) -> bool {
        let finding = &self.findings[index];
        let (node, passes) = (finding.node.clone(), self.passes_now(case, finding));
        let guidelines = finding.guidelines.clone();
        let held = self.marks.len() + self.assessments.len();
        self.marks
            .retain(|mark| !(mark.node == node && passes.contains(&mark.pass)));
        // An open finding is its guideline's assessment, `finding` (D3):
        // what was assessed of it before is taken away.
        self.assessments.retain(|assessment| {
            !(assessment.node == node && guidelines.contains(&assessment.guideline))
        });
        self.marks.len() + self.assessments.len() != held
    }

    fn index(&self, id: &str) -> Result<usize, Refusal> {
        self.findings
            .iter()
            .position(|finding| finding.id == id)
            .ok_or_else(|| Refusal::new(FINDING_UNKNOWN, vec![id.to_owned()]))
    }
}

/// What of `node` itself is another than `then`: its role, its identifier,
/// its statement in some language (FI4).
pub(crate) fn element_changes(case: Case<'_>, node: &Node, then: &FiledAgainst) -> Vec<Change> {
    let mut changes = Vec::new();
    if role(case.view, node).map(Role::as_str) != Some(then.role.as_str()) {
        changes.push(Change::Role);
    }
    if node.identifier != then.identifier {
        changes.push(Change::Identifier);
    }
    if statement(case.document, &node.id) != then.statement {
        changes.push(Change::Statement);
    }
    changes
}

/// A mark or an assessment of `pass` of `node` against the case as it is:
/// as a finding's state (FI4), its pass no longer the profile's, or one
/// holding guidelines it did not hold in `sccg_version` (R1), being a change
/// of pass.
pub(crate) fn pass_state(
    case: Case<'_>,
    node: &str,
    pass: Option<&str>,
    sccg_version: &str,
    then: &FiledAgainst,
) -> State {
    pass_state_at(case, case.node(node), pass, sccg_version, then)
}

/// [`pass_state`] of `node` found already: `None` for one not in the case.
pub(crate) fn pass_state_at(
    case: Case<'_>,
    node: Option<&Node>,
    pass: Option<&str>,
    sccg_version: &str,
    then: &FiledAgainst,
) -> State {
    match node {
        None => State::Orphaned,
        Some(node) => pass_state_now(
            case,
            &NodeNow::of(case, node, role(case.view, node)),
            pass,
            sccg_version,
            then,
        ),
    }
}

/// A node as it is, read once for everything filed on it: a review may
/// hold an assessment of each of its guidelines.
pub(crate) struct NodeNow<'a> {
    role: Option<Role>,
    identifier: &'a str,
    statement: Vec<Text>,
    pub(crate) profile: Option<&'a Profile>,
}

impl<'a> NodeNow<'a> {
    pub(crate) fn of(case: Case<'a>, node: &'a Node, role: Option<Role>) -> Self {
        Self {
            role,
            identifier: &node.identifier,
            statement: statement(case.document, &node.id),
            profile: role.and_then(|found| profile_of(case.catalogue, found)),
        }
    }

    /// Whether it has the role it had `then`.
    pub(crate) fn has_role(&self, then: &FiledAgainst) -> bool {
        self.role.map(Role::as_str) == Some(then.role.as_str())
    }

    /// Whether it is as it was `then`: its role, identifier and statement.
    pub(crate) fn is_as(&self, then: &FiledAgainst) -> bool {
        self.has_role(then)
            && self.identifier == then.identifier
            && self.statement == then.statement
    }
}

/// [`pass_state_at`] of a node read already.
pub(crate) fn pass_state_now(
    case: Case<'_>,
    now: &NodeNow<'_>,
    pass: Option<&str>,
    sccg_version: &str,
    then: &FiledAgainst,
) -> State {
    let mut changes = Vec::new();
    if now.role.map(Role::as_str) != Some(then.role.as_str()) {
        changes.push(Change::Role);
    }
    if now.identifier != then.identifier {
        changes.push(Change::Identifier);
    }
    if now.statement != then.statement {
        changes.push(Change::Statement);
    }
    if !changes.contains(&Change::Role) {
        let profile = now.profile;
        let passes: Vec<Option<&str>> = profile
            .as_ref()
            .map(|profile| {
                if profile.review_passes.is_empty() {
                    vec![None]
                } else {
                    profile
                        .review_passes
                        .iter()
                        .map(|each| Some(each.id.as_str()))
                        .collect()
                }
            })
            .unwrap_or_default();
        // A pass that holds a guideline now it did not when marked: the
        // mark found nothing under guidelines it was never given (R1).
        if !passes.contains(&pass)
            || profile.is_some_and(|profile| {
                pass_changed_since(
                    sccg_version,
                    &case.catalogue.sccg_version,
                    &profile.id,
                    pass,
                )
            })
        {
            changes.push(Change::Pass);
        }
    }
    if changes.is_empty() {
        State::Current
    } else {
        State::Stale(changes)
    }
}

/// The id of the profile of `role`, as a finding holds it: `None` for one the
/// catalogue has none for.
fn profile_as_filed<'c>(catalogue: &'c Catalogue, role: &str) -> Option<&'c str> {
    Role::ALL
        .into_iter()
        .find(|each| each.as_str() == role)
        .and_then(|role| profile_of(catalogue, role))
        .map(|profile| profile.id.as_str())
}

/// The one guideline `asked`, checked for `node` as [`checked`] checks it:
/// what a finding filed or edited cites (D1 of the SCCG 0.12 plan).
fn checked_one(
    case: Case<'_>,
    node: &Node,
    asked: &[String],
) -> Result<(Vec<String>, Option<String>), Refusal> {
    one(asked)?;
    checked(case, node, asked)
}

/// Refuses more than one guideline (D1 of the SCCG 0.12 plan): the same id
/// given twice is one. None is refused where the guidelines are checked
/// (`AF-REVIEW-007`).
fn one(asked: &[String]) -> Result<(), Refusal> {
    let mut given: Vec<String> = Vec::new();
    for id in asked {
        if !given.contains(id) {
            given.push(id.clone());
        }
    }
    if given.len() > 1 {
        return Err(Refusal::new(SEVERAL_GUIDELINES, given));
    }
    Ok(())
}

/// The guidelines `asked`, checked for `node` (FI2, FI3), in its profile's
/// order with each once, and the pass that carries them. Several are
/// checked only for a finding saved citing them, from before SCCG 0.12
/// ([`Review::state`]): a filing or an edit cites one ([`checked_one`]).
fn checked(
    case: Case<'_>,
    node: &Node,
    asked: &[String],
) -> Result<(Vec<String>, Option<String>), Refusal> {
    let profile = role(case.view, node)
        .and_then(|role| profile_of(case.catalogue, role))
        .ok_or_else(|| Refusal::new(NO_PROFILE, vec![node.id.clone()]))?;
    if asked.is_empty() {
        return Err(Refusal::new(NO_GUIDELINE, Vec::new()));
    }
    for id in asked {
        if let Some(retired) = case
            .catalogue
            .retired_guidelines
            .iter()
            .find(|retired| retired.id == *id)
        {
            let mut arguments = vec![id.clone()];
            arguments.extend(retired.replaced_by.iter().cloned());
            return Err(Refusal::new(GUIDELINE_RETIRED, arguments));
        }
        if !case
            .catalogue
            .guidelines
            .iter()
            .any(|guideline| guideline.id == *id)
        {
            return Err(Refusal::new(GUIDELINE_UNKNOWN, vec![id.clone()]));
        }
        if !profile.guideline_ids.contains(id) {
            return Err(Refusal::new(
                GUIDELINE_NOT_IN_PROFILE,
                vec![id.clone(), profile.id.clone()],
            ));
        }
    }
    let guidelines: Vec<String> = profile
        .guideline_ids
        .iter()
        .filter(|id| asked.contains(id))
        .cloned()
        .collect();
    Ok((guidelines.clone(), pass(profile, &guidelines)?))
}

/// The one pass of `profile` that carries every guideline of `guidelines`,
/// or `None` where the profile has no passes.
fn pass(profile: &Profile, guidelines: &[String]) -> Result<Option<String>, Refusal> {
    if profile.review_passes.is_empty() {
        return Ok(None);
    }
    let passes: BTreeSet<&str> = guidelines
        .iter()
        .filter_map(|id| {
            profile
                .review_passes
                .iter()
                .find(|pass| pass.guideline_ids.contains(id))
                .map(|pass| pass.id.as_str())
        })
        .collect();
    match passes.len() {
        1 => Ok(passes.first().map(|pass| (*pass).to_owned())),
        _ => Err(Refusal::new(
            PASSES_MIXED,
            passes.into_iter().map(str::to_owned).collect(),
        )),
    }
}

/// The problem as written, refused when blank.
fn problem(text: &str) -> Result<String, Refusal> {
    if text.trim().is_empty() {
        Err(Refusal::new(NO_PROBLEM, Vec::new()))
    } else {
        Ok(text.to_owned())
    }
}

/// What an agent's filing is stamped with when its MCP client gave no name,
/// or a blank one (#965): one space. A client shown by a name with text is
/// stamped with that name, so a blank stamp is never a client's own, and
/// the interface words it as an agent with no name.
pub const UNNAMED_CLIENT: &str = " ";

/// The MCP client a filing is stamped with (MF8): `None` for a person's;
/// an agent's whatever its name, a blank one as [`UNNAMED_CLIENT`] (#965).
fn client_of(client: Option<&str>) -> Option<String> {
    client.map(|client| {
        if client.trim().is_empty() {
            UNNAMED_CLIENT.to_owned()
        } else {
            client.to_owned()
        }
    })
}

/// An optional text: `None` when blank.
fn text(text: Option<&str>) -> Option<String> {
    text.filter(|text| !text.trim().is_empty())
        .map(str::to_owned)
}
