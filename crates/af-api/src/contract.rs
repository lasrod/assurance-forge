//! The types that cross to the frontend. They serialize with serde as JSON in
//! camelCase, and `bindings/api.ts` declares the same shapes in TypeScript.
//!
//! The core sends codes and their arguments, never sentences: the frontend
//! words them in the interface language.

use serde::{Deserialize, Serialize};

#[cfg(feature = "typescript")]
use ts_rs::TS;

/// What opening a file gave.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(tag = "result", rename_all = "camelCase")]
pub enum OpenResult {
    /// The file was read. Its diagram is at `revision`. Its problem list
    /// is not made yet: the shell reads it after the diagram, and the
    /// counts with it (RS7 of `docs/roadmap/responsiveness.md`).
    #[serde(rename_all = "camelCase")]
    Opened {
        revision: u32,
        /// Why the file is open read-only, as a code: AF-OPEN-005 for a GSN
        /// Metamodel file (GF-1, GM4), whose edits and Save are refused.
        /// Null for a file that can be edited.
        read_only: Option<String>,
        nodes: u32,
        edges: u32,
        /// The view's codes and the elements it did not place.
        view_codes: u32,
        /// What the file says of itself when it is a pattern, every root an
        /// abstract `AssuranceCasePackage` (TP2, R24): it opens in the
        /// pattern editor (TP19). Null for a case. Boxed: its description
        /// makes it much larger than a refusal.
        pattern: Option<Box<PatternFile>>,
    },
    /// libSACM refused the file, or the user cancelled the open
    /// ([`OPEN_CANCELLED`]). Nothing is open.
    Refused(Refusal),
}

/// AF-OPEN-004: the user cancelled the open (RS8 of
/// `docs/roadmap/responsiveness.md`), answered by the core on the desktop,
/// and by the page itself in the browser, where the worker is stopped.
/// Nothing is open after it.
pub const OPEN_CANCELLED: &str = "AF-OPEN-004";

/// A diagram, a pattern's preview or an export wants the Japanese faces,
/// which the web application has not handed in yet (#1124): never said to
/// the user or an agent, since the shell hands the faces in and asks again
/// (`Core::add_japanese`). Not a code of the contract's codes: only the web
/// shell meets it, and answers it itself.
pub const FACES_WANTED: &str = "faces-wanted";

/// An open's phase (RS9 of `docs/roadmap/responsiveness.md`), sent as its
/// code as it starts: the interface words it, and counts it as a step of
/// [`OpenPhase::COUNT`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
pub enum OpenPhase {
    /// AF-OPEN-001: reading the file, libSACM's strict read: one call, so
    /// nothing is counted within it.
    #[serde(rename = "AF-OPEN-001")]
    Reading,
    /// AF-OPEN-002: checking the case: reading it as GSN, the view and what
    /// it cannot show. The problem list comes after the diagram (RS7).
    #[serde(rename = "AF-OPEN-002")]
    Checking,
    /// AF-OPEN-003: laying out the diagram, every text measured.
    #[serde(rename = "AF-OPEN-003")]
    LayingOut,
}

impl OpenPhase {
    /// How many phases an open has.
    pub const COUNT: u32 = 3;

    /// The phase's code, as it is sent.
    pub const fn code(self) -> &'static str {
        match self {
            Self::Reading => "AF-OPEN-001",
            Self::Checking => "AF-OPEN-002",
            Self::LayingOut => "AF-OPEN-003",
        }
    }
}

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
/// token in curly brackets in the texts of its nodes, declared by an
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
    /// in the diagram's order; empty for a parameter no text uses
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
/// made of it: `AF-EDIT-094` to `AF-EDIT-100` (`AF-EDIT-099` retired by T7).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum PatternFormResult {
    Form { form: Box<PatternForm> },
    Refused { code: String },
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
    /// In the interface language, as a statement is.
    pub intent: Option<String>,
    /// The `lang` of the name and of the intent, which the Patterns panel's
    /// text takes (WCAG 3.1.2, #1190). Null for one in no language.
    pub name_language: Option<String>,
    pub intent_language: Option<String>,
    /// Its problem list as it would be opened, with no review.
    pub problems: Vec<Problem>,
    pub counts: DiagnosticCounts,
    /// Why Use pattern… refuses it: `AF-EDIT-095` to `AF-EDIT-100`; null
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

/// A file a shell read itself (named on the desktop application's command
/// line, or chosen in its open dialog): the file's name and what opening it
/// gave.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct OpenedFile {
    pub name: String,
    pub result: OpenResult,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct DiagnosticCounts {
    pub errors: u32,
    pub warnings: u32,
    pub infos: u32,
}

/// A read refusal: libSACM's code, its sentence form as a stable template id,
/// and the values that fill it.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct Refusal {
    /// Such as `SACM-XML-001`.
    pub code: String,
    /// Such as `SACM-XML-001/malformed`.
    pub template: String,
    pub arguments: Vec<MessageArgument>,
    /// 1-based, where the refusal points.
    pub line: Option<u32>,
    pub column: Option<u32>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct MessageArgument {
    pub name: String,
    pub value: ArgumentValue,
    /// For a text that quotes a case's text, its `lang`, which the words
    /// give it (WCAG 3.1.2, #1190): null for a text with no language, which
    /// is read and marked as English (#1307); `""` for a term's text, which
    /// is in no language (LG7). Absent for the interface's words, an
    /// identifier or a count.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "typescript", ts(optional))]
    pub language: Option<Option<String>>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(tag = "type", content = "value", rename_all = "camelCase")]
pub enum ArgumentValue {
    Text(String),
    Count(#[cfg_attr(feature = "typescript", ts(type = "number"))] u64),
}

/// The diagram at a revision.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct DiagramAt {
    /// The document's revision.
    pub revision: u32,
    /// Which layout of it: it changes when the language or the text sizes
    /// do, or another package is shown, which change the diagram but not the
    /// document.
    pub layout: u32,
    /// The SACM id of the argument package the diagram is of, or null for
    /// the whole case.
    pub package: Option<String>,
    /// The diagram is the architecture view (contracts plan CA9) of
    /// `package`, a module that holds modules, or of the whole case when
    /// `package` is null; not an argument view. Nothing is edited in it
    /// (CA13).
    pub architecture: bool,
    pub diagram: Diagram,
}

/// [`DiagramAt`] with the diagram borrowed, for a shell to serialize without
/// copying it. It serializes exactly as `DiagramAt`, which a test checks.
#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DiagramAtRef<'a> {
    pub revision: u32,
    pub layout: u32,
    pub package: Option<&'a str>,
    pub architecture: bool,
    pub diagram: &'a Diagram,
}

/// What the details panel shows for a node.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct ElementDetails {
    /// The SACM id.
    pub id: String,
    pub kind: NodeKind,
    pub undeveloped: bool,
    /// Why the undeveloped mark cannot be changed to what it is not
    /// (`AF-EDIT-021`: not a Goal; `AF-EDIT-022`: the Goal is supported;
    /// `AF-EDIT-067`: an away goal, which shows the cited goal's mark), or
    /// null when it can.
    pub undeveloped_refusal: Option<String>,
    /// The uninstantiated decorator: the element is abstract (R13).
    pub uninstantiated: bool,
    /// Why the uninstantiated mark cannot be changed to what it is not
    /// (`AF-EDIT-002`: a neutral node; `AF-EDIT-050`, `AF-EDIT-051`:
    /// clearing it would leave an implementation constraint, or the
    /// abstract form of another element, on a concrete element;
    /// `AF-EDIT-052`: the element is an instance of a pattern element), or
    /// null when it can (W54).
    pub uninstantiated_refusal: Option<String>,
    /// The ball on the line into it (R18), or null: what its line's menu
    /// sets (W55).
    pub multiplicity: Option<MultiplicityKind>,
    /// A solid ball's label as drawn, in the interface language, or null:
    /// what `MultiplicityLabel` sets (W56).
    pub multiplicity_label: Option<String>,
    /// Why a label cannot be given here, or null when it can (W56):
    /// `AF-EDIT-069` in a case, which only removes one (W65; pattern
    /// templates plan, TP20), `AF-EDIT-057` with no solid ball.
    pub multiplicity_label_refusal: Option<String>,
    /// Why no choice can be added below it over its support lines, or null
    /// when one can (W83; pattern plan G5): `AF-EDIT-069` in a case,
    /// `AF-EDIT-110` with fewer than two, `AF-EDIT-111` over a line that
    /// is not support by inference to a Goal, `AF-EDIT-112` with a Strategy
    /// on the line (G5-Q2), `AF-EDIT-114` for a choice, `AF-EDIT-021` for
    /// a node that is not a Goal.
    pub choice_refusal: Option<String>,
    /// For a choice (R37): why it cannot be removed, or null when it can
    /// (W85). Null for any other node.
    pub choice_removal_refusal: Option<String>,
    /// For a choice: the `upperBound` its label says, "m of n" being m
    /// (W84; PT10 b), or null for a label that says none. Null for any
    /// other node.
    pub choice_bound: Option<u32>,
    /// For a choice: why its label cannot be given, or null when it can:
    /// `AF-EDIT-069` in a case, which only removes one (W65). Null for any
    /// other node.
    pub choice_label_refusal: Option<String>,
    /// Its participant text in a pattern (GSN v3 §1:3.4.6; R33), in the
    /// interface language, or null: what `Participant` sets (W78).
    pub participant: Option<String>,
    /// What it is an instance of (pattern templates plan, T5; R36): the
    /// pattern package whose element its `abstractForm` names (W81); null
    /// for any element that is no instance of one.
    pub instance: Option<ElementInstance>,
    /// Why its participant text cannot be set, or null when it can (W78):
    /// `AF-EDIT-090` in a case, which is not a pattern file; `AF-EDIT-011`
    /// for an ACP's description, which is no node; `AF-EDIT-114` for a
    /// choice, which takes its label alone (W84).
    pub participant_refusal: Option<String>,
    /// Why nothing of it is edited: `AF-EDIT-103`, a node of a pattern's
    /// copy in the case (TP14), shown read only, whose every other refusal
    /// is that code too and which is not reviewed (`sccg` null). Null for
    /// any other node. An edit sent for it anyway is refused as naming no
    /// node of the case (`AF-EDIT-011`): the case's view does not draw it.
    pub edit_refusal: Option<String>,
    /// A `SupportedBy` line leaves the node: with `undeveloped`, the mark
    /// is out of date.
    pub supported: bool,
    pub identifier: String,
    /// Its own name: null for a term context that has none, which is drawn
    /// with its term's (T4).
    pub name: Option<String>,
    /// Its own statement: null for a term context that has none, which is
    /// drawn with its term's definition (T4).
    pub statement: Option<String>,
    /// The `lang` of its name, or of the cited element's for an away
    /// element: the language the name's choice starts on (LG6). Null when
    /// it has none, or no name.
    pub name_language: Option<String>,
    /// Its statement in each language it is held in (LG2), or the cited
    /// element's for an away element: a choice's label too. Empty for a term
    /// context with none of its own (`term` has the definition's).
    pub statement_texts: LangText,
    /// Its further descriptions, those after the first (#1364), in the
    /// file's order, each in every language it holds (LG2): the first of
    /// them is the description at place 1 of `setDescriptionText`. Shown in
    /// Element Properties, never drawn (T3). An away element's are the
    /// cited element's (W62). Empty when it has none.
    pub further_descriptions: Vec<LangText>,
    /// What names each of `further_descriptions`, in the same order,
    /// whatever its place: the description's SACM id (review of #1376).
    /// `Core::set_description_text` and `Core::remove_description` take
    /// it, and an add answers with it (`created`). Element Properties keys
    /// its fields by it, so what is typed in one is never written into
    /// another that an edit or an undo has moved into its place. Not the
    /// case's text, and never shown.
    pub further_description_keys: Vec<String>,
    /// Why its further descriptions cannot be added, edited or removed, or
    /// null when they can (W97 to W99): `AF-EDIT-114` for a choice, whose
    /// one text is its label; `AF-EDIT-067` for an away element, whose
    /// texts are the cited element's; as `edit_refusal` says for a node of
    /// a pattern's copy. A read-only file refuses every edit as well.
    pub descriptions_refusal: Option<String>,
    /// Its participant text in each language (W78, LG2). Empty when none.
    pub participant_texts: LangText,
    /// A solid ball's label in each language (W56, LG2). Empty when none.
    pub multiplicity_label_texts: LangText,
    /// The view's codes about this element.
    pub codes: Vec<ViewCode>,
    /// The SACM id of the argument package it is held in, or null.
    pub package: Option<String>,
    /// A confidence Claim an ACP shows as its description (R17): it is not
    /// drawn as a node, and its text is the ACP's.
    pub acp_description: bool,
    /// The labels of the ACPs whose confidence argument it is part of, such
    /// as `ACP1` or `ACP2[Confidence]`: the Claim an ACP names, or a node
    /// under it (A11 of the ACP plan, derived). Empty for a node of the risk
    /// argument only, and for an ACP's description, which is text.
    pub confidence_for: Vec<String>,
    /// A term context (T4): the term it names, and the texts it is drawn
    /// with while it has none of its own; null for any other node.
    pub term: Option<ElementTerm>,
    /// Why no term can be added as its context (W44): `AF-EDIT-001`, a leaf;
    /// `AF-EDIT-002`, a node whose GSN type is not known; `AF-EDIT-005`, no
    /// argument package to hold it. Null when one can.
    pub term_context_refusal: Option<String>,
    /// Its term contexts (T4), in the order of its lines.
    pub term_contexts: Vec<TermContextOf>,
    /// Its SCCG element role and the review profile it chooses (milestone
    /// 3, step 5; SG3, SG5); null for a node with no role, for a
    /// confidence Claim shown as an ACP's description, and for a node of a
    /// pattern's copy, which is read only (TP14).
    pub sccg: Option<ElementSccg>,
    /// An away goal, assumption, justification, solution or context (R19,
    /// R25): the element it repeats and the module it names. Its identifier, name, statement and
    /// undeveloped mark are that element's, changed there (W62,
    /// `AF-EDIT-067`). Null for any other node.
    pub away: Option<ElementAway>,
    /// A module or contract reference (R27, R28): what it names. Its
    /// identifier is that module's or contract's (MX5), changed there
    /// (`AF-EDIT-075`); its name and statement are its own. Null for any
    /// other node.
    pub reference: Option<ElementReference>,
    /// The to-be-supported-by-contract decorator (R29; modular plan MX18):
    /// a Goal whose support is to come from another module by a contract
    /// not yet named. Never with `undeveloped`, which it excludes; set and
    /// cleared from the node's menu (W70).
    pub supported_by_contract: bool,
    /// Why the to-be-supported-by-contract mark cannot be changed to what
    /// it is not (W70): `AF-EDIT-078`, not a Goal, or a counter goal;
    /// `AF-EDIT-067`, an away goal, which shows the cited goal's mark;
    /// `AF-EDIT-077`, the Goal is supported (GSN v3 §1:4.3.2). Null when it
    /// can.
    pub supported_by_contract_refusal: Option<String>,
    /// The public decorator (R26): an interface of its module publishes it.
    pub public: bool,
    /// Why the public mark cannot be changed to what it is not (W67):
    /// `AF-EDIT-002`, a neutral node; when setting it, `AF-EDIT-070`, not
    /// an element an away element may repeat, `AF-EDIT-005`, in no argument
    /// package, `AF-EDIT-071`, several interfaces implement its module;
    /// when clearing it, `AF-EDIT-072`, away elements cite it through its
    /// interface (`publicCitedBy` names them), `AF-EDIT-015`, something
    /// else names a citation clearing would remove. Null when it can.
    pub public_refusal: Option<String>,
    /// With `AF-EDIT-072`, the away elements that cite it through the
    /// interface citations clearing it would remove (MX16, MX13); empty
    /// otherwise.
    pub public_cited_by: Vec<RemovalCiter>,
    /// When making it public gives its module its first interface (W67;
    /// MX16, decided by the user on 6 December 2026): the module then
    /// publishes only its public elements, and these away elements, which
    /// cite another of its elements, then cite what it does not publish
    /// (AF-GSN-016). Asked before it is made. Null otherwise.
    pub public_narrowing: Option<PublicNarrowing>,
    /// When clearing its mark removes the interface the editor made, left
    /// holding nothing, so the module shares everything again (W67, MX16):
    /// the module identifier (MX5). Null otherwise.
    pub public_widening: Option<String>,
}

/// What an instance instantiates (T5, R36): the pattern copied into the
/// case (R35) and its element.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct ElementInstance {
    /// The SACM id of the pattern package: its row in the Case Explorer
    /// opens the pattern's diagram (`show_package`).
    pub package: String,
    /// The pattern's name (TP4), or null.
    pub name: Option<String>,
    /// The pattern's identifier (TP3), or null.
    pub identifier: Option<String>,
    /// The pattern's version (TP3), or null.
    pub version: Option<String>,
    /// The SACM id of the element of the pattern package it instantiates.
    pub element: String,
    /// That element's identifier as the pattern's diagram draws it (T1).
    pub element_identifier: String,
}

/// What making a node public does to a module with no interface (MX16).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct PublicNarrowing {
    /// The module identifier (MX5) of the module given an interface.
    pub module: String,
    /// The away elements in other modules that then cite what it does not
    /// publish, in the order the diagram draws them.
    pub affected: Vec<RemovalCiter>,
}

/// What an away element repeats (R19, MX4, MX5).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct ElementAway {
    /// The SACM id of the element repeated, read through interface
    /// citations (R20).
    pub cites: String,
    /// The module identifier its compartment shows (MX5): the package that
    /// holds the element, or the interface the citation goes through.
    pub module: String,
    /// The SACM id of the argument package that holds the element: "Open
    /// in module" shows its diagram with `cites` selected (MX14).
    pub package: String,
    /// The linked file that holds it (module files plan SF3), which is not
    /// opened: then `cites` and `package` are that file's ids behind its
    /// document part and `#`. Null for an element of this file.
    pub file: Option<String>,
}

/// What a module or contract reference names (R27, R28; modular plan
/// MX17).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct ElementReference {
    /// The SACM id of the argument package a module reference names, which
    /// "Open module" shows; of the argument package binding a contract
    /// reference names, its contract module (R30), which "Open contract
    /// module" shows.
    pub names: String,
    /// Its module or contract identifier (MX5), the one drawn.
    pub identifier: String,
    /// Whether what it names is drawn, so that it opens: a module, or a
    /// contract module the view draws; false for a binding R15 keeps out
    /// (`AF-VIEW-022`).
    pub opens: bool,
}

