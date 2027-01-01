//! The review of the case: its requests, marks, packets and findings.

use crate::contract::agents::ReviewScope;
use crate::contract::changes::{ChangeDecision, ChangeSuggestion};
use crate::contract::problems::ProblemElement;
use crate::contract::proposals::ReviewProposal;
use serde::{Deserialize, Serialize};
#[cfg(feature = "typescript")]
use ts_rs::TS;

/// The review of the open case (milestone 4, step 1;
/// "Review findings" in `ARCHITECTURE.md`): its findings, in the order they
/// were filed, each with its state against the case as it is (FI4). Not part
/// of the file: it has a revision of its own (FI6).
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct Review {
    /// Data supplied for each packet set in review order.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "typescript", ts(optional))]
    pub snapshots: Option<Vec<ReviewSnapshot>>,
    /// Goes up with every change to the findings or proposals, or to which
    /// proposal is open, and only then.
    pub revision: u32,
    /// The catalogue new findings cite.
    pub sccg_version: String,
    /// Each with its state against the case as shown (PP3).
    pub findings: Vec<ReviewFinding>,
    pub proposals: Vec<ReviewProposal>,
    /// The proposal open, if one is (PP8).
    pub open: Option<String>,
    /// The passes marked as having found nothing (PK7), each with its state
    /// against the case as shown.
    pub marks: Vec<ReviewMark>,
    /// The user's review requests, in the order asked; one active at most
    /// (DL16).
    pub requests: Vec<ReviewRequestKept>,
    /// The active request's nodes, in its order, each with the review
    /// profile of its role and that profile's passes, as the case is now
    /// (RP2 of `docs/roadmap/review-progress.md`): a node is checked once
    /// every pass has filed. Empty when no request is active.
    pub request_nodes: Vec<ReviewRequestNode>,
    /// The id the next request will be given: `R1`, `R2`, ….
    pub next_request: String,
    /// The nodes a challenge found nothing in (CR6 of the challenge
    /// round), each a mark with no pass and its state against the case as
    /// shown; absent for none.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "typescript", ts(optional))]
    pub challenged: Option<Vec<ReviewMark>>,
    /// The guidelines assessed one by one (D3 of the SCCG 0.12 plan), in
    /// the order assessed, each with its state against the case as shown;
    /// absent for none.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "typescript", ts(optional))]
    pub assessments: Option<Vec<ReviewAssessment>>,
    /// How each pass stands, guideline by guideline (D3), for each node
    /// that has a finding, a mark or an assessment, or is a node of the
    /// active request, and has a profile, in the case's order; absent for
    /// none.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "typescript", ts(optional))]
    pub coverage: Option<Vec<NodeCoverage>>,
    /// What was decided of the reports a change affects (WC9, #1489), in the
    /// order first decided, for whichever change; absent for none.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "typescript", ts(optional))]
    pub decisions: Option<Vec<KeptDecision>>,
    /// What agents suggested be decided on such reports, not decided on yet,
    /// for whichever change; absent for none.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "typescript", ts(optional))]
    pub suggestions: Option<Vec<KeptSuggestion>>,
}

/// A decision on a report as the review keeps it: with what it was about,
/// as named then.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct KeptDecision {
    /// The SACM id of the report's `Artifact`.
    pub report: String,
    pub name: Option<String>,
    /// The name of the change it was decided for.
    pub change: String,
    pub about: Vec<DecidedInput>,
    pub decision: ChangeDecision,
}

/// What an agent suggested of a report, not decided on yet, as the review
/// keeps it: with what it was about, as named then.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct KeptSuggestion {
    /// The SACM id of the report's `Artifact`.
    pub report: String,
    pub name: Option<String>,
    /// The name of the change it was suggested for.
    pub change: String,
    pub about: Vec<DecidedInput>,
    /// What it answers, as `ChangeReport::question`: with none such the
    /// change file open, if any, does not ask it. Not for reading.
    pub question: String,
    pub suggestion: ChangeSuggestion,
}

/// Something a report covers that had changed when it was decided on.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct DecidedInput {
    pub key: String,
    pub name: Option<String>,
    pub examined: Vec<String>,
    pub now: String,
}

