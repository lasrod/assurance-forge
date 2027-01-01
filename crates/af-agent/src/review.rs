//! The review as an agent reads and files it: findings, marks, proposals, packets
//! and what the user asks to have reviewed.

use crate::answers::{Of, OutcomeAnswer, SaveState};
use crate::case::NodeRef;
use crate::patterns::PatternSummary;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// A finding as an agent reads it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Finding {
    /// Its id in the review, `F1`, `F2`, …: never reused in it.
    pub id: String,
    pub node: NodeRef,
    /// The ids of the SCCG guidelines it cites, in the profile's order.
    pub guidelines: Vec<String>,
    /// The pass of the node's profile it was filed in; null where the
    /// profile has none.
    pub pass: Option<String>,
    /// What is wrong, as the reviewer wrote it.
    pub problem: String,
    /// How to repair it, if the reviewer said: for a challenge, what would
    /// settle the doubt. Null otherwise.
    pub repair: Option<String>,
    /// `open`, `resolved`, or `withdrawn` by the reviewer that filed it
    /// (#997). A challenge recorded in the case is open
    /// again while its counter goal is not (`counter_goal_gone`).
    pub status: String,
    /// `current`, `stale` or `orphaned` (FI4).
    pub state: String,
    /// Who filed it, if they gave a name; null otherwise.
    pub reviewer: Option<String>,
    /// The MCP client that filed it, if an agent did (MF8).
    pub client: Option<String>,
    /// For a challenge, its kind of doubt (CR4): `rebutting`,
    /// `undercutting` or `undermining`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub doubt: Option<String>,
    /// For a challenge the user ended (CR7): `fixed` (the case was changed),
    /// `refuted` (it does not hold; the note says why) or `recorded` (it
    /// holds and stays, as the counter goal `counter_goal`). For any other
    /// finding, `no_longer_applies` when the user confirmed an agent's word
    /// that it no longer applies.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub outcome: Option<String>,
    /// For a challenge recorded in the case, the counter goal's SACM id. A
    /// `refuted` one recorded in the case (CR8) names it too, while it and
    /// the counter goal stating the note, which challenges its line, marked
    /// defeated, are both in the case.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub counter_goal: Option<String>,
    /// A challenge recorded whose counter goal is no longer in the case: it
    /// is open again.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub counter_goal_gone: bool,
    /// An agent's word that it no longer applies, the last given (#832);
    /// absent for none. It stays open until the user resolves it, and the
    /// word is kept on it then.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub no_longer_applies: Option<SaidNoLonger>,
}

/// An agent's word that a finding no longer applies (#832).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct SaidNoLonger {
    /// Why, as the agent wrote it: the case's content, data.
    pub reason: String,
    /// When, in milliseconds since 1970.
    pub at: f64,
    /// The MCP client that said it (MF8).
    pub client: Option<String>,
    /// The reviewer's name, if the agent's user gave one.
    pub reviewer: Option<String>,
}

/// A pass marked as having found nothing (PK7), or a node challenged with
/// nothing found (CR6).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Mark {
    pub node: NodeRef,
    /// The pass that found nothing; null where the profile has none, and
    /// for a challenge.
    pub pass: Option<String>,
    /// `current`, `stale` or `orphaned` (FI4), as a finding's.
    pub state: String,
    /// The MCP client that filed it, if an agent did (MF8); null for a
    /// person's.
    pub client: Option<String>,
    /// The packet it was judged from: the `number` of one of the review's
    /// `snapshots`. Absent for a person's, and where it was not recorded.
    /// `different_data` of `review` says of which nodes the packets differ.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub packet: Option<u32>,
    /// True for a challenge that found nothing (CR6), which has no pass.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub challenge: bool,
}