/// A node's SCCG element role, such as `claim`, and the id of the one
/// review profile it chooses, such as `claim_review` (SG3).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct ElementSccg {
    pub role: String,
    pub profile: Option<String>,
}

/// The term a term context names (T4).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct ElementTerm {
    /// The SACM id of the `Term` or `Expression`.
    pub id: String,
    /// What it is drawn with while it has no name of its own: the term's
    /// name, or its value when it has none.
    pub name: String,
    /// The `lang` of its name (LG6), which Element Properties' text takes
    /// (#1190): null when the name has none, which is read as English
    /// (#1307); empty when `name` is its value, which is in no language
    /// (LG7).
    pub name_language: Option<String>,
    /// What it is drawn with while it has no statement of its own: the
    /// term's definition in the interface language, or null.
    pub definition: Option<String>,
    /// The term's definition in each language (LG2): a field of the term
    /// context's statement in a language takes the definition in that
    /// language, never another's.
    pub definition_texts: LangText,
}

/// A term context of a node (T4).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct TermContextOf {
    /// The SACM id of the term.
    pub term: String,
    /// The SACM id of the context.
    pub context: String,
    /// The context's GSN identifier (T1).
    pub identifier: String,
}

/// What the details panel shows for a relationship: one the diagram draws an
/// edge for. Its ends are named as SACM names them; the frontend puts them in
/// the direction the arrow points.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct RelationshipDetails {
    /// The SACM id.
    pub id: String,
    /// The SACM class, such as `AssertedInference`: the frontend words it.
    pub class: String,
    /// How its edges are drawn.
    pub kind: EdgeKind,
    pub name: Option<String>,
    /// SACM's target: the conclusion of support, what context is for, what a
    /// challenge challenges.
    pub target: Option<RelationshipEnd>,
    /// The further conclusions of a GSN Metamodel line left as read, in
    /// GSN's direction, with more than one source (GF-1): each told as a
    /// target beside `target`, as SACM would name it, though SACM's target
    /// is one. Empty for any other relationship.
    pub other_targets: Vec<RelationshipEnd>,
    /// SACM's sources: the premises, the context, what challenges.
    pub sources: Vec<RelationshipEnd>,
    /// The `reasoning`: the Strategy of an inference.
    pub reasoning: Option<RelationshipEnd>,
    /// The view's codes about this relationship.
    pub codes: Vec<ViewCode>,
    /// Its declaration (SACM 2.3 §11.8): `asserted` when the file gives
    /// none; null for a literal a later libSACM adds. Shown in its
    /// properties only: GSN has no notation for it on a line (E6,
    /// AF-VIEW-008; #940).
    pub declaration: Option<Declaration>,
    /// For one declared `defeated`, the declaration the defeat replaced, as
    /// DF1's tag records it; null otherwise, or when none is recorded.
    pub replaced: Option<Declaration>,
    /// It is abstract: part of a pattern.
    pub is_abstract: bool,
    /// It is a citation of a relationship elsewhere (E9).
    pub cited: bool,
    /// Its description, in the interface language; null when it has none.
    pub description: Option<String>,
    /// Why its declaration cannot be cleared, set back to `asserted` (W89):
    /// `AF-EDIT-116` for one declared `defeated`, `AF-EDIT-121` for one
    /// declared `asCited` or a citation, `AF-EDIT-015` when it would hide
    /// a held place, `AF-EDIT-011` for a line the case's diagram does not
    /// draw, as one of a pattern's copy; null when it can be, or is
    /// `asserted` already.
    pub clear_refusal: Option<String>,
}

/// A relationship's declaration, SACM 2.3's `AssertionDeclaration`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub enum Declaration {
    Asserted,
    NeedsSupport,
    Assumed,
    Axiomatic,
    Defeated,
    AsCited,
}

/// What a line holds beyond its premises' support of its conclusion, which
/// a change of its premises is refused for (`AF-EDIT-015`; #940).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub enum LineHolding {
    /// Declared `assumed`.
    Assumed,
    /// Declared `axiomatic`.
    Axiomatic,
    /// Declared `needsSupport`.
    NeedsSupport,
    /// Declared `asCited`.
    AsCited,
    /// Abstract: part of a pattern.
    Abstract,
    /// A citation of a relationship elsewhere.
    Cited,
    /// It holds a description, written for its conclusion: moved whole to
    /// another, it would be carried there unseen.
    Described,
}

/// The line a change is refused for (`AF-EDIT-015`), and what it holds
/// (#940): the refusal names it, and its properties show it and clear a
/// declaration.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct HeldLine {
    /// The SACM id of the relationship.
    pub relationship: String,
    pub holding: LineHolding,
    /// The identifier of the node its lines leave: its Strategy, or the
    /// node it supports or is context of.
    pub from: String,
    /// The identifiers of the nodes its lines go to, its premises or
    /// context, in its order.
    pub to: Vec<String>,
}

/// One end of a relationship.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct RelationshipEnd {
    /// The SACM id the relationship names.
    pub id: String,
    /// The GSN identifier, when the end is a node of the diagram.
    pub identifier: Option<String>,
    /// What the node is drawn as, when the end is a node of the diagram.
    pub node: Option<NodeKind>,
    /// The end is a relationship the diagram draws: a challenge may point at
    /// one.
    pub relationship: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct ViewCode {
    /// Such as `AF-VIEW-003`.
    pub code: String,
    /// The id an end or reasoning names, for `AF-VIEW-009`.
    pub end: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub enum NodeKind {
    Goal,
    Strategy,
    Solution,
    Context,
    Assumption,
    Justification,
    /// A module reference (R27): a whole module's argument, in support or as
    /// context.
    ModuleReference,
    /// A contract reference (R28).
    ContractReference,
    /// GSN's choice (R37; GSN v3 Table 1:3-1): a solid diamond between a
    /// Goal and its alternatives, its statement the label "m of n".
    Choice,
    Neutral,
    /// A module symbol of the architecture view (GSN v3 Table 1:4-3;
    /// contracts plan CA9).
    Module,
    /// A contract symbol of the architecture view, in the full form (CA9).
    Contract,
}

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

/// Whether an element has been reviewed against its SCCG profile, at any
/// time: not since it was last asked for, as the Review tab's Checked is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub enum OverviewReview {
    /// Nothing filed on it, a challenge aside.
    Never,
    /// Some passes of its profile have filed.
    Partly,
    /// Every pass has: a finding, or the word that it found nothing.
    Reviewed,
}

/// The argument as a tree, for the Argument Navigator: the tree the diagram
/// is laid out from, depth first.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct Outline {
    /// The document's revision.
    pub revision: u32,
    pub rows: Vec<OutlineRow>,
}

/// One node of the outline. A row's parent is the nearest row before it with
/// a smaller level.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct OutlineRow {
    /// The SACM id, as in the diagram.
    pub id: String,
    /// 1 for a root.
    pub level: u32,
    pub kind: NodeKind,
    pub undeveloped: bool,
    /// The identifier as it is shown: `[Module]G1` where the whole case
    /// shows another node of another module with the same identifier
    /// (GSN v3 §2:9.6.4; modular plan MX22), else the identifier (T1).
    pub identifier: String,
    /// The module identifier (MX5) `identifier` begins with, in brackets,
    /// when it is shown as `[Module]G1` (MX22); `None` otherwise.
    pub module: Option<String>,
    pub name: Option<String>,
    pub statement: Option<String>,
    /// The `lang` of `name` (LG6), which the Navigator's text takes (WCAG
    /// 3.1.2): the cited element's for an away element. Null when it has
    /// none, or no name.
    pub name_language: Option<String>,
    /// The `lang` of `statement`: of the value shown in the interface
    /// language (LG5). Null when it has none, or no statement.
    pub statement_language: Option<String>,
    /// The node again, under another of its parents than the one the
    /// diagram places it by (SP8): a leaf, whose children are under the
    /// node's own row. Every node has one row that is not a reference.
    pub reference: bool,
    /// GSN's defeated decorator is on the node (GSN v3 §1:6.2.4; challenges
    /// plan DF3, DF7): its own defeat, or, for an away element, the cited
    /// element's. The Navigator marks it (DF10).
    pub defeated: bool,
    /// The to-be-supported-by-contract decorator (R29), drawn instead of
    /// the undeveloped one, which it excludes.
    pub supported_by_contract: bool,
    /// The uninstantiated decorator (R13): the element is abstract.
    pub uninstantiated: bool,
    /// The public decorator (R26): an interface of its module cites it.
    pub public: bool,
    /// An away element (R19, R25): the module identifier its compartment
    /// draws (MX5). Null for any other node.
    pub away: Option<String>,
    /// A review can check it: SCCG has a role for it (SG3). Not an away
    /// element, reviewed where it belongs, nor a reference to a module or
    /// a contract, a choice, or a node GSN has no symbol for (#1490).
    pub reviewable: bool,
    /// The line that puts the row under the row above it, as the diagram
    /// draws it: what the row is to its parent. Null for a root. A row
    /// says it so that the Navigator, the diagram's text alternative,
    /// tells context from support (WCAG 1.3.1, #1294).
    pub relation: Option<OutlineRelation>,
    /// The line in `relation` is declared defeated (GSN v3 Table 1:6-2;
    /// DF4): the diagram draws its cross on it. False for a root.
    pub line_defeated: bool,
    /// The line in `relation`, as the diagram's edge names it: its
    /// relationship and its two ends. The canvas selects it from the row
    /// (Alt+Up, #1291); every line the diagram draws is one row's. Null for
    /// a root.
    pub line: Option<CseLine>,
}

/// What a row of the outline is to the row above it, by the line that puts
/// it there.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub enum OutlineRelation {
    /// It supports its parent: a SupportedBy line.
    Supports,
    /// Its parent is read in its context: an InContextOf line.
    InContextOf,
    /// It challenges its parent: a challenge pointing at the node.
    Challenges,
    /// It challenges the line to its parent: a challenge pointing at a
    /// relationship, placed by the line's premise or context.
    ChallengesLine,
    /// A cited relationship, drawn as none of GSN's (E9).
    Neutral,
}

/// A package of the open file, for the Case Explorer. The packages come
/// depth first; a package's parent is the nearest one before it with a
/// smaller level.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct Package {
    /// The SACM id.
    pub id: String,
    /// 1 for a package at the top of the file.
    pub level: u32,
    /// The SACM class, such as `ArgumentPackage`: the frontend words it.
    pub kind: String,
    pub name: Option<String>,
    /// The `lang` of its name (LG6), which the Case Explorer's text takes
    /// (WCAG 3.1.2). Null when it has none, or no name.
    pub name_language: Option<String>,
    /// How many elements it holds directly, utility elements (descriptions,
    /// notes, tagged values) aside.
    pub elements: u32,
    /// For an argument package or a contract module the view draws, why it
    /// cannot be removed (W59, W73): `AF-EDIT-061` when it holds elements,
    /// `AF-EDIT-062` when something outside it refers to it or into it,
    /// `AF-EDIT-063` when it is all the file holds; null when it can be.
    /// For a pattern package of the case, why it cannot be removed whole
    /// (W82): `AF-EDIT-106` while an instance names one of its elements,
    /// `AF-EDIT-062` when anything else outside it refers into it,
    /// `AF-EDIT-108` when it holds a link to another file or content not
    /// read, `AF-EDIT-089` when XMI metadata names it; null when it can be. Null
    /// for every other package, which is not removed from the Case
    /// Explorer.
    pub removal_refusal: Option<String>,
    /// Whether its row opens a diagram (`show_package`): an argument
    /// package with an argument view, which one that holds modules and no
    /// argument has not (MX21 a), a contract module the view draws (R30),
    /// or a pattern package of the case, whose row opens the pattern's
    /// diagram, read only (TP14).
    pub opens: bool,
    /// Whether it has an architecture view (`show_architecture`; contracts
    /// plan CA9): an argument package that holds modules, mixed or not
    /// (MX21), or an assurance case package, whose view is the whole
    /// case's.
    pub architecture: bool,
    /// Whether it is an argument package that holds argument packages: a
    /// module of modules (MX21 a). New Module… on its row adds one inside
    /// it.
    pub holds_modules: bool,
    /// Whether it is a confidence module: an argument package whose top
    /// goals all are confidence arguments, Claims an ACP names (A11 of the
    /// ACP plan, derived; nothing in the file says so).
    pub confidence: bool,
    /// For an argument package, why no module can be added inside it:
    /// `AF-EDIT-087` when it holds an argument (MX21 a); null when one can.
    /// Null for every other package.
    pub inside_refusal: Option<String>,
    /// Whether it is a pattern package of the case, the copy of a pattern a
    /// use made, or inside one (TP14): read only, so nothing is added to,
    /// renamed in or removed from it (`AF-EDIT-103`). Only the pattern
    /// package itself opens a diagram: the pattern's, read only.
    pub pattern: bool,
    /// For a pattern package of the case, the version of the pattern it is
    /// a copy of (TP14), which tells two copies of one pattern apart; null
    /// for every other package.
    pub pattern_version: Option<String>,
    /// Whether it is the case's own package, whose name is the case's and
    /// is set from its row (`set_case_name`, W93): at the top of the file,
    /// and no pattern's.
    pub the_case: bool,
    /// For a module, a contract module or the case's own package, its
    /// description in each language it holds (W102, #1358), which Element
    /// Properties shows and sets with nothing selected: empty when it has
    /// none. Null for every other package, an interface, a pattern's copy
    /// and what it holds, and every package of a pattern file, whose
    /// root's description is the pattern's (W77).
    pub description: Option<LangText>,
    /// Whether the whole case's architecture view draws it (CA9): a module
    /// or contract module held in no module, no pattern's. With more than
    /// one such, the file's row and a file opened show that view (#1304).
    pub case_module: bool,
    /// For an argument interface (`ArgumentPackageInterface`), the argument
    /// package it implements, the module it belongs to (SACM 2.3 §11.6),
    /// whose diagram its row shows (#1309); null for every other package,
    /// for an interface that names none or a module with no argument view,
    /// and for one in a pattern's copy (TP14).
    pub implements: Option<String>,
    /// For an argument interface, the SACM ids of the elements it publishes
    /// (R26): its public elements, which its row marks in its module's
    /// diagram (#1309). Empty for every other package.
    pub publishes: Vec<String>,
}

// ===== The render model =====

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
pub struct Point {
    pub x: f32,
    pub y: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

/// A GSN shape inside `rect`.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Shape {
    Rectangle {
        rect: Rect,
    },
    /// The top edge moved right by `skew`, the bottom edge left.
    Parallelogram {
        rect: Rect,
        skew: f32,
    },
    RoundedRectangle {
        rect: Rect,
        radius: f32,
    },
    Ellipse {
        rect: Rect,
    },
    Circle {
        rect: Rect,
    },
    /// A semi-ellipse `dome` tall across the whole width, on a rectangle:
    /// an away assumption or justification, and, `dome` half the width, a
    /// semi-circle, an away solution (GSN v3 Table 1:4-1).
    Dome {
        rect: Rect,
        dome: f32,
    },
    /// A rectangle with its top corners rounded by `radius` and its bottom
    /// corners square: an away context (GSN v3 Table 1:4-1).
    RoundedTop {
        rect: Rect,
        radius: f32,
    },
    /// A rectangle with a smaller one, `tab`, adjoining it at the top left:
    /// a module reference (GSN v3 Table 1:4-1).
    ModuleReference {
        rect: Rect,
        tab: Rect,
    },
    /// A rectangle with two smaller ones of equal size adjoining it, `tab`
    /// at the top left and `bottomTab` at the bottom right: a contract
    /// reference (GSN v3 Table 1:4-1).
    ContractReference {
        rect: Rect,
        tab: Rect,
        #[serde(rename = "bottomTab")]
        bottom_tab: Rect,
    },
    /// Drawn so it reads as no GSN element: dashed.
    Neutral {
        rect: Rect,
    },
    /// A choice (E14): a solid diamond, its corners at the middle of each
    /// side of `rect`.
    Diamond {
        rect: Rect,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub enum TextRole {
    Identifier,
    Name,
    Statement,
    /// In a package's diagram, `[name]` of the other package a node belongs
    /// to.
    Package,
    /// An assurance claim point's label.
    Acp,
    /// A solid ball's label: multiplicity (E13).
    Multiplicity,
    /// A choice's label beside its diamond, "m of n" (E14).
    Choice,
    /// The module identifier in an away element's compartment.
    Module,
    /// The name an off-diagram decorator gives, in a split export only
    /// (DX9): never in the canvas's diagram.
    OffDiagram,
    /// An interface connector's interface identifier (CA11).
    Interface,
}

/// One line of text, drawn with the measured faces in their order:
/// `'DATUM Measured Sans', 'DATUM Measured Sans JP'`.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct TextLine {
    pub text: String,
    pub role: TextRole,
    pub x: f32,
    pub baseline: f32,
    /// The measured width, which `measureText` should match.
    pub width: f32,
    pub size: f32,
    /// 400 or 600.
    pub weight: u16,
}

/// A stretch of a node's statement that uses a term, on one line (L5): its
/// underline, and where the pointer finds it. A use that wraps is a mark on
/// each line, with the same `occurrence`.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct TermMark {
    /// The term's SACM id.
    pub term: String,
    /// Which use of the statement, from 0 in text order.
    pub occurrence: u32,
    pub x: f32,
    pub baseline: f32,
    pub width: f32,
    pub size: f32,
}

/// A stretch of a node's drawn name or statement that is a web address, on
/// one line (#1038, CS4): its underline, and where the pointer finds it. An
/// address that wraps is a mark on each line, with the same `occurrence`.
/// The page links it only if its parser reads `address` as one (CS3).
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct LinkMark {
    /// The whole address, as the text writes it.
    pub address: String,
    /// Which address of the node, from 0: the name's, then the statement's.
    pub occurrence: u32,
    pub x: f32,
    pub baseline: f32,
    pub width: f32,
    pub size: f32,
}

