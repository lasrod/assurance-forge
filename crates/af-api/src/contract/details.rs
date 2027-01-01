//! One element, or one relationship, as Element Properties shows it.

use crate::contract::choices::RemovalCiter;
use crate::contract::diagram::{EdgeKind, MultiplicityKind};
use crate::contract::languages::LangText;
use serde::{Deserialize, Serialize};
#[cfg(feature = "typescript")]
use ts_rs::TS;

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
    /// It challenges something: a challenge line leaves it (E5; GSN v3
    /// §1:6.2), which makes a Goal a counter goal and a Solution counter
    /// evidence (#2018).
    pub counter: bool,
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
    /// Where its module is in a module of modules: the modules it may be
    /// public in, its own first, then each around it (W107, GSN v3
    /// §1:4.6.5). Empty for any other node, whose one module is what
    /// `public` and the rest say.
    pub public_in: Vec<PublicModule>,
}

/// A module a node may be public in: its own, or one around it, whose
/// interface promotes what the module in it publishes (W107).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct PublicModule {
    /// The SACM id of the argument package: what `setPublic` names.
    pub module: String,
    /// Its module identifier (MX5).
    pub identifier: String,
    /// An interface of this module publishes the node (R26).
    pub public: bool,
    /// Why that cannot be changed, as `publicRefusal` says it. Null when it
    /// can.
    pub refusal: Option<String>,
    /// With `AF-EDIT-072`, the away elements that refuse it.
    pub cited_by: Vec<RemovalCiter>,
    /// Each module that publishing it here gives its first interface, as
    /// `publicNarrowing`: this one, and those in it that do not publish the
    /// node yet.
    pub narrowing: Vec<PublicNarrowing>,
    /// The identifier of each module that shares everything again when the
    /// node is no longer public here, as `publicWidening`.
    pub widening: Vec<String>,
    /// The away elements that cite what is not public once the node is no
    /// longer public here, and did not before (AF-GSN-016).
    pub unpublished: Vec<RemovalCiter>,
    /// The identifiers of the goal's context promoted, or no longer
    /// promoted, with it.
    pub with: Vec<String>,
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
    /// The module references whose goals this changes (V16), to it, to a
    /// module in it or to one around it, in the order the diagram draws them.
    pub references: Vec<RemovalCiter>,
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
    /// The SACM ids of the goals it stands for (V16), in the diagram's
    /// order: those the module's interface publishes, else its top goals.
    pub goals: Vec<String>,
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
    /// Its description, in each language the file holds it in (W109), as a
    /// node's `statement_texts`; no values when it has none. In its
    /// properties only: GSN draws none.
    pub description_texts: LangText,
    /// Why its description cannot be written: `AF-EDIT-126` in a file open
    /// read-only, `AF-EDIT-011` for a line of a pattern's copy; null when it
    /// can be.
    pub description_refusal: Option<String>,
    /// Why its declaration cannot be cleared, set back to `asserted` (W89):
    /// `AF-EDIT-116` for one declared `defeated`, `AF-EDIT-121` for one
    /// declared `asCited` or a citation, `AF-EDIT-015` when it would hide
    /// a held place, `AF-EDIT-011` for a line the case's diagram does not
    /// draw, as one of a pattern's copy; null when it can be, or is
    /// `asserted` already.
    pub clear_refusal: Option<String>,
}

/// What the details panel shows for a line of the architecture view shown
/// (#1684): derived as the view is, and read only (CA13). It is of no SACM
/// element, but sums up what runs between two modules (CA10).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct ModuleLine {
    /// The line's id in the diagram.
    pub id: String,
    pub from: ModuleLineEnd,
    pub to: ModuleLineEnd,
    /// What runs from `from` to `to`.
    pub forward: ModuleRelation,
    /// What runs from `to` back to `from`; null when nothing does.
    pub backward: Option<ModuleRelation>,
}

/// An end of a line of the architecture view.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct ModuleLineEnd {
    /// The SACM id of the module or contract module.
    pub id: String,
    /// Its identifier (MX5).
    pub identifier: String,
    /// The identifiers of its interfaces the line goes through (CA11).
    pub interfaces: Vec<String>,
}

/// What runs one way between two modules (GSN v3 Table 1:4-4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub enum ModuleRelation {
    /// ModuleSupportedBy.
    SupportedBy,
    /// ModuleInContextOf.
    InContextOf,
    /// The composite: both.
    Composite,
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
    /// It names a reasoning the diagram does not show at it, which would go
    /// with it unseen: `HeldLine.hidden`.
    Reasoning,
}

/// An element a line refers to that the diagram does not show there.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(TS))]
#[serde(rename_all = "camelCase")]
pub struct HiddenElement {
    /// Its SACM id.
    pub id: String,
    /// What the diagram shows for it where it draws it: its identifier, or
    /// its SACM id. For one it draws nowhere, its identifier; with none, its
    /// name, and with neither, its SACM id.
    pub identifier: String,
    /// What it is; null for what is no GSN element.
    pub kind: Option<NodeKind>,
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
    /// node it supports or is context of. For a challenge refused for its
    /// reasoning, the counter goal or counter evidence.
    pub from: String,
    /// The identifiers of the nodes its lines go to, its premises or
    /// context, in its order; for such a challenge, what it challenges: a
    /// node, or a line by its ends, as `(G1 – G2)`.
    pub to: Vec<String>,
    /// With `reasoning`, the element it names; null otherwise.
    pub hidden: Option<HiddenElement>,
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

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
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
