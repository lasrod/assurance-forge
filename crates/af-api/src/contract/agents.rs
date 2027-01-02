//! The agents connected, what they ask, and what they filed.

use serde::{Deserialize, Serialize};
#[cfg(feature = "typescript")]
use ts_rs::TS;

/// The agents that reach the application over the link (milestone 5, step
/// 2; DL5 to DL10): whether Agents (MCP) is on, the questions the user has
/// not answered, each client that has called with its grants and latest
/// requests, and the clients always allowed to file, for the page to keep
/// per user. Never the case's text.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct Agents {
    /// Agents (MCP) is on (DL5).
    pub on: bool,
    /// The link listens; false while it is off, or when it could not start.
    pub listening: bool,
    /// Why it could not start, as a code; null when it did, or is off.
    pub failed: Option<String>,
    /// The questions waiting for the user, oldest first (DL6, DL7).
    pub asks: Vec<AgentAsk>,
    /// Each client that has called while the application runs (DL10).
    pub clients: Vec<AgentClient>,
    /// The clients always allowed to file (DL7).
    pub always: Vec<String>,
    /// What agents did on the user's active review request, once one
    /// called for it; null before, and with no request (step 2 of
    /// `docs/roadmap/review-progress.md`).
    pub activity: Option<ReviewActivity>,
}

/// What agents did on the user's active review request (step 2 of
/// `docs/roadmap/review-progress.md`): when one picked it up, when one
/// last called for it, and the last node named by a packet, filing
/// or file read. The reading kind distinguishes an agent's own report
/// from a cited file request. No case text or file paths (DL10).
///
/// A call is for the request when it was made since the request was asked
/// and it is `review_request`, or its session took the request with
/// `review_request`, or it requests a cited file or packet of a requested node or
/// files on one (`cited_file`, `review_packet`, `review_packets`, `file_finding`,
/// `record_reviews`, `mark_nothing_found`, `cite_finding`), whichever session
/// made it: a pass reviewer in a process of its own never calls
/// `review_request`. Of several nodes, those given or recorded count, not
/// those asked for, and `record_reviews` with each node refused is no
/// activity (MF29). Not `status` and
/// `outcome`, which a client polls, and not a call refused, but while it
/// waits on the user's question to read or file (AF-MCP-004, AF-MCP-009):
/// refused as stopped (AF-MCP-024), that session is on another request;
/// refused Not now (AF-MCP-005), the user stopped it.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct ReviewActivity {
    /// The request's short id: `R2`.
    pub request: String,
    /// When the request was asked, in whole milliseconds since 1970: with
    /// the id, which request this is, as a report opened in place of the
    /// review can hold an earlier request of the same id.
    pub asked: f64,
    /// The client that called for it last, by MCP's `clientInfo.name`.
    pub client: String,
    /// Its `clientInfo.title`, when it gives one: what it is shown as.
    pub title: Option<String>,
    /// When the first call for it was made, in milliseconds since 1970.
    pub picked_up: f64,
    /// When the last call for it was made, in milliseconds since 1970.
    pub last: f64,
    /// The SACM id of the last request node named by a packet, filing or file read.
    pub node: Option<String>,
    /// How the last call indicated a cited file read for this node.
    pub reading: Option<FileReading>,
    /// The SACM ids of the request's nodes agents are on, each once, by id:
    /// those whose packet an agent was given, or that it read a file for or
    /// filed on, until its session is heard to end or Agents (MCP) is turned
    /// off. Several at once with `review_packets` or several agents. One may
    /// be checked since. The desktop hears the end only of a session that
    /// asked its user something (#1761): the page ends the others by time.
    pub nodes: Vec<String>,
}

/// A cited file request or the agent's own account of an external read.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub enum FileReading {
    /// The desktop handed a cited file location to af-mcp.
    Requested,
    /// The agent says it is reading with its own tools.
    Reported,
}

/// A question to the user about a client (DL6, DL7).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct AgentAsk {
    pub id: String,
    /// The client, by MCP's `clientInfo.name`: what grants are kept by.
    /// Nothing proves it.
    pub client: String,
    /// Its `clientInfo.title`, meant for people, when it gives one: what
    /// the question names it by.
    pub title: Option<String>,
    /// Read the case, or file in its review.
    pub need: AgentNeed,
    /// For `moreFindings`, how many findings the client had filed on the
    /// case when it was asked (#1151); null for every other question.
    pub filed: Option<u32>,
    /// For `moreFindings`, the batch the user is asked to allow (#1151):
    /// the cap when it was asked, what Allow grants; null for every other
    /// question.
    pub batch: Option<u32>,
}