/// GSN's defeated decorator (Tables 1:6-1 and 1:6-2): two strokes, each
/// drawn from its first point to its second, in the line's colour.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct Cross {
    pub strokes: [[Point; 2]; 2],
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Decorator {
    /// A hollow diamond.
    Undeveloped { centre: Point, half: f32 },
    /// GSN's defeated decorator over the node, from corner to corner of
    /// its shape (DF3, DF7): drawn after the node's text, over it.
    Defeated { cross: Cross },
    /// A hollow triangle, apex up: the upper half of the diamond about the
    /// same centre. Drawn after a diamond, the two are the combined mark.
    Uninstantiated { centre: Point, half: f32 },
    /// A choice's label, to the right of its diamond (E14).
    ChoiceLabel { label: TextLine },
    /// The `A` or `J` of an Assumption or Justification.
    Letter {
        text: String,
        x: f32,
        baseline: f32,
        size: f32,
    },
    /// The public decorator (R26): a miniature module symbol at the top
    /// right, its `tab` on the top left of its `symbol`, outlined and not
    /// shaded (GSN v3 Table 1:4-1).
    Public { symbol: Rect, tab: Rect },
    /// The to-be-supported-by-contract decorator (R29): a miniature
    /// contract module symbol centred immediately below a Goal, `tabs` of
    /// equal size adjoining its `symbol` at the top left and the bottom
    /// right, outlined (GSN v3 Table 1:4-1). Drawn before a triangle about
    /// the same centre, the two are the table's combined mark.
    Contract { symbol: Rect, tabs: [Rect; 2] },
    /// An interface connector of the architecture view (GSN v3 Table 1:4-3;
    /// contracts plan CA11): a small `square` centred on the module
    /// symbol's edge, outlined, and the interface identifier beside it.
    Connector {
        square: Rect,
        label: TextLine,
        /// The SACM ids of the interfaces, in the order the label names
        /// them.
        interfaces: Vec<String>,
    },
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct DiagramNode {
    /// The SACM id.
    pub id: String,
    /// A copy of a shared leaf (#996): the SACM id of the node it is drawn
    /// under. Every copy has the element's `id`, and selecting, editing and
    /// marking act on the id, so on every copy; the id and this key the node
    /// drawn. Null for a node drawn once.
    pub copy_under: Option<String>,
    /// In a package's diagram, the SACM id of the other argument package the
    /// node belongs to, whose name its `package` lines show; null otherwise.
    pub package: Option<String>,
    pub kind: NodeKind,
    pub shape: Shape,
    pub text: Vec<TextLine>,
    /// Where its statement uses terms, in text order.
    pub terms: Vec<TermMark>,
    /// The web addresses its drawn name and statement hold, in text order
    /// (#1038).
    pub links: Vec<LinkMark>,
    pub decorators: Vec<Decorator>,
    /// An away element's module compartment, or null (R19, MX14).
    pub away: Option<AwayMark>,
    /// A module reference (R27): the SACM id of the argument package it
    /// names, whose diagram a click on its tab opens; a contract reference
    /// (R28): its contract module's, unless that is not drawn
    /// (`AF-VIEW-022`); a symbol of the architecture view (CA13): its
    /// module's or contract module's, which a click anywhere on it opens.
    /// Null for any other node.
    pub opens_module: Option<String>,
    /// A module symbol of the architecture view whose module holds modules
    /// (MX21): a click opens its architecture view rather than its
    /// argument view (CA13).
    pub opens_architecture: bool,
    /// Everything drawn for the node. No two nodes' bounds overlap.
    pub bounds: Rect,
}

/// The lower compartment of an away goal, assumption, justification,
/// solution or context (GSN v3 Table 1:4-1): a line across the shape at `divider`, and below it
/// the module symbol and the module identifier.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct AwayMark {
    /// The line across the shape, from its left side to its right.
    pub divider: f32,
    /// The module symbol's body, shaded, and the tab on its top left.
    pub symbol: Rect,
    pub tab: Rect,
    /// The module identifier, wrapped: a click on it opens `package` with
    /// `cites` selected.
    pub label: Vec<TextLine>,
    /// The SACM id of the element repeated.
    pub cites: String,
    /// The SACM id of the argument package that holds it.
    pub package: String,
    /// The linked file that holds it, by the `href`'s document part
    /// (module files plan SF3): read-only and not shown, so nothing opens
    /// from the mark. Null for an element of this file.
    pub file: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub enum EdgeKind {
    SupportedBy,
    InContextOf,
    /// A counter relationship: it points at what it challenges.
    Challenge,
    /// A cited relationship, drawn as none of GSN's (E9).
    Neutral,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub enum LineStyle {
    /// SupportedBy and InContextOf.
    Solid,
    /// A challenge.
    Dashed,
    /// A neutral edge.
    Dotted,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub enum Arrowhead {
    Filled,
    Hollow,
    /// Two strokes.
    Open,
    /// None: the line into a choice's diamond (E14). `head` is the tip
    /// three times.
    None,
}

/// A further arrowhead of an architecture view's line (GSN v3 Table 1:4-4).
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct Head {
    pub arrowhead: Arrowhead,
    /// The tip, then the other two corners.
    pub points: Vec<Point>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct DiagramEdge {
    /// The SACM id of the relationship.
    pub relationship: String,
    pub from: String,
    /// The SACM id of what the arrow points at: a node, or a relationship
    /// when `to_relationship` is set.
    pub to: String,
    /// A challenge of a relationship: the tip is on that relationship's line.
    pub to_relationship: bool,
    pub kind: EdgeKind,
    pub line: LineStyle,
    /// From the `from` node's outline to the arrowhead. A curve is given as
    /// the points along it.
    pub points: Vec<Point>,
    pub arrowhead: Arrowhead,
    /// The tip, on what the arrow points at, then the other two corners.
    pub head: Vec<Point>,
    /// The assurance claim points on the line, each a solid square with its
    /// label beside it; on a relationship's first edge only.
    pub acps: Vec<AcpMark>,
    /// GSN's ball of multiplicity or optionality on the line, just before
    /// the arrowhead, or null (E13).
    pub multiplicity: Option<MultiplicityMark>,
    /// GSN's defeated decorator on a defeated relationship's first edge,
    /// clear of its ACPs and its ball (Table 1:6-2; DF4), or null.
    pub cross: Option<Cross>,
    /// The architecture view's further arrowheads (Table 1:4-4): a
    /// composite relationship's second chevron, and the heads at the
    /// `from` end of a link with a relationship running back. Empty in an
    /// argument view.
    pub heads: Vec<Head>,
    /// Everything drawn for the edge, for culling.
    pub bounds: Rect,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct Diagram {
    pub nodes: Vec<DiagramNode>,
    pub edges: Vec<DiagramEdge>,
    pub bounds: Rect,
}

/// The legend of GSN's symbols (#1320): a small diagram for each symbol,
/// drawn as the diagram is, which the frontend words by its code; and the
/// symbols the diagram shown draws, the legend's "In this case".
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct Legend {
    /// Every symbol, in the legend's order: by group, as GSN v3 lists them.
    pub entries: Vec<LegendEntry>,
    /// The symbols the diagram shown draws, in the legend's order: none
    /// while nothing is open, and in the architecture view, whose symbols
    /// the legend does not list.
    pub used: Vec<LegendSymbol>,
}

/// A symbol of the legend and the diagram that draws it.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct LegendEntry {
    pub symbol: LegendSymbol,
    /// The heading it is listed under.
    pub group: LegendGroup,
    pub diagram: Diagram,
}

/// A symbol of the legend: `af_layout::legend::Symbol`, as its code.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub enum LegendSymbol {
    Goal,
    Strategy,
    Solution,
    Context,
    Assumption,
    Justification,
    SupportedBy,
    InContextOf,
    Undeveloped,
    Uninstantiated,
    Multiplicity,
    Optionality,
    Choice,
    AwayGoal,
    AwaySolution,
    AwayContext,
    AwayAssumption,
    AwayJustification,
    ModuleReference,
    ContractReference,
    Public,
    SupportedByContract,
    AssuranceClaimPoint,
    Challenge,
    Defeated,
}

/// A heading of the legend: `af_layout::legend::Group`, as its code.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub enum LegendGroup {
    Elements,
    Relationships,
    Decorators,
    Modules,
    Confidence,
}

/// A GSN element kind that can be added: the six of the core notation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub enum ElementKind {
    Goal,
    Strategy,
    Solution,
    Context,
    Assumption,
    Justification,
}

/// A text of a node that Element Properties changes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub enum TextField {
    /// The GSN identifier.
    Identifier,
    Name,
    /// The statement: SACM's description.
    Statement,
    /// The label of the solid ball on the line into the node (W56): an
    /// implementation constraint of its element.
    MultiplicityLabel,
    /// Its participant text in a pattern (GSN v3 §1:3.4.6; R33, W78): the
    /// tagged value `assuranceForge.pattern.participant`. Only in a pattern
    /// file (`AF-EDIT-090`).
    Participant,
}

/// What moving a statement's text to another language does when that
/// language holds a text already (#1307): refused, the two swapped, or the
/// one there replaced.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub enum WhenHeld {
    /// Refused, `AF-EDIT-135`: nothing is replaced unasked.
    #[default]
    Refuse,
    /// The two texts change languages.
    Swap,
    /// The text there is deleted, and the one moved takes its place.
    Replace,
}

/// One kind the add menu lists, and whether it can be chosen.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct AddChoice {
    pub kind: ElementKind,
    /// Why it cannot be added there (`AF-EDIT-001` to `AF-EDIT-006`, and
    /// `AF-EDIT-086` in a module that holds modules), or null when it can.
    /// The menu leaves out a kind that cannot be added.
    pub refusal: Option<String>,
    /// Adding it also clears the parent Goal's undeveloped decorator (W11),
    /// which the diagram then shows; the menu has no notes.
    pub develops: bool,
    /// A Goal under a Strategy or a choice: the relationship it becomes one
    /// more premise of, when that keeps its description, written for the
    /// premises it had (W3, W25, #944), by the identifier of what it is to,
    /// as a move's `described`. Empty when refused.
    pub described: Vec<String>,
    /// With `AF-EDIT-015`, the line it is refused for when that is what the
    /// line holds (#940); null otherwise.
    pub held: Option<HeldLine>,
}

/// The add menu for a node, or for the empty canvas, at `revision`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct AddChoices {
    pub revision: u32,
    /// The six kinds, in the order the standard introduces them.
    pub choices: Vec<AddChoice>,
}

/// Defeat on a node's or a line's menu, at `revision` (W87, W88; DF5, DF6
/// of the challenges plan): Mark Defeated, or Clear Defeat when it is
/// defeated.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct DefeatChoice {
    pub revision: u32,
    /// It is drawn defeated, with the cross: its own defeat, or, for an
    /// away element, the cited element's (DF7).
    pub defeated: bool,
    /// Why it cannot be marked (or, when `defeated`, cleared), or null when
    /// it can: `AF-EDIT-118`, no challenge targets it (DF6); `AF-EDIT-117`,
    /// a Strategy, a Solution, a Context or another node SACM 2.3 cannot
    /// declare defeated (DF5); `AF-EDIT-067`, an away element (DF7);
    /// `AF-EDIT-027`, a line other than its relationship's first;
    /// `AF-EDIT-002`, drawn neutral; `AF-EDIT-119`, a defeat that records
    /// no declaration to restore.
    pub refusal: Option<String>,
}

/// One away kind the add menu lists for a node (W60, W61).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct AwayChoice {
    /// `goal`, `solution`, `context`, `assumption` or `justification`.
    pub kind: ElementKind,
    /// Why it cannot be added joined as its kind is (an away goal by
    /// support, an away solution as evidence, the others as context), or
    /// null: `AF-EDIT-001` to
    /// `AF-EDIT-006` as an add, `AF-EDIT-011`, `AF-EDIT-064` (no other
    /// module holds one), `AF-EDIT-066` (under an away element).
    pub refusal: Option<String>,
    /// For an away goal, why it cannot be added as context instead (GSN v3
    /// §1:4.3.8), or null; for the others the same as `refusal`.
    pub context_refusal: Option<String>,
    /// An away goal joined by support under a Strategy: the relationship it
    /// becomes one more premise of, when that keeps its description (W60,
    /// W3, W25, #944), as an add's `described`. Empty when `refusal` is
    /// not null.
    pub described: Vec<String>,
}

/// An element an away element may repeat (MX7), as the dialog lists it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct AwayCandidate {
    /// The SACM id.
    pub id: String,
    /// `goal`, `solution`, `context`, `assumption` or `justification`:
    /// which away kind repeats it.
    pub kind: NodeKind,
    pub identifier: String,
    pub name: Option<String>,
    /// In the interface language.
    pub statement: Option<String>,
    /// The `lang` of each, which the dialog's text takes (WCAG 3.1.2,
    /// #1190). Null for one in no language.
    pub name_language: Option<String>,
    pub statement_language: Option<String>,
}

/// Another argument package of the file whose elements an away element may
/// cite (MX6), with those elements in the order the diagram draws them.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct AwayModule {
    /// The SACM id.
    pub id: String,
    /// Its module identifier (MX5).
    pub identifier: String,
    /// What may be cited of it: any element of the kind, or, when it has an
    /// interface, those an interface publishes (MX6 c).
    pub elements: Vec<AwayCandidate>,
    /// An interface implements it, so `elements` lists only what an
    /// interface publishes (MX6 c, MX16): the dialog says so.
    pub interface: bool,
    /// A module reference under the node may name it (W68): it is not the
    /// parent's module, does not hold it, and its module references do not
    /// lead back to either (`AF-EDIT-076`).
    pub referable: bool,
    /// It holds modules (MX21 a): a module of modules, whose elements are
    /// its contained modules', each listed by itself. The away dialog
    /// leaves out one with nothing to cite; a module reference may name it.
    pub holds_modules: bool,
    /// The linked file that holds it, by the `href`'s document part, or
    /// null for a module of this file (module files plan SF4). Then `id`
    /// and each element's `id` are that file's ids behind its document part
    /// and `#` (`linked-steering.sacm.xmi#SG2`), which `addAway` takes as
    /// `cites`, and the away element cites it by that `href`.
    pub file: Option<String>,
}

/// Whether a module reference can go under a node (W68; GSN v3 Table
/// 1:4-2).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct ReferenceChoice {
    /// Why it cannot be added in support, by evidence, or null:
    /// `AF-EDIT-001` to `AF-EDIT-006` as an add, `AF-EDIT-011` (support
    /// under a Strategy), `AF-EDIT-066` (under an away element),
    /// `AF-EDIT-074` (under a reference), `AF-EDIT-076` (no module it may
    /// name).
    pub refusal: Option<String>,
    /// Why it cannot be added as context, or null, with the same codes.
    pub context_refusal: Option<String>,
}

/// The away elements the add menu offers under a node, at `revision`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct AwayChoices {
    pub revision: u32,
    /// The away goal, solution, context, assumption and justification, in
    /// that order (GSN v3 Table 1:4-1's).
    pub kinds: Vec<AwayChoice>,
    /// Every module of the case other than the parent's, in document order,
    /// each with the elements one of them may cite, possibly none (MX6).
    pub modules: Vec<AwayModule>,
    /// The module reference (W68).
    pub reference: ReferenceChoice,
}

/// A module the New Contract Module dialog offers as a participant (W71;
/// contracts plan CA2, CA8).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct ContractParticipant {
    /// The argument package's SACM id, which the command names.
    pub id: String,
    /// Its module identifier (MX5).
    pub identifier: String,
    /// Why it cannot take part, or null: `AF-EDIT-083` when it has no
    /// interface, `AF-EDIT-071` when it has several.
    pub refusal: Option<String>,
}

/// The modules a new contract module may relate, at `revision`, in
/// document order.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct ContractParticipants {
    pub revision: u32,
    pub modules: Vec<ContractParticipant>,
}

/// The contract table of a contract module (GSN v3 Table 2:9-1; contracts
/// plan CA14): derived, read-only, nothing stored. Each part is read as the mapping
/// record's "The contract table" says.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct ContractTable {
    /// The document's revision it was read at.
    pub revision: u32,
    /// The SACM id of the contract module (an `ArgumentPackageBinding`).
    pub contract: String,
    /// Its contract identifier (R28).
    pub identifier: String,
    /// "Participant Modules", in the file's order.
    pub participants: Vec<ContractTableParticipant>,
    /// "Goals Matched Between Participant Modules" (§2:9.4.2 step 1).
    pub matched: Vec<ContractTableMatch>,
    /// "Context and Solutions held to be consistent" (step 2).
    pub consistent: Vec<ContractTableHeld>,
    /// "Resolved Away element references between participant modules"
    /// (step 3).
    pub references: Vec<ContractTableReference>,
}

/// A module the contract table names.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct ContractTableModule {
    /// The SACM id of the argument package.
    pub id: String,
    /// Its module identifier (MX5).
    pub identifier: String,
}

/// A participant of a contract module: an interface and its module.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct ContractTableParticipant {
    /// The SACM id the binding names.
    pub id: String,
    /// Its identifier (MX5).
    pub identifier: String,
    /// It is an interface, as SACM 2.3 asks; else an argument package.
    pub interface: bool,
    /// The module it is the interface of, or the package itself; null when
    /// it implements none.
    pub module: Option<ContractTableModule>,
}

/// An element of a participant module that an away element repeats.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct ContractTableElement {
    /// The SACM id of the away element, which the diagram draws.
    pub away: String,
    /// The SACM id of the module whose diagram draws the away element: the
    /// contract module, or the participant module referring.
    pub held: Option<String>,
    /// The SACM id of the element it repeats (R20).
    pub element: String,
    pub kind: NodeKind,
    pub identifier: String,
    pub name: Option<String>,
    pub statement: Option<String>,
    /// The `lang` of each, which the table's text takes (#1190). Null for
    /// one in no language.
    pub name_language: Option<String>,
    pub statement_language: Option<String>,
    /// The module that declares it.
    pub module: ContractTableModule,
}

/// A goal requiring support, and a goal addressing it, or none.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct ContractTableMatch {
    pub required: ContractTableElement,
    /// Null when nothing in the contract addresses a goal at its top.
    pub addressed: Option<ContractTableElement>,
}

/// A context, assumption, justification or solution held to be consistent.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct ContractTableHeld {
    pub element: ContractTableElement,
    /// The goals it is context of or evidence for, as the away goals of the
    /// contract module repeat them.
    pub of: Vec<ContractTableElement>,
}

/// An away element of one participant module citing an element of another.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct ContractTableReference {
    /// The element cited, and the module declaring it (its owner).
    pub element: ContractTableElement,
    /// The participant module referring to it.
    pub referenced_from: ContractTableModule,
    /// Resolved against the published interface (step 3): a participant
    /// interface publishes it. When no interface of its module publishes
    /// it, AF-GSN-016 also reports the away element in the problem list.
    pub published: bool,
}

/// An away element that cites what a removal would delete (W63, MX13).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct RemovalCiter {
    /// The SACM id of the away element.
    pub id: String,
    pub kind: NodeKind,
    /// Its identifier: the cited element's (MX4).
    pub identifier: String,
    /// The module identifier (MX5) of the argument package it is in, or its
    /// id when it is in none.
    pub module: String,
}

