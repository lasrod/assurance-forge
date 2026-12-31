//! The review report (milestone 4, step 4; "Review reports" in `ARCHITECTURE.md`,
//! RR1 to RR5): a review written to one JSON file a user keeps beside the
//! case, and read back.
//!
//! Its shape is its own, not the review's types, so a file a user keeps
//! does not change when the code does: a fixture test holds it, and a change
//! to it is a new version. A proposal's commands are written by name with
//! their fields, as the session names them (RR2). Reading is strict: a file
//! that is not a report, a version this build does not read, an unknown
//! field, an id given twice, a command it does not know or a pass a profile
//! does not have is refused with a code, and nothing is read in part (RR3).
//!
//! What it holds is checked against the case when it comes back (RR4):
//! findings and marks by the text they were filed against, as ever (FI4),
//! and a proposal by the digest of the case it was made against.

use std::collections::{BTreeSet, HashMap, HashSet};

use af_sccg::catalogue::Profile;
use af_sccg::{Catalogue, Role};
use af_session::{Command, Step};
use sacm::model::Document;
use sacm::xmi::{self, Mode, WriteError, WriteOptions};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use sha2::{Digest as _, Sha256};

use crate::decision::{Decision, Suggestion};
use crate::proposal::ProposalStatus;
use crate::request::{Request, RequestKind, RequestStatus, Scope};
use crate::{
    Assessment, AssessmentCode, CannotJudge, Case, Doubt, FiledAgainst, Finding, LinkedDigest,
    Mark, NoLongerApplies, Outcome, Proposal, Refusal, Review, Status, StillApplies, Text,
};

/// What a report's `format` is.
pub const FORMAT: &str = "assurance-forge-review";
/// The version this build writes, and the last it reads. A field a report
/// has only when it holds something ([`File`]) needs no new version: one a
/// build does not know is refused by its name.
pub const VERSION: u32 = 13;
/// The first version read: one of the shape written now. A version below it
/// lacks what every report has since.
const VERSION_FIRST: u32 = 4;

/// Not a review report: no `format`, or another one.
pub const NOT_A_REPORT: &str = "AF-REPORT-001";
/// A version this build does not read; the version is the argument.
pub const VERSION_UNKNOWN: &str = "AF-REPORT-002";
/// Not valid JSON, or a field of the wrong type; the place is the argument.
pub const MALFORMED: &str = "AF-REPORT-003";
/// An unknown field; its name and place are the arguments.
pub const FIELD_UNKNOWN: &str = "AF-REPORT-004";
/// An id given twice; the id is the argument.
pub const ID_TWICE: &str = "AF-REPORT-005";
/// A proposal command this version does not know; the proposal, the
/// command's place in it from 1, and its name are the arguments.
pub const COMMAND_UNKNOWN: &str = "AF-REPORT-006";
/// A finding or mark of a pass its node's profile does not have; the
/// finding's id or the mark's node, and the pass, are the arguments.
pub const PASS_NOT_IN_PROFILE: &str = "AF-REPORT-007";

/// Larger than [`BYTES_MAX`] (SD14): not read. Its length in bytes, as far
/// as it is known, and the cap are the arguments.
pub const TOO_LARGE: &str = "AF-REPORT-012";

/// The largest report read, and so the largest written (SD14): 64 MiB,
/// twice what libSACM reads of a case, as a review holds text of its own
/// beside each node it names. A shell reads a report at most to this and
/// one byte more.
pub const BYTES_MAX: u64 = 64 * 1024 * 1024;

/// The refusal of a report of `length` bytes, over [`BYTES_MAX`]: the
/// same whether a shell found the length before reading or the read went
/// past the cap.
pub fn too_large(length: u64) -> Refusal {
    Refusal::new(TOO_LARGE, vec![length.to_string(), BYTES_MAX.to_string()])
}

/// The file (RR1).
#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct File {
    format: String,
    version: u32,
    sccg_version: String,
    case: CaseOut,
    saved_at: f64,
    reviewers: Vec<String>,
    findings: Vec<FindingOut>,
    marks: Vec<MarkOut>,
    proposals: Vec<ProposalOut>,
    /// The user's review requests (DL16).
    requests: Vec<RequestOut>,
    /// The nodes a challenge found nothing in (CR6); absent for
    /// none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    challenged: Vec<ChallengedOut>,
    /// The guidelines assessed one by one (D3 of the SCCG 0.12 plan);
    /// absent for none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    assessments: Vec<AssessmentOut>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    snapshots: Vec<crate::availability::Snapshot>,
    /// What was decided of the reports a change to the product
    /// affects (WC9, #1489); absent for none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    decisions: Vec<Decision>,
    /// What agents suggested be decided (WC11, #1489); absent for none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    suggestions: Vec<Suggestion>,
    next: Next,
}

/// A guideline of a node assessed (D3 of the SCCG 0.12 plan).
#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct AssessmentOut {
    node: String,
    pass: Option<String>,
    guideline: String,
    code: AssessmentCode,
    /// For `cannot_judge`, and only for it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    cannot_judge: Option<CannotJudgeOut>,
    by: Option<String>,
    at: f64,
    sccg_version: String,
    filed_against: AgainstOut,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    client: Option<String>,
    /// The number of the packet it was judged from (#1834).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    packet: Option<u32>,
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct CannotJudgeOut {
    package: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    state: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    reason: Option<String>,
}

/// The case the report was saved with.
#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct CaseOut {
    file: String,
    /// Null for a case strict writing refuses.
    digest: Option<String>,
    /// The linked files read beside it when the report was
    /// saved, with their digests (SF6); absent for none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    linked: Vec<LinkedDigest>,
}

