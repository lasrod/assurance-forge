//! Patterns as an agent reads them: those of the library, and the form of one.

use crate::answers::Of;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// What a pattern file says of itself (TP3, TP4): its texts are the file's,
/// data. Each is absent where the file has none.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct PatternSummary {
    /// The name of its root package: the pattern's name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Its identifier, as a pattern catalogue knows it (GSN v3 1:3.4.1):
    /// the tagged value `assuranceForge.pattern.identifier`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub identifier: Option<String>,
    /// Its version, the author's text: `assuranceForge.pattern.version`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    /// The other topics of its description (GSN v3 1:3.4; R33), in GSN's
    /// order, each in the language the overview is read in: only those it
    /// has. Set by `propose` with `setPatternText`, and an element's own
    /// participant text with `setText` and the field `Participant`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub description: Vec<PatternText>,
    /// Its parameters (TP5): each token in curly brackets its nodes'
    /// names, statements and labels use, in the order first used, declared
    /// or not, then each declared parameter no text uses. Declared with
    /// `propose` and `declareParameter`; a definition set with `setTermText`
    /// (field `Definition`) on its `term`, and one no text uses removed with
    /// `removeTerm`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub parameters: Vec<PatternParameter>,
}

/// A parameter of a pattern, or a token its texts use that no parameter
/// declares yet (TP5): the file's texts, data.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct PatternParameter {
    /// The token, braces and all, such as `{command}`.
    pub token: String,
    /// The SACM id of the abstract term that declares it. Absent when none
    /// does: the problem list then has AF-GSN-027.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub term: Option<String>,
    /// What it means: its term's definition. Absent when it has none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub definition: Option<String>,
    /// The SACM ids of the nodes whose texts use it. Empty for a parameter
    /// no text uses: the problem list then has AF-GSN-028.
    #[serde(default)]
    pub nodes: Vec<String>,
}

/// One topic of a pattern's description and its text, the file's: data.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct PatternText {
    pub topic: af_session::PatternTopic,
    /// The topic's text, in the language read.
    pub text: String,
}

/// A pattern an agent may use, as `patterns` lists it (TP15): its texts are
/// the file's, data.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct PatternListed {
    /// For a pattern used in the case before: the SACM id of its copy, the
    /// pattern package, which `pattern` and `usePattern` name as `copy`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub copy: Option<String>,
    /// For a pattern file in an allowed folder: its path, which `pattern`
    /// takes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    /// For a pattern of the application's library: its key, which `pattern`
    /// takes as `library`, such as `shipped/argument-over-each-item.sacm`
    /// (TP15, #900). Never a path: the application names no folder.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub library: Option<String>,
    /// For a pattern of the library: where it comes from, `shipped` (with
    /// the application), `folder` (one the user added, desktop) or `picked`
    /// (files the user added, browser).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    /// The name of its root package: the pattern's name. Absent when it
    /// has none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Its identifier, as a pattern catalogue knows it: the tagged value
    /// `assuranceForge.pattern.identifier`. Absent when it has none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub identifier: Option<String>,
    /// Its version, the author's text: `assuranceForge.pattern.version`.
    /// Absent when it has none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    /// What it is for (GSN v3 1:3.4.2), in the language read.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub intent: Option<String>,
}

/// `patterns`: the patterns an agent may use with `usePattern` (TP15).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Patterns {
    /// The case the copies are of; absent when no case is open.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub of: Option<Of>,
    /// The patterns used in the case open, each by its copy.
    pub in_case: Vec<PatternListed>,
    /// The patterns of the library the application shows (its Patterns
    /// tab), each by its key, when af-mcp reaches the application over the
    /// desktop or the web link (TP15, #900). Absent on a file, when the
    /// user has not shared their library with the client (AF-MCP-026), and
    /// when it is empty.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub library: Vec<PatternListed>,
    /// The pattern files in the folders this server was allowed, by path.
    pub files: Vec<PatternListed>,
    /// The folders hold more case files than were looked at (as `cases`
    /// says `more`): a pattern among them is not listed.
    pub more: bool,
}

/// A parameter a use asks a value for (TP11): its token and what it means.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct FormParameter {
    /// The token, braces and all, such as `{command}`: a value's `token`.
    pub token: String,
    /// What it means: its term's definition, in the language read. Absent
    /// when it has none, or no term declares it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub definition: Option<String>,
}