/// One node a removal deletes, as the confirmation lists it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct RemovalNode {
    /// A confidence Claim an ACP shows as its description, which is not
    /// drawn: it goes with the line that carries the ACP.
    pub acp_description: bool,
    /// The SACM id.
    pub id: String,
    pub kind: NodeKind,
    /// The GSN identifier.
    pub identifier: String,
    pub name: Option<String>,
    pub statement: Option<String>,
}

/// What removing a node would delete, at `revision`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct Removal {
    pub revision: u32,
    /// The nodes it deletes: the node chosen first, then what goes with it.
    /// Empty when it is refused.
    pub nodes: Vec<RemovalNode>,
    /// The labels of the assurance claim points it takes, such as
    /// `ACP2[Confidence]`, other than descriptions, which `nodes` lists.
    pub acps: Vec<String>,
    /// Why it cannot be removed (`AF-EDIT-011`, `AF-EDIT-015`,
    /// `AF-EDIT-120` when a line that would lose it as a premise is
    /// challenged, `AF-EDIT-116` when that line is defeated,
    /// `AF-EDIT-068` when away elements cite what it would delete, or
    /// `AF-EDIT-005` when a Strategy kept has no package to hold the place
    /// of its next Goal), or null when it can. The frontend words it.
    pub refusal: Option<String>,
    /// With `AF-EDIT-068`, the away elements that cite what it would
    /// delete, in the order the diagram draws them (W63); empty otherwise.
    pub cited_by: Vec<RemovalCiter>,
    /// The citations in interfaces that publish a node it deletes, which go
    /// with it (W18, MX16), in the order of `nodes`.
    pub publications: Vec<RemovalPublication>,
    /// The modules whose interface, made by the editor and left holding
    /// nothing by those citations, goes too, so they share everything
    /// again (MX16), by their module identifiers.
    pub shared_again: Vec<String>,
    /// The relationships that stay, losing a premise, and keep their
    /// description, which may still speak of what went (W18, #929): by the
    /// identifier of what each is to (its target, or for a challenge of a
    /// line the node that line leaves), each once.
    pub described: Vec<String>,
    /// With `AF-EDIT-015`, the line it is refused for when that is what the
    /// line holds (#940); null otherwise.
    pub held: Option<HeldLine>,
}

/// A citation in an interface that a removal takes with the node it
/// publishes (W18, MX16).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct RemovalPublication {
    /// The SACM id of the citation in the interface.
    pub citation: String,
    /// The SACM id of the node it publishes.
    pub element: String,
    /// That node's identifier.
    pub identifier: String,
    /// The module identifier (MX5) of the interface that holds it.
    pub interface: String,
}

/// What removing an assurance claim point would delete, at `revision`
/// (W35).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct AcpRemoval {
    pub revision: u32,
    /// The ACP's label, such as `ACP1` or `ACP2[Confidence]`.
    pub label: String,
    /// The description the ACP shows, which goes with it; null for a
    /// confidence argument, a goal of the line's argument, or a description
    /// another ACP also shows.
    pub description: Option<RemovalNode>,
    /// The confidence argument, which the user keeps or deletes with the
    /// ACP: in a package of its own, or a goal of the line's package made for
    /// the ACP (A10); null for any other Claim in the line's package.
    pub argument: Option<ConfidenceArgument>,
    /// Why it cannot be removed (`AF-EDIT-031`), or null when it can. The
    /// frontend words it.
    pub refusal: Option<String>,
}

/// What removing one line would take with it, at `revision` (W37).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct LineRemoval {
    pub revision: u32,
    /// The labels of the assurance claim points that go with the line, such
    /// as `ACP2[Confidence]`. A description goes with its ACP; a confidence
    /// argument in a package of its own stays.
    pub acps: Vec<String>,
    /// Why it cannot be removed (`AF-EDIT-005`, `AF-EDIT-015`, `AF-EDIT-036`
    /// to `AF-EDIT-039`), or null when it can. The frontend words it.
    pub refusal: Option<String>,
    /// The ball on the line, which goes with it (W37, W55), or null.
    pub ball: Option<BallGone>,
    /// With `AF-EDIT-015`, the line it is refused for when that is what the
    /// line holds (#940); null otherwise.
    pub held: Option<HeldLine>,
}

/// A ball of multiplicity or optionality that goes with its line, when the
/// line is removed or its node moved to the top level (W37, W21): the
/// node keeps its uninstantiated mark.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct BallGone {
    pub kind: MultiplicityKind,
    /// Its label goes too.
    pub labelled: bool,
    /// The element is uninstantiated, and keeps its mark.
    pub marked: bool,
}

/// A confidence argument the removal of its ACP may delete, as it lists it:
/// in an argument package of its own, or a goal of the line's own package
/// made for the ACP (A10).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct ConfidenceArgument {
    /// The SACM id of its package, which goes with it; null for a goal of
    /// the line's own package, whose package stays (A10).
    pub package: Option<String>,
    /// The package's name; null when it has none, or a blank one, or for a
    /// goal of the line's own package.
    pub name: Option<String>,
    /// The nodes deleting it deletes: the confidence goal first.
    pub nodes: Vec<RemovalNode>,
    /// Why it cannot be deleted with the ACP (`AF-EDIT-015`), or null when it
    /// can. The ACP alone may still be removed.
    pub refusal: Option<String>,
}

/// Whether one node can take a moved one, or a connected one
/// (`ConnectTargets`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct MoveTarget {
    /// The SACM id of the node.
    pub id: String,
    /// Why the moved node cannot go under it (`AF-EDIT-001` to `AF-EDIT-004`,
    /// `AF-EDIT-018` to `AF-EDIT-020`, `AF-EDIT-025`, `AF-EDIT-122`; and, from the
    /// operations the move would make there, `AF-EDIT-005`, `AF-EDIT-015`,
    /// `AF-EDIT-017`, `AF-EDIT-116` or `AF-EDIT-120`), or null when it can.
    /// The frontend words it.
    pub refusal: Option<String>,
    /// Moving there also clears this Goal's undeveloped decorator.
    pub develops: bool,
    /// The relationships that stay, gain or lose the node as a premise
    /// there, and keep their description, written for the premises they
    /// had (W25, #937): by the identifier of what each is to, each once, as
    /// a removal's `described`. Empty when refused.
    pub described: Vec<String>,
    /// With `AF-EDIT-015`, the line it is refused for when that is what the
    /// line holds (#940); null otherwise.
    pub held: Option<HeldLine>,
}

/// Whether one node can take a connected one, or, from the parent's side
/// (`Core::connect_children`, W96), whether one node can be connected under
/// it (#1324).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct ConnectTarget {
    /// The module identifier (MX5) of the module that holds the node, where
    /// the connection may be made there, for the list it is chosen from
    /// (#1324); null where it may not, or where the node is in no module.
    pub module: Option<String>,
    /// The SACM id of the node.
    pub id: String,
    /// Why the connection cannot be made there by any line, or null when it
    /// can. The frontend words it.
    pub refusal: Option<String>,
    /// Connecting there by support also clears the parent's undeveloped
    /// decorator.
    pub develops: bool,
    /// The relationships that gain the node as a premise there and keep
    /// their description (W25, #937), as a move's place's.
    pub described: Vec<String>,
    /// With `AF-EDIT-015`, the line it is refused for when that is what the
    /// line holds (#940); null otherwise.
    pub held: Option<HeldLine>,
    /// It may be connected there by a support line.
    pub support: bool,
    /// It may be connected there by a context line. With `support` too, the
    /// user is asked which (an away goal or a module reference joined to
    /// nothing, or a goal of another module cited by a new away goal).
    pub context: bool,
    /// From the parent's side, for an element of another module: the SACM id
    /// of the away element of the parent's module that cites it and is
    /// joined to nothing, connected in its place; null otherwise.
    pub reuses: Option<String>,
    /// From the parent's side, for an element of another module: a new away
    /// element citing it is made in the parent's module (W60, W66).
    pub cites: bool,
}

/// Where the node `id` may be given another parent, or its first, at
/// `revision` (W47 to W50); or, from `Core::connect_children`, what may be
/// connected under the node `id` (W96). Each node's `refusal` is one of
/// `AF-EDIT-001`, `AF-EDIT-003`, `AF-EDIT-004`, `AF-EDIT-011`,
/// `AF-EDIT-015`, `AF-EDIT-018` to `AF-EDIT-020`, `AF-EDIT-122`, and from
/// the parent's side also a node's own (`AF-EDIT-017`, `AF-EDIT-048`,
/// `AF-EDIT-055`) or an away element's (`AF-EDIT-064`, `AF-EDIT-065`,
/// `AF-EDIT-073`), or null when the node can take it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct ConnectTargets {
    pub revision: u32,
    /// The SACM id of the node to connect, or of the parent.
    pub id: String,
    /// Why the node cannot be connected at all (`AF-EDIT-002`, `AF-EDIT-005`,
    /// `AF-EDIT-011`, `AF-EDIT-017`, `AF-EDIT-048`), or nothing connected
    /// under the parent (`AF-EDIT-001`, `AF-EDIT-002`, `AF-EDIT-005`,
    /// `AF-EDIT-011`, `AF-EDIT-066`, `AF-EDIT-074`, `AF-EDIT-079`, `AF-EDIT-114`), or null
    /// when it can. `nodes` is then empty.
    pub refusal: Option<String>,
    /// Every node of the diagram, in its order.
    pub nodes: Vec<ConnectTarget>,
}

/// Whether one line can take a moved challenge.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct MoveLine {
    /// The SACM id of the relationship the line is drawn for.
    pub relationship: String,
    /// The nodes the line runs from and to.
    pub from: String,
    pub to: String,
    /// Why the challenge cannot go there (`AF-EDIT-002`, `AF-EDIT-004`,
    /// `AF-EDIT-005`, `AF-EDIT-011`, `AF-EDIT-018` to `AF-EDIT-020`,
    /// `AF-EDIT-027`), or
    /// null when it can.
    pub refusal: Option<String>,
}

/// What an assurance claim point's argument is (A3 of the ACP plan).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub enum AcpKind {
    /// A text, drawn only as the ACP.
    Description,
    /// A goal in the line's own argument package, a top goal beside its
    /// argument (A9).
    LocalGoal,
    /// A confidence argument in a new argument package.
    Argument,
}

/// One ACP a line's menu may offer.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct AcpChoice {
    pub kind: AcpKind,
    /// Why it cannot be added (`AF-EDIT-002`, `AF-EDIT-005`, `AF-EDIT-011`,
    /// `AF-EDIT-027`, `AF-EDIT-029`), or null when it can.
    pub refusal: Option<String>,
}

/// A goal that exists, which an ACP of the line may name (W36): the top
/// goal of an argument package, the line's own among them (A9).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct AcpGoal {
    /// The SACM id of its Claim.
    pub claim: String,
    /// The label the ACP would have, such as `ACP1[Confidence ACP1]`.
    pub label: String,
    /// Why the line's ACP cannot name it (`AF-EDIT-033`, `AF-EDIT-034`, or
    /// what refuses the line), or null when it can.
    pub refusal: Option<String>,
}

/// The ACPs a line's menu may offer, at `revision`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct AcpChoices {
    pub revision: u32,
    /// The identifier the next ACP takes, such as `ACP1`: what the interface
    /// names a confidence argument's package after.
    pub identifier: String,
    pub choices: Vec<AcpChoice>,
    /// The goals that exist an ACP of the line may name, in document order.
    pub goals: Vec<AcpGoal>,
}

/// An assurance claim point on an edge (GSN v3 Table 1:5-1).
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct AcpMark {
    /// The SACM id of the confidence Claim.
    pub claim: String,
    /// The SACM id of its argument package when another than the edge's:
    /// what a click opens. Null for a description.
    pub package: Option<String>,
    /// The square, centred on the line.
    pub square: Rect,
    pub label: TextLine,
}

/// Which ball (GSN v3 Table 1:3-1).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub enum MultiplicityKind {
    /// A solid ball: multiple instantiations.
    Many,
    /// A hollow ball: optional instantiation.
    Optional,
}

/// A ball on an edge (E13): a circle on the line just before the arrowhead,
/// solid for multiplicity and hollow for optionality, and a solid ball's
/// label beside it.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct MultiplicityMark {
    pub kind: MultiplicityKind,
    /// The circle's centre, on the line.
    pub centre: Point,
    pub radius: f32,
    /// Beside a solid ball, when it has one; null on a hollow ball.
    pub label: Option<TextLine>,
}

/// One ball a line's menu offers (W55): `kind` null for none.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct MultiplicityChoice {
    pub kind: Option<MultiplicityKind>,
    /// Why it cannot be chosen (`AF-EDIT-053`: no ball on such a line;
    /// `AF-EDIT-054`: the node is under several; `AF-EDIT-052`: an instance
    /// of a pattern element), or null when it can.
    pub refusal: Option<String>,
}

/// The balls a line's menu offers, at `revision` (W55).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct MultiplicityChoices {
    pub revision: u32,
    /// The SACM id of the node at the line's lower end, which holds the
    /// ball, and its GSN identifier.
    pub element: String,
    pub identifier: String,
    /// The ball the line carries, or null.
    pub current: Option<MultiplicityKind>,
    /// None, many and optional, in that order.
    pub choices: Vec<MultiplicityChoice>,
    /// A ball set marks the node uninstantiated too: it is not yet.
    pub marks: bool,
    /// The node has a label, which a hollow ball or none removes.
    pub labelled: bool,
    /// The node records a ball, which None removes: what a case's line menu
    /// offers, where a ball is not set (W65; `AF-EDIT-069`).
    pub removable: bool,
    /// The line goes into a choice (G5-Q1): the GSN identifier of the Goal
    /// above it, which names the choice, as `identifier` cannot, a choice
    /// showing none. Its mark, set with the ball, is not drawn (E14). Null
    /// for a line into any other node.
    pub choice: Option<String>,
    /// None clears the node's uninstantiated mark too: a choice whose mark
    /// nothing but its ball needs (W91), which the status then says.
    pub unmarks: bool,
}

/// Where the node `id` may be moved, at `revision`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct MoveTargets {
    pub revision: u32,
    /// The SACM id of the node to move.
    pub id: String,
    /// Why the node cannot be moved at all (`AF-EDIT-002`, `AF-EDIT-004`,
    /// `AF-EDIT-005`, `AF-EDIT-011`, `AF-EDIT-016`, `AF-EDIT-017`,
    /// `AF-EDIT-024`), or null when it can. `nodes` is then empty.
    pub refusal: Option<String>,
    /// Why it cannot be moved to the top level (`AF-EDIT-006`,
    /// `AF-EDIT-019`; and, from the operations the move would make,
    /// `AF-EDIT-005`, `AF-EDIT-015` or `AF-EDIT-017`), or null when it can.
    pub canvas: Option<String>,
    /// The ball on the node's line, which goes with the line when the node
    /// is moved to the top level (W21, W55), or null.
    pub canvas_ball: Option<BallGone>,
    /// The relationships that lose the node as a premise when it is moved
    /// to the top level and keep their description, as a place's
    /// `described` (#937).
    pub canvas_described: Vec<String>,
    /// With `AF-EDIT-015` for the top level, the line it is refused for, as
    /// a place's `held` (#940).
    pub canvas_held: Option<HeldLine>,
    /// Every node of the diagram, in its order.
    pub nodes: Vec<MoveTarget>,
    /// For a counter goal or counter evidence, every line of the diagram, in
    /// its order: a challenge may be moved onto a line (W32). Empty for any
    /// other node.
    pub lines: Vec<MoveLine>,
}

/// One module of the case, and whether Move to Module… may put the node
/// in it (W105, #1359).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct ModuleTarget {
    /// Its SACM id: an argument package or a contract module.
    pub package: String,
    /// Its module identifier (MX5), as the Case Explorer names it.
    pub identifier: String,
    /// Why the node cannot be moved into it (`AF-EDIT-019` its own,
    /// `AF-EDIT-080` a contract module, `AF-EDIT-086` a module of modules,
    /// `AF-EDIT-103` a pattern's copy, `AF-EDIT-140` an identifier it
    /// has, `AF-EDIT-142` an away element that would cite its own module,
    /// `AF-EDIT-143` a module reference that would stand for other goals,
    /// `AF-EDIT-076` a module reference that would name its own module),
    /// or null when it can.
    pub refusal: Option<String>,
    /// With `AF-EDIT-142`: the identifier of an away element that would
    /// cite its own module, which the reason names; null otherwise.
    pub away: Option<String>,
    /// With `AF-EDIT-143`: the identifier of a module reference that would
    /// stand for other goals, which the reason names; null otherwise.
    pub reference: Option<String>,
}

/// Which modules the node `id` may be moved into, at `revision` (W105,
/// #1359).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct ModuleTargets {
    pub revision: u32,
    /// The SACM id of the node to move.
    pub id: String,
    /// Why the node cannot be moved into any module (`AF-EDIT-011`,
    /// `AF-EDIT-079`, `AF-EDIT-103`, `AF-EDIT-005`, `AF-EDIT-141`), or
    /// null when it can. `modules` is then empty.
    pub refusal: Option<String>,
    /// The SACM id of the module it is in; null when refused.
    pub from: Option<String>,
    /// The nodes that move: the node first, then what is under it only
    /// through it.
    pub nodes: Vec<String>,
    /// Every module of the case, in document order.
    pub modules: Vec<ModuleTarget>,
}

