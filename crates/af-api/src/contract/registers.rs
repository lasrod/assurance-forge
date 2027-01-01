//! The registers of the evidence, and of the claims it supports.

use crate::contract::languages::LangText;
use serde::{Deserialize, Serialize};
#[cfg(feature = "typescript")]
use ts_rs::TS;

/// The evidence register (milestone 3, step 2; EV1 to EV6, EV8): each node
/// the view draws as a Solution, in document order. The frontend sorts it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct EvidenceRegister {
    pub revision: u32,
    /// The interface language its locations are read in: a change of
    /// language changes them, though not the revision.
    pub language: String,
    pub rows: Vec<EvidenceRow>,
}

/// A piece of evidence (V1).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct EvidenceRow {
    /// The SACM id of its `ArtifactReference`.
    pub id: String,
    /// Its GSN identifier (T1).
    pub identifier: String,
    /// Its name and statement as the diagram draws them (T2, T3).
    pub name: Option<String>,
    pub statement: Option<String>,
    /// The `lang` of each, which the Evidence tab's text takes (WCAG
    /// 3.1.2): the statement's of the value shown (LG5). Null when it has
    /// none, or no text.
    pub name_language: Option<String>,
    pub statement_language: Option<String>,
    /// It challenges something: counter evidence (EV2).
    pub counter: bool,
    /// The SACM id of the argument package that holds it.
    pub package: Option<String>,
    /// The nodes it supports (V2).
    pub supports: Vec<EvidenceTarget>,
    /// What it challenges, nodes or lines (V2).
    pub challenges: Vec<EvidenceTarget>,
    /// What it supports, and challenges, through an away solution's line,
    /// in another module (V32; modular plan MX20).
    pub away_supports: Vec<EvidenceAway>,
    pub away_challenges: Vec<EvidenceAway>,
    /// What its reference cites, in order (V3).
    pub cites: Vec<EvidenceCited>,
    /// What it cites in another document, as written; not resolved (V3).
    pub hrefs: Vec<String>,
    /// The location of each `Resource` it cites directly (V4).
    pub locations: Vec<EvidenceLocation>,
    /// Each `Artifact` it cites directly, once, in the order first cited,
    /// with its version and date (§12.7, W53).
    pub artifacts: Vec<EvidenceArtifact>,
}

/// A node of the diagram: its SACM id and GSN identifier.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct EvidenceNode {
    pub id: String,
    pub identifier: String,
}

/// What a piece of evidence supports or challenges through an away
/// solution's line (V32).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct EvidenceAway {
    pub target: EvidenceTarget,
    /// The SACM id of the away solution.
    pub away: String,
    /// The module identifier (MX5) of the module the away solution is in,
    /// not a SACM id.
    pub module: String,
}

/// What a piece of evidence supports or challenges.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum EvidenceTarget {
    /// A node: its SACM id and GSN identifier.
    Node { id: String, identifier: String },
    /// A line: the relationship's SACM id, and its first line, from a node
    /// to what its arrow points at, a node or, for a challenge of a line,
    /// that line.
    Line {
        relationship: String,
        from: EvidenceNode,
        to: Box<EvidenceTarget>,
    },
    /// A relationship the diagram draws no line of, or a chain of challenges
    /// that comes back on itself: its SACM id alone.
    Relationship { relationship: String },
}

/// An element a piece of evidence cites (V3).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct EvidenceCited {
    /// The SACM id, as the reference names it.
    pub id: String,
    /// Its SACM class (`Artifact`, `Resource`, `Term`…): the frontend words
    /// it. Null for an id of no element of the file.
    pub class: Option<String>,
    /// Its name, or a term's value when it has none.
    pub name: Option<String>,
    /// The `lang` of its name (LG6). Null when it has none, or `name` is a
    /// term's value, which is in no language.
    pub name_language: Option<String>,
}

/// Where a piece of evidence is: the location of a `Resource` it cites (V4).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct EvidenceLocation {
    /// The SACM id of the `Resource`.
    pub resource: String,
    /// The location in the interface language (T3).
    pub text: String,
    /// The location in each language (LG2): a location is a
    /// `MultiLangString` (SACM 2.3 §12.10), written as a statement is
    /// (W45, LG1).
    pub texts: LangText,
    /// The GSN identifiers of the other evidence citing the same `Resource`
    /// (EV8), the first twenty.
    pub shared_with: Vec<String>,
}