/// The numbers the next finding, proposal and review request take.
#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Next {
    finding: u32,
    proposal: u32,
    request: u32,
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "camelCase", deny_unknown_fields)]
enum RequestStatusOut {
    Active {},
    Withdrawn { at: f64 },
    Dismissed { at: f64 },
    Replaced { at: f64 },
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct RequestOut {
    id: String,
    scope: Scope,
    nodes: Vec<String>,
    by: Option<String>,
    at: f64,
    status: RequestStatusOut,
    /// Version 10: `challenge` for a challenge request (CR3); absent for a
    /// review's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    kind: Option<RequestKind>,
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct TextOut {
    lang: Option<String>,
    text: String,
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct AgainstOut {
    role: String,
    identifier: String,
    statement: Vec<TextOut>,
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "camelCase", deny_unknown_fields)]
enum FindingStatusOut {
    /// A struct variant, so a field beside its `state` is refused.
    Open {},
    Resolved {
        at: f64,
        by: Option<String>,
        note: Option<String>,
        /// How a challenge ended (CR7); absent for a finding
        /// with no doubt.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        outcome: Option<OutcomeOut>,
        /// The counter goal a challenge recorded is, by its
        /// SACM id; that of a refuted challenge recorded in the
        /// case (CR8) too; absent for any other.
        #[serde(
            default,
            rename = "counterGoal",
            skip_serializing_if = "Option::is_none"
        )]
        counter_goal: Option<String>,
        /// The counter goal that counters a refuted challenge
        /// recorded in the case (CR8), by its SACM id; absent for any
        /// other.
        #[serde(
            default,
            rename = "counteredBy",
            skip_serializing_if = "Option::is_none"
        )]
        countered_by: Option<String>,
        /// Whether a person confirmed an agent's word that it no longer
        /// applies (#1929), a challenge then being `fixed`; absent for any
        /// other. A field of its own and not a word of `outcome`, so that an
        /// earlier build names it as what it does not know.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        confirmed: bool,
        /// How many were confirmed together, this one with them (#1929), at
        /// least two; absent for one decided alone.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        together: Option<u32>,
    },
    /// Withdrawn by its reviewer (#997).
    Withdrawn { at: f64 },
}

/// What a finding said before an amendment (#997).
#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct AmendmentOut {
    at: f64,
    client: Option<String>,
    guidelines: Vec<String>,
    pass: Option<String>,
    problem: String,
    repair: Option<String>,
}

/// How a challenge ended (CR7), as a report writes it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
enum OutcomeOut {
    Fixed,
    Refuted,
    Recorded,
}

/// A node challenged with nothing found (CR6): a mark with no pass.
#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ChallengedOut {
    node: String,
    by: Option<String>,
    at: f64,
    sccg_version: String,
    filed_against: AgainstOut,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    client: Option<String>,
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct FindingOut {
    id: String,
    node: String,
    guidelines: Vec<String>,
    pass: Option<String>,
    problem: String,
    repair: Option<String>,
    reviewer: Option<String>,
    filed_at: f64,
    edited_at: Option<f64>,
    sccg_version: String,
    filed_against: AgainstOut,
    status: FindingStatusOut,
    /// The MCP client that filed it, absent for a person's (MF8).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    client: Option<String>,
    /// When an agent of a later review last said it still
    /// applies (MF18), absent until one has.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    still_applies: Option<StillAppliesOut>,
    /// When an agent of a later review last said it no longer
    /// applies, and why (#832), absent until one has.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    no_longer_applies: Option<NoLongerAppliesOut>,
    /// The kind of doubt a challenge is (CR4); absent for a
    /// finding with none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    doubt: Option<Doubt>,
    /// What it said before each amendment by its reviewer
    /// (#997), oldest first; absent for none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    amended: Vec<AmendmentOut>,
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct StillAppliesOut {
    at: f64,
    by: Option<String>,
    client: Option<String>,
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct NoLongerAppliesOut {
    at: f64,
    by: Option<String>,
    client: Option<String>,
    reason: String,
    /// The element as it was when this was said (#1929); absent from a word
    /// an earlier build recorded, of which it is not known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    said_against: Option<AgainstOut>,
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct MarkOut {
    node: String,
    pass: Option<String>,
    by: Option<String>,
    at: f64,
    sccg_version: String,
    filed_against: AgainstOut,
    /// The MCP client that filed it, absent for a person's (MF8).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    client: Option<String>,
    /// The number of the packet it was judged from (#1834).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    packet: Option<u32>,
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "camelCase", deny_unknown_fields)]
enum ProposalStatusOut {
    Open {},
    /// The revision the accept made means nothing outside its session, so it
    /// is not written (RR4).
    Accepted {
        at: f64,
        by: Option<String>,
    },
    Rejected {
        at: f64,
        by: Option<String>,
        note: Option<String>,
    },
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ProposalOut {
    id: String,
    /// The finding it answers, the first of them; null for none.
    answers: Option<String>,
    by: Option<String>,
    made_at: f64,
    edited_at: Option<f64>,
    status: ProposalStatusOut,
    /// The digest of the case it was made against; null for one stale when
    /// the report was saved, which stays stale until made again.
    against: Option<String>,
    /// Each command by name with its fields, and the ids it created (RR2).
    commands: Vec<StrictMap>,
    /// The MCP client that filed it, absent for a person's (MF8).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    client: Option<String>,
    /// The proposal it is built on, absent for none (AU4).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    after: Option<String>,
    /// A new pattern's file text, for a proposal that is a new
    /// pattern (TP18 b), which has no commands; absent for any other.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pattern: Option<String>,
    /// Why it is proposed, as whoever proposed it wrote it
    /// (AU8); absent for none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    why: Option<String>,
    /// The linked files it was made with, with their digests
    /// (SF6); absent for none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    linked: Vec<LinkedDigest>,
    /// The files its commands cite that had no name from a folder
    /// the case was saved to (SF8); absent for none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    unnamed: Vec<String>,
    /// The other findings it answers, in order (#1929); absent for one that
    /// answers none or one.
    #[serde(
        default,
        deserialize_with = "given",
        skip_serializing_if = "Option::is_none"
    )]
    also_answers: Option<Vec<String>>,
}

/// A field that is there: one given as null is refused, as a value of
/// another kind is.
fn given<'de, D: serde::Deserializer<'de>, T: Deserialize<'de>>(
    value: D,
) -> Result<Option<T>, D::Error> {
    T::deserialize(value).map(Some)
}

/// `document` as XMI: by the strict save, or, when that refuses content SACM
/// does not have or a reference to nothing, both of which a strict read
/// keeps with an error, by the tolerant one, which writes it back as it was
/// (#1530). The case could otherwise be edited and never saved.
///
/// # Errors
///
/// What neither writes: a document with no root, or a character XML cannot
/// hold.
pub fn written(document: &Document) -> Result<String, WriteError> {
    match xmi::write(document, &WriteOptions::default().with_mode(Mode::Strict)) {
        Err(WriteError::PreservedContent { .. } | WriteError::Invalid { .. }) => {
            xmi::write(document, &WriteOptions::default().with_mode(Mode::Tolerant))
        }
        strictly => strictly,
    }
}

/// The digest of `document`: SHA-256 of its XMI, so two equal documents
/// have one digest (RR4). `None` for one that is not written: no two such
/// documents are taken for one.
pub fn digest(document: &Document) -> Option<String> {
    let written = written(document).ok()?;
    Some(hex(&Sha256::digest(written.as_bytes())))
}