/// What a command gave.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(tag = "result", rename_all = "camelCase")]
pub enum EditResult {
    /// The document changed: it is now at `revision`.
    #[serde(rename_all = "camelCase")]
    Applied {
        revision: u32,
        /// The element the interface selects: the one an add made, the node
        /// a removed one was drawn under, or the node moved. Null for undo,
        /// redo, a change of text and the removal of a top-level node.
        element: Option<String>,
        /// The SACM ids the command created, changed and deleted.
        created: Vec<String>,
        changed: Vec<String>,
        deleted: Vec<String>,
    },
    /// Nothing changed. `code` is an `AF-EDIT-*` code: why the add cannot be
    /// made, nothing is open (`AF-EDIT-007`), there is nothing to undo or
    /// redo (`AF-EDIT-008`), the add menu was for another revision
    /// (`AF-EDIT-009`), libSACM refused the operations (`AF-EDIT-010`), a
    /// text holds a character a file cannot hold (`AF-EDIT-045`),
    /// why a text cannot be set (`AF-EDIT-011` to `AF-EDIT-014`), or why a
    /// node cannot be removed (`AF-EDIT-005`, `AF-EDIT-011`, `AF-EDIT-015`),
    /// or why it cannot be moved (those of `MoveTargets`, and `AF-EDIT-015`)
    /// or connected (those of `ConnectTargets`),
    /// marked undeveloped (`AF-EDIT-021`, `AF-EDIT-022`) or repaired
    /// (`AF-EDIT-015`, `AF-EDIT-017`, `AF-EDIT-023`).
    Refused { code: String },
    /// A text was set to what it already was: the document, its revision and
    /// its history are as they were.
    Unchanged,
    /// The document is as it was, and the review changed: a recovery copy of
    /// the same document restored its findings alone (FI12). The review is
    /// at `review_revision`.
    #[serde(rename_all = "camelCase")]
    Reviewed { review_revision: u32 },
    /// What is shown changed, at `revision`: the case as the proposal
    /// `proposal` leaves it, or the case itself when null (PP3). Every view
    /// is of the case shown.
    #[serde(rename_all = "camelCase")]
    Shown {
        revision: u32,
        proposal: Option<String>,
    },
}

/// What Edit ▸ Undo and Redo would do, at `revision`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct History {
    pub revision: u32,
    /// Of what is shown: while a proposal is open, its own changes (PP3).
    pub can_undo: bool,
    pub can_redo: bool,
    /// The case has changes that are not saved: it is not in the state it
    /// was opened or last saved in. Undo back to that state is saved again
    /// (plan decision S3). A proposal's changes are not the case's.
    pub modified: bool,
    /// The proposal open, whose case is shown; null when the case is.
    pub proposal: Option<String>,
    /// The review has changes not saved to a report: it is not at the
    /// revision it was opened from or last saved to a report at (RR8).
    pub review_modified: bool,
    /// The review's revision (FI6), 0 with nothing open: what a save asked
    /// now saves of it, read without the whole review (SG5 of the agent
    /// save plan).
    pub review_revision: u32,
    /// What the document at `revision` says of itself when it is a pattern
    /// file (R24): read with every revision, so a restore, an undo or a redo
    /// that changes the root packages is followed (TP19). Null for a case,
    /// or nothing open.
    pub pattern: Option<PatternFile>,
    /// How many open proposals wait to be made again on the case as it is
    /// (RS6): the shell asks for each ([`crate::Core::rebase_next`]).
    pub rebasing: u32,
    /// Why the file is open read-only, as a code: AF-OPEN-005 for a GSN
    /// Metamodel file (GF-1, GM4). Null for one that can be edited, or
    /// nothing open.
    pub read_only: Option<String>,
}

/// What [`crate::Core::rebase_next`] did: how many open proposals still
/// wait to be made again on the case as it is, and the review's revision,
/// which goes up once every one is made again if one of them changed (RS6).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct Rebasing {
    pub waiting: u32,
    pub review_revision: u32,
}

/// What [`crate::Core::write_review`] gave: the review as a report (RR1).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(tag = "result", rename_all = "camelCase")]
pub enum ReviewWrite {
    /// The review at `review_revision`, written. It is not saved until the
    /// shell has put it somewhere and said so (`mark_review_saved`).
    #[serde(rename_all = "camelCase")]
    Written { review_revision: u32, json: String },
    /// Nothing is open (`AF-SAVE-001`).
    Refused { code: String },
}

/// A file the open case cites by `href` (`docs/roadmap/modular-files.md`,
/// SF2): read beside it, read-only, once the user chooses to.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct LinkedFile {
    /// The `href`'s document part as written, such as `steering.sacm`: a URI
    /// relative to the case's folder.
    pub document: String,
    /// How many citations of the case name it.
    pub citations: u32,
    pub state: LinkedState,
    /// When it is `failed`, why: an `AF-LINKED-*` code.
    pub code: Option<String>,
    /// For [`LINKED_NOT_SACM`], the reader's code (`SACM-*`).
    pub cause: Option<String>,
    /// Where the desktop reads it: the path the document part names from
    /// the case's folder, which the user sees before choosing to read it.
    /// Only the desktop fills it, for a case with a folder.
    pub path: Option<String>,
    /// Read, and its bytes differ from those the review report opened or
    /// the recovery copy restored recorded (module files plan SF6).
    pub changed: bool,
}

/// Whether a linked file has been read.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub enum LinkedState {
    /// Not yet: the user has not chosen to read it in this opening.
    Unread,
    /// Read, and held read-only.
    Read,
    /// Not read, by the code beside it.
    Failed,
}

/// What handing in a linked file's bytes did.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(tag = "result", rename_all = "camelCase")]
pub enum LinkResult {
    /// Read: it holds `elements` elements.
    Read { document: String, elements: u32 },
    /// Not read: an `AF-LINKED-*` code, and for [`LINKED_NOT_SACM`] the
    /// reader's code.
    Refused { code: String, cause: Option<String> },
}

/// AF-LINKED-001: no file is where the reference names, from the case's
/// folder.
pub const LINKED_MISSING: &str = "AF-LINKED-001";
/// AF-LINKED-002: the file is outside the folders af-mcp was allowed.
pub const LINKED_NOT_ALLOWED: &str = "AF-LINKED-002";
/// AF-LINKED-003: the system refused to read the file, or it is larger
/// than a case is read (SD14).
pub const LINKED_UNREADABLE: &str = "AF-LINKED-003";
/// AF-LINKED-004: the reference is not relative to the case's folder (an
/// absolute path, a drive, or a scheme such as `https:`): it is kept as it
/// is and never read.
pub const LINKED_NOT_RELATIVE: &str = "AF-LINKED-004";
/// AF-LINKED-005: the case open cites no file by that name, or nothing is
/// open.
pub const LINKED_NOT_CITED: &str = "AF-LINKED-005";
/// AF-LINKED-006: the case has no folder (a file dropped or a new case), so
/// the desktop cannot find the file beside it: the user picks it instead.
pub const LINKED_NO_FOLDER: &str = "AF-LINKED-006";
/// AF-LINKED-007: the file is not SACM 2.3 that a strict read accepts; the
/// reader's code is its cause.
pub const LINKED_NOT_SACM: &str = "AF-LINKED-007";
/// AF-LINKED-008: the file is the case's own (#970): a case citing its
/// own elements by `href` names them by id, and its own file is never read
/// beside it as another.
pub const LINKED_OWN_FILE: &str = "AF-LINKED-008";

/// Every `AF-LINKED-*` code, in order.
pub const LINKED_CODES: [&str; 8] = [
    LINKED_MISSING,
    LINKED_NOT_ALLOWED,
    LINKED_UNREADABLE,
    LINKED_NOT_RELATIVE,
    LINKED_NOT_CITED,
    LINKED_NO_FOLDER,
    LINKED_NOT_SACM,
    LINKED_OWN_FILE,
];

/// What opening a review report did (RR6).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(tag = "result", rename_all = "camelCase")]
pub enum ReviewOpened {
    /// The report's review replaced the session's, which is now at
    /// `review_revision` and saved; the core is at `revision`. What came
    /// back is counted, with how many findings and marks are stale or
    /// orphaned against the case, and how many open proposals are stale.
    #[serde(rename_all = "camelCase")]
    Opened {
        revision: u32,
        review_revision: u32,
        findings: u32,
        marks: u32,
        proposals: u32,
        stale: u32,
        orphaned: u32,
    },
    /// Nothing changed: an `AF-REPORT-*` code with its arguments, or
    /// nothing open (`AF-EDIT-007`).
    Refused {
        code: String,
        arguments: Vec<String>,
    },
}

/// What [`crate::Core::write`] gave: the open document as SACM 2.3 XMI,
/// checked to read back as the document (plan decision S1).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(tag = "result", rename_all = "camelCase")]
pub enum WriteResult {
    /// The document at `revision`, written. It is not saved until the shell
    /// has put it somewhere and said so (`mark_saved`).
    #[serde(rename_all = "camelCase")]
    Written { revision: u32, xmi: String },
    /// Nothing was written. `code` is an `AF-SAVE-*` code: nothing is open
    /// (`AF-SAVE-001`), libSACM refused to write the document
    /// (`AF-SAVE-002`), or what it wrote does not read back as the document
    /// (`AF-SAVE-003`).
    Refused { code: String },
}

/// What importing the GSN Metamodel file open read-only shows first (GSN
/// Metamodel files plan, GF-2, GM5): what refuses it, and each choice and
/// away context, listed as confirmation of how each is carried. The user
/// decides nothing: each Context is carried as the editor writes one (W5),
/// as the maintainer decided on 13 December 2026.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(tag = "result", rename_all = "camelCase")]
pub enum ImportQuestions {
    /// `refused`: what refuses the file before it is made; not empty, it is
    /// not imported. Empty, the import may still refuse for what is found
    /// making the case (`ImportResult::Refused`).
    #[serde(rename_all = "camelCase")]
    Asked {
        refused: Vec<ImportRefusal>,
        listed: Vec<ImportItem>,
    },
    /// Nothing to import: no file is open, or the one open is no GSN
    /// Metamodel file (`AF-IMPORT-007`).
    Refused { code: String },
}

/// A choice or an away context of a GSN Metamodel file, which have no SACM
/// 2.3 class, carried as PT10 and MX7 say (GM5).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct ImportItem {
    /// Its `xmi:id`, the identifier it is drawn with (T1).
    pub id: String,
    pub class: ImportClass,
    /// Its name (T2) and statement (T3) as the diagram draws them, each with
    /// its `lang`.
    pub name: Option<String>,
    pub name_language: Option<String>,
    pub statement: Option<String>,
    pub statement_language: Option<String>,
    /// What an away context cites, its `citedElement`: after the import it
    /// is drawn with that Context's identifier and text (R25). Null for a
    /// choice, or one that cites nothing (which refuses the import).
    pub cites: Option<String>,
}

/// The GSN class of an [`ImportItem`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub enum ImportClass {
    Choice,
    AwayContext,
}

/// One reason a GSN Metamodel file is not imported: an `AF-IMPORT-*` code,
/// the element or line it is about (empty for the document's own content),
/// and, for some codes, what of it: an attribute, a child, or another code.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct ImportRefusal {
    pub code: String,
    pub element: String,
    pub detail: Option<String>,
}

/// What [`crate::Core::import_gsn_metamodel`] gave: the SACM 2.3 case, as
/// XMI read back strictly as the document made, for the shell to write to a
/// new file the user names and open; or why not. The file open is never
/// changed.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(tag = "result", rename_all = "camelCase")]
pub enum ImportResult {
    Written { xmi: String },
    Refused { refusals: Vec<ImportRefusal> },
}

/// What File ▸ Import GSN Metamodel File… gave, as a shell answers it
/// (GF-2): the new case, written to the file the user named (or downloaded)
/// and opened in place of the file read-only; why not, the file open
/// unchanged and no file written; or nothing, the user having cancelled the
/// save dialog.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(tag = "result", rename_all = "camelCase")]
pub enum ImportOpened {
    Imported { file: OpenedFile },
    Refused { refusals: Vec<ImportRefusal> },
    Cancelled,
}

/// What File ▸ Save or Save As… gave, as a shell answers it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(tag = "result", rename_all = "camelCase")]
pub enum SaveResult {
    /// The document at `revision` is saved, as the file `name`.
    #[serde(rename_all = "camelCase")]
    Saved {
        revision: u32,
        name: String,
        /// The document parts of the case's `href`s that a save to another
        /// folder rewrote so that each names the same file from there
        /// (module files plan SF8), which the save's confirmation lists;
        /// absent when none was.
        #[serde(skip_serializing_if = "Option::is_none")]
        #[cfg_attr(feature = "typescript", ts(optional))]
        relinked: Option<Vec<Relinked>>,
        /// File ▸ Save's second file (SG5 of the agent save plan): how the
        /// review's report fared once the case was saved, saved, refused
        /// or its dialog cancelled; absent when the review had nothing to
        /// save. The case is saved whatever it says: the two files are not
        /// one transaction.
        #[serde(skip_serializing_if = "Option::is_none")]
        #[cfg_attr(feature = "typescript", ts(optional))]
        review: Option<Box<SaveResult>>,
    },
    /// Nothing was saved, and the file on disk is as it was. `code` is an
    /// `AF-SAVE-*` code: those of [`WriteResult`], the file changed on disk
    /// since it was opened or saved (`AF-SAVE-004`), the system refused to
    /// write it (`AF-SAVE-005`), or the document changed while it was being
    /// saved (`AF-SAVE-006`); and of a save to another folder (SF8): a file
    /// the case cites by a relative `href` is not there to be named from the
    /// new folder (`AF-SAVE-008`), cannot be named from it (`AF-SAVE-009`),
    /// is the file chosen (`AF-SAVE-010`), a proposal is open
    /// (`AF-SAVE-011`), or a proxy or an expression, which no edit
    /// rewrites, names it too (`AF-SAVE-012`).
    Refused {
        code: String,
        /// The `href`'s document part the refusal is about, for those of a
        /// save to another folder.
        #[serde(skip_serializing_if = "Option::is_none")]
        #[cfg_attr(feature = "typescript", ts(optional))]
        document: Option<String>,
    },
    /// The user cancelled the save dialog.
    Cancelled,
}

/// One document part of the case's `href`s that a save to another folder
/// rewrote (module files plan SF8): `from` as it was written, `to` naming
/// the same file from the new folder.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct Relinked {
    pub from: String,
    pub to: String,
}

/// What the core gave when the shell asked to keep a recovery copy (plan
/// decisions R1 to R3).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(tag = "result", rename_all = "camelCase")]
pub enum RecoveryCopy {
    /// The copy of the document at `revision`, which has changes that are
    /// not saved: the bytes the shell keeps, as they are.
    #[serde(rename_all = "camelCase")]
    Keep { revision: u32, copy: String },
    /// The document at `revision` is in its saved state: any copy of it goes.
    #[serde(rename_all = "camelCase")]
    Remove { revision: u32 },
    /// No copy was made. `code` is `AF-RECOVER-001` when nothing is open, or
    /// `AF-RECOVER-004` when the document could not be written, or
    /// `AF-RECOVER-005` when the copy would be larger than is read (SD14),
    /// or `AF-RECOVER-006` when the copy found for a read-only file holds
    /// changes to a case and is left as it is (GF-1).
    Refused { code: String },
}

/// What a recovery copy found beside the file just opened is.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(tag = "result", rename_all = "camelCase")]
pub enum FoundRecovery {
    /// A copy that can be restored: of the file `name`, written at
    /// `written_at` (milliseconds since 1970). `base_matches` is whether the
    /// file holds what it held when the copy's changes began (R6).
    #[serde(rename_all = "camelCase")]
    Found {
        name: String,
        written_at: f64,
        base_matches: bool,
        /// How many review findings it carries (FI12).
        findings: u32,
        /// How many review proposals it carries (PP11).
        proposals: u32,
        /// How many passes it carries as having found nothing (PK8), and
        /// nodes challenged with nothing found (CR6 of the challenge round).
        marks: u32,
        /// How many review requests it carries (DL16).
        requests: u32,
        /// The copy holds a review alone, no SACM, made while a GSN
        /// Metamodel file of this name was open read-only (GF-1), and the
        /// file open holds other content: restored, its findings go on this
        /// file's elements of the same ids, which may be other claims, and
        /// the document is left as it is (#1027).
        review_of_other_file: bool,
    },
    /// A copy that cannot be read (R7): not a recovery copy this version
    /// reads (`AF-RECOVER-002`), SACM a strict read refuses
    /// (`AF-RECOVER-003`), larger than is read (`AF-RECOVER-005`, SD14), or
    /// not a file that can be read at all (`AF-RECOVER-008`), each set aside;
    /// not read now, held open by another program or its access refused for
    /// a moment (`AF-RECOVER-007`), left in place to be offered again (I5);
    /// `AF-RECOVER-001` when nothing is open.
    Unreadable { code: String },
}

/// What the shell did when the page asked it to keep a recovery copy.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(tag = "result", rename_all = "camelCase")]
pub enum KeepResult {
    /// The copy is written.
    Kept,
    /// The copy is written, after the copy an earlier session left beside
    /// the file, that file's own unsaved work, was set aside whole as
    /// `recovery.earlier-<time>.json` (#1062), which the status says
    /// (#1088). The desktop's alone: the browser meets no other file's copy.
    SetAside,
    /// There are no changes that are not saved: the copy is removed, or there
    /// was none.
    Removed,
    /// Nothing was done: the document is no longer at the revision asked
    /// for, or a copy found on open is still to be decided (R5).
    Skipped,
    /// No copy could be written (`AF-RECOVER-004`, R8), or the core made
    /// none; or the copy found on open could not be read and is still held
    /// open (`AF-RECOVER-009`, I5), so this session's copy is not written
    /// over it until it can be set aside whole.
    Refused { code: String },
}

/// The problem list at a revision (plan decisions P1 to P6,
/// `docs/roadmap/milestone-1-problems.md`): errors, then warnings, then
/// information; within each, GSN, SACM, read, diagram.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct Problems {
    pub revision: u32,
    /// The review's revision the list was made at: its Review source comes
    /// from the review, which changes on its own (FI6).
    pub review_revision: u32,
    pub problems: Vec<Problem>,
    /// How many of each severity, what the status bar shows: every problem,
    /// those of the diagram among the information.
    pub counts: DiagnosticCounts,
}

/// One problem: a code, the values its words take, and what it is about. The
/// frontend words it (P5).
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct Problem {
    pub source: ProblemSource,
    pub severity: ProblemSeverity,
    /// Such as `AF-GSN-001`, `SACM-REF-001` or `AF-VIEW-003`.
    pub code: String,
    /// The requirement it enforces: a GSN v3 requirement, such as
    /// `GSN3-CORE-014`, or a row of libSACM's functionality matrix.
    pub requirement: Option<String>,
    /// libSACM's template id, such as `SACM-MULT-001/too-many`: which form
    /// of the code it is, for the frontend's words.
    pub template: Option<String>,
    pub arguments: Vec<MessageArgument>,
    /// What it is about; the first is the one to show.
    pub elements: Vec<ProblemElement>,
    /// The SACM id of the relationship it is about, if any.
    pub relationship: Option<String>,
    /// Where in the file, for what libSACM reported reading it.
    pub line: Option<u32>,
    pub column: Option<u32>,
    /// The repairs the editor can make of it, in the order they are
    /// offered (F1 of `docs/roadmap/milestone-2-repair.md`); empty when it
    /// has none.
    pub repairs: Vec<ProblemRepair>,
}