/// A node of the active review request, with what checking it takes
/// (RP2): its profile's passes.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct ReviewRequestNode {
    /// Its SACM id.
    pub id: String,
    /// The SCCG review profile of its role; null when it has none, as a
    /// neutral node, or is gone: it is not reviewed.
    pub profile: Option<String>,
    /// The ids of the profile's passes, in its order; empty for a profile
    /// with none, which is checked at its first finding or mark.
    pub passes: Vec<String>,
    /// For a challenge request (CR6 of the challenge round): whether the
    /// node is checked, marked as challenged with nothing found or
    /// challenged by a finding filed since the request; absent for a
    /// review request, whose nodes are checked by their passes, and for a
    /// node whose profile has no SU.1, which is not challenged.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "typescript", ts(optional))]
    pub challenged: Option<bool>,
}

/// A review request as the review keeps it (DL16): its nodes by SACM id,
/// who asked and whether it is active.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct ReviewRequestKept {
    pub id: String,
    pub scope: ReviewScope,
    pub nodes: Vec<String>,
    pub by: Option<String>,
    pub at: f64,
    pub status: ReviewRequestStatus,
    /// `challenge` for a challenge request (CR3 of the challenge round);
    /// absent for a review request.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "typescript", ts(optional))]
    pub kind: Option<RequestKind>,
}

/// What a review request asks for (CR3 of the challenge round).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub enum RequestKind {
    Review,
    Challenge,
}

/// The kind of doubt a challenge is (CR4 of the challenge round).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub enum Doubt {
    /// The claim may be false.
    Rebutting,
    /// The reasoning may not follow.
    Undercutting,
    /// The evidence may not show what is claimed.
    Undermining,
}

impl From<Doubt> for af_review::Doubt {
    fn from(doubt: Doubt) -> Self {
        match doubt {
            Doubt::Rebutting => Self::Rebutting,
            Doubt::Undercutting => Self::Undercutting,
            Doubt::Undermining => Self::Undermining,
        }
    }
}

impl From<af_review::Doubt> for Doubt {
    fn from(doubt: af_review::Doubt) -> Self {
        match doubt {
            af_review::Doubt::Rebutting => Self::Rebutting,
            af_review::Doubt::Undercutting => Self::Undercutting,
            af_review::Doubt::Undermining => Self::Undermining,
        }
    }
}

/// What a finding said as it was shown to the person who now edits it,
/// resolves it or records it in the case: refused with `AF-REVIEW-076` when it says
/// something else since, as its agent amended it, or is another review's
/// (#1800).
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct FindingShown {
    /// The node's SACM id.
    pub node: String,
    pub guidelines: Vec<String>,
    pub problem: String,
    pub repair: Option<String>,
    pub doubt: Option<Doubt>,
    /// How it was resolved, null while it was open: resolved by another
    /// since, it is another's decision that would be written over.
    pub resolved: Option<ResolvedShown>,
    /// An agent's word that it no longer applies, null for none: checked by
    /// what confirms that word or takes it away (#1929).
    pub no_longer_applies: Option<WordShown>,
}

/// A finding a person decides on together with others, as it was shown to
/// them (#1929): one to confirm as no longer applying, or one that accepting
/// a proposal is to resolve.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct FindingRead {
    pub id: String,
    pub shown: FindingShown,
}

/// An agent's word that a finding no longer applies, as it was shown.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct WordShown {
    pub at: f64,
    pub by: Option<String>,
    pub client: Option<String>,
    pub reason: String,
    /// `against` of the word shown, what tells the element it was said of;
    /// null for a word with none.
    pub against: Option<String>,
}

/// How a finding was resolved, as it was shown.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ResolvedShown {
    pub by: Option<String>,
    pub note: Option<String>,
    pub outcome: Option<ChallengeOutcome>,
}

/// How a challenge ended (CR7 of the challenge round), or that a finding with
/// no doubt was confirmed as no longer applying (#1929).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub enum ChallengeOutcome {
    /// The case was changed to answer it.
    Fixed,
    /// It does not hold: the note says why.
    Refuted,
    /// It stays, as a counter goal in the case.
    Recorded,
    /// A person confirmed an agent's word that the finding no longer
    /// applies; a challenge confirmed so is `fixed`.
    NoLongerApplies,
}