/// What a client asks to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub enum AgentNeed {
    Read,
    File,
    /// To save the case and its review (SG7 of the agent save plan).
    Save,
    /// To read the files the case's Solutions and Contexts cite, inside
    /// the folders its af-mcp was allowed (#1025).
    CitedFiles,
    /// To file another batch of findings, once the client filed as many as
    /// the user's cap on the case open (ASVS V2.4.1, #1151).
    MoreFindings,
}

/// A client that has called or may do something with the case open, with
/// what it may do (DL10).
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct AgentClient {
    /// By MCP's `clientInfo.name`: what grants are kept by.
    pub name: String,
    /// Its `clientInfo.title`, when it gives one: what it is shown as.
    pub title: Option<String>,
    /// It may read the case open, in some session.
    pub reads: bool,
    /// It may file in the case's review.
    pub files: bool,
    /// It may save the case and its review, in some session (SG7).
    pub saves: bool,
    /// It may read the files the case cites, in some session (#1025).
    pub cited_files: bool,
    /// It may read the user's pattern library, in some session: the user
    /// included it when they allowed reading (TP15, #900).
    pub library: bool,
    /// Its latest requests, most recent last: at most 20.
    pub requests: Vec<AgentRequest>,
}

/// One request of a client: the tool, when, and the refusal's code if it
/// was refused.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct AgentRequest {
    pub tool: String,
    /// Milliseconds since 1970.
    pub at: f64,
    pub code: Option<String>,
}

/// What an agent's `save` wrote (SG6 of the agent save plan), for the
/// page to say and to read the save state again: "Claude Code saved
/// safety.sacm and its review."
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct AgentSaved {
    /// The client as people are shown it: its title, else its name.
    pub client: String,
    /// The case's file name, when the case was written.
    pub case: Option<String>,
    /// The review's report's file name, when the review was written.
    pub review: Option<String>,
}

/// What an agent filed, for the page to say and show (DL8): "Claude Code
/// filed F3 on G2".
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct AgentFiled {
    /// The client as people are shown it: its title, else its name.
    pub client: String,
    /// `finding`, `citation` (MF18), `noLongerApplies` for a finding an
    /// agent said no longer applies (#832), `mark`, `challenged` for a node
    /// challenged with nothing found (CR6), `proposal`, or
    /// `amended` or `withdrawn` for a finding its agent amended or withdrew
    /// (#997), or `suggestion` of a decision on a report a change affects
    /// (WC11).
    pub kind: String,
    /// The finding's or proposal's id, or the report's name for a
    /// suggestion; null for a mark.
    pub id: Option<String>,
    /// The node it is on, by its SACM id; null for a proposal, and for a
    /// finding amended or withdrawn.
    pub node: Option<String>,
}

/// What the user asked agents to review (milestone 5, step 2, DL16): the
/// active request of the review, which the page hands to the shell and an
/// agent reads with `review_request`. The review keeps it, and its report
/// and recovery copy hold it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct ReviewAsk {
    /// Its short id, `R1`, `R2`, …, as the Review tab shows it.
    pub id: String,
    pub scope: ReviewScope,
    /// The SACM ids of the nodes to review, in the argument's order: for
    /// an element and a branch, the element chosen first.
    pub nodes: Vec<String>,
    /// When the user asked, by the page's clock, in milliseconds since 1970.
    pub at: f64,
}

impl From<af_review::RequestScope> for ReviewScope {
    fn from(scope: af_review::RequestScope) -> Self {
        match scope {
            af_review::RequestScope::Element => Self::Element,
            af_review::RequestScope::Branch => Self::Branch,
            af_review::RequestScope::Case => Self::Case,
        }
    }
}

impl From<ReviewScope> for af_review::RequestScope {
    fn from(scope: ReviewScope) -> Self {
        match scope {
            ReviewScope::Element => Self::Element,
            ReviewScope::Branch => Self::Branch,
            ReviewScope::Case => Self::Case,
        }
    }
}

/// What a review request covers (DL16).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub enum ReviewScope {
    /// The element chosen, alone.
    Element,
    /// The element and everything under it, as the Argument Navigator nests
    /// them.
    Branch,
    /// Every node of the case.
    Case,
}

impl From<&ReviewAsk> for af_agent::AskedReview {
    fn from(asked: &ReviewAsk) -> Self {
        Self {
            id: asked.id.clone(),
            scope: match asked.scope {
                ReviewScope::Element => af_agent::scopes::ELEMENT,
                ReviewScope::Branch => af_agent::scopes::BRANCH,
                ReviewScope::Case => af_agent::scopes::CASE,
            }
            .to_owned(),
            nodes: asked.nodes.clone(),
            // A time the page gave: whole milliseconds, never before 1970.
            at: asked.at.max(0.0) as u64,
        }
    }
}