/// The digest of `parts` in their order, each with its length: no two lists
/// of other parts are taken for one.
pub(crate) fn digest_of(parts: &[&str]) -> String {
    let mut hash = Sha256::new();
    for part in parts {
        hash.update((part.len() as u64).to_le_bytes());
        hash.update(part.as_bytes());
    }
    hex(&hash.finalize())
}

fn hex(hash: &[u8]) -> String {
    let mut out = String::from("sha256:");
    for byte in hash {
        out.push_str(&format!("{byte:02x}"));
    }
    out
}

/// A JSON object whose keys are each given once: a key given twice is
/// refused, as the report's own fields are.
#[derive(Debug, PartialEq, Serialize)]
#[serde(transparent)]
struct StrictMap(Map<String, Value>);

impl<'de> Deserialize<'de> for StrictMap {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct Visitor;
        impl<'de> serde::de::Visitor<'de> for Visitor {
            type Value = StrictMap;
            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("a command")
            }
            fn visit_map<A: serde::de::MapAccess<'de>>(
                self,
                mut access: A,
            ) -> Result<StrictMap, A::Error> {
                let mut map = Map::new();
                while let Some((key, value)) = access.next_entry::<String, Value>()? {
                    if map.contains_key(&key) {
                        return Err(serde::de::Error::custom(format!("duplicate field `{key}`")));
                    }
                    map.insert(key, value);
                }
                Ok(StrictMap(map))
            }
        }
        deserializer.deserialize_map(Visitor)
    }
}

/// The digests of the documents of one write, so each is written once.
struct Digests<'a> {
    seen: Vec<(&'a Document, Option<String>)>,
}

impl<'a> Digests<'a> {
    fn of(&mut self, document: &'a Document) -> Option<String> {
        if let Some((_, known)) = self.seen.iter().find(|(seen, _)| *seen == document) {
            return known.clone();
        }
        let made = digest(document);
        self.seen.push((document, made.clone()));
        made
    }
}

/// The name of a case's review report, or its Markdown, by the case's file
/// name `case`: without its SACM extension, then `.review.` and `extension`
/// (`brake.sacm` and `brake.sacm.xmi` give `brake.review.json`, RR7). The
/// desktop and af-mcp look for the report beside the case by this name.
pub fn name_beside(case: &str, extension: &str) -> String {
    let lower = case.to_ascii_lowercase();
    let stem = [".sacm.xmi", ".sacm.xml", ".xmi", ".sacm", ".xml"]
        .iter()
        .find(|suffix| lower.ends_with(*suffix))
        .map(|suffix| &case[..case.len() - suffix.len()])
        .filter(|stem| !stem.is_empty())
        .unwrap_or(case);
    format!("{stem}.review.{extension}")
}

/// `review` as a report (RR1): saved with `case`, named `file`, at
/// `saved_at`, citing the catalogue's `sccg_version`. The open proposal is
/// written as it stands, and one started and not changed is left out, as a
/// recovery copy keeps them (PP11).
pub fn write(
    review: &Review,
    case: &Document,
    file: &str,
    sccg_version: &str,
    saved_at: f64,
) -> Vec<u8> {
    let kept = review.kept(case, saved_at);
    let mut digests = Digests { seen: Vec::new() };
    let case_digest = digests.of(case);
    let mut reviewers = BTreeSet::new();
    let mut name = |who: &Option<String>| {
        if let Some(who) = who {
            reviewers.insert(who.clone());
        }
    };
    for finding in &kept.findings {
        name(&finding.reviewer);
        if let Status::Resolved { by, .. } = &finding.status {
            name(by);
        }
        if let Some(said) = &finding.still_applies {
            name(&said.by);
        }
        if let Some(said) = &finding.no_longer_applies {
            name(&said.by);
        }
    }
    for mark in kept.marks.iter().chain(&kept.challenged) {
        name(&mark.by);
    }
    for assessment in &kept.assessments {
        name(&assessment.by);
    }
    for decision in &kept.decisions {
        name(&decision.by);
    }
    for proposal in &kept.proposals {
        name(&proposal.by);
        match &proposal.status {
            ProposalStatus::Accepted { by, .. } | ProposalStatus::Rejected { by, .. } => name(by),
            ProposalStatus::Open => {}
        }
    }
    for request in &kept.requests {
        name(&request.by);
    }
    let file = File {
        format: FORMAT.to_owned(),
        version: VERSION,
        sccg_version: sccg_version.to_owned(),
        case: CaseOut {
            file: file.to_owned(),
            digest: case_digest,
            linked: review.linked_now().to_vec(),
        },
        saved_at,
        reviewers: reviewers.into_iter().collect(),
        findings: kept.findings.iter().map(finding_out).collect(),
        marks: kept.marks.iter().map(mark_out).collect(),
        proposals: kept
            .proposals
            .iter()
            .map(|proposal| proposal_out(proposal, &mut digests))
            .collect(),
        requests: kept.requests.iter().map(request_out).collect(),
        challenged: kept.challenged.iter().map(challenged_out).collect(),
        snapshots: kept.snapshots.clone(),
        assessments: kept.assessments.iter().map(assessment_out).collect(),
        decisions: kept.decisions.clone(),
        suggestions: kept.suggestions.clone(),
        next: Next {
            finding: kept.last.saturating_add(1),
            proposal: kept.last_proposal.saturating_add(1),
            request: kept.last_request.saturating_add(1),
        },
    };
    serde_json::to_vec_pretty(&file).unwrap_or_default()
}

/// The review `bytes` hold, checked against `case` (RR3, RR4): its findings
/// and marks as they were filed, and its proposals current where the case
/// is the one each was made against. Take it in with [`Review::restore`],
/// which makes a current proposal against the case.
///
/// # Errors
///
/// A refusal with one of the `AF-REPORT-*` codes; nothing is read in part.
pub fn read(bytes: &[u8], case: Case<'_>) -> Result<Review, Refusal> {
    read_saved(bytes, case).map(|(review, _)| review)
}

