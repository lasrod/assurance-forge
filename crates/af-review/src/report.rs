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

use std::collections::{BTreeSet, HashSet};

use af_sccg::catalogue::Profile;
use af_sccg::{Catalogue, Role};
use af_session::{Command, Step};
use sacm::model::Document;
use sacm::xmi::{self, Mode, WriteOptions};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use sha2::{Digest as _, Sha256};

use crate::proposal::ProposalStatus;
use crate::request::{Request, RequestKind, RequestStatus, Scope};
use crate::{
    Assessment, AssessmentCode, CannotJudge, Case, Doubt, FiledAgainst, Finding, LinkedDigest,
    Mark, NoLongerApplies, Outcome, Proposal, Refusal, Review, Status, StillApplies, Text,
};

/// What a report's `format` is.
pub const FORMAT: &str = "assurance-forge-review";
/// The version this build writes. Version 1, which has no `client`,
/// version 2, which has no proposal's `after` (AU4), version 3, which
/// has no review requests (DL16), and version 4, which has no finding's
/// `stillApplies` (MF18), are still read. Version 6 holds a new pattern
/// proposed (`pattern`, TP18 b; pattern templates plan, T8), or a use of a
/// pattern by its copy (usePattern's `copy`, TP15), and is written only for a
/// review that holds one: any other is written as version 5, so a build
/// before it reads it, as the recovery copy is written. Version 7 holds a
/// use of a pattern that answers a choice (usePattern's `choices`; pattern
/// templates plan, T9), and is written only for a review that holds one.
/// Version 8 holds why a proposal is proposed (`why`, AU8), and is written
/// only for a review that holds one. Version 9 holds the linked files read
/// beside the case and those each proposal was made with, with the digests
/// of their bytes (`linked`; module files plan SF6), and is written only
/// for a review saved with one read. Version 10 holds challenges (the
/// challenge round, CR3 to CR7): a request's `kind`, a finding's `doubt`, a
/// resolution's `outcome` and `counterGoal`, and the nodes challenged with
/// nothing found (`challenged`); it is written only for a review that holds
/// one. Version 11 holds a finding its reviewer amended, with what it said
/// before (`amended`), or withdrew (state `withdrawn`; #997), and is written
/// only for a review that holds one. Version 12 holds a finding an agent
/// said no longer applies, with why (`noLongerApplies`; #832), and is
/// written only for a review that holds one. Version 13 holds a refuted
/// challenge also recorded in the case (CR8), naming its counter goal
/// (`counterGoal`) and the counter goal that counters it (`counteredBy`),
/// and is written only for a review that holds one. Version 14 holds the
/// guidelines assessed one by one (`assessments`; D3 of the SCCG 0.12
/// plan), each with its code and, for `cannot_judge`, the package that
/// stopped it and its state, and is written only for a review that holds
/// one.
pub const VERSION: u32 = 14;
/// The version written for a review that holds a refuted challenge recorded
/// in the case, and no assessment.
const VERSION_REFUTED: u32 = 13;
/// The version written for a review that holds a finding said no longer to
/// apply, and no refuted challenge recorded in the case.
const VERSION_NO_LONGER: u32 = 12;
/// The version written for a review that holds a finding amended or
/// withdrawn, and none said no longer to apply.
const VERSION_AMENDED: u32 = 11;
/// The version written for a review that holds a challenge, and no finding
/// amended or withdrawn.
const VERSION_CHALLENGES: u32 = 10;
/// The version written for a review that holds a linked file read, and no
/// challenge.
const VERSION_LINKED: u32 = 9;
/// The version written for a review that holds a proposal's why, and no
/// linked file.
const VERSION_WHY: u32 = 8;
/// The version written for a review that holds a use answering a choice,
/// and no proposal's why.
const VERSION_CHOICES: u32 = 7;
/// The version written for a review that holds a new pattern proposed, or
/// a use by a copy, and no use answering a choice.
const VERSION_PATTERN: u32 = 6;
/// The version written for a review that holds no new pattern proposed.
const VERSION_WITHOUT_PATTERN: u32 = 5;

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
    /// Version 4: the user's review requests (DL16); absent before it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    requests: Option<Vec<RequestOut>>,
    /// Version 10: the nodes a challenge found nothing in (CR6); absent for
    /// none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    challenged: Vec<ChallengedOut>,
    /// Version 14: the guidelines assessed one by one (D3); absent for
    /// none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    assessments: Vec<AssessmentOut>,
    next: Next,
}