/// A guideline of a node assessed (D3 of the SCCG 0.12 plan). A guideline
/// an open finding cites is assessed `finding` by it, and one of a pass
/// marked as having found nothing, not assessed otherwise, `no_finding` by
/// the mark: neither is listed here.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Assessment {
    pub node: NodeRef,
    /// The pass the guideline is in; null where the profile has none.
    pub pass: Option<String>,
    /// The guideline's id.
    pub guideline: String,
    /// `no_finding`, `not_applicable` or `cannot_judge`.
    pub code: String,
    /// For `cannot_judge`: the supporting package and reason.
    /// Older assessments may have only the package and state.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cannot_judge: Option<CannotJudge>,
    /// `current`, `stale` or `orphaned` (FI4), as a mark's: a stale one
    /// assesses nothing.
    pub state: String,
    /// The MCP client that recorded it, if an agent did (MF8); null for a
    /// person's.
    pub client: Option<String>,
    /// The packet it was judged from: the `number` of one of the review's
    /// `snapshots`. Absent for a person's, and where it was not recorded.
    /// `different_data` of `review` says of which nodes the packets differ.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub packet: Option<u32>,
}

/// What stopped a `cannot_judge`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct CannotJudge {
    /// The data package's id, as the catalogue names it.
    pub package: String,
    /// Only for assessments saved before contract 5.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
    /// Why, as the reviewer wrote it: the case's content, data.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

/// A proposal as an agent reads it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Proposal {
    /// Its id in the review, `P1`, `P2`, …: never reused in it.
    pub id: String,
    /// The ids of the findings it answers; empty when it answers none.
    #[serde(default)]
    pub answers: Vec<String>,
    /// `open`, `accepted` or `rejected`.
    pub status: String,
    /// While it waits, `current` or `stale` (PP2); `decided` once accepted
    /// or rejected, when whether it would still run on the case is no
    /// longer asked.
    pub state: String,
    /// Each change by its command's name.
    pub commands: Vec<String>,
    /// The MCP client that filed it, if an agent did (MF8); null for a
    /// person's.
    pub client: Option<String>,
    /// The ids its commands created, in order, as they are now: made again
    /// after the case changed, they may differ from those `propose` gave
    /// (AU3). An element with no id until the proposal is made again is
    /// left out.
    pub created: Vec<String>,
    /// Each element it created that has another id or identifier now than
    /// when it was filed (AU3): name it by `is` in a later proposal. One
    /// with no id now is left out, as of `created`.
    pub renamed: Vec<Renamed>,
    /// Why the case's last change left it stale (AU2), when it did:
    /// AF-REVIEW-014, AF-REVIEW-017, AF-REVIEW-030, AF-REVIEW-031,
    /// AF-REVIEW-033 or AF-REVIEW-034.
    pub stale_reason: Option<Reason>,
    /// The proposal it is built on, if one (AU4).
    pub after: Option<String>,
    /// Why it is proposed, as whoever proposed it wrote it (AU8).
    pub why: Option<String>,
    /// Who accepted or rejected it, if they gave a name; absent while it
    /// waits.
    pub decided_by: Option<String>,
    /// A rejection's note: why the user rejected it, if they said (PP6).
    pub note: Option<String>,
    /// For a new pattern proposed (TP18 b): what its file says of itself.
    /// It has no commands, and is never stale.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub new_pattern: Option<PatternSummary>,
}

/// An element a proposal created, by its id and, for a node, identifier
/// when the proposal was filed and now (AU3).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Renamed {
    /// Its SACM id when the proposal was filed.
    pub was: String,
    /// Its SACM id now: a later proposal names it so.
    pub is: String,
    /// Its GSN identifier when the proposal was filed; null when that is not
    /// known, as for an element that is not a node.
    pub was_identifier: Option<String>,
    /// Its GSN identifier now; null for an element that is not a node.
    pub is_identifier: Option<String>,
}

/// A code and its arguments, with what the code means in English, added by
/// af-mcp (MF15).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Reason {
    /// The code, such as `AF-REVIEW-030`.
    pub code: String,
    /// Its arguments, in the order its meaning names them.
    pub arguments: Vec<String>,
    /// What the code means, in English, added by af-mcp (MF15): the core
    /// leaves it out.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub meaning: Option<String>,
}