/// A ball a use answers (TP11; T7): by `element`, a ball's answer in
/// `usePattern`'s `balls`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct FormBall {
    /// The SACM id of the pattern's element below the ball: the answer's
    /// `element`.
    pub element: String,
    /// Its GSN identifier in the pattern.
    pub identifier: String,
    /// `many` (a solid ball: answered `{"ball": "many", "instances": [...]}`,
    /// one entry per instance, each the values of `columns`) or `optional`
    /// (a hollow ball: `{"ball": "optional", "included": true|false}`).
    pub kind: String,
    /// The statement of the element below the ball, in the language read.
    /// Absent when it has none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub statement: Option<String>,
    /// A solid ball's label: what the count must satisfy, which the tool
    /// does not check.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// A solid ball's parameters that vary per instance: each instance's
    /// values give these tokens.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub columns: Vec<FormParameter>,
    /// The element of the innermost ball whose branch holds this one (T7),
    /// or of the choice one of whose alternatives' branches holds it, with
    /// `alternative` (T9): it is answered once per instance of each solid
    /// ball around it, each answer naming the instance by `within`, the
    /// index of its row in each solid ball's answer around it, outermost
    /// first; and only where each hollow ball around it is included and
    /// each alternative around it chosen. Absent for a ball nothing holds,
    /// answered once with no `within`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub within: Option<String>,
    /// When `within` is a choice: the alternative whose branch holds it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alternative: Option<String>,
    /// A ball on the line into a choice (GSN v3 2:8.1.6: for each of n
    /// items, choose m of the alternatives): the GSN identifier of the Goal
    /// above the choice, which names it. `element` is then the choice's,
    /// `identifier` empty and `statement` the choice's label; the choice is
    /// answered once per instance of a solid ball, its `within` naming this
    /// ball, and only where a hollow one is included. Absent for a ball on
    /// any other line.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub choice: Option<String>,
}

/// A choice a use answers (T9): by `element`, a choice's answer in
/// `usePattern`'s `choices`, `{"element": ..., "chosen": [...]}`, `chosen`
/// the `element`s of the alternatives the instance keeps, and `within` as a
/// ball's answer has it. The use builds the alternatives chosen and no
/// choice.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct FormChoice {
    /// The SACM id of the pattern's choice: the answer's `element`.
    pub element: String,
    /// The GSN identifier of the Goal above the choice.
    pub goal: String,
    /// Its label, such as "1 of 3", in the language read. Absent when it
    /// has none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// How many to choose, exactly: `m` of a label "m of n". Absent for any
    /// other label or none: one at least, up to all (AF-EDIT-115 otherwise).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bound: Option<u32>,
    pub alternatives: Vec<FormAlternative>,
    /// As a ball's `within` and `alternative`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub within: Option<String>,
    /// When `within` is a choice: the alternative whose branch holds this
    /// choice.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alternative: Option<String>,
}

/// An alternative of a choice (T9): a Goal of the pattern.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct FormAlternative {
    /// Its SACM id: what a choice's answer gives in `chosen`.
    pub element: String,
    /// Its GSN identifier in the pattern.
    pub identifier: String,
    /// Its statement, in the language read. Absent when it has none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub statement: Option<String>,
}

/// `pattern`: what a use of one pattern asks (TP11), in the pattern's
/// order from its top, and what its file says of itself; for a file, its
/// text, which `usePattern` carries as `pattern`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct PatternRead {
    /// For a copy: the case it is in.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub of: Option<Of>,
    /// For a copy: the SACM id of its pattern package, as asked.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub copy: Option<String>,
    /// For a pattern file: its path, as asked.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    /// For a pattern of the application's library: its key.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub library: Option<String>,
    pub pattern: PatternSummary,
    /// The SACM id of the pattern's top Goal: what the Goal a use is made
    /// on stands for.
    pub top: String,
    /// The top Goal's statement, tokens and all, in the language read: what
    /// the Goal a use is made on takes with `takeStatement`. Absent when it
    /// has none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub top_statement: Option<String>,
    /// The parameters asked once: `usePattern`'s `values`.
    pub values: Vec<FormParameter>,
    /// The balls: `usePattern`'s `balls`.
    pub balls: Vec<FormBall>,
    /// The choices: `usePattern`'s `choices` (T9). Absent for a pattern
    /// with none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub choices: Vec<FormChoice>,
    /// For a file or a pattern of the library: its whole text,
    /// `usePattern`'s `pattern`. A copy is named by `copy` instead.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
}
