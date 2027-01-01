//! What an agent asks: one type for each tool, and the limits each is held to.

use crate::answers::Of;
use crate::change::{ChangeImpactRequest, SuggestDecision};
#[cfg(doc)]
use crate::{CitedFile, scopes};
use schemars::{JsonSchema, Schema, schema_for};
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// A kind of doubt (CR4 of the challenge round): what a challenge says may
/// fail, after eliminative argumentation's three kinds of defeater.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub enum Doubt {
    /// The claim may be false.
    Rebutting,
    /// The reasoning may not follow from what supports it; a part of the
    /// sources not argued among them is this kind too.
    Undercutting,
    /// The evidence may not show what is claimed.
    Undermining,
}

/// At most this many rows in one page (MF6).
pub const MAX_LIMIT: u32 = 200;

/// Rows in a page when no limit is given.
pub const DEFAULT_LIMIT: u32 = 50;

/// At most this many levels of the argument at a time (MF6).
pub const MAX_DEPTH: u32 = 6;

/// The fields of each guideline in an agent's review packet (MF14): what a
/// reviewer judges and cites by. The rest of a guideline (its rationale,
/// examples, references and the tool's hints) is `guidelines`'s answer and
/// the `sccg://guideline/{id}` resource. Whole, a claim's 33 guidelines
/// made its packet 102 KB, more than Claude Code shows of a tool's answer.
pub const PACKET_GUIDELINE_FIELDS: [&str; 6] = [
    "id",
    "title",
    "statement",
    "short_rule",
    "review_prompts",
    "distinguish_from",
];

/// At most this many guidelines whole in one answer of `guidelines` (MF14).
pub const MAX_WHOLE_GUIDELINES: usize = 10;

/// A request with no arguments.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Nothing {}

/// `review_request`: the user's active request, or the one they name
/// (DL17).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct WhichRequest {
    /// When the user names a request or you give `reading`. Refused when it
    /// is not their active one (AF-MCP-018). Without it, the active request
    /// is given.
    pub request: Option<String>,
    /// Before reading a cited file with your own tools, give the active
    /// request id and its node's SACM id here. Reports activity only.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reading: Option<String>,
    /// True for the whole list of `nodes` of a request of more than 50,
    /// which is otherwise left out: `review_packets` gives those left to
    /// review without it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub all_nodes: Option<bool>,
}

/// The most nodes of a request `review_request` lists unasked (#1924): the
/// list of a request of 528 nodes alone was 45 KB.
pub const REQUEST_NODES_LISTED: usize = 50;

/// The most nodes `review_packets` is named at a time (#1924).
pub const MAX_PACKET_NODES: usize = 200;

/// `open_case`: a case file, by its path, inside an allowed folder.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct OpenCase {
    /// The case file, by its path: opened only when, resolved, it is inside
    /// a folder af-mcp was allowed (MF3); `cases` lists those there.
    pub path: String,
    /// Open it even though the review open has changes not saved, which
    /// are then lost; refused otherwise (AF-MCP-016).
    pub discard_review: Option<bool>,
    /// The language to read the case's texts in, a BCP 47 tag of one of
    /// the languages it holds (`languages` of the answer): `ja` reads a
    /// case written in English and Japanese in Japanese. Absent, the
    /// case's own, the first its texts hold, not counting those inside a
    /// pattern's copy. One it holds no text in is refused
    /// (AF-MCP-031); one not shaped as a language tag too (AF-MCP-011).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
}

/// `element`: a node, by its SACM id.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ElementRequest {
    /// The SACM id of the node, or of an ACP's description (R17).
    pub id: String,
}

/// `cited_file`: the file a Solution or a Context cites, by the node's
/// SACM id (#1025), read a page of lines at a time.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CitedFileRequest {
    /// The SACM id of the Solution or Context.
    pub node: String,
    /// The SACM id of the resource whose location is read: needed only when
    /// the node cites several with a location, which AF-MCP-040 lists (and
    /// `element` under `evidence.resources`, for a Solution).
    #[serde(default)]
    pub resource: Option<String>,
    /// The first line given, from 1; 1 when not given.
    #[serde(default)]
    pub from_line: Option<u32>,
    /// The byte of `from_line` the page starts at, from 0; 0 when not
    /// given: to go on with a line given cut, the `next_byte` its answer
    /// gave.
    #[serde(default)]
    pub from_byte: Option<u32>,
    /// At most this many lines, at most [`MAX_CITED_LINES`]; 500 when not
    /// given. A page also stops before it passes [`CITED_PAGE_BYTES`].
    #[serde(default)]
    pub limit: Option<u32>,
}