/// `review`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Review {
    /// Packet snapshots of the reviewed elements, including every package.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub snapshots: Vec<Value>,
    /// The nodes whose results that count now were judged on different
    /// data: what their packets hold changed during the review. Each result
    /// still counts. All of them on every page; absent for none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub different_data: Vec<NodeRef>,
    pub of: Of,
    /// The version of the Safety Case Core Guidelines catalogue built in.
    pub sccg_version: String,
    pub findings: Vec<Finding>,
    pub marks: Vec<Mark>,
    /// The guidelines assessed one by one (D3), paged after the marks;
    /// absent for none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub assessments: Vec<Assessment>,
    pub proposals: Vec<Proposal>,
    /// The cursor of the next page, which `cursor` takes; null on the last.
    pub next: Option<String>,
    /// The review's place now: what `review_changes` takes as `since`
    /// (AU7).
    pub since: String,
}

/// `review_changes`: what changed in the review since the place given
/// (AU7), each proposal as `review` gives it now, and the place now.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct ReviewChanges {
    /// The case's `state` now.
    pub of: Of,
    /// The review's place now: the next call's `since`.
    pub since: String,
    /// Whether anything below changed since the place given.
    pub changed: bool,
    /// Proposals the user accepted since.
    pub accepted: Vec<Proposal>,
    /// Proposals the user rejected since, each with their note.
    pub rejected: Vec<Proposal>,
    /// Proposals made again on the case since, and current: their ids now
    /// (`created`, `renamed`).
    pub rebased: Vec<Proposal>,
    /// Proposals held stale since, each with its reason.
    pub stale: Vec<Proposal>,
    /// Findings resolved since.
    pub resolved: Vec<Resolved>,
    /// Proposals the user removed since, by their ids.
    pub removed: Vec<String>,
    /// This client's questions to the user answered since (DL6, DL7); only
    /// in the application.
    pub answered: Vec<OutcomeAnswer>,
    /// Whether the case and the review on disk are what is open now
    /// (#1045). Not counted in `changed`: with `wait`, a save while
    /// waiting answers too (a flag from unsaved to saved, or a save time
    /// that moved); an edit does not.
    pub save_state: SaveState,
}

/// A finding resolved (FI3): by whom and how, if they said.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Resolved {
    /// The finding's id.
    pub id: String,
    /// The node it is on, by its SACM id.
    pub node: String,
    /// Who resolved it, if they gave a name; null otherwise.
    pub by: Option<String>,
    /// How it was resolved, if they said; null otherwise.
    pub note: Option<String>,
    /// For a challenge (CR7): `fixed`, `refuted` or `recorded`. For any
    /// other finding, `no_longer_applies` when the user confirmed an agent's
    /// word that it no longer applies.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub outcome: Option<String>,
    /// For a challenge recorded in the case, the counter goal's SACM id. A
    /// `refuted` one recorded in the case (CR8) names it too, while it and
    /// the counter goal stating the note, which challenges its line, marked
    /// defeated, are both in the case.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub counter_goal: Option<String>,
}

/// `review_packet`: the packet as the core built it, each guideline with
/// the fields named in `guideline_fields` (MF14), and the reference a
/// finding or mark filed from it gives back.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Packet {
    pub of: Of,
    /// The reference `file_finding`, `mark_nothing_found`, `cite_finding`
    /// and `no_longer_applies` take as `packet`: of the node, the
    /// catalogue's version and the case's `state`, opaque. Given after the
    /// case changed, it is refused (AF-MCP-006). Absent with `passes_only`,
    /// which holds no data to review on.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub packet_ref: String,
    /// The packet as SCCG's contract shapes it, each guideline with only
    /// the fields of `guideline_fields`: with `pass`, only that pass and its
    /// guidelines; with `passes_only`, only `sccg_version`,
    /// `schema_version`, the node (`element`), `profile`, `passes`,
    /// `review_pass_merge` and `review_result`. Its `element` also has
    /// `findings_of_another_role`: those this session filed while the node
    /// had another role, which stand for no guideline.
    /// The packages' texts are the case's content.
    pub packet: Value,
    /// The fields each guideline of the packet has; the whole guideline is
    /// the answer of `guidelines` with its id.
    pub guideline_fields: Vec<String>,
}

