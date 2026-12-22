//! The open document and its history.
//!
//! A [`Session`] holds the one SACM document of an open file. Every change
//! is a command: the session expands it into SACM operations (through
//! `af-gsn`), applies them all or none, gives the document a new revision and
//! keeps one [`ChangeRecord`] of it; a change of the glossary goes through
//! `af-terms`, and a location of evidence through `af-registers`, in the same
//! way. Undo and redo are commands too, and make
//! revisions of their own: a revision only ever goes up, so an answer the
//! interface holds for an earlier one is always recognisably old.
//!
//! Undo keeps whole-document snapshots: `Document` is `Clone`, and a snapshot
//! cannot be undone wrongly, as an inverse operation could. Since libSACM
//! 0.5.1 a clone shares everything with the original and an edit copies only
//! what it changes (LIB-EDIT-027), so a snapshot holds about what its step
//! changed. The history keeps the last [`HISTORY`] commands.
//!
//! The session also knows which state of the document was last saved, and
//! whether the document is in that state: undo back to it is saved again
//! (plan decision S3). A revision cannot say this, since undo makes one too;
//! each state is named instead by the revision of the command that made it.
//!
//! A command can also be run again from its record ([`Session::run`]), and
//! a list of them made again on another document ([`Session::replayed`]):
//! how a review proposal is shown, accepted and made again (milestone 4,
//! step 2). A command and the ids it created are a [`Step`], which serializes.
//!
//! It does no I/O and builds for `wasm32-unknown-unknown`.

use af_gsn::ElementKind;
use af_gsn::commands::{
    self, AcpKind, AddError, Added, Challenged, ChildConnected, Connected, Line, Moved, Removed,
    Repaired, Target, TextField, TextSet,
};
/// The topic `Command::SetPatternText` sets (W77).
pub use af_gsn::pattern::PatternTopic;
use af_gsn::view::{self as gsn_view, MultiplicityKind, View};
/// The attribute `Command::SetEvidenceArtifact` sets.
pub use af_registers::covers::is_dependency;
use af_registers::covers::{self, Covering};
pub use af_registers::edit::ArtifactField;
use af_registers::edit::{self as registers, LocationError};
use af_terms::edit::{self as terms, Made, Place, TermError, TermField};
use sacm::model::Document;
use std::collections::{BTreeSet, HashMap};

/// How many commands undo can take back.
pub const HISTORY: usize = 100;

/// Who asked for a change.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Origin {
    /// The person at the interface.
    User,
}

/// The value of a pattern's parameter in a use (`usePattern`, TP11):
/// the token, with its braces, and what replaces it.
#[derive(
    Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize, schemars::JsonSchema,
)]
#[serde(rename_all = "camelCase")]
pub struct PatternValue {
    /// The parameter's token, braces and all, such as `{command}`, as
    /// `pattern` lists it.
    pub token: String,
    /// What replaces the token in the texts of the instance.
    pub value: String,
}

/// The answer for one ball of a pattern in a use (`usePattern`, TP11),
/// `element` the SACM id of the pattern element the ball is on. A ball inside
/// a solid ball's branch is answered once per instance of it (T7, GSN v3
/// §2:8.2.7): `within` names the instance, the index of its row in the
/// answer of each solid ball around it, outermost first; empty, and left
/// out, for a ball no solid ball holds.
#[derive(
    Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize, schemars::JsonSchema,
)]
#[serde(
    tag = "ball",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum PatternBall {
    /// A solid ball: one entry per instance, each the values of the
    /// parameters that vary per instance.
    Many {
        element: String,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        within: Vec<usize>,
        instances: Vec<Vec<PatternValue>>,
    },
    /// A hollow ball: whether its branch is built.
    Optional {
        element: String,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        within: Vec<usize>,
        /// True builds the hollow ball's branch; false leaves it out.
        included: bool,
    },
}

/// The answer for one choice of a pattern in a use (`usePattern`, T9):
/// `element` the SACM id of the pattern's choice, `chosen` those of the
/// alternatives the instance keeps, exactly `m` for a label "m of n" and one
/// at least for any other (AF-EDIT-115). A choice inside a solid ball's
/// branch is answered once per instance of it, `within` naming the instance
/// as a ball's answer does; one inside an alternative only where that
/// alternative is chosen.
#[derive(
    Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize, schemars::JsonSchema,
)]
#[serde(rename_all = "camelCase")]
pub struct PatternChoice {
    pub element: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub within: Vec<usize>,
    pub chosen: Vec<String>,
}

/// The pattern file whose text is `text`, read strictly as a file is
/// opened; AF-EDIT-094 when it does not read, or is no pattern.
fn read_pattern(text: &str) -> Result<Document, AddError> {
    use sacm::xmi::{self, Mode, ReadOptions};
    let not_a_pattern = AddError::Refused(commands::Refusal::NotAPattern);
    let read = xmi::read(
        text.as_bytes(),
        &ReadOptions::default().with_mode(Mode::Strict),
    )
    .map_err(|_| not_a_pattern)?
    .into_document();
    if af_gsn::pattern::is_pattern(&read) {
        Ok(read)
    } else {
        Err(AddError::Refused(commands::Refusal::NotAPattern))
    }
}

/// The pattern a use reads: the file whose text is `pattern`, or with
/// `copy`, the pattern package of that id the case holds already, as a
/// pattern file holds it (T8; TP15). AF-EDIT-109 for both or neither, or a
/// copy that is no pattern package of `document`.
fn pattern_of(
    document: &Document,
    pattern: &str,
    copy: Option<&str>,
) -> Result<Document, AddError> {
    // In a pattern, a use is refused before what it names is read, as
    // `commands::use_pattern` refuses it (AF-EDIT-102).
    if af_gsn::pattern::is_pattern(document) {
        return Err(AddError::Refused(commands::Refusal::PatternInPattern));
    }
    let unknown = AddError::Refused(commands::Refusal::PatternSourceUnknown);
    match copy {
        Some(_) if !pattern.is_empty() => Err(unknown),
        Some(copy) => af_gsn::pattern::copy_as_pattern(document, copy).ok_or(unknown),
        None if pattern.is_empty() => Err(unknown),
        None => read_pattern(pattern),
    }
}

/// Uses the pattern whose file text is `pattern`, or the copy `copy` of one
/// in `document`, as [`commands::use_pattern`] builds it from the session's
/// answers.
#[allow(clippy::too_many_arguments)]
fn apply_pattern(
    document: &mut Document,
    view: &View,
    pattern: &str,
    copy: Option<&str>,
    goal: Option<&str>,
    package: Option<&str>,
    values: &[PatternValue],
    balls: &[PatternBall],
    choices: &[PatternChoice],
    take_statement: bool,
    language: &str,
    interface: &str,
) -> Result<commands::Used, AddError> {
    let read = pattern_of(document, pattern, copy)?;
    let (given, answers, chosen) = answers_of(values, balls, choices);
    commands::use_pattern(
        document,
        view,
        &commands::PatternUse {
            pattern: &read,
            goal,
            package,
            values: &given,
            balls: &answers,
            choices: &chosen,
            take_statement,
            language,
        },
        interface,
    )
}

/// Instantiates the pattern drawn at the node `element` of `document`, as
/// [`commands::instantiate`] builds it from the session's answers (T10).
fn apply_instantiate(
    document: &mut Document,
    view: &View,
    element: &str,
    values: &[PatternValue],
    balls: &[PatternBall],
    choices: &[PatternChoice],
    language: &str,
) -> Result<commands::Used, AddError> {
    let (given, answers, chosen) = answers_of(values, balls, choices);
    commands::instantiate(
        document,
        view,
        &commands::Instantiation {
            node: element,
            values: &given,
            balls: &answers,
            choices: &chosen,
            language,
        },
    )
}

/// The session's answers to a use, as [`commands::use_pattern`] reads them.
fn answers_of(
    values: &[PatternValue],
    balls: &[PatternBall],
    choices: &[PatternChoice],
) -> (
    Vec<(String, String)>,
    Vec<commands::BallAnswer>,
    Vec<commands::ChoiceAnswer>,
) {
    let pairs = |values: &[PatternValue]| -> Vec<(String, String)> {
        values
            .iter()
            .map(|each| (each.token.clone(), each.value.clone()))
            .collect()
    };
    let given = pairs(values);
    let answers: Vec<commands::BallAnswer> = balls
        .iter()
        .map(|ball| match ball {
            PatternBall::Many {
                element,
                within,
                instances,
            } => commands::BallAnswer::Many {
                element: element.clone(),
                within: within.clone(),
                instances: instances.iter().map(|row| pairs(row)).collect(),
            },
            PatternBall::Optional {
                element,
                within,
                included,
            } => commands::BallAnswer::Optional {
                element: element.clone(),
                within: within.clone(),
                included: *included,
            },
        })
        .collect();
    let chosen: Vec<commands::ChoiceAnswer> = choices
        .iter()
        .map(|choice| commands::ChoiceAnswer {
            element: choice.element.clone(),
            within: choice.within.clone(),
            chosen: choice.chosen.clone(),
        })
        .collect();
    (given, answers, chosen)
}

/// An edit that would change a pattern package of the case: refused,
/// AF-EDIT-103 (TP14).
#[derive(Clone, Copy, Debug)]
struct InPatternPackage;

impl From<InPatternPackage> for AddError {
    fn from(_: InPatternPackage) -> Self {
        AddError::Refused(commands::Refusal::InPatternPackage)
    }
}

impl From<InPatternPackage> for TermError {
    fn from(_: InPatternPackage) -> Self {
        TermError::Refused(terms::Refusal::InPatternPackage)
    }
}

impl From<InPatternPackage> for LocationError {
    fn from(_: InPatternPackage) -> Self {
        LocationError::Refused(registers::Refusal::InPatternPackage)
    }
}

