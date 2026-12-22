//! The glossary, and where its terms are used.

use crate::contract::languages::LangText;
use serde::{Deserialize, Serialize};
#[cfg(feature = "typescript")]
use ts_rs::TS;

/// The case's glossary at `revision` (L1, L2 of the terminology plan):
/// every terminology package in document order, each with its terms.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct Glossary {
    pub revision: u32,
    /// The interface language its definitions are in: a change of language
    /// changes them, though not the revision.
    pub language: String,
    pub packages: Vec<GlossaryPackage>,
}

/// A terminology package and its terms and categories.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct GlossaryPackage {
    /// The SACM id.
    pub id: String,
    /// Its name; null when it has none.
    pub name: Option<String>,
    /// The `lang` of its name (LG6), which the Glossary tab's text takes
    /// (WCAG 3.1.2). Null when it has none, or no name.
    pub name_language: Option<String>,
    /// Whether terms and categories can be added to it: a
    /// `TerminologyPackage`, not an interface or a binding.
    pub addable: bool,
    pub terms: Vec<GlossaryTerm>,
    pub categories: Vec<GlossaryCategory>,
}

/// A category of a package.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct GlossaryCategory {
    /// The SACM id.
    pub id: String,
    /// Its name; null when it has none.
    pub name: Option<String>,
    /// The `lang` of its name (LG6); null when it has none, or no name.
    pub name_language: Option<String>,
    /// How many terms and categories name it.
    pub uses: u32,
}

/// A category a term names.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct GlossaryCategoryName {
    /// The SACM id.
    pub id: String,
    /// Its name, or its SACM id when it has none.
    pub name: String,
}

/// A text of a term that the Glossary tab changes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub enum TermField {
    Name,
    /// What is found in statements: SACM's `value`.
    Text,
    /// The description, in the interface language.
    Definition,
    /// A `Term`'s `externalReference`; empty removes it.
    Source,
}

/// What refers to a term or a category, at `revision` (L9): while anything
/// does, it is not removed.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct GlossaryUses {
    pub revision: u32,
    /// The SACM id of the term or category.
    pub element: String,
    /// In document order, each once.
    pub uses: Vec<GlossaryUse>,
}

/// What a use is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub enum GlossaryUseKind {
    /// A node the case draws: `label` is its identifier.
    Node,
    /// A term: `label` is its name, or its text when it has none.
    Term,
    /// A category: `label` is its name, or its SACM id.
    Category,
    /// Another element: `label` is its SACM id.
    Other,
}

/// One element that refers to a term or a category, or to what it holds.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct GlossaryUse {
    /// The SACM id.
    pub element: String,
    pub kind: GlossaryUseKind,
    pub label: String,
    /// Whether its description holds the reference: a statement (or a
    /// definition) that is, or names, the term.
    pub in_text: bool,
}

/// Whether a term is a SACM `Term` or an `Expression`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub enum TermKind {
    Term,
    Expression,
}

/// A term as the glossary shows it (L2).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct GlossaryTerm {
    /// The SACM id.
    pub id: String,
    pub kind: TermKind,
    /// Its name; null when it has none, as many expressions.
    pub name: Option<String>,
    /// Its text: what is found in statements.
    pub value: String,
    /// Its definition, its description in the interface language; null when
    /// it has none.
    pub definition: Option<String>,
    /// Its definition in each language (LG2); empty when none.
    pub definition_texts: LangText,
    /// The `lang` of its name (LG6); null when it has none, or no name.
    pub name_language: Option<String>,
    /// Its categories, in the order it names them.
    pub categories: Vec<GlossaryCategoryName>,
    /// Its source, a `Term`'s `externalReference`; null when it has none.
    pub source: Option<String>,
    /// A pattern's parameter (TP5; R34): in a pattern file, an abstract
    /// `Term` whose text is one token in curly brackets, such as
    /// `{command}`. Never in a case, where a token is plain text.
    pub parameter: bool,
}

/// Where the statements of the whole case's nodes, and of the ACP
/// descriptions, use terms, at `revision` (L3, L4): only those whose
/// statement uses one. A package's diagram draws some of them.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct TermUses {
    pub revision: u32,
    /// The interface language the statements are read in: a change of
    /// language changes them, and so every offset, though not the revision.
    pub language: String,
    pub nodes: Vec<NodeTermUses>,
}

/// The terms one node's statement uses, in text order.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct NodeTermUses {
    /// The node's SACM id.
    pub node: String,
    pub uses: Vec<TermUse>,
}

/// One use of a term in a statement: the term's SACM id, and where in the
/// statement as `ElementDetails` gives it, in UTF-16 code units, as a
/// JavaScript string counts them (`start` inclusive, `end` exclusive).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct TermUse {
    pub term: String,
    pub start: u32,
    pub end: u32,
}