/// At most this many lines in one answer of `cited_file` (#1025, MF6).
pub const MAX_CITED_LINES: u32 = 2000;

/// Lines in one answer of `cited_file` when no limit is given.
pub const DEFAULT_CITED_LINES: u32 = 500;

/// A page of `cited_file` stops before the line that would take its text
/// past this many bytes, but always holds its first line (#1025): a whole
/// cited file in one answer is more than a client shows of it (MF14).
pub const CITED_PAGE_BYTES: usize = 64 * 1024;

/// The location a Solution or a Context cites, as the core reads it for
/// `cited_file` (#1025): what af-mcp resolves and reads. Never an agent's
/// answer: af-mcp answers [`CitedFile`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct CitedLocation {
    pub of: Of,
    /// The SACM id of the node.
    pub node: String,
    /// The SACM id of the resource whose location it is.
    pub resource: String,
    /// The location as the case holds it, in the language it is read in:
    /// the case's text.
    pub location: String,
    /// The folder of the case's file, where a relative location is read
    /// from: given by the shell that knows it (the desktop); absent for a
    /// case with no file.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub folder: Option<String>,
}

/// Whether a location is a web address, not a file on this computer
/// (#1025): it starts with a scheme of two characters or more and `://`
/// (`https://`, `ftp://`, `s3://`), other than `file://`. A drive (`C:\`,
/// `C://`) and a path are not.
pub fn is_web_address(location: &str) -> bool {
    location
        .trim()
        .split_once("://")
        .is_some_and(|(scheme, _)| {
            scheme.len() >= 2
                && scheme.starts_with(|c: char| c.is_ascii_alphabetic())
                && scheme
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.'))
                && !scheme.eq_ignore_ascii_case("file")
        })
}

/// `pattern`: one pattern an agent may use (TP15; pattern templates plan,
/// T8), by one of `copy`, `path` and `library`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PatternRequest {
    /// The SACM id of a pattern package the case open holds, as `patterns`
    /// lists it: a pattern used in the case before.
    pub copy: Option<String>,
    /// A pattern file in a folder this server was allowed, by its path as
    /// `patterns` lists it (MF3).
    pub path: Option<String>,
    /// A pattern of the library the application shows, by its key as
    /// `patterns` lists it (TP15, #900): over the desktop or the web link.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub library: Option<String>,
}

/// `argument_tree`: the outline from a node (or the top), to a depth, paged.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TreeRequest {
    /// The SACM id of the node to start from; the top when absent.
    pub from: Option<String>,
    /// Levels below the start, 1 to 6 (default 3).
    pub depth: Option<u32>,
    /// Rows in the page, 1 to 200; 50 when absent (MF6). 0 or more than
    /// 200 is refused (AF-MCP-011), not cut down.
    pub limit: Option<u32>,
    /// The `next` of the page before, to go on from it; absent for the
    /// first page. A cursor of another tool or `state` is refused
    /// (AF-MCP-012).
    pub cursor: Option<String>,
}

/// `problems`: the problem list, filtered, paged.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ProblemsRequest {
    /// `error`, `warning` or `info`; all when absent. Any other word is
    /// refused (AF-MCP-011).
    pub severity: Option<Vec<String>>,
    /// The sources, as a problem's `source` names them: `gsn`, `sacm`,
    /// `read`, `diagram`, `evidence`, `glossary`, `guidelines` or `review`;
    /// all when absent. Any other word is refused (AF-MCP-011).
    pub source: Option<Vec<String>>,
    /// Rows in the page, 1 to 200; 50 when absent (MF6). 0 or more than
    /// 200 is refused (AF-MCP-011), not cut down.
    pub limit: Option<u32>,
    /// The `next` of the page before, to go on from it; absent for the
    /// first page. A cursor of another tool or `state` is refused
    /// (AF-MCP-012).
    pub cursor: Option<String>,
}