/// Version 14: a guideline of a node assessed (D3 of the SCCG 0.12 plan).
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
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct CannotJudgeOut {
    package: String,
    state: String,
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
    /// Version 9: the linked files read beside it when the report was
    /// saved, with their digests (SF6); absent for none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    linked: Vec<LinkedDigest>,
}

/// The numbers the next finding and proposal take.
#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Next {
    finding: u32,
    proposal: u32,
    /// Version 4: the number the next review request takes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    request: Option<u32>,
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
        /// Version 10: how a challenge ended (CR7); absent for a finding
        /// with no doubt.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        outcome: Option<OutcomeOut>,
        /// Version 10: the counter goal a challenge recorded is, by its
        /// SACM id; version 13: that of a refuted challenge recorded in the
        /// case (CR8) too; absent for any other.
        #[serde(
            default,
            rename = "counterGoal",
            skip_serializing_if = "Option::is_none"
        )]
        counter_goal: Option<String>,
        /// Version 13: the counter goal that counters a refuted challenge
        /// recorded in the case (CR8), by its SACM id; absent for any
        /// other.
        #[serde(
            default,
            rename = "counteredBy",
            skip_serializing_if = "Option::is_none"
        )]
        countered_by: Option<String>,
    },
    /// Version 11: withdrawn by its reviewer (#997).
    Withdrawn { at: f64 },
}

/// Version 11: what a finding said before an amendment (#997).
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
    /// Version 2: the MCP client that filed it, absent for a person's (MF8).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    client: Option<String>,
    /// Version 5: when an agent of a later review last said it still
    /// applies (MF18), absent until one has.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    still_applies: Option<StillAppliesOut>,
    /// Version 12: when an agent of a later review last said it no longer
    /// applies, and why (#832), absent until one has.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    no_longer_applies: Option<NoLongerAppliesOut>,
    /// Version 10: the kind of doubt a challenge is (CR4); absent for a
    /// finding with none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    doubt: Option<Doubt>,
    /// Version 11: what it said before each amendment by its reviewer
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
    /// Version 2: the MCP client that filed it, absent for a person's (MF8).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    client: Option<String>,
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
    /// Version 2: the MCP client that filed it, absent for a person's (MF8).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    client: Option<String>,
    /// Version 3: the proposal it is built on, absent for none (AU4).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    after: Option<String>,
    /// Version 6: a new pattern's file text, for a proposal that is a new
    /// pattern (TP18 b), which has no commands; absent for any other.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pattern: Option<String>,
    /// Version 8: why it is proposed, as whoever proposed it wrote it
    /// (AU8); absent for none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    why: Option<String>,
    /// Version 9: the linked files it was made with, with their digests
    /// (SF6); absent for none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    linked: Vec<LinkedDigest>,
}

