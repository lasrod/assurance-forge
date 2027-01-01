//! What a search of the case finds (#1918; `docs/architecture/find.md`).

use crate::contract::details::NodeKind;
use crate::contract::problems::ProblemSeverity;
use serde::{Deserialize, Serialize};
#[cfg(feature = "typescript")]
use ts_rs::TS;

/// What a result must be (FN10): of each list with something in it, one of what
/// is in it. Nothing in any of them leaves everything.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase", default)]
pub struct FindFilters {
    pub kinds: Vec<FindKind>,
    pub states: Vec<FindState>,
    /// Modules, by SACM id: held in one, or in one within it.
    pub modules: Vec<String>,
    /// Languages, by a tag. The words are then looked for in texts of these,
    /// and in what is in no language, such as an identifier.
    pub languages: Vec<String>,
    /// Elements, by SACM id: it stands below one, to the end of the argument,
    /// through away elements into other modules.
    pub under: Vec<String>,
}

/// What a result is: an element of a kind, or something else of the case.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(untagged)]
pub enum FindKind {
    Element(NodeKind),
    Item(FindItemKind),
}

/// What a result is that is no element: none is called as a [`NodeKind`] is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub enum FindItemKind {
    Term,
    /// A module or a contract module.
    CaseModule,
    /// A line, by its relationship.
    Line,
    /// An assurance claim point, by the relationship it is on.
    ClaimPoint,
    PatternPackage,
    Finding,
    Proposal,
    /// A problem, by its place in the list handed in.
    Problem,
}

/// The problem list in words, which the interface has and the core has not:
/// handed in for a search to look through (`Core::find_in_problems`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct FindProblems {
    /// The document's revision the list is of: of another, it is not looked
    /// through.
    pub revision: u32,
    pub problems: Vec<FindProblem>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct FindProblem {
    /// Its place in the problem list, which its result gives as its id.
    pub place: u32,
    pub code: String,
    pub severity: ProblemSeverity,
    pub text: String,
    /// The SACM ids of the elements it is about.
    pub elements: Vec<String>,
}

/// A state of an element that GSN draws a mark for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub enum FindState {
    Undeveloped,
    SupportedByContract,
    Uninstantiated,
    Defeated,
}