/// `review`: the findings, marks and proposals, paged.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ReviewRequest {
    /// Rows in the page, 1 to 200; 50 when absent (MF6). 0 or more than
    /// 200 is refused (AF-MCP-011), not cut down.
    pub limit: Option<u32>,
    /// The `next` of the page before, to go on from it; absent for the
    /// first page. A cursor of another tool or `state` is refused
    /// (AF-MCP-012).
    pub cursor: Option<String>,
}

/// The longest `review_changes` waits, in seconds (AU7): under the 60 s
/// a client commonly allows a request, and af-mcp's for a reply on the
/// link.
pub const MAX_WAIT: u32 = 50;

/// `review_changes`: what was decided since the review's place `since`, as
/// `review` or an earlier `review_changes` gave it, waiting up to `wait`
/// seconds for something to be (AU7).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ReviewChangesRequest {
    /// The review's place, as `review` or the last `review_changes` gave it
    /// as `since`. One of another review, opening or answerer is refused
    /// (AF-MCP-012).
    pub since: String,
    /// Seconds to wait for a change, at most 50; none or 0 answers at once.
    pub wait: Option<u32>,
}

/// `guidelines`: guidelines of the catalogue, by id, or of a profile or a
/// pass of it; all when none is given.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct GuidelinesRequest {
    /// Up to 10 guidelines, each whole. Without ids, each guideline has
    /// the fields a review packet gives it (MF14).
    pub ids: Option<Vec<String>>,
    /// The id of an SCCG review profile: only its guidelines, and with
    /// `ids`, only those of them. One the catalogue has not is refused
    /// (AF-REVIEW-002).
    pub profile: Option<String>,
    /// The id of a pass of `profile`: only that pass's guidelines. Refused
    /// without `profile` (AF-MCP-011), and when the profile has no such
    /// pass (AF-REVIEW-027).
    pub pass: Option<String>,
}

/// `review_packet`: a node's packet (PK1), with what to look at.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PacketRequest {
    /// The SACM id of the node to review.
    pub node: String,
    /// What the user wants the review to look at, in their words: the
    /// packet carries it as SCCG's `USER_REVIEW_INTENT` package, after the
    /// profile's. Blank is none.
    pub intent: Option<String>,
    /// One pass of the node's profile (#807): the packet then holds only
    /// that pass, with its instruction, and only its guidelines. Its
    /// `packet_ref` is the same, so a finding filed from it cites it as
    /// from the whole packet. A pass the profile does not have is refused
    /// (AF-REVIEW-027).
    pub pass: Option<String>,
    /// When true, the packet holds only the node, its profile, its passes,
    /// `review_pass_merge` and `review_result`: no guidelines, data packages
    /// or pre-checks, and no `packet_ref`. What a review needs to start one reviewer per pass
    /// (#807).
    pub passes_only: Option<bool>,
}

/// `review_packets`: the packets of several nodes in one answer (#1924).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PacketsRequest {
    /// The SACM ids of the nodes, at most 200, given in this order; one named
    /// twice refuses the call (AF-MCP-011). Without
    /// it, the next nodes of the user's active review request that have a
    /// profile and are still to assess: record what you were given before
    /// you ask for the next. Needed on a file, and where no review request
    /// is active. For more than one answer holds, give the same list again
    /// from the answer's `next` on.
    pub nodes: Option<Vec<String>>,
    /// The id of the review request you review (R1, R2, ...): refused when
    /// it is not the user's active one (AF-MCP-018). It checks only that,
    /// not that the nodes you name are the request's.
    pub request: Option<String>,
    /// The `next_skipped` of the last answer, without `nodes` and once
    /// `left` is 0: go on from there with the request's nodes passed over.
    pub skipped_from: Option<String>,
    /// The catalogue's texts you still have from earlier answers, which are
    /// then left out. Leave it out once you no longer have them.
    pub have: Option<KnownTexts>,
    /// What the user wants the review to look at, as `review_packet`'s.
    pub intent: Option<String>,
}

/// The texts of SCCG an agent still has (#1924).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct KnownTexts {
    /// The `sccg_version` of the answers that gave them: of another version
    /// than the one now, everything is given again.
    pub sccg_version: String,
    /// The ids of the review profiles, as `catalogue.profiles` named them:
    /// their guidelines, passes and pre-checks are left out.
    pub profiles: Vec<String>,
}

