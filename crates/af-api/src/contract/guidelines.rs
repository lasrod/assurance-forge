//! The Safety Case Core Guidelines as the interface shows them.

use serde::Serialize;
#[cfg(feature = "typescript")]
use ts_rs::TS;

/// The SCCG catalogue (milestone 3, step 5; SG1 to SG4, SG8, SG9): its
/// published text, shown as published, in English (SG8). It is the same for
/// every case, and needs none open.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct Guidelines {
    pub sccg_version: String,
    pub schema_version: String,
    /// The attribution (SG9): the catalogue's title, copyright and licence.
    pub title: String,
    pub copyright: String,
    pub licence: GuidelineLicence,
    pub categories: Vec<GuidelineCategory>,
    /// The published guidelines, in the catalogue's order.
    pub guidelines: Vec<Guideline>,
    /// The guidelines no longer published, each with what replaced it.
    pub retired: Vec<RetiredGuideline>,
    /// The review profiles, each with the element role it is for.
    pub profiles: Vec<GuidelineProfile>,
    /// The deterministic pre-checks, each with what its result means (SG6).
    pub prechecks: Vec<GuidelinePrecheck>,
    /// The data packages of a review packet, by which a guideline that could
    /// not be judged names what stopped it.
    pub packages: Vec<GuidelinePackage>,
}

/// A data package of a review packet: its id and the catalogue's name of it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct GuidelinePackage {
    pub id: String,
    pub display_name: String,
}

/// A pre-check: its id, name, the guidelines it relates to, and the
/// catalogue's interpretation of its result, which goes with each candidate.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct GuidelinePrecheck {
    pub id: String,
    pub display_name: String,
    pub guideline_ids: Vec<String>,
    pub interpretation: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct GuidelineLicence {
    pub id: String,
    pub name: String,
    pub url: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct GuidelineCategory {
    /// Such as `CL`.
    pub id: String,
    pub title: String,
}

/// A published guideline, whole.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct Guideline {
    /// Such as `CL.1`.
    pub id: String,
    pub category: String,
    pub title: String,
    pub statement: String,
    pub short_rule: String,
    pub rationale: String,
    pub review_prompts: Vec<String>,
    pub examples: GuidelineExamples,
    pub references: Vec<GuidelineReference>,
    /// The shape of each repair it suggests, offered, never applied.
    pub repairs: Vec<GuidelineRepair>,
    /// The guidelines it is told apart from, and how.
    pub distinguish_from: Vec<GuidelineDistinction>,
    /// The element roles whose profiles hold it.
    pub roles: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct GuidelineExamples {
    pub bad: String,
    pub good: String,
    pub problem: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct GuidelineReference {
    /// The source's id, and its name as the catalogue gives it.
    pub source: String,
    pub name: String,
    pub clauses: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct GuidelineRepair {
    /// Such as `add_element` or `reword_element`.
    pub action: String,
    pub statement: String,
    pub element_role: Option<String>,
    pub attach_to: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct GuidelineDistinction {
    pub id: String,
    pub note: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct RetiredGuideline {
    pub id: String,
    pub title: String,
    pub replaced_by: Vec<String>,
    pub retired_in: String,
    pub note: String,
}

/// A review profile: the guidelines an element role is reviewed against.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct GuidelineProfile {
    pub id: String,
    pub display_name: String,
    pub description: String,
    /// The SCCG element roles it is for, such as `claim`.
    pub roles: Vec<String>,
    pub guideline_ids: Vec<String>,
    pub passes: Vec<GuidelinePass>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct GuidelinePass {
    pub id: String,
    pub display_name: String,
    pub question: String,
    pub guideline_ids: Vec<String>,
}
