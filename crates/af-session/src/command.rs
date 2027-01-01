//! The commands: each change a user or an agent makes of a case, as it is
//! recorded, sent and made again.

use af_gsn::ElementKind;
use af_gsn::commands::{AcpKind, TextField};
use af_gsn::pattern::PatternTopic;
use af_gsn::view::MultiplicityKind;
use af_registers::edit as registers;
use af_terms::edit::TermField;
use sacm::model::{Document, ElementKind as SacmKind};
use std::collections::HashMap;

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
/// at least for any other (AF-EDIT-115); one its own ball leaves out, or
/// gives no instance, does not count. A choice inside a solid ball's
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
    /// Set the identifier, name or statement of the node `element` to `text`;
    /// or, with `field` `Statement`, the description of the relationship
    /// `element`, one a line is drawn for, which no diagram draws.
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
    /// Only a proposal or a recovery copy kept from before #2017 holds one:
    /// SACM 2.3's text allows one description (SACM-MULT-001), so nothing
    /// offers it, and it is not in what `propose` takes.
    #[schemars(skip)]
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
        /// The language `newPackageName` is written in: English or the case's
        /// second language, as `setText`'s (AF-EDIT-127); English when left
        /// out.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[schemars(with = "String")]
        new_package_language: Option<String>,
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
    /// naming the instance (T7), one in the confidence argument of an
    /// assurance claim point too, which each instance of its line gets its
    /// own of (W108); `choices` each choice's answer, the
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
    /// it is on. The assurance claim points on its lines go with it, each
    /// instance of a line getting its own with its confidence argument (W108).
    /// `language` is the one the texts are read in; they are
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
    /// is read there alone, and recorded only where read. In a contract
    /// module, only an away element joined to nothing, under an away goal
    /// there: an away goal in support, an away context, assumption or
    /// justification as context.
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
    /// Mark the Goal or Strategy `element` undeveloped, or clear the mark.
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
    /// MX16): a citation of it in its module's interface. `module` names
    /// the module to do so in: the node's own, or a module of modules
    /// around it, whose interface then promotes it (GSN v3 1:4.6.5; W107).
    SetPublic {
        element: String,
        /// True makes it public; false clears the mark.
        public: bool,
        /// The SACM id of the module, the node's own or one around it
        /// (AF-EDIT-144 otherwise). True publishes the node there and in
        /// every module between, and with a goal promoted so its context.
        /// False stops that there and in every module around it. Without
        /// it, true is the node's own module, and false every module.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[schemars(with = "String")]
        module: Option<String>,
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
    /// `packageName`. Where another module has that name, it is refused with
    /// AF-EDIT-059, but one that ends in the number of an assurance claim
    /// point, such as `Confidence ACP1`, gives way to the next free one.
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
        /// The language `newPackageName` is written in: English or the case's
        /// second language, as `setText`'s (AF-EDIT-127); English when left
        /// out.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[schemars(with = "String")]
        new_package_language: Option<String>,
        /// Its full name, where `text` is an abbreviation; empty for none.
        #[serde(default)]
        name: String,
        /// The term as the statements write it, found in them as written.
        text: String,
        /// What the term means, in `language`; left out for none.
        #[serde(default, skip_serializing_if = "String::is_empty")]
        definition: String,
        /// The language `definition` is written in: English or the case's
        /// second language, as `setText`'s (AF-EDIT-127); English when left
        /// out.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[schemars(with = "String")]
        language: Option<String>,
        /// The SACM ids of its categories, in order, an id given twice kept
        /// once; left out for none. Each must be a category (AF-TERM-006).
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        categories: Vec<String>,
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
    /// Add a glossary, an empty terminology package, named `name`, beside
    /// those the case has (W110). Its terms and categories are then added
    /// with `addTerm` and `addCategory`, naming it as their package.
    AddGlossary {
        /// Its name, held without the space around it. An empty one
        /// (AF-TERM-014) and one another glossary of the case has
        /// (AF-TERM-013) are refused.
        name: String,
        /// The language the name is written in (LG6): English or the case's
        /// second language; any other is refused (AF-EDIT-127). Absent,
        /// English.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[schemars(with = "String")]
        language: Option<String>,
    },
    /// Rename the glossary `element`, a terminology package of the case
    /// (W111), which `case_overview` lists among the packages. Any other
    /// element is refused (AF-TERM-007).
    SetGlossaryName {
        element: String,
        /// The new name, held without the space around it. Among the
        /// refusals: an empty name (AF-TERM-014), one another glossary of
        /// the case has (AF-TERM-013), and a name held as an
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
    /// Add a category named `name`, placed as a term is (W42).
    AddCategory {
        /// The SACM id of the terminology package to add it to; when null,
        /// the file's one, refused when it has several (AF-TERM-008), or a
        /// new one when it has none.
        package: Option<String>,
        /// The name of the terminology package made for it when the file
        /// has none.
        new_package_name: String,
        /// The language `newPackageName` is written in: English or the case's
        /// second language, as `setText`'s (AF-EDIT-127); English when left
        /// out.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[schemars(with = "String")]
        new_package_language: Option<String>,
        name: String,
        /// The language the name is written in (LG6): English or the case's
        /// second language; any other is refused (AF-EDIT-127). Absent,
        /// English.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[schemars(with = "String")]
        language: Option<String>,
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
        /// The language `newPackageName` is written in: English or the case's
        /// second language, as `setText`'s (AF-EDIT-127); English when left
        /// out.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[schemars(with = "String")]
        new_package_language: Option<String>,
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
    /// Set the name, the version, the date, the owner (the person or team
    /// responsible for it) or the approval status (any words, such as Draft,
    /// In review, Approved or Released) of the `Artifact` `artifact` the
    /// evidence `evidence` cites, or of the only one it cites, or of a
    /// new one when it cites none, which then holds that alone; an empty
    /// text clears it, and never removes the `Artifact` (W53, W112). Give
    /// an owner or a status only as the document says it. The name
    /// says which document is cited ("Brake test report"), and is never
    /// the Solution's own name copied.
    SetEvidenceArtifact {
        evidence: String,
        artifact: Option<String>,
        /// The name of the `ArtifactPackage` made when the file has none.
        new_package_name: String,
        /// The language `newPackageName` is written in: English or the case's
        /// second language, as `setText`'s (AF-EDIT-127); English when left
        /// out.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[schemars(with = "String")]
        new_package_language: Option<String>,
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
        /// give the language it is written in. Not used for the other
        /// fields.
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
    /// false. In a contract module, `module` names the module whose
    /// interface the away element cites through, one taking part in the
    /// contract: two may publish the same element, a module's and that of a
    /// module around it. Without it, the first that does; with one that
    /// does not publish it, AF-EDIT-085. It is read there alone, and
    /// recorded only where read.
    AddAway {
        parent: String,
        kind: ElementKind,
        cites: String,
        as_context: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[schemars(with = "String")]
        module: Option<String>,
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
    /// SF8). Made by the save alone, never from a record, and no step undo
    /// takes back: the documents undo and redo return to are rewritten with
    /// it (#1765).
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

    /// The language of the name the command gives a glossary or an artifact
    /// package it makes where the file has none, when it says one (#1772).
    pub fn package_language_mut(&mut self) -> Option<&mut String> {
        match self {
            Command::DeclareParameter {
                new_package_language,
                ..
            }
            | Command::AddTerm {
                new_package_language,
                ..
            }
            | Command::AddCategory {
                new_package_language,
                ..
            }
            | Command::SetEvidenceLocation {
                new_package_language,
                ..
            }
            | Command::SetEvidenceArtifact {
                new_package_language,
                ..
            } => new_package_language.as_mut(),
            _ => None,
        }
    }

    /// The kind of the package the command makes on `document` and names
    /// itself, as it has none: a glossary (W40, W79) or an artifact package
    /// (W45, W53). `None` when it makes none: the name it gives, and the
    /// language of it, are then not used, whatever they say (#1772).
    pub fn package_made(&self, document: &Document) -> Option<SacmKind> {
        let none = |kind: SacmKind| {
            !document.elements().any(|element| {
                // What a pattern's copy holds is the pattern's (TP5, TP14).
                element.kind() == kind
                    && af_terms::scope::pattern_package_of(document, element).is_none()
            })
        };
        let kind = match self {
            Command::DeclareParameter { .. }
            | Command::AddTerm { package: None, .. }
            | Command::AddCategory { package: None, .. } => SacmKind::TerminologyPackage,
            // An empty text clears, and makes nothing.
            Command::SetEvidenceLocation { text, .. }
            | Command::SetEvidenceArtifact { text, .. }
                if !text.trim().is_empty() =>
            {
                SacmKind::ArtifactPackage
            }
            _ => return None,
        };
        none(kind).then_some(kind)
    }

    /// The language the command writes a text in (LG7 of
    /// `docs/roadmap/languages.md`): `setText`'s but for an identifier,
    /// `setPatternText`'s but for the identifier and the version,
    /// `setTermText`'s for a name or a definition, `addTerm`'s when it names
    /// one, `setEvidenceLocation`'s,
    /// and `addGlossary`'s, `setGlossaryName`'s, `setCategoryName`'s and
    /// `setCaseName`'s when they name one. `None` for a command that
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
            // A new term's definition (#1586).
            Command::AddTerm {
                language: Some(language),
                ..
            } => Some(language),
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
            | Command::AddGlossary {
                language: Some(language),
                ..
            }
            | Command::AddCategory {
                language: Some(language),
                ..
            }
            | Command::SetGlossaryName {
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
            | Command::SetGlossaryName { element, .. }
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
            | Command::SetGlossaryName { element, .. }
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
            Command::AddAway {
                parent,
                cites,
                module,
                ..
            } => std::iter::once(parent)
                .chain((!cites.contains('#')).then_some(cites))
                .chain(module)
                .collect(),
            Command::AddModuleReference { parent, module, .. } => vec![parent, module],
            Command::AddModule { beside, .. } => beside.iter_mut().collect(),
            Command::AddModuleInside { inside, .. } => vec![inside],
            Command::AddContractModule { participants, .. } => participants.iter_mut().collect(),
            Command::SetPublic {
                element, module, ..
            } => std::iter::once(element).chain(module).collect(),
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
            Command::AddTerm {
                package,
                categories,
                ..
            } => package.iter_mut().chain(categories).collect(),
            Command::AddCategory { package, .. } => package.iter_mut().collect(),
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
            | Command::AddGlossary { .. }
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
