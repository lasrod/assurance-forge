//! A pattern as the interface reads it: what it says of itself, its form, and
//! a use of it.

use crate::contract::diagram::{Diagram, MultiplicityKind};
use crate::contract::languages::LangText;
use crate::contract::opening::DiagnosticCounts;
use crate::contract::problems::Problem;
use serde::{Deserialize, Serialize};
#[cfg(feature = "typescript")]
use ts_rs::TS;

/// A pattern file (TP2 to TP4 of the pattern templates plan): its name, the
/// name of its root package, and its identifier and version, the tagged
/// values `assuranceForge.pattern.identifier` and `.version`; and the other
/// topics of its description (GSN v3 §1:3.4; R33), the intent its root
/// package's description and each other a tagged value
/// `assuranceForge.pattern.<topic>`, in the interface language as a
/// statement is read (T3). Each field is named as its [`PatternTopic`], and
/// null where the file has none.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct PatternFile {
    pub name: Option<String>,
    pub identifier: Option<String>,
    pub version: Option<String>,
    pub alias: Option<String>,
    pub intent: Option<String>,
    pub motivation: Option<String>,
    pub participants: Option<String>,
    pub collaboration: Option<String>,
    pub applicability: Option<String>,
    pub consequences: Option<String>,
    pub implementation: Option<String>,
    pub examples: Option<String>,
    pub known_uses: Option<String>,
    pub related_patterns: Option<String>,
    /// The `lang` of the pattern's name (LG6); null when it has none.
    pub name_language: Option<String>,
    /// Each topic held in languages, in GSN's order, with its values in
    /// each (LG2): the intent and the topics held as tagged values, those
    /// the file holds. The name, the identifier and the version are not
    /// among them.
    pub topic_texts: Vec<PatternTopicTexts>,
    /// Its parameters (T3; TP5, R34): each token its texts use, in the
    /// order first used, declared or not, then each parameter no text uses.
    pub parameters: Vec<PatternParameter>,
}

/// A parameter of a pattern as Pattern Properties lists it (TP5; R34): a
/// token in curly brackets in the texts of its nodes and lines, declared by an
/// abstract term written as the token, or not yet.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct PatternParameter {
    /// The token, braces and all, such as `{command}`.
    pub token: String,
    /// The SACM id of the abstract term that declares it, which the
    /// glossary's commands edit (W41, W43); null when none does
    /// (AF-GSN-027): `Core::declare_parameter` declares it (W79).
    pub term: Option<String>,
    /// What it means: the term's definition in the interface language; null
    /// when it has none, or is not declared.
    pub definition: Option<String>,
    /// The definition in each language (LG2); empty when none.
    pub definition_texts: LangText,
    /// The SACM ids of the nodes whose names, statements or labels use it,
    /// of the ACPs' descriptions (R17) and, by their relationships, of the
    /// lines whose descriptions do, in the diagram's order; empty for a parameter no text uses
    /// (AF-GSN-028).
    pub nodes: Vec<String>,
    /// Why what its row offers cannot be made: declaring one not declared
    /// (`AF-EDIT-093`), removing one no text uses (`AF-TERM-009`,
    /// `AF-TERM-012`). Null when it can, and for one declared and used,
    /// which offers neither.
    pub refusal: Option<String>,
}

/// A topic of a pattern's description, as Pattern Properties sets it (W77;
/// GSN v3 §1:3.4, pattern templates plan TP3, TP4), named as the field of
/// [`PatternFile`] that holds it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub enum PatternTopic {
    Name,
    Identifier,
    Version,
    Alias,
    Intent,
    Motivation,
    Participants,
    Collaboration,
    Applicability,
    Consequences,
    Implementation,
    Examples,
    KnownUses,
    RelatedPatterns,
}

/// What Use pattern… asks of a pattern file (W80, W81; pattern templates
/// plan, TP11): its description, its top, and its parameters and balls in
/// the pattern's order from its top. Texts are in the interface language.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct PatternForm {
    pub name: Option<String>,
    pub identifier: String,
    pub version: String,
    pub intent: Option<String>,
    pub applicability: Option<String>,
    pub consequences: Option<String>,
    /// The `lang` of the name, the intent, the applicability and the
    /// consequences, which the dialog's text takes (WCAG 3.1.2, #1190).
    /// Null for one in no language.
    pub name_language: Option<String>,
    pub intent_language: Option<String>,
    pub applicability_language: Option<String>,
    pub consequences_language: Option<String>,
    /// The SACM id, in the pattern, of its top Goal.
    pub top: String,
    /// The top Goal's statement, its tokens as written.
    pub top_statement: Option<String>,
    /// The `lang` of its statement (#1190).
    pub top_statement_language: Option<String>,
    /// The parameters asked once: those no solid ball holds every use of.
    pub parameters: Vec<FormParameter>,
    /// The balls, in the pattern's order from its top.
    pub balls: Vec<FormBall>,
    /// The choices, in the pattern's order from its top (T9).
    pub choices: Vec<FormChoice>,
}