/// The review `bytes` hold, as [`read`] reads it, and when the report was
/// saved (`savedAt`, RR1): milliseconds since 1970, by the clock of the
/// shell that saved it (#1045, option 4).
///
/// # Errors
///
/// As [`read`].
pub fn read_saved(bytes: &[u8], case: Case<'_>) -> Result<(Review, f64), Refusal> {
    let length = u64::try_from(bytes.len()).unwrap_or(u64::MAX);
    if length > BYTES_MAX {
        return Err(too_large(length));
    }
    let value: Value = serde_json::from_slice(bytes)
        .map_err(|error| Refusal::new(MALFORMED, vec![place(&error)]))?;
    let format = value.get("format").and_then(Value::as_str);
    if format != Some(FORMAT) {
        return Err(Refusal::new(NOT_A_REPORT, Vec::new()));
    }
    let version = value.get("version").and_then(Value::as_u64);
    match value.get("version") {
        Some(_)
            if version.is_some_and(|version| {
                (u64::from(VERSION_FIRST)..=u64::from(VERSION)).contains(&version)
            }) => {}
        Some(version) => return Err(Refusal::new(VERSION_UNKNOWN, vec![version.to_string()])),
        None => return Err(Refusal::new(VERSION_UNKNOWN, Vec::new())),
    }
    let file: File = serde_json::from_slice(bytes).map_err(|error| typed(&error))?;
    // A proposal that is a new pattern holds no command, and is made against
    // no case.
    let patterns: Vec<&Value> = value
        .get("proposals")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter(|item| item.get("pattern").is_some())
        .collect();
    // Why it no longer applies is never blank: a blank one is no word this
    // build wrote.
    if let Some(finding) = file.findings.iter().find(|finding| {
        finding
            .no_longer_applies
            .as_ref()
            .is_some_and(|said| said.reason.trim().is_empty())
    }) {
        return Err(Refusal::new(
            MALFORMED,
            vec![format!("{} noLongerApplies", finding.id)],
        ));
    }
    // A packet is named by the number of a snapshot of the same node and
    // SCCG version that a review was made from, each number once, and by what
    // an agent filed only (#1834).
    let mut packets = HashMap::new();
    for snapshot in file.snapshots.iter().filter(|each| each.number > 0) {
        if snapshot.number > crate::ID_MAX {
            return Err(Refusal::new(
                MALFORMED,
                vec![format!("{} number", snapshot.node)],
            ));
        }
        if packets.insert(snapshot.number, snapshot).is_some() {
            return Err(Refusal::new(ID_TWICE, vec![snapshot.number.to_string()]));
        }
    }
    let marks =
        (file.marks.iter()).map(|each| (&each.node, each.packet, &each.client, &each.sccg_version));
    let assessments = (file.assessments.iter())
        .map(|each| (&each.node, each.packet, &each.client, &each.sccg_version));
    for (node, packet, client, version) in marks.chain(assessments) {
        let Some(number) = packet else { continue };
        let known = packets.get(&number).is_some_and(|held| {
            held.node == *node && held.sccg_version == *version && held.not_performed.is_none()
        });
        if client.is_none() || !known {
            return Err(Refusal::new(MALFORMED, vec![format!("{node} packet")]));
        }
    }
    // An assessment names a package and a reason for `cannot_judge`, and
    // only then, neither blank.
    for assessment in &file.assessments {
        let cannot_judge = assessment.code == AssessmentCode::CannotJudge;
        let blank = assessment.cannot_judge.as_ref().is_some_and(|stopped| {
            stopped.package.trim().is_empty()
                || stopped
                    .state
                    .as_ref()
                    .is_some_and(|state| state.trim().is_empty())
                || if gives_state(&assessment.sccg_version) {
                    stopped.state.is_none()
                } else {
                    stopped.state.is_some() || stopped.reason.is_none()
                }
                || stopped
                    .reason
                    .as_ref()
                    .is_some_and(|reason| reason.trim().is_empty())
        });
        if cannot_judge != assessment.cannot_judge.is_some() || blank {
            return Err(Refusal::new(
                MALFORMED,
                vec![format!(
                    "{}/{} cannotJudge",
                    assessment.node, assessment.guideline
                )],
            ));
        }
    }
    // A challenge recorded names its counter goal, and only it does, but a
    // refuted one recorded in the case (CR8), which names its counter goal
    // and the one that counters it, both or neither; only a challenge has
    // an outcome (CR7).
    for finding in &file.findings {
        if let FindingStatusOut::Resolved {
            outcome,
            counter_goal,
            countered_by,
            confirmed,
            together,
            ..
        } = &finding.status
        {
            let recorded = *outcome == Some(OutcomeOut::Recorded);
            let refuted_recorded = *outcome == Some(OutcomeOut::Refuted)
                && counter_goal.is_some()
                && countered_by.is_some();
            let blank = |id: &Option<String>| id.as_ref().is_some_and(|id| id.trim().is_empty());
            if (recorded || refuted_recorded) != counter_goal.is_some()
                || (countered_by.is_some() && !refuted_recorded)
                || (outcome.is_some() && finding.doubt.is_none())
                // No outcome but `fixed` is given beside it.
                || (*confirmed
                    && (!matches!(outcome, None | Some(OutcomeOut::Fixed))
                        || !crate::confirm::confirmation_holds(
                            outcome.is_some(),
                            finding.doubt.is_some(),
                            (finding.no_longer_applies.as_ref()).map(|word| word.reason.as_str()),
                        )))
                || !crate::confirm::together_holds(
                    *together,
                    *confirmed,
                    file.next.finding.saturating_sub(1),
                )
                || blank(counter_goal)
                || blank(countered_by)
            {
                return Err(Refusal::new(
                    MALFORMED,
                    vec![format!("{} outcome", finding.id)],
                ));
            }
        }
    }
    // A why is written only when given, and never blank: a blank one is
    // no why this build wrote.
    let blank_why = value
        .get("proposals")
        .and_then(Value::as_array)
        .is_some_and(|items| {
            items.iter().any(|item| {
                item.get("why")
                    .and_then(Value::as_str)
                    .is_some_and(|why| why.trim().is_empty())
            })
        });
    if blank_why {
        return Err(Refusal::new(MALFORMED, vec!["/proposals/why".to_owned()]));
    }
    if patterns.iter().any(|item| {
        !item["pattern"].is_string()
            || item["commands"]
                .as_array()
                .is_none_or(|all| !all.is_empty())
            || item.get("after").is_some_and(|after| !after.is_null())
            || item
                .get("against")
                .is_some_and(|against| !against.is_null())
    }) {
        return Err(Refusal::new(
            MALFORMED,
            vec!["/proposals/pattern".to_owned()],
        ));
    }
    // Every field is written, null where it holds nothing: one left out is
    // not read as empty (a proposal's commands are checked one by one).
    let again = serde_json::to_value(&file).map_err(|_| Refusal::new(MALFORMED, Vec::new()))?;
    if let Some(missing) = left_out(&value, &again, "") {
        return Err(Refusal::new(MALFORMED, vec![missing]));
    }

    let mut ids = HashSet::new();
    let requests = file.requests;
    for id in file
        .findings
        .iter()
        .map(|finding| &finding.id)
        .chain(file.proposals.iter().map(|proposal| &proposal.id))
        .chain(requests.iter().map(|request| &request.id))
    {
        if !ids.insert(id.as_str()) {
            return Err(Refusal::new(ID_TWICE, vec![id.clone()]));
        }
    }
    let mut marked = HashSet::new();
    for mark in &file.marks {
        if !marked.insert((mark.node.as_str(), mark.pass.as_deref())) {
            return Err(Refusal::new(
                ID_TWICE,
                vec![format!(
                    "{}/{}",
                    mark.node,
                    mark.pass.as_deref().unwrap_or_default()
                )],
            ));
        }
    }
    let mut challenged = HashSet::new();
    for mark in &file.challenged {
        if !challenged.insert(mark.node.as_str()) {
            return Err(Refusal::new(
                ID_TWICE,
                vec![format!("{}/challenge", mark.node)],
            ));
        }
        // A role its catalogue does not have is no mark this build wrote.
        if mark.sccg_version == case.catalogue.sccg_version
            && !ROLES
                .iter()
                .any(|each| each.as_str() == mark.filed_against.role)
        {
            return Err(Refusal::new(
                MALFORMED,
                vec![format!("{} role {}", mark.node, mark.filed_against.role)],
            ));
        }
    }
    let mut assessed = HashSet::new();
    for assessment in &file.assessments {
        let at = format!("{}/{}", assessment.node, assessment.guideline);
        if !assessed.insert((assessment.node.as_str(), assessment.guideline.as_str())) {
            return Err(Refusal::new(ID_TWICE, vec![at]));
        }
        in_profile(
            case.catalogue,
            &assessment.sccg_version,
            &assessment.filed_against.role,
            assessment.pass.as_deref(),
        )
        .map_err(|refused| refused.of(&at))?;
        // Of the catalogue built in: the guideline is of its pass, and the
        // package and state are the catalogue's. Another version's is read,
        // and is stale (FI4).
        if assessment.sccg_version == case.catalogue.sccg_version {
            let of_pass = ROLES
                .iter()
                .find(|each| each.as_str() == assessment.filed_against.role)
                .and_then(|each| af_sccg::profile_of(case.catalogue, *each))
                .is_some_and(|profile| {
                    match assessment.pass.as_deref() {
                        None => &profile.guideline_ids,
                        Some(pass) => profile
                            .review_passes
                            .iter()
                            .find(|each| each.id == pass)
                            .map_or(&profile.guideline_ids, |each| &each.guideline_ids),
                    }
                    .contains(&assessment.guideline)
                });
            let known = assessment.cannot_judge.as_ref().is_none_or(|stopped| {
                ROLES
                    .iter()
                    .find(|each| each.as_str() == assessment.filed_against.role)
                    .and_then(|each| af_sccg::profile_of(case.catalogue, *each))
                    .is_some_and(|profile| profile.supports(case.catalogue, &stopped.package))
            });
            if !of_pass || !known {
                return Err(Refusal::new(MALFORMED, vec![at]));
            }
        }
    }
    for finding in &file.findings {
        in_profile(
            case.catalogue,
            &finding.sccg_version,
            &finding.filed_against.role,
            finding.pass.as_deref(),
        )
        .map_err(|refused| refused.of(&finding.id))?;
    }
    for mark in &file.marks {
        in_profile(
            case.catalogue,
            &mark.sccg_version,
            &mark.filed_against.role,
            mark.pass.as_deref(),
        )
        .map_err(|refused| refused.of(&mark.node))?;
    }

    let now = digest(case.document);
    let mut proposals = Vec::with_capacity(file.proposals.len());
    for proposal in file.proposals {
        let steps = proposal
            .commands
            .into_iter()
            .enumerate()
            .map(|(index, command)| step_in(&proposal.id, index, command.0))
            .collect::<Result<Vec<Step>, Refusal>>()?;
        // The others only with a first, and each once: anything else is not
        // written, and saying what it means would be a guess.
        let answers: Vec<String> = proposal
            .answers
            .iter()
            .chain(proposal.also_answers.iter().flatten())
            .cloned()
            .collect();
        let once: std::collections::BTreeSet<&String> = answers.iter().collect();
        if once.len() != answers.len()
            || (proposal.also_answers.as_ref())
                .is_some_and(|also| also.is_empty() || proposal.answers.is_none())
        {
            return Err(Refusal::new(
                MALFORMED,
                vec![format!("{} alsoAnswers", proposal.id)],
            ));
        }
        let mut made = Proposal::kept_as(
            proposal.id,
            answers,
            steps,
            proposal.by,
            proposal.made_at,
            proposal.edited_at,
            match proposal.status {
                ProposalStatusOut::Open {} => ProposalStatus::Open,
                ProposalStatusOut::Accepted { at, by } => ProposalStatus::Accepted {
                    at,
                    by,
                    revision: None,
                },
                ProposalStatusOut::Rejected { at, by, note } => {
                    ProposalStatus::Rejected { at, by, note }
                }
            },
        );
        made.client = proposal.client;
        made.after = proposal.after;
        made.pattern = proposal.pattern;
        made.why = proposal.why;
        made.linked = proposal.linked;
        made.unnamed = proposal.unnamed;
        // A case strict writing refuses has no digest: no proposal is
        // current on it.
        made.current = now.is_some() && proposal.against == now;
        proposals.push(made);
    }

    let mut review = Review::new();
    review.findings = file.findings.into_iter().map(finding_in).collect();
    review.marks = file.marks.into_iter().map(mark_in).collect();
    review.challenged = file.challenged.into_iter().map(challenged_in).collect();
    if file
        .snapshots
        .iter()
        .any(|snapshot| !snapshot.is_valid(case.catalogue))
    {
        return Err(Refusal::new(MALFORMED, vec!["snapshots".to_owned()]));
    }
    review.snapshots = file.snapshots;
    review.assessments = file.assessments.into_iter().map(assessment_in).collect();
    review.decisions = file.decisions;
    if let Some(report) = review.decision_not_written() {
        return Err(Refusal::new(MALFORMED, vec![format!("{report} decision")]));
    }
    review.suggestions = file.suggestions;
    if let Some(report) = review.suggestion_not_written() {
        return Err(Refusal::new(
            MALFORMED,
            vec![format!("{report} suggestion")],
        ));
    }
    review.proposals = proposals;
    review.set_linked_recorded(file.case.linked);
    // A request names a node, as asking checks (AF-REVIEW-037); one no
    // longer in the case is read, as a finding on it is (RR4).
    if requests.iter().any(|request| request.nodes.is_empty()) {
        return Err(Refusal::new(MALFORMED, vec!["requests.nodes".to_owned()]));
    }
    review.requests = requests.into_iter().map(request_in).collect();
    // One request active at most (DL16): asking again replaces it.
    if !review.one_request_active() {
        return Err(Refusal::new(MALFORMED, vec!["requests.status".to_owned()]));
    }
    // Each built on one made before it (AU4): never on itself or a later
    // one, which would be built on in a loop.
    if !review.after_in_order() {
        return Err(Refusal::new(MALFORMED, vec!["proposals.after".to_owned()]));
    }
    review.last = file.next.finding.saturating_sub(1);
    review.last_proposal = file.next.proposal.saturating_sub(1);
    review.last_request = file.next.request.saturating_sub(1);
    if let Some(misnumbered) = review.misnumbered() {
        return Err(Refusal::new(MALFORMED, vec![misnumbered]));
    }
    Ok((review, file.saved_at))
}