/// The most nodes one `record_reviews` takes (#1924): more than one answer
/// of `review_packets` holds, and few enough that its answer stays small.
pub const MAX_REVIEWS: usize = 50;

/// The most findings one `record_reviews` takes, of all its nodes (#1924).
pub const MAX_FINDINGS_AT_ONCE: usize = 500;

/// `record_reviews`: the results of several nodes, each from its own packet
/// (#1924).
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RecordReviews {
    /// One for each node, at most 50. Each is recorded whole or not at
    /// all, and one refused leaves the others recorded. A node given twice
    /// is refused both times. At most 500 findings in all.
    #[schemars(with = "Vec<NodeReview>")]
    pub reviews: Vec<GivenReview>,
    /// The id of the review request you review, as `review_packets` takes
    /// it: when it is not the active one, nothing is recorded. It checks
    /// only that, not that the nodes are the request's.
    pub request: Option<String>,
    /// The reviewer's name, if the agent's user gave one.
    pub reviewer: Option<String>,
}

/// One entry of [`RecordReviews`], read on its own: one that is not a
/// [`NodeReview`] is refused by itself, and the others are recorded.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GivenReview {
    Read(NodeReview),
    /// The entry's `packet`, if it has one, and the argument wrong in it.
    Unread {
        packet: Option<String>,
        argument: String,
    },
}

impl<'de> Deserialize<'de> for GivenReview {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let given = serde_json::Value::deserialize(deserializer)?;
        let Some(fields) = given.as_object() else {
            return Ok(Self::Unread {
                packet: None,
                argument: "reviews".to_owned(),
            });
        };
        Ok(match crate::tools::read::<NodeReview>(fields) {
            Ok(review) => Self::Read(review),
            Err(refusal) => Self::Unread {
                packet: fields
                    .get("packet")
                    .and_then(|packet| packet.as_str())
                    .map(str::to_owned),
                argument: refusal.arguments.into_iter().next().unwrap_or_default(),
            },
        })
    }
}

/// What the review of one node came to.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct NodeReview {
    /// The text of the node's `packet_ref` in the answer of
    /// `review_packets` or `review_packet`, copied whole and unchanged.
    pub packet: String,
    /// Each problem found, as `file_finding` takes it. More for one node
    /// than the user lets you file at a time are refused (AF-MCP-054): file
    /// those one by one with `file_finding`.
    #[serde(default)]
    pub findings: Vec<FoundProblem>,
    /// The guidelines you assess, as `assess` takes them, but that several
    /// with one code, package and reason are given together.
    #[serde(default)]
    pub assessments: Vec<AssessGuidelines>,
    /// True when you judged every other guideline of the node, in all its
    /// passes, and found nothing: each that has no open finding and is not
    /// assessed here or before in this review, of the node as it is, is
    /// recorded no_finding. Without it they stay not assessed.
    #[serde(default)]
    pub others_no_finding: Option<bool>,
}

/// Guidelines of [`NodeReview`] assessed alike.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct AssessGuidelines {
    /// The guidelines' ids, at least one, each of a pass of the node's
    /// profile.
    pub guidelines: Vec<String>,
    /// `no_finding`, `not_applicable` or `cannot_judge`, as `review_result`
    /// means them, for each.
    pub code: String,
    /// For `cannot_judge`, and only for it: the id of the data package that
    /// stopped the assessment.
    #[serde(default)]
    pub package: Option<String>,
    /// For `cannot_judge`, a non-blank explanation of what stopped judgment,
    /// true of each of them.
    #[serde(default)]
    pub reason: Option<String>,
}

/// A finding of [`NodeReview`]: what [`FileFinding`] has beside the packet
/// and the reviewer.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FoundProblem {
    /// The pass it was found in; absent where the profile has none.
    pub pass: Option<String>,
    /// The id of the one guideline it cites, of that pass.
    pub guideline: String,
    /// What is wrong.
    pub problem: String,
    /// The repair, if the reviewer proposes one: for a challenge, what would
    /// settle the doubt.
    pub repair: Option<String>,
    /// For a challenge, its kind of doubt, as `file_finding`'s.
    #[serde(default)]
    pub doubt: Option<Doubt>,
}