/// How a person ends a challenge without a change to the case here (CR7):
/// recording is `record_challenge`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub enum ChallengeEnding {
    Fixed,
    Refuted,
}

/// A challenge recorded in the case (CR7), or why it was not.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(tag = "result", rename_all = "camelCase")]
pub enum RecordResult {
    /// The counter goal `counterGoal` was made on the finding's node with
    /// its problem as its statement, one change Undo takes back: the case
    /// is at `revision`, and the review, where the finding is recorded, at
    /// `reviewRevision`.
    ///
    /// A refuted challenge recorded in the case (CR8) gives `counteredBy`
    /// too: the counter goal stating why it does not hold, which challenges
    /// the line of `counterGoal`, marked defeated, in the same change.
    #[serde(rename_all = "camelCase")]
    Recorded {
        revision: u32,
        review_revision: u32,
        counter_goal: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        #[cfg_attr(feature = "typescript", ts(optional))]
        countered_by: Option<String>,
        created: Vec<String>,
        changed: Vec<String>,
        deleted: Vec<String>,
    },
    /// Nothing changed: an `AF-REVIEW-*` code (`AF-REVIEW-047` with the
    /// code of the rule that refuses the counter goal, W29), or an
    /// `AF-EDIT-*` code of the case (nothing open, another revision, libSACM
    /// refused), with what it names.
    Refused {
        code: String,
        arguments: Vec<String>,
    },
}

/// Whether a review request is active, and how it ended (DL16).
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(tag = "status", rename_all = "camelCase")]
pub enum ReviewRequestStatus {
    Active,
    Withdrawn {
        at: f64,
    },
    Dismissed {
        at: f64,
    },
    /// The user asked again: the next request replaced it.
    Replaced {
        at: f64,
    },
}

/// A pass of a node marked as having found nothing (PK7).
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct ReviewMark {
    pub node: ProblemElement,
    /// The pass; null where the node's profile has no passes.
    pub pass: Option<String>,
    pub by: Option<String>,
    /// The MCP client that marked it, if an agent did (MF8).
    pub client: Option<String>,
    pub at: f64,
    pub sccg_version: String,
    /// Stale when its node has changed since it was marked, as a finding is.
    pub state: FindingState,
    /// The SCCG profile of its node's role, whose passes `pass` is of; null
    /// for a node no longer in the case.
    pub profile: Option<String>,
}

/// A guideline of a node assessed (D3 of the SCCG 0.12 plan).
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct ReviewAssessment {
    pub node: ProblemElement,
    /// The pass the guideline is in; null where the profile has none.
    pub pass: Option<String>,
    pub guideline: String,
    pub code: AssessmentCode,
    /// For `cannot_judge`, and only for it: the data package that stopped
    /// it, by the catalogue's id.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "typescript", ts(optional))]
    pub package: Option<String>,
    /// For `cannot_judge`: that package's availability state, by the
    /// catalogue's id.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "typescript", ts(optional))]
    pub package_state: Option<String>,
    /// For `cannot_judge`, if the reviewer said: why.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "typescript", ts(optional))]
    pub reason: Option<String>,
    pub by: Option<String>,
    /// The MCP client that recorded it, if an agent did (MF8).
    pub client: Option<String>,
    pub at: f64,
    pub sccg_version: String,
    /// Stale when its node has changed since it was assessed, as a mark is.
    pub state: FindingState,
    /// The SCCG profile of its node's role, whose passes `pass` is of; null
    /// for a node no longer in the case.
    pub profile: Option<String>,
}

/// SCCG's assessment codes (`review_result.assessment_codes`): `finding`
/// is a finding filed; the others are recorded.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "snake_case")]
pub enum AssessmentCode {
    Finding,
    NoFinding,
    NotApplicable,
    CannotJudge,
}

/// A node's passes, each with how its guidelines stand (D3).
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct NodeCoverage {
    /// Its SACM id.
    pub node: String,
    /// The SCCG profile of its role.
    pub profile: String,
    /// In the profile's order.
    pub passes: Vec<PassCoverage>,
    /// Its passes were judged from different packets (#1834): said, and
    /// nothing is stale by it.
    pub different_data: bool,
}