/// A parameter Use pattern… asks (TP11): its token, braces and all, and
/// what it means, the definition of the term that declares it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct FormParameter {
    pub token: String,
    pub definition: Option<String>,
    /// The `lang` of its definition (#1190). Null for one in no language.
    pub definition_language: Option<String>,
}

/// A ball Use pattern… asks about (TP11): on the pattern element `element`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct FormBall {
    /// The SACM id, in the pattern, of the element the ball is on.
    pub element: String,
    /// Its GSN identifier in the pattern.
    pub identifier: String,
    pub kind: MultiplicityKind,
    /// The element's statement, its tokens as written.
    pub statement: Option<String>,
    /// The `lang` of its statement (#1190). Null for one in no language.
    pub statement_language: Option<String>,
    /// A solid ball's label: what the count of its instances is to
    /// satisfy, which the user reads and the tool does not check.
    pub label: Option<String>,
    /// The `lang` of its label (#1190). Null for one in no language.
    pub label_language: Option<String>,
    /// For a solid ball, the parameters that vary per instance, its list's
    /// columns; empty for a hollow ball.
    pub parameters: Vec<FormParameter>,
    /// The element of the innermost other ball whose branch holds this one
    /// (T7), or of the choice one of whose alternatives' branches holds it,
    /// `alternative` naming that alternative (T9): it is asked once per
    /// instance of each solid ball around it, and only where each hollow
    /// ball around it is included and each alternative around it chosen.
    /// Null for a ball nothing holds.
    pub within: Option<String>,
    /// When `within` is a choice: the SACM id of the alternative whose
    /// branch holds it.
    pub alternative: Option<String>,
    /// A ball on the line into a choice (G5-Q1): the GSN identifier of the
    /// Goal above the choice, which names it as it names the choice; the
    /// ball's `identifier` is then empty and its `statement` the choice's
    /// label. Null for a ball on any other line.
    pub choice: Option<String>,
}

/// A choice Use pattern… asks about (T9; R37): which of its alternatives
/// the instance keeps.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct FormChoice {
    /// The SACM id, in the pattern, of the choice.
    pub element: String,
    /// The GSN identifier of the Goal above it, which names it.
    pub goal: String,
    /// Its label, as written.
    pub label: Option<String>,
    /// The `lang` of its label (#1190). Null for one in no language.
    pub label_language: Option<String>,
    /// How many alternatives to choose: `m` of a label "m of n"; null for
    /// any other label or none, one at least.
    pub bound: Option<u32>,
    /// Its alternatives, in the pattern's order.
    pub alternatives: Vec<FormAlternative>,
    /// As a ball's `within` and `alternative`.
    pub within: Option<String>,
    pub alternative: Option<String>,
}

/// An alternative of a choice (T9): a Goal below the diamond.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct FormAlternative {
    /// The SACM id, in the pattern, of the Goal.
    pub element: String,
    /// Its GSN identifier in the pattern.
    pub identifier: String,
    /// Its statement, its tokens as written.
    pub statement: Option<String>,
    /// The `lang` of its statement (#1190). Null for one in no language.
    pub statement_language: Option<String>,
}

/// The form of a pattern file (`Core::pattern_form`), or why no use can be
/// made of it: `AF-EDIT-094` to `AF-EDIT-100` (`AF-EDIT-099` retired by T7),
/// or `AF-EDIT-145`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum PatternFormResult {
    Form {
        form: Box<PatternForm>,
    },
    Refused {
        code: String,
        /// With `AF-EDIT-145`, the line of the pattern it is refused for, by
        /// the nodes it joins, as "G1 – S1, G2".
        #[serde(skip_serializing_if = "Option::is_none")]
        #[cfg_attr(feature = "typescript", ts(optional))]
        line: Option<String>,
    },
}

/// What Instantiate… on a node asks (`Core::instantiate_form`; pattern
/// templates plan, T10; TP17): the Goal the branch hangs from, and the form
/// of the pattern the branch makes, whose elements keep the case's ids; or
/// why it cannot be instantiated: `AF-EDIT-011`, `AF-EDIT-102`,
/// `AF-EDIT-123` to `AF-EDIT-125`, or what Use pattern… refuses of it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum InstantiateFormResult {
    Form {
        /// The SACM id of the Goal the branch hangs from: the dialog's Goal.
        goal: String,
        form: Box<PatternForm>,
    },
    Refused {
        code: String,
        /// As `PatternFormResult`'s.
        #[serde(skip_serializing_if = "Option::is_none")]
        #[cfg_attr(feature = "typescript", ts(optional))]
        line: Option<String>,
    },
}