/// A requested change. It serializes with its kind as `command`, so a
/// review proposal can be kept in a recovery copy (PP11).
#[derive(
    Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize, schemars::JsonSchema,
)]
#[serde(
    tag = "command",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum Command {
    /// Add an element of `kind` under the node `parent`, or at the top level
    /// when it is null.
    Add {
        parent: Option<String>,
        kind: ElementKind,
        /// For a top-level Goal: the package it went into.
        package: Option<String>,
    },
    /// Set the identifier, name or statement of the node `element` to `text`.
    SetText {
        element: String,
        field: TextField,
        text: String,
        /// The language the text is written in, a language tag: English
        /// or the case's second language, as `case_overview`'s
        /// `edit_languages` names them; any other is refused (AF-EDIT-127).
        /// A statement, a participant text or a ball's label is written
        /// into its value tagged with it (or with its primary language),
        /// or, when it has none, into a new value tagged with it, added
        /// beside the others; every other value is kept as it is, so a text
        /// in one language never replaces or relabels another's (W17,
        /// LG1). A value with no language is read as English where none is
        /// tagged English (#1307): English is written into it, and tags it
        /// English, so write English there only where the text with no
        /// language is English, as the user says. A name holds one
        /// language: it is replaced, and takes this one (W16, LG6). An
        /// identifier has none, and this is not used.
        language: String,
    },
    /// Say which language a text of the node `element`'s statement is in
    /// (#1307), when it is held under the wrong one: the text in `from` is
    /// said to be in `to`, its words unchanged, in one undo step. Nothing is
    /// translated: use it only where the text is in `to` already, as the
    /// user says, never on a guess from the words. A statement holds one
    /// text per language (`element` gives the one read; the user sees each
    /// in Element Properties).
    SetStatementLanguage {
        element: String,
        /// The language the text is held in now, a language tag as the file
        /// has it (`en`, `de`, `fr`), matched as `setText` matches one: for
        /// English, a text with no language read as English (#1307). Empty
        /// for a text with no language. Refused when the statement holds no
        /// text in it (AF-EDIT-134).
        from: String,
        /// The language the text is in: English or the case's second
        /// language, as `case_overview`'s `edit_languages` names them; any
        /// other is refused (AF-EDIT-127).
        to: String,
        /// What happens when the statement holds a text in `to` already:
        /// `refuse` (AF-EDIT-135), `swap` (the two change languages, the
        /// one there taking `from`'s), or `replace` (the one there is
        /// deleted). Ask the user which; never replace a text unasked.
        when_held: af_terms::text::WhenHeld,
    },
    /// Remove the text of the node `element`'s statement in `language`, the
    /// texts in its other languages kept (#1307): a language tag as
    /// `setStatementLanguage`'s `from`, empty for a text with no language.
    /// Refused when the statement holds no text in it (AF-EDIT-134). The
    /// last one removed leaves the node with no statement, refused while
    /// the node has further descriptions (AF-EDIT-138).
    RemoveStatementText { element: String, language: String },
    /// Add a description to the node `element` after its others, holding
    /// `text` in `language` (W97, #1364): a further description, which
    /// Element Properties shows under the statement and the diagram does
    /// not draw. Its other language is then set with `setDescriptionText`.
    /// Refused where the node has no description (AF-EDIT-137): its first
    /// is its statement, set with `setText`. An empty text adds nothing.
    AddDescription {
        element: String,
        text: String,
        /// The language the text is written in: English or the case's
        /// second language, as `setText`'s (AF-EDIT-127).
        language: String,
    },
    /// Set the text in `language` of the node `element`'s further
    /// description at `index` to `text` (W98, #1364), as `setText` writes
    /// a statement: the text in that language written, or added beside
    /// the others, every other language kept. An empty text removes that
    /// language's text, and the description with its last.
    SetDescriptionText {
        element: String,
        /// The description's place among the node's descriptions, in the
        /// file's order: 1 is the second, the first further one, as
        /// `element` lists them. 0, the statement, and a place past the
        /// last are refused (AF-EDIT-136).
        index: usize,
        text: String,
        /// The language the text is written in: English or the case's
        /// second language, as `setText`'s (AF-EDIT-127).
        language: String,
    },
    /// Remove the node `element`'s further description at `index` (1 for
    /// the second), with every language it holds (W99, #1364); those after
    /// it move up one place. 0, the statement, and a place past the last
    /// are refused (AF-EDIT-136).
    RemoveDescription { element: String, index: usize },
    /// Clear the away element `element`'s own identifier, name and
    /// statement (W95, #742), which a file may give it and the diagram never
    /// draws: what is drawn, the cited element's, stays, one undo step. The
    /// repair of AF-GSN-015, which `problems` reports where they differ
    /// from the cited element's. Refused for anything but an away element
    /// (AF-EDIT-011); nothing changes where it gives none.
    ClearAwayText { element: String },
    /// Set the topic `topic` of the open pattern's description to `text`
    /// (W77; pattern templates plan, TP4): its name, identifier, version,
    /// alias, intent, motivation, participants, collaboration,
    /// applicability, consequences, implementation, examples, known uses or
    /// related patterns. Only in a pattern file (AF-EDIT-090). An element's
    /// own participant text is `setText` with the field `Participant` (W78).
    SetPatternText {
        topic: PatternTopic,
        text: String,
        /// The language the text is written in: English or the case's
        /// second language, as `setText`'s (AF-EDIT-127). A topic held in
        /// several languages is written into its value in it, or a new
        /// one, as `setText` writes a statement (W17, LG1); the name takes
        /// it, as an element's name does (LG6). The identifier and the
        /// version are one text in no language.
        language: String,
    },
    /// Declare `token`, a token in curly brackets such as `{command}` that
    /// the pattern's texts use, a parameter of the pattern: an abstract
    /// term written so, with `definition` unless it is empty, in the
    /// file's first glossary, or in one made for it named `newPackageName`
    /// (W79; pattern templates plan, TP5). Only in a pattern file
    /// (AF-EDIT-091). Its definition is then set with `setTermText`, and
    /// one no text uses removed with `removeTerm`.
    DeclareParameter {
        token: String,
        definition: String,
        new_package_name: String,
    },
    /// Use the pattern `pattern`, the text of a pattern file, on the Goal
    /// `goal`, or on a new top-level Goal in the argument package `package`
    /// (the one shown) when `goal` is null (W80, W81; pattern templates
    /// plan, TP10 to TP15). The pattern is copied into the case once per
    /// identifier and version, an abstract package below its root, and its
    /// structure built under the Goal: each instance concrete, its tokens
    /// replaced, numbered as an added node is, and linked by `abstractForm`
    /// to the copy's element when that is uninstantiated. `values` gives
    /// each parameter asked once; `balls` each ball's answer, by the SACM
    /// id of the pattern element it is on: a solid ball's instances, each
    /// its values, or whether a hollow ball's branch is built; a ball
    /// inside a solid ball's branch once per instance of it, `within`
    /// naming the instance (T7); `choices` each choice's answer, the
    /// alternatives the instance keeps, by the same ids and `within`, left
    /// out when the pattern has none (T9). The Goal takes the pattern's top
    /// statement when `takeStatement`. `language`
    /// is the one the pattern's texts are read in. Each text built is in
    /// the case's own two languages alone, whatever `language` is: English
    /// and its second, as `case_overview` gives them (`edit_languages`); a
    /// text that holds neither is built as the pattern has it, and the copy
    /// keeps every language (#1222). One undo step.
    ///
    /// For a pattern the case holds a copy of already, `copy` names that
    /// copy, the pattern package, in place of `pattern`, which is then left
    /// out (T8; TP15): each ball's `element` is then the copy's own. One of
    /// the two, never both (AF-EDIT-109).
    UsePattern {
        #[serde(default, skip_serializing_if = "String::is_empty")]
        pattern: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[schemars(with = "String")]
        copy: Option<String>,
        goal: Option<String>,
        package: Option<String>,
        values: Vec<PatternValue>,
        balls: Vec<PatternBall>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        choices: Vec<PatternChoice>,
        take_statement: bool,
        language: String,
    },
    /// Instantiate the pattern drawn inside the case at the node `element`
    /// (pattern templates plan, T10; TP17; W90): a node with pattern
    /// notation, or a Goal whose branch holds it. The branch below the
    /// nearest concrete Goal above the notation is moved, each element with
    /// its SACM id, into a new pattern package of the case, identified by
    /// the Goal's identifier at version 1, the Goal copied there as its top;
    /// then the package is used on the Goal as `usePattern` uses a copy, the
    /// Goal keeping its statement: `values`, `balls` and `choices` as
    /// `usePattern`'s, each ball and choice by the id of the moved element
    /// it is on. `language` is the one the texts are read in; they are
    /// built in every language they hold, being the case's own. One undo
    /// step: the move and the use.
    Instantiate {
        element: String,
        values: Vec<PatternValue>,
        balls: Vec<PatternBall>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        choices: Vec<PatternChoice>,
        language: String,
    },
    /// Remove the node `element` and what goes with it.
    Remove { element: String },
    /// Move the node `element`, with what is under it, under the node `to`,
    /// or to the top level when it is null.
    Move { element: String, to: Option<String> },
    /// Move the node `element`, with what is drawn under it only through
    /// it, into the module `module`, an argument package `case_overview`
    /// lists (W105, #1359): every id, text and line kept, the line to its
    /// parent then joining two modules, held by `module`. Refused for a
    /// public node or one that moves with it (AF-EDIT-141), a module whose
    /// away element cites what moves, or that what moves cites by an away
    /// element (AF-EDIT-142), a module with a node of the identifier of
    /// one that moves (AF-EDIT-140), a module of modules (AF-EDIT-086), a
    /// contract module (AF-EDIT-080), a pattern's copy (AF-EDIT-103), and
    /// the node's own module (AF-EDIT-019).
    MoveToModule { element: String, module: String },
    /// Give the node `element` another parent, the node `to`, or its first
    /// when it is joined to nothing (W47 to W50): by the line its kind or
    /// its lines take. `asContext` says the line where the node takes
    /// either, an away goal or a module reference joined to nothing: true
    /// for context, false for support, where `to` allows both (refused with
    /// AF-EDIT-049 when absent there); where `to` allows one, that one. It
    /// is read there alone, and recorded only where read.
    Connect {
        element: String,
        to: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[schemars(with = "bool")]
        as_context: Option<bool>,
    },
    /// Connect the node `child` under the node `parent`, from the parent
    /// (W96): a node of the parent's module as `connect` connects it; an
    /// element of another module, `child` naming the element itself, by an
    /// away element of the parent's module citing it: the first there that
    /// is joined to nothing, else a new one, as `addAway` adds it (never a
    /// second away element for it while one there is unused). `asContext`
    /// says the line where the child takes either: an away goal or a module
    /// reference joined to nothing, or a goal of another module; true for
    /// context, false for support, where `parent` allows both (AF-EDIT-049
    /// when absent there); where it allows one, that one. It is read there
    /// alone, and recorded only where read.
    ConnectChild {
        parent: String,
        child: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[schemars(with = "bool")]
        as_context: Option<bool>,
    },
    /// Move the challenge the node `element` makes onto the line from `from`
    /// to `to` of `relationship`.
    MoveToLine {
        element: String,
        relationship: String,
        from: String,
        to: String,
    },
    /// Mark the Goal `element` undeveloped, or clear the mark.
    SetUndeveloped {
        element: String,
        /// True marks it; false clears the mark.
        undeveloped: bool,
    },
    /// Mark the node `element` uninstantiated, or clear the mark (W54).
    SetUninstantiated {
        element: String,
        /// True marks it; false clears the mark.
        uninstantiated: bool,
    },
    /// Make the node `element` public, or clear the mark (W67; modular plan
    /// MX16): a citation of it in its module's interface.
    SetPublic {
        element: String,
        /// True makes it public; false clears the mark.
        public: bool,
    },
    /// Mark the Goal `element` to be supported by contract, or clear the
    /// mark (W70; modular plan MX18).
    SetSupportedByContract {
        element: String,
        /// True marks it; false clears the mark.
        supported_by_contract: bool,
    },
    /// Set the ball of multiplicity (`many`) or optionality (`optional`) on
    /// the line from `from` to `to` of `relationship`, or remove it when
    /// `multiplicity` is null (W55). The ball is the element's at `to`.
    SetMultiplicity {
        relationship: String,
        from: String,
        to: String,
        multiplicity: Option<MultiplicityKind>,
    },
    /// Join the node `element` by context in place of the support line that
    /// `relationship` draws.
    RepairJoin {
        element: String,
        relationship: String,
    },
    /// Add the term `term` as context of the node `node` (W44).
    AddTermContext { node: String, term: String },
    /// Challenge the node, or the line of the relationship, `at` with a new
    /// element of `kind`.
    Challenge {
        at: String,
        /// For a line: the nodes it runs from and to.
        line: Option<(String, String)>,
        kind: ElementKind,
    },
    /// Mark the node, or the first line of the relationship, `at` defeated
    /// (W87), or clear its defeat (W88), when `defeated` is false (DF1,
    /// DF2 of the challenges plan): only what a challenge targets is
    /// marked (DF6).
    SetDefeated {
        at: String,
        /// For a line: the nodes it runs from and to.
        line: Option<(String, String)>,
        defeated: bool,
    },
    /// Set the declaration of the relationship `relationship`, a line's,
    /// back to `asserted` (W89, #940): not one declared `defeated` (DF8)
    /// or `asCited`.
    ClearDeclaration { relationship: String },
    /// Tag each text of the case that has no language with `language`, a
    /// BCP 47 language tag, as the person says the case's texts with none
    /// are written in it (W92, #1195): each name, statement, description,
    /// evidence location, ball label, pattern topic and participant text
    /// that reads as something and has no `lang` (or an empty one) is given
    /// it, one undo step. A text already tagged is never changed (LG1), nor
    /// an identifier, a version, a term's text or a text inside a
    /// pattern's copy; a text that holds a value in `language` already, or
    /// several with none, is left as it is. English, the case's second
    /// language, or, while its texts hold none, any language, which then
    /// becomes its second (LG4); a third is refused (AF-EDIT-129). A tag
    /// that is not well-formed is refused (AF-EDIT-128). Only with the person's
    /// choice of language: the file cannot say what its texts are in (LG8).
    TagUntagged { language: String },
    /// Add an assurance claim point of `kind` to the line from `from` to
    /// `to` of `relationship`; a confidence argument's package is named
    /// `packageName`.
    AddAcp {
        relationship: String,
        from: String,
        to: String,
        kind: AcpKind,
        package_name: String,
    },
    /// Name the goal `claim`, the top goal of another argument package, as
    /// an assurance claim point of the line from `from` to `to` of
    /// `relationship`.
    LinkAcp {
        relationship: String,
        from: String,
        to: String,
        claim: String,
    },
    /// Remove the assurance claim point that `relationship` carries for the
    /// Claim `claim`, with its confidence argument when `withArgument`.
    RemoveAcp {
        relationship: String,
        claim: String,
        with_argument: bool,
    },
    /// Remove the line from `from` to `to` of `relationship`, the nodes at
    /// its ends staying (W37).
    RemoveLine {
        relationship: String,
        from: String,
        to: String,
    },
    /// Renumber the nodes `elements`, which share one identifier: the first
    /// keeps it (W38).
    Renumber { elements: Vec<String> },
    /// Make the Strategy `element` the reasoning of the one relationship
    /// above it (W39).
    FoldStrategy { element: String },
    /// Add a choice below the Goal `element`, over its support lines, which
    /// become its alternatives (W83; pattern plan PT10, G5): GSN's solid
    /// diamond, carried as an `ArgumentReasoning` tagged
    /// `assuranceForge.gsn.role` = `Choice`. Only in a pattern file
    /// (AF-EDIT-069). Its label "m of n" is `setText` of its statement
    /// (W84), which writes `upperBound` = m.
    AddChoice { element: String },
    /// Remove the choice `element`: its alternatives stay, supporting the
    /// Goal directly (W85). In a case too.
    RemoveChoice { element: String },
    /// Add a term written `text`, named `name`, to the terminology package
    /// `package`, or to the file's one; a package made for it is named
    /// `newPackageName` (W40).
    AddTerm {
        package: Option<String>,
        new_package_name: String,
        name: String,
        text: String,
    },
    /// Set the name, text, definition or source of the term `element` (W41).
    SetTermText {
        element: String,
        field: TermField,
        /// What `field` is set to. A name, a text or a source is held
        /// without the space around it, and a source is removed when empty;
        /// a definition is set in `language`. Among the refusals: an empty
        /// text (AF-TERM-001), a text another term is written as
        /// (AF-TERM-002), a source for an `Expression` (AF-TERM-004), and a
        /// name or definition held as an `ExpressionLangString`
        /// (AF-TERM-010).
        text: String,
        /// The language a name or a definition is written in: English or
        /// the case's second language, as `setText`'s (AF-EDIT-127). The
        /// definition's value in it is set (in English, a value with no
        /// language read as English, #1307), or a new one added beside the
        /// others (W17, LG1); the name takes it (LG6). A text and a source
        /// are in no language.
        language: String,
    },
    /// Set the categories of the term `element` (W41).
    SetTermCategories {
        element: String,
        /// The SACM ids of its categories, in order, in place of those it
        /// has; an id given twice is kept once. An id it names already is
        /// kept as it is; any other must be a category (AF-TERM-006).
        categories: Vec<String>,
    },
    /// Remove the term `element` (W43).
    RemoveTerm { element: String },
    /// Add a category named `name`, placed as a term is (W42).
    AddCategory {
        /// The SACM id of the terminology package to add it to; when null,
        /// the file's one, refused when it has several (AF-TERM-008), or a
        /// new one when it has none.
        package: Option<String>,
        /// The name of the terminology package made for it when the file
        /// has none.
        new_package_name: String,
        name: String,
    },
    /// Rename the category `element` (W42).
    SetCategoryName {
        element: String,
        /// The new name, held without the space around it. Among the
        /// refusals: an empty name (AF-TERM-011), one another category of
        /// its package has (AF-TERM-003), and a name held as an
        /// `ExpressionLangString` (AF-TERM-010).
        name: String,
        /// The language the name is written in (LG6): English, the case's
        /// second language, or the one the name has (empty for a name with
        /// none); any other is refused (AF-EDIT-127). The name takes it.
        /// Absent, the name keeps the language it has (W16).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[schemars(with = "String")]
        language: Option<String>,
    },
    /// Remove the category `element` (W43).
    RemoveCategory { element: String },
    /// Set the location of the evidence `evidence`, in the `Resource`
    /// `resource` it cites, or in a new one (W45, W46).
    SetEvidenceLocation {
        evidence: String,
        resource: Option<String>,
        /// The name of the `ArtifactPackage` made when the file has none.
        new_package_name: String,
        /// The location, such as a file's path or a web address, held
        /// without the space around it. Empty clears the value in
        /// `language`, never one in another language (W46).
        text: String,
        /// The language the location is written in: English or the case's
        /// second language, as `setText`'s (AF-EDIT-127). Its value in it
        /// is set (in English, a value with no language read as English,
        /// #1307), or a new one added beside the others (W17, LG1).
        language: String,
    },
    /// Remove the `Resource` `resource`, which nothing cites, with what it
    /// holds (W52).
    RemoveResource { resource: String },
    /// Remove the `Artifact` `artifact`, which nothing cites, with what it
    /// holds (W103, #1380).
    RemoveArtifact { artifact: String },
    /// Set the name, the version or the date of the `Artifact` `artifact`
    /// the evidence `evidence` cites, or of the only one it cites, or of a
    /// new one when it cites none, which then holds that alone; an empty
    /// text clears it, and never removes the `Artifact` (W53). The name
    /// says which document is cited ("Brake test report"), and is never
    /// the Solution's own name copied.
    SetEvidenceArtifact {
        evidence: String,
        artifact: Option<String>,
        /// The name of the `ArtifactPackage` made when the file has none.
        new_package_name: String,
        field: registers::ArtifactField,
        /// As typed, without the space around it: a date has no form
        /// (`2026-12-03` is usual).
        text: String,
        /// For the name: the language it is written in (LG6), English, the
        /// case's second language, or the one a name with text has; any
        /// other is refused (AF-EDIT-127). The name takes it. Absent, a name
        /// that has text keeps the language it has (W16). A name written
        /// where there was none, a new Artifact's or one with no text, is
        /// refused without a language or with an empty one (AF-EVID-010):
        /// give the language it is written in. Not used for a version or a
        /// date.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[schemars(with = "String")]
        language: Option<String>,
    },
    /// The evidence `evidence` cites the `Artifact` or `Resource`
    /// `element`, which the file holds already, after what it cites already
    /// (W101): a report another Solution cites, or one nothing cites now.
    /// Nothing about the element changes, and a later change of its name,
    /// version, date or location changes it for every piece of evidence
    /// citing it (EV8). Refused for what is no Solution or is an away one
    /// (AF-EVID-001), for what is no `Artifact` or `Resource` of the file
    /// (AF-EVID-011), and for one the evidence cites already (AF-EVID-012).
    CiteEvidence { evidence: String, element: String },
    /// The evidence `evidence` stops citing the `Artifact` or `Resource`
    /// `element` (W104): only its reference to it goes, never the element,
    /// which stays in the file as it is, still cited by every other piece of
    /// evidence citing it. One nothing in the file cites any more is then a
    /// problem (AF-REG-003, AF-REG-005) whose repair removes it. Refused for
    /// what is no Solution or is an away one (AF-EVID-001), for an element it
    /// does not cite directly (AF-EVID-017), for one that is no `Artifact` or
    /// `Resource` of the file, such as a `Technique` it cites (AF-EVID-018),
    /// and inside a pattern's copy (AF-EDIT-103).
    StopCiting { evidence: String, element: String },
    /// Say what a report examined, at which version (W106): the `Artifact`
    /// `artifact`, a report a Solution cites, covers the input with the key
    /// `key` (a component, a requirement, a set of conditions) at `version`,
    /// in place of any other version of it; with no `version` it stops
    /// covering it. For this report alone. Refused for what is no `Artifact`
    /// of the case or is itself the input (AF-EVID-019), without a key
    /// (AF-EVID-020), for a key the case has no input for and no name
    /// (AF-EVID-021) or no language (AF-EVID-010), for another name than the
    /// one it has for the key (AF-EVID-022), and when the file records the dependency
    /// for other reports too (AF-EVID-023).
    SetCovers {
        artifact: String,
        /// What a file of changes names the input by, such as
        /// `brake-control-unit`: the one the case has for it, else a new one.
        key: String,
        /// The name of an input the case has not yet ("Brake control unit");
        /// left out for one it has, which keeps its name. Creates nothing a
        /// later command names: an input is named by its key.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[schemars(with = "String")]
        name: Option<String>,
        /// The language that name is written in (LG6): English or the case's
        /// second language. Left out without a name.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[schemars(with = "String")]
        language: Option<String>,
        /// The version of the input the report examined, as the report says
        /// it; left out to stop covering the input.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[schemars(with = "String")]
        version: Option<String>,
    },
    /// Add an empty argument package named `name` beside the argument
    /// package `beside`, or where W57 puts one when it is null.
    AddModule {
        beside: Option<String>,
        name: String,
    },
    /// Add an empty argument package named `name` inside the argument
    /// package `inside`, which then holds modules: a module of modules,
    /// which holds no node (W57 as MX21 a extends it). Refused inside a
    /// package that holds an argument.
    AddModuleInside { inside: String, name: String },
    /// Rename the argument package or contract module `element` (W58,
    /// W73).
    RenameModule {
        element: String,
        /// The new name, held without the space around it. Among the
        /// refusals: an empty name (AF-EDIT-058), one another module (an
        /// argument package or an interface) or contract module of the case
        /// has as its name or id (AF-EDIT-059), and a name held as an
        /// `ExpressionLangString` (AF-EDIT-014).
        name: String,
    },
    /// Set the name of the case itself, the `AssuranceCasePackage`
    /// `element` at the top of the file, which its exports are titled by,
    /// the first one's where the file holds several (W93). `case_overview` gives its id among the packages. A pattern's
    /// name is `setPatternText`'s, and a module's `renameModule`'s
    /// (AF-EDIT-130).
    SetCaseName {
        element: String,
        /// The new name, held without the space around it. Among the
        /// refusals: an empty name (AF-EDIT-131), and a name held as an
        /// `ExpressionLangString` (AF-EDIT-014).
        name: String,
        /// The language the name is written in (LG6): English, the case's
        /// second language, or the one the name has (empty for a name with
        /// none); any other is refused (AF-EDIT-127). The name takes it.
        /// Absent, the name keeps the language it has (W16).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[schemars(with = "String")]
        language: Option<String>,
    },
    /// Set the description of the module, contract module or case
    /// `element` in `language` (W102, #1358), as `setText` writes a
    /// statement: the text in that language written, or added beside the
    /// others, every other language kept; with no description, one is
    /// made. An empty text removes that language's text, and the
    /// description with its last. `case_overview` gives the packages' ids.
    /// The diagram draws a module's and a contract module's on its symbol
    /// in the architecture view, and the case's nowhere; the user sees each
    /// in Element Properties with nothing selected. An interface, a
    /// pattern's copy and a pattern file's packages are refused
    /// (AF-EDIT-139): a pattern's description is `setPatternText`'s.
    SetPackageDescription {
        element: String,
        /// The description's text in `language`, as the user writes it; an
        /// empty one removes that language's text.
        text: String,
        /// The language the text is written in: English or the case's
        /// second language, as `setText`'s (AF-EDIT-127).
        language: String,
    },
    /// Remove the argument package or contract module `element`, which
    /// holds nothing and which nothing refers to or into (W59, W73).
    RemoveModule { element: String },
    /// Remove the pattern package `element`, the copy of a pattern a use
    /// made, whole: refused while an element of the case names one of its
    /// elements by `abstractForm` (W82; pattern templates plan, TP14, T5),
    /// but a Goal that stands for its uninstantiated top, whose
    /// `abstractForm` is cleared in the same step (#880).
    RemovePattern { element: String },
    /// Add an away goal, solution, context, assumption or justification of
    /// `kind` under the node `parent`, citing the element `cites` of
    /// another module (W60 to W62, W66); or, with a contract module's id as
    /// `parent`, its top away goal on its canvas (W72): a goal joined by support, or as
    /// context when `asContext`; a solution always as evidence; a context,
    /// an assumption or a justification always as context. `asContext` is
    /// read for a goal alone, and any other kind is recorded with it
    /// false.
    AddAway {
        parent: String,
        kind: ElementKind,
        cites: String,
        as_context: bool,
    },
    /// Add a module reference under the node `parent`, naming the argument
    /// package `module` (W68): in support of a Goal, by evidence, or as
    /// context of a Goal or a Strategy when `asContext`.
    AddModuleReference {
        parent: String,
        module: String,
        as_context: bool,
    },
    /// Make a contract module named `name` relating the argument packages
    /// `participants`, two or more, each through its one interface (W71;
    /// contracts plan CA2, CA3, CA8). It is renamed and removed as a module
    /// is (`renameModule`, `removeModule`, W73), and its away elements are
    /// added by `addAway` with its id as the parent: its top away goal on
    /// its canvas, the rest under an away goal (W72).
    AddContractModule {
        name: String,
        participants: Vec<String>,
    },
    /// Replace the document by one kept in a recovery copy (plan decision
    /// R5).
    Restore,
    /// Rewrite each `href` whose document part is a `from` to name the same
    /// file by its `to`: the case saved to another folder (module files plan
    /// SF8). Made by the save alone, never from a record.
    Relink { documents: Vec<Relinked> },
    /// Replace the document by the one the review proposal `proposal`
    /// leaves (PP5).
    Accept { proposal: String },
    /// Take back the change that made `revision`.
    Undo { revision: u32 },
    /// Make again the change that made `revision`, which was taken back.
    Redo { revision: u32 },
}