/// A pass and how each of its guidelines stands (D3): completed when each
/// is assessed, clean when completed with none `finding` or
/// `cannot_judge`.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct PassCoverage {
    /// Null where the profile has no passes.
    pub pass: Option<String>,
    /// In the pass's order.
    pub guidelines: Vec<GuidelineCoverage>,
    pub completed: bool,
    pub clean: bool,
}

/// A guideline of a pass, and how it stands; `assessed` null while it is
/// not.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct GuidelineCoverage {
    pub guideline: String,
    pub assessed: Option<AssessmentCode>,
}

/// One guideline to assess (D3), as the interface asks: `code` one of
/// `no_finding`, `not_applicable` and `cannot_judge`; for `cannot_judge`,
/// `package` and a non-blank `reason`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AssessGuideline {
    pub guideline: String,
    pub code: String,
    #[serde(default)]
    #[cfg_attr(feature = "typescript", ts(optional))]
    pub package: Option<String>,
    #[serde(default)]
    #[cfg_attr(feature = "typescript", ts(optional))]
    pub reason: Option<String>,
}

/// A mark of a pass that found nothing, taken away (PK7).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct Unmarked {
    /// The node's SACM id.
    pub node: String,
    /// The pass; null where the profile has no passes.
    pub pass: Option<String>,
    /// True for the mark of a node challenged with nothing found (CR6 of
    /// the challenge round), which a challenge filed, edited, reopened or
    /// confirmed on it takes away; absent for a pass's.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "typescript", ts(optional))]
    pub challenge: Option<bool>,
}

/// A node's review packet (PK1), or why there is none.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(tag = "result", rename_all = "camelCase")]
pub enum PacketResult {
    /// The packet of the node at `revision`, the case as shown.
    #[serde(rename_all = "camelCase")]
    Packet {
        revision: u32,
        packet: Box<ReviewPacket>,
    },
    /// `AF-REVIEW-001` for a node the case lacks, `AF-REVIEW-040` for an
    /// ACP's description (V14), `AF-REVIEW-021` for one with no profile,
    /// `AF-REVIEW-010` when nothing is open.
    Refused {
        code: String,
        arguments: Vec<String>,
    },
}