/// What the Patterns panel shows of a pattern file in the library
/// (`Core::pattern_summary`; pattern templates plan, TP9): its name,
/// identifier, version and intent, read from its bytes as a case is read;
/// what is wrong with it, as its own problem list says when it is opened;
/// why Use pattern… would refuse it; and a key of its content, equal for two
/// files that hold the same pattern however their ids are written (TP14).
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct PatternSummary {
    pub name: Option<String>,
    pub identifier: Option<String>,
    pub version: Option<String>,
    /// What it is for, when it can be used and what it leaves open, each in
    /// the interface language, as a statement is.
    pub intent: Option<String>,
    pub applicability: Option<String>,
    pub consequences: Option<String>,
    /// The `lang` of each, which the Patterns panel's text takes (WCAG
    /// 3.1.2, #1190). Null for one in no language.
    pub name_language: Option<String>,
    pub intent_language: Option<String>,
    pub applicability_language: Option<String>,
    pub consequences_language: Option<String>,
    /// Its problem list as it would be opened, with no review.
    pub problems: Vec<Problem>,
    pub counts: DiagnosticCounts,
    /// Why Use pattern… refuses it: `AF-EDIT-095` to `AF-EDIT-100`, or
    /// `AF-EDIT-145`; null
    /// when it can be used.
    pub unusable: Option<String>,
    /// A digest of its content as a copy compares it (TP14), ids aside:
    /// `sha256:` and the hex of its SHA-256.
    pub content: String,
}

/// A pattern file's summary (`Core::pattern_summary`), or `AF-EDIT-094`
/// for bytes that are not a pattern file read strictly.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum PatternSummaryResult {
    Summary { summary: Box<PatternSummary> },
    Refused { code: String },
}

/// A pattern of the library the page shows (TP9), as the page tells the
/// core for agents (`Core::set_pattern_library`; TP15, #900): where it
/// comes from, its file's name and its text. Never a path: the page names
/// no folder, and the core reads no file.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct LibraryPattern {
    /// `shipped` (with the application), `picked` (the browser's files),
    /// or `folder1`, `folder2`… (the desktop's folders, in the order the
    /// Patterns tab lists them).
    pub source: String,
    /// The file's name, with no folder.
    pub name: String,
    /// The file's whole text, as the page read it.
    pub text: String,
}

/// What Use pattern… previews (`Core::pattern_preview`; W80): the Goal's
/// branch as the use would leave it, laid out, with the nodes the use adds
/// and the Goal whose statement it changes; or why the use would be
/// refused, as `Core::use_pattern` refuses it. Nothing of the case changes.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum PatternPreview {
    #[serde(rename_all = "camelCase")]
    Preview {
        diagram: Box<Diagram>,
        /// The SACM ids of the nodes the use adds.
        added: Vec<String>,
        /// The SACM ids of the relationships of the lines the use adds,
        /// marked as a proposal's are (PP4).
        added_lines: Vec<String>,
        /// The SACM id of the Goal whose statement the use changes, when it
        /// takes the pattern's (TP10).
        changed: Vec<String>,
    },
    Refused {
        code: String,
    },
}

/// A use of a pattern, as Use pattern… asks it (`Core::use_pattern`; TP10,
/// TP11).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct PatternUseAsk {
    /// The SACM id of the Goal the use is made on; null for a new
    /// top-level Goal in the package shown.
    pub goal: Option<String>,
    /// The value of each parameter asked once.
    pub values: Vec<PatternValue>,
    /// The answer for each ball, by the element it is on.
    pub balls: Vec<PatternBall>,
    /// The answer for each choice (T9); empty for a pattern with none.
    #[serde(default)]
    pub choices: Vec<PatternChoice>,
    /// Whether the Goal takes the pattern's top statement, its tokens
    /// replaced; it keeps its own otherwise.
    pub take_statement: bool,
    /// Instantiate… (pattern templates plan, T10; TP17): the pattern is the
    /// branch drawn under `goal` in the case, as `Core::instantiate_form`
    /// read it, which the use moves into a pattern package of its own and
    /// uses there. The pattern's text is then empty, and `takeStatement`
    /// is not read: the Goal keeps its statement.
    #[serde(default)]
    pub instantiate: bool,
}

/// The answer for one choice in a use (T9), `element` the SACM id in the
/// pattern of the choice and `chosen` those of the alternatives kept:
/// exactly `m` for a label "m of n", one at least for any other
/// (`AF-EDIT-115`). `within` as a ball's answer has it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct PatternChoice {
    pub element: String,
    #[serde(default)]
    pub within: Vec<u32>,
    pub chosen: Vec<String>,
}

/// A parameter's value in a use: its token, braces and all, and the text
/// that replaces it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct PatternValue {
    pub token: String,
    pub value: String,
}

/// The answer for one ball in a use, `element` the SACM id in the pattern
/// of the element it is on. `within` names the instance of the solid balls
/// around it that the answer is for (T7, GSN v3 §2:8.2.7): the index of its
/// row in the answer of each, outermost first; empty for a ball no solid
/// ball holds.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(tag = "ball", rename_all = "camelCase")]
pub enum PatternBall {
    /// A solid ball: one entry per instance, each the values of its
    /// columns.
    Many {
        element: String,
        #[serde(default)]
        within: Vec<u32>,
        instances: Vec<Vec<PatternValue>>,
    },
    /// A hollow ball: whether its branch is built.
    Optional {
        element: String,
        #[serde(default)]
        within: Vec<u32>,
        included: bool,
    },
}

/// A topic of a pattern's description held in languages (W77, LG2): the
/// intent and the topics held as tagged values in several languages.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct PatternTopicTexts {
    pub topic: PatternTopic,
    pub texts: LangText,
}