/// A repair of a problem: an edit the editor makes, with what it is made
/// on. One that cannot be made here says why (`refusal`), and is not
/// offered.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum ProblemRepair {
    /// Join `element`, which `relationship` joins by a support line, as
    /// context in its place: `Core::repair_join` (W27). `described`: when
    /// `relationship` stays without it and keeps its description, written
    /// for the premises it had, the identifier of what it is to (W25,
    /// #944), as a removal's `described`.
    #[serde(rename_all = "camelCase")]
    MakeContext {
        element: String,
        relationship: String,
        described: Vec<String>,
    },
    /// Remove the line from `from` to `to` of `relationship`:
    /// `Core::line_removal` and `Core::remove_line` (W37).
    #[serde(rename_all = "camelCase")]
    RemoveLine {
        relationship: String,
        from: String,
        to: String,
        refusal: Option<String>,
        /// With `AF-EDIT-015`, the line it is refused for when that is
        /// what the line holds (#940); null otherwise.
        held: Option<HeldLine>,
    },
    /// Clear the undeveloped mark of the Goal `element`:
    /// `Core::set_undeveloped` (W26).
    #[serde(rename_all = "camelCase")]
    ClearUndeveloped {
        element: String,
        refusal: Option<String>,
    },
    /// Mark `element`, below a ball, uninstantiated:
    /// `Core::set_uninstantiated` (W54; pattern plan PT6).
    #[serde(rename_all = "camelCase")]
    MarkUninstantiated {
        element: String,
        refusal: Option<String>,
    },
    /// Remove the label of the hollow ball on the line from `from` to `to`
    /// of `relationship`: `Core::set_multiplicity` with `optional` again,
    /// as a hollow ball takes no label (W55). `marks`: that marks `to`
    /// uninstantiated too, which it is not yet (PT6).
    #[serde(rename_all = "camelCase")]
    RemoveLabel {
        relationship: String,
        from: String,
        to: String,
        marks: bool,
        refusal: Option<String>,
    },
    /// Remove the ball on the line from `from` to `to` of `relationship`,
    /// with its label, the node's mark left as it is:
    /// `Core::set_multiplicity` with null (W55). AF-GSN-012's repair in a
    /// case, which adds no notation (W65; TP20). `labelled`: a label goes
    /// with it. `unmarks`: the node is a choice whose mark goes with its
    /// ball, nothing else needing it (W91).
    #[serde(rename_all = "camelCase")]
    RemoveBall {
        relationship: String,
        from: String,
        to: String,
        labelled: bool,
        unmarks: bool,
        refusal: Option<String>,
    },
    /// Remove the label of the ball on the line into `element`, alone, the
    /// ball and the mark as the file has them: `Core::set_text` with
    /// `MultiplicityLabel` and an empty text (W56). AF-GSN-013's repair in a
    /// case (W65; TP20).
    #[serde(rename_all = "camelCase")]
    ClearLabel {
        element: String,
        refusal: Option<String>,
    },
    /// Clear the away element `element`'s own identifier, name and
    /// statement, so that only the cited element's, which the diagram draws,
    /// remain: `Core::clear_away_text` (W95). AF-GSN-015's repair (#742).
    #[serde(rename_all = "camelCase")]
    ClearAwayText {
        element: String,
        refusal: Option<String>,
    },
    /// Remove the away element `element`, which no line reaches, as a node
    /// is removed: `Core::remove` (W18). AF-GSN-036's repair (#1324).
    #[serde(rename_all = "camelCase")]
    RemoveAway {
        element: String,
        refusal: Option<String>,
    },
    /// Renumber `nodes`, which share one identifier, the first keeping it:
    /// `Core::renumber` with `nodes` (W38). `given` is each other node with
    /// the identifier it would get.
    #[serde(rename_all = "camelCase")]
    Renumber {
        nodes: Vec<String>,
        given: Vec<RenumberedNode>,
        refusal: Option<String>,
    },
    /// Make the Strategy `strategy` the reasoning of the one relationship
    /// above it, which supports `goal`: `Core::fold_strategy` (W39). `goal`
    /// is null when it is refused.
    #[serde(rename_all = "camelCase")]
    FoldStrategy {
        strategy: String,
        goal: Option<String>,
        /// The Goal's identifier (T1), for the words: the problem names only
        /// the Strategy.
        goal_identifier: Option<String>,
        refusal: Option<String>,
    },
    /// Remove the `Resource` `resource`, which nothing cites, with what it
    /// holds: `Core::remove_resource` (W52).
    #[serde(rename_all = "camelCase")]
    RemoveResource {
        resource: String,
        refusal: Option<String>,
    },
    /// Remove the `Artifact` `artifact`, which nothing cites, with what it
    /// holds: `Core::remove_artifact` (W103, #1380).
    #[serde(rename_all = "camelCase")]
    RemoveArtifact {
        artifact: String,
        refusal: Option<String>,
    },
    /// Declare `token` a parameter of the pattern:
    /// `Core::declare_parameter` (W79). AF-GSN-027's repair (TP5).
    #[serde(rename_all = "camelCase")]
    DeclareParameter {
        token: String,
        refusal: Option<String>,
    },
    /// Remove the parameter `term`, written `token`, which no text uses:
    /// `Core::remove_term` (W43). AF-GSN-028's repair (TP5).
    #[serde(rename_all = "camelCase")]
    RemoveParameter {
        term: String,
        token: String,
        refusal: Option<String>,
    },
    /// Choose the language of the case's texts with none, in the editor's
    /// dialog, which counts them with `Core::untagged_texts` and tags them
    /// with `Core::tag_untagged` (W92): AF-LANG-001's repair (#1307). No
    /// edit is made until the person chooses a language there.
    #[serde(rename_all = "camelCase")]
    TagUntagged {},
}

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
    /// (EV8).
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
    /// The evidence that cites it directly, in the diagram's order (EV8).
    pub cited_by: Vec<EvidenceNode>,
}

/// An attribute of the `Artifact` a piece of evidence cites that Element
/// Properties sets (W53; the name, #1362).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub enum ArtifactField {
    Name,
    Version,
    Date,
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

/// A node a renumbering gives a new identifier.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct RenumberedNode {
    /// The SACM id.
    pub element: String,
    /// Its name (T2), which tells it from the others that share its
    /// identifier; null when it has none.
    pub name: Option<String>,
    /// The `lang` of its name, which the repair's words give it (WCAG
    /// 3.1.2, #1190); null for none.
    pub name_language: Option<String>,
    pub identifier: String,
}

/// An element a problem is about.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct ProblemElement {
    /// The SACM id.
    pub id: String,
    /// Its GSN identifier and kind, when the diagram draws it as a node; a
    /// module's identifier (MX5) for an argument package or an interface,
    /// which has no kind.
    pub identifier: Option<String>,
    pub kind: Option<NodeKind>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub enum ProblemSeverity {
    Error,
    Warning,
    Info,
}

/// Where a problem comes from (P1).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub enum ProblemSource {
    /// Where the argument breaks GSN's rules.
    Gsn,
    /// What libSACM's validation finds in the document.
    Sacm,
    /// What libSACM reported reading the file, and the file's texts with
    /// no language (AF-LANG-001, #1307).
    Read,
    /// What the diagram does not draw, or draws neutral.
    Diagram,
    /// The evidence register's (AF-REG-001 to 003, and 005).
    Evidence,
    /// The glossary's, in a case with one (AF-GLOS-001 to 003).
    Glossary,
    /// SCCG's pre-checks: candidates, by the check's id (milestone 3, step 5).
    Guidelines,
    /// The review's open findings (`AF-REVIEW-101`, `AF-REVIEW-102`; milestone
    /// 4, step 1, FI10): from the session's review, not from the file.
    Review,
}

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

/// The review of the open case (milestone 4, step 1;
/// "Review findings" in `ARCHITECTURE.md`): its findings, in the order they
/// were filed, each with its state against the case as it is (FI4). Not part
/// of the file: it has a revision of its own (FI6).
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct Review {
    /// Goes up with every change to the findings or proposals, or to which
    /// proposal is open, and only then.
    pub revision: u32,
    /// The catalogue new findings cite.
    pub sccg_version: String,
    /// Each with its state against the case as shown (PP3).
    pub findings: Vec<ReviewFinding>,
    pub proposals: Vec<ReviewProposal>,
    /// The proposal open, if one is (PP8).
    pub open: Option<String>,
    /// The passes marked as having found nothing (PK7), each with its state
    /// against the case as shown.
    pub marks: Vec<ReviewMark>,
    /// The user's review requests, in the order asked; one active at most
    /// (DL16).
    pub requests: Vec<ReviewRequestKept>,
    /// The active request's nodes, in its order, each with the review
    /// profile of its role and that profile's passes, as the case is now
    /// (RP2 of `docs/roadmap/review-progress.md`): a node is checked once
    /// every pass has filed. Empty when no request is active.
    pub request_nodes: Vec<ReviewRequestNode>,
    /// The id the next request will be given: `R1`, `R2`, ….
    pub next_request: String,
    /// The nodes a challenge found nothing in (CR6 of the challenge
    /// round), each a mark with no pass and its state against the case as
    /// shown; absent for none.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "typescript", ts(optional))]
    pub challenged: Option<Vec<ReviewMark>>,
}

/// A node of the active review request, with what checking it takes
/// (RP2): its profile's passes.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct ReviewRequestNode {
    /// Its SACM id.
    pub id: String,
    /// The SCCG review profile of its role; null when it has none, as a
    /// neutral node, or is gone: it is not reviewed.
    pub profile: Option<String>,
    /// The ids of the profile's passes, in its order; empty for a profile
    /// with none, which is checked at its first finding or mark.
    pub passes: Vec<String>,
    /// For a challenge request (CR6 of the challenge round): whether the
    /// node is checked, marked as challenged with nothing found or
    /// challenged by a finding filed since the request; absent for a
    /// review request, whose nodes are checked by their passes, and for a
    /// node whose profile has no SU.1, which is not challenged.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "typescript", ts(optional))]
    pub challenged: Option<bool>,
}

/// A review request as the review keeps it (DL16): its nodes by SACM id,
/// who asked and whether it is active.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct ReviewRequestKept {
    pub id: String,
    pub scope: ReviewScope,
    pub nodes: Vec<String>,
    pub by: Option<String>,
    pub at: f64,
    pub status: ReviewRequestStatus,
    /// `challenge` for a challenge request (CR3 of the challenge round);
    /// absent for a review request.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "typescript", ts(optional))]
    pub kind: Option<RequestKind>,
}

/// What a review request asks for (CR3 of the challenge round).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub enum RequestKind {
    Review,
    Challenge,
}

/// The kind of doubt a challenge is (CR4 of the challenge round).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub enum Doubt {
    /// The claim may be false.
    Rebutting,
    /// The reasoning may not follow.
    Undercutting,
    /// The evidence may not show what is claimed.
    Undermining,
}

impl From<Doubt> for af_review::Doubt {
    fn from(doubt: Doubt) -> Self {
        match doubt {
            Doubt::Rebutting => Self::Rebutting,
            Doubt::Undercutting => Self::Undercutting,
            Doubt::Undermining => Self::Undermining,
        }
    }
}

impl From<af_review::Doubt> for Doubt {
    fn from(doubt: af_review::Doubt) -> Self {
        match doubt {
            af_review::Doubt::Rebutting => Self::Rebutting,
            af_review::Doubt::Undercutting => Self::Undercutting,
            af_review::Doubt::Undermining => Self::Undermining,
        }
    }
}

/// How a challenge ended (CR7 of the challenge round).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub enum ChallengeOutcome {
    /// The case was changed to answer it.
    Fixed,
    /// It does not hold: the note says why.
    Refuted,
    /// It stays, as a counter goal in the case.
    Recorded,
}

/// How a person ends a challenge without a change to the case here (CR7):
/// recording is `record_challenge`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub enum ChallengeEnding {
    Fixed,
    Refuted,
}

/// A challenge recorded in the case (CR7), or why it was not.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(tag = "result", rename_all = "camelCase")]
pub enum RecordResult {
    /// The counter goal `counterGoal` was made on the finding's node with
    /// its problem as its statement, one change Undo takes back: the case
    /// is at `revision`, and the review, where the finding is recorded, at
    /// `reviewRevision`.
    ///
    /// A refuted challenge recorded in the case (CR8) gives `counteredBy`
    /// too: the counter goal stating why it does not hold, which challenges
    /// the line of `counterGoal`, marked defeated, in the same change.
    #[serde(rename_all = "camelCase")]
    Recorded {
        revision: u32,
        review_revision: u32,
        counter_goal: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        #[cfg_attr(feature = "typescript", ts(optional))]
        countered_by: Option<String>,
        created: Vec<String>,
        changed: Vec<String>,
        deleted: Vec<String>,
    },
    /// Nothing changed: an `AF-REVIEW-*` code (`AF-REVIEW-047` with the
    /// code of the rule that refuses the counter goal, W29), or an
    /// `AF-EDIT-*` code of the case (nothing open, another revision, libSACM
    /// refused), with what it names.
    Refused {
        code: String,
        arguments: Vec<String>,
    },
}

/// Whether a review request is active, and how it ended (DL16).
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(tag = "status", rename_all = "camelCase")]
pub enum ReviewRequestStatus {
    Active,
    Withdrawn {
        at: f64,
    },
    Dismissed {
        at: f64,
    },
    /// The user asked again: the next request replaced it.
    Replaced {
        at: f64,
    },
}

/// A pass of a node marked as having found nothing (PK7).
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct ReviewMark {
    pub node: ProblemElement,
    /// The pass; null where the node's profile has no passes.
    pub pass: Option<String>,
    pub by: Option<String>,
    /// The MCP client that marked it, if an agent did (MF8).
    pub client: Option<String>,
    pub at: f64,
    pub sccg_version: String,
    /// Stale when its node has changed since it was marked, as a finding is.
    pub state: FindingState,
    /// The SCCG profile of its node's role, whose passes `pass` is of; null
    /// for a node no longer in the case.
    pub profile: Option<String>,
}

/// A mark of a pass that found nothing, taken away (PK7).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct Unmarked {
    /// The node's SACM id.
    pub node: String,
    /// The pass; null where the profile has no passes.
    pub pass: Option<String>,
    /// True for the mark of a node challenged with nothing found (CR6 of
    /// the challenge round), which a challenge filed, edited, reopened or
    /// confirmed on it takes away; absent for a pass's.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "typescript", ts(optional))]
    pub challenge: Option<bool>,
}

/// A node's review packet (PK1), or why there is none.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(tag = "result", rename_all = "camelCase")]
pub enum PacketResult {
    /// The packet of the node at `revision`, the case as shown.
    #[serde(rename_all = "camelCase")]
    Packet {
        revision: u32,
        packet: Box<ReviewPacket>,
    },
    /// `AF-REVIEW-001` for a node the case lacks, `AF-REVIEW-040` for an
    /// ACP's description (V14), `AF-REVIEW-021` for one with no profile,
    /// `AF-REVIEW-010` when nothing is open.
    Refused {
        code: String,
        arguments: Vec<String>,
    },
}