/// The place of a JSON error, as `line:column`.
fn place(error: &serde_json::Error) -> String {
    format!("{}:{}", error.line(), error.column())
}

/// A typed read's error: an unknown field by its name, anything else by its
/// place.
fn typed(error: &serde_json::Error) -> Refusal {
    let message = error.to_string();
    if let Some(rest) = message.strip_prefix("unknown field `")
        && let Some((field, _)) = rest.split_once('`')
    {
        return Refusal::new(FIELD_UNKNOWN, vec![field.to_owned(), place(error)]);
    }
    Refusal::new(MALFORMED, vec![place(error)])
}

/// Why a finding or mark is not of its catalogue's profiles.
enum OutOfProfile {
    /// A role the catalogue does not have.
    Role(String),
    /// A pass the role's profile does not have.
    Pass(String),
}

impl OutOfProfile {
    /// The refusal for the finding or mark `of`, its id or its node.
    fn of(self, of: &str) -> Refusal {
        match self {
            Self::Role(role) => Refusal::new(MALFORMED, vec![format!("{of} role {role}")]),
            Self::Pass(pass) => Refusal::new(PASS_NOT_IN_PROFILE, vec![of.to_owned(), pass]),
        }
    }
}

/// Whether `pass` is one of the profile of `role` in `catalogue`, where the
/// finding or mark cites that catalogue's version: a finding of another
/// version is read, and is stale (FI4).
fn in_profile(
    catalogue: &Catalogue,
    version: &str,
    role: &str,
    pass: Option<&str>,
) -> Result<(), OutOfProfile> {
    if version != catalogue.sccg_version {
        return Ok(());
    }
    let profile = ROLES
        .iter()
        .find(|each| each.as_str() == role)
        .and_then(|each| af_sccg::profile_of(catalogue, *each))
        .ok_or_else(|| OutOfProfile::Role(role.to_owned()))?;
    if has_pass(profile, pass) {
        Ok(())
    } else {
        Err(OutOfProfile::Pass(pass.unwrap_or_default().to_owned()))
    }
}