/// `file_finding`: a finding, from the packet it was found in (PK9).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FileFinding {
    /// The text of `packet_ref` in the answer of `review_packet`, copied
    /// whole and unchanged.
    pub packet: String,
    /// The pass it was found in; absent where the profile has none.
    pub pass: Option<String>,
    /// The id of the one guideline it cites: a finding cites one
    /// guideline, as SCCG 0.12's `review_result` says, and two problems
    /// under one guideline are two findings (D1 of the SCCG 0.12 plan). It
    /// is in the pass named of the node's profile, checked against the
    /// packet (RA4, PK9).
    pub guideline: String,
    /// What is wrong (RA3).
    pub problem: String,
    /// The repair, if the reviewer proposes one (RA3): for a challenge,
    /// what would settle the doubt.
    pub repair: Option<String>,
    /// The reviewer's name, if the agent's user gave one.
    pub reviewer: Option<String>,
    /// For a challenge, its kind of doubt (CR4): `rebutting` (the claim may
    /// be false), `undercutting` (the reasoning may not follow, or a part
    /// of the sources is not argued) or `undermining` (the evidence may not
    /// show what is claimed). Required on a node of an active challenge
    /// request (AF-REVIEW-045); taken on any other node too.
    #[serde(default)]
    pub doubt: Option<Doubt>,
}

/// `amend_finding`: a finding this session filed in the review it is doing
/// corrected (#997). Each part given replaces what the finding says; a part
/// absent is kept. What it said before is kept, and shown to the user.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct AmendFinding {
    /// The finding's id, as `file_finding` gave it.
    pub finding: String,
    /// What is wrong, in place of what it said.
    pub problem: Option<String>,
    /// The repair, in place of what it said; blank to take it away.
    pub repair: Option<String>,
    /// The id of the one guideline it cites, in place of what it cites (a
    /// finding cites one guideline, D1 of the SCCG 0.12 plan): in one pass
    /// of the node's profile, checked against the node as it is now.
    pub guideline: Option<String>,
}

/// `withdraw_finding`: a finding this session filed in the review it is
/// doing, filed by mistake (#997). It is kept, shown to the user as
/// withdrawn by its reviewer, and never counted open.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct WithdrawFinding {
    /// The finding's id, as `file_finding` gave it.
    pub finding: String,
}

/// `mark_nothing_found`: a pass of the packet's node found nothing (PK7),
/// or a challenge of it found nothing (CR6).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct MarkRequest {
    /// The text of `packet_ref` in the answer of `review_packet`, copied
    /// whole and unchanged.
    pub packet: String,
    /// The pass that found nothing; absent where the profile has none, and
    /// with `challenge`.
    pub pass: Option<String>,
    /// The reviewer's name, if the agent's user gave one.
    pub reviewer: Option<String>,
    /// True: the node was challenged and no doubt was found (CR6), in place
    /// of a pass, which is then not given. Refused on a node whose profile
    /// has no SU.1 (AF-REVIEW-048), and while a challenge on it is open
    /// (AF-REVIEW-049).
    #[serde(default)]
    pub challenge: Option<bool>,
}

/// `assess`: guidelines of the packet's node assessed one by one (D3 of the
/// SCCG 0.12 plan), each with one of the codes the packet's
/// `review_result` names but `finding`, which is a finding filed.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct AssessRequest {
    /// The text of `packet_ref` in the answer of `review_packet`, copied
    /// whole and unchanged.
    pub packet: String,
    /// The guidelines assessed, each once, of any pass of the node's
    /// profile: all are recorded, or none is.
    pub assessments: Vec<AssessGuideline>,
    /// The reviewer's name, if the agent's user gave one.
    pub reviewer: Option<String>,
}

/// One guideline assessed.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct AssessGuideline {
    /// The guideline's id, of a pass of the node's profile in the packet.
    pub guideline: String,
    /// `no_finding`, `not_applicable` or `cannot_judge`, as the packet's
    /// `review_result` means them.
    pub code: String,
    /// For `cannot_judge`, and only for it: the id of the data package of
    /// the packet that stopped the assessment.
    #[serde(default)]
    pub package: Option<String>,
    /// For `cannot_judge`, a non-blank explanation of what stopped judgment.
    #[serde(default)]
    pub reason: Option<String>,
}

