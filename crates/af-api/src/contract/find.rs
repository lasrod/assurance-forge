//! What a search of the case finds (#1918; `docs/roadmap/find.md`).

use crate::contract::details::NodeKind;
use serde::Serialize;
#[cfg(feature = "typescript")]
use ts_rs::TS;

/// The answer to a search: what was found, why, and what was not looked
/// through, so that nothing found is never shown as nothing there (FN13).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct Found {
    /// The document's revision.
    pub revision: u32,
    /// More was typed than a search may have, and nothing was looked for.
    pub too_long: bool,
    /// How many characters it may have.
    pub longest: u32,
    /// The groups that hold something, the most certain first (FN3).
    pub groups: Vec<FindGroup>,
    /// The words typed that no element has.
    pub nowhere: Vec<String>,
    /// How many elements were looked through, and which texts of each: none when
    /// too much was typed.
    pub elements: u32,
    pub searched: Vec<FindField>,
    pub not_searched: Vec<FindNotSearched>,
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

/// Why the results of a group are in it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub enum FindGroupKind {
    /// The element whose identifier was typed.
    Identifier,
    /// What cites the document typed, apart from what mentions it.
    Cites,
    /// Every word typed.
    AllWords,
    /// At least one of the words, and not all (FN5).
    SomeWords,
}

/// An element found.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct FindHit {
    /// The SACM id.
    pub id: String,
    pub kind: NodeKind,
    /// As the diagram of the whole case shows it.
    pub identifier: String,
    pub name: Option<String>,
    pub name_language: Option<String>,
    /// The module that holds it.
    pub module: Option<FindNode>,
    /// What it stands under: what it supports, is in the context of or
    /// challenges. The first few, and how many more there are.
    pub parents: Vec<FindNode>,
    pub more_parents: u32,
    /// The text that shows best why it was found; `None` when it has none.
    pub excerpt: Option<FindExcerpt>,
    /// Of `someWords`, the words it does not have, as typed.
    pub lacks: Vec<String>,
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
    Glossary,
    /// The names and descriptions of modules.
    Modules,
    /// The descriptions of lines, and assurance claim points.
    Relationships,
    /// Findings and proposals.
    Review,
    Problems,
    PatternPackages,
    /// The elements the file holds and the diagram does not draw.
    NotDrawn,
}