/// `review_packets`: the packets of several nodes, what they share given
/// once (#1924). A node's packet is what its entry in `nodes` holds, with
/// what `catalogue` says of its profile and what `shared` holds of the
/// elements, terms and packages it names: the same as `review_packet`
/// gives of the node.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Packets {
    pub of: Of,
    /// The version of SCCG the packets are of: give it with `have`.
    pub sccg_version: String,
    /// The texts of SCCG that every node of a profile shares, but for those
    /// of the profiles given in `have`; absent when that leaves none.
    /// `profiles` holds each profile by its id: `profile`, its `passes`, its
    /// `guideline_ids`, and which of its `data_packages` are required, with
    /// when_absent, what an empty or not implemented one means.
    /// `guidelines` and `prechecks` are given once each, by id, and what
    /// every packet says (review_result, review_pass_merge,
    /// when_unavailable, when_partial, availability_states) beside them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub catalogue: Option<Value>,
    pub shared: SharedData,
    pub nodes: Vec<NodePacket>,
    /// The nodes this answer passes over, by why, as the code says: one too
    /// large (AF-MCP-052) is still to review, with `review_packet`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub skipped: Vec<Skipped>,
    /// How many nodes of the user's active review request are passed over in
    /// all and not assessed, those of them in `skipped` and in earlier
    /// answers. With `nodes` too, where `left` and `next` are of the list you
    /// gave: call without `nodes` to have them named. Absent for none, and
    /// where no review request is active.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub skipped_total: u32,
    /// Once `left` is 0, the first of the request's nodes passed over that
    /// this answer has no room to name: ask for the rest with it as
    /// `skipped_from`. Absent when there is none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next_skipped: Option<String>,
    /// How many nodes of the request have no profile, and so no packet:
    /// `review_request` with `all_nodes` says which. Absent for none, and
    /// with `nodes`.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub no_profile: u32,
    /// How many more nodes `review_packets` has to give after these: of the
    /// request, or of the `nodes` named. The nodes passed over are not
    /// among them.
    pub left: u32,
    /// The first of those left; null for none.
    pub next: Option<String>,
}

#[allow(clippy::trivially_copy_pass_by_ref)] // serde's shape
fn is_zero(count: &u32) -> bool {
    *count == 0
}

/// What several nodes of one answer of `review_packets` hold alike.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct SharedData {
    /// Elements that several places name, by SACM id: an object with
    /// `shared_element` in a node's data is the element of that id here,
    /// with its own fields added.
    pub elements: serde_json::Map<String, Value>,
    /// Glossary terms that several places hold, each with its `term` and
    /// `definition`: a term given as a text alone in a node's data is the
    /// one here. A list, as a term is the case's text and never a key.
    pub terms: Vec<Value>,
    /// Data packages with nothing in them, by id: one given by its id alone
    /// in a node's `data_packages` is the one here.
    pub packages: serde_json::Map<String, Value>,
}

/// One node of `review_packets`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct NodePacket {
    /// The node's own reference, as `review_packet` gives it: what
    /// `record_reviews`, `file_finding`, `assess` and the rest take as
    /// `packet`.
    pub packet_ref: String,
    /// The id of its review profile.
    pub profile: String,
    /// The node, as `review_packet` gives it: with its `name`, challenges
    /// and what is undeveloped below it.
    pub element: Value,
    /// Its data packages, in the profile's order, each with its state and
    /// data: judge the node on these. One given by its id alone holds
    /// nothing: `shared.packages` says why.
    pub data_packages: Vec<Value>,
    /// Each pre-check's result, with `missing_fields` when it names any.
    pub prechecks: Vec<Value>,
}

/// Nodes `review_packets` gives no packet of, for one reason.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Skipped {
    /// Why, as a refusal's code.
    pub code: String,
    pub nodes: Vec<SkippedNode>,
}

/// A node `review_packets` passes over.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct SkippedNode {
    /// Its SACM id.
    pub node: String,
    /// The code's arguments for it.
    pub arguments: Vec<String>,
}