/// `cite_finding`: an open prior finding of the packet's node, in the pass
/// named, still applies (MF18), instead of filing it again.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CiteRequest {
    /// The text of `packet_ref` in the answer of `review_packet`, copied
    /// whole and unchanged.
    pub packet: String,
    /// The pass the finding is of; absent where the profile has none.
    pub pass: Option<String>,
    /// The prior finding's id (`finding_id` in the packet's
    /// `CHANGE_HISTORY.prior_findings`), open, of the packet's node and the
    /// pass named.
    pub finding: String,
    /// The reviewer's name, if the agent's user gave one.
    pub reviewer: Option<String>,
}

/// `no_longer_applies`: an open prior finding of the packet's node, in the
/// pass named, no longer applies, and why (#832): the counterpart of
/// [`CiteRequest`]. The finding stays open for the person to resolve.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct NoLongerAppliesRequest {
    /// The text of `packet_ref` in the answer of `review_packet`, copied
    /// whole and unchanged.
    pub packet: String,
    /// The pass the finding is of; absent where the profile has none.
    pub pass: Option<String>,
    /// The prior finding's id (`finding_id` in the packet's
    /// `CHANGE_HISTORY.prior_findings`), open, of the packet's node and the
    /// pass named.
    pub finding: String,
    /// Why it no longer applies, from the node as the packet shows it: what
    /// changed, or why the problem it states is not there. The user reads
    /// it to decide whether to resolve the finding.
    pub reason: String,
    /// The reviewer's name, if the agent's user gave one.
    pub reviewer: Option<String>,
}

/// One command of a proposal, written as a review report keeps it (RR2):
/// `command`, its name, with exactly the fields the command has, and
/// optionally `created`, the ids it creates as a preview gave them, by which
/// a later command names a new element, and `as`, a local name for the
/// first of them, which a later command names as `$name` (#999). Read
/// strictly by the core.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ProposedCommand(pub serde_json::Map<String, Value>);

impl JsonSchema for ProposedCommand {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        "ProposedCommand".into()
    }

    /// The editor's commands as their Rust types describe them (DL9), less
    /// Undo, Redo, Restore, Accept and Relink, which a proposal does not hold
    /// (PP1; a save's rewrite of its references, SF8);
    /// every field required, as a missing one is refused, but those left out
    /// when not given ([`LEFT_OUT`]); and `created`.
    fn json_schema(generator: &mut schemars::SchemaGenerator) -> Schema {
        let mut command = schema_for!(af_session::Command).to_value();
        if let Some(Value::Object(definitions)) = command
            .as_object_mut()
            .and_then(|command| command.remove("$defs"))
        {
            generator.definitions_mut().extend(definitions);
        }
        if let Some(command) = command.as_object_mut() {
            command.remove("$schema");
            command.remove("title");
        }
        if let Some(Value::Array(variants)) = command.get_mut("oneOf") {
            variants.retain(|variant| {
                !matches!(
                    variant
                        .pointer("/properties/command/const")
                        .and_then(Value::as_str),
                    Some("restore" | "accept" | "undo" | "redo" | "relink")
                )
            });
            for variant in variants.iter_mut() {
                let name = variant
                    .pointer("/properties/command/const")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_owned();
                let Some(fields) = variant.get_mut("properties").and_then(Value::as_object_mut)
                else {
                    continue;
                };
                let required: Vec<Value> = fields
                    .keys()
                    .filter(|field| !LEFT_OUT.contains(&(name.as_str(), field.as_str())))
                    .cloned()
                    .map(Value::String)
                    .collect();
                fields.insert(
                    "created".to_owned(),
                    serde_json::json!({
                        "type": "array",
                        "items": { "type": "string" },
                        "description": "The ids this command creates, in order, copied from a preview's `created` for this command. A later command may name a new element only by an id given here, or by a local name (`as`); an add gives the node it adds first; a usePattern gives its pattern package last, the copy it made or took."
                    }),
                );
                fields.insert(
                    "as".to_owned(),
                    serde_json::json!({
                        "type": "string",
                        "pattern": "^[A-Za-z][A-Za-z0-9_-]{0,63}$",
                        "description": "A local name for the first element this command creates (the node an add adds), within this proposal: a later command of it names that element by the name after a `$` (`$g1` for an `as` of `g1`), wherever it takes an element's id, with no preview needed. A name is given once, before it is used, and only on a command that creates something. The answer's `named` gives the id each stands for."
                    }),
                );
                variant["required"] = Value::Array(required);
                variant["additionalProperties"] = Value::Bool(false);
            }
        }
        Schema::try_from(command).unwrap_or_default()
    }
}