/// A packet as the interface shows it (PK6), and as JSON, exactly as the
/// core built it, for Copy as JSON.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct ReviewPacket {
    pub node: ProblemElement,
    /// The SCCG element role and its GSN element name.
    pub role: String,
    pub element_type: String,
    pub profile: String,
    pub profile_name: String,
    pub sccg_version: String,
    pub passes: Vec<PacketPassShown>,
    pub packages: Vec<PacketPackageShown>,
    pub prechecks: Vec<PacketPrecheckShown>,
    /// The packet, as JSON.
    pub json: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct PacketPassShown {
    /// Null for a profile without passes.
    pub id: Option<String>,
    pub display_name: Option<String>,
    pub question: Option<String>,
    pub guideline_ids: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct PacketPackageShown {
    pub id: String,
    /// The catalogue's name for it.
    pub display_name: String,
    pub required: bool,
    /// `available`, `partial`, `empty` or `not_implemented` (PK3).
    pub state: String,
    /// Its fields, under the catalogue's names; null when not implemented.
    #[cfg_attr(feature = "typescript", ts(type = "Record<string, unknown> | null"))]
    pub data: Option<serde_json::Value>,
    /// Why it is not implemented: an `AF-REVIEW-*` code and what it names.
    pub reason: Option<PacketReason>,
    /// For a `partial` package, how many items each list cut at the
    /// catalogue's `max_items` left out, by the field's name.
    #[cfg_attr(feature = "typescript", ts(type = "Record<string, number>"))]
    pub omitted: std::collections::BTreeMap<String, usize>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct PacketReason {
    pub code: String,
    pub arguments: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct PacketPrecheckShown {
    pub id: String,
    pub display_name: String,
    pub guideline_ids: Vec<String>,
    /// `candidate`, `clear` or `not_run` (PK4).
    pub result: String,
    pub missing_fields: Vec<String>,
}

/// A proposal (PP1).
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct ReviewProposal {
    /// `P1`, `P2`, …: never given twice in a review.
    pub id: String,
    /// The finding it answers, if any.
    pub answers: Option<String>,
    /// Its commands, in order, for the interface to say in words (PP10).
    pub changes: Vec<ProposalChange>,
    pub by: Option<String>,
    /// The MCP client that made it, if an agent did (MF8).
    pub client: Option<String>,
    /// Milliseconds since 1970, by the frontend's clock.
    pub made_at: f64,
    pub edited_at: Option<f64>,
    pub status: ProposalStatus,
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

/// The languages the open case's texts are written in (LG2, LG4 of
/// `docs/roadmap/languages.md`; `Core::edit_languages`), read from the file
/// at the revision shown, with nothing stored: from the case's own texts,
/// not those inside a pattern's copy in it. A description, a pattern's
/// topic, a participant text, a ball's label, a definition and a location
/// are written in one of the two, chosen, into the value in it or a new one
/// beside the others (LG1); a name is replaced and takes the one chosen
/// (LG6). Any other is refused with `AF-EDIT-127`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct EditLanguages {
    /// The interface language, which a text not held in it falls back from
    /// (LG5), and which chooses the second language (LG4).
    pub interface: String,
    /// English: the first English tag the texts are held in (`en-GB` in a
    /// case written so), else `en` (LG3).
    pub english: String,
    /// The second language: the one language other than English the texts
    /// are held in, a language being its primary subtag (`ja` and `ja-JP`
    /// one, by the tag used first); of several, the one chosen for the
    /// session or else the interface language when the texts hold it, else
    /// the one most texts are held in, the first used on a tie; when they
    /// hold none, the one chosen for the session (#1322), else the
    /// interface language when it is not English. Null for a case held in
    /// English alone shown in English, or chosen to be English alone: then
    /// only English is written.
    pub second: Option<String>,
    /// The other languages the texts are held in, in the order the file
    /// first uses them: kept, and shown read-only, never written (LG2).
    pub others: Vec<String>,
    /// Where `second` comes from (#1322): the case's own texts, the
    /// person's choice for the session (English alone when `second` is
    /// null), or the interface language. Null when there is no second
    /// language and none was chosen. Optional in TypeScript, as an older
    /// core and the interface's stand-ins say nothing of it.
    #[cfg_attr(feature = "typescript", ts(optional = nullable))]
    pub second_from: Option<SecondFrom>,
}

/// Where a case's second language comes from (#1322; `EditLanguages`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub enum SecondFrom {
    /// The case's own texts hold it (LG4): it stays whatever is chosen.
    File,
    /// The person chose it, or English alone, for the session: nothing is
    /// stored until a text is written in it.
    Chosen,
    /// The interface language, with nothing chosen and the texts holding
    /// none but English (LG4).
    Interface,
}

impl From<af_terms::text::SecondFrom> for SecondFrom {
    fn from(from: af_terms::text::SecondFrom) -> Self {
        match from {
            af_terms::text::SecondFrom::File => Self::File,
            af_terms::text::SecondFrom::Chosen => Self::Chosen,
            af_terms::text::SecondFrom::Interface => Self::Interface,
        }
    }
}

/// What choosing, or taking back, the open case's second language gave
/// (#1322; `Core::choose_second_language`, `Core::clear_second_language`).
/// The file, its revision and its history are unchanged either way.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(tag = "result", rename_all = "camelCase")]
pub enum SecondLanguage {
    /// Made: the case's languages now.
    Chosen { languages: EditLanguages },
    /// Nothing changed: nothing is open (`AF-EDIT-007`), the language is
    /// no well-formed tag (`AF-EDIT-128`, with the tag) or is English
    /// (`AF-EDIT-133`, with the tag), or the case's own texts hold another
    /// second language (`AF-EDIT-132`, with that language and how many of
    /// its texts hold it).
    Refused {
        code: String,
        arguments: Vec<String>,
    },
}

impl SecondLanguage {
    pub(crate) fn refused(code: &str, arguments: Vec<String>) -> Self {
        Self::Refused {
            code: code.to_owned(),
            arguments,
        }
    }
}

/// The texts of the open case that have no language (#1195, W92;
/// `Core::untagged_texts`): what tagging them with a language the person
/// chooses would do, said before it is made. A text is a name, a
/// description's value (a statement), an evidence location's, a ball's
/// label's, a pattern topic's or a participant text's, that reads as
/// something and has no `lang`; never one inside a pattern's copy.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct UntaggedTexts {
    /// The revision it was counted at.
    pub revision: u32,
    /// How many texts have no language.
    pub texts: u32,
    /// With a language asked, how many of them tagging with it tags; 0
    /// when none is asked.
    pub tagged: u32,
    /// With a language asked, how many it leaves with none: each holds a
    /// value in that language already, or several with none, and a text
    /// may not hold two values in one language (SACM 2.3 §8.5).
    pub left: u32,
    /// The languages the case's own texts are held in, in the order the
    /// file first uses them, those inside a pattern's copy left out: which
    /// of the two languages the case holds, and which the interface
    /// supplies (LG4).
    pub held: Vec<String>,
    /// Why the texts cannot be tagged with the language asked: `AF-EDIT-128`
    /// when it is no language tag, `AF-EDIT-129` when it is neither English
    /// nor the second language of a case that holds one, `AF-EDIT-126` for
    /// a file open read-only.
    /// Null when they can, or when none is asked and the file can be
    /// edited.
    pub refusal: Option<String>,
}

/// A text as it is held in each language (LG2, LG5 of
/// `docs/roadmap/languages.md`): what Element Properties shows a field per
/// language from, English and the second language edited (a value with no
/// language read as English, #1307), the others read-only.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Default)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct LangText {
    /// Each value that reads as something, in the order the file holds
    /// them; an `ExpressionLangString` read as its term (L8).
    pub values: Vec<LangValue>,
    /// The place in `values` of the one shown in the interface language
    /// (LG5): the value in it, else the English one, else the first. Null
    /// when none reads as something.
    pub shown: Option<u32>,
    /// The place in `values` of the one with no language that is read as
    /// English (#1307): with no value tagged English, the first untagged
    /// that is not a term's text. It is shown and edited as the English
    /// text, and tagged `en` only when it is written. Absent when there is
    /// none.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "typescript", ts(optional))]
    pub english: Option<u32>,
}

/// One value of a text (LG2).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct LangValue {
    /// Its `lang` as the file has it, such as `en`, `ja` or `en-GB`; null
    /// for a value with none, which is in no known language (LG8): read as
    /// English where it is the text's `english`, else shown read-only.
    pub lang: Option<String>,
    pub text: String,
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
    /// What a `setEvidenceArtifact` sets: the name, the version or the
    /// date (W53).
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
    /// untagged.
    pub text_languages: Vec<Option<String>>,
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
    pub answers: Option<String>,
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

/// A finding (FI1).
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct ReviewFinding {
    /// `F1`, `F2`, …: never given twice in a review.
    pub id: String,
    /// The node: its SACM id, and its identifier and kind while the diagram
    /// draws it.
    pub node: ProblemElement,
    /// The guideline ids, in the profile's order.
    pub guidelines: Vec<String>,
    /// The pass that carries them; null where the profile has none.
    pub pass: Option<String>,
    /// As the reviewer wrote them.
    pub problem: String,
    pub repair: Option<String>,
    pub reviewer: Option<String>,
    /// The MCP client that filed it, if an agent did (MF8): shown beside
    /// the reviewer, so a person sees an agent's finding as one (RA3).
    pub client: Option<String>,
    /// Milliseconds since 1970, by the frontend's clock.
    pub filed_at: f64,
    pub edited_at: Option<f64>,
    pub sccg_version: String,
    pub filed_against: FiledAgainst,
    /// The review profile of the node's role now: what an edit's guidelines
    /// are checked against. Null when the node is gone or has no profile.
    pub profile: Option<String>,
    pub status: FindingStatus,
    pub state: FindingState,
    /// The last time a later review's agent said it still applies, citing
    /// it instead of filing it again (MF18); null until one has.
    pub still_applies: Option<StillApplies>,
    /// The last time a later review's agent said it no longer applies, and
    /// why (#832), for the person to resolve; kept once they resolve it;
    /// null until one has, and once they open it again, edit it or say it
    /// still applies.
    pub no_longer_applies: Option<NoLongerApplies>,
    /// The kind of doubt it is, which makes it a challenge (CR4 of the
    /// challenge round); absent for a finding with none.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "typescript", ts(optional))]
    pub doubt: Option<Doubt>,
    /// True when it is recorded in the case and its counter goal is no
    /// longer in the case shown: it is shown open again (CR7), worked out
    /// at each revision. Absent otherwise.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "typescript", ts(optional))]
    pub recorded_gone: Option<bool>,
    /// What it said before each amendment by the agent that filed it
    /// (#997), oldest first; empty for none.
    pub amended: Vec<Amendment>,
}

/// What a finding said before its reviewer amended it (#997), and who
/// amended it when.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct Amendment {
    /// Milliseconds since 1970, by the shell's clock.
    pub at: f64,
    /// The MCP client that amended it (MF8).
    pub client: Option<String>,
    pub guidelines: Vec<String>,
    pub problem: String,
    pub repair: Option<String>,
}

/// An agent's word that a finding of an earlier review still applies
/// (MF18).
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct StillApplies {
    /// Milliseconds since 1970, by the shell's clock.
    pub at: f64,
    /// The reviewer's name, if the agent's user gave one.
    pub by: Option<String>,
    /// The MCP client that said it (MF8).
    pub client: Option<String>,
}

/// An agent's word that a finding of an earlier review no longer applies,
/// and why (#832).
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct NoLongerApplies {
    /// Milliseconds since 1970, by the shell's clock.
    pub at: f64,
    /// The reviewer's name, if the agent's user gave one.
    pub by: Option<String>,
    /// The MCP client that said it (MF8).
    pub client: Option<String>,
    /// Why it no longer applies, as the agent wrote it.
    pub reason: String,
}

/// The node as it was when the finding was filed.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct FiledAgainst {
    /// Its SCCG element role.
    pub role: String,
    pub identifier: String,
    /// Its statement in each language the file held.
    pub statement: Vec<FiledText>,
}

/// A text in one language; `lang` is null when the file gave none, or an
/// empty one: it is read as English (#1307).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct FiledText {
    pub lang: Option<String>,
    pub text: String,
}

/// Open, resolved, or withdrawn by its reviewer.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(tag = "status", rename_all = "camelCase")]
pub enum FindingStatus {
    Open,
    /// Withdrawn by the agent that filed it, while the review was under
    /// way (#997): kept, shown with what is done, never counted open. The
    /// finding's `client` withdrew it.
    #[serde(rename_all = "camelCase")]
    Withdrawn {
        at: f64,
    },
    #[serde(rename_all = "camelCase")]
    Resolved {
        at: f64,
        by: Option<String>,
        note: Option<String>,
        /// How a challenge ended (CR7); absent for a finding with no doubt.
        #[serde(skip_serializing_if = "Option::is_none")]
        #[cfg_attr(feature = "typescript", ts(optional))]
        outcome: Option<ChallengeOutcome>,
        /// The SACM id of the counter goal a challenge recorded is (CR7),
        /// or a refuted challenge recorded in the case (CR8); absent for
        /// any other.
        #[serde(skip_serializing_if = "Option::is_none")]
        #[cfg_attr(feature = "typescript", ts(optional))]
        counter_goal: Option<String>,
        /// The SACM id of the counter goal that counters a refuted
        /// challenge recorded in the case (CR8), challenging the line of
        /// `counterGoal`, which is marked defeated; absent for any other.
        #[serde(skip_serializing_if = "Option::is_none")]
        #[cfg_attr(feature = "typescript", ts(optional))]
        countered_by: Option<String>,
    },
}

/// A finding against the case as it is (FI4).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(tag = "state", rename_all = "camelCase")]
pub enum FindingState {
    Current,
    /// What has changed since it was filed.
    Stale {
        changes: Vec<FindingChange>,
    },
    /// Its node is not in the case.
    Orphaned,
}

/// Why a finding is stale (FI4).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(tag = "change", rename_all = "camelCase")]
pub enum FindingChange {
    /// The node's role is another.
    Role,
    Identifier,
    Statement,
    /// The catalogue does not publish a guideline it cites; for a retired
    /// one, what replaced it.
    #[serde(rename_all = "camelCase")]
    Guideline {
        id: String,
        replaced_by: Vec<String>,
    },
    /// A guideline it cites is not in the profile of the node's role.
    Profile {
        id: String,
    },
    /// Its guidelines are in another pass now, or in several.
    Pass,
}

/// What a change to the review did.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(tag = "result", rename_all = "camelCase")]
pub enum ReviewResult {
    /// Done: the review is at `revision`; `finding` is the finding filed or
    /// changed (null for a removal).
    #[serde(rename_all = "camelCase")]
    Done {
        revision: u32,
        finding: Option<String>,
        /// The marks of passes that found nothing this change took away
        /// (PK7): a finding filed, edited, reopened or confirmed in a marked
        /// pass, or a mark removed.
        unmarked: Vec<Unmarked>,
    },
    /// Refused, with an `AF-REVIEW-*` code and what it names (FI3):
    /// `AF-REVIEW-010` when nothing is open or the catalogue is not there.
    Refused {
        code: String,
        arguments: Vec<String>,
    },
}

/// The agents that reach the application over the link (milestone 5, step
/// 2; DL5 to DL10): whether Agents (MCP) is on, the questions the user has
/// not answered, each client that has called with its grants and latest
/// requests, and the clients always allowed to file, for the page to keep
/// per user. Never the case's text.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct Agents {
    /// Agents (MCP) is on (DL5).
    pub on: bool,
    /// The link listens; false while it is off, or when it could not start.
    pub listening: bool,
    /// Why it could not start, as a code; null when it did, or is off.
    pub failed: Option<String>,
    /// The questions waiting for the user, oldest first (DL6, DL7).
    pub asks: Vec<AgentAsk>,
    /// Each client that has called while the application runs (DL10).
    pub clients: Vec<AgentClient>,
    /// The clients always allowed to file (DL7).
    pub always: Vec<String>,
    /// What agents did on the user's active review request, once one
    /// called for it; null before, and with no request (step 2 of
    /// `docs/roadmap/review-progress.md`).
    pub activity: Option<ReviewActivity>,
}

/// What agents did on the user's active review request (step 2 of
/// `docs/roadmap/review-progress.md`): when one picked it up, when one
/// last called for it, and the node it last read a packet of or filed on.
/// Measured from the calls the application answered, never guessed. Ids
/// and times only, never the case's text (DL10).
///
/// A call is for the request when it was made since the request was asked
/// and it is `review_request`, or its session took the request with
/// `review_request`, or it reads a packet of one of the request's nodes or
/// files on one (`review_packet`, `file_finding`, `mark_nothing_found`,
/// `cite_finding`), whichever session made it: a pass reviewer in a
/// process of its own never calls `review_request`. Not `status` and
/// `outcome`, which a client polls, and not a call refused, but while it
/// waits on the user's question to read or file (AF-MCP-004, AF-MCP-009):
/// refused as stopped (AF-MCP-024), that session is on another request;
/// refused Not now (AF-MCP-005), the user stopped it.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct ReviewActivity {
    /// The request's short id: `R2`.
    pub request: String,
    /// When the request was asked, in whole milliseconds since 1970: with
    /// the id, which request this is, as a report opened in place of the
    /// review can hold an earlier request of the same id.
    pub asked: f64,
    /// The client that called for it last, by MCP's `clientInfo.name`.
    pub client: String,
    /// Its `clientInfo.title`, when it gives one: what it is shown as.
    pub title: Option<String>,
    /// When the first call for it was made, in milliseconds since 1970.
    pub picked_up: f64,
    /// When the last call for it was made, in milliseconds since 1970.
    pub last: f64,
    /// The SACM id of the request's node the last `review_packet` or
    /// filing named; null before one did.
    pub node: Option<String>,
}

/// A question to the user about a client (DL6, DL7).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct AgentAsk {
    pub id: String,
    /// The client, by MCP's `clientInfo.name`: what grants are kept by.
    /// Nothing proves it.
    pub client: String,
    /// Its `clientInfo.title`, meant for people, when it gives one: what
    /// the question names it by.
    pub title: Option<String>,
    /// Read the case, or file in its review.
    pub need: AgentNeed,
    /// For `moreFindings`, how many findings the client had filed on the
    /// case when it was asked (#1151); null for every other question.
    pub filed: Option<u32>,
    /// For `moreFindings`, the batch the user is asked to allow (#1151):
    /// the cap when it was asked, what Allow grants; null for every other
    /// question.
    pub batch: Option<u32>,
}

/// What a client asks to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub enum AgentNeed {
    Read,
    File,
    /// To save the case and its review (SG7 of the agent save plan).
    Save,
    /// To read the files the case's Solutions and Contexts cite, inside
    /// the folders its af-mcp was allowed (#1025).
    CitedFiles,
    /// To file another batch of findings, once the client filed as many as
    /// the user's cap on the case open (ASVS V2.4.1, #1151).
    MoreFindings,
}

/// A client that has called (DL10).
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct AgentClient {
    /// By MCP's `clientInfo.name`: what grants are kept by.
    pub name: String,
    /// Its `clientInfo.title`, when it gives one: what it is shown as.
    pub title: Option<String>,
    /// It may read the case open, in some session.
    pub reads: bool,
    /// It may file in the case's review.
    pub files: bool,
    /// It may read the user's pattern library, in some session: the user
    /// included it when they allowed reading (TP15, #900).
    pub library: bool,
    /// Its latest requests, most recent last: at most 20.
    pub requests: Vec<AgentRequest>,
}

/// One request of a client: the tool, when, and the refusal's code if it
/// was refused.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct AgentRequest {
    pub tool: String,
    /// Milliseconds since 1970.
    pub at: f64,
    pub code: Option<String>,
}

/// What an agent's `save` wrote (SG6 of the agent save plan), for the
/// page to say and to read the save state again: "Claude Code saved
/// safety.sacm and its review."
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct AgentSaved {
    /// The client as people are shown it: its title, else its name.
    pub client: String,
    /// The case's file name, when the case was written.
    pub case: Option<String>,
    /// The review's report's file name, when the review was written.
    pub review: Option<String>,
}

/// What an agent filed, for the page to say and show (DL8): "Claude Code
/// filed F3 on G2".
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct AgentFiled {
    /// The client as people are shown it: its title, else its name.
    pub client: String,
    /// `finding`, `citation` (MF18), `noLongerApplies` for a finding an
    /// agent said no longer applies (#832), `mark`, `proposal`, or
    /// `amended` or `withdrawn` for a finding its agent amended or withdrew
    /// (#997).
    pub kind: String,
    /// The finding's or proposal's id; null for a mark.
    pub id: Option<String>,
    /// The node it is on, by its SACM id; null for a proposal, and for a
    /// finding amended or withdrawn.
    pub node: Option<String>,
}

/// What the user asked agents to review (milestone 5, step 2, DL16): the
/// active request of the review, which the page hands to the shell and an
/// agent reads with `review_request`. The review keeps it, and its report
/// and recovery copy hold it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct ReviewAsk {
    /// Its short id, `R1`, `R2`, …, as the Review tab shows it.
    pub id: String,
    pub scope: ReviewScope,
    /// The SACM ids of the nodes to review, in the argument's order: for
    /// an element and a branch, the element chosen first.
    pub nodes: Vec<String>,
    /// When the user asked, by the page's clock, in milliseconds since 1970.
    pub at: f64,
}

impl From<af_review::RequestScope> for ReviewScope {
    fn from(scope: af_review::RequestScope) -> Self {
        match scope {
            af_review::RequestScope::Element => Self::Element,
            af_review::RequestScope::Branch => Self::Branch,
            af_review::RequestScope::Case => Self::Case,
        }
    }
}

impl From<ReviewScope> for af_review::RequestScope {
    fn from(scope: ReviewScope) -> Self {
        match scope {
            ReviewScope::Element => Self::Element,
            ReviewScope::Branch => Self::Branch,
            ReviewScope::Case => Self::Case,
        }
    }
}