/// `record_reviews`: what was recorded of each node, in the order given
/// (#1924).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Recorded {
    pub of: Of,
    pub reviews: Vec<RecordedNode>,
    /// How many nodes of the user's active review request are still to
    /// assess and to be had from `review_packets`; absent on a file and
    /// where no review request is active.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub left: Option<u32>,
    /// How many of the request's nodes `review_packets` passed over and
    /// that are still not assessed: not in `left`, and not done.
    /// `review_packets` names them once `left` is 0. Absent for none.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub skipped_total: u32,
    /// How many warnings are left out of `reviews`, the last ones, as the
    /// answer has no room for them; absent for none.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub warnings_left_out: u32,
}

/// What `record_reviews` recorded of one node, or why nothing.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct RecordedNode {
    /// The node's SACM id, cut where it is very long; null when the packet
    /// reference cannot be read. The nodes are in the order given.
    pub node: Option<String>,
    /// Why nothing of it was recorded; absent when it was.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub refused: Option<Warning>,
    /// The ids of its findings filed, in the order given.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub findings: Vec<String>,
    /// How many of its guidelines were assessed here beside the findings.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub assessed: u32,
    /// The guidelines nothing in this review has judged yet: assess them,
    /// or cite a prior finding that states a problem under one. One still
    /// here once its prior findings are judged is to be assessed itself.
    /// Absent for none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub unassessed: Vec<String>,
    /// The ids of the node's open prior findings that nobody has cited or
    /// said no longer to apply in this review, whether or not their
    /// guidelines are judged: call cite_finding or no_longer_applies on
    /// each, with the pass its packet gives it. The node is not done
    /// before. Absent for none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub prior_findings: Vec<String>,
    /// How many of them are left out, as the answer has no room for them:
    /// read them in the node's packet. Absent for none.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub prior_findings_left_out: u32,
    /// The marks its findings took away, as `file_finding` gives them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub unmarked: Vec<String>,
    /// What may be a slip in its findings, as `file_finding` gives it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub warnings: Vec<Warning>,
}

/// `file_finding`, `mark_nothing_found`, `cite_finding`,
/// `no_longer_applies`, `amend_finding` and `withdraw_finding`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Filed {
    pub of: Of,
    /// The finding's id, filed, cited, said no longer to apply, amended or
    /// withdrawn; absent for a mark.
    pub finding: Option<String>,
    /// The marks this took away (PK7), as `node/pass`, and `node/challenge`
    /// for a node challenged with nothing found (CR6).
    pub unmarked: Vec<String>,
    /// What is filed or amended as asked and may be a slip (#997): for
    /// `AF-REVIEW-058`, a node identifier the text names that no node of
    /// the case has. Absent for none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub warnings: Vec<Warning>,
}

/// Something done as asked that may be a slip: its code and arguments.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Warning {
    /// Its code, as `AF-REVIEW-058`, with its meaning beside it.
    pub code: String,
    /// What it names, as its meaning says.
    pub arguments: Vec<String>,
}

/// `propose`: the proposal filed, or, for a preview, none; and what it
/// adds, changes and removes, as the diagram draws it (PP4).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Proposed {
    pub of: Of,
    /// The proposal's id; absent for a preview.
    pub proposal: Option<String>,
    /// The nodes (by SACM id) and lines (by relationship id) it adds.
    pub added: Vec<String>,
    /// The nodes (by SACM id) and lines (by relationship id) it changes:
    /// the nodes at the ends of a line it removes among them.
    pub changed: Vec<String>,
    /// The nodes it removes, by SACM id. A line removed with its nodes
    /// kept is not listed: its nodes are in `changed`.
    pub removed: Vec<String>,
    /// The SACM ids each command created, in order, an add's node first.
    /// To name a new element in a later command, give its command a local
    /// name with `as` and use `$name` (`named` below), or copy a command's
    /// list here into its `created` and use the id: it then stands for what
    /// that command makes. The place a Strategy holds for its first Goal is not
    /// drawn and is not given by its add: the Goal added next under the
    /// Strategy takes it, and gives it. A `usePattern` gives nothing its
    /// pattern package holds, and the package itself last, whether it made
    /// it or took the one the case holds: `removePattern` and a later
    /// `usePattern`'s `copy` name it so.
    pub created: Vec<Vec<String>>,
    /// Each local name a command gave with `as`, to the SACM id of the
    /// element it stands for: the first its command created, the node an
    /// add adds (#999).
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub named: std::collections::BTreeMap<String, String>,
    /// The away elements AF-GSN-016 newly reports once it is made: each
    /// cites what its module does not publish, and did not before. Chiefly
    /// what a first public mark narrows: making the first element of a
    /// module with no interface public gives the module one, and from then
    /// on it publishes only its public elements (GSN v3 2:9.6.7;
    /// `setPublic`, MX16). The application's menu asks the user before it
    /// does this; an agent is told here instead. A `moveToModule` leaves
    /// away elements so too, where the module it moves into does not
    /// publish what they cite: tell the user which, as the application asks
    /// before that move. An away element the proposal adds that cites what
    /// is not published is listed too.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub unpublished: Vec<String>,
    /// The relationships (lines, by relationship id) it gives other
    /// premises, by a removal, a move, a connection or an add, that keep
    /// their description: it was written for the premises they had, and may
    /// still name one taken out or leave out one added (#936). The
    /// application's status line says this of a removal; an agent is told
    /// here, each with its code.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub described: Vec<DescriptionKept>,
    /// For a new pattern (`new_pattern`): what its file says of itself, as
    /// `case_overview` says it of a pattern open. Nothing is added,
    /// changed or removed in the case.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pattern: Option<PatternSummary>,
}