/// The fields of a command that are left out when not given, each a
/// command's and a field's name: `usePattern` takes a pattern's file text
/// or a copy the case holds, one or the other (T8; TP15); a category's name,
/// a glossary's, the case's and an Artifact's keep their language when none
/// is named (W42, W111, W93, W100; LG6), though a new Artifact's name needs one
/// (AF-EVID-010), and an Artifact's other fields take none;
/// a connection says its line only where the node takes either (W47, W96;
/// #1324); a new term needs neither a full name nor a definition; and the name of a
/// package made is English when its language is not said (#1772).
const LEFT_OUT: &[(&str, &str)] = &[
    ("usePattern", "pattern"),
    ("usePattern", "copy"),
    ("setCategoryName", "language"),
    ("setCaseName", "language"),
    // A glossary's name, as a category's; a new one's is English (#1602).
    ("addGlossary", "language"),
    ("addCategory", "language"),
    ("setGlossaryName", "language"),
    // Of an Artifact's fields the name alone is in a language, and
    // a new name is refused without it (AF-EVID-010, #1362).
    ("setEvidenceArtifact", "language"),
    // A key the case has an input for keeps its name, and no version stops
    // the report covering it (W106, #1489).
    ("setCovers", "name"),
    ("setCovers", "language"),
    ("setCovers", "version"),
    ("connect", "asContext"),
    ("connectChild", "asContext"),
    // The node's own module when none is named (W107, #1361).
    ("setPublic", "module"),
    // The first participant that publishes it when none is named (W72, #1771).
    ("addAway", "module"),
    // A term's text is all it needs: a full name is an abbreviation's, and
    // a definition may be given later (#1586).
    ("addTerm", "name"),
    ("addTerm", "definition"),
    ("addTerm", "language"),
    ("addTerm", "categories"),
    // English when it is not said (#1772).
    ("declareParameter", "newPackageLanguage"),
    ("addTerm", "newPackageLanguage"),
    ("addCategory", "newPackageLanguage"),
    ("setEvidenceLocation", "newPackageLanguage"),
    ("setEvidenceArtifact", "newPackageLanguage"),
];

/// The ids given as a list, as one text or as null: `answers` named one
/// finding before #1929, and an agent that writes it so is understood.
fn one_or_several<'de, D: serde::Deserializer<'de>>(from: D) -> Result<Vec<String>, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged, expecting = "the ids of findings, as a list")]
    enum Given {
        One(String),
        Several(Vec<String>),
    }
    Ok(match Option::<Given>::deserialize(from)? {
        None => Vec::new(),
        Some(Given::One(id)) => vec![id],
        Some(Given::Several(ids)) => ids,
    })
}

