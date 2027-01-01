//! The review's proposals, and what each would change.

use crate::contract::choices::{ElementKind, TextField};
use crate::contract::diagram::MultiplicityKind;
use crate::contract::patterns::{PatternTopic, PatternValue};
use crate::contract::problems::ProblemElement;
use crate::contract::registers::ArtifactField;
use serde::Serialize;
#[cfg(feature = "typescript")]
use ts_rs::TS;

/// A proposal (PP1).
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct ReviewProposal {
    /// `P1`, `P2`, …: never given twice in a review.
    pub id: String,
    /// The findings it answers: none, one or several (#1929).
    pub answers: Vec<String>,
    /// Its commands, in order, for the interface to say in words (PP10).
    pub changes: Vec<ProposalChange>,
    pub by: Option<String>,
    /// The MCP client that made it, if an agent did (MF8).
    pub client: Option<String>,
    /// Milliseconds since 1970, by the frontend's clock.
    pub made_at: f64,
    pub edited_at: Option<f64>,
    pub status: ProposalStatus,
    /// Decided, and can be opened again (#1655): rejected, or accepted and
    /// its change undone.
    pub reopens: bool,
    /// Against the case as it is (PP2), whatever its status; while it is
    /// `checking`, as it was last judged.
    pub state: ProposalState,
    /// Open and waiting to be made again on the case as it is, after a
    /// change of it (RS6): its state and why it is stale are as last
    /// judged until it is.
    pub checking: bool,
    /// Why the case's last change left it stale, when it did (AU2): a code
    /// and its arguments, which the interface says in words.
    pub held: Option<ProposalHeld>,
    /// The elements it created that have another id or identifier now than
    /// when it was filed (AU3).
    pub renamed: Vec<ProposalRenamed>,
    /// The proposal it is built on (AU4): it runs on the case as that one
    /// leaves it, and is accepted with it or after it.
    pub after: Option<String>,
    /// Undecided and built on none, with others built on it in a line: it
    /// and those, in order, as **Accept P3 and the n after it** accepts
    /// them (AU4). Empty otherwise.
    pub chain: Vec<String>,
    /// The undecided proposals built on it, and on them, in the order they
    /// were made: what rejecting it leaves stale (AU4).
    pub built_on_it: Vec<String>,
    /// A new pattern proposed (TP18 b; pattern templates plan, T8): what its
    /// file says of itself. It has no changes, is never stale and is not
    /// shown on the case: accepted (`Core::accept_pattern_proposal`), it is
    /// opened as a new pattern (`Core::open_proposed_pattern`). Null for a
    /// proposal of changes.
    pub pattern: Option<ProposedPattern>,
    /// Why it is proposed, as whoever proposed it wrote it (AU8): an
    /// agent with `propose`, a person with `Core::set_proposal_why`.
    pub why: Option<String>,
}

/// A new pattern proposed, as its file says of itself (TP18 b).
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct ProposedPattern {
    pub name: Option<String>,
    pub identifier: Option<String>,
    pub version: Option<String>,
    /// In the interface language, as a statement is.
    pub intent: Option<String>,
    /// The `lang` of the name and of the intent, which the Review tab's
    /// text takes (WCAG 3.1.2, #1190). Null for one in no language.
    pub name_language: Option<String>,
    pub intent_language: Option<String>,
}

/// Why a proposal is stale (AU2): `AF-REVIEW-014` (a command refused, by
/// its place, and the rules' code), `AF-REVIEW-017` (it changes nothing on
/// the case now), `AF-REVIEW-030` (the case touched an element it touches:
/// the element's id and, for a node, its identifier) or `AF-REVIEW-031` (a
/// command does what it did not: its place, and the element it now reaches
/// with its identifier, if one). The proposal's id comes first.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct ProposalHeld {
    pub code: String,
    pub arguments: Vec<String>,
}

/// An element a proposal created, by its id and, for a node, identifier
/// when filed and now (AU3).
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct ProposalRenamed {
    pub was: String,
    pub is: String,
    pub was_identifier: Option<String>,
    pub is_identifier: Option<String>,
}