/// A packet as the interface shows it (PK6), and as JSON, exactly as the
/// core built it, for Copy as JSON.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct ReviewPacket {
    pub node: ProblemElement,
    /// The SCCG element role and its GSN element name.
    pub role: String,
    pub element_type: String,
    pub profile: String,
    pub profile_name: String,
    pub sccg_version: String,
    pub passes: Vec<PacketPassShown>,
    pub packages: Vec<PacketPackageShown>,
    pub prechecks: Vec<PacketPrecheckShown>,
    /// The packet, as JSON.
    pub json: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct PacketPassShown {
    /// Null for a profile without passes.
    pub id: Option<String>,
    pub display_name: Option<String>,
    pub question: Option<String>,
    pub guideline_ids: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct PacketPackageShown {
    pub id: String,
    /// The catalogue's name for it.
    pub display_name: String,
    pub required: bool,
    /// `available`, `partial`, `empty` or `not_implemented` (PK3).
    pub state: String,
    /// Its fields, under the catalogue's names; null when not implemented.
    #[cfg_attr(feature = "typescript", ts(type = "Record<string, unknown> | null"))]
    pub data: Option<serde_json::Value>,
    /// Why it is not implemented: an `AF-REVIEW-*` code and what it names.
    pub reason: Option<PacketReason>,
    /// For a `partial` package, how many items each list cut at the
    /// catalogue's `max_items` left out, by the field's name, and how many
    /// terms of the glossary were too long to be looked for (PK3).
    #[cfg_attr(feature = "typescript", ts(type = "Record<string, number>"))]
    pub omitted: std::collections::BTreeMap<String, usize>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct PacketReason {
    pub code: String,
    pub arguments: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct PacketPrecheckShown {
    pub id: String,
    pub display_name: String,
    pub guideline_ids: Vec<String>,
    /// `candidate`, `clear` or `not_run` (PK4).
    pub result: String,
    pub missing_fields: Vec<String>,
}

/// A finding (FI1).
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct ReviewFinding {
    /// `F1`, `F2`, …: never given twice in a review.
    pub id: String,
    /// The node: its SACM id, and its identifier and kind while the diagram
    /// draws it.
    pub node: ProblemElement,
    /// The guideline ids, in the profile's order.
    pub guidelines: Vec<String>,
    /// The pass that carries them; null where the profile has none.
    pub pass: Option<String>,
    /// As the reviewer wrote them.
    pub problem: String,
    pub repair: Option<String>,
    pub reviewer: Option<String>,
    /// The MCP client that filed it, if an agent did (MF8): shown beside
    /// the reviewer, so a person sees an agent's finding as one (RA3).
    pub client: Option<String>,
    /// Milliseconds since 1970, by the frontend's clock.
    pub filed_at: f64,
    pub edited_at: Option<f64>,
    pub sccg_version: String,
    pub filed_against: FiledAgainst,
    /// The review profile of the node's role now: what an edit's guidelines
    /// are checked against. Null when the node is gone or has no profile.
    pub profile: Option<String>,
    pub status: FindingStatus,
    pub state: FindingState,
    /// The last time a later review's agent said it still applies, citing
    /// it instead of filing it again (MF18); null until one has.
    pub still_applies: Option<StillApplies>,
    /// The last time a later review's agent said it no longer applies, and
    /// why (#832), for the person to resolve; kept once they resolve it;
    /// null until one has, and once they open it again, edit it or say it
    /// still applies.
    pub no_longer_applies: Option<NoLongerApplies>,
    /// The kind of doubt it is, which makes it a challenge (CR4 of the
    /// challenge round); absent for a finding with none.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "typescript", ts(optional))]
    pub doubt: Option<Doubt>,
    /// True when it is recorded in the case and its counter goal is no
    /// longer in the case shown: it is shown open again (CR7), worked out
    /// at each revision. Absent otherwise.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "typescript", ts(optional))]
    pub recorded_gone: Option<bool>,
    /// What it said before each amendment by the agent that filed it
    /// (#997), oldest first; empty for none.
    pub amended: Vec<Amendment>,
}

/// What a finding said before its reviewer amended it (#997), and who
/// amended it when.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct Amendment {
    /// Milliseconds since 1970, by the shell's clock.
    pub at: f64,
    /// The MCP client that amended it (MF8).
    pub client: Option<String>,
    pub guidelines: Vec<String>,
    pub problem: String,
    pub repair: Option<String>,
}

/// An agent's word that a finding of an earlier review still applies
/// (MF18).
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct StillApplies {
    /// Milliseconds since 1970, by the shell's clock.
    pub at: f64,
    /// The reviewer's name, if the agent's user gave one.
    pub by: Option<String>,
    /// The MCP client that said it (MF8).
    pub client: Option<String>,
}

/// An agent's word that a finding of an earlier review no longer applies,
/// and why (#832).
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct NoLongerApplies {
    /// Milliseconds since 1970, by the shell's clock.
    pub at: f64,
    /// The reviewer's name, if the agent's user gave one.
    pub by: Option<String>,
    /// The MCP client that said it (MF8).
    pub client: Option<String>,
    /// Why it no longer applies, as the agent wrote it.
    pub reason: String,
    /// What tells the element it was said of from another, not to be shown:
    /// given back in `WordShown`. Null for a word that kept none.
    pub against: Option<String>,
    /// Whether it is of the element as it is now (#1929).
    pub standing: WordStanding,
}

/// Whether an agent's word that a finding no longer applies is of the
/// element as it is now (#1929).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub enum WordStanding {
    /// The element is as it was when the word was given.
    Current,
    /// The element has changed since, or is not in the case.
    OutOfDate,
    /// The word was recorded before it was kept what the element was: it
    /// cannot be told.
    Unknown,
}

/// The node as it was when the finding was filed.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct FiledAgainst {
    /// Its SCCG element role.
    pub role: String,
    pub identifier: String,
    /// Its statement in each language the file held.
    pub statement: Vec<FiledText>,
}

/// A text in one language; `lang` is null when the file gave none, or an
/// empty one: it is read as English (#1307).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct FiledText {
    pub lang: Option<String>,
    pub text: String,
}