/// An `Artifact` a piece of evidence cites, with its name (§8.6), version
/// and date as written (§12.7, W53): SACM gives a date no form.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct EvidenceArtifact {
    /// The SACM id of the `Artifact`.
    pub artifact: String,
    /// Its name as T2 reads it; null when it has none or an empty one
    /// (W12).
    pub name: Option<String>,
    /// The `lang` of its name; null when it has none (LG8).
    pub name_language: Option<String>,
    pub version: Option<String>,
    pub date: Option<String>,
    /// The person or team responsible for it, and its approval status, as
    /// written (V38, #1416): null for none.
    pub owner: Option<String>,
    pub status: Option<String>,
    /// What the report examined, each at a version (V37, #1489).
    pub covers: Vec<CoveredInput>,
}

/// Something a report covers (V37): a component, a requirement or a set of
/// conditions it examined, at a version.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct CoveredInput {
    /// The SACM id of the input's `Artifact`.
    pub input: String,
    /// The key a file of changes names it by; null when it has none.
    pub key: Option<String>,
    /// Its name as T2 reads it, and the `lang` of it; null for none.
    pub name: Option<String>,
    pub name_language: Option<String>,
    /// The version the report examined, as written (§12.7).
    pub version: Option<String>,
}

/// The inputs the open file has (V37): what a report may be said to cover
/// without naming it anew (W106), in document order.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct CaseInputs {
    pub revision: u32,
    pub inputs: Vec<CaseInput>,
}

/// An input the file has, at each version of it (V37).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct CaseInput {
    pub key: String,
    /// Its name as T2 reads it, and the `lang` of it; null for none.
    pub name: Option<String>,
    pub name_language: Option<String>,
    /// Each version the file has of it, once, in document order.
    pub versions: Vec<String>,
}

/// What a piece of evidence may cite (W101, #1380): every `Artifact` and
/// `Resource` of the open file, those nothing cites included, in document
/// order. The frontend filters it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct CitableEvidence {
    pub revision: u32,
    /// The interface language its locations are read in.
    pub language: String,
    pub rows: Vec<CitableRow>,
}

/// An `Artifact` or a `Resource` a piece of evidence may cite (W101).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct CitableRow {
    /// Its SACM id.
    pub id: String,
    /// `Artifact` or `Resource`, as SACM 2.3 spells it.
    pub class: String,
    /// Its name as T2 reads it; null when it has none or an empty one
    /// (W12).
    pub name: Option<String>,
    /// The `lang` of its name; null when it has none (LG8).
    pub name_language: Option<String>,
    /// A `Resource`'s location in the interface language (V4); null for an
    /// `Artifact`, and for none.
    pub location: Option<String>,
    /// An `Artifact`'s version and date, as written (§12.7).
    pub version: Option<String>,
    pub date: Option<String>,
    /// An `Artifact`'s owner and approval status, as written (V38).
    pub owner: Option<String>,
    pub status: Option<String>,
    /// The evidence that cites it directly, in the diagram's order (EV8).
    pub cited_by: Vec<EvidenceNode>,
}

/// An attribute of the `Artifact` a piece of evidence cites that Element
/// Properties sets (W53; the name, #1362; the owner and the status, W112,
/// #1416).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub enum ArtifactField {
    Name,
    Version,
    Date,
    Owner,
    Status,
}

/// The CSE register (CA-2, CA-3 of `docs/roadmap/cse-assessment.md`): each
/// claim with the evidence that supports or challenges it, and the argument
/// the case gives for it, in the view's order. The frontend sorts it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct CseRegister {
    pub revision: u32,
    /// The interface language its texts are read in.
    pub language: String,
    /// The case has more than one module of its own (CA9), a confidence
    /// module (A11) not counted: the tab shows each claim's.
    pub modular: bool,
    pub rows: Vec<CseClaim>,
}