/// A relationship a proposal gives other premises, which keeps its
/// description (#936).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct DescriptionKept {
    /// `AF-REVIEW-042`.
    pub code: String,
    /// The relationship's SACM id: the line, as `changed` names it.
    pub relationship: String,
    /// The SACM id of what it is to: its conclusion, the node it supports
    /// or is context of, or the line a challenge is of.
    pub to: String,
}

/// A node of a review request: its SACM id, identifier and kind, and the
/// SCCG profile its packet is built from, none when it has no packet
/// (AF-REVIEW-021).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct RequestedNode {
    /// The node's SACM id.
    pub id: String,
    /// Its GSN identifier as the whole case shows it, as `NodeRef`'s; null
    /// for a node removed since.
    pub identifier: Option<String>,
    /// Its GSN kind, such as `goal` or `solution`; null for a node removed
    /// since.
    pub kind: Option<String>,
    /// The id of the SCCG review profile its packet is built from; null
    /// when it has no packet (AF-REVIEW-021), as for an ACP's description
    /// or a node removed since.
    pub profile: Option<String>,
    /// An ACP's description (R17), as `NodeRef`'s: read it with `element`;
    /// it has no profile.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub description: bool,
    /// The node is defeated, or repeats one that is (DF3, DF7): it is still
    /// reviewed, as what the argument says of it now (DF10).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub defeated: bool,
}

/// The user's active review request (DL16).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Requested {
    /// Its short id, `R1`, `R2`, …, as the application shows it.
    pub id: String,
    /// `review` (review each node against its SCCG profile, as the
    /// review_node prompt says) or `challenge` (look for what could make
    /// each node fail, and file each doubt with its kind, as the
    /// challenge_node prompt says; CR3).
    pub kind: String,
    /// `element` (the element alone), `branch` (it and everything under
    /// it) or `case` (the whole case). For `element` and `branch`, the
    /// first node is the element the user chose.
    pub scope: String,
    /// The nodes to review, in the argument's order. A node removed since
    /// has no identifier or kind. Absent when they are more than 50 and
    /// `all_nodes` was not given: `review_packets` gives them to review.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub nodes: Vec<RequestedNode>,
    /// How many nodes it is of, listed or not.
    pub count: u32,
    /// How many of them each review profile is for, by its id. Those of
    /// none have no packet.
    pub profiles: std::collections::BTreeMap<String, u32>,
    /// When the user asked, in milliseconds since 1970.
    pub at: u64,
}

/// `review_request`: what the user asked to be reviewed, and the node
/// selected in the application now (DL16).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ReviewRequested {
    pub of: Of,
    /// The active review request, replaced by the next; none when the user
    /// has asked for none since the case was opened, or withdrew it.
    pub request: Option<Requested>,
    /// The node selected now; none when nothing, or a line, is.
    pub selected: Option<NodeRef>,
}