impl Command {
    /// The command with each element id it names replaced by the one `ids`
    /// gives for it, if any. Only ids are replaced: texts, names and kinds
    /// stay as they are (PP7).
    #[must_use]
    pub fn with_ids(&self, ids: &HashMap<String, String>) -> Self {
        let mut command = self.clone();
        for id in command.ids_mut() {
            if let Some(new) = ids.get(id.as_str()) {
                id.clone_from(new);
            }
        }
        command
    }

    /// The element ids the command names, in the order of its fields.
    pub fn ids(&self) -> Vec<String> {
        self.clone()
            .ids_mut()
            .into_iter()
            .map(|id| id.clone())
            .collect()
    }

    /// The node whose own identifier, name, statement or further
    /// descriptions the command writes, which W62 refuses for an away
    /// element (AF-EDIT-067): `setText` of those fields, the statement's
    /// language and text, and the further descriptions' commands. `None`
    /// for any other command, a ball's label and a participant text among
    /// them (#1366).
    pub fn own_text_of(&self) -> Option<&str> {
        match self {
            Command::SetText { element, field, .. } => matches!(
                field,
                TextField::Identifier | TextField::Name | TextField::Statement
            )
            .then_some(element.as_str()),
            Command::SetStatementLanguage { element, .. }
            | Command::RemoveStatementText { element, .. }
            | Command::AddDescription { element, .. }
            | Command::SetDescriptionText { element, .. }
            | Command::RemoveDescription { element, .. } => Some(element),
            _ => None,
        }
    }

    /// Whether the command names the element `id`.
    pub fn names(&self, id: &str) -> bool {
        self.ids().iter().any(|named| named == id)
    }

    /// The language the command writes a text in (LG7 of
    /// `docs/roadmap/languages.md`): `setText`'s but for an identifier,
    /// `setPatternText`'s but for the identifier and the version,
    /// `setTermText`'s for a name or a definition, `setEvidenceLocation`'s,
    /// and `setCategoryName`'s and `setCaseName`'s when they name one. `None` for a command that
    /// writes in no language, or reads in one (`usePattern`,
    /// `instantiate`).
    pub fn written_language_mut(&mut self) -> Option<&mut String> {
        match self {
            Command::SetText {
                field, language, ..
            } if *field != TextField::Identifier => Some(language),
            Command::SetPatternText {
                topic, language, ..
            } if !matches!(topic, PatternTopic::Identifier | PatternTopic::Version) => {
                Some(language)
            }
            Command::SetTermText {
                field: TermField::Name | TermField::Definition,
                language,
                ..
            } => Some(language),
            Command::SetEvidenceLocation { language, .. } => Some(language),
            // A further description's text (#1364), as a statement's.
            Command::AddDescription { language, .. }
            | Command::SetDescriptionText { language, .. }
            // A package's description (W102), as a statement.
            | Command::SetPackageDescription { language, .. } => Some(language),
            Command::SetEvidenceArtifact {
                field: registers::ArtifactField::Name,
                language: Some(language),
                ..
            }
            | Command::SetCovers {
                language: Some(language),
                ..
            } => Some(language),
            // The language a text is said to be in (#1307): one of the two.
            Command::SetStatementLanguage { to, .. } => Some(to),
            Command::SetCategoryName {
                language: Some(language),
                ..
            }
            | Command::SetCaseName {
                language: Some(language),
                ..
            } => Some(language),
            _ => None,
        }
    }

    /// For a command that writes a name (LG6): the `lang` the name has now
    /// in `document`, `None` inside when it has none. `None` for any other
    /// command.
    pub fn held_name_language(&self, document: &Document) -> Option<Option<String>> {
        let element = match self {
            Command::SetText {
                element,
                field: TextField::Name,
                ..
            }
            | Command::SetTermText {
                element,
                field: TermField::Name,
                ..
            }
            | Command::SetCategoryName { element, .. }
            | Command::SetCaseName { element, .. } => document.get(element),
            // The pattern's name is its first root's (W77).
            Command::SetPatternText {
                topic: PatternTopic::Name,
                ..
            } => document.roots().next(),
            // The Artifact's the name is set in: none for a new one.
            Command::SetEvidenceArtifact {
                evidence,
                artifact,
                field: registers::ArtifactField::Name,
                ..
            } => registers::artifact_set(document, evidence, artifact.as_deref()),
            _ => return None,
        };
        Some(element.and_then(|element| element.name()?.lang().map(str::to_owned)))
    }

    /// LG7: the language the command writes a text in, as the case writes
    /// it (`ja` for `ja-JP` in a case that holds `ja`): one of `two`, or
    /// for a name the one it has (LG6). `Ok(None)` for a command that
    /// writes in no language; `Err` with the language asked when it is
    /// none of these (AF-EDIT-127).
    pub fn edit_language(
        &self,
        document: &Document,
        two: &af_terms::text::EditLanguages,
    ) -> Result<Option<String>, String> {
        let held = self.held_name_language(document);
        let Some(asked) = self.clone().written_language_mut().cloned() else {
            return Ok(None);
        };
        let written = match held {
            Some(held) => two.name_written_in(held.as_deref(), &asked),
            None => two.written_in(&asked).map(str::to_owned),
        };
        written.map(Some).ok_or(asked)
    }

    /// Every field of the command that holds an element id: not its texts,
    /// names, languages or kinds.
    fn ids_mut(&mut self) -> Vec<&mut String> {
        match self {
            Command::Add {
                parent, package, ..
            } => parent.iter_mut().chain(package).collect(),
            Command::SetText { element, .. }
            | Command::SetStatementLanguage { element, .. }
            | Command::RemoveStatementText { element, .. }
            | Command::AddDescription { element, .. }
            | Command::SetDescriptionText { element, .. }
            | Command::RemoveDescription { element, .. }
            | Command::ClearAwayText { element }
            | Command::Remove { element }
            | Command::SetUndeveloped { element, .. }
            | Command::SetUninstantiated { element, .. }
            | Command::SetPublic { element, .. }
            | Command::SetSupportedByContract { element, .. }
            | Command::FoldStrategy { element }
            | Command::AddChoice { element }
            | Command::RemoveChoice { element }
            | Command::ClearDeclaration {
                relationship: element,
            }
            | Command::SetTermText { element, .. }
            | Command::RemoveTerm { element }
            | Command::SetCategoryName { element, .. }
            | Command::RemoveCategory { element }
            | Command::RemoveResource { resource: element }
            | Command::RemoveArtifact { artifact: element }
            | Command::RenameModule { element, .. }
            | Command::SetCaseName { element, .. }
            | Command::SetPackageDescription { element, .. }
            | Command::RemoveModule { element }
            | Command::RemovePattern { element } => vec![element],
            // Its answers name the case's own elements, the branch's
            // balls, choices and alternatives (T10), unlike a use's, which
            // name the pattern's.
            Command::Instantiate {
                element,
                balls,
                choices,
                ..
            } => std::iter::once(element)
                .chain(balls.iter_mut().map(|ball| match ball {
                    PatternBall::Many { element, .. } | PatternBall::Optional { element, .. } => {
                        element
                    }
                }))
                .chain(choices.iter_mut().flat_map(|choice| {
                    std::iter::once(&mut choice.element).chain(&mut choice.chosen)
                }))
                .collect(),
            // A qualified `file#id` names an element of a linked file
            // (SF4), not one of this file: an id holds no `#` (NCName).
            Command::AddAway { parent, cites, .. } => {
                if cites.contains('#') {
                    vec![parent]
                } else {
                    vec![parent, cites]
                }
            }
            Command::AddModuleReference { parent, module, .. } => vec![parent, module],
            Command::AddModule { beside, .. } => beside.iter_mut().collect(),
            Command::AddModuleInside { inside, .. } => vec![inside],
            Command::AddContractModule { participants, .. } => participants.iter_mut().collect(),
            Command::Move { element, to } => std::iter::once(element).chain(to).collect(),
            Command::MoveToModule { element, module } => vec![element, module],
            Command::Connect { element, to, .. } => vec![element, to],
            Command::ConnectChild { parent, child, .. } => vec![parent, child],
            Command::MoveToLine {
                element,
                relationship,
                from,
                to,
            } => vec![element, relationship, from, to],
            Command::RepairJoin {
                element,
                relationship,
            } => vec![element, relationship],
            Command::AddTermContext { node, term } => vec![node, term],
            Command::Challenge { at, line, .. } | Command::SetDefeated { at, line, .. } => {
                let mut ids = vec![at];
                if let Some((from, to)) = line {
                    ids.push(from);
                    ids.push(to);
                }
                ids
            }
            Command::AddAcp {
                relationship,
                from,
                to,
                ..
            }
            | Command::RemoveLine {
                relationship,
                from,
                to,
            }
            | Command::SetMultiplicity {
                relationship,
                from,
                to,
                ..
            } => vec![relationship, from, to],
            Command::LinkAcp {
                relationship,
                from,
                to,
                claim,
            } => vec![relationship, from, to, claim],
            Command::RemoveAcp {
                relationship,
                claim,
                ..
            } => vec![relationship, claim],
            Command::Renumber { elements } => elements.iter_mut().collect(),
            Command::AddTerm { package, .. } | Command::AddCategory { package, .. } => {
                package.iter_mut().collect()
            }
            Command::SetTermCategories {
                element,
                categories,
            } => std::iter::once(element).chain(categories).collect(),
            Command::SetEvidenceLocation {
                evidence, resource, ..
            } => std::iter::once(evidence).chain(resource).collect(),
            Command::SetEvidenceArtifact {
                evidence, artifact, ..
            } => std::iter::once(evidence).chain(artifact).collect(),
            Command::CiteEvidence { evidence, element }
            | Command::StopCiting { evidence, element } => vec![evidence, element],
            Command::SetCovers { artifact, .. } => vec![artifact],
            Command::UsePattern {
                goal,
                package,
                copy,
                ..
            } => goal
                .iter_mut()
                .chain(package.iter_mut())
                .chain(copy.iter_mut())
                .collect(),
            Command::SetPatternText { .. }
            | Command::DeclareParameter { .. }
            | Command::TagUntagged { .. }
            | Command::Restore
            | Command::Relink { .. }
            | Command::Accept { .. }
            | Command::Undo { .. }
            | Command::Redo { .. } => Vec::new(),
        }
    }

    /// Whether the command can be run again from its record: every command
    /// but Undo, Redo, Restore and Accept, which a proposal does not hold
    /// (PP1).
    pub fn runnable(&self) -> bool {
        !matches!(
            self,
            Command::Restore
                | Command::Relink { .. }
                | Command::Accept { .. }
                | Command::Undo { .. }
                | Command::Redo { .. }
        )
    }
}

/// One document part of the case's `href`s rewritten by a save to another
/// folder (SF8): `from` as it was written, `to` naming the same file from
/// the new folder.
#[derive(
    Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize, schemars::JsonSchema,
)]
#[serde(rename_all = "camelCase")]
pub struct Relinked {
    /// The document part of an `href`, the file's path before `#`, as the
    /// case wrote it.
    pub from: String,
    /// The same file's path from the folder the case is saved to.
    pub to: String,
}

/// One command of a list made again: the command, and the ids it created
/// that a later command may name, its record's [`ChangeRecord::given`].
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Step {
    pub command: Command,
    pub created: Vec<String>,
}

/// Why a command was not run again from its record.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RunError {
    /// The rules refused it, with their code, as they would the interface.
    Refused(&'static str),
    /// libSACM refused an operation the rules made.
    Edit(String),
    /// Undo, Redo, Restore and Accept are not run from a record.
    NotRunnable,
}

/// Why a list of commands was not made again ([`Session::replayed`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Replayed {
    /// The place of the command in the list, from 0.
    pub index: usize,
    /// Why it was not run, or `None` when it ran but created a different
    /// number of elements than its record says.
    pub error: Option<RunError>,
}

/// What [`Session::challenge_refuted`] made (CR8): by their SACM ids, the
/// counter goal stating the doubt, the counter goal stating why it does not
/// hold, and the first one's counter relationship, which the second
/// challenges and which is marked defeated.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refuted {
    pub counter_goal: String,
    pub countered_by: String,
    pub relationship: String,
}

/// One accepted command: what it was and what it changed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChangeRecord {
    /// The revision the command made.
    pub revision: u32,
    pub command: Command,
    /// The SACM ids it created, changed and deleted.
    pub created: Vec<String>,
    pub changed: Vec<String>,
    pub deleted: Vec<String>,
    /// What it gives a later command of a list to name, a [`Step`]'s
    /// `created`: the ids it created, in libSACM's order, but a placeholder
    /// that holds a Strategy's place for its first Goal (W2), which the view
    /// does not draw (R16), and its tag; and first, a placeholder that became
    /// a node (W3). So an Add Strategy gives its placeholder to the Add Goal
    /// that takes it, and a Goal added under a Strategy gives its Claim
    /// either way (issue #669). A use of a pattern gives none of what the
    /// copy holds, and last the copy, the pattern package it made or took
    /// (TP14; #881).
    pub given: Vec<String>,
    pub origin: Origin,
}

impl ChangeRecord {
    /// The ids of this record that the ids `step` gives stand for, in
    /// order: [`ChangeRecord::given`], or for a step recorded before a
    /// placeholder was given by the Goal that takes it, the ids it created,
    /// which it then gave. `None` when neither is as many.
    pub fn pairing(&self, step: &[String]) -> Option<&[String]> {
        if self.given.len() == step.len() {
            Some(&self.given)
        } else if self.created.len() == step.len() {
            Some(&self.created)
        } else {
            None
        }
    }

    /// Whether `step`, the ids a use of a pattern gave when it was
    /// recorded, cannot be paired with this record of it made again in
    /// `document` (#881): its last id, which stands for the copy as this
    /// record's last does, names in `document` what is no pattern package.
    /// A use recorded before it gave its copy, which made one element more
    /// then than now (a statement its Goal has since), is as many, and
    /// would pair each id with the next one's element.
    pub fn misses_copy(&self, document: &Document, step: &[String]) -> bool {
        matches!(self.command, Command::UsePattern { .. })
            && step.last().is_some_and(|last| {
                document.get(last).is_some()
                    && af_terms::scope::pattern_package_id(document, last).as_deref()
                        != Some(last.as_str())
            })
    }
}

/// A command that can be undone: the document before it, and its record.
struct Undoable {
    before: Document,
    record: ChangeRecord,
}

/// The open document, its revision and its history.
pub struct Session {
    document: Document,
    revision: u32,
    undo: Vec<Undoable>,
    redo: Vec<Undoable>,
    records: Vec<ChangeRecord>,
    /// The state of the document before the oldest command undo can take
    /// back: the revision of the command that made it.
    base: u32,
    /// The revision it was opened at: every state of this opening is at or
    /// after it.
    opened: u32,
    /// The state last saved, or `None` when none is known to be on disk.
    saved: Option<u32>,
    /// How many commands undo can take back: [`HISTORY`], or every one for
    /// a proposal's session.
    limit: Option<usize>,
    /// The ids no command of this session may generate
    /// ([`Session::reserve_ids`]): every document it holds reserves them.
    reserved: BTreeSet<String>,
}

impl Session {
    /// A session over `document`, which is at `revision` and is what its
    /// file holds: it starts saved. The next change makes `revision + 1`.
    pub fn new(document: Document, revision: u32) -> Self {
        Self {
            document,
            revision,
            undo: Vec::new(),
            redo: Vec::new(),
            records: Vec::new(),
            base: revision,
            opened: revision,
            saved: Some(revision),
            limit: Some(HISTORY),
            reserved: BTreeSet::new(),
        }
    }

    /// A session over `document` at `revision` whose history keeps every
    /// command: a review proposal's, which is its commands (PP3).
    pub fn unbounded(document: Document, revision: u32) -> Self {
        Self {
            limit: None,
            ..Self::new(document, revision)
        }
    }

    /// Moves the revision forward to `revision`, if it is behind it: one
    /// revision counter runs over the case and the proposal open beside it
    /// (PP3), so the next change makes `revision + 1`.
    pub fn advance(&mut self, revision: u32) {
        self.revision = self.revision.max(revision);
    }

    /// The commands undo can take back, oldest first, with the ids each
    /// created: for a proposal's session, the proposal (PP1).
    pub fn steps(&self) -> Vec<Step> {
        self.undo
            .iter()
            .map(|step| Step {
                command: step.record.command.clone(),
                created: step.record.given.clone(),
            })
            .collect()
    }