/// The first field that `again`, the file as read and written back, has
/// and `given`, the file as given, leaves out, by its path.
fn left_out(given: &Value, again: &Value, path: &str) -> Option<String> {
    match (given, again) {
        (Value::Object(given), Value::Object(again)) => again.iter().find_map(|(key, inner)| {
            let at = format!("{path}/{key}");
            match given.get(key) {
                None => Some(at),
                Some(given) => left_out(given, inner, &at),
            }
        }),
        (Value::Array(given), Value::Array(again)) => given
            .iter()
            .zip(again)
            .enumerate()
            .find_map(|(index, (given, inner))| left_out(given, inner, &format!("{path}/{index}"))),
        _ => None,
    }
}

pub(crate) const ROLES: [Role; 7] = [
    Role::Claim,
    Role::Strategy,
    Role::Evidence,
    Role::Context,
    Role::Assumption,
    Role::Justification,
    Role::Challenge,
];

fn has_pass(profile: &Profile, pass: Option<&str>) -> bool {
    if profile.review_passes.is_empty() {
        pass.is_none()
    } else {
        pass.is_some_and(|id| profile.review_passes.iter().any(|each| each.id == id))
    }
}

/// One command of proposal `proposal`, at `index`, read back (RR2), with
/// each reason it is not refused as the report's code.
fn step_in(proposal: &str, index: usize, command: Map<String, Value>) -> Result<Step, Refusal> {
    let at = (index + 1).to_string();
    read_step(command).map_err(|error| match error {
        StepError::Unknown(name) => {
            Refusal::new(COMMAND_UNKNOWN, vec![proposal.to_owned(), at, name])
        }
        StepError::Malformed => Refusal::new(MALFORMED, vec![format!("{proposal} {at}")]),
        StepError::Missing(field) => {
            Refusal::new(MALFORMED, vec![format!("{proposal} {at} {field}")])
        }
        StepError::Extra(field) => {
            Refusal::new(FIELD_UNKNOWN, vec![field, format!("{proposal} {at}")])
        }
    })
}

/// Why a command written out was not read ([`read_step`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StepError {
    /// No command of this name a proposal holds (Undo, Redo, Restore and
    /// Accept are none: PP1); the name is given.
    Unknown(String),
    /// Not an object of a command, or a field of the wrong type.
    Malformed,
    /// A field the command has is not given.
    Missing(String),
    /// A field the command does not have.
    Extra(String),
}