/// `propose`: a group of the editor's commands, filed as a proposal for the
/// user to accept or reject, or previewed (DL9).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ProposeRequest {
    /// The commands, in order, each by its name with all its fields.
    pub commands: Vec<ProposedCommand>,
    /// The findings it answers, by their ids: every one its commands
    /// repair, and none they leave standing. Accepted, it resolves each but
    /// those the user leaves open. Leave it out when it answers none.
    #[serde(
        default,
        deserialize_with = "one_or_several",
        skip_serializing_if = "Vec::is_empty"
    )]
    #[schemars(with = "Vec<String>")]
    pub answers: Vec<String>,
    /// The `state` of the answer the commands were made from (MF13). From
    /// an earlier state of the same opening, they are made against the case
    /// now unless a change since touched what they name or change (AU6);
    /// they name elements as that state had them, and `created` in the
    /// answer gives the ids they make now.
    pub state: String,
    /// Only say what it would add, change and remove; file nothing.
    pub preview: Option<bool>,
    /// The reviewer's name, if the agent's user gave one.
    pub reviewer: Option<String>,
    /// An open proposal this one is built on (AU4): its commands run on the
    /// case as that one leaves it, and may name what that one created by
    /// the ids `review` gives it now. It is accepted with that one, as a
    /// chain, or after it; if that one is rejected, this one is stale. One
    /// the user has open in the application is built on as it is now; if
    /// the user edits it after, this one is stale until made again.
    pub after: Option<String>,
    /// A new pattern: the whole text of a pattern file, SACM 2.3 XMI whose
    /// every root is an abstract AssuranceCasePackage (TP18 b). With it,
    /// `commands` is empty and `after` absent: the proposal changes nothing
    /// in the case, and accepted, the application opens the text as a new
    /// pattern the user saves where they choose.
    pub new_pattern: Option<String>,
    /// Why it is proposed, in a sentence or two: what it answers, what it
    /// rests on (AU8). The user reads it beside the changes, and `review`
    /// gives it back.
    pub why: Option<String>,
}

/// `outcome`: how an ask of the application ended (DL6, DL7).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct OutcomeRequest {
    /// The ask's id, as AF-MCP-004, AF-MCP-009, AF-MCP-032 or AF-MCP-036
    /// gave it.
    pub request: String,
}

/// What the user asked agents to review in the application (DL16), as the
/// page recorded it: the shell holds it and hands it to the core with a
/// `review_request`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct AskedReview {
    /// The request's short id, `R1`, `R2`, ….
    pub id: String,
    /// [`scopes`]: the element alone, it and everything under it, or the
    /// whole case.
    pub scope: String,
    /// The SACM ids of the nodes to review, in the argument's order.
    pub nodes: Vec<String>,
    /// When the user asked, in milliseconds since 1970.
    pub at: u64,
}

/// What the application holds for `review_request` (DL16): the user's
/// active review request and the node selected now, each by SACM id.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct InApplication {
    pub asked: Option<AskedReview>,
    pub selected: Option<String>,
}

/// What `Core::answer` answers. `cases`, `open_case`, `save_review` and
/// `status` are af-mcp's own: they are about files, not a case.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Request {
    CaseOverview,
    Element(ElementRequest),
    ArgumentTree(TreeRequest),
    /// `find` (#1918).
    Find(crate::FindRequest),
    Problems(ProblemsRequest),
    Review(ReviewRequest),
    Guidelines(GuidelinesRequest),
    ReviewPacket(PacketRequest),
    /// `review_packets` (#1924).
    ReviewPackets(PacketsRequest),
    /// `record_reviews` (#1924).
    RecordReviews(RecordReviews),
    FileFinding(FileFinding),
    MarkNothingFound(MarkRequest),
    Assess(AssessRequest),
    CiteFinding(CiteRequest),
    NoLongerApplies(NoLongerAppliesRequest),
    AmendFinding(AmendFinding),
    WithdrawFinding(WithdrawFinding),
    Propose(ProposeRequest),
    /// `patterns`: the patterns used in the case and the library the page
    /// told (TP15, #900); af-mcp adds the files in its folders.
    Patterns,
    /// `pattern`: one pattern's form; the core reads a `copy` or a
    /// `library` key, af-mcp a `path`.
    Pattern(PatternRequest),
    /// `review_request`, with what the application holds and the request
    /// the agent named (DL16, DL17).
    ReviewRequest(InApplication, WhichRequest),
    /// `review_changes` (AU7): the core answers at once; af-mcp waits.
    ReviewChanges(ReviewChangesRequest),
    /// `cited_file` (#1025): the location the node cites; the shell that
    /// has files reads it.
    CitedFile(CitedFileRequest),
    /// `change_impact`: what the change file held affects (WC11, #1489).
    ChangeImpact(ChangeImpactRequest),
    /// `suggest_decision`: what to decide on a report, for the user.
    SuggestDecision(SuggestDecision),
}

/// `pair`: the pairing code the web page shows (WL5), as the user gave it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PairRequest {
    /// The code Assurance Forge shows in the browser, under Review,
    /// Agents…: 26 letters and digits, in groups of four and a last of two.
    pub code: String,
}
