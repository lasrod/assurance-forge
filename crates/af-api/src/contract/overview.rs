//! The Assurance Overview's figures.

use crate::contract::diagram::Diagram;
use serde::Serialize;
#[cfg(feature = "typescript")]
use ts_rs::TS;

/// The Assurance Overview (#1488): what is to resolve, what is not finished
/// and what SCCG has not reviewed, by node, module and case. There is no
/// figure for the whole, and none says a case is safe.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct Overview {
    /// The document's revision, and the review's.
    pub revision: u32,
    pub review_revision: u32,
    /// Of `counts`, the errors and warnings about no node drawn, which no
    /// element and no module has.
    pub unplaced_errors: u32,
    pub unplaced_warnings: u32,
    /// The whole case.
    pub counts: OverviewCounts,
    /// The modules that hold a node drawn, in the order of their first.
    pub modules: Vec<OverviewModule>,
    /// Every node drawn, once, in the document's order.
    pub elements: Vec<OverviewElement>,
}

/// A module of the overview, its counts those of the nodes it holds itself.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct OverviewModule {
    /// The SACM id.
    pub id: String,
    /// Its module identifier (MX5).
    pub identifier: String,
    pub counts: OverviewCounts,
}

/// A module, or a node and what is under it, as a diagram in the overview:
/// its nodes with their identifiers and no other text. The page draws it as
/// it draws the diagram.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct OverviewPicture {
    /// The SACM id asked for, a module's or a node's.
    pub id: String,
    pub diagram: Diagram,
}

/// How many of each.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct OverviewCounts {
    /// The elements a review can check: `reviewed`, `partly` and `never`
    /// together.
    pub elements: u32,
    pub reviewed: u32,
    pub partly: u32,
    pub never: u32,
    /// Elements with a guideline that could not be judged, each once; `partly`
    /// holds them (#1397, L6c).
    pub not_judged: u32,
    /// Elements changed since something was filed on them that still counts.
    pub changed: u32,
    /// Problems, without the review's findings.
    pub errors: u32,
    pub warnings: u32,
    /// Open findings, challenges among them.
    pub findings: u32,
    /// Nodes that challenge something in the argument, unanswered.
    pub unanswered: u32,
    /// Elements left without support on purpose.
    pub gaps: u32,
    /// Elements with anything in `incomplete`, each once.
    pub incomplete: u32,
}

/// A node drawn, in the overview.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct OverviewElement {
    /// The SACM id, as in the diagram and the outline.
    pub id: String,
    /// The SACM id of the module that holds it; null when none does.
    pub module: Option<String>,
    /// The problems whose first node drawn it is, so that each counts once.
    pub errors: u32,
    pub warnings: u32,
    pub findings: u32,
    /// It challenges something, and neither it nor its line is defeated or
    /// challenged in turn.
    pub unanswered: bool,
    pub gap: Option<OverviewGap>,
    pub incomplete: Vec<OverviewIncomplete>,
    /// Null for a node no review can check, as `OutlineRow::reviewable`.
    pub review: Option<OverviewReview>,
    /// A guideline of its review could not be judged on the data given, so it
    /// is at most partly reviewed (#1397, L6c).
    pub not_judged: bool,
    /// It changed since a mark, or a finding still open, was filed on it.
    pub changed: bool,
}

/// A gap somebody decided on: said in the argument, by a mark.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub enum OverviewGap {
    /// Marked undeveloped (R3).
    Undeveloped,
    /// Marked as to be supported by contract (R29).
    ByContract,
}

/// What an element lacks, that nothing in the argument says is on purpose.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub enum OverviewIncomplete {
    /// A Goal or a Strategy with nothing under it, and no mark.
    NoSupport,
    /// The uninstantiated decorator (R13).
    Uninstantiated,
    /// No statement; for a Solution, no name either.
    NoText,
    /// Evidence with no location (AF-REG-002).
    NoLocation,
}

/// Whether an element, as it is now, has been reviewed against its SCCG
/// profile: whenever that was, not since it was last asked for, as the Review
/// tab's Checked is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub enum OverviewReview {
    /// Nothing filed on it, a challenge aside.
    Never,
    /// Something is filed, and a guideline is not assessed or could not be
    /// judged.
    Partly,
    /// Each pass is completed (PK10), and each guideline could be judged.
    Reviewed,
}