/// One command written out as a report keeps it (RR2), and as an agent
/// proposes it (DL9): by its name in `command`, with exactly the fields the
/// command has, and `created`, the ids it created. A field the command does
/// not have is not read past, and one it has is not left out: a move with
/// no `to` is not a move to the top level.
///
/// # Errors
///
/// A [`StepError`] saying what is wrong.
pub fn read_step(mut command: Map<String, Value>) -> Result<Step, StepError> {
    let name = command
        .get("command")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned();
    let created: Vec<String> = match command.remove("created") {
        Some(created) => serde_json::from_value(created).map_err(|_| StepError::Malformed)?,
        None => return Err(StepError::Missing("created".to_owned())),
    };
    // A use of a pattern names it by text or by copy (T8): the other left
    // out, or given as nothing, is the same use.
    if name == "usePattern" {
        if command.get("copy").is_some_and(Value::is_null) {
            command.remove("copy");
        }
        if command.get("pattern").is_some_and(|text| text == "") {
            command.remove("pattern");
        }
    }
    // A term's full name and definition may be left out, or given as nothing
    // (#1586).
    if name == "addTerm" {
        command
            .entry("name")
            .or_insert_with(|| Value::String(String::new()));
        if command.get("definition").is_some_and(|text| text == "") {
            command.remove("definition");
        }
        if command.get("language").is_some_and(Value::is_null) {
            command.remove("language");
        }
    }
    let fields = Value::Object(command.clone());
    let read = Command::deserialize(&fields).map_err(|error| {
        let said = error.to_string();
        if said.starts_with("unknown variant") {
            StepError::Unknown(name.clone())
        } else if let Some(field) = said
            .strip_prefix("missing field `")
            .and_then(|rest| rest.split('`').next())
        {
            StepError::Missing(field.to_owned())
        } else {
            StepError::Malformed
        }
    })?;
    // Undo, Redo, Restore and Accept are not a proposal's (PP1).
    if !read.runnable() {
        return Err(StepError::Unknown(name));
    }
    let again = serde_json::to_value(&read).map_err(|_| StepError::Malformed)?;
    if let Some(field) = again
        .as_object()
        .and_then(|again| again.keys().find(|key| !command.contains_key(key.as_str())))
    {
        return Err(StepError::Missing(field.clone()));
    }
    if let Some(field) = command.keys().find(|key| again.get(key.as_str()).is_none()) {
        return Err(StepError::Extra(field.clone()));
    }
    Ok(Step {
        command: read,
        created,
    })
}

fn step_out(step: &Step) -> Map<String, Value> {
    let mut command = match serde_json::to_value(&step.command) {
        Ok(Value::Object(command)) => command,
        _ => Map::new(),
    };
    command.insert(
        "created".to_owned(),
        Value::Array(step.created.iter().cloned().map(Value::String).collect()),
    );
    command
}

fn against_out(against: &FiledAgainst) -> AgainstOut {
    AgainstOut {
        role: against.role.clone(),
        identifier: against.identifier.clone(),
        statement: against
            .statement
            .iter()
            .map(|text| TextOut {
                lang: text.lang.clone(),
                text: text.text.clone(),
            })
            .collect(),
    }
}

fn against_in(against: AgainstOut) -> FiledAgainst {
    FiledAgainst {
        role: against.role,
        identifier: against.identifier,
        statement: against
            .statement
            .into_iter()
            .map(|text| Text {
                lang: text.lang,
                text: text.text,
            })
            .collect(),
    }
}

fn finding_out(finding: &Finding) -> FindingOut {
    FindingOut {
        id: finding.id.clone(),
        node: finding.node.clone(),
        guidelines: finding.guidelines.clone(),
        pass: finding.pass.clone(),
        problem: finding.problem.clone(),
        repair: finding.repair.clone(),
        reviewer: finding.reviewer.clone(),
        filed_at: finding.filed_at,
        edited_at: finding.edited_at,
        sccg_version: finding.sccg_version.clone(),
        filed_against: against_out(&finding.filed_against),
        client: finding.client.clone(),
        still_applies: finding.still_applies.as_ref().map(|said| StillAppliesOut {
            at: said.at,
            by: said.by.clone(),
            client: said.client.clone(),
        }),
        no_longer_applies: finding
            .no_longer_applies
            .as_ref()
            .map(|said| NoLongerAppliesOut {
                at: said.at,
                by: said.by.clone(),
                client: said.client.clone(),
                reason: said.reason.clone(),
                said_against: said.said_against.as_ref().map(against_out),
            }),
        status: match &finding.status {
            Status::Open => FindingStatusOut::Open {},
            Status::Resolved {
                at,
                by,
                note,
                outcome,
                together,
            } => FindingStatusOut::Resolved {
                at: *at,
                by: by.clone(),
                note: note.clone(),
                outcome: outcome.as_ref().and_then(|outcome| match outcome {
                    Outcome::Fixed { .. } => Some(OutcomeOut::Fixed),
                    Outcome::Refuted { .. } => Some(OutcomeOut::Refuted),
                    Outcome::Recorded { .. } => Some(OutcomeOut::Recorded),
                    Outcome::NoLongerApplies => None,
                }),
                confirmed: finding.confirmed(),
                together: *together,
                counter_goal: outcome
                    .as_ref()
                    .and_then(Outcome::counter_goal)
                    .map(str::to_owned),
                countered_by: match outcome {
                    Some(Outcome::Refuted {
                        recorded: Some(refutation),
                    }) => Some(refutation.countered_by.clone()),
                    _ => None,
                },
            },
            Status::Withdrawn { at } => FindingStatusOut::Withdrawn { at: *at },
        },
        doubt: finding.doubt,
        amended: finding
            .amended
            .iter()
            .map(|was| AmendmentOut {
                at: was.at,
                client: was.client.clone(),
                guidelines: was.guidelines.clone(),
                pass: was.pass.clone(),
                problem: was.problem.clone(),
                repair: was.repair.clone(),
            })
            .collect(),
    }
}

fn finding_in(finding: FindingOut) -> Finding {
    Finding {
        id: finding.id,
        node: finding.node,
        guidelines: finding.guidelines,
        pass: finding.pass,
        problem: finding.problem,
        repair: finding.repair,
        reviewer: finding.reviewer,
        filed_at: finding.filed_at,
        edited_at: finding.edited_at,
        sccg_version: finding.sccg_version,
        filed_against: against_in(finding.filed_against),
        client: finding.client,
        still_applies: finding.still_applies.map(|said| StillApplies {
            at: said.at,
            by: said.by,
            client: said.client,
        }),
        no_longer_applies: finding.no_longer_applies.map(|said| NoLongerApplies {
            at: said.at,
            by: said.by,
            client: said.client,
            reason: said.reason,
            said_against: said.said_against.map(against_in),
        }),
        status: match finding.status {
            FindingStatusOut::Open {} => Status::Open,
            FindingStatusOut::Resolved {
                at,
                by,
                note,
                outcome,
                counter_goal,
                countered_by,
                confirmed,
                together,
            } => Status::Resolved {
                at,
                by,
                note,
                together,
                // Read checks a recorded one names its counter goal, and a
                // refuted one recorded in the case both its counter goals.
                outcome: outcome.map_or(confirmed.then_some(Outcome::NoLongerApplies), |outcome| {
                    Some(match outcome {
                        OutcomeOut::Fixed => Outcome::Fixed { confirmed },
                        OutcomeOut::Refuted => Outcome::Refuted {
                            recorded: counter_goal.clone().zip(countered_by).map(
                                |(counter_goal, countered_by)| crate::Refutation {
                                    counter_goal,
                                    countered_by,
                                },
                            ),
                        },
                        OutcomeOut::Recorded => Outcome::Recorded {
                            counter_goal: counter_goal.unwrap_or_default(),
                        },
                    })
                }),
            },
            FindingStatusOut::Withdrawn { at } => Status::Withdrawn { at },
        },
        doubt: finding.doubt,
        amended: finding
            .amended
            .into_iter()
            .map(|was| crate::Amendment {
                at: was.at,
                client: was.client,
                guidelines: was.guidelines,
                pass: was.pass,
                problem: was.problem,
                repair: was.repair,
            })
            .collect(),
    }
}