    /// Runs `command` again from its record, on the document as it is now,
    /// with the view made for `language`. `None` when it changed nothing (a
    /// text set to what it was): nothing is recorded.
    ///
    /// # Errors
    ///
    /// What the command's own rules refuse, as they would the interface's
    /// call; and Undo, Redo, Restore and Accept, which are not run from a
    /// record. The document and the revision are then unchanged.
    pub fn run(
        &mut self,
        command: &Command,
        language: &str,
    ) -> Result<Option<ChangeRecord>, RunError> {
        fn gsn<T>(result: Result<T, AddError>) -> Result<T, RunError> {
            result.map_err(|error| match error {
                AddError::Refused(refusal) => RunError::Refused(refusal.code()),
                AddError::Edit(error) => RunError::Edit(error.to_string()),
            })
        }
        fn location(error: LocationError) -> RunError {
            match error {
                LocationError::Refused(refusal) => RunError::Refused(refusal.code()),
                LocationError::Edit(error) => RunError::Edit(error.to_string()),
            }
        }
        fn term<T>(result: Result<T, TermError>) -> Result<T, RunError> {
            result.map_err(|error| match error {
                TermError::Refused(refusal) => RunError::Refused(refusal.code()),
                TermError::Edit(error) => RunError::Edit(error.to_string()),
            })
        }
        let view = gsn_view::view(&self.document, language);
        fn node(id: &Option<String>) -> Target<'_> {
            match id {
                Some(id) => Target::Node(id.as_str()),
                None => Target::Canvas,
            }
        }
        let record = match command {
            Command::Add {
                parent,
                kind,
                package,
            } => Some(gsn(self.add_in(&view, node(parent), *kind, package.as_deref()))?.1),
            Command::SetText {
                element,
                field,
                text,
                language,
            } => gsn(self.set_text(&view, element, *field, text, language))?,
            Command::SetStatementLanguage {
                element,
                from,
                to,
                when_held,
            } => gsn(self.set_statement_language(&view, element, from, to, *when_held))?,
            Command::RemoveStatementText { element, language } => {
                gsn(self.remove_statement_text(&view, element, language))?
            }
            Command::AddDescription {
                element,
                text,
                language,
            } => gsn(self.add_description(&view, element, text, language))?,
            Command::SetDescriptionText {
                element,
                index,
                text,
                language,
            } => gsn(self.set_description_text(&view, element, *index, text, language))?,
            Command::RemoveDescription { element, index } => {
                gsn(self.remove_description(&view, element, *index))?
            }
            // Made again with no linked file read: an away element citing
            // into one is taken as the one the proposal was made on (R21).
            Command::ClearAwayText { element } => {
                gsn(self.cleared_away_text(&view, element, true))?
            }
            Command::SetPatternText {
                topic,
                text,
                language,
            } => gsn(self.set_pattern_text(*topic, text, language))?,
            Command::DeclareParameter {
                token,
                definition,
                new_package_name,
            } => Some(gsn(self.declare_parameter(token, definition, new_package_name))?.1),
            Command::UsePattern {
                pattern,
                copy,
                goal,
                package,
                values,
                balls,
                choices,
                take_statement,
                language: read_in,
            } => Some(
                gsn(self.use_pattern(
                    &view,
                    pattern,
                    copy.as_deref(),
                    goal.as_deref(),
                    package.as_deref(),
                    values,
                    balls,
                    choices,
                    *take_statement,
                    read_in,
                    language,
                ))?
                .1,
            ),
            Command::Instantiate {
                element,
                values,
                balls,
                choices,
                language: read_in,
            } => Some(gsn(self.instantiate(&view, element, values, balls, choices, read_in))?.1),
            Command::Remove { element } => Some(gsn(self.remove(&view, element))?.1),
            Command::Move { element, to } => Some(gsn(self.move_node(&view, element, node(to)))?.1),
            Command::MoveToModule { element, module } => {
                Some(gsn(self.move_to_module(&view, element, module))?.1)
            }
            Command::Connect {
                element,
                to,
                as_context,
            } => Some(gsn(self.connect_node_as(&view, element, to, *as_context))?.1),
            Command::ConnectChild {
                parent,
                child,
                as_context,
            } => Some(gsn(self.connect_child(&view, parent, child, *as_context))?.1),
            Command::MoveToLine {
                element,
                relationship,
                from,
                to,
            } => Some(gsn(self.move_to_line(&view, element, relationship, from, to))?.1),
            Command::SetUndeveloped {
                element,
                undeveloped,
            } => gsn(self.set_undeveloped(&view, element, *undeveloped))?,
            Command::SetUninstantiated {
                element,
                uninstantiated,
            } => gsn(self.set_uninstantiated(&view, element, *uninstantiated))?,
            Command::SetPublic { element, public } => {
                gsn(self.set_public(&view, element, *public))?
            }
            Command::SetSupportedByContract {
                element,
                supported_by_contract,
            } => gsn(self.set_supported_by_contract(&view, element, *supported_by_contract))?,
            Command::SetMultiplicity {
                relationship,
                from,
                to,
                multiplicity,
            } => {
                let line = Line {
                    relationship,
                    from,
                    to,
                };
                gsn(self.set_multiplicity(&view, line, *multiplicity))?
            }
            Command::RepairJoin {
                element,
                relationship,
            } => Some(gsn(self.repair_join(&view, element, relationship))?.1),
            Command::AddTermContext { node, term } => {
                Some(gsn(self.add_term_context(&view, node, term))?.1)
            }
            Command::Challenge { at, line, kind } => {
                let at = match line {
                    Some((from, to)) => Challenged::Line {
                        relationship: at,
                        from,
                        to,
                    },
                    None => Challenged::Node(at),
                };
                Some(gsn(self.challenge(&view, at, *kind))?.1)
            }
            Command::SetDefeated { at, line, defeated } => {
                let at = match line {
                    Some((from, to)) => Challenged::Line {
                        relationship: at,
                        from,
                        to,
                    },
                    None => Challenged::Node(at),
                };
                gsn(self.set_defeated(&view, at, *defeated))?
            }
            Command::AddAcp {
                relationship,
                from,
                to,
                kind,
                package_name,
            } => {
                let line = Line {
                    relationship,
                    from,
                    to,
                };
                Some(gsn(self.add_acp(&view, line, *kind, package_name))?.1)
            }
            Command::LinkAcp {
                relationship,
                from,
                to,
                claim,
            } => {
                let line = Line {
                    relationship,
                    from,
                    to,
                };
                Some(gsn(self.link_acp(&view, line, claim))?)
            }
            Command::RemoveAcp {
                relationship,
                claim,
                with_argument,
            } => Some(gsn(self.remove_acp(
                &view,
                relationship,
                claim,
                *with_argument,
            ))?),
            Command::RemoveLine {
                relationship,
                from,
                to,
            } => {
                let line = Line {
                    relationship,
                    from,
                    to,
                };
                Some(gsn(self.remove_line(&view, line))?)
            }
            Command::Renumber { elements } => Some(gsn(self.renumber(&view, elements))?),
            Command::FoldStrategy { element } => Some(gsn(self.fold_strategy(&view, element))?),
            Command::AddChoice { element } => Some(gsn(self.add_choice(&view, element))?.1),
            Command::RemoveChoice { element } => Some(gsn(self.remove_choice(&view, element))?),
            Command::ClearDeclaration { relationship } => {
                gsn(self.clear_declaration(&view, relationship))?
            }
            // W92: English or the second language, which a file that holds
            // several takes from the interface's (LG4), so that no text
            // becomes read only (#1219): as a proposal is filed, previewed
            // and accepted alike.
            Command::TagUntagged { language: asked } => {
                if af_terms::text::is_well_formed_tag(asked)
                    && af_terms::text::EditLanguages::of(&self.document, language)
                        .is_third(&self.document, asked)
                {
                    return Err(RunError::Refused(commands::Refusal::LanguageThird.code()));
                }
                gsn(self.tag_untagged(asked))?
            }
            Command::AddTerm {
                package,
                new_package_name,
                name,
                text,
            } => {
                let place = Place {
                    package: package.as_deref(),
                    new_package_name,
                };
                Some(term(self.add_term(place, name, text))?.1)
            }
            Command::SetTermText {
                element,
                field,
                text,
                language,
            } => term(self.set_term_text(element, *field, text, language))?,
            Command::SetTermCategories {
                element,
                categories,
            } => term(self.set_term_categories(element, categories))?,
            Command::RemoveTerm { element } => Some(term(self.remove_term(element))?),
            Command::AddCategory {
                package,
                new_package_name,
                name,
            } => {
                let place = Place {
                    package: package.as_deref(),
                    new_package_name,
                };
                Some(term(self.add_category(place, name))?.1)
            }
            Command::SetCategoryName {
                element,
                name,
                language,
            } => term(self.set_category_name(element, name, language.as_deref()))?,
            Command::RemoveCategory { element } => Some(term(self.remove_category(element))?),
            Command::SetEvidenceLocation {
                evidence,
                resource,
                new_package_name,
                text,
                language,
            } => {
                let place = registers::Place {
                    resource: resource.as_deref(),
                    new_package_name,
                };
                self.set_evidence_location(&view, evidence, place, text, language)
                    .map_err(location)?
            }
            Command::RemoveResource { resource } => {
                Some(self.remove_resource(resource).map_err(location)?)
            }
            Command::RemoveArtifact { artifact } => {
                Some(self.remove_artifact(artifact).map_err(location)?)
            }
            Command::SetEvidenceArtifact {
                evidence,
                artifact,
                new_package_name,
                field,
                text,
                language,
            } => {
                let place = registers::ArtifactPlace {
                    artifact: artifact.as_deref(),
                    new_package_name,
                };
                self.set_evidence_artifact(
                    &view,
                    evidence,
                    place,
                    *field,
                    text,
                    language.as_deref(),
                )
                .map_err(location)?
            }
            Command::CiteEvidence { evidence, element } => Some(
                self.cite_evidence(&view, evidence, element)
                    .map_err(location)?,
            ),
            Command::StopCiting { evidence, element } => Some(
                self.stop_citing(&view, evidence, element)
                    .map_err(location)?,
            ),
            Command::SetCovers {
                artifact,
                key,
                name,
                language,
                version,
            } => self
                .set_covers(Covering {
                    artifact,
                    key,
                    name: name.as_deref(),
                    language: language.as_deref(),
                    version: version.as_deref(),
                })
                .map_err(location)?,
            Command::AddModule { beside, name } => {
                Some(gsn(self.add_module(beside.as_deref(), name))?.1)
            }
            Command::AddModuleInside { inside, name } => {
                Some(gsn(self.add_module_inside(inside, name))?.1)
            }
            Command::RenameModule { element, name } => gsn(self.rename_module(element, name))?,
            Command::SetCaseName {
                element,
                name,
                language,
            } => gsn(self.set_case_name(element, name, language.as_deref()))?,
            Command::SetPackageDescription {
                element,
                text,
                language,
            } => gsn(self.set_package_description(element, text, language))?,
            Command::RemoveModule { element } => Some(gsn(self.remove_module(element))?),
            Command::RemovePattern { element } => Some(gsn(self.remove_pattern(element))?),
            Command::AddContractModule { name, participants } => {
                Some(gsn(self.add_contract_module(name, participants))?.1)
            }
            Command::AddAway {
                parent,
                kind,
                cites,
                as_context,
            } => Some(gsn(self.add_away_recorded(&view, parent, *kind, cites, *as_context))?.1),
            Command::AddModuleReference {
                parent,
                module,
                as_context,
            } => Some(gsn(self.add_module_reference(&view, parent, module, *as_context))?.1),
            Command::Restore
            | Command::Relink { .. }
            | Command::Accept { .. }
            | Command::Undo { .. }
            | Command::Redo { .. } => return Err(RunError::NotRunnable),
        };
        Ok(record)
    }

    /// A session over `document` at `revision`, with every one of `steps`
    /// made again on it in order, and a history that keeps them all: how a
    /// proposal is opened, accepted and made again (PP3, PP7).
    ///
    /// An element a step created may get another id this time, when the
    /// document has used its id since; a later step naming it is given the
    /// new id. Nothing else in a step changes.
    ///
    /// # Errors
    ///
    /// The first step refused, or that created a different number of
    /// elements than its record says while a later step names one of them,
    /// so cannot be told which it means; nothing is given then. A step that
    /// creates otherwise, named by none (a statement set on a node that has
    /// one since), is made as it is.
    pub fn replayed(
        document: Document,
        revision: u32,
        steps: &[Step],
        language: &str,
    ) -> Result<Self, Replayed> {
        Self::replayed_each(document, revision, steps, language).map(|(session, _)| session)
    }

    /// [`Session::replayed`], with what each of `steps` did this time, in
    /// their order: its record, or `None` when it changed nothing. A review
    /// proposal made again after the case changed is judged by them (AU2).
    ///
    /// # Errors
    ///
    /// As [`Session::replayed`].
    pub fn replayed_each(
        document: Document,
        revision: u32,
        steps: &[Step],
        language: &str,
    ) -> Result<(Self, Vec<Option<ChangeRecord>>), Replayed> {
        Self::replayed_given(document, revision, steps, language, &HashMap::new())
    }

    /// [`Session::replayed_each`] with `given`, ids an earlier list created
    /// that now stand for others: a review proposal built on another names
    /// what that one created, by the ids it had when this one was made
    /// (AU4). Each id of `steps`, as written, is looked up once: an id of
    /// the earlier list and one these steps create are never taken for one
    /// another.
    ///
    /// # Errors
    ///
    /// As [`Session::replayed`].
    pub fn replayed_given(
        document: Document,
        revision: u32,
        steps: &[Step],
        language: &str,
        given: &HashMap<String, String>,
    ) -> Result<(Self, Vec<Option<ChangeRecord>>), Replayed> {
        let mut session = Self::unbounded(document, revision);
        let mut ids = given.clone();
        let mut records = Vec::with_capacity(steps.len());
        for (index, step) in steps.iter().enumerate() {
            let command = step.command.with_ids(&ids);
            // LG7, checked again as each step is made: a step kept in a
            // review since, or made before the two languages were, writes
            // in one of the two on the document as it is then, or in the
            // interface language `language`, as the page writes until it
            // offers the two (LG2). The preview and the accept are both
            // made here, so the change accepted is the change shown.
            if let Err(asked) = command.edit_language(
                session.document(),
                &af_terms::text::EditLanguages::of(session.document(), language),
            ) && !af_terms::text::is_same_language(&asked, language)
            {
                return Err(Replayed {
                    index,
                    error: Some(RunError::Refused(af_terms::text::LANGUAGE_NOT_EDITED)),
                });
            }
            let record = session.run(&command, language).map_err(|error| Replayed {
                index,
                error: Some(error),
            })?;
            let created = match &record {
                Some(record) => record
                    .pairing(&step.created)
                    .filter(|_| !record.misses_copy(session.document(), &step.created))
                    .map(<[String]>::to_vec),
                None => step.created.is_empty().then(Vec::new),
            };
            records.push(record);
            let Some(created) = created else {
                let named = steps[index + 1..]
                    .iter()
                    .any(|later| step.created.iter().any(|id| later.command.names(id)));
                if named {
                    return Err(Replayed { index, error: None });
                }
                continue;
            };
            for (was, is) in step.created.iter().zip(created) {
                if *was != is {
                    ids.insert(was.clone(), is);
                }
            }
        }
        Ok((session, records))
    }

    /// Replaces the document by `document`, the one the review proposal
    /// `proposal` leaves, as one command undo takes back (PP5). `None` when
    /// the document is that already: nothing is recorded. The record lists
    /// what libSACM's comparison finds created, changed and deleted.
    pub fn accept(&mut self, document: Document, proposal: &str) -> Option<ChangeRecord> {
        if document == self.document {
            return None;
        }
        let changes = sacm::compare::changes(&self.document, &document);
        let ids = |list: &[sacm::model::ElementId]| {
            list.iter()
                .map(|id| id.as_str().to_owned())
                .collect::<Vec<_>>()
        };
        let (created, changed, deleted) = (
            ids(changes.created_ids()),
            ids(changes.changed_ids()),
            ids(changes.deleted_ids()),
        );
        let before = std::mem::replace(&mut self.document, document);
        self.keep_reserved();
        let record = self.record(
            Command::Accept {
                proposal: proposal.to_owned(),
            },
            created,
            changed,
            deleted,
        );
        Some(self.step(before, record))
    }

    /// The state the document is in: the revision of the command that made
    /// it, or the one it was opened at. Undo and redo return to a state, and
    /// so to its name; a new command makes a new one.
    pub fn state(&self) -> u32 {
        self.undo
            .last()
            .map_or(self.base, |step| step.record.revision)
    }

    /// The revision the session was opened at: a state before it is of
    /// another opening.
    pub fn opened(&self) -> u32 {
        self.opened
    }

    /// The document as it was in `state`, while the history holds it: the
    /// state now, one undo returns to, or one redo returns to. `None` for a
    /// state the history no longer holds, as one more than [`HISTORY`]
    /// commands back or one undone and then replaced by a new command, and
    /// for a revision that was never a state of the document. An agent's
    /// proposal from an earlier state is made against the case now from it
    /// (AU6).
    pub fn document_at(&self, state: u32) -> Option<&Document> {
        if state == self.state() {
            return Some(&self.document);
        }
        // The state before each step undo can take back is that step's
        // `before`: the base before the first, then the state each step
        // made before the next.
        let mut before = self.base;
        for step in &self.undo {
            if before == state {
                return Some(&step.before);
            }
            before = step.record.revision;
        }
        // A step undone keeps the document it made, for redo.
        self.redo
            .iter()
            .find(|step| step.record.revision == state)
            .map(|step| &step.before)
    }

    /// The document as it is now has been saved.
    pub fn mark_saved(&mut self) {
        self.saved = Some(self.state());
    }

    /// The document as it is now is on no disk: a new pattern an agent
    /// proposed, opened once accepted (TP18 b), has changes not saved until
    /// the user saves it.
    pub fn mark_unsaved(&mut self) {
        self.saved = None;
    }

    /// Whether the document has changes that are not saved: it is not in the
    /// state last saved.
    pub fn is_modified(&self) -> bool {
        self.saved != Some(self.state())
    }

    pub fn document(&self) -> &Document {
        &self.document
    }

    pub fn revision(&self) -> u32 {
        self.revision
    }

    /// The state the document was in before its last change, while undo or
    /// redo can still give it back ([`Session::document_at`]): what the
    /// last command or redo changed it from, or for an undo, the state it
    /// took back.
    pub fn state_before_last(&self) -> Option<u32> {
        match self.records.last()?.command {
            Command::Undo { revision } => Some(revision),
            _ => {
                let steps = self.undo.len();
                match steps {
                    0 => None,
                    1 => Some(self.base),
                    _ => Some(self.undo[steps - 2].record.revision),
                }
            }
        }
    }

    /// Every accepted command, oldest first: the change stream.
    pub fn records(&self) -> &[ChangeRecord] {
        &self.records
    }

    /// Adds an element of `kind` at `target`. `view` is the view of the
    /// document as it is now.
    ///
    /// # Errors
    ///
    /// What [`commands::add`] refuses; the document and the revision are then
    /// unchanged.
    pub fn add(
        &mut self,
        view: &View,
        target: Target<'_>,
        kind: ElementKind,
    ) -> Result<(Added, ChangeRecord), AddError> {
        self.add_in(view, target, kind, None)
    }

    /// [`Session::add`], with a top-level Goal going into the argument
    /// package `home`, the one whose diagram is shown (W9).
    ///
    /// # Errors
    ///
    /// As [`Session::add`].
    pub fn add_in(
        &mut self,
        view: &View,
        target: Target<'_>,
        kind: ElementKind,
        home: Option<&str>,
    ) -> Result<(Added, ChangeRecord), AddError> {
        let before = self.document.clone();
        let added = commands::add_in(&mut self.document, view, target, kind, home)?;
        let command = Command::Add {
            parent: match target {
                Target::Canvas => None,
                Target::Node(id) => Some(id.to_owned()),
            },
            kind,
            // The package a top-level Goal went into, as made.
            package: match target {
                Target::Canvas => af_gsn::view::argument_package_of(&self.document, &added.element),
                Target::Node(_) => None,
            },
        };
        let record = self.made(before, command, &added.mutation)?;
        Ok((added, record))
    }

    /// Sets the identifier, name or statement of the node `element` to
    /// `text`. `view` is the view of the document as it is now, made for
    /// `language`. `None` when the text was already that: nothing is recorded
    /// and there is nothing to undo.
    ///
    /// # Errors
    ///
    /// What [`commands::set_text`] refuses; the document and the revision are
    /// then unchanged.
    pub fn set_text(
        &mut self,
        view: &View,
        element: &str,
        field: TextField,
        text: &str,
        language: &str,
    ) -> Result<Option<ChangeRecord>, AddError> {
        let before = self.document.clone();
        let set = commands::set_text(&mut self.document, view, element, field, text, language)?;
        let TextSet::Changed(mutation) = set else {
            return Ok(None);
        };
        let command = Command::SetText {
            element: element.to_owned(),
            field,
            text: text.to_owned(),
            language: language.to_owned(),
        };
        Ok(Some(self.made(before, command, &mutation)?))
    }

    /// Says the text of the node `element`'s statement in `from` is in `to`
    /// (#1307), one undo step; `view` is the view of the document as it is
    /// now. `None` when it is in `to` already: nothing is recorded.
    ///
    /// # Errors
    ///
    /// What [`commands::set_statement_language`] refuses; the document and
    /// the revision are then unchanged.
    pub fn set_statement_language(
        &mut self,
        view: &View,
        element: &str,
        from: &str,
        to: &str,
        when_held: af_terms::text::WhenHeld,
    ) -> Result<Option<ChangeRecord>, AddError> {
        let before = self.document.clone();
        let set = commands::set_statement_language(
            &mut self.document,
            view,
            element,
            from,
            to,
            when_held,
        )?;
        let TextSet::Changed(mutation) = set else {
            return Ok(None);
        };
        let command = Command::SetStatementLanguage {
            element: element.to_owned(),
            from: from.to_owned(),
            to: to.to_owned(),
            when_held,
        };
        Ok(Some(self.made(before, command, &mutation)?))
    }

    /// Removes the text of the node `element`'s statement in `language`
    /// (#1307), one undo step.
    ///
    /// # Errors
    ///
    /// What [`commands::remove_statement_text`] refuses; the document and
    /// the revision are then unchanged.
    pub fn remove_statement_text(
        &mut self,
        view: &View,
        element: &str,
        language: &str,
    ) -> Result<Option<ChangeRecord>, AddError> {
        let before = self.document.clone();
        let set = commands::remove_statement_text(&mut self.document, view, element, language)?;
        let TextSet::Changed(mutation) = set else {
            return Ok(None);
        };
        let command = Command::RemoveStatementText {
            element: element.to_owned(),
            language: language.to_owned(),
        };
        Ok(Some(self.made(before, command, &mutation)?))
    }

    /// Adds a description holding `text` in `language` to the node
    /// `element` after its others (W97, #1364), one undo step. `None` for
    /// an empty text: nothing is recorded.
    ///
    /// # Errors
    ///
    /// What [`commands::add_description`] refuses; the document and the
    /// revision are then unchanged.
    pub fn add_description(
        &mut self,
        view: &View,
        element: &str,
        text: &str,
        language: &str,
    ) -> Result<Option<ChangeRecord>, AddError> {
        let before = self.document.clone();
        let set = commands::add_description(&mut self.document, view, element, text, language)?;
        let TextSet::Changed(mutation) = set else {
            return Ok(None);
        };
        let command = Command::AddDescription {
            element: element.to_owned(),
            text: text.to_owned(),
            language: language.to_owned(),
        };
        Ok(Some(self.made(before, command, &mutation)?))
    }

    /// Sets the text in `language` of the node `element`'s further
    /// description at `index` (W98, #1364), one undo step. `None` when it
    /// was that already: nothing is recorded.
    ///
    /// # Errors
    ///
    /// What [`commands::set_description_text`] refuses; the document and
    /// the revision are then unchanged.
    pub fn set_description_text(
        &mut self,
        view: &View,
        element: &str,
        index: usize,
        text: &str,
        language: &str,
    ) -> Result<Option<ChangeRecord>, AddError> {
        let before = self.document.clone();
        let set = commands::set_description_text(
            &mut self.document,
            view,
            element,
            index,
            text,
            language,
        )?;
        let TextSet::Changed(mutation) = set else {
            return Ok(None);
        };
        let command = Command::SetDescriptionText {
            element: element.to_owned(),
            index,
            text: text.to_owned(),
            language: language.to_owned(),
        };
        Ok(Some(self.made(before, command, &mutation)?))
    }

    /// Removes the node `element`'s further description at `index` (W99,
    /// #1364), one undo step.
    ///
    /// # Errors
    ///
    /// What [`commands::remove_description`] refuses; the document and the
    /// revision are then unchanged.
    pub fn remove_description(
        &mut self,
        view: &View,
        element: &str,
        index: usize,
    ) -> Result<Option<ChangeRecord>, AddError> {
        let before = self.document.clone();
        let set = commands::remove_description(&mut self.document, view, element, index)?;
        let TextSet::Changed(mutation) = set else {
            return Ok(None);
        };
        let command = Command::RemoveDescription {
            element: element.to_owned(),
            index,
        };
        Ok(Some(self.made(before, command, &mutation)?))
    }

    /// Clears the away element `element`'s own identifier, name and
    /// statement (W95, #742), one undo step. `None` when it gives none:
    /// nothing is recorded.
    ///
    /// # Errors
    ///
    /// What [`commands::clear_away_text`] refuses; the document and the
    /// revision are then unchanged.
    pub fn clear_away_text(
        &mut self,
        view: &View,
        element: &str,
    ) -> Result<Option<ChangeRecord>, AddError> {
        self.cleared_away_text(view, element, false)
    }

    /// [`Session::clear_away_text`], `recorded` as
    /// [`commands::clear_away_text_recorded`] takes it.
    fn cleared_away_text(
        &mut self,
        view: &View,
        element: &str,
        recorded: bool,
    ) -> Result<Option<ChangeRecord>, AddError> {
        let before = self.document.clone();
        let set = if recorded {
            commands::clear_away_text_recorded(&mut self.document, view, element)?
        } else {
            commands::clear_away_text(&mut self.document, view, element)?
        };
        let TextSet::Changed(mutation) = set else {
            return Ok(None);
        };
        let command = Command::ClearAwayText {
            element: element.to_owned(),
        };
        Ok(Some(self.made(before, command, &mutation)?))
    }

    /// Sets the topic `topic` of the pattern's description to `text`, a text
    /// in `language` for a topic held in several languages (W77). `None`
    /// when it was that already: nothing is recorded.
    ///
    /// # Errors
    ///
    /// What [`commands::set_pattern_text`] refuses, AF-EDIT-090 in a case;
    /// the document and the revision are then unchanged.
    pub fn set_pattern_text(
        &mut self,
        topic: PatternTopic,
        text: &str,
        language: &str,
    ) -> Result<Option<ChangeRecord>, AddError> {
        let before = self.document.clone();
        let set = commands::set_pattern_text(&mut self.document, topic, text, language)?;
        let TextSet::Changed(mutation) = set else {
            return Ok(None);
        };
        let command = Command::SetPatternText {
            topic,
            text: text.to_owned(),
            language: language.to_owned(),
        };
        Ok(Some(self.made(before, command, &mutation)?))
    }

    /// Declares `token` a parameter of the pattern, with `definition`, in
    /// the file's first glossary or one made for it named
    /// `new_package_name` (W79).
    ///
    /// # Errors
    ///
    /// What [`commands::declare_parameter`] refuses, AF-EDIT-091 in a case,
    /// AF-EDIT-092 for what is not one token, AF-EDIT-093 for a token a term
    /// is written as already; the document and the revision are then
    /// unchanged.
    pub fn declare_parameter(
        &mut self,
        token: &str,
        definition: &str,
        new_package_name: &str,
    ) -> Result<(commands::Declared, ChangeRecord), AddError> {
        let before = self.document.clone();
        let declared =
            commands::declare_parameter(&mut self.document, token, definition, new_package_name)?;
        let command = Command::DeclareParameter {
            token: token.to_owned(),
            definition: definition.to_owned(),
            new_package_name: new_package_name.to_owned(),
        };
        let record = self.made(before, command, &declared.mutation)?;
        Ok((declared, record))
    }

    /// Uses the pattern whose file text is `pattern`, or with `copy` the
    /// pattern package of that id the case holds (T8), on the Goal `goal`,
    /// or on a new top-level Goal in `package` (W80, W81; TP10 to TP14), as
    /// [`commands::use_pattern`] builds it: one undo step. `view` is the
    /// view of the document as it is now; the pattern's texts are read in
    /// `language`, and the nodes built in the case's two languages, read
    /// with the interface language `interface` (LG4, #1222).
    ///
    /// # Errors
    ///
    /// AF-EDIT-094 for a text that is not a pattern file read strictly;
    /// AF-EDIT-109 for both a text and a copy, neither, or a copy that is
    /// no pattern package of the case;
    /// what [`commands::use_pattern`] refuses. The document and the
    /// revision are then unchanged.
    #[allow(clippy::too_many_arguments)]
    pub fn use_pattern(
        &mut self,
        view: &View,
        pattern: &str,
        copy: Option<&str>,
        goal: Option<&str>,
        package: Option<&str>,
        values: &[PatternValue],
        balls: &[PatternBall],
        choices: &[PatternChoice],
        take_statement: bool,
        language: &str,
        interface: &str,
    ) -> Result<(commands::Used, ChangeRecord), AddError> {
        let before = self.document.clone();
        let used = apply_pattern(
            &mut self.document,
            view,
            pattern,
            copy,
            goal,
            package,
            values,
            balls,
            choices,
            take_statement,
            language,
            interface,
        )?;
        let command = Command::UsePattern {
            pattern: pattern.to_owned(),
            copy: copy.map(str::to_owned),
            goal: goal.map(str::to_owned),
            package: package.map(str::to_owned),
            values: values.to_vec(),
            balls: balls.to_vec(),
            choices: choices.to_vec(),
            take_statement,
            language: language.to_owned(),
        };
        let record = self.made_giving(before, command, &used.mutation, Some(&used.copy))?;
        Ok((used, record))
    }

    /// The document as [`Session::use_pattern`] would leave it, made on a
    /// copy (W80: the dialog's preview): the session, its document and its
    /// revision are unchanged.
    ///
    /// # Errors
    ///
    /// As [`Session::use_pattern`].
    #[allow(clippy::too_many_arguments)]
    pub fn preview_pattern(
        &self,
        view: &View,
        pattern: &str,
        copy: Option<&str>,
        goal: Option<&str>,
        package: Option<&str>,
        values: &[PatternValue],
        balls: &[PatternBall],
        choices: &[PatternChoice],
        take_statement: bool,
        language: &str,
        interface: &str,
    ) -> Result<(Document, commands::Used), AddError> {
        let mut document = self.document.clone();
        let used = apply_pattern(
            &mut document,
            view,
            pattern,
            copy,
            goal,
            package,
            values,
            balls,
            choices,
            take_statement,
            language,
            interface,
        )?;
        Ok((document, used))
    }

    /// Instantiates the pattern drawn inside the case at the node
    /// `element` (T10; TP17), as [`commands::instantiate`] builds it: the
    /// branch moved into a new pattern package and used on the Goal it hangs
    /// from, one undo step. `view` is the view of the document as it is now.
    ///
    /// # Errors
    ///
    /// What [`commands::instantiate`] refuses. The document and the
    /// revision are then unchanged.
    pub fn instantiate(
        &mut self,
        view: &View,
        element: &str,
        values: &[PatternValue],
        balls: &[PatternBall],
        choices: &[PatternChoice],
        language: &str,
    ) -> Result<(commands::Used, ChangeRecord), AddError> {
        let before = self.document.clone();
        let used = apply_instantiate(
            &mut self.document,
            view,
            element,
            values,
            balls,
            choices,
            language,
        )?;
        let command = Command::Instantiate {
            element: element.to_owned(),
            values: values.to_vec(),
            balls: balls.to_vec(),
            choices: choices.to_vec(),
            language: language.to_owned(),
        };
        let record = self.made_giving(before, command, &used.mutation, Some(&used.copy))?;
        Ok((used, record))
    }

    /// The document as [`Session::instantiate`] would leave it, made on a
    /// copy (the dialog's preview): the session, its document and its
    /// revision are unchanged.
    ///
    /// # Errors
    ///
    /// As [`Session::instantiate`].
    pub fn preview_instantiate(
        &self,
        view: &View,
        element: &str,
        values: &[PatternValue],
        balls: &[PatternBall],
        choices: &[PatternChoice],
        language: &str,
    ) -> Result<(Document, commands::Used), AddError> {
        let mut document = self.document.clone();
        let used = apply_instantiate(
            &mut document,
            view,
            element,
            values,
            balls,
            choices,
            language,
        )?;
        Ok((document, used))
    }

    /// Removes the node `element` and what goes with it. `view` is the view
    /// of the document as it is now.
    ///
    /// # Errors
    ///
    /// What [`commands::remove`] refuses; the document and the revision are
    /// then unchanged.
    pub fn remove(
        &mut self,
        view: &View,
        element: &str,
    ) -> Result<(Removed, ChangeRecord), AddError> {
        let before = self.document.clone();
        let removed = commands::remove(&mut self.document, view, element)?;
        let command = Command::Remove {
            element: element.to_owned(),
        };
        let record = self.made(before, command, &removed.mutation)?;
        Ok((removed, record))
    }

    /// Moves the node `element`, with what is under it, to `target`. `view`
    /// is the view of the document as it is now.
    ///
    /// # Errors
    ///
    /// What [`commands::move_node`] refuses; the document and the revision
    /// are then unchanged.
    pub fn move_node(
        &mut self,
        view: &View,
        element: &str,
        target: Target<'_>,
    ) -> Result<(Moved, ChangeRecord), AddError> {
        let before = self.document.clone();
        let moved = commands::move_node(&mut self.document, view, element, target)?;
        let command = Command::Move {
            element: element.to_owned(),
            to: match target {
                Target::Canvas => None,
                Target::Node(id) => Some(id.to_owned()),
            },
        };
        let record = self.made(before, command, &moved.mutation)?;
        Ok((moved, record))
    }

    /// Moves the node `element`, with what is under it only through it,
    /// into the module `module` (W105, #1359), one undo step. `view` is the
    /// whole case's view of the document as it is now.
    ///
    /// # Errors
    ///
    /// What [`commands::move_to_module`] refuses; the document and the
    /// revision are then unchanged.
    pub fn move_to_module(
        &mut self,
        view: &View,
        element: &str,
        module: &str,
    ) -> Result<(commands::MovedToModule, ChangeRecord), AddError> {
        let before = self.document.clone();
        let moved = commands::move_to_module(&mut self.document, view, element, module)?;
        let command = Command::MoveToModule {
            element: element.to_owned(),
            module: module.to_owned(),
        };
        let record = self.made(before, command, &moved.mutation)?;
        Ok((moved, record))
    }

    /// Gives the node `element` another parent, the node `to` (W47 to W50),
    /// as one command. `view` is the view of the document as it is now.
    ///
    /// # Errors
    ///
    /// What [`commands::connect_node`] refuses; the document and the
    /// revision are then unchanged.
    pub fn connect_node(
        &mut self,
        view: &View,
        element: &str,
        to: &str,
    ) -> Result<(Connected, ChangeRecord), AddError> {
        self.connect_node_as(view, element, to, None)
    }

    /// [`Session::connect_node`], as context or by support as `as_context`
    /// says, where the node takes either line (W47, #1324).
    ///
    /// # Errors
    ///
    /// What [`commands::connect_node_as`] refuses; the document and the
    /// revision are then unchanged.
    pub fn connect_node_as(
        &mut self,
        view: &View,
        element: &str,
        to: &str,
        as_context: Option<bool>,
    ) -> Result<(Connected, ChangeRecord), AddError> {
        let before = self.document.clone();
        let connected =
            commands::connect_node_as(&mut self.document, view, element, to, as_context)?;
        let command = Command::Connect {
            element: element.to_owned(),
            to: to.to_owned(),
            as_context: connected.as_context,
        };
        let record = self.made(before, command, &connected.mutation)?;
        Ok((connected, record))
    }

    /// Connects the node `child` under the node `parent`, from the parent
    /// (W96), as one command: by itself, or by an away element of the
    /// parent's module citing it, reused or made. `view` is the whole
    /// case's view of the document as it is now.
    ///
    /// # Errors
    ///
    /// What [`commands::connect_child`] refuses; the document and the
    /// revision are then unchanged.
    pub fn connect_child(
        &mut self,
        view: &View,
        parent: &str,
        child: &str,
        as_context: Option<bool>,
    ) -> Result<(ChildConnected, ChangeRecord), AddError> {
        let before = self.document.clone();
        let connected =
            commands::connect_child(&mut self.document, view, parent, child, as_context)?;
        let command = Command::ConnectChild {
            parent: parent.to_owned(),
            child: child.to_owned(),
            as_context: connected.as_context,
        };
        let mut record = self.made(before, command, &connected.mutation)?;
        // The element connected is given first, made or reused (#1324): a
        // later command's name for it means the away element either way,
        // and a reuse gives as many ids as a new one, the line after it.
        let element = connected.element.clone();
        let given: Vec<String> = std::iter::once(element.clone())
            .chain(record.given.iter().filter(|id| **id != element).cloned())
            .collect();
        record.given.clone_from(&given);
        // Each copy the command keeps: its record, and undo's, which a
        // proposal's steps and redo read.
        if let Some(kept) = self.undo.last_mut() {
            kept.record.given.clone_from(&given);
        }
        if let Some(kept) = self.records.last_mut() {
            kept.given = given;
        }
        Ok((connected, record))
    }

    /// Moves the challenge the node `element` makes onto `line`, one line of
    /// a relationship (W32), as one command.
    ///
    /// # Errors
    ///
    /// What [`commands::move_challenge`] refuses; the document and the
    /// revision are then unchanged.
    pub fn move_to_line(
        &mut self,
        view: &View,
        element: &str,
        relationship: &str,
        from: &str,
        to: &str,
    ) -> Result<(Moved, ChangeRecord), AddError> {
        let before = self.document.clone();
        let line = Challenged::Line {
            relationship,
            from,
            to,
        };
        let moved = commands::move_challenge(&mut self.document, view, element, line)?;
        let command = Command::MoveToLine {
            element: element.to_owned(),
            relationship: relationship.to_owned(),
            from: from.to_owned(),
            to: to.to_owned(),
        };
        let record = self.made(before, command, &moved.mutation)?;
        Ok((moved, record))
    }

    /// Marks the Goal `element` undeveloped, or clears the mark. `None` when
    /// it was that already.
    ///
    /// # Errors
    ///
    /// What [`commands::set_undeveloped`] refuses; the document and the
    /// revision are then unchanged.
    pub fn set_undeveloped(
        &mut self,
        view: &View,
        element: &str,
        undeveloped: bool,
    ) -> Result<Option<ChangeRecord>, AddError> {
        let before = self.document.clone();
        let set = commands::set_undeveloped(&mut self.document, view, element, undeveloped)?;
        let TextSet::Changed(mutation) = set else {
            return Ok(None);
        };
        let command = Command::SetUndeveloped {
            element: element.to_owned(),
            undeveloped,
        };
        Ok(Some(self.made(before, command, &mutation)?))
    }

    /// Marks the node `element` uninstantiated, or clears the mark (W54).
    /// `None` when it was that already.
    ///
    /// # Errors
    ///
    /// What [`commands::set_uninstantiated`] refuses; the document and the
    /// revision are then unchanged.
    pub fn set_uninstantiated(
        &mut self,
        view: &View,
        element: &str,
        uninstantiated: bool,
    ) -> Result<Option<ChangeRecord>, AddError> {
        let before = self.document.clone();
        let set = commands::set_uninstantiated(&mut self.document, view, element, uninstantiated)?;
        let TextSet::Changed(mutation) = set else {
            return Ok(None);
        };
        let command = Command::SetUninstantiated {
            element: element.to_owned(),
            uninstantiated,
        };
        Ok(Some(self.made(before, command, &mutation)?))
    }

    /// Makes the node `element` public, or clears the mark (W67). `None`
    /// when it was that already.
    ///
    /// # Errors
    ///
    /// What [`commands::set_public`] refuses; the document and the revision
    /// are then unchanged.
    pub fn set_public(
        &mut self,
        view: &View,
        element: &str,
        public: bool,
    ) -> Result<Option<ChangeRecord>, AddError> {
        let before = self.document.clone();
        let set = commands::set_public(&mut self.document, view, element, public)?;
        let TextSet::Changed(mutation) = set else {
            return Ok(None);
        };
        let command = Command::SetPublic {
            element: element.to_owned(),
            public,
        };
        Ok(Some(self.made(before, command, &mutation)?))
    }

    /// Marks the Goal `element` to be supported by contract, or clears the
    /// mark (W70). `None` when it was that already.
    ///
    /// # Errors
    ///
    /// What [`commands::set_supported_by_contract`] refuses; the document
    /// and the revision are then unchanged.
    pub fn set_supported_by_contract(
        &mut self,
        view: &View,
        element: &str,
        supported_by_contract: bool,
    ) -> Result<Option<ChangeRecord>, AddError> {
        let before = self.document.clone();
        let set = commands::set_supported_by_contract(
            &mut self.document,
            view,
            element,
            supported_by_contract,
        )?;
        let TextSet::Changed(mutation) = set else {
            return Ok(None);
        };
        let command = Command::SetSupportedByContract {
            element: element.to_owned(),
            supported_by_contract,
        };
        Ok(Some(self.made(before, command, &mutation)?))
    }

    /// Marks the node or line `at` defeated, or clears its defeat (W87,
    /// W88). `None` when it was that already.
    ///
    /// # Errors
    ///
    /// What [`commands::set_defeated`] refuses; the document and the
    /// revision are then unchanged.
    pub fn set_defeated(
        &mut self,
        view: &View,
        at: Challenged<'_>,
        defeated: bool,
    ) -> Result<Option<ChangeRecord>, AddError> {
        let before = self.document.clone();
        let set = commands::set_defeated(&mut self.document, view, at, defeated)?;
        let TextSet::Changed(mutation) = set else {
            return Ok(None);
        };
        let (id, line) = match at {
            Challenged::Node(id) => (id, None),
            Challenged::Line {
                relationship,
                from,
                to,
            } => (relationship, Some((from.to_owned(), to.to_owned()))),
        };
        let command = Command::SetDefeated {
            at: id.to_owned(),
            line,
            defeated,
        };
        Ok(Some(self.made(before, command, &mutation)?))
    }

    /// Sets the declaration of the relationship `relationship` back to
    /// `asserted` (W89). `None` when it was that already.
    ///
    /// # Errors
    ///
    /// What [`commands::clear_declaration`] refuses; the document and the
    /// revision are then unchanged.
    pub fn clear_declaration(
        &mut self,
        view: &View,
        relationship: &str,
    ) -> Result<Option<ChangeRecord>, AddError> {
        let before = self.document.clone();
        let set = commands::clear_declaration(&mut self.document, view, relationship)?;
        let TextSet::Changed(mutation) = set else {
            return Ok(None);
        };
        let command = Command::ClearDeclaration {
            relationship: relationship.to_owned(),
        };
        Ok(Some(self.made(before, command, &mutation)?))
    }

    /// Tags each text of the case that has no language with `language`
    /// (W92, #1195), one undo step. `None` when no text was tagged.
    ///
    /// # Errors
    ///
    /// What [`commands::tag_untagged`] refuses; the document and the
    /// revision are then unchanged.
    pub fn tag_untagged(&mut self, language: &str) -> Result<Option<ChangeRecord>, AddError> {
        let before = self.document.clone();
        let set = commands::tag_untagged(&mut self.document, language)?;
        let TextSet::Changed(mutation) = set else {
            return Ok(None);
        };
        let command = Command::TagUntagged {
            language: language.to_owned(),
        };
        Ok(Some(self.made(before, command, &mutation)?))
    }

    /// Sets the ball of `line` to `multiplicity`, or removes it for `None`
    /// (W55). `None` when it was that already.
    ///
    /// # Errors
    ///
    /// What [`commands::set_ball`] refuses; the document and the revision
    /// are then unchanged.
    pub fn set_multiplicity(
        &mut self,
        view: &View,
        line: Line<'_>,
        multiplicity: Option<MultiplicityKind>,
    ) -> Result<Option<ChangeRecord>, AddError> {
        let before = self.document.clone();
        let set = commands::set_ball(&mut self.document, view, line, multiplicity)?;
        let TextSet::Changed(mutation) = set else {
            return Ok(None);
        };
        let command = Command::SetMultiplicity {
            relationship: line.relationship.to_owned(),
            from: line.from.to_owned(),
            to: line.to.to_owned(),
            multiplicity,
        };
        Ok(Some(self.made(before, command, &mutation)?))
    }

    /// Joins the node `element` by context in place of the support line
    /// that `relationship` draws.
    ///
    /// # Errors
    ///
    /// What [`commands::repair_join`] refuses; the document and the revision
    /// are then unchanged.
    pub fn repair_join(
        &mut self,
        view: &View,
        element: &str,
        relationship: &str,
    ) -> Result<(Repaired, ChangeRecord), AddError> {
        let before = self.document.clone();
        let repaired = commands::repair_join(&mut self.document, view, element, relationship)?;
        let command = Command::RepairJoin {
            element: element.to_owned(),
            relationship: relationship.to_owned(),
        };
        let record = self.made(before, command, &repaired.mutation)?;
        Ok((repaired, record))
    }

    /// Adds the term `term` as context of the node `node` (W44), as one
    /// command.
    ///
    /// # Errors
    ///
    /// What [`commands::add_term_context`] refuses; the document and the
    /// revision are then unchanged.
    pub fn add_term_context(
        &mut self,
        view: &View,
        node: &str,
        term: &str,
    ) -> Result<(Added, ChangeRecord), AddError> {
        let before = self.document.clone();
        let added = commands::add_term_context(&mut self.document, view, node, term)?;
        let command = Command::AddTermContext {
            node: node.to_owned(),
            term: term.to_owned(),
        };
        let record = self.made(before, command, &added.mutation)?;
        Ok((added, record))
    }

    /// Challenges `at` with a new element of `kind`, a Goal or a Solution
    /// (W29 to W31), as one command.
    ///
    /// # Errors
    ///
    /// What [`commands::challenge`] refuses; the document and the revision
    /// are then unchanged.
    pub fn challenge(
        &mut self,
        view: &View,
        at: Challenged<'_>,
        kind: ElementKind,
    ) -> Result<(Added, ChangeRecord), AddError> {
        let before = self.document.clone();
        let added = commands::challenge(&mut self.document, view, at, kind)?;
        let (id, line) = match at {
            Challenged::Node(id) => (id, None),
            Challenged::Line {
                relationship,
                from,
                to,
            } => (relationship, Some((from.to_owned(), to.to_owned()))),
        };
        let command = Command::Challenge {
            at: id.to_owned(),
            line,
            kind,
        };
        let record = self.made(before, command, &added.mutation)?;
        Ok((added, record))
    }

    /// Challenges `at` with a new counter goal (W29 to W31) whose statement
    /// is `statement`, in `language`, as one command undo takes back: a
    /// challenge recorded in the case (CR7 of
    /// `docs/roadmap/challenge-round.md`). It is recorded as the
    /// [`Command::Challenge`] that made the counter goal, and the record
    /// lists the statement written with it.
    ///
    /// # Errors
    ///
    /// What [`commands::challenge`] refuses, then what [`commands::set_text`]
    /// refuses of the new counter goal; the document and the revision are
    /// then unchanged.
    pub fn challenge_stated(
        &mut self,
        view: &View,
        at: Challenged<'_>,
        statement: &str,
        language: &str,
    ) -> Result<(Added, ChangeRecord), AddError> {
        let before = self.document.clone();
        let added = commands::challenge(&mut self.document, view, at, ElementKind::Goal)?;
        let now = gsn_view::view(&self.document, language);
        let set = match commands::set_text(
            &mut self.document,
            &now,
            &added.element,
            TextField::Statement,
            statement,
            language,
        ) {
            Ok(set) => set,
            Err(error) => {
                self.document = before;
                return Err(error);
            }
        };
        let mut touched = Touched::of(&added.mutation);
        if let TextSet::Changed(mutation) = &set {
            touched.and(mutation);
        }
        let (id, line) = match at {
            Challenged::Node(id) => (id, None),
            Challenged::Line {
                relationship,
                from,
                to,
            } => (relationship, Some((from.to_owned(), to.to_owned()))),
        };
        let command = Command::Challenge {
            at: id.to_owned(),
            line,
            kind: ElementKind::Goal,
        };
        let record = self.made_touched(before, command, touched, None)?;
        Ok((added, record))
    }

    /// A refuted challenge recorded in the case (CR8 of
    /// `docs/roadmap/challenge-round.md`), as one command undo takes back:
    /// the counter goal stating the doubt, `statement`, on `at`, as
    /// [`Session::challenge_stated`] makes it (W29 to W31); a second counter
    /// goal stating why it does not hold, `refutation`, challenging the
    /// first one's challenge line (W29 on a line; GSN v3 §1:6.3.13,
    /// §1:6.3.14); and that line marked defeated (W87), which DF6 allows
    /// because the second challenges it. It is recorded as the
    /// [`Command::Challenge`] that made the first counter goal, as
    /// `challenge_stated` records one, and the record lists all it changed.
    ///
    /// # Errors
    ///
    /// What [`commands::challenge`], [`commands::set_text`] or
    /// [`commands::set_defeated`] refuses at any of its steps; the document
    /// and the revision are then unchanged.
    pub fn challenge_refuted(
        &mut self,
        view: &View,
        at: Challenged<'_>,
        statement: &str,
        refutation: &str,
        language: &str,
    ) -> Result<(Refuted, ChangeRecord), AddError> {
        let before = self.document.clone();
        let made = self.refuted_in(view, at, statement, refutation, language);
        let (refuted, touched) = match made {
            Ok(made) => made,
            Err(error) => {
                self.document = before;
                return Err(error);
            }
        };
        let (id, line) = match at {
            Challenged::Node(id) => (id, None),
            Challenged::Line {
                relationship,
                from,
                to,
            } => (relationship, Some((from.to_owned(), to.to_owned()))),
        };
        let command = Command::Challenge {
            at: id.to_owned(),
            line,
            kind: ElementKind::Goal,
        };
        let record = self.made_touched(before, command, touched, None)?;
        Ok((refuted, record))
    }

    /// The steps of [`Session::challenge_refuted`], each on the view of the
    /// document as the step before left it; the caller restores the
    /// document when one is refused.
    fn refuted_in(
        &mut self,
        view: &View,
        at: Challenged<'_>,
        statement: &str,
        refutation: &str,
        language: &str,
    ) -> Result<(Refuted, Touched), AddError> {
        let stated = |document: &mut Document, id: &str, text: &str| {
            let now = gsn_view::view(document, language);
            commands::set_text(document, &now, id, TextField::Statement, text, language)
        };
        let doubt = commands::challenge(&mut self.document, view, at, ElementKind::Goal)?;
        let mut touched = Touched::of(&doubt.mutation);
        if let TextSet::Changed(mutation) = stated(&mut self.document, &doubt.element, statement)? {
            touched.and(&mutation);
        }
        // The first counter goal's challenge line: the first line of the
        // counter relationship it is the source of (W29's rule).
        let now = gsn_view::view(&self.document, language);
        let relationship = now
            .edges
            .iter()
            .find(|edge| edge.kind == gsn_view::EdgeKind::Challenge && edge.from == doubt.element)
            .map(|edge| edge.relationship.clone())
            .ok_or(AddError::Refused(commands::Refusal::NotANode))?;
        let (from, to) = now
            .edges
            .iter()
            .find(|edge| edge.relationship == relationship)
            .map(|edge| (edge.from.clone(), edge.to.clone()))
            .ok_or(AddError::Refused(commands::Refusal::NotANode))?;
        let line = Challenged::Line {
            relationship: &relationship,
            from: &from,
            to: &to,
        };
        let counter = commands::challenge(&mut self.document, &now, line, ElementKind::Goal)?;
        touched.and(&counter.mutation);
        if let TextSet::Changed(mutation) =
            stated(&mut self.document, &counter.element, refutation)?
        {
            touched.and(&mutation);
        }
        let now = gsn_view::view(&self.document, language);
        if let TextSet::Changed(mutation) =
            commands::set_defeated(&mut self.document, &now, line, true)?
        {
            touched.and(&mutation);
        }
        Ok((
            Refuted {
                counter_goal: doubt.element,
                countered_by: counter.element,
                relationship,
            },
            touched,
        ))
    }

    /// Adds an assurance claim point of `kind` to `line` (W33, W34), as one
    /// command.
    ///
    /// # Errors
    ///
    /// What [`commands::add_acp`] refuses; the document and the revision
    /// are then unchanged.
    pub fn add_acp(
        &mut self,
        view: &View,
        line: Line<'_>,
        kind: AcpKind,
        package_name: &str,
    ) -> Result<(Added, ChangeRecord), AddError> {
        let before = self.document.clone();
        let added = commands::add_acp(&mut self.document, view, line, kind, package_name)?;
        let command = Command::AddAcp {
            relationship: line.relationship.to_owned(),
            from: line.from.to_owned(),
            to: line.to.to_owned(),
            kind,
            package_name: package_name.to_owned(),
        };
        let record = self.made(before, command, &added.mutation)?;
        Ok((added, record))
    }

    /// Names the goal `claim`, the top goal of another argument package, as
    /// an assurance claim point of `line` (W36), as one command.
    ///
    /// # Errors
    ///
    /// What [`commands::link_acp`] refuses; the document and the revision
    /// are then unchanged.
    pub fn link_acp(
        &mut self,
        view: &View,
        line: Line<'_>,
        claim: &str,
    ) -> Result<ChangeRecord, AddError> {
        let before = self.document.clone();
        let mutation = commands::link_acp(&mut self.document, view, line, claim)?;
        let command = Command::LinkAcp {
            relationship: line.relationship.to_owned(),
            from: line.from.to_owned(),
            to: line.to.to_owned(),
            claim: claim.to_owned(),
        };
        Ok(self.made(before, command, &mutation)?)
    }

    /// Removes the ACP that `relationship` carries for the Claim `claim`,
    /// with its description, and with its confidence argument when
    /// `with_argument` (W35). `view` is the view of the document as it is.
    ///
    /// # Errors
    ///
    /// What [`commands::remove_acp`] refuses; the document and the revision
    /// are then unchanged.
    pub fn remove_acp(
        &mut self,
        view: &View,
        relationship: &str,
        claim: &str,
        with_argument: bool,
    ) -> Result<ChangeRecord, AddError> {
        let before = self.document.clone();
        let mutation =
            commands::remove_acp(&mut self.document, view, relationship, claim, with_argument)?;
        let command = Command::RemoveAcp {
            relationship: relationship.to_owned(),
            claim: claim.to_owned(),
            with_argument,
        };
        Ok(self.made(before, command, &mutation)?)
    }

    /// Removes `line`, the nodes at its ends staying (W37). `view` is the
    /// view of the document as it is now.
    ///
    /// # Errors
    ///
    /// What [`commands::remove_line`] refuses; the document and the revision
    /// are then unchanged.
    pub fn remove_line(&mut self, view: &View, line: Line<'_>) -> Result<ChangeRecord, AddError> {
        let before = self.document.clone();
        let removed = commands::remove_line(&mut self.document, view, line)?;
        let command = Command::RemoveLine {
            relationship: line.relationship.to_owned(),
            from: line.from.to_owned(),
            to: line.to.to_owned(),
        };
        Ok(self.made(before, command, &removed.mutation)?)
    }

    /// Renumbers the nodes `elements`, which share one identifier, the first
    /// keeping it (W38). `view` is the view of the document as it is now.
    ///
    /// # Errors
    ///
    /// What [`commands::renumber`] refuses; the document and the revision
    /// are then unchanged.
    pub fn renumber(&mut self, view: &View, elements: &[String]) -> Result<ChangeRecord, AddError> {
        let before = self.document.clone();
        let renumbered = commands::renumber(&mut self.document, view, elements)?;
        let command = Command::Renumber {
            elements: elements.to_vec(),
        };
        Ok(self.made(before, command, &renumbered.mutation)?)
    }

    /// Makes the Strategy `element` the reasoning of the one relationship
    /// above it (W39). `view` is the view of the document as it is now.
    ///
    /// # Errors
    ///
    /// What [`commands::fold_strategy`] refuses; the document and the
    /// revision are then unchanged.
    pub fn fold_strategy(&mut self, view: &View, element: &str) -> Result<ChangeRecord, AddError> {
        let before = self.document.clone();
        let folded = commands::fold_strategy(&mut self.document, view, element)?;
        let command = Command::FoldStrategy {
            element: element.to_owned(),
        };
        Ok(self.made(before, command, &folded.mutation)?)
    }

    /// Adds a choice below the Goal `element` over its support lines
    /// (W83), answering the choice's id.
    ///
    /// # Errors
    ///
    /// What [`commands::add_choice`] refuses; the document and the revision
    /// are then unchanged.
    pub fn add_choice(
        &mut self,
        view: &View,
        element: &str,
    ) -> Result<(String, ChangeRecord), AddError> {
        let before = self.document.clone();
        let added = commands::add_choice(&mut self.document, view, element)?;
        let command = Command::AddChoice {
            element: element.to_owned(),
        };
        let record = self.made(before, command, &added.mutation)?;
        Ok((added.element, record))
    }

    /// Removes the choice `element` (W85): its alternatives stay.
    ///
    /// # Errors
    ///
    /// What [`commands::remove_choice`] refuses; the document and the
    /// revision are then unchanged.
    pub fn remove_choice(&mut self, view: &View, element: &str) -> Result<ChangeRecord, AddError> {
        let before = self.document.clone();
        let mutation = commands::remove_choice(&mut self.document, view, element)?;
        let command = Command::RemoveChoice {
            element: element.to_owned(),
        };
        Ok(self.made(before, command, &mutation)?)
    }

    /// Adds a term to the glossary (W40).
    ///
    /// # Errors
    ///
    /// What [`terms::add_term`] refuses; the document and the revision are
    /// then unchanged.
    pub fn add_term(
        &mut self,
        place: Place<'_>,
        name: &str,
        text: &str,
    ) -> Result<(Made, ChangeRecord), TermError> {
        let before = self.document.clone();
        let made = terms::add_term(&mut self.document, place, name, text)?;
        let command = Command::AddTerm {
            package: place.package.map(str::to_owned),
            new_package_name: place.new_package_name.to_owned(),
            name: name.to_owned(),
            text: text.to_owned(),
        };
        let record = self.made(before, command, &made.mutation)?;
        Ok((made, record))
    }

    /// Sets a text of the term `element` (W41). `None` when it was that
    /// already: nothing is recorded.
    ///
    /// # Errors
    ///
    /// What [`terms::set_term_text`] refuses; the document and the revision
    /// are then unchanged.
    pub fn set_term_text(
        &mut self,
        element: &str,
        field: TermField,
        text: &str,
        language: &str,
    ) -> Result<Option<ChangeRecord>, TermError> {
        let before = self.document.clone();
        let set = terms::set_term_text(&mut self.document, element, field, text, language)?;
        let command = Command::SetTermText {
            element: element.to_owned(),
            field,
            text: text.to_owned(),
            language: language.to_owned(),
        };
        Ok(set
            .map(|mutation| self.made(before, command, &mutation))
            .transpose()?)
    }

    /// Sets the categories of the term `element` (W41). `None` when they
    /// were those already.
    ///
    /// # Errors
    ///
    /// What [`terms::set_term_categories`] refuses; the document and the
    /// revision are then unchanged.
    pub fn set_term_categories(
        &mut self,
        element: &str,
        categories: &[String],
    ) -> Result<Option<ChangeRecord>, TermError> {
        let before = self.document.clone();
        let set = terms::set_term_categories(&mut self.document, element, categories)?;
        let command = Command::SetTermCategories {
            element: element.to_owned(),
            categories: categories.to_vec(),
        };
        Ok(set
            .map(|mutation| self.made(before, command, &mutation))
            .transpose()?)
    }

    /// Removes the term `element` (W43).
    ///
    /// # Errors
    ///
    /// What [`terms::remove_term`] refuses; the document and the revision
    /// are then unchanged.
    pub fn remove_term(&mut self, element: &str) -> Result<ChangeRecord, TermError> {
        let before = self.document.clone();
        let mutation = terms::remove_term(&mut self.document, element)?;
        let command = Command::RemoveTerm {
            element: element.to_owned(),
        };
        Ok(self.made(before, command, &mutation)?)
    }

    /// Adds a category to the glossary (W42).
    ///
    /// # Errors
    ///
    /// What [`terms::add_category`] refuses; the document and the revision
    /// are then unchanged.
    pub fn add_category(
        &mut self,
        place: Place<'_>,
        name: &str,
    ) -> Result<(Made, ChangeRecord), TermError> {
        let before = self.document.clone();
        let made = terms::add_category(&mut self.document, place, name)?;
        let command = Command::AddCategory {
            package: place.package.map(str::to_owned),
            new_package_name: place.new_package_name.to_owned(),
            name: name.to_owned(),
        };
        let record = self.made(before, command, &made.mutation)?;
        Ok((made, record))
    }

    /// Renames the category `element` (W42). `None` when it was named that
    /// already.
    ///
    /// # Errors
    ///
    /// What [`terms::set_category_name`] refuses; the document and the
    /// revision are then unchanged.
    pub fn set_category_name(
        &mut self,
        element: &str,
        name: &str,
        language: Option<&str>,
    ) -> Result<Option<ChangeRecord>, TermError> {
        let before = self.document.clone();
        let set = terms::set_category_name(&mut self.document, element, name, language)?;
        let command = Command::SetCategoryName {
            element: element.to_owned(),
            name: name.to_owned(),
            language: language.map(str::to_owned),
        };
        Ok(set
            .map(|mutation| self.made(before, command, &mutation))
            .transpose()?)
    }

    /// Removes the category `element` (W43).
    ///
    /// # Errors
    ///
    /// What [`terms::remove_category`] refuses; the document and the
    /// revision are then unchanged.
    pub fn remove_category(&mut self, element: &str) -> Result<ChangeRecord, TermError> {
        let before = self.document.clone();
        let mutation = terms::remove_category(&mut self.document, element)?;
        let command = Command::RemoveCategory {
            element: element.to_owned(),
        };
        Ok(self.made(before, command, &mutation)?)
    }

    /// Adds an empty argument package named `name` beside `beside` (W57).
    /// The record's first created id is the package; it holds the name as
    /// written, without the space around it.
    ///
    /// # Errors
    ///
    /// What [`commands::add_module`] refuses; the document and the revision
    /// are then unchanged.
    pub fn add_module(
        &mut self,
        beside: Option<&str>,
        name: &str,
    ) -> Result<(Added, ChangeRecord), AddError> {
        let before = self.document.clone();
        let added = commands::add_module(&mut self.document, beside, name)?;
        let command = Command::AddModule {
            beside: beside.map(str::to_owned),
            name: name.trim().to_owned(),
        };
        let record = self.made(before, command, &added.mutation)?;
        Ok((added, record))
    }

    /// Adds an empty argument package named `name` inside the argument
    /// package `inside` (W57, MX21 a). The record's first created id is the
    /// package; it holds the name as written, without the space around it.
    ///
    /// # Errors
    ///
    /// What [`commands::add_module_inside`] refuses; the document and the
    /// revision are then unchanged.
    pub fn add_module_inside(
        &mut self,
        inside: &str,
        name: &str,
    ) -> Result<(Added, ChangeRecord), AddError> {
        let before = self.document.clone();
        let added = commands::add_module_inside(&mut self.document, inside, name)?;
        let command = Command::AddModuleInside {
            inside: inside.to_owned(),
            name: name.trim().to_owned(),
        };
        let record = self.made(before, command, &added.mutation)?;
        Ok((added, record))
    }

    /// Renames the argument package `element` (W58). `None` when it was
    /// named that already.
    ///
    /// # Errors
    ///
    /// What [`commands::rename_module`] refuses; the document and the
    /// revision are then unchanged.
    pub fn rename_module(
        &mut self,
        element: &str,
        name: &str,
    ) -> Result<Option<ChangeRecord>, AddError> {
        let before = self.document.clone();
        let set = commands::rename_module(&mut self.document, element, name)?;
        let TextSet::Changed(mutation) = set else {
            return Ok(None);
        };
        let command = Command::RenameModule {
            element: element.to_owned(),
            name: name.trim().to_owned(),
        };
        Ok(Some(self.made(before, command, &mutation)?))
    }

    /// Sets the name of the case's package `element` (W93), in `language`
    /// when one is given (LG6), its own kept when none is. `None` when it
    /// was named that already.
    ///
    /// # Errors
    ///
    /// What [`commands::set_case_name`] refuses; the document and the
    /// revision are then unchanged.
    pub fn set_case_name(
        &mut self,
        element: &str,
        name: &str,
        language: Option<&str>,
    ) -> Result<Option<ChangeRecord>, AddError> {
        let before = self.document.clone();
        let set = commands::set_case_name(&mut self.document, element, name, language)?;
        let TextSet::Changed(mutation) = set else {
            return Ok(None);
        };
        let command = Command::SetCaseName {
            element: element.to_owned(),
            name: name.trim().to_owned(),
            language: language.map(str::to_owned),
        };
        Ok(Some(self.made(before, command, &mutation)?))
    }

    /// Sets the description of the module, contract module or case
    /// `element` to `text` in `language` (W102, #1358), one undo step.
    /// `None` when it said that already: nothing is recorded.
    ///
    /// # Errors
    ///
    /// What [`commands::set_package_description`] refuses; the document
    /// and the revision are then unchanged.
    pub fn set_package_description(
        &mut self,
        element: &str,
        text: &str,
        language: &str,
    ) -> Result<Option<ChangeRecord>, AddError> {
        let before = self.document.clone();
        let set = commands::set_package_description(&mut self.document, element, text, language)?;
        let TextSet::Changed(mutation) = set else {
            return Ok(None);
        };
        let command = Command::SetPackageDescription {
            element: element.to_owned(),
            text: text.to_owned(),
            language: language.to_owned(),
        };
        Ok(Some(self.made(before, command, &mutation)?))
    }

    /// Adds an away element of `kind` under the node `parent`, citing
    /// `cites` (W60 to W62), where `view` is the whole case's view of the
    /// document as it is. The record's first created id is the away
    /// element's, unless it took a Strategy's held place (W3).
    ///
    /// # Errors
    ///
    /// What [`commands::add_away`] refuses; the document and the revision
    /// are then unchanged.
    pub fn add_away(
        &mut self,
        view: &View,
        parent: &str,
        kind: ElementKind,
        cites: &str,
        as_context: bool,
    ) -> Result<(Added, ChangeRecord), AddError> {
        self.add_away_linked(
            view,
            &gsn_view::Linked::default(),
            parent,
            kind,
            cites,
            as_context,
        )
    }

    /// [`Session::add_away`], where `cites` may name an element of a linked
    /// file read, `linked`, qualified as `part#id`: the away element cites
    /// it by `href` (module files plan SF4), as one command undo takes back.
    ///
    /// # Errors
    ///
    /// What [`commands::add_away_linked`] refuses; the document and the
    /// revision are then unchanged.
    pub fn add_away_linked(
        &mut self,
        view: &View,
        linked: &gsn_view::Linked<'_>,
        parent: &str,
        kind: ElementKind,
        cites: &str,
        as_context: bool,
    ) -> Result<(Added, ChangeRecord), AddError> {
        let before = self.document.clone();
        let added = commands::add_away_linked(
            &mut self.document,
            view,
            linked,
            parent,
            kind,
            cites,
            as_context,
        )?;
        self.away_made(before, added, parent, kind, cites, as_context)
    }

    /// [`Session::add_away`] made again from its record: a qualified
    /// `cites` into a file the case cites is cited by that `href` again,
    /// without the file (SF4; [`commands::add_away_recorded`]).
    ///
    /// # Errors
    ///
    /// What [`commands::add_away_recorded`] refuses; the document and the
    /// revision are then unchanged.
    pub fn add_away_recorded(
        &mut self,
        view: &View,
        parent: &str,
        kind: ElementKind,
        cites: &str,
        as_context: bool,
    ) -> Result<(Added, ChangeRecord), AddError> {
        let before = self.document.clone();
        let added =
            commands::add_away_recorded(&mut self.document, view, parent, kind, cites, as_context)?;
        self.away_made(before, added, parent, kind, cites, as_context)
    }

    fn away_made(
        &mut self,
        before: Document,
        added: Added,
        parent: &str,
        kind: ElementKind,
        cites: &str,
        as_context: bool,
    ) -> Result<(Added, ChangeRecord), AddError> {
        let command = Command::AddAway {
            parent: parent.to_owned(),
            kind,
            cites: cites.to_owned(),
            as_context: as_context && kind == ElementKind::Goal,
        };
        let record = self.made(before, command, &added.mutation)?;
        Ok((added, record))
    }

    /// Adds a module reference under the node `parent`, naming the argument
    /// package `module`, where `view` is the whole case's view of the
    /// document as it is (W68).
    ///
    /// # Errors
    ///
    /// What [`commands::add_module_reference`] refuses; the document and
    /// the revision are then unchanged.
    pub fn add_module_reference(
        &mut self,
        view: &View,
        parent: &str,
        module: &str,
        as_context: bool,
    ) -> Result<(Added, ChangeRecord), AddError> {
        let before = self.document.clone();
        let added =
            commands::add_module_reference(&mut self.document, view, parent, module, as_context)?;
        let command = Command::AddModuleReference {
            parent: parent.to_owned(),
            module: module.to_owned(),
            as_context,
        };
        let record = self.made(before, command, &added.mutation)?;
        Ok((added, record))
    }

    /// Makes a contract module named `name` relating the argument packages
    /// `participants` (W71). The record's first created id is the binding;
    /// it holds the name as written, without the space around it.
    ///
    /// # Errors
    ///
    /// What [`commands::add_contract_module`] refuses; the document and the
    /// revision are then unchanged.
    pub fn add_contract_module(
        &mut self,
        name: &str,
        participants: &[String],
    ) -> Result<(Added, ChangeRecord), AddError> {
        let before = self.document.clone();
        let modules: Vec<&str> = participants.iter().map(String::as_str).collect();
        let added = commands::add_contract_module(&mut self.document, name, &modules)?;
        let command = Command::AddContractModule {
            name: name.trim().to_owned(),
            participants: participants.to_vec(),
        };
        let record = self.made(before, command, &added.mutation)?;
        Ok((added, record))
    }

    /// Removes the argument package `element` (W59).
    ///
    /// # Errors
    ///
    /// What [`commands::remove_module`] refuses; the document and the
    /// revision are then unchanged.
    pub fn remove_module(&mut self, element: &str) -> Result<ChangeRecord, AddError> {
        let before = self.document.clone();
        let mutation = commands::remove_module(&mut self.document, element)?;
        let command = Command::RemoveModule {
            element: element.to_owned(),
        };
        Ok(self.made(before, command, &mutation)?)
    }

    /// Removes the pattern package `element` whole (W82).
    ///
    /// # Errors
    ///
    /// What [`commands::remove_pattern`] refuses; the document and the
    /// revision are then unchanged.
    pub fn remove_pattern(&mut self, element: &str) -> Result<ChangeRecord, AddError> {
        let before = self.document.clone();
        let mutation = commands::remove_pattern(&mut self.document, element)?;
        let command = Command::RemovePattern {
            element: element.to_owned(),
        };
        Ok(self.made(before, command, &mutation)?)
    }

    /// Sets the location of the evidence `evidence` (W45, W46). `None` when
    /// it was that already: nothing is recorded.
    ///
    /// # Errors
    ///
    /// What [`registers::set_location`] refuses; the document and the
    /// revision are then unchanged.
    pub fn set_evidence_location(
        &mut self,
        view: &View,
        evidence: &str,
        place: registers::Place<'_>,
        text: &str,
        language: &str,
    ) -> Result<Option<ChangeRecord>, LocationError> {
        let before = self.document.clone();
        let set =
            registers::set_location(&mut self.document, view, evidence, place, text, language)?;
        let command = Command::SetEvidenceLocation {
            evidence: evidence.to_owned(),
            resource: place.resource.map(str::to_owned),
            new_package_name: place.new_package_name.to_owned(),
            text: text.to_owned(),
            language: language.to_owned(),
        };
        Ok(set
            .map(|located| self.made(before, command, &located.mutation))
            .transpose()?)
    }

    /// Sets the name, the version or the date of the `Artifact` the
    /// evidence `evidence` cites (W53), a name in `language` (LG6). `None`
    /// when it was that already: nothing is recorded.
    ///
    /// # Errors
    ///
    /// What [`registers::set_artifact`] refuses; the document and the
    /// revision are then unchanged.
    pub fn set_evidence_artifact(
        &mut self,
        view: &View,
        evidence: &str,
        place: registers::ArtifactPlace<'_>,
        field: registers::ArtifactField,
        text: &str,
        language: Option<&str>,
    ) -> Result<Option<ChangeRecord>, LocationError> {
        let before = self.document.clone();
        // A version or a date is in no language.
        let language = language.filter(|_| field == registers::ArtifactField::Name);
        let set = registers::set_artifact(
            &mut self.document,
            view,
            evidence,
            place,
            field,
            text,
            language,
        )?;
        let command = Command::SetEvidenceArtifact {
            evidence: evidence.to_owned(),
            artifact: place.artifact.map(str::to_owned),
            new_package_name: place.new_package_name.to_owned(),
            field,
            text: text.to_owned(),
            language: language.map(str::to_owned),
        };
        Ok(set
            .map(|dated| self.made(before, command, &dated.mutation))
            .transpose()?)
    }

    /// The evidence `evidence` cites the `Artifact` or `Resource` `element`
    /// the file holds already (W101).
    ///
    /// # Errors
    ///
    /// What [`registers::cite`] refuses; the document and the revision are
    /// then unchanged.
    pub fn cite_evidence(
        &mut self,
        view: &View,
        evidence: &str,
        element: &str,
    ) -> Result<ChangeRecord, LocationError> {
        let before = self.document.clone();
        let citation = registers::cite(&mut self.document, view, evidence, element)?;
        let command = Command::CiteEvidence {
            evidence: evidence.to_owned(),
            element: element.to_owned(),
        };
        Ok(self.made(before, command, &citation.mutation)?)
    }

    /// The report `covering.artifact` covers an input at a version, in place
    /// of any other version of it, or stops covering it (W106). `None` when
    /// it was so already: nothing is recorded.
    ///
    /// # Errors
    ///
    /// What [`covers::set_covers`] refuses; the document and the revision
    /// are then unchanged.
    pub fn set_covers(
        &mut self,
        covering: Covering<'_>,
    ) -> Result<Option<ChangeRecord>, LocationError> {
        let before = self.document.clone();
        let set = covers::set_covers(&mut self.document, covering)?;
        let command = Command::SetCovers {
            artifact: covering.artifact.to_owned(),
            key: covering.key.to_owned(),
            name: covering.name.map(str::to_owned),
            language: covering.language.map(str::to_owned),
            version: covering.version.map(str::to_owned),
        };
        Ok(set
            .map(|cover| self.made(before, command, &cover.mutation))
            .transpose()?)
    }

    /// The evidence `evidence` stops citing the `Artifact` or `Resource`
    /// `element`, which stays in the file (W104).
    ///
    /// # Errors
    ///
    /// What [`registers::stop_citing`] refuses; the document and the
    /// revision are then unchanged.
    pub fn stop_citing(
        &mut self,
        view: &View,
        evidence: &str,
        element: &str,
    ) -> Result<ChangeRecord, LocationError> {
        let before = self.document.clone();
        let uncited = registers::stop_citing(&mut self.document, view, evidence, element)?;
        let command = Command::StopCiting {
            evidence: evidence.to_owned(),
            element: element.to_owned(),
        };
        Ok(self.made(before, command, &uncited.mutation)?)
    }

    /// Removes the `Resource` `resource`, which nothing cites, with what it
    /// holds (W52).
    ///
    /// # Errors
    ///
    /// What [`registers::remove_resource`] refuses; the document and the
    /// revision are then unchanged.
    pub fn remove_resource(&mut self, resource: &str) -> Result<ChangeRecord, LocationError> {
        let before = self.document.clone();
        let mutation = registers::remove_resource(&mut self.document, resource)?;
        let command = Command::RemoveResource {
            resource: resource.to_owned(),
        };
        Ok(self.made(before, command, &mutation)?)
    }

    /// Removes the `Artifact` `artifact`, which nothing cites, with what it
    /// holds (W103, #1380).
    ///
    /// # Errors
    ///
    /// What [`registers::remove_artifact`] refuses; the document and the
    /// revision are then unchanged.
    pub fn remove_artifact(&mut self, artifact: &str) -> Result<ChangeRecord, LocationError> {
        let before = self.document.clone();
        let mutation = registers::remove_artifact(&mut self.document, artifact)?;
        let command = Command::RemoveArtifact {
            artifact: artifact.to_owned(),
        };
        Ok(self.made(before, command, &mutation)?)
    }

    /// Rewrites each `href` of the document whose document part is one of
    /// `documents`' `from` to name its `to`, in every end that holds one, as
    /// one command undo takes back (module files plan SF8): what a save to
    /// another folder made, so that each still names the same file. `None`
    /// when none was rewritten: nothing is recorded.
    ///
    /// # Errors
    ///
    /// libSACM's refusal, as text; the document and the revision are then
    /// unchanged.
    pub fn relink(&mut self, documents: &[Relinked]) -> Result<Option<ChangeRecord>, String> {
        let before = self.document.clone();
        let mutation = match relinked(&mut self.document, documents) {
            Ok(Some(mutation)) => mutation,
            Ok(None) => return Ok(None),
            Err(error) => {
                self.document = before;
                return Err(error);
            }
        };
        let ids = |list: &[sacm::model::ElementId]| {
            list.iter()
                .map(|id| id.as_str().to_owned())
                .collect::<Vec<_>>()
        };
        let record = self.record(
            Command::Relink {
                documents: documents.to_vec(),
            },
            Vec::new(),
            ids(mutation.changed_ids()),
            Vec::new(),
        );
        Ok(Some(self.step(before, record)))
    }

    /// Replaces the document by `document`, the one a recovery copy kept, as
    /// one command that undo takes back (plan decision R5). `None` when the
    /// document is that already: nothing is recorded.
    ///
    /// The record lists the ids only one of the two documents has as created
    /// and deleted, and the ids both have as changed: an element is not
    /// compared with its namesake.
    pub fn restore(&mut self, document: Document) -> Option<ChangeRecord> {
        if document == self.document {
            return None;
        }
        let ids = |document: &Document| {
            document
                .elements()
                .map(|element| element.id().as_str().to_owned())
                .collect::<std::collections::BTreeSet<_>>()
        };
        let (old, new) = (ids(&self.document), ids(&document));
        let before = std::mem::replace(&mut self.document, document);
        self.keep_reserved();
        let record = self.record(
            Command::Restore,
            new.difference(&old).cloned().collect(),
            new.intersection(&old).cloned().collect(),
            old.difference(&new).cloned().collect(),
        );
        Some(self.step(before, record))
    }

    /// Records an applied command, which undo can take back to `before`.
    ///
    /// A command other than `usePattern` and `removePattern` that created,
    /// changed or deleted an element of a pattern package is taken back and
    /// refused, AF-EDIT-103 (TP14): the document is again `before`.
    fn made(
        &mut self,
        before: Document,
        command: Command,
        mutation: &sacm::edit::BatchMutation,
    ) -> Result<ChangeRecord, InPatternPackage> {
        self.made_giving(before, command, mutation, None)
    }

    /// [`Session::made`], giving `copy` last, the pattern package a use
    /// made or took (#881).
    fn made_giving(
        &mut self,
        before: Document,
        command: Command,
        mutation: &sacm::edit::BatchMutation,
        copy: Option<&str>,
    ) -> Result<ChangeRecord, InPatternPackage> {
        self.made_touched(before, command, Touched::of(mutation), copy)
    }

    /// [`Session::made_giving`], of what one or more batches of one command
    /// created, changed and deleted.
    fn made_touched(
        &mut self,
        before: Document,
        command: Command,
        mutation: Touched,
        copy: Option<&str>,
    ) -> Result<ChangeRecord, InPatternPackage> {
        let ids = |list: &[sacm::model::ElementId]| {
            list.iter()
                .map(|id| id.as_str().to_owned())
                .collect::<Vec<_>>()
        };
        if !matches!(
            command,
            Command::UsePattern { .. }
                | Command::RemovePattern { .. }
                | Command::Instantiate { .. }
        ) {
            let inside = |document: &Document, id: &sacm::model::ElementId| {
                af_terms::scope::pattern_package_id(document, id.as_str()).is_some()
            };
            let after = &self.document;
            let touched = mutation.created_ids().iter().any(|id| inside(after, id))
                || mutation
                    .changed_ids()
                    .iter()
                    .any(|id| inside(after, id) || inside(&before, id))
                || mutation.deleted_ids().iter().any(|id| inside(&before, id));
            if touched {
                self.document = before;
                return Err(InPatternPackage);
            }
        }
        let created = ids(mutation.created_ids());
        // R16: a placeholder is not drawn, so no command can name it, or its
        // tag, until a Goal takes it (W3), whose Claim it then is.
        let after = &self.document;
        let held = |id: &str| {
            after.get(id).is_some_and(|element| {
                std::iter::once(element)
                    .chain(element.parent())
                    .any(|element| gsn_view::holds_place(after, element.id().as_str()))
            })
        };
        let given = gsn_view::places_held(&before)
            .into_iter()
            .filter(|id| after.get(id).is_some() && !held(id))
            .map(str::to_owned)
            // What a pattern package a use made holds is left out (TP14):
            // a use made again on a case that holds the copy already makes
            // none of it. The copy itself is given last, whether the use
            // made it or took the one the case holds, so either gives as
            // many ids (AU2), and a later removePattern or usePattern of
            // the list naming it is given its id this time (#881).
            .chain(
                created
                    .iter()
                    .filter(|id| {
                        !held(id) && af_terms::scope::pattern_package_id(after, id).is_none()
                    })
                    .cloned(),
            )
            .chain(copy.map(str::to_owned))
            .collect();
        // What W106 makes, a list names by the input's key, never by id, and
        // makes only where the case has none: given, it would be another
        // number when another report covered the same first (AU2).
        let given = if matches!(command, Command::SetCovers { .. }) {
            Vec::new()
        } else {
            given
        };
        let record = self.record_given(
            command,
            created,
            ids(mutation.changed_ids()),
            ids(mutation.deleted_ids()),
            given,
        );
        Ok(self.step(before, record))
    }

    /// Keeps a command undo can take back to `before`; redo is cleared.
    fn step(&mut self, before: Document, record: ChangeRecord) -> ChangeRecord {
        self.undo.push(Undoable {
            before,
            record: record.clone(),
        });
        if self.limit.is_some_and(|limit| self.undo.len() > limit) {
            // The state before the oldest step left is the one it made.
            let dropped = self.undo.remove(0);
            self.base = dropped.record.revision;
        }
        self.redo.clear();
        record
    }

    /// Reserves `ids` in the document and in every state undo and redo
    /// return to, so that no command generates one of them, whether an
    /// element holds it now or not (libSACM's `Document::reserve_ids`): the
    /// ids a review names, which a new node must never take (#1094). A
    /// document the session takes whole, a recovery copy restored or a
    /// proposal accepted, is given them too. Cumulative: nothing reserved is
    /// given back. Not in the file: libSACM writes no reservation.
    pub fn reserve_ids<'a>(&mut self, ids: impl IntoIterator<Item = &'a str>) {
        let new: Vec<String> = ids
            .into_iter()
            .filter(|id| !self.reserved.contains(*id))
            .map(str::to_owned)
            .collect();
        if new.is_empty() {
            return;
        }
        let documents = std::iter::once(&mut self.document).chain(
            self.undo
                .iter_mut()
                .chain(self.redo.iter_mut())
                .map(|step| &mut step.before),
        );
        for document in documents {
            document.reserve_ids(new.iter().map(String::as_str));
        }
        self.reserved.extend(new);
    }

    /// Gives the document the session's reservations: one it took whole
    /// holds none of its own.
    fn keep_reserved(&mut self) {
        self.document
            .reserve_ids(self.reserved.iter().map(String::as_str));
    }

    /// The revision of the state before the oldest command undo can take
    /// back.
    pub fn base(&self) -> u32 {
        self.base
    }

    /// The record of the latest command undo can take back that created an
    /// element `id`: what made the element of that id the document holds,
    /// when it holds one; `None` when the state before the oldest command
    /// did.
    pub fn made_by(&self, id: &str) -> Option<&ChangeRecord> {
        self.undo
            .iter()
            .rev()
            .map(|step| &step.record)
            .find(|record| record.created.iter().any(|created| created == id))
    }

    /// The revision undo would take back, if any.
    pub fn can_undo(&self) -> Option<u32> {
        self.undo.last().map(|step| step.record.revision)
    }

    /// The revision redo would make again, if any.
    pub fn can_redo(&self) -> Option<u32> {
        self.redo.last().map(|step| step.record.revision)
    }

    /// The command [`Session::undo`] would take back.
    pub fn undo_command(&self) -> Option<&Command> {
        self.undo.last().map(|step| &step.record.command)
    }

    /// The command [`Session::redo`] would make again.
    pub fn redo_command(&self) -> Option<&Command> {
        self.redo.last().map(|step| &step.record.command)
    }

    /// Takes back the last command: the document is again what it was before
    /// it. `None` when there is nothing to undo.
    pub fn undo(&mut self) -> Option<ChangeRecord> {
        let step = self.undo.pop()?;
        let after = std::mem::replace(&mut self.document, step.before);
        let undone = &step.record;
        let record = self.record(
            Command::Undo {
                revision: undone.revision,
            },
            undone.deleted.clone(),
            undone.changed.clone(),
            undone.created.clone(),
        );
        self.redo.push(Undoable {
            before: after,
            record: step.record,
        });
        Some(record)
    }

    /// Makes again the last command undo took back. `None` when there is
    /// nothing to redo.
    pub fn redo(&mut self) -> Option<ChangeRecord> {
        let step = self.redo.pop()?;
        let before = std::mem::replace(&mut self.document, step.before);
        let redone = &step.record;
        let record = self.record(
            Command::Redo {
                revision: redone.revision,
            },
            redone.created.clone(),
            redone.changed.clone(),
            redone.deleted.clone(),
        );
        self.undo.push(Undoable {
            before,
            record: step.record,
        });
        Some(record)
    }

    /// Gives the document the next revision and keeps the record of the
    /// command that made it.
    fn record(
        &mut self,
        command: Command,
        created: Vec<String>,
        changed: Vec<String>,
        deleted: Vec<String>,
    ) -> ChangeRecord {
        let given = created.clone();
        self.record_given(command, created, changed, deleted, given)
    }

    /// [`Session::record`], giving a later command `given` to name.
    fn record_given(
        &mut self,
        command: Command,
        created: Vec<String>,
        changed: Vec<String>,
        deleted: Vec<String>,
        given: Vec<String>,
    ) -> ChangeRecord {
        self.revision += 1;
        let record = ChangeRecord {
            revision: self.revision,
            command,
            given,
            created,
            changed,
            deleted,
            origin: Origin::User,
        };
        self.records.push(record.clone());
        record
    }
}