/// What a review request covers (DL16).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub enum ReviewScope {
    /// The element chosen, alone.
    Element,
    /// The element and everything under it, as the Argument Navigator nests
    /// them.
    Branch,
    /// Every node of the case.
    Case,
}

impl From<&ReviewAsk> for af_agent::AskedReview {
    fn from(asked: &ReviewAsk) -> Self {
        Self {
            id: asked.id.clone(),
            scope: match asked.scope {
                ReviewScope::Element => af_agent::scopes::ELEMENT,
                ReviewScope::Branch => af_agent::scopes::BRANCH,
                ReviewScope::Case => af_agent::scopes::CASE,
            }
            .to_owned(),
            nodes: asked.nodes.clone(),
            // A time the page gave: whole milliseconds, never before 1970.
            at: asked.at.max(0.0) as u64,
        }
    }
}

/// File ▸ Export ▸ Diagram as SVG… as the page asks it (X1 of
/// `docs/roadmap/diagram-export.md`).
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct SvgExport {
    pub scope: ExportScope,
    pub theme: ExportTheme,
    /// The open case's file name, which the export is named after: `brake.svg`
    /// for `brake.sacm.xmi`, as the review's report is named beside it.
    pub file: String,
    pub words: ExportWords,
    /// The diagram shown split at the nodes the user picked, a file for
    /// each fragment in one `.zip` (X2, DX7 to DX9); `None` for one file.
    pub split: Option<ExportSplit>,
}

/// File ▸ Export ▸ Interactive Diagram… as the page asks it (X3 of
/// `docs/roadmap/diagram-export.md`): the diagram shown as one HTML page.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct PageExport {
    /// The open case's file name, which the page is named after:
    /// `brake.html` for `brake.sacm.xmi`.
    pub file: String,
    /// The words the page holds, as an SVG's: its title, its description
    /// and the notice of its faces.
    pub words: ExportWords,
    pub viewer: ExportViewer,
    /// What readers can see (X4), as the dialog's checkboxes leave it.
    pub reading: PageReading,
    /// The website kit in place of the page (X5): `<case>.zip` of the
    /// viewer as a module, its data, its faces and its README; `viewer` is
    /// then the module and its style. `None` for the page.
    #[serde(default)]
    pub kit: Option<ExportKit>,
}

/// What the website kit (X5 of `docs/roadmap/diagram-export.md`) holds
/// beside the viewer: the README, in the interface's words, which the core
/// fills with `{title}`, `{stem}`, `{data}` (the data's file as a URL),
/// `{script}` and `{version}`; and what its preview says where it cannot
/// show the diagram.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct ExportKit {
    pub readme: String,
    pub unopened: KitUnopened,
}

/// What the kit's preview, `index.html`, says in the diagram's place where
/// the viewer cannot run, as on a page opened from disk (#1226): the
/// interface's words, shown as given.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct KitUnopened {
    /// Why no diagram is shown.
    pub why: String,
    /// How to see it on this computer: `command`, shown after it.
    pub serve: String,
    pub command: String,
    /// What to open once the command runs.
    pub open: String,
    /// The export to open from disk or send instead.
    pub instead: String,
}

/// What readers of the interactive page can see (X4 of
/// `docs/roadmap/diagram-export.md`): each a checkbox of the dialog, the
/// data carrying it only when it is on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct PageReading {
    /// Each node's description (its statement, T3) in the details.
    pub descriptions: bool,
    /// The terms of the glossary the diagram uses, as toggletips on the
    /// terms and a list (L5).
    pub glossary: bool,
    /// Every argument package and contract module (R30) as a view of its
    /// own, an away element's compartment opening its module (DX6, M1) and
    /// a module or contract reference what it names.
    pub modules: bool,
    /// Each node's SACM class and assertion declaration.
    pub sacm: bool,
    /// Each piece of evidence's locations (X7, DX15), a web address a link.
    #[serde(default)]
    pub evidence: bool,
    /// The problem list's errors and warnings on their nodes, at the
    /// revision exported (X7, DX16).
    #[serde(default)]
    pub problems: bool,
    /// The review's open findings on their nodes, with their guidelines and
    /// without who filed them (X7, DX16).
    #[serde(default)]
    pub findings: bool,
}

/// The viewer of the interactive page as the interface built it
/// (`ui/src/viewer/`): a classic script and a style sheet, put in the page
/// as written and named by their SHA-256 in its policy (DX14).
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct ExportViewer {
    pub script: String,
    pub style: String,
}

/// Where the diagram shown is split (DX7): the nodes cut at, in the order
/// the fragments are numbered, and each fragment's name (DX9), in the
/// interface's language, which the off-diagram decorators show.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct ExportSplit {
    /// The name of the first fragment, which holds the top of the argument.
    pub first: String,
    pub cuts: Vec<ExportCut>,
}

/// A node the diagram is cut at, and the name of the fragment it heads.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct ExportCut {
    /// The node's SACM id: a goal or a strategy another node supports.
    pub node: String,
    pub name: String,
}

/// What the export dialog offers to split the diagram shown at (X2, DX7):
/// the start of the files' names, as the core names them from the case's
/// file (`brake` of `brake-1.svg`), and the nodes it may be cut at, in the
/// diagram's order. Anything else is refused (`AF-EXPORT-009`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct ExportSplitOffer {
    pub stem: String,
    pub cuts: Vec<String>,
}

/// What one export draws (DX6).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub enum ExportScope {
    /// The diagram shown: the whole case, or the argument package shown. One
    /// `.svg`.
    Shown,
    /// Every argument package, a file each, in one `.zip`.
    Modules,
}

/// The look of the SVG (DX5).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub enum ExportTheme {
    Light,
    Dark,
}

/// The words an exported file holds (DX4), in the interface's language: the
/// core sends codes, not sentences, so the page hands them in. Each is a
/// template whose `{name}`s the core fills.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct ExportWords {
    /// The title of the whole case's diagram: `{case}`, the case's name.
    pub case_title: String,
    /// The title of an argument package's diagram: `{case}` and `{module}`.
    pub module_title: String,
    /// The description: `{goals}`, `{strategies}`, `{solutions}` and
    /// `{undeveloped}`, the counts drawn, away elements left out.
    pub description: String,
    /// The name of a case that has none.
    pub unnamed_case: String,
    /// The name of an argument package that has none.
    pub unnamed_module: String,
    /// The title of the whole case's architecture view (contracts plan
    /// CA9): `{case}`.
    pub case_architecture_title: String,
    /// The title of a module of modules' architecture view: `{case}` and
    /// `{module}`.
    pub module_architecture_title: String,
    /// The description of an architecture view: `{modules}` and
    /// `{contracts}`, the symbols drawn.
    pub architecture_description: String,
    /// What the file says of the faces it carries, before their licence (the
    /// SIL Open Font License, in English as written): `{version}`, the
    /// application's, and `{sans}`, `{sansJp}` and `{mono}`, the names the
    /// faces are embedded as.
    pub notice: String,
    /// The title of a fragment of a split diagram: `{title}`, the diagram's
    /// title, and `{fragment}`, the fragment's name.
    pub fragment_title: String,
    /// Between the names of the fragments an off-diagram decorator names,
    /// when the node it is on is repeated in several.
    pub separator: String,
}

/// The TypeScript declarations of every type above, in one module, as
/// `bindings/api.ts` holds them.
#[cfg(feature = "typescript")]
pub fn typescript() -> String {
    let cfg = ts_rs::Config::new();
    let declarations = [
        OpenResult::decl(&cfg),
        LinkedFile::decl(&cfg),
        LinkedState::decl(&cfg),
        LinkResult::decl(&cfg),
        OpenPhase::decl(&cfg),
        PatternFile::decl(&cfg),
        PatternParameter::decl(&cfg),
        PatternTopic::decl(&cfg),
        PatternForm::decl(&cfg),
        FormParameter::decl(&cfg),
        FormBall::decl(&cfg),
        FormChoice::decl(&cfg),
        FormAlternative::decl(&cfg),
        PatternFormResult::decl(&cfg),
        InstantiateFormResult::decl(&cfg),
        PatternSummary::decl(&cfg),
        PatternSummaryResult::decl(&cfg),
        LibraryPattern::decl(&cfg),
        PatternPreview::decl(&cfg),
        PatternUseAsk::decl(&cfg),
        PatternValue::decl(&cfg),
        PatternBall::decl(&cfg),
        PatternChoice::decl(&cfg),
        OpenedFile::decl(&cfg),
        Guidelines::decl(&cfg),
        ElementSccg::decl(&cfg),
        GuidelineLicence::decl(&cfg),
        GuidelineCategory::decl(&cfg),
        Guideline::decl(&cfg),
        GuidelineExamples::decl(&cfg),
        GuidelineReference::decl(&cfg),
        GuidelineRepair::decl(&cfg),
        GuidelineDistinction::decl(&cfg),
        RetiredGuideline::decl(&cfg),
        GuidelineProfile::decl(&cfg),
        GuidelinePass::decl(&cfg),
        GuidelinePrecheck::decl(&cfg),
        DiagnosticCounts::decl(&cfg),
        Refusal::decl(&cfg),
        MessageArgument::decl(&cfg),
        ArgumentValue::decl(&cfg),
        DiagramAt::decl(&cfg),
        ElementDetails::decl(&cfg),
        ElementTerm::decl(&cfg),
        TermContextOf::decl(&cfg),
        RelationshipDetails::decl(&cfg),
        RelationshipEnd::decl(&cfg),
        Declaration::decl(&cfg),
        LineHolding::decl(&cfg),
        HeldLine::decl(&cfg),
        ViewCode::decl(&cfg),
        NodeKind::decl(&cfg),
        Overview::decl(&cfg),
        OverviewModule::decl(&cfg),
        OverviewPicture::decl(&cfg),
        OverviewCounts::decl(&cfg),
        OverviewElement::decl(&cfg),
        OverviewGap::decl(&cfg),
        OverviewIncomplete::decl(&cfg),
        OverviewReview::decl(&cfg),
        Outline::decl(&cfg),
        OutlineRow::decl(&cfg),
        OutlineRelation::decl(&cfg),
        Package::decl(&cfg),
        Point::decl(&cfg),
        Rect::decl(&cfg),
        Shape::decl(&cfg),
        TextRole::decl(&cfg),
        AcpMark::decl(&cfg),
        MultiplicityKind::decl(&cfg),
        MultiplicityMark::decl(&cfg),
        AcpKind::decl(&cfg),
        AcpChoice::decl(&cfg),
        AcpGoal::decl(&cfg),
        AcpChoices::decl(&cfg),
        MultiplicityChoice::decl(&cfg),
        MultiplicityChoices::decl(&cfg),
        BallGone::decl(&cfg),
        TextLine::decl(&cfg),
        TermMark::decl(&cfg),
        LinkMark::decl(&cfg),
        Cross::decl(&cfg),
        Decorator::decl(&cfg),
        AwayMark::decl(&cfg),
        DiagramNode::decl(&cfg),
        EdgeKind::decl(&cfg),
        LineStyle::decl(&cfg),
        Arrowhead::decl(&cfg),
        Head::decl(&cfg),
        DiagramEdge::decl(&cfg),
        Diagram::decl(&cfg),
        Legend::decl(&cfg),
        LegendEntry::decl(&cfg),
        LegendSymbol::decl(&cfg),
        LegendGroup::decl(&cfg),
        ElementKind::decl(&cfg),
        TextField::decl(&cfg),
        WhenHeld::decl(&cfg),
        AddChoice::decl(&cfg),
        AddChoices::decl(&cfg),
        DefeatChoice::decl(&cfg),
        AwayChoice::decl(&cfg),
        AwayCandidate::decl(&cfg),
        AwayModule::decl(&cfg),
        ReferenceChoice::decl(&cfg),
        AwayChoices::decl(&cfg),
        ContractParticipant::decl(&cfg),
        ContractParticipants::decl(&cfg),
        ContractTable::decl(&cfg),
        ContractTableModule::decl(&cfg),
        ContractTableParticipant::decl(&cfg),
        ContractTableElement::decl(&cfg),
        ContractTableMatch::decl(&cfg),
        ContractTableHeld::decl(&cfg),
        ContractTableReference::decl(&cfg),
        RemovalCiter::decl(&cfg),
        PublicNarrowing::decl(&cfg),
        ElementAway::decl(&cfg),
        ElementInstance::decl(&cfg),
        ElementReference::decl(&cfg),
        RemovalNode::decl(&cfg),
        Removal::decl(&cfg),
        RemovalPublication::decl(&cfg),
        ConfidenceArgument::decl(&cfg),
        AcpRemoval::decl(&cfg),
        LineRemoval::decl(&cfg),
        MoveTarget::decl(&cfg),
        MoveLine::decl(&cfg),
        MoveTargets::decl(&cfg),
        ModuleTarget::decl(&cfg),
        ModuleTargets::decl(&cfg),
        ConnectTarget::decl(&cfg),
        ConnectTargets::decl(&cfg),
        RenumberedNode::decl(&cfg),
        Glossary::decl(&cfg),
        EvidenceRegister::decl(&cfg),
        EvidenceRow::decl(&cfg),
        EvidenceNode::decl(&cfg),
        EvidenceTarget::decl(&cfg),
        EvidenceAway::decl(&cfg),
        EvidenceCited::decl(&cfg),
        EvidenceLocation::decl(&cfg),
        EvidenceArtifact::decl(&cfg),
        CoveredInput::decl(&cfg),
        CaseInputs::decl(&cfg),
        CaseInput::decl(&cfg),
        CitableEvidence::decl(&cfg),
        CitableRow::decl(&cfg),
        ArtifactField::decl(&cfg),
        CseRegister::decl(&cfg),
        CseClaim::decl(&cfg),
        CsePiece::decl(&cfg),
        CseAgainst::decl(&cfg),
        CseJustification::decl(&cfg),
        CseLine::decl(&cfg),
        CseAway::decl(&cfg),
        CseSide::decl(&cfg),
        CseAcp::decl(&cfg),
        GlossaryPackage::decl(&cfg),
        GlossaryCategory::decl(&cfg),
        GlossaryCategoryName::decl(&cfg),
        TermKind::decl(&cfg),
        GlossaryTerm::decl(&cfg),
        TermField::decl(&cfg),
        GlossaryUses::decl(&cfg),
        GlossaryUseKind::decl(&cfg),
        GlossaryUse::decl(&cfg),
        TermUses::decl(&cfg),
        NodeTermUses::decl(&cfg),
        TermUse::decl(&cfg),
        ProblemRepair::decl(&cfg),
        EditResult::decl(&cfg),
        History::decl(&cfg),
        Rebasing::decl(&cfg),
        ReviewWrite::decl(&cfg),
        ReviewOpened::decl(&cfg),
        WriteResult::decl(&cfg),
        ImportQuestions::decl(&cfg),
        ImportItem::decl(&cfg),
        ImportClass::decl(&cfg),
        ImportRefusal::decl(&cfg),
        ImportResult::decl(&cfg),
        ImportOpened::decl(&cfg),
        SaveResult::decl(&cfg),
        Relinked::decl(&cfg),
        RecoveryCopy::decl(&cfg),
        FoundRecovery::decl(&cfg),
        KeepResult::decl(&cfg),
        Problems::decl(&cfg),
        Problem::decl(&cfg),
        ProblemElement::decl(&cfg),
        ProblemSeverity::decl(&cfg),
        ProblemSource::decl(&cfg),
        Review::decl(&cfg),
        ReviewFinding::decl(&cfg),
        FiledAgainst::decl(&cfg),
        FiledText::decl(&cfg),
        FindingStatus::decl(&cfg),
        StillApplies::decl(&cfg),
        NoLongerApplies::decl(&cfg),
        Amendment::decl(&cfg),
        FindingState::decl(&cfg),
        FindingChange::decl(&cfg),
        ReviewResult::decl(&cfg),
        ReviewMark::decl(&cfg),
        Unmarked::decl(&cfg),
        PacketResult::decl(&cfg),
        ReviewPacket::decl(&cfg),
        PacketPassShown::decl(&cfg),
        PacketPackageShown::decl(&cfg),
        PacketReason::decl(&cfg),
        PacketPrecheckShown::decl(&cfg),
        ReviewProposal::decl(&cfg),
        ProposedPattern::decl(&cfg),
        EditLanguages::decl(&cfg),
        SecondFrom::decl(&cfg),
        SecondLanguage::decl(&cfg),
        UntaggedTexts::decl(&cfg),
        LangText::decl(&cfg),
        LangValue::decl(&cfg),
        PatternTopicTexts::decl(&cfg),
        ProposalChange::decl(&cfg),
        ProposalStatus::decl(&cfg),
        ProposalState::decl(&cfg),
        ProposalHeld::decl(&cfg),
        ProposalRenamed::decl(&cfg),
        Proposing::decl(&cfg),
        ProposingAfter::decl(&cfg),
        Agents::decl(&cfg),
        AgentAsk::decl(&cfg),
        AgentNeed::decl(&cfg),
        AgentClient::decl(&cfg),
        AgentRequest::decl(&cfg),
        ReviewActivity::decl(&cfg),
        AgentFiled::decl(&cfg),
        AgentSaved::decl(&cfg),
        ReviewAsk::decl(&cfg),
        ReviewScope::decl(&cfg),
        RequestKind::decl(&cfg),
        Doubt::decl(&cfg),
        ChallengeOutcome::decl(&cfg),
        ChallengeEnding::decl(&cfg),
        RecordResult::decl(&cfg),
        ReviewRequestKept::decl(&cfg),
        ReviewRequestNode::decl(&cfg),
        ReviewRequestStatus::decl(&cfg),
        SvgExport::decl(&cfg),
        ExportScope::decl(&cfg),
        ExportTheme::decl(&cfg),
        ExportWords::decl(&cfg),
        ExportSplit::decl(&cfg),
        ExportCut::decl(&cfg),
        ExportSplitOffer::decl(&cfg),
        PageExport::decl(&cfg),
        ExportViewer::decl(&cfg),
        ExportKit::decl(&cfg),
        KitUnopened::decl(&cfg),
        PageReading::decl(&cfg),
    ];
    let mut out = String::from(
        "// Generated from crates/af-api/src/contract.rs by its tests; do not edit.\n\
         // To regenerate: AF_UPDATE_BINDINGS=1 cargo test -p af-api --test bindings\n",
    );
    for declaration in declarations {
        out.push('\n');
        out.push_str("export ");
        out.push_str(&declaration);
        out.push('\n');
    }
    out
}
