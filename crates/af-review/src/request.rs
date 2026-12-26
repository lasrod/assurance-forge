//! Review requests (milestone 5, step 2, DL16): what the user asked their
//! own agent to review, kept in the review with its findings, so a report
//! and a recovery copy hold it and an agent reads it again after the case is
//! opened again. One is active at a time: asking again replaces it, and the
//! user withdraws it, or dismisses it once every node is checked. How far it
//! has come is the review's own, its marks and findings since it was asked,
//! and is not kept.
//!
//! A request is of a review or of a challenge (CR3 of
//! `docs/roadmap/challenge-round.md`): one asked before challenges were
//! is a review's.

use serde::{Deserialize, Serialize};

use crate::proposal::PROPOSING;
use crate::{Case, Refusal, Review, next_id, text};

/// No review request with this id; the id is the argument.
pub const REQUEST_UNKNOWN: &str = "AF-REVIEW-035";
/// The review request is not active: withdrawn, dismissed or replaced; the
/// id is the argument.
pub const REQUEST_ENDED: &str = "AF-REVIEW-036";
/// A review request with no node.
pub const REQUEST_EMPTY: &str = "AF-REVIEW-037";

/// What a review request asks for (CR3).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum RequestKind {
    /// A review against the node's SCCG profile, pass by pass (DL16).
    #[default]
    Review,
    /// A challenge: what could make each claim, step of reasoning or piece
    /// of evidence fail, filed as findings with a kind of doubt (CR4).
    Challenge,
}

impl RequestKind {
    /// Whether it is a review's, the kind a request has when none is
    /// written.
    pub fn is_review(&self) -> bool {
        *self == Self::Review
    }
}

/// What a review request covers.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Scope {
    /// The element chosen, alone.
    Element,
    /// The element and everything under it.
    Branch,
    /// Every node of the case.
    Case,
}

/// Whether a review request is active, and how it ended.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "camelCase")]
pub enum RequestStatus {
    Active,
    /// The user withdrew it at `at`.
    Withdrawn {
        at: f64,
    },
    /// The user dismissed it at `at`, every node checked.
    Dismissed {
        at: f64,
    },
    /// The user asked again at `at`: the next request replaced it.
    Replaced {
        at: f64,
    },
}

/// A review request (DL16).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Request {
    /// `R1`, `R2`, …: never given twice in a review.
    pub id: String,
    pub scope: Scope,
    /// The SACM ids of its nodes, in the argument's order: for an element
    /// and a branch, the element chosen first.
    pub nodes: Vec<String>,
    /// Who asked, if they gave a name.
    pub by: Option<String>,
    /// When, in milliseconds since 1970.
    pub at: f64,
    /// Nested, not flattened: its `at` is when it ended, not when it was
    /// asked.
    pub status: RequestStatus,
    /// A review's or a challenge's; not written for a review's, so a
    /// request kept before CR3 reads as one.
    #[serde(default, skip_serializing_if = "RequestKind::is_review")]
    pub kind: RequestKind,
}

impl Review {
    /// The review requests, in the order asked.
    pub fn requests(&self) -> &[Request] {
        &self.requests
    }

    /// The request active now, if one is.
    pub fn active_request(&self) -> Option<&Request> {
        self.requests
            .iter()
            .find(|request| request.status == RequestStatus::Active)
    }

    /// The id the next request will be given.
    pub fn next_request(&self) -> String {
        self.numbered_request().0
    }

    /// The next request's id, and the last number once it is given.
    fn numbered_request(&self) -> (String, u32) {
        let held = self.requests.iter().map(|each| each.id.as_str());
        next_id('R', self.last_request, held)
    }

    /// Asks for a review of `nodes`, nodes of `case`, by `by`, at `at`: the
    /// request active before it is replaced. Refused while a proposal is
    /// open, as every change of the user's to the review is (PP8).
    pub fn ask(
        &mut self,
        case: Case<'_>,
        scope: Scope,
        nodes: Vec<String>,
        by: Option<&str>,
        at: f64,
    ) -> Result<&Request, Refusal> {
        self.ask_for(case, RequestKind::Review, scope, nodes, by, at)
    }

    /// [`Review::ask`], for a review or a challenge (CR3): one request is
    /// active at a time, of either kind.
    pub fn ask_for(
        &mut self,
        case: Case<'_>,
        kind: RequestKind,
        scope: Scope,
        nodes: Vec<String>,
        by: Option<&str>,
        at: f64,
    ) -> Result<&Request, Refusal> {
        self.not_proposing(PROPOSING)?;
        if nodes.is_empty() {
            return Err(Refusal::new(REQUEST_EMPTY, Vec::new()));
        }
        if let Some(unknown) = nodes.iter().find(|node| case.node(node).is_none()) {
            return Err(case.not_a_node(unknown));
        }
        for request in &mut self.requests {
            if request.status == RequestStatus::Active {
                request.status = RequestStatus::Replaced { at };
            }
        }
        let (id, last) = self.numbered_request();
        self.last_request = last;
        self.requests.push(Request {
            id,
            scope,
            nodes,
            by: text(by),
            at,
            status: RequestStatus::Active,
            kind,
        });
        self.revision += 1;
        Ok(&self.requests[self.requests.len() - 1])
    }

    /// Withdraws the active request `id` at `at`: the user cancelled it.
    /// Taken while a proposal is open too, unlike every other change of the
    /// user's to the review (PP8): an agent still files then (AU5), and the
    /// user must be able to stop it (RP4 of docs/roadmap/review-progress.md).
    pub fn withdraw_request(&mut self, id: &str, at: f64) -> Result<&Request, Refusal> {
        self.end_request(id, RequestStatus::Withdrawn { at })
    }

    /// Dismisses the active request `id` at `at`, once it is done. Refused
    /// while a proposal is open (PP8).
    pub fn dismiss_request(&mut self, id: &str, at: f64) -> Result<&Request, Refusal> {
        self.not_proposing(PROPOSING)?;
        self.end_request(id, RequestStatus::Dismissed { at })
    }

    fn end_request(&mut self, id: &str, status: RequestStatus) -> Result<&Request, Refusal> {
        // The active one first, were two ever to have one id: it is the one
        // the user sees, and must be able to end.
        let of = |active: bool| {
            self.requests.iter().position(|request| {
                request.id == id && (!active || request.status == RequestStatus::Active)
            })
        };
        let index = of(true)
            .or_else(|| of(false))
            .ok_or_else(|| Refusal::new(REQUEST_UNKNOWN, vec![id.to_owned()]))?;
        if self.requests[index].status != RequestStatus::Active {
            return Err(Refusal::new(REQUEST_ENDED, vec![id.to_owned()]));
        }
        self.requests[index].status = status;
        self.revision += 1;
        Ok(&self.requests[index])
    }

    /// The requests of `kept`, a review read back: the next id is above
    /// every id it holds, whatever it says its last was.
    pub(crate) fn restore_requests(&mut self, kept: &mut Review) {
        let highest = kept
            .requests
            .iter()
            .filter_map(|request| request.id.strip_prefix('R')?.parse::<u32>().ok())
            .max()
            .unwrap_or(0);
        self.last_request = kept.last_request.max(highest).max(self.last_request);
        self.requests = std::mem::take(&mut kept.requests);
    }

    /// Whether at most one request is active: what a review read back must
    /// hold.
    pub fn one_request_active(&self) -> bool {
        self.requests
            .iter()
            .filter(|request| request.status == RequestStatus::Active)
            .count()
            <= 1
    }
}