/// What one command's batches created, changed and deleted, each id once:
/// one changed after it was created is created.
struct Touched {
    created: Vec<sacm::model::ElementId>,
    changed: Vec<sacm::model::ElementId>,
    deleted: Vec<sacm::model::ElementId>,
}

impl Touched {
    fn of(mutation: &sacm::edit::BatchMutation) -> Self {
        Self {
            created: mutation.created_ids().to_vec(),
            changed: mutation.changed_ids().to_vec(),
            deleted: mutation.deleted_ids().to_vec(),
        }
    }

    /// With what the later batch `mutation` touched.
    fn and(&mut self, mutation: &sacm::edit::BatchMutation) {
        for id in mutation.created_ids() {
            if !self.created.contains(id) {
                self.created.push(id.clone());
            }
        }
        for id in mutation.changed_ids() {
            if !self.created.contains(id) && !self.changed.contains(id) {
                self.changed.push(id.clone());
            }
        }
        for id in mutation.deleted_ids() {
            self.changed.retain(|each| each != id);
            // Made and taken away in one command: neither, to its record.
            let made = self.created.len();
            self.created.retain(|each| each != id);
            if made == self.created.len() && !self.deleted.contains(id) {
                self.deleted.push(id.clone());
            }
        }
    }

    fn created_ids(&self) -> &[sacm::model::ElementId] {
        &self.created
    }