/// The values of each list of [`FindFilters`], each with how many results it
/// would give alone in its list, with the words and the other lists as they are.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct FindLists {
    /// The kinds and states the case has.
    pub kinds: Vec<FindKindOffered>,
    pub states: Vec<FindStateOffered>,
    /// Every module of the case, each after the one that holds it.
    pub modules: Vec<FindModuleOffered>,
    /// The languages of its texts, by their first tag. One alone is no choice.
    pub languages: Vec<FindLanguageOffered>,
    /// The element asked for, then those chosen that the case still has.
    pub under: Vec<FindUnderOffered>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct FindKindOffered {
    pub kind: FindKind,
    pub count: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct FindStateOffered {
    pub state: FindState,
    pub count: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct FindModuleOffered {
    pub module: FindNode,
    /// The SACM id of the module that holds it.
    pub holder: Option<String>,
    pub count: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct FindLanguageOffered {
    pub language: String,
    pub count: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct FindUnderOffered {
    pub element: FindNode,
    pub count: u32,
}

/// The answer to a search: what was found, why, and what was not looked
/// through, so that nothing found is never shown as nothing there (FN13).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct Found {
    /// The document's revision, and the review's.
    pub revision: u32,
    pub review_revision: u32,
    /// More was typed than a search may have, and nothing was looked for.
    pub too_long: bool,
    /// How many characters it may have.
    pub longest: u32,
    /// The groups that hold something, the most certain first (FN3).
    pub groups: Vec<FindGroup>,
    /// The words typed that nothing looked through has, whatever the filters allow.
    pub nowhere: Vec<String>,
    /// How many there would be in each group without the filters: none with no
    /// word typed.
    pub unfiltered: Vec<FindGroupCount>,
    pub lists: FindLists,
    /// The modules and elements the filters name that the case has no more, by
    /// SACM id. Such a filter allows nothing.
    pub gone: Vec<String>,
    /// All that a diagram draws of what was found, however many the groups
    /// hold, to mark it there (FN14).
    pub drawn: FindDrawn,
    /// What was looked through, and how many of each: nothing when too much was
    /// typed.
    pub looked: Vec<FindLooked>,
    pub not_searched: Vec<FindNotSearched>,
}

/// What a diagram draws of what was found, by SACM id: elements, modules,
/// relationships, and the claims that describe an assurance claim point.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct FindDrawn {
    /// With all that was looked for.
    pub whole: Vec<String>,
    /// With some of the words alone, or with one only spelled nearly so.
    pub part: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct FindGroup {
    pub kind: FindGroupKind,
    /// How many there are, however many `hits` holds.
    pub count: u32,
    /// The first of them, as many as were asked for.
    pub hits: Vec<FindHit>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct FindGroupCount {
    pub kind: FindGroupKind,
    pub count: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct FindLooked {
    pub what: FindThings,
    pub count: u32,
}

/// The things a search looks through.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub enum FindThings {
    Elements,
    Terms,
    Modules,
    /// The lines that have a description or are defeated.
    Lines,
    ClaimPoints,
    /// The patterns the case holds, and what they hold.
    Patterns,
    Findings,
    Proposals,
    Problems,
}

/// Why the results of a group are in it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub enum FindGroupKind {
    /// What has the identifier, or is called the name, that was typed.
    Identifier,
    /// What cites the document typed, apart from what mentions it.
    Cites,
    /// Every word typed.
    AllWords,
    /// At least one of the words, and not all (FN5).
    SomeWords,
    /// None of the words, but one spelled nearly as a word nothing has (FN8).
    Similar,
    /// What a pattern the case holds has: no part of its argument.
    Patterns,
    /// All the filters allow, with no word typed.
    Filtered,
}

/// Something found.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct FindHit {
    /// What it is opened by, with its kind: a SACM id, the id of a finding or
    /// a proposal, or a problem's place.
    pub id: String,
    pub kind: FindKind,
    /// As the diagram of the whole case shows it; what it is called for a term,
    /// a module or a pattern, and a problem's code.
    pub identifier: String,
    pub name: Option<String>,
    pub name_language: Option<String>,
    /// The module that holds it.
    pub module: Option<FindNode>,
    /// The pattern that holds it, or that it is, by its package.
    pub pattern: Option<FindNode>,
    /// The elements it is about, for what is no element: a line's ends.
    pub on: Vec<FindNode>,
    /// The glossary a term is in, by its name.
    pub within: Option<String>,
    /// Of an assurance claim point, where it is.
    pub point: Option<FindPoint>,
    /// How a finding, a proposal or a problem stands, or that the case has it
    /// as defeated.
    pub standing: Option<FindStanding>,
    /// All the case has it as, which an agent is told: it does not see the
    /// marks on the diagram.
    #[serde(skip)]
    #[cfg_attr(feature = "typescript", ts(skip))]
    pub states: Vec<FindState>,
    /// What it stands under: what it supports, is in the context of or
    /// challenges. The first few, and how many more there are.
    pub parents: Vec<FindNode>,
    pub more_parents: u32,
    /// The text that shows best why it was found; `None` when it has none.
    pub excerpt: Option<FindExcerpt>,
    /// Of `someWords`, the words it does not have, as typed; of `similar`,
    /// those it has nothing like either.
    pub lacks: Vec<String>,
    /// What it has in place of words typed.
    pub through: Vec<FindThrough>,
    /// Of an element, the ways it is connected, in the order they are offered,
    /// each with to how many (`Core::connections`).
    pub connected: Vec<FindConnected>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct FindConnected {
    pub relation: FindRelation,
    pub count: u32,
}

/// How an element is connected to another, seen from the first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub enum FindRelation {
    /// By a challenge of it, or of a line that leaves it.
    ChallengedBy,
    Challenges,
    Supports,
    SupportedBy,
    Context,
    InContextOf,
    /// A document; of an away element, the element it repeats, and of a module
    /// or contract reference, the module.
    Cites,
    CitedBy,
    /// Another element that cites a document it cites.
    SameDocument,
}

/// What an element is connected to in one way.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct FindConnections {
    pub relation: FindRelation,
    pub to: Vec<FindConnection>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct FindConnection {
    pub to: FindConnectedTo,
    /// Of a challenge of a line, the end of the line that is not the
    /// element's own, by its identifier.
    pub line: Option<String>,
    pub is_defeated: bool,
    /// The line between them is, by which it is then connected no longer.
    pub is_line_defeated: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(
    tag = "type",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum FindConnectedTo {
    Element {
        id: String,
        kind: FindKind,
        identifier: String,
        name: Option<String>,
        name_language: Option<String>,
        /// Of one with no name, what it states.
        statement: Option<String>,
        statement_language: Option<String>,
        module: Option<FindNode>,
        /// The pattern package that holds it, by its SACM id.
        pattern: Option<String>,
    },
    Module {
        id: String,
        identifier: String,
    },
    /// By its name, in `language`: null where the case gives it none.
    Document {
        name: Option<String>,
        language: Option<String>,
        version: Option<String>,
        date: Option<String>,
    },
    /// The address of what is cited, of which the case says no more.
    Location {
        address: String,
    },
}

/// What stands for a word typed, or for several where the glossary joins them.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct FindThrough {
    pub how: FindHow,
    pub typed: String,
    pub found: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub enum FindHow {
    /// Another form of the word: "sensor" for "sensors".
    Form,
    /// A term's name for its text, or its text for its name (FN9).
    Glossary,
    /// Spelled nearly the same (FN8).
    Similar,
}

/// Where an assurance claim point is.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct FindPoint {
    /// The relationship it is on, whose ends are the hit's `on`.
    pub line: String,
    /// Its claim is a text of its own, which no diagram draws.
    pub is_description: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub enum FindStanding {
    Open,
    Resolved,
    Withdrawn,
    /// An open proposal the case has changed under.
    Stale,
    Accepted,
    Rejected,
    Defeated,
    Error,
    Warning,
    Info,
}

/// An element or a module that a result names.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct FindNode {
    /// The SACM id.
    pub id: String,
    pub identifier: String,
}

/// A text, or the part of it around what was found.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct FindExcerpt {
    pub field: FindField,
    /// The text's `lang`, or `None` when it has none. A term's may be `""`,
    /// one that says it has none.
    pub language: Option<String>,
    /// Text was left out before it, and after it.
    pub starts_late: bool,
    pub ends_early: bool,
    pub pieces: Vec<FindPiece>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct FindPiece {
    pub text: String,
    /// It is what was looked for.
    pub found: bool,
    /// What it is of a document cited, for the interface to say.
    pub part: Option<FindPart>,
}

/// A part of what is said of a document cited.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub enum FindPart {
    Version,
    Date,
}

/// Which text of an element.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub enum FindField {
    Identifier,
    Name,
    Statement,
    /// A description after the first, which the diagram does not draw.
    Description,
    /// What it cites: a document's name, version, date, owner and status as
    /// one text, or its description.
    Cited,
    /// Where what it cites is.
    Location,
}

/// What a search does not look through.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub enum FindNotSearched {
    /// What the files the case links to hold. Of an element of one that the
    /// case shows, only the text shown is looked through.
    LinkedContents,
    /// The documents and locations no element cites.
    Uncited,
    /// What a review marked and assessed, beside its findings and proposals.
    Assessments,
    /// The problem list, not handed in yet as it is now.
    Problems,
    /// The elements the file holds and the diagram does not draw.
    NotDrawn,
    /// The name and the description of the case itself.
    TheCase,
}