/// The digest of `document`: SHA-256 of its strict XMI, so two equal
/// documents have one digest (RR4). `None` for one strict writing refuses:
/// no two such documents are taken for one.
pub fn digest(document: &Document) -> Option<String> {
    let written = xmi::write(document, &WriteOptions::default().with_mode(Mode::Strict)).ok()?;
    let hash = Sha256::digest(written.as_bytes());
    let mut out = String::from("sha256:");
    for byte in hash {
        out.push_str(&format!("{byte:02x}"));
    }
    Some(out)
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
    let patterned = kept.proposals.iter().any(Proposal::needs_patterns_version);
    let chosen = kept.proposals.iter().any(Proposal::needs_choices_version);
    let why = kept.proposals.iter().any(Proposal::needs_why_version);
    let linked = !review.linked_now().is_empty()
        || kept.proposals.iter().any(Proposal::needs_linked_version);
    let challenged = kept.holds_challenges();
    let file = File {
        format: FORMAT.to_owned(),
        version: if kept.holds_assessments() {
            VERSION
        } else if kept.holds_refutations_recorded() {
            VERSION_REFUTED
        } else if kept.holds_no_longer_applies() {
            VERSION_NO_LONGER
        } else if kept.holds_amendments() {
            VERSION_AMENDED
        } else if challenged {
            VERSION_CHALLENGES
        } else if linked {
            VERSION_LINKED
        } else if why {
            VERSION_WHY
        } else if chosen {
            VERSION_CHOICES
        } else if patterned {
            VERSION_PATTERN
        } else {
            VERSION_WITHOUT_PATTERN
        },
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
        requests: Some(kept.requests.iter().map(request_out).collect()),
        challenged: kept.challenged.iter().map(challenged_out).collect(),
        assessments: kept.assessments.iter().map(assessment_out).collect(),
        next: Next {
            finding: kept.last.saturating_add(1),
            proposal: kept.last_proposal.saturating_add(1),
            request: Some(kept.last_request.saturating_add(1)),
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
        Some(_) if version.is_some_and(|version| (1..=u64::from(VERSION)).contains(&version)) => {}
        Some(version) => return Err(Refusal::new(VERSION_UNKNOWN, vec![version.to_string()])),
        None => return Err(Refusal::new(VERSION_UNKNOWN, Vec::new())),
    }
    let file: File = serde_json::from_slice(bytes).map_err(|error| typed(&error))?;
    // Version 1 has no `client`: one there, even null, is a field it does
    // not have.
    let has_client = |list: &str| {
        value
            .get(list)
            .and_then(Value::as_array)
            .is_some_and(|items| items.iter().any(|item| item.get("client").is_some()))
    };
    if version == Some(1)
        && ["findings", "marks", "proposals"]
            .into_iter()
            .any(has_client)
    {
        return Err(Refusal::new(
            FIELD_UNKNOWN,
            vec!["client".to_owned(), String::new()],
        ));
    }
    let clients = file
        .findings
        .iter()
        .map(|each| &each.client)
        .chain(file.marks.iter().map(|each| &each.client))
        .chain(file.proposals.iter().map(|each| &each.client));
    if version == Some(1) && clients.into_iter().any(Option::is_some) {
        return Err(Refusal::new(
            FIELD_UNKNOWN,
            vec!["client".to_owned(), String::new()],
        ));
    }
    // Versions 1 and 2 have no `after`: one there, even null, is a field
    // they do not have.
    let has_after = value
        .get("proposals")
        .and_then(Value::as_array)
        .is_some_and(|items| items.iter().any(|item| item.get("after").is_some()));
    if version.is_some_and(|version| version < 3) && has_after {
        return Err(Refusal::new(
            FIELD_UNKNOWN,
            vec!["after".to_owned(), String::new()],
        ));
    }
    // Versions 1 to 3 have no review requests: `requests`, or the next
    // request's number, there is a field they do not have.
    let has_requests = value.get("requests").is_some()
        || value
            .get("next")
            .is_some_and(|next| next.get("request").is_some());
    if version.is_some_and(|version| version < 4) && has_requests {
        return Err(Refusal::new(
            FIELD_UNKNOWN,
            vec!["requests".to_owned(), String::new()],
        ));
    }
    // Versions 1 to 4 have no finding's `stillApplies`: one there, even
    // null, is a field they do not have.
    let has_still_applies = value
        .get("findings")
        .and_then(Value::as_array)
        .is_some_and(|items| items.iter().any(|item| item.get("stillApplies").is_some()));
    if version.is_some_and(|version| version < 5) && has_still_applies {
        return Err(Refusal::new(
            FIELD_UNKNOWN,
            vec!["stillApplies".to_owned(), String::new()],
        ));
    }
    // Versions 1 to 5 have no new pattern proposed: a proposal's `pattern`
    // there, even null, is a field they do not have. One that holds it holds
    // no command, and is made against no case.
    let patterns: Vec<&Value> = value
        .get("proposals")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter(|item| item.get("pattern").is_some())
        .collect();
    if version.is_some_and(|version| version < 6) && !patterns.is_empty() {
        return Err(Refusal::new(
            FIELD_UNKNOWN,
            vec!["pattern".to_owned(), String::new()],
        ));
    }
    // Nor a use of a pattern by its copy: `copy`, a field of usePattern
    // from version 6.
    let by_copy = value
        .get("proposals")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|item| item.get("commands").and_then(Value::as_array))
        .flatten()
        .any(|command| command["command"] == "usePattern" && command.get("copy").is_some());
    if version.is_some_and(|version| version < 6) && by_copy {
        return Err(Refusal::new(
            FIELD_UNKNOWN,
            vec!["copy".to_owned(), String::new()],
        ));
    }
    // Nor a use answering a choice: `choices`, a field of usePattern from
    // version 7 (T9), even empty.
    let with_choices = value
        .get("proposals")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|item| item.get("commands").and_then(Value::as_array))
        .flatten()
        .any(|command| command["command"] == "usePattern" && command.get("choices").is_some());
    if version.is_some_and(|version| version < 7) && with_choices {
        return Err(Refusal::new(
            FIELD_UNKNOWN,
            vec!["choices".to_owned(), String::new()],
        ));
    }
    // Versions 1 to 7 have no proposal's `why` (AU8): one there, even null,
    // is a field they do not have.
    let has_why = value
        .get("proposals")
        .and_then(Value::as_array)
        .is_some_and(|items| items.iter().any(|item| item.get("why").is_some()));
    if version.is_some_and(|version| version < 8) && has_why {
        return Err(Refusal::new(
            FIELD_UNKNOWN,
            vec!["why".to_owned(), String::new()],
        ));
    }
    // Versions 1 to 8 have no linked files (SF6): the case's or a
    // proposal's `linked` there is a field they do not have.
    let has_linked = value
        .get("case")
        .is_some_and(|case| case.get("linked").is_some())
        || value
            .get("proposals")
            .and_then(Value::as_array)
            .is_some_and(|items| items.iter().any(|item| item.get("linked").is_some()));
    if version.is_some_and(|version| version < 9) && has_linked {
        return Err(Refusal::new(
            FIELD_UNKNOWN,
            vec!["linked".to_owned(), String::new()],
        ));
    }
    // Versions 1 to 9 have no challenges (CR3 to CR7): a request's `kind`,
    // a finding's `doubt`, a resolution's `outcome` or `counterGoal`, or
    // the nodes `challenged`, there is a field they do not have.
    let items = |list: &str| -> Vec<&Value> {
        value
            .get(list)
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .collect()
    };
    let challenge_field = [
        (
            "kind",
            items("requests")
                .iter()
                .any(|item| item.get("kind").is_some()),
        ),
        (
            "doubt",
            items("findings")
                .iter()
                .any(|item| item.get("doubt").is_some()),
        ),
        (
            "outcome",
            items("findings")
                .iter()
                .any(|item| item["status"].get("outcome").is_some()),
        ),
        (
            "counterGoal",
            items("findings")
                .iter()
                .any(|item| item["status"].get("counterGoal").is_some()),
        ),
        ("challenged", value.get("challenged").is_some()),
    ]
    .into_iter()
    .find(|(_, there)| *there);
    if let Some((field, _)) = challenge_field
        && version.is_some_and(|version| version < 10)
    {
        return Err(Refusal::new(
            FIELD_UNKNOWN,
            vec![field.to_owned(), String::new()],
        ));
    }
    // Versions 1 to 10 have no finding amended or withdrawn (#997).
    if version.is_some_and(|version| version < 11) {
        for finding in &file.findings {
            let field = if !finding.amended.is_empty() {
                Some("amended")
            } else if matches!(finding.status, FindingStatusOut::Withdrawn { .. }) {
                Some("withdrawn")
            } else {
                None
            };
            if let Some(field) = field {
                return Err(Refusal::new(
                    FIELD_UNKNOWN,
                    vec![field.to_owned(), String::new()],
                ));
            }
        }
    }
    // Versions 1 to 11 have no finding said no longer to apply (#832): one
    // there, even null, is a field they do not have.
    let has_no_longer = value
        .get("findings")
        .and_then(Value::as_array)
        .is_some_and(|items| {
            items
                .iter()
                .any(|item| item.get("noLongerApplies").is_some())
        });
    if version.is_some_and(|version| version < 12) && has_no_longer {
        return Err(Refusal::new(
            FIELD_UNKNOWN,
            vec!["noLongerApplies".to_owned(), String::new()],
        ));
    }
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
    // Versions 1 to 12 have no refuted challenge recorded in the case
    // (CR8): its `counteredBy` there is a field they do not have.
    let has_countered = file.findings.iter().any(|finding| {
        matches!(
            &finding.status,
            FindingStatusOut::Resolved {
                countered_by: Some(_),
                ..
            }
        )
    });
    if version.is_some_and(|version| version < 13) && has_countered {
        return Err(Refusal::new(
            FIELD_UNKNOWN,
            vec!["counteredBy".to_owned(), String::new()],
        ));
    }
    // Versions 1 to 13 have no assessments (D3): the field is one they do
    // not have, even empty.
    if version.is_some_and(|version| version < 14) && value.get("assessments").is_some() {
        return Err(Refusal::new(
            FIELD_UNKNOWN,
            vec!["assessments".to_owned(), String::new()],
        ));
    }
    // An assessment names a package and its state for `cannot_judge`, and
    // only then, neither blank.
    for assessment in &file.assessments {
        let cannot_judge = assessment.code == AssessmentCode::CannotJudge;
        let blank = assessment.cannot_judge.as_ref().is_some_and(|stopped| {
            stopped.package.trim().is_empty()
                || stopped.state.trim().is_empty()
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
    // From version 4 they are written, empty or not: left out, or null,
    // they are not read as none.
    if version.is_some_and(|version| version >= 4) {
        let absent = |field: Option<&Value>| field.is_none_or(Value::is_null);
        if absent(value.get("requests")) {
            return Err(Refusal::new(MALFORMED, vec!["/requests".to_owned()]));
        }
        if value
            .get("next")
            .is_some_and(|next| absent(next.get("request")))
        {
            return Err(Refusal::new(MALFORMED, vec!["/next/request".to_owned()]));
        }
    }
    // Every field is written, null where it holds nothing: one left out is
    // not read as empty (a proposal's commands are checked one by one).
    let again = serde_json::to_value(&file).map_err(|_| Refusal::new(MALFORMED, Vec::new()))?;
    if let Some(missing) = left_out(&value, &again, "") {
        return Err(Refusal::new(MALFORMED, vec![missing]));
    }

    let mut ids = HashSet::new();
    let requests = file.requests.unwrap_or_default();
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
                case.catalogue
                    .data_packages
                    .iter()
                    .any(|each| each.id == stopped.package)
                    && case
                        .catalogue
                        .availability_states
                        .iter()
                        .any(|each| each.id == stopped.state)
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
        let mut made = Proposal::kept_as(
            proposal.id,
            proposal.answers,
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
        // A case strict writing refuses has no digest: no proposal is
        // current on it.
        made.current = now.is_some() && proposal.against == now;
        proposals.push(made);
    }

    let mut review = Review::new();
    review.findings = file.findings.into_iter().map(finding_in).collect();
    review.marks = file.marks.into_iter().map(mark_in).collect();
    review.challenged = file.challenged.into_iter().map(challenged_in).collect();
    review.assessments = file.assessments.into_iter().map(assessment_in).collect();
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
    review.last_request = file.next.request.unwrap_or(1).saturating_sub(1);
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

const ROLES: [Role; 7] = [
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
            }),
        status: match &finding.status {
            Status::Open => FindingStatusOut::Open {},
            Status::Resolved {
                at,
                by,
                note,
                outcome,
            } => FindingStatusOut::Resolved {
                at: *at,
                by: by.clone(),
                note: note.clone(),
                outcome: outcome.as_ref().map(|outcome| match outcome {
                    Outcome::Fixed => OutcomeOut::Fixed,
                    Outcome::Refuted { .. } => OutcomeOut::Refuted,
                    Outcome::Recorded { .. } => OutcomeOut::Recorded,
                }),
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
            } => Status::Resolved {
                at,
                by,
                note,
                // Read checks a recorded one names its counter goal, and a
                // refuted one recorded in the case both its counter goals.
                outcome: outcome.map(|outcome| match outcome {
                    OutcomeOut::Fixed => Outcome::Fixed,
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
        answers: proposal.answers.clone(),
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
        commands: proposal
            .steps
            .iter()
            .map(|step| StrictMap(step_out(step)))
            .collect(),
    }
}