/// A claim: a node a pairing of evidence names (V5, V9), drawn as a Goal in
/// a well-formed case.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct CseClaim {
    /// The node and what it says (T1 to T3); for a row of a relationship,
    /// the relationship's SACM id as its id and its identifier.
    pub node: CseSide,
    /// The row is of a relationship, not a node: one counter evidence
    /// challenges that the diagram draws no line for, or that a chain of
    /// challenges coming back on itself leads to. Its pieces are kept.
    pub of_relationship: bool,
    /// It is defeated (DF3, DF7, DF10): drawn with GSN's cross.
    pub defeated: bool,
    /// The SACM id of the module that draws it, which choosing its row
    /// shows (CA-4); null for a node in no module.
    pub module: Option<String>,
    /// That module's identifier (MX5).
    pub module_name: Option<String>,
    /// Its evidence: the pieces that support it, then those that challenge
    /// it or one of its supports.
    pub evidence: Vec<CsePiece>,
    /// The Justifications in its context, then in its Strategies'.
    pub justifications: Vec<CseJustification>,
    /// The assurance claim points on its evidence's relationships, each once.
    pub acps: Vec<CseAcp>,
}

/// A piece of evidence of a claim: a pairing (V5), drawn as one line.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct CsePiece {
    /// The line it is drawn as, which choosing it selects, and the
    /// relationship that carries it.
    pub line: CseLine,
    /// The evidence: a node drawn as a Solution.
    pub evidence: CseSide,
    /// It challenges the claim, or one of its supports (CS2).
    pub counter: bool,
    /// The support it challenges, when that is not the claim itself.
    pub against: Option<CseAgainst>,
    /// The Strategy it supports its claim through (CS3).
    pub via: Option<EvidenceNode>,
    /// The Strategies above `via` it passes through, the uppermost first:
    /// empty but under a Strategy drawn beneath another.
    pub through: Vec<EvidenceNode>,
    /// The away solution it is cited through (modular plan MX20): its line
    /// is the one above, in the module that cites the evidence.
    pub away: Option<CseAway>,
    /// The SACM id of the argument package that holds the evidence.
    pub package: Option<String>,
    /// Its relationship is defeated (DF4, DF10): the diagram crosses its
    /// first line.
    pub defeated: bool,
    /// The locations of the resources it cites (V4), as the Evidence tab
    /// reads them.
    pub locations: Vec<String>,
}

/// A support of a claim that counter evidence challenges.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct CseAgainst {
    /// The SACM id of the relationship challenged.
    pub relationship: String,
    /// What it is by: the nodes its lines lead to, the Strategy left out.
    /// Empty for a relationship the diagram draws no line for.
    pub by: Vec<EvidenceNode>,
    /// The support is defeated (DF4, DF10): a challenge of it succeeded.
    pub defeated: bool,
    /// What is challenged is a context line (InContextOf), not a support.
    pub context: bool,
    /// What is challenged is itself a challenge: the piece counters it
    /// (GSN v3 §1:6.3.14), and so is neither for nor against the claim.
    pub challenge: bool,
}

/// A Justification in the context of a claim or of its Strategy (CA-3).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct CseJustification {
    pub node: CseSide,
    /// The claim or the Strategy whose context it is in.
    pub on: EvidenceNode,
}

/// The away solution a piece is cited through (MX20).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct CseAway {
    /// The SACM id of the away solution.
    pub id: String,
    /// The module identifier its compartment shows (MX5), not a SACM id, as
    /// `ElementAway::module`: of the package that holds the evidence, or of
    /// the interface it is cited through.
    pub module: String,
}

/// One edge of the diagram: a relationship's line from one end to the other.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct CseLine {
    pub relationship: String,
    pub from: String,
    pub to: String,
}

/// A node of the register, with what it says (T1 to T3).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct CseSide {
    pub id: String,
    pub identifier: String,
    pub name: Option<String>,
    pub statement: Option<String>,
    /// The `lang` of each (#1190). Null for one in no language.
    pub name_language: Option<String>,
    pub statement_language: Option<String>,
}

/// An assurance claim point on a relationship of a claim's evidence (E11,
/// CA-3): its confidence `Claim`, its label, and what it says.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct CseAcp {
    pub claim: String,
    pub label: String,
    /// The package of its confidence argument when it is another than the
    /// relationship's: what the ACP opens, as a click on it does.
    pub package: Option<String>,
    /// The SACM id of the relationship it is on.
    pub relationship: String,
    /// The claim's pieces of evidence on that relationship.
    pub on: Vec<EvidenceNode>,
    /// What its confidence `Claim` says, and the `lang` of each (#1190).
    pub name: Option<String>,
    pub statement: Option<String>,
    pub name_language: Option<String>,
    pub statement_language: Option<String>,
}