fn challenged_out(mark: &Mark) -> ChallengedOut {
    ChallengedOut {
        node: mark.node.clone(),
        by: mark.by.clone(),
        at: mark.at,
        sccg_version: mark.sccg_version.clone(),
        filed_against: against_out(&mark.filed_against),
        client: mark.client.clone(),
    }
}

fn challenged_in(mark: ChallengedOut) -> Mark {
    Mark {
        node: mark.node,
        pass: None,
        by: mark.by,
        at: mark.at,
        sccg_version: mark.sccg_version,
        filed_against: against_in(mark.filed_against),
        client: mark.client,
        packet: None,
    }
}

fn mark_out(mark: &Mark) -> MarkOut {
    MarkOut {
        node: mark.node.clone(),
        pass: mark.pass.clone(),
        by: mark.by.clone(),
        at: mark.at,
        sccg_version: mark.sccg_version.clone(),
        filed_against: against_out(&mark.filed_against),
        client: mark.client.clone(),
        packet: mark.packet,
    }
}

fn mark_in(mark: MarkOut) -> Mark {
    Mark {
        node: mark.node,
        pass: mark.pass,
        by: mark.by,
        at: mark.at,
        sccg_version: mark.sccg_version,
        filed_against: against_in(mark.filed_against),
        client: mark.client,
        packet: mark.packet,
    }
}

fn assessment_out(assessment: &Assessment) -> AssessmentOut {
    AssessmentOut {
        node: assessment.node.clone(),
        pass: assessment.pass.clone(),
        guideline: assessment.guideline.clone(),
        code: assessment.code,
        cannot_judge: assessment
            .cannot_judge
            .as_ref()
            .map(|stopped| CannotJudgeOut {
                package: stopped.package.clone(),
                state: stopped.state.clone(),
                reason: stopped.reason.clone(),
            }),
        by: assessment.by.clone(),
        at: assessment.at,
        sccg_version: assessment.sccg_version.clone(),
        filed_against: against_out(&assessment.filed_against),
        client: assessment.client.clone(),
        packet: assessment.packet,
    }
}

fn assessment_in(assessment: AssessmentOut) -> Assessment {
    Assessment {
        node: assessment.node,
        pass: assessment.pass,
        guideline: assessment.guideline,
        code: assessment.code,
        cannot_judge: assessment.cannot_judge.map(|stopped| CannotJudge {
            package: stopped.package,
            state: stopped.state,
            reason: stopped.reason,
        }),
        by: assessment.by,
        at: assessment.at,
        sccg_version: assessment.sccg_version,
        filed_against: against_in(assessment.filed_against),
        client: assessment.client,
        packet: assessment.packet,
    }
}

fn request_out(request: &Request) -> RequestOut {
    RequestOut {
        id: request.id.clone(),
        scope: request.scope,
        nodes: request.nodes.clone(),
        by: request.by.clone(),
        at: request.at,
        status: match request.status {
            RequestStatus::Active => RequestStatusOut::Active {},
            RequestStatus::Withdrawn { at } => RequestStatusOut::Withdrawn { at },
            RequestStatus::Dismissed { at } => RequestStatusOut::Dismissed { at },
            RequestStatus::Replaced { at } => RequestStatusOut::Replaced { at },
        },
        kind: (!request.kind.is_review()).then_some(request.kind),
    }
}

fn request_in(request: RequestOut) -> Request {
    Request {
        id: request.id,
        scope: request.scope,
        nodes: request.nodes,
        by: request.by,
        at: request.at,
        status: match request.status {
            RequestStatusOut::Active {} => RequestStatus::Active,
            RequestStatusOut::Withdrawn { at } => RequestStatus::Withdrawn { at },
            RequestStatusOut::Dismissed { at } => RequestStatus::Dismissed { at },
            RequestStatusOut::Replaced { at } => RequestStatus::Replaced { at },
        },
        kind: request.kind.unwrap_or_default(),
    }
}

fn proposal_out<'a>(proposal: &'a Proposal, digests: &mut Digests<'a>) -> ProposalOut {
    let against = proposal
        .against
        .as_ref()
        .and_then(|against| digests.of(against));
    ProposalOut {
        id: proposal.id.clone(),
        answers: proposal.answers.first().cloned(),
        also_answers: Some(proposal.answers.iter().skip(1).cloned().collect())
            .filter(|also: &Vec<String>| !also.is_empty()),
        by: proposal.by.clone(),
        made_at: proposal.made_at,
        edited_at: proposal.edited_at,
        status: match &proposal.status {
            ProposalStatus::Open => ProposalStatusOut::Open {},
            ProposalStatus::Accepted { at, by, .. } => ProposalStatusOut::Accepted {
                at: *at,
                by: by.clone(),
            },
            ProposalStatus::Rejected { at, by, note } => ProposalStatusOut::Rejected {
                at: *at,
                by: by.clone(),
                note: note.clone(),
            },
        },
        against,
        client: proposal.client.clone(),
        after: proposal.after.clone(),
        pattern: proposal.pattern.clone(),
        why: proposal.why.clone(),
        linked: proposal.linked.clone(),
        unnamed: proposal.unnamed.clone(),
        commands: proposal
            .steps
            .iter()
            .map(|step| StrictMap(step_out(step)))
            .collect(),
    }
}

/// Whether an assessment made against SCCG `version` gives the state of the
/// package that stopped it, as contract 4 (SCCG before 0.14.0) had it, and
/// not the reviewer's reason.
fn gives_state(version: &str) -> bool {
    let mut parts = version.split('.').map(str::parse::<u32>);
    matches!((parts.next(), parts.next()), (Some(Ok(0)), Some(Ok(minor))) if minor < 14)
}