/// Open, resolved, or withdrawn by its reviewer.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(tag = "status", rename_all = "camelCase")]
pub enum FindingStatus {
    Open,
    /// Withdrawn by the agent that filed it, while the review was under
    /// way (#997): kept, shown with what is done, never counted open. The
    /// finding's `client` withdrew it.
    #[serde(rename_all = "camelCase")]
    Withdrawn {
        at: f64,
    },
    #[serde(rename_all = "camelCase")]
    Resolved {
        at: f64,
        by: Option<String>,
        note: Option<String>,
        /// How a challenge ended (CR7), and `noLongerApplies` for a finding
        /// with no doubt confirmed so (#1929); absent for any other.
        #[serde(skip_serializing_if = "Option::is_none")]
        #[cfg_attr(feature = "typescript", ts(optional))]
        outcome: Option<ChallengeOutcome>,
        /// The SACM id of the counter goal a challenge recorded is (CR7),
        /// or a refuted challenge recorded in the case (CR8); absent for
        /// any other.
        #[serde(skip_serializing_if = "Option::is_none")]
        #[cfg_attr(feature = "typescript", ts(optional))]
        counter_goal: Option<String>,
        /// The SACM id of the counter goal that counters a refuted
        /// challenge recorded in the case (CR8), challenging the line of
        /// `counterGoal`, which is marked defeated; absent for any other.
        #[serde(skip_serializing_if = "Option::is_none")]
        #[cfg_attr(feature = "typescript", ts(optional))]
        countered_by: Option<String>,
        /// True where the person confirmed an agent's word that it no longer
        /// applies (#1929), kept as `noLongerApplies`: also a challenge's
        /// that is `fixed`. Absent for any other.
        #[serde(skip_serializing_if = "Option::is_none")]
        #[cfg_attr(feature = "typescript", ts(optional))]
        confirmed: Option<bool>,
        /// How many were confirmed as no longer applying together, in one
        /// step, this one with them (#1929); absent for one decided alone.
        #[serde(skip_serializing_if = "Option::is_none")]
        #[cfg_attr(feature = "typescript", ts(optional))]
        together: Option<u32>,
    },
}

/// A finding against the case as it is (FI4).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(tag = "state", rename_all = "camelCase")]
pub enum FindingState {
    Current,
    /// What has changed since it was filed.
    Stale {
        changes: Vec<FindingChange>,
    },
    /// Its node is not in the case.
    Orphaned,
}

/// Why a finding is stale (FI4).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(tag = "change", rename_all = "camelCase")]
pub enum FindingChange {
    /// The node's role is another.
    Role,
    Identifier,
    Statement,
    /// The catalogue does not publish a guideline it cites; for a retired
    /// one, what replaced it.
    #[serde(rename_all = "camelCase")]
    Guideline {
        id: String,
        replaced_by: Vec<String>,
    },
    /// A guideline it cites is not in the profile of the node's role.
    Profile {
        id: String,
    },
    /// Its guidelines are in another pass now, or in several.
    Pass,
}

/// What a change to the review did.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(tag = "result", rename_all = "camelCase")]
pub enum ReviewResult {
    /// Done: the review is at `revision`; `finding` is the finding filed or
    /// changed (null for a removal).
    #[serde(rename_all = "camelCase")]
    Done {
        revision: u32,
        finding: Option<String>,
        /// The marks of passes that found nothing this change took away
        /// (PK7): a finding filed, edited, reopened or confirmed in a marked
        /// pass, or a mark removed.
        unmarked: Vec<Unmarked>,
        /// How many findings `take_back_finding` took back (#1929); absent
        /// for any other change.
        #[serde(skip_serializing_if = "Option::is_none")]
        #[cfg_attr(feature = "typescript", ts(optional))]
        taken_back: Option<u32>,
    },
    /// Refused, with an `AF-REVIEW-*` code and what it names (FI3):
    /// `AF-REVIEW-010` when nothing is open or the catalogue is not there.
    Refused {
        code: String,
        arguments: Vec<String>,
    },
}

/// Each package in a reviewed packet, including those no assessment cites.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct ReviewSnapshot {
    pub node: String,
    pub sccg_version: String,
    pub packages: Vec<SuppliedPackage>,
    pub not_performed: Option<String>,
    /// The passes judged from it that count now, in the profile's order;
    /// null for that of a profile with none (#1834).
    pub passes: Vec<Option<String>>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
pub struct SuppliedPackage {
    pub id: String,
    pub state: String,
    pub omitted: std::collections::BTreeMap<String, usize>,
}