/// One command of a proposal (PP10).
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct ProposalChange {
    /// The command, as the session names it: `add`, `setText`, `remove`,
    /// `move`, `challenge`, `addTerm` and the others of W1 to W46.
    pub command: String,
    /// The kind of node an add or a challenge makes.
    pub kind: Option<ElementKind>,
    /// The text a `setText` sets.
    pub field: Option<TextField>,
    /// The topic of the pattern's description a `setPatternText` sets
    /// (W77).
    pub pattern_topic: Option<PatternTopic>,
    /// What a `setEvidenceArtifact` sets: the name, the version, the date
    /// (W53), the owner or the status (W112).
    pub artifact_field: Option<ArtifactField>,
    /// The ball a `setMultiplicity` sets; null for one it removes (W55).
    pub multiplicity: Option<MultiplicityKind>,
    /// An `addAway` joins its away goal as context, not by support
    /// (W60; GSN v3 §1:4.3.8). False for every other change.
    pub as_context: bool,
    /// A `setPackageDescription` sets the case's own description (W102),
    /// as the case the proposal runs on holds it; false for a module or a
    /// contract module, one an earlier change makes included, and for
    /// every other change.
    pub the_case: bool,
    /// The words it writes, for the change in words to quote, in the order
    /// of the command's fields: a node's or a term's text set, a term's name
    /// and text, a category's name, a location of evidence, the name of the
    /// package a confidence argument goes into, a module's name. Empty for a
    /// change that writes none. A `usePattern`'s are its pattern's name,
    /// identifier and version, a `removePattern`'s its copy's name and
    /// version, each empty where there is none: they name the pattern in
    /// the words and are not quoted; a `tagUntagged`'s its language tag,
    /// which the words name (#1195); a `setDescriptionText`'s its text
    /// then its place, and a `removeDescription`'s its place, as a number
    /// (#1364).
    pub texts: Vec<String>,
    /// The `lang` of each of `texts`, in the same order, which the words
    /// that quote it give it (WCAG 3.1.2, #1190): the language the command
    /// writes it in, a name renamed in the language the rename leaves it
    /// in. Null for a text in no language: an identifier, a version, a
    /// date, a term's text, or a module's name added, which is written
    /// untagged. A `removeDescription`'s place has that of `replaced`.
    pub text_languages: Vec<Option<String>>,
    /// The text a line's description (W109), or a node's further one a
    /// `setDescriptionText` names by its place (#1750), held in the
    /// language it is set in, which the change replaces or, with an empty
    /// text, removes; and that of the description a `removeDescription`
    /// removes, as read in the interface's language: no diagram shows it.
    /// Null where it held none, or where what the proposal was made on is
    /// not known, and for every other change.
    pub replaced: Option<String>,
    /// The nodes, lines, terms and other elements it names, in the order of
    /// its fields: with an identifier and kind where the case, or the
    /// proposal open, draws one as a node. An add names its parent alone
    /// (none at the top level), not the package it goes into; a
    /// `usePattern` the Goal it is used on alone, as an add does.
    pub elements: Vec<ProblemElement>,
    /// The elements it created, by SACM id: a later change that names one
    /// names what the proposal adds, which the case does not draw.
    pub created: Vec<String>,
    /// What a `usePattern` writes into the case as its answers, for the
    /// change in words to quote: the value of each parameter asked once,
    /// as the command gives them. Empty for every other change.
    pub pattern_values: Vec<PatternValue>,
    /// The instances of a `usePattern`'s solid balls, ball by ball, each
    /// the values of its parameters, as the command gives them. Empty for
    /// every other change.
    pub pattern_instances: Vec<Vec<PatternValue>>,
}

/// Open, accepted or rejected (PP1).
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(tag = "status", rename_all = "camelCase")]
pub enum ProposalStatus {
    Open,
    /// The accept made the case's `revision`: null for a proposal read
    /// from a review report, whose revision was its session's.
    #[serde(rename_all = "camelCase")]
    Accepted {
        at: f64,
        by: Option<String>,
        revision: Option<u32>,
    },
    #[serde(rename_all = "camelCase")]
    Rejected {
        at: f64,
        by: Option<String>,
        note: Option<String>,
    },
}

/// Whether the case is the one a proposal was made against (PP2).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub enum ProposalState {
    Current,
    Stale,
}

/// The proposal open, and what it changes against the case (PP4).
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct Proposing {
    pub revision: u32,
    pub id: String,
    /// The findings it answers.
    pub answers: Vec<String>,
    /// How many commands it holds.
    pub commands: u32,
    /// The nodes (by SACM id) and lines (by relationship id) it adds, and
    /// those it changes, as the diagram shown draws them.
    pub added: Vec<String>,
    pub changed: Vec<String>,
    /// The nodes it removes, as the case draws them.
    pub removed: Vec<ProblemElement>,
    /// The relationships it gives other premises that keep their
    /// description, written for the premises they had (#945): by the
    /// identifier of the node each is to, each once, as a removal's
    /// `described`. What an agent's `propose` lists as AF-REVIEW-042
    /// (`af_review::kept_descriptions`, #936).
    pub described: Vec<String>,
    /// Built on others (AU4): what they change, shown as theirs. Its own
    /// changes above are against what they leave.
    pub after: Option<ProposingAfter>,
}

/// What the proposals a proposal open is built on change (AU4), shown as
/// theirs.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct ProposingAfter {
    /// The proposals, from the one built on none to the one it is built on.
    pub ids: Vec<String>,
    pub added: Vec<String>,
    pub changed: Vec<String>,
    pub removed: Vec<ProblemElement>,
}