    fn changed_ids(&self) -> &[sacm::model::ElementId] {
        &self.changed
    }

    fn deleted_ids(&self) -> &[sacm::model::ElementId] {
        &self.deleted
    }
}

/// SF8: rewrites in `document` each `href` whose document part is a `from`
/// of `documents` to name its `to`, keeping its type and fragment, in every
/// end of every element, as one batch. `None` when there was none to
/// rewrite. A proxy's `href`, which no edit changes, is left as it is: the
/// shell checks the file written names no `from` any more.
///
/// # Errors
///
/// libSACM's refusal, as text.
pub fn relinked(
    document: &mut Document,
    documents: &[Relinked],
) -> Result<Option<sacm::edit::BatchMutation>, String> {
    use sacm::edit::SetReferences;
    use sacm::model::{Href, ReferenceEnd};
    let to = |href: &Href| -> Option<Result<Href, String>> {
        let relinked = documents.iter().find(|each| each.from == href.document())?;
        // The type, if any, before the URI reference, as written.
        let typed = &href.as_str()[..href.as_str().len() - href.uri().len()];
        Some(
            Href::new(&format!("{typed}{}#{}", relinked.to, href.fragment()))
                .map_err(|error| error.to_string()),
        )
    };
    let mut sets: Vec<SetReferences> = Vec::new();
    for element in document.elements() {
        for &end in ReferenceEnd::ALL {
            let hrefs = element.hrefs(end);
            if !hrefs.iter().any(|href| to(href).is_some()) {
                continue;
            }
            let rewritten = hrefs
                .iter()
                .map(|href| to(href).unwrap_or_else(|| Ok(href.clone())))
                .collect::<Result<Vec<_>, _>>()?;
            sets.push(
                SetReferences::new(element.id().clone(), end, element.references(end).to_vec())
                    .with_hrefs(rewritten),
            );
        }
    }
    if sets.is_empty() {
        return Ok(None);
    }
    sacm::edit::batch(document, |tx| -> Result<(), sacm::edit::BatchError> {
        for set in sets {
            tx.apply(set)?;
        }
        Ok(())
    })
    .map(Some)
    .map_err(|error| error.to_string())
}
