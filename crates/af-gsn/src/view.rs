//! The GSN view of a SACM document.
//!
//! [`view`] reads a [`Document`] and answers what the diagram draws: nodes,
//! edges, the elements it does not place, and a code for everything it draws
//! differently from the file or not at all. It follows the reading rules in
//! `docs/standards/sacm-gsn-mapping.md`, whose ids (R1 to R31, E1 to E13, T1 to
//! T4) the comments here cite. It never changes the document.
//!
//! Every argument element appears in the view exactly once (plan decision D4):
//! as a [`Node`], as the relationship of one or more [`Edge`]s, or as an
//! [`Unplaced`] item.

use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::sync::OnceLock;

use sacm::model::{
    AssertionDeclaration, Document, ElementId, ElementKind as SacmKind, MetamodelPackage,
    ReferenceEnd, SacmElement,
};

use crate::ElementKind;

/// What the view sends for a case it draws differently from the file, or does
/// not draw. The frontend words it; the core sends only the code and its ids.
/// AF-VIEW-007 and AF-VIEW-011 are free and not used again: the mapping record
/// says what they were.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Code {
    /// AF-VIEW-001: a recorded GSN type was not used (R1).
    RecordedTypeNotUsed,
    /// AF-VIEW-002: a Claim's declaration leaves its GSN type unknown (R7):
    /// declared `asCited` without being a citation, or defeated with no
    /// record of the declaration it replaced, which is drawn neutral with
    /// the cross (DF3).
    DeclarationHasNoShape,
    /// AF-VIEW-003: an ArtifactReference is neither plainly evidence nor plainly context (R11).
    ArtifactReferenceNotPlaced,
    /// AF-VIEW-004: a citation that is not an away element: of an element
    /// of its own argument package, or a cited relationship (R12, R22, E9).
    Citation,
    /// AF-VIEW-005: an abstract (uninstantiated) relationship, which the
    /// diagram does not mark (R13). A node's mark is drawn: a node sends no
    /// code for it.
    UninstantiatedNotDrawn,
    /// AF-VIEW-006: an element kind this step does not draw (R14, R15).
    KindNotDrawn,
    /// AF-VIEW-008: a relationship's declaration is not drawn (E6).
    RelationshipDeclarationNotDrawn,
    /// AF-VIEW-009: a relationship end, or a reasoning, that cannot be placed (E5, E7, E8).
    EndNotPlaced,
    /// AF-VIEW-010: a relationship between artifacts, not drawn (E10).
    ArtifactRelationshipNotDrawn,
    /// AF-VIEW-012: an assertion's `metaClaim` link is not drawn (E11).
    MetaClaimNotDrawn,
    /// AF-VIEW-013: a Strategy's `structure` link is not drawn (E12).
    StructureNotDrawn,
    /// AF-VIEW-014: the place a Strategy's first Goal will take, held for
    /// SACM and not drawn (R16).
    Placeholder,
    /// AF-VIEW-015: a confidence Claim an ACP shows as its description, not
    /// drawn as a node (R17).
    AcpDescription,
    /// AF-VIEW-016: a multiplicity tag that is not drawn: its value is not
    /// `many` or `optional`, or no `SupportedBy` or `InContextOf` line
    /// reaches its element (R18).
    MultiplicityNotDrawn,
    /// AF-VIEW-017: a multiplicity tag on an element several `SupportedBy`
    /// or `InContextOf` lines reach, which cannot say which line it
    /// decorates: no ball is drawn (R18).
    MultiplicityAmbiguous,
    /// AF-VIEW-018: a multiplicity label tag that is not drawn: the element
    /// has no solid ball, or the tag names no one implementation constraint
    /// of the element (R18).
    MultiplicityLabelNotDrawn,
    /// AF-VIEW-019: a citation that is no away element: it names nothing,
    /// an element the view does not draw, an element of a kind no away
    /// element repeats, an ordinary away element, or a chain of interface
    /// citations that returns (R22).
    NotAway,
    /// AF-VIEW-020: a citation by `href` of an element of another file
    /// that is not read: the user has not chosen to read it in this
    /// opening, or its reference is not relative to the case's folder
    /// (R21; module files plan SF3).
    CitesAnotherFile,
    /// AF-VIEW-021: a citation whose declaration is neither `asCited` nor
    /// the kind of the element it cites (R23).
    AwayDeclaration,
    /// AF-VIEW-022: a contract reference, drawn, whose contract module the
    /// view does not draw, so it does not open (R28): an
    /// `ArgumentPackageBinding` held in an `ArgumentPackageInterface`, an
    /// `AssuranceCasePackageInterface` or an `AssuranceCasePackageBinding`,
    /// whose elements R15 still keeps out.
    /// Narrowed on 6 December 2026 (contracts plan K1): every other binding
    /// is a contract module, drawn and opened (R30).
    ContractNotDrawn,
    /// AF-VIEW-023: a to-be-supported-by-contract tag that is not drawn: its
    /// element is not a Goal declared `needsSupport`, it is a counter goal,
    /// or a value of the tag is not `true` (R29).
    ContractMarkNotDrawn,
    /// AF-VIEW-024: a role tag `Choice` where no choice is drawn: its
    /// element is not an `ArgumentReasoning` the view would draw as a
    /// Strategy, or another of its role tags says something else (R37).
    ChoiceNotDrawn,
    /// AF-VIEW-025: a choice's `lowerBound` or `upperBound` tag that is not
    /// what its label says: the diamond is drawn with its label, and the
    /// tags are kept as the file has them (R37).
    ChoiceBoundsDiffer,
    /// AF-VIEW-026: a citation by `href` of an element of a linked file
    /// that could not be read: not there, outside the folders allowed, not
    /// readable or not SACM 2.3 (R21; module files plan SF3).
    LinkedFileNotRead,
    /// AF-VIEW-027: a citation by `href` of an id the linked file, read,
    /// does not hold (R21; module files plan SF3).
    LinkedElementMissing,
    /// AF-VIEW-028: a GSN Metamodel Context, which has no SACM 2.3 class
    /// (mapping table, `[N]`): kept as preserved content, drawn neutral
    /// with its text (GSN Metamodel files plan GM3).
    GsnContext,
    /// AF-VIEW-029: a GSN Metamodel Choice, which has no SACM 2.3 class
    /// (`[G]`): drawn neutral with its text (GM3), not as the choice the
    /// editor writes (R37).
    GsnChoice,
    /// AF-VIEW-030: a GSN Metamodel AwayContext, whose SACM class is
    /// contested (`[G]`): drawn neutral with its text (GM3).
    GsnAwayContext,
    /// AF-VIEW-031: an undeveloped tag that is not drawn: its element is
    /// not drawn as a Strategy, or a value of the tag is not `true` (R39).
    UndevelopedMarkNotDrawn,
}

impl Code {
    /// Every code, in the order of the mapping record's table.
    pub const ALL: [Code; 29] = [
        Code::RecordedTypeNotUsed,
        Code::DeclarationHasNoShape,
        Code::ArtifactReferenceNotPlaced,
        Code::Citation,
        Code::UninstantiatedNotDrawn,
        Code::KindNotDrawn,
        Code::RelationshipDeclarationNotDrawn,
        Code::EndNotPlaced,
        Code::ArtifactRelationshipNotDrawn,
        Code::MetaClaimNotDrawn,
        Code::StructureNotDrawn,
        Code::Placeholder,
        Code::AcpDescription,
        Code::MultiplicityNotDrawn,
        Code::MultiplicityAmbiguous,
        Code::MultiplicityLabelNotDrawn,
        Code::NotAway,
        Code::CitesAnotherFile,
        Code::AwayDeclaration,
        Code::ContractNotDrawn,
        Code::ContractMarkNotDrawn,
        Code::ChoiceNotDrawn,
        Code::ChoiceBoundsDiffer,
        Code::LinkedFileNotRead,
        Code::LinkedElementMissing,
        Code::GsnContext,
        Code::GsnChoice,
        Code::GsnAwayContext,
        Code::UndevelopedMarkNotDrawn,
    ];

    /// The code as the mapping record writes it, such as `AF-VIEW-001`.
    pub fn as_str(self) -> &'static str {
        match self {
            Code::RecordedTypeNotUsed => "AF-VIEW-001",
            Code::DeclarationHasNoShape => "AF-VIEW-002",
            Code::ArtifactReferenceNotPlaced => "AF-VIEW-003",
            Code::Citation => "AF-VIEW-004",
            Code::UninstantiatedNotDrawn => "AF-VIEW-005",
            Code::KindNotDrawn => "AF-VIEW-006",
            Code::RelationshipDeclarationNotDrawn => "AF-VIEW-008",
            Code::EndNotPlaced => "AF-VIEW-009",
            Code::ArtifactRelationshipNotDrawn => "AF-VIEW-010",
            Code::MetaClaimNotDrawn => "AF-VIEW-012",
            Code::StructureNotDrawn => "AF-VIEW-013",
            Code::Placeholder => "AF-VIEW-014",
            Code::AcpDescription => "AF-VIEW-015",
            Code::MultiplicityNotDrawn => "AF-VIEW-016",
            Code::MultiplicityAmbiguous => "AF-VIEW-017",
            Code::MultiplicityLabelNotDrawn => "AF-VIEW-018",
            Code::NotAway => "AF-VIEW-019",
            Code::CitesAnotherFile => "AF-VIEW-020",
            Code::AwayDeclaration => "AF-VIEW-021",
            Code::ContractNotDrawn => "AF-VIEW-022",
            Code::ContractMarkNotDrawn => "AF-VIEW-023",
            Code::ChoiceNotDrawn => "AF-VIEW-024",
            Code::ChoiceBoundsDiffer => "AF-VIEW-025",
            Code::LinkedFileNotRead => "AF-VIEW-026",
            Code::LinkedElementMissing => "AF-VIEW-027",
            Code::GsnContext => "AF-VIEW-028",
            Code::GsnChoice => "AF-VIEW-029",
            Code::GsnAwayContext => "AF-VIEW-030",
            Code::UndevelopedMarkNotDrawn => "AF-VIEW-031",
        }
    }
}

/// A code about one element, and for an end that cannot be placed, the id
/// that end names (which may name no element).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finding {
    pub code: Code,
    /// The SACM id of the element or relationship the code is about.
    pub element: String,
    /// The id an end or reasoning names, for [`Code::EndNotPlaced`].
    pub end: Option<String>,
}

/// What a node is drawn as.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum NodeKind {
    Goal,
    Strategy,
    Solution,
    Context,
    Assumption,
    Justification,
    /// A module reference (GSN v3 Table 1:4-1): an `ArtifactReference` that
    /// names one `ArgumentPackage`, standing for the whole argument of that
    /// module (R27; modular plan MX17).
    ModuleReference,
    /// A contract reference (GSN v3 Table 1:4-1): an `ArtifactReference`
    /// that names one `ArgumentPackageBinding`, a contract module (R28;
    /// MX17).
    ContractReference,
    /// GSN's choice (GSN v3 Table 1:3-1, Figure 1:3-1): a solid diamond
    /// between a Goal and its alternatives, with its optional label "m of
    /// n", the node's statement. An `ArgumentReasoning` tagged
    /// `assuranceForge.gsn.role` = `Choice`, the reasoning of the inference
    /// whose sources are the alternatives (R37; pattern plan PT10 b).
    Choice,
    /// A neutral shape: the file does not say which GSN element it is, or
    /// says something this step does not draw. A [`Finding`] says which.
    Neutral,
    /// A module symbol of the architecture view (GSN v3 Table 1:4-3;
    /// contracts plan CA9): an argument package. Only
    /// [`crate::architecture`] makes one; the GSN view never does.
    Module,
    /// A contract symbol of the architecture view, in its full form (Table
    /// 1:4-3, CA9): a contract module (R30). Only [`crate::architecture`]
    /// makes one.
    Contract,
}

impl NodeKind {
    /// The GSN element kind, or `None` for [`NodeKind::Neutral`] and for a
    /// module or contract reference, which is none of the six core kinds.
    pub fn element_kind(self) -> Option<ElementKind> {
        match self {
            NodeKind::Goal => Some(ElementKind::Goal),
            NodeKind::Strategy => Some(ElementKind::Strategy),
            NodeKind::Solution => Some(ElementKind::Solution),
            NodeKind::Context => Some(ElementKind::Context),
            NodeKind::Assumption => Some(ElementKind::Assumption),
            NodeKind::Justification => Some(ElementKind::Justification),
            NodeKind::ModuleReference
            | NodeKind::ContractReference
            | NodeKind::Choice
            | NodeKind::Neutral
            | NodeKind::Module
            | NodeKind::Contract => None,
        }
    }

    /// A module or contract reference (R27, R28).
    pub fn is_reference(self) -> bool {
        matches!(
            self,
            NodeKind::ModuleReference | NodeKind::ContractReference
        )
    }

    fn from_element_kind(kind: ElementKind) -> Self {
        match kind {
            ElementKind::Goal => NodeKind::Goal,
            ElementKind::Strategy => NodeKind::Strategy,
            ElementKind::Solution => NodeKind::Solution,
            ElementKind::Context => NodeKind::Context,
            ElementKind::Assumption => NodeKind::Assumption,
            ElementKind::Justification => NodeKind::Justification,
        }
    }
}

/// A node of the diagram: one `Claim`, `ArgumentReasoning` or `ArtifactReference`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Node {
    /// The SACM id.
    pub id: String,
    pub kind: NodeKind,
    /// The undeveloped decorator: of a Goal, declared `needsSupport` (R3);
    /// of a Strategy, tagged `assuranceForge.gsn.undeveloped` = `true`
    /// (R39). Never set together with `supported_by_contract`, a Goal's: the
    /// two share the declaration `needsSupport`.
    pub undeveloped: bool,
    /// The to-be-supported-by-contract decorator (R29; GSN v3 Table 1:4-1;
    /// modular plan MX18): a Goal declared `needsSupport` and tagged
    /// `assuranceForge.gsn.supportedByContract` = `true`, whose support is
    /// to come from another module by a contract not yet named. Drawn
    /// instead of the undeveloped decorator, which it excludes.
    pub supported_by_contract: bool,
    /// The uninstantiated decorator: the element is abstract (R13).
    pub uninstantiated: bool,
    /// GSN's defeated decorator, a cross over the node (GSN v3 §1:6.2.4,
    /// Table 1:6-1): a `Claim` declared `defeated` (DF3), or an away element
    /// of one, which shows the cited element's defeat (R19, DF7).
    pub defeated: bool,
    /// The GSN identifier (T1).
    pub identifier: String,
    /// The name drawn (T2): a term context's term's while it has none of
    /// its own (T4).
    pub name: Option<String>,
    /// The statement drawn (T3): a term context's term's definition while
    /// it has none of its own (T4).
    pub statement: Option<String>,
    /// The `lang` of the name drawn, which what shows it as text gives it
    /// (WCAG 3.1.2), as `af_terms::text::marked_language` says: `None` when
    /// it has none, which is read as English (#1307), or there is no name;
    /// `""` for a term's text, which is in no language (L8, LG7).
    pub name_language: Option<String>,
    /// The `lang` of the statement drawn: of the value read in the
    /// interface language (T3, LG5); `None` when it has none, read as
    /// English (#1307), or there is no statement; `""` for a term's text.
    pub statement_language: Option<String>,
    /// A term context (T4): the term it names, and which of the texts drawn
    /// are the term's; `None` for any other node.
    pub term: Option<TermContext>,
    /// In a package's diagram, the other argument package a node drawn
    /// there belongs to (A6 of the ACP plan); `None` for a node of the
    /// package shown, and in the whole case.
    pub elsewhere: Option<Elsewhere>,
    /// An away element (R19, R25): the element it repeats and the module it
    /// names. Its kind, identifier, name, statement and undeveloped mark
    /// are then the cited element's (MX3, MX4). `None` for any other node.
    pub away: Option<Away>,
    /// The public decorator (R26): an interface of its module cites it
    /// (GSN v3 §2:9.6.2; modular plan MX16).
    pub public: bool,
    /// A module or contract reference (R27, R28): what it names. Its
    /// identifier is then the module's or contract's (Table 1:4-1). `None`
    /// for any other node.
    pub reference: Option<Reference>,
    /// The contract module the node is held in (R30; contracts plan CA5):
    /// the SACM id of the `ArgumentPackageBinding` that is the nearest
    /// module holding it. `None` for a node of an argument package.
    pub contract: Option<String>,
    /// The module the node is held in, nearest first: the SACM id of an
    /// argument package, or of a contract module (R30); `None` when it is
    /// in none. Its identifier is unique within that module (GSN v3
    /// §1:4.2.2; modular plan MX22), as AF-GSN-009, W15 and W38 count it.
    pub module: Option<String>,
    /// MX22: the module identifier (MX5) of [`Node::module`], shown before
    /// the identifier as `[Module]G1` (GSN v3 §2:9.6.4), where the whole
    /// case shows another node of another module with the same identifier.
    /// `None` otherwise, and in a package's diagram, whose nodes of other
    /// packages carry their package's name (A6). An away element and a
    /// module or contract reference, which name their module otherwise, never
    /// have one.
    pub module_shown: Option<String>,
}

impl Node {
    /// The identifier as it is shown: `[Module]G1` where MX22 tells it
    /// apart from another node's ([`Node::module_shown`]), else the
    /// identifier (T1).
    pub fn shown_identifier(&self) -> String {
        match &self.module_shown {
            Some(module) => format!("[{module}]{}", self.identifier),
            None => self.identifier.clone(),
        }
    }

    /// Whether the node is a Goal left without support on purpose: marked
    /// undeveloped (R3), or to be supported by contract (R29). Both are the
    /// declaration `needsSupport`; what reads a Goal's missing support as
    /// deliberate reads either.
    pub fn needs_support(&self) -> bool {
        self.undeveloped || self.supported_by_contract
    }
}

/// What a module or contract reference names (GSN v3 Table 1:4-1; R27 and
/// R28 of the mapping record, modular plan MX17).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reference {
    /// The SACM id of the `ArgumentPackage` (a module) or the
    /// `ArgumentPackageBinding` (a contract module) it names: what opening
    /// a module reference shows.
    pub names: String,
    /// The module or contract identifier drawn: [`module_identifier`] of
    /// `names` (MX5).
    pub identifier: String,
    /// Whether what it names is drawn, so that it opens: always for a
    /// module reference (R27), a module of modules with no argument opening
    /// its architecture view (MX21, CA9); for a contract reference, unless
    /// its binding is one R15 still keeps out (R28, AF-VIEW-022).
    pub opens: bool,
}

/// What an away goal, assumption, justification, solution or context
/// repeats (GSN v3 Table 1:4-1; R19, R20 and R25 of the mapping record).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Away {
    /// The SACM id of the element repeated, read through interface
    /// citations (R20).
    pub cites: String,
    /// The SACM id of the module the compartment names: the argument
    /// package that holds the cited element, or the interface the citation
    /// goes through (MX5, MX9).
    pub module: String,
    /// The module identifier drawn: [`module_identifier`] of `module`.
    pub module_name: String,
    /// The SACM id of the argument package that holds the cited element,
    /// whose diagram the compartment opens with that element selected
    /// (MX14).
    pub package: String,
    /// The linked file that holds the cited element, by the `href`'s
    /// document part, for one read through to another file (module files
    /// plan SF3); `None` in this file. Then `cites`, `module` and `package`
    /// are that file's ids behind its document part and `#`
    /// (`steering.sacm#SG1`), which name no element of this file.
    pub file: Option<String>,
    /// For one read through to a linked file, which of its own texts differ
    /// from the element it cites (AF-GSN-015, MX4): only the view has both
    /// files. Empty in this file, where
    /// [`crate::wellformed::differing_texts`] reads them.
    pub differs: Vec<crate::wellformed::OwnText>,
    /// For one read through to a linked file, the module identifier of the
    /// module of that file that has an interface and does not publish the
    /// element cited (AF-GSN-016, MX6 c): only the view has both files.
    /// `None` when it may be cited, and in this file, where
    /// [`crate::wellformed::unpublished_module`] reads it.
    pub unpublished: Option<String>,
}

/// A term context (T4): a Context that names one term of the glossary.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TermContext {
    /// The SACM id of the `Term` or `Expression`.
    pub term: String,
    /// The name drawn is the term's: the context has none of its own.
    pub name: bool,
    /// The statement drawn is the term's definition: the context has none
    /// of its own.
    pub statement: bool,
}

/// The argument package a node of another package's diagram belongs to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Elsewhere {
    /// Its SACM id.
    pub package: String,
    /// Its module identifier ([`module_identifier`]): its name, or its id
    /// when it has none or another package has the same name.
    pub name: String,
}

/// How an edge is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum EdgeKind {
    SupportedBy,
    InContextOf,
    /// A counter relationship: GSN's challenge (E5).
    Challenge,
    /// None of those: a cited relationship (E9).
    Neutral,
}

/// An edge of the diagram, from `from` to `to` as the arrow points.
///
/// SupportedBy and InContextOf run from the conclusion to the premise, the
/// opposite of SACM's source and target. A challenge runs from source to
/// target, at what it challenges (E5).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Edge {
    /// The SACM id of the node the edge leaves.
    pub from: String,
    /// The SACM id of what the arrow points at: a node, or, when
    /// `to_relationship` is set, a relationship.
    pub to: String,
    /// `to` names a relationship, whose first edge the arrow points at. Only
    /// a challenge has it (E5).
    pub to_relationship: bool,
    pub kind: EdgeKind,
    /// The SACM id of the relationship the edge draws.
    pub relationship: String,
    /// GSN's multiplicity or optionality, a ball on the line near `to`: the
    /// one `SupportedBy` or `InContextOf` line that reaches an element
    /// tagged with it carries it (R18, E13). `None` on any other line.
    pub multiplicity: Option<Multiplicity>,
    /// The relationship is declared `defeated` (GSN v3 Table 1:6-2; DF4).
    /// Set on every edge of it, each drawn as E1 to E5 give it; the cross is
    /// drawn on its first edge only, where a challenge of it points and an
    /// ACP sits (E5, E11).
    pub defeated: bool,
}

/// A ball on a line: GSN's multiplicity or optionality (GSN v3 Table
/// 1:3-1), which the lower element records (R18).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Multiplicity {
    pub kind: MultiplicityKind,
    /// The label beside a solid ball: the text of the lower element's
    /// implementation constraint its label tag names. `None` when there is
    /// none, and always on a hollow ball, which takes no label.
    pub label: Option<String>,
}

/// Which ball. It serializes as the tag's value, `many` or `optional`, so a
/// command that sets one (W55) names it as the file does.
#[derive(
    Clone,
    Copy,
    Debug,
    PartialEq,
    Eq,
    Hash,
    serde::Serialize,
    serde::Deserialize,
    schemars::JsonSchema,
)]
#[serde(rename_all = "camelCase")]
pub enum MultiplicityKind {
    /// A solid ball: multiple instantiations (GSN Metamodel v2.2 `isMany`).
    Many,
    /// A hollow ball: optional instantiation (v2.2 `isOptional`).
    Optional,
}

/// An assurance claim point: a `metaClaim` of a relationship the view draws
/// as `SupportedBy` or `InContextOf`, naming a confidence `Claim` (E11; A1
/// of `docs/roadmap/milestone-2-acps.md`). Drawn on the relationship's first
/// edge.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Acp {
    /// The SACM id of the relationship.
    pub relationship: String,
    /// The ends of the relationship's first edge, which carries it: a
    /// package's diagram that does not draw that edge does not draw it.
    pub from: String,
    pub to: String,
    /// The SACM id of the confidence `Claim`.
    pub claim: String,
    /// The label: the Claim's GSN identifier, with `[package name]` when it
    /// is in another argument package than the relationship (GSN v3
    /// §1:5.2.3).
    pub label: String,
    /// The SACM id of the Claim's argument package when it is another than
    /// the relationship's: what the ACP opens.
    pub package: Option<String>,
    /// Whether the Claim is the ACP's own description (R17), in
    /// [`View::descriptions`], rather than a goal, drawn here or not.
    pub description: bool,
}

/// A11: a node of a confidence argument, which GSN v3 §1:5.1.1 defines by
/// its ACP: the `Claim` an ACP's `metaClaim` names (E11), or a node under it
/// by `SupportedBy`, `InContextOf` or neutral lines, as the diagram draws it
/// below. Derived, nothing stored (ACP plan A11): any other node is of the
/// risk argument. An ACP's description (R17) is text, not a node, and is not
/// one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Confidence {
    /// The node's SACM id.
    pub id: String,
    /// The ACPs whose confidence argument it is part of, each as its
    /// relationship and its confidence `Claim`, in the order of
    /// [`View::acps`].
    pub acps: Vec<(String, String)>,
}

/// An argument element the view does not place.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unplaced {
    pub id: String,
    pub code: Code,
}

/// The GSN view of a document.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct View {
    /// In document order.
    pub nodes: Vec<Node>,
    /// In document order of their relationships.
    pub edges: Vec<Edge>,
    /// In document order.
    pub unplaced: Vec<Unplaced>,
    /// In document order of their elements.
    pub findings: Vec<Finding>,
    /// In document order of their relationships, then of each one's
    /// `metaClaim` references.
    pub acps: Vec<Acp>,
    /// The confidence Claims ACPs show as their description (R17), as a
    /// Goal would be drawn, though they are not: their text is edited as a
    /// node's is. In document order.
    pub descriptions: Vec<Node>,
    /// The nodes of confidence arguments (A11), in the order of `nodes`.
    pub confidence: Vec<Confidence>,
}

/// The tagged value that records an element's GSN type on import.
const EXTENSION_TYPE_KEY: &str = "sacm.import.extensionType";
/// The C++ application's tag for a Justification.
const GSN_ROLE_KEY: &str = "assuranceForge.gsn.role";
/// The legacy declaration literal the C++ library recorded when it normalized it.
const IMPORT_DECLARATION_KEY: &str = "sacm.import.assertionDeclaration";
/// The GSN identifier, apart from the SACM id (T1).
pub(crate) const GSN_IDENTIFIER_KEY: &str = "assuranceForge.gsn.identifier";
/// The tagged value that marks the Claim a Strategy holds for its first Goal
/// (W2, R16), and its value.
pub(crate) const PLACEHOLDER_KEY: &str = "assuranceForge.gsn.placeholder";
pub(crate) const PLACEHOLDER_VALUE: &str = "subGoal";
/// R17: the tag of a confidence Claim the editor made as an ACP's
/// description (W34).
pub const ACP_KEY: &str = "assuranceForge.gsn.acp";
pub const ACP_DESCRIPTION: &str = "description";
/// A9: the same tag's value on a goal of the line's own package the editor
/// made as an ACP's confidence argument (W34's "goal in this module"), which
/// removing the ACP may delete with it (W35, A10). The view draws it as any
/// Goal: only `description` makes a Claim a description.
pub const ACP_GOAL: &str = "goal";
/// The same tag's value on a goal made as an ACP's confidence argument in a
/// module of its own (W34's "goal in a separate module"; #1827). The view
/// draws it as any Goal.
pub const ACP_ARGUMENT: &str = "argument";
/// R18: the tag of an element at the lower end of a line with a ball, and
/// its two values.
pub const MULTIPLICITY_KEY: &str = "assuranceForge.gsn.multiplicity";
pub const MULTIPLICITY_MANY: &str = "many";
pub const MULTIPLICITY_OPTIONAL: &str = "optional";
/// R18: the tag of the same element naming, by its id, the one of its
/// implementation constraints whose text is a solid ball's label. SACM 2.3
/// gives a constraint, a `UtilityElement`, no tagged values (§8.6), so the
/// tag cannot be on the constraint itself.
pub const MULTIPLICITY_LABEL_KEY: &str = "assuranceForge.gsn.multiplicity.label";
/// R37: the role a choice's `ArgumentReasoning` is tagged with
/// (`assuranceForge.gsn.role`), and the keys of its bounds, named as SACM
/// 2.4's `Join` names its attributes (§15.1; pattern plan PT10 b).
pub const CHOICE_ROLE: &str = "Choice";
pub const ROLE_KEY: &str = GSN_ROLE_KEY;
pub const LOWER_BOUND_KEY: &str = "lowerBound";
pub const UPPER_BOUND_KEY: &str = "upperBound";
/// R39: the tag of a Strategy marked undeveloped, whose
/// `ArgumentReasoning` has no declaration to say `needsSupport` (gap row
/// 15), and the one value drawn.
pub const UNDEVELOPED_KEY: &str = "assuranceForge.gsn.undeveloped";
pub const UNDEVELOPED_VALUE: &str = "true";
/// R29: the tag of a Goal declared `needsSupport` whose support is to come
/// by contract (modular plan MX18), and the one value drawn.
pub const SUPPORTED_BY_CONTRACT_KEY: &str = "assuranceForge.gsn.supportedByContract";
pub const SUPPORTED_BY_CONTRACT_VALUE: &str = "true";
/// DF1, DF2: the tag of a defeated element recording the declaration
/// `defeated` replaced, which Clear Defeat restores.
pub const DECLARATION_KEY: &str = "assuranceForge.gsn.declaration";
/// The GSN namespaces a recorded type may name (mapping record, Namespaces).
const GSN_NAMESPACES: [&str; 3] = crate::metamodel::NAMESPACES;

/// Derives the GSN view of `document`, with node text in `language`, a BCP 47
/// tag such as `en` or `ja` (T3).
///
/// The case's own argument: what a pattern package holds (TP14, R35) is the
/// pattern's, drawn only in its own view ([`pattern_view`]).
pub fn view(document: &Document, language: &str) -> View {
    let patterns = af_terms::scope::pattern_packages(document);
    if patterns.is_empty() {
        return whole(document, language, &Linked::default(), |_| true);
    }
    let patterns: HashSet<&str> = patterns
        .iter()
        .map(|package| package.id().as_str())
        .collect();
    whole(document, language, &Linked::default(), |element| {
        !element
            .ancestors()
            .any(|holder| patterns.contains(holder.id().as_str()))
    })
}

/// A file the case cites by `href`, read beside it, read-only (module files
/// plan SF1 b, SF3): its document and its own view, in the language of the
/// case's.
pub struct LinkedDocument<'d> {
    pub document: &'d Document,
    pub view: &'d View,
    /// Which of its modules have an interface, and its modules' names,
    /// found once for all the away elements that cite into it.
    modules: OnceLock<(crate::interfaces::Interfaced, ModuleNames)>,
}

impl LinkedDocument<'_> {
    fn modules(&self) -> &(crate::interfaces::Interfaced, ModuleNames) {
        self.modules.get_or_init(|| {
            (
                crate::interfaces::Interfaced::of(self.document),
                ModuleNames::new(self.document),
            )
        })
    }
}

/// What the view knows of the files the case cites by `href`, by each
/// `href`'s document part as written: read, or tried and not read. A file
/// not in it has not been asked for (AF-VIEW-020).
#[derive(Default)]
pub struct Linked<'d> {
    files: HashMap<String, Option<LinkedDocument<'d>>>,
}

impl<'d> Linked<'d> {
    /// The file `part` names, read: away elements citing it read through.
    pub fn read(&mut self, part: &str, document: &'d Document, view: &'d View) {
        self.files.insert(
            part.to_owned(),
            Some(LinkedDocument {
                document,
                view,
                modules: OnceLock::new(),
            }),
        );
    }

    /// The file `part` names, tried and not read (AF-VIEW-026).
    pub fn failed(&mut self, part: &str) {
        self.files.insert(part.to_owned(), None);
    }

    /// Each file read, by its document part, in the order of the parts:
    /// what the away dialog offers beside this file's modules (SF4).
    pub fn read_files(&self) -> Vec<(&str, &LinkedDocument<'d>)> {
        let mut found: Vec<(&str, &LinkedDocument<'d>)> = self
            .files
            .iter()
            .filter_map(|(part, read)| Some((part.as_str(), read.as_ref()?)))
            .collect();
        found.sort_by_key(|(part, _)| *part);
        found
    }

    /// The file read that the qualified id `qualified` (`part#id`) names,
    /// with the id in it, as [`Away::cites`] qualifies one: `None` for an
    /// id of this file, or of a file not read.
    pub fn qualified<'q>(
        &self,
        qualified: &'q str,
    ) -> Option<(&str, &LinkedDocument<'d>, &'q str)> {
        self.files.iter().find_map(|(part, read)| {
            let id = qualified.strip_prefix(part.as_str())?.strip_prefix('#')?;
            Some((part.as_str(), read.as_ref()?, id))
        })
    }
}

/// [`view`], with the files the case cites by `href` read beside it (module
/// files plan SF3): an away element whose `href` names an element of a file
/// read is read as one citing an element of this file is (R19 to R23);
/// one into a file tried and not read, or into a file read that does not
/// hold the id, keeps R21's neutral drawing with AF-VIEW-026 or 027.
pub fn view_linked(document: &Document, language: &str, linked: &Linked<'_>) -> View {
    let patterns = af_terms::scope::pattern_packages(document);
    let patterns: HashSet<&str> = patterns
        .iter()
        .map(|package| package.id().as_str())
        .collect();
    whole(document, language, linked, |element| {
        patterns.is_empty()
            || !element
                .ancestors()
                .any(|holder| patterns.contains(holder.id().as_str()))
    })
}

/// The view of the pattern package `package` of a case (TP14, R35): the
/// argument it holds, and nothing of the case's. `None` when `package` is no
/// pattern package of `document`.
pub fn pattern_view(document: &Document, package: &str, language: &str) -> Option<View> {
    let shown = document.get(package)?;
    let outermost = af_terms::scope::pattern_package_of(document, shown)?;
    if outermost.id() != shown.id() {
        return None;
    }
    let names = ModuleNames::new(document);
    let published = crate::interfaces::published(document);
    Some(pattern_view_of(
        document, shown, language, &names, &published,
    ))
}

/// The view of each pattern package of `document`, in order, as
/// [`pattern_view`] gives it: what they share is read once, as a case may
/// hold thousands.
pub fn pattern_views(document: &Document, language: &str) -> Vec<View> {
    let packages = af_terms::scope::pattern_packages(document);
    if packages.is_empty() {
        return Vec::new();
    }
    let names = ModuleNames::new(document);
    let published = crate::interfaces::published(document);
    packages
        .into_iter()
        .map(|package| pattern_view_of(document, package, language, &names, &published))
        .collect()
}

fn pattern_view_of(
    document: &Document,
    package: SacmElement<'_>,
    language: &str,
    names: &ModuleNames,
    published: &HashSet<String>,
) -> View {
    let held: Vec<SacmElement<'_>> = package.descendants().map(|(held, _)| held).collect();
    let within = |element: SacmElement<'_>| {
        let mut holders = element.ancestors();
        holders.any(|holder| holder.id() == package.id())
    };
    let nothing = Linked::default();
    view_of(document, language, &nothing, held, within, names, published)
}

/// The view of the argument elements of `document` that `kept` keeps.
fn whole<'d>(
    document: &'d Document,
    language: &str,
    files: &Linked<'_>,
    kept: impl Fn(SacmElement<'d>) -> bool,
) -> View {
    let names = ModuleNames::new(document);
    let published = crate::interfaces::published(document);
    let held = document.elements().collect();
    view_of(document, language, files, held, kept, &names, &published)
}

/// The view of the argument elements among `held`, elements of `document` in
/// its order, that `kept` keeps; with the names of its modules, and what its
/// interfaces publish.
#[allow(clippy::too_many_arguments)]
fn view_of<'d>(
    document: &'d Document,
    language: &str,
    files: &Linked<'_>,
    held: Vec<SacmElement<'d>>,
    kept: impl Fn(SacmElement<'d>) -> bool,
    names: &ModuleNames,
    published: &HashSet<String>,
) -> View {
    let elements: Vec<SacmElement<'_>> = held
        .into_iter()
        .filter(|element| {
            is_argument_element(element.kind()) && !is_contract_module(*element) && kept(*element)
        })
        .collect();
    let order: HashMap<&str, usize> = elements
        .iter()
        .enumerate()
        .map(|(index, element)| (element.id().as_str(), index))
        .collect();

    // R14, R15: groups, interfaces and what they contain, and what an
    // assurance case package's interface or binding contains, a binding
    // there included. Any other binding is a contract module (R30): a
    // container, as a package is, and left out above.
    let hidden: HashSet<&str> = elements
        .iter()
        .filter(|element| is_hidden(**element))
        .map(|element| element.id().as_str())
        .collect();
    // The relationships an edge may be drawn for, which a challenge may point
    // at (E5).
    let relationships: HashSet<&str> = elements
        .iter()
        .filter(|element| is_edge_kind(element.kind()) && !hidden.contains(element.id().as_str()))
        .map(|element| element.id().as_str())
        .collect();
    // R16: the Claims that hold a Strategy's place for its first Goal.
    let placeholders: HashSet<&str> = elements
        .iter()
        .filter(|element| {
            !hidden.contains(element.id().as_str()) && is_placeholder(document, **element)
        })
        .map(|element| element.id().as_str())
        .collect();
    // R17: the confidence Claims an ACP may show as its description. Only
    // those an ACP is drawn for are, which the relationships decide below.
    let candidates: HashSet<&str> = elements
        .iter()
        .filter(|element| {
            !hidden.contains(element.id().as_str()) && is_acp_description(document, **element)
        })
        .map(|element| element.id().as_str())
        .collect();
    // The elements a node is drawn for, and their SACM kind.
    let placeable: HashMap<&str, SacmKind> = elements
        .iter()
        .filter(|element| {
            let id = element.id().as_str();
            is_node_kind(element.kind()) && !hidden.contains(id) && !placeholders.contains(id)
        })
        .map(|element| (element.id().as_str(), element.kind()))
        .collect();

    // GF-1 (GM3): in a GSN Metamodel file, the elements of a GSN class with
    // no SACM class, kept as preserved content of a package drawn; nodes,
    // drawn neutral, which lines reach in GSN's direction.
    let gsn_file = elements
        .iter()
        .any(|element| crate::metamodel::gsn_class(*element).is_some());
    let kept_whole: Vec<crate::metamodel::Kept<'d>> = if gsn_file {
        crate::metamodel::kept(document, language)
            .into_iter()
            .filter(|kept_one| {
                let holder = kept_one.holder;
                let package = matches!(
                    holder.kind(),
                    SacmKind::ArgumentPackage | SacmKind::ArgumentPackageBinding
                );
                kept(holder)
                    && !hidden.contains(holder.id().as_str())
                    && (package || placeable.contains_key(holder.id().as_str()))
            })
            .collect()
    } else {
        Vec::new()
    };
    let foreign: HashSet<&'d str> = kept_whole.iter().map(|kept_one| kept_one.id).collect();

    let mut builder = Builder::default();
    let mut reach: HashMap<&str, Reach> = HashMap::new();
    // R15 (#1327): an argument package's interface, and a citation in it,
    // raise no code when they publish a node the view draws: they are drawn
    // as its public decorator (R26). That is known once every node is read,
    // so each is kept with where its code would go. Not in an assurance case
    // package's interface or binding, whose argument elements keep theirs.
    let mut publishing: Vec<(usize, SacmElement<'_>)> = Vec::new();

    for element in &elements {
        let id = element.id().as_str();
        let interface_part = element.kind() == SacmKind::ArgumentPackageInterface
            || crate::interfaces::is_interface_citation(*element);
        if interface_part && !in_case_package_interface(*element) {
            publishing.push((builder.unplaced.len(), *element));
        } else if hidden.contains(id) {
            builder.unplaced(id, Code::KindNotDrawn);
        } else if placeholders.contains(id) {
            builder.unplaced(id, Code::Placeholder);
        } else if is_relationship(element.kind()) {
            relationship(
                document,
                *element,
                &foreign,
                &placeable,
                &placeholders,
                &relationships,
                &mut reach,
                &mut builder,
            );
        }
    }
    builder.drop_challenges_of_nothing();
    // R9: counter-evidence is a Solution: the source of a counter
    // `AssertedEvidence` whose challenge is drawn, known once those of
    // nothing are dropped. It reaches nothing else: the target of a
    // challenge is not reached by it.
    let counter_evidence: HashSet<&str> = builder
        .edges
        .iter()
        .filter(|edge| {
            edge.kind == EdgeKind::Challenge
                && document
                    .get(edge.relationship.as_str())
                    .is_some_and(|challenge| challenge.kind() == SacmKind::AssertedEvidence)
        })
        .map(|edge| edge.from.as_str())
        .collect();
    for element in &elements {
        let id = element.id().as_str();
        if counter_evidence.contains(id) {
            reach.entry(id).or_default().counter_evidence_source = true;
        }
    }
    // R17: a candidate is a description when an ACP is drawn for it, and
    // every relationship that names it draws one.
    let linked: HashSet<&str> = builder
        .acp_links
        .iter()
        .map(|(relationship, _)| relationship.as_str())
        .collect();
    let descriptions: HashSet<&str> = candidates
        .iter()
        .copied()
        .filter(|id| {
            document
                .referrers(*id)
                .iter()
                .all(|referrer| linked.contains(referrer.holder().id().as_str()))
        })
        .collect();
    for element in &elements {
        let id = element.id().as_str();
        if descriptions.contains(id) {
            builder.unplaced(id, Code::AcpDescription);
        }
    }
    // R12: the citations, read once every other node is (R19 to R23).
    let mut citations: Vec<usize> = Vec::new();
    for element in &elements {
        let id = element.id().as_str();
        if placeable.contains_key(id) && !descriptions.contains(id) {
            let reached = reach.get(id).copied().unwrap_or_default();
            if element.is_citation() {
                citations.push(builder.nodes.len());
            }
            node(document, names, *element, reached, language, &mut builder);
        } else if descriptions.contains(id) {
            // R17: built as a Goal is, and kept apart, not drawn. What the
            // building finds is said: it is about the element.
            node(
                document,
                names,
                *element,
                Reach::default(),
                language,
                &mut builder,
            );
            if let Some(described) = builder.nodes.pop() {
                builder.descriptions.push(described);
            }
        }
    }
    // GF-1: the marks a cited element's GSN attributes give are set before
    // the away element repeats them (R19).
    if gsn_file {
        gsn_marks(document, &mut builder);
    }
    let mut places = Places::default();
    for index in citations {
        away(document, files, names, &mut places, index, &mut builder);
    }
    // R26: what an interface publishes is public (MX16).
    if !published.is_empty() {
        for node in &mut builder.nodes {
            node.public = published.contains(&node.id);
        }
    }
    // R15 (#1327): an interface, or a citation in one, that publishes no
    // node drawn keeps its code; one that does is drawn as the public
    // decorator. An interface publishes what its citations do.
    let drawn: HashSet<&str> = builder.nodes.iter().map(|node| node.id.as_str()).collect();
    let publishes_drawn = |citation: SacmElement<'_>| {
        crate::interfaces::published_by(document, citation)
            .is_some_and(|element| drawn.contains(element.id().as_str()))
    };
    let unpublished: Vec<(usize, String)> = publishing
        .iter()
        .filter(|(_, element)| {
            if element.kind() == SacmKind::ArgumentPackageInterface {
                !element
                    .children()
                    .filter(|child| child.is_citation())
                    .any(publishes_drawn)
            } else {
                !publishes_drawn(*element)
            }
        })
        .map(|(at, element)| (*at, element.id().as_str().to_owned()))
        .collect();
    for (at, id) in unpublished.into_iter().rev() {
        builder.unplaced.insert(
            at,
            Unplaced {
                id,
                code: Code::KindNotDrawn,
            },
        );
    }
    for kept_one in &kept_whole {
        kept_node(kept_one, &mut builder);
    }
    if gsn_file {
        gsn_attributes(document, &mut builder);
    }
    acps(document, names, &mut builder);
    // What the view places as something else, a placeholder (R16) or an
    // assurance claim point's description (R17), already has its code: no
    // line is drawn into it to decorate.
    let elsewhere: HashSet<&str> = placeholders.union(&descriptions).copied().collect();
    multiplicities(
        document,
        &elements,
        &hidden,
        &elsewhere,
        language,
        &mut builder,
    );

    let mut view = builder.finish(&order);
    tell_apart(document, names, &mut view.nodes);
    view
}

/// MX22: gives each node the whole case shows with the same identifier as a
/// node of another module the module identifier (MX5) it is shown with, as
/// `[Module]G1` (GSN v3 §2:9.6.4). Every node drawn takes part, a neutral
/// one too, but an away element, which shows the identifier of what it
/// repeats with its module in its compartment (MX14), and a module or
/// contract reference, which shows its module's (R27, R28). Two nodes of one
/// module that share an identifier are not told apart by it: that is
/// AF-GSN-009.
fn tell_apart(document: &Document, names: &ModuleNames, nodes: &mut [Node]) {
    let counted =
        |node: &Node| node.away.is_none() && node.reference.is_none() && node.module.is_some();
    let mut modules: HashMap<&str, HashSet<&str>> = HashMap::new();
    for node in nodes.iter().filter(|node| counted(node)) {
        if let Some(module) = node.module.as_deref() {
            modules
                .entry(node.identifier.as_str())
                .or_default()
                .insert(module);
        }
    }
    let shared: HashSet<String> = modules
        .into_iter()
        .filter(|(_, modules)| modules.len() > 1)
        .map(|(identifier, _)| identifier.to_owned())
        .collect();
    if shared.is_empty() {
        return;
    }
    for node in nodes.iter_mut() {
        if counted(node) && shared.contains(&node.identifier) {
            node.module_shown = node
                .module
                .as_deref()
                .and_then(|module| document.get(module))
                .map(|module| names.identifier(module));
        }
    }
}

/// R18 and E13: the ball each element tagged with a multiplicity puts on
/// the one `SupportedBy` or `InContextOf` line that reaches it, with its
/// label. What cannot be drawn as the file records it is a code, and the
/// file is kept as it is. `hidden` and `elsewhere` are not drawn as nodes.
fn multiplicities(
    document: &Document,
    elements: &[SacmElement<'_>],
    hidden: &HashSet<&str>,
    elsewhere: &HashSet<&str>,
    language: &str,
    builder: &mut Builder,
) {
    // The lines that may carry a ball, by the element each reaches.
    let mut into: Option<HashMap<String, Vec<usize>>> = None;
    for element in elements {
        let id = element.id().as_str();
        if hidden.contains(id) || elsewhere.contains(id) {
            continue;
        }
        let values: Vec<Option<&str>> = element
            .tagged_values()
            .filter(|tag| first_content(tag.key()) == Some(MULTIPLICITY_KEY))
            .map(|tag| first_content(tag.content()))
            .collect();
        let labels: Vec<Option<&str>> = element
            .tagged_values()
            .filter(|tag| first_content(tag.key()) == Some(MULTIPLICITY_LABEL_KEY))
            .map(|tag| first_content(tag.content()))
            .collect();
        if values.is_empty() {
            // A label where no ball is.
            if !labels.is_empty() {
                builder.finding(Code::MultiplicityLabelNotDrawn, id, None);
            }
            continue;
        }
        // One value, said once or the same each time.
        let kind = match values[0] {
            Some(MULTIPLICITY_MANY) => Some(MultiplicityKind::Many),
            Some(MULTIPLICITY_OPTIONAL) => Some(MultiplicityKind::Optional),
            _ => None,
        }
        .filter(|_| values.iter().all(|value| *value == values[0]));
        let into = into.get_or_insert_with(|| {
            let mut into: HashMap<String, Vec<usize>> = HashMap::new();
            for (index, edge) in builder.edges.iter().enumerate() {
                if !edge.to_relationship
                    && matches!(edge.kind, EdgeKind::SupportedBy | EdgeKind::InContextOf)
                {
                    into.entry(edge.to.clone()).or_default().push(index);
                }
            }
            into
        });
        let lines = into.get(id).map_or(&[][..], Vec::as_slice);
        let (Some(kind), [line]) = (kind, lines) else {
            let code = if kind.is_some() && lines.len() > 1 {
                Code::MultiplicityAmbiguous
            } else {
                Code::MultiplicityNotDrawn
            };
            builder.finding(code, id, None);
            // No ball, so no label either.
            if !labels.is_empty() {
                builder.finding(Code::MultiplicityLabelNotDrawn, id, None);
            }
            continue;
        };
        // The one constraint of its own the label tags name, said once or the
        // same each time.
        let named = labels
            .first()
            .copied()
            .flatten()
            .filter(|_| labels.iter().all(|label| *label == labels[0]))
            .and_then(|named| {
                element
                    .implementation_constraints()
                    .find(|constraint| constraint.id().as_str() == named)
            });
        // A constraint with no text to show is no label either.
        let text = named
            .and_then(|constraint| constraint.content())
            .and_then(|content| af_terms::text::in_language(document, content.values(), language))
            .filter(|text| !text.trim().is_empty());
        let label = match (kind, text) {
            _ if labels.is_empty() => None,
            (MultiplicityKind::Many, Some(text)) => Some(text.to_owned()),
            _ => {
                builder.finding(Code::MultiplicityLabelNotDrawn, id, None);
                None
            }
        };
        builder.edges[*line].multiplicity = Some(Multiplicity { kind, label });
    }
}

/// E11: each `metaClaim` of a drawn live relationship that names a `Claim`
/// is an ACP; one naming anything else is not drawn.
fn acps(document: &Document, names: &ModuleNames, builder: &mut Builder) {
    let links = std::mem::take(&mut builder.acp_links);
    if links.is_empty() {
        return;
    }
    let mut unnamed: HashSet<(String, String)> = HashSet::new();
    let ids =
        |nodes: &[Node]| -> HashSet<String> { nodes.iter().map(|node| node.id.clone()).collect() };
    let (nodes, descriptions) = (ids(&builder.nodes), ids(&builder.descriptions));
    // The ends of each relationship's first edge.
    let mut first: HashMap<String, (String, String)> = HashMap::new();
    for edge in &builder.edges {
        if !first.contains_key(&edge.relationship) {
            let ends = (edge.from.clone(), edge.to.clone());
            first.insert(edge.relationship.clone(), ends);
        }
    }
    for (relationship, claim) in links {
        // A Claim the view draws, or keeps as a description; one it hides,
        // such as one inside an interface (R15), has no ACP to open.
        let description = descriptions.contains(&claim);
        let shown = nodes.contains(&claim) || description;
        let named = document
            .get(claim.as_str())
            .filter(|element| element.kind() == SacmKind::Claim && shown);
        let Some(named) = named else {
            // The one it names, which is not drawn, while others may be.
            let pair = (relationship.clone(), claim.clone());
            if unnamed.insert(pair) {
                builder.finding(Code::MetaClaimNotDrawn, &relationship, Some(&claim));
            }
            continue;
        };
        let (label, elsewhere) = label_of(document, names, &relationship, named);
        let Some((from, to)) = first.get(&relationship).cloned() else {
            continue;
        };
        builder.acps.push(Acp {
            description,
            relationship,
            from,
            to,
            claim,
            label,
            package: elsewhere.map(|package| package.id().as_str().to_owned()),
        });
    }
}

/// The label of an ACP of `relationship` naming `claim`, and the Claim's
/// argument package when it is another than the relationship's: the
/// Claim's GSN identifier, with `[package name]` then (GSN v3 §1:5.2.3).
fn label_of<'d>(
    document: &'d Document,
    names: &ModuleNames,
    relationship: &str,
    claim: SacmElement<'d>,
) -> (String, Option<SacmElement<'d>>) {
    let identifier = tagged_value(claim, GSN_IDENTIFIER_KEY)
        .filter(|identifier| !identifier.is_empty())
        .unwrap_or(claim.id().as_str());
    let elsewhere = match (
        package_of(claim),
        document.get(relationship).and_then(package_of),
    ) {
        (Some(claims), Some(lines)) if claims.id() != lines.id() => Some(claims),
        (Some(claims), None) => Some(claims),
        _ => None,
    };
    let label = match elsewhere {
        Some(package) => format!("{identifier}[{}]", names.identifier(package)),
        None => identifier.to_owned(),
    };
    (label, elsewhere)
}

/// The label an ACP of `relationship` naming the Claim `claim` has, as E11
/// draws it: `ACP1`, or `ACP1[Confidence ACP1]` when the Claim is in another
/// argument package. `None` when `claim` names no element.
pub fn acp_label(document: &Document, relationship: &str, claim: &str) -> Option<String> {
    document
        .get(claim)
        .map(|named| label_of(document, &ModuleNames::new(document), relationship, named).0)
}

/// R17: a `Claim` an ACP may show as its description, and the diagram not as
/// a node. The editor made it so (W34), tagged `assuranceForge.gsn.acp` =
/// `description`; it is declared asserted or not at all, not cited, not
/// abstract, and makes no claim about anything itself; and only `metaClaim`
/// references name it, each from a relationship of its own argument package
/// that is not a counter or a citation. The view
/// then keeps those an ACP is drawn for: E11 draws one only on a live line. Anything that also supports it, or that it
/// supports, makes it a Goal of the argument, drawn as R2 says.
pub(crate) fn is_acp_description(document: &Document, element: SacmElement<'_>) -> bool {
    if element.kind() != SacmKind::Claim
        || tagged_value(element, ACP_KEY) != Some(ACP_DESCRIPTION)
        || !matches!(
            element.assertion_declaration(),
            None | Some(AssertionDeclaration::Asserted)
        )
        || element.is_citation()
        || element.is_abstract()
        || !element.meta_claims().is_empty()
    {
        return false;
    }
    let home = package_of(element).map(|package| package.id().clone());
    let referrers = document.referrers(element.id().as_str());
    !referrers.is_empty()
        && referrers.iter().all(|referrer| {
            let holder = referrer.holder();
            referrer.end() == ReferenceEnd::MetaClaim
                && matches!(
                    holder.kind(),
                    SacmKind::AssertedInference
                        | SacmKind::AssertedEvidence
                        | SacmKind::AssertedContext
                )
                && !holder.is_counter()
                && !holder.is_citation()
                && package_of(holder).map(|package| package.id().clone()) == home
        })
}

/// How the live relationships reach an element: only these count (the
/// mapping record's "Reached").
#[derive(Clone, Copy, Debug, Default)]
struct Reach {
    evidence_source: bool,
    context_source: bool,
    /// The target of a live relationship: what GSN draws a line from.
    target: bool,
    /// The source of any other live relationship.
    other: bool,
    /// The source of a counter `AssertedEvidence` the view draws: counter-
    /// evidence, a Solution (R9, decided 27 November 2026).
    counter_evidence_source: bool,
}

/// How a relationship's edges are drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Style {
    /// E1 to E4, with E6's code or without.
    Live,
    /// E9: the edges E1 to E4 would give, drawn neutral.
    NeutralInGsnDirection,
    /// E5: from each source to the target.
    Counter,
}

#[derive(Default)]
struct Builder {
    nodes: Vec<Node>,
    edges: Vec<Edge>,
    unplaced: Vec<Unplaced>,
    findings: Vec<Finding>,
    /// Challenges of a relationship that made no edge (none of their sources
    /// can be placed), and the relationship each challenges: whether that is
    /// drawn is known only once every edge is.
    edgeless_challenges: Vec<(String, String)>,
    /// A drawn live relationship and a `metaClaim` it names: an ACP once the
    /// named element is known to be a `Claim` (E11).
    acp_links: Vec<(String, String)>,
    acps: Vec<Acp>,
    descriptions: Vec<Node>,
}

impl Builder {
    fn finding(&mut self, code: Code, element: &str, end: Option<&str>) {
        self.findings.push(Finding {
            code,
            element: element.to_owned(),
            end: end.map(str::to_owned),
        });
    }

    fn unplaced(&mut self, id: &str, code: Code) {
        self.unplaced.push(Unplaced {
            id: id.to_owned(),
            code,
        });
    }

    fn edge(&mut self, from: &str, to: &str, kind: EdgeKind, relationship: &str) {
        self.edges.push(Edge {
            from: from.to_owned(),
            to: to.to_owned(),
            to_relationship: false,
            kind,
            relationship: relationship.to_owned(),
            multiplicity: None,
            defeated: false,
        });
    }

    /// E5 and E7: a challenge of a relationship that has no edge has nothing
    /// to point at, and its finding names that relationship, whether or not
    /// the challenge's sources can be placed. Dropping one may leave another
    /// with nothing, so this runs until none is left.
    fn drop_challenges_of_nothing(&mut self) {
        self.drop_challenge_edges_of_nothing();
        let edgeless = std::mem::take(&mut self.edgeless_challenges);
        if edgeless.is_empty() {
            return;
        }
        let drawn: HashSet<&str> = self
            .edges
            .iter()
            .map(|edge| edge.relationship.as_str())
            .collect();
        for (id, target) in edgeless {
            if !drawn.contains(target.as_str()) {
                self.findings.push(Finding {
                    code: Code::EndNotPlaced,
                    element: id,
                    end: Some(target),
                });
            }
        }
    }

    fn drop_challenge_edges_of_nothing(&mut self) {
        // How many edges each relationship has left, and the challenges that
        // point at each: a chain of them may be as long as the file, so each
        // edge is looked at once.
        let mut left: HashMap<&str, usize> = HashMap::new();
        let mut challenging: HashMap<&str, Vec<usize>> = HashMap::new();
        for (at, edge) in self.edges.iter().enumerate() {
            *left.entry(edge.relationship.as_str()).or_default() += 1;
            if edge.to_relationship {
                challenging.entry(edge.to.as_str()).or_default().push(at);
            }
        }
        let mut dropped = vec![false; self.edges.len()];
        let mut next: Vec<usize> = challenging
            .iter()
            .filter(|(challenged, _)| !left.contains_key(*challenged))
            .flat_map(|(_, edges)| edges.iter().copied())
            .collect();
        let mut nothing: Vec<Finding> = Vec::new();
        let mut unplaced: Vec<Unplaced> = Vec::new();
        while !next.is_empty() {
            // Those that point at nothing now, in the order they were made.
            next.sort_unstable();
            let now = std::mem::take(&mut next);
            for &at in &now {
                dropped[at] = true;
                if let Some(left) = left.get_mut(self.edges[at].relationship.as_str()) {
                    *left -= 1;
                }
            }
            let mut reported: HashSet<&str> = HashSet::new();
            for &at in &now {
                let edge = &self.edges[at];
                let id = edge.relationship.as_str();
                if !reported.insert(id) {
                    continue;
                }
                nothing.push(Finding {
                    code: Code::EndNotPlaced,
                    element: id.to_owned(),
                    end: Some(edge.to.clone()),
                });
                if left.get(id) == Some(&0) {
                    unplaced.push(Unplaced {
                        id: id.to_owned(),
                        code: Code::EndNotPlaced,
                    });
                    let of_it = challenging.get(id).into_iter().flatten();
                    next.extend(of_it.copied().filter(|&at| !dropped[at]));
                }
            }
        }
        let mut dropped = dropped.into_iter();
        self.edges.retain(|_| !dropped.next().unwrap_or(false));
        self.findings.extend(nothing);
        self.unplaced.extend(unplaced);
    }

    fn finish(mut self, order: &HashMap<&str, usize>) -> View {
        // Findings come from two passes; put them in document order, keeping
        // the order within one element.
        let position = |id: &str| order.get(id).copied().unwrap_or(usize::MAX);
        self.findings
            .sort_by_key(|finding| position(finding.element.as_str()));
        let confidence = confidence_of(&self.nodes, &self.edges, &self.acps);
        View {
            nodes: self.nodes,
            edges: self.edges,
            unplaced: self.unplaced,
            findings: self.findings,
            acps: self.acps,
            descriptions: self.descriptions,
            confidence,
        }
    }
}

/// A11: the nodes of the confidence arguments `acps` name, in the order of
/// `nodes`: each Claim an ACP names that is a node, and every node a
/// `SupportedBy`, `InContextOf` or neutral line runs down to from one, to any
/// depth. A challenge is not followed: it runs up, to what it challenges
/// (E5), as [`branch`] does not follow one.
fn confidence_of(nodes: &[Node], edges: &[Edge], acps: &[Acp]) -> Vec<Confidence> {
    let drawn: HashSet<&str> = nodes.iter().map(|node| node.id.as_str()).collect();
    // The lines down from each node, built once for every ACP's walk.
    let mut down: HashMap<&str, Vec<&str>> = HashMap::new();
    for edge in edges {
        if edge.kind != EdgeKind::Challenge && !edge.to_relationship {
            down.entry(edge.from.as_str())
                .or_default()
                .push(edge.to.as_str());
        }
    }
    let mut of: HashMap<&str, Vec<(String, String)>> = HashMap::new();
    let mut walked: HashSet<(&str, &str)> = HashSet::new();
    for acp in acps {
        if !drawn.contains(acp.claim.as_str()) || !walked.insert((&acp.relationship, &acp.claim)) {
            continue;
        }
        let pair = (acp.relationship.clone(), acp.claim.clone());
        let mut seen: HashSet<&str> = HashSet::from([acp.claim.as_str()]);
        let mut todo = vec![acp.claim.as_str()];
        while let Some(at) = todo.pop() {
            of.entry(at).or_default().push(pair.clone());
            for &to in down.get(at).into_iter().flatten() {
                if seen.insert(to) {
                    todo.push(to);
                }
            }
        }
    }
    nodes
        .iter()
        .filter_map(|node| {
            of.remove(node.id.as_str()).map(|acps| Confidence {
                id: node.id.clone(),
                acps,
            })
        })
        .collect()
}

/// A11: the argument packages that are confidence modules, in document
/// order: each holds at least one top goal, and every top goal it holds is a
/// confidence `Claim` an ACP names (E11). A top goal is a Goal the view draws
/// that no `SupportedBy`, `InContextOf` or neutral line reaches, that
/// challenges nothing and that cites no goal elsewhere (an away goal), as
/// Link ACP to offers one (W36). Derived, nothing
/// stored: the C++ application's `assuranceForge.argumentPackage.purpose`
/// tag is kept as any tagged value is, and not read. `whole` is the view of
/// the whole case.
pub fn confidence_modules(document: &Document, whole: &View) -> Vec<String> {
    let reached: HashSet<&str> = whole
        .edges
        .iter()
        .filter(|edge| edge.kind != EdgeKind::Challenge)
        .map(|edge| edge.to.as_str())
        .collect();
    let challengers: HashSet<&str> = whole
        .edges
        .iter()
        .filter(|edge| edge.kind == EdgeKind::Challenge)
        .map(|edge| edge.from.as_str())
        .collect();
    let named: HashSet<&str> = whole.acps.iter().map(|acp| acp.claim.as_str()).collect();
    // Each package with a top goal: whether all of them are named.
    let mut all_named: HashMap<String, bool> = HashMap::new();
    for node in &whole.nodes {
        if node.kind != NodeKind::Goal
            || reached.contains(node.id.as_str())
            || challengers.contains(node.id.as_str())
        {
            continue;
        }
        let Some(package) = document
            .get(node.id.as_str())
            .filter(|claim| claim.kind() == SacmKind::Claim && !claim.is_citation())
            .and_then(package_of)
            .filter(|package| package.kind() == SacmKind::ArgumentPackage)
        else {
            continue;
        };
        let entry = all_named
            .entry(package.id().as_str().to_owned())
            .or_insert(true);
        *entry = *entry && named.contains(node.id.as_str());
    }
    document
        .elements()
        .filter(|element| {
            element.kind() == SacmKind::ArgumentPackage
                && all_named.get(element.id().as_str()) == Some(&true)
        })
        .map(|element| element.id().as_str().to_owned())
        .collect()
}

/// The top goals that are an ACP's own, and so none of the goals a module
/// reference stands for (V16; decided by the maintainer on 27 December 2026,
/// #1827): a goal W34 made for its ACP, by the tag it gives it, for as long
/// as an ACP names it, one made in its line's package only while it is in
/// the package of a line whose ACP names it: moved elsewhere (W105), it is
/// that module's as any other. A goal linked to an ACP is the module's as before
/// (W36), and so is one made in a module of its own before W34 marked those.
pub(crate) struct AcpsOwn<'v> {
    /// The relationships whose ACPs name each goal.
    named: HashMap<&'v str, Vec<&'v str>>,
}

impl<'v> AcpsOwn<'v> {
    /// As `whole` draws the ACPs but those `released`, each as its
    /// relationship and its Claim: as they would be read once those ACPs, or
    /// the marks of the goals they name, go.
    pub(crate) fn of(whole: &'v View, released: &HashSet<(&str, &str)>) -> Self {
        let mut named: HashMap<&str, Vec<&str>> = HashMap::new();
        for acp in &whole.acps {
            let (relationship, claim) = (acp.relationship.as_str(), acp.claim.as_str());
            if !released.contains(&(relationship, claim)) {
                named.entry(claim).or_default().push(relationship);
            }
        }
        AcpsOwn { named }
    }

    /// Whether the top goal `goal`, held in `package`, is not one of
    /// `module`'s, where `line_package` answers the package of a
    /// relationship. A reference to the confidence argument's own module
    /// stands for its goal.
    pub(crate) fn excludes(
        &self,
        document: &Document,
        goal: &Node,
        package: Option<&str>,
        module: &str,
        line_package: impl Fn(&str) -> Option<String>,
    ) -> bool {
        let Some(lines) = self.named.get(goal.id.as_str()) else {
            return false;
        };
        match document
            .get(goal.id.as_str())
            .and_then(|goal| tagged_value(goal, ACP_KEY))
        {
            Some(ACP_GOAL) => {
                package.is_some()
                    && lines
                        .iter()
                        .any(|line| line_package(line).as_deref() == package)
            }
            Some(ACP_ARGUMENT) => package != Some(module),
            _ => false,
        }
    }
}

/// The names in `ids`, each once, in order.
fn each_once(ids: &[ElementId]) -> Vec<&str> {
    let mut seen: HashSet<&str> = HashSet::new();
    ids.iter()
        .map(ElementId::as_str)
        .filter(|id| seen.insert(id))
        .collect()
}

/// Draws one relationship that is not hidden (E1 to E11).
#[allow(clippy::too_many_arguments)]
fn relationship<'a>(
    document: &Document,
    element: SacmElement<'a>,
    foreign: &HashSet<&'a str>,
    placeable: &HashMap<&'a str, SacmKind>,
    placeholders: &HashSet<&'a str>,
    relationships: &HashSet<&'a str>,
    reach: &mut HashMap<&'a str, Reach>,
    builder: &mut Builder,
) {
    let id = element.id().as_str();
    let kind = element.kind();

    // E10.
    if matches!(
        kind,
        SacmKind::AssertedArtifactSupport | SacmKind::AssertedArtifactContext
    ) {
        builder.unplaced(id, Code::ArtifactRelationshipNotDrawn);
        return;
    }

    // The style: E5 for a counter, then E9 for a cited relationship, then E1
    // to E4. Every code whose condition holds is sent, whichever style won.
    // A defeated relationship is drawn in its style, with the cross on its
    // first edge (DF4).
    let declaration = element
        .assertion_declaration()
        .unwrap_or(AssertionDeclaration::Asserted);
    let defeated = declaration == AssertionDeclaration::Defeated;
    let style = if element.is_counter() {
        Style::Counter
    } else if element.is_citation() {
        Style::NeutralInGsnDirection
    } else {
        Style::Live
    };
    if element.is_citation() {
        builder.finding(Code::Citation, id, None);
    }
    // E6: a declaration the line does not show. A defeated relationship's
    // is the one its tag records it replaced (DF1), which the cross does
    // not show either.
    let shown = if defeated {
        replaced_relationship_declaration(element).unwrap_or(AssertionDeclaration::Asserted)
    } else {
        declaration
    };
    if shown != AssertionDeclaration::Asserted {
        builder.finding(Code::RelationshipDeclarationNotDrawn, id, None);
    }
    // R13, E11.
    if element.is_abstract() {
        builder.finding(Code::UninstantiatedNotDrawn, id, None);
    }

    // GF-1: a GSN Metamodel line left as read, in GSN's direction; a cited
    // one drawn neutral (E9). GSN has no counter line: one is drawn by E5.
    if style != Style::Counter && crate::metamodel::in_gsn_direction(document, element) {
        let neutral = style == Style::NeutralInGsnDirection;
        gsn_direction(
            element, foreign, placeable, neutral, defeated, reach, builder,
        );
        return;
    }

    // E7: the ends that can be placed. E5: a challenge may point at another
    // relationship, though not at itself.
    let mut target_is_relationship = false;
    let target = match element.target() {
        Some(target) if placeable.contains_key(target.as_str()) => Some(target.as_str()),
        Some(target)
            if style == Style::Counter
                && target.as_str() != id
                && relationships.contains(target.as_str()) =>
        {
            target_is_relationship = true;
            Some(target.as_str())
        }
        Some(target) => {
            builder.finding(Code::EndNotPlaced, id, Some(target.as_str()));
            None
        }
        None => {
            builder.finding(Code::EndNotPlaced, id, None);
            None
        }
    };
    // A source named twice is one premise, and one edge.
    let mut sources: Vec<&'a str> = Vec::new();
    if element.sources().is_empty() {
        builder.finding(Code::EndNotPlaced, id, None);
    }
    let mut seen: HashSet<&'a str> = HashSet::new();
    for source in element.sources() {
        let source = source.as_str();
        if !seen.insert(source) {
            continue;
        }
        if placeable.contains_key(source) {
            sources.push(source);
        } else if placeholders.contains(source) {
            // R16: a Strategy with no Goal yet. The placeholder has its own code.
        } else {
            builder.finding(Code::EndNotPlaced, id, Some(source));
        }
    }

    // E1 and E8: an inference's Strategy. A reasoning anywhere else, on a
    // counter inference (E5) or on another kind of relationship, is not linked.
    let strategy = element.reasoning().and_then(|reasoning| {
        let routable = kind == SacmKind::AssertedInference
            && style != Style::Counter
            && placeable.get(reasoning.as_str()) == Some(&SacmKind::ArgumentReasoning);
        if routable {
            Some(reasoning.as_str())
        } else {
            builder.finding(Code::EndNotPlaced, id, Some(reasoning.as_str()));
            None
        }
    });

    let edge_kind = match (style, kind) {
        (Style::Live, SacmKind::AssertedContext) => EdgeKind::InContextOf,
        (Style::Live, _) => EdgeKind::SupportedBy,
        (Style::Counter, _) => EdgeKind::Challenge,
        (Style::NeutralInGsnDirection, _) => EdgeKind::Neutral,
    };
    let edges_before = builder.edges.len();
    if let Some(target) = target {
        if style == Style::Counter {
            for source in &sources {
                builder.edge(source, target, edge_kind, id);
                if let Some(edge) = builder.edges.last_mut() {
                    edge.to_relationship = target_is_relationship;
                }
            }
        } else if let Some(strategy) = strategy {
            builder.edge(target, strategy, edge_kind, id);
            for source in &sources {
                builder.edge(strategy, source, edge_kind, id);
            }
        } else {
            for source in &sources {
                builder.edge(target, source, edge_kind, id);
            }
        }
    }
    // DF4: every edge of a defeated relationship says so; the layout draws
    // the cross on the first.
    for edge in &mut builder.edges[edges_before..] {
        edge.defeated = defeated;
    }
    if builder.edges.len() == edges_before {
        if let Some(target) = target.filter(|_| target_is_relationship) {
            builder
                .edgeless_challenges
                .push((id.to_owned(), target.to_owned()));
        }
        for claim in each_once(element.meta_claims()) {
            builder.finding(Code::MetaClaimNotDrawn, id, Some(claim));
        }
        builder.unplaced(id, Code::EndNotPlaced);
        return;
    }
    // E11: an ACP on a line GSN puts one on (Table 1:5-1); on a challenge or
    // a line drawn neutral, the link is not drawn.
    if !element.meta_claims().is_empty() {
        for claim in each_once(element.meta_claims()) {
            if style == Style::Live {
                builder.acp_links.push((id.to_owned(), claim.to_owned()));
            } else {
                builder.finding(Code::MetaClaimNotDrawn, id, Some(claim));
            }
        }
    }

    // Reached: only live relationships count (a counter-evidence's source is
    // read once the challenges drawn are known, R9).
    if style == Style::Live {
        if let Some(target) = target {
            reach.entry(target).or_default().target = true;
        }
        for source in sources {
            let entry = reach.entry(source).or_default();
            match kind {
                SacmKind::AssertedEvidence => entry.evidence_source = true,
                SacmKind::AssertedContext => entry.context_source = true,
                _ => entry.other = true,
            }
        }
    }
}

/// GF-1 (GM3): the edges of a GSN Metamodel `SupportedBy` or `InContextOf`
/// left as read ([`crate::metamodel::in_gsn_direction`]): from each source,
/// a conclusion, to the target, a premise, as GSN gives them (v2.2
/// §2.1.1), each end a node or an element kept whole (a Context, a Choice,
/// an away context). An end that is neither cannot be placed (E7); a
/// reasoning is not linked (E8). Its ends are reached as a live line's are,
/// but for a cited one's, drawn `neutral` (E9), which carries no ACP either
/// (E11).
fn gsn_direction<'a>(
    element: SacmElement<'a>,
    foreign: &HashSet<&'a str>,
    placeable: &HashMap<&'a str, SacmKind>,
    neutral: bool,
    defeated: bool,
    reach: &mut HashMap<&'a str, Reach>,
    builder: &mut Builder,
) {
    let id = element.id().as_str();
    let placed = |end: &str| placeable.contains_key(end) || foreign.contains(end);
    let premise = match element.target() {
        Some(target) if placed(target.as_str()) => Some(target.as_str()),
        Some(target) => {
            builder.finding(Code::EndNotPlaced, id, Some(target.as_str()));
            None
        }
        None => {
            builder.finding(Code::EndNotPlaced, id, None);
            None
        }
    };
    if element.sources().is_empty() {
        builder.finding(Code::EndNotPlaced, id, None);
    }
    let mut conclusions: Vec<&'a str> = Vec::new();
    for source in each_once(element.sources()) {
        if placed(source) {
            conclusions.push(source);
        } else {
            builder.finding(Code::EndNotPlaced, id, Some(source));
        }
    }
    if let Some(reasoning) = element.reasoning() {
        builder.finding(Code::EndNotPlaced, id, Some(reasoning.as_str()));
    }
    let kind = if neutral {
        EdgeKind::Neutral
    } else if element.kind() == SacmKind::AssertedContext {
        EdgeKind::InContextOf
    } else {
        EdgeKind::SupportedBy
    };
    let before = builder.edges.len();
    if let Some(premise) = premise {
        for conclusion in &conclusions {
            builder.edge(conclusion, premise, kind, id);
        }
    }
    for edge in &mut builder.edges[before..] {
        edge.defeated = defeated;
    }
    let named = each_once(element.meta_claims());
    if builder.edges.len() == before {
        for claim in named {
            builder.finding(Code::MetaClaimNotDrawn, id, Some(claim));
        }
        builder.unplaced(id, Code::EndNotPlaced);
        return;
    }
    // A cited line (E9): drawn neutral, it carries no ACP (E11), and it
    // reaches nothing.
    if neutral {
        for claim in named {
            builder.finding(Code::MetaClaimNotDrawn, id, Some(claim));
        }
        return;
    }
    for claim in named {
        builder.acp_links.push((id.to_owned(), claim.to_owned()));
    }
    if let Some(premise) = premise.filter(|premise| placeable.contains_key(premise)) {
        let entry = reach.entry(premise).or_default();
        match element.kind() {
            SacmKind::AssertedEvidence => entry.evidence_source = true,
            SacmKind::AssertedContext => entry.context_source = true,
            _ => entry.other = true,
        }
    }
    for conclusion in conclusions {
        if placeable.contains_key(conclusion) {
            reach.entry(conclusion).or_default().target = true;
        }
    }
}

/// GF-1 (GM3): an element of a GSN class with no SACM class, kept whole,
/// drawn neutral with its text and its class's code, in the module that
/// holds it. Its identifier is its id (T1); a Context's `isPublic` and
/// `uninstantiated` are drawn.
fn kept_node(kept: &crate::metamodel::Kept<'_>, builder: &mut Builder) {
    use crate::metamodel::Foreign;
    let code = match kept.class {
        Foreign::Context => Code::GsnContext,
        Foreign::Choice => Code::GsnChoice,
        Foreign::AwayContext => Code::GsnAwayContext,
    };
    builder.finding(code, kept.id, None);
    let holder = kept.holder;
    let module = if matches!(
        holder.kind(),
        SacmKind::ArgumentPackage | SacmKind::ArgumentPackageBinding
    ) {
        Some(holder)
    } else {
        package_of(holder)
    };
    builder.nodes.push(Node {
        id: kept.id.to_owned(),
        kind: NodeKind::Neutral,
        undeveloped: false,
        supported_by_contract: false,
        uninstantiated: kept.uninstantiated,
        defeated: false,
        identifier: kept.id.to_owned(),
        name: kept.name.clone(),
        statement: kept.statement.clone(),
        name_language: kept.name_language.clone(),
        statement_language: kept.statement_language.clone(),
        term: None,
        elsewhere: None,
        away: None,
        public: kept.public,
        reference: None,
        contract: module
            .filter(|module| module.kind() == SacmKind::ArgumentPackageBinding)
            .map(|module| module.id().as_str().to_owned()),
        module: module.map(|module| module.id().as_str().to_owned()),
        module_shown: None,
    });
}

/// GF-1 (GM3): the marks the GSN attributes held with each element read as
/// a GSN class give, drawn as the mapping record's attribute table reads
/// them: a Goal's `undeveloped` as R3's decorator, its
/// `toBeSupportedByContract` as R29's, which excludes it; a Strategy's
/// `undeveloped` as R39's; `uninstantiated` as R13's. Set before the
/// citations are read, so that an away element, whose own are not read,
/// shows those of what it cites (R19).
fn gsn_marks(document: &Document, builder: &mut Builder) {
    for node in &mut builder.nodes {
        let Some(element) = document.get(node.id.as_str()) else {
            continue;
        };
        if element.is_citation() {
            continue;
        }
        let held = crate::metamodel::attributes(element);
        match node.kind {
            NodeKind::Goal if held.supported_by_contract => {
                node.supported_by_contract = true;
                node.undeveloped = false;
            }
            NodeKind::Goal | NodeKind::Strategy if held.undeveloped => {
                node.undeveloped = !node.supported_by_contract;
            }
            _ => {}
        }
        node.uninstantiated |= held.uninstantiated;
    }
}

/// GF-1 (GM3): the other GSN attributes, read as [`gsn_marks`] reads those:
/// `isPublic` as R26's decorator, and a line's `isMany` or `isOptional` as
/// R18's ball on its lines, both at once as no ball (AF-VIEW-016). A ball
/// R18 drew is kept.
fn gsn_attributes(document: &Document, builder: &mut Builder) {
    for node in &mut builder.nodes {
        if let Some(element) = document
            .get(node.id.as_str())
            .filter(|element| !element.is_citation())
        {
            node.public |= crate::metamodel::attributes(element).public;
        }
    }
    let mut lines: Vec<&str> = Vec::new();
    for edge in &builder.edges {
        if !lines.contains(&edge.relationship.as_str()) {
            lines.push(edge.relationship.as_str());
        }
    }
    let mut balls: Vec<(String, MultiplicityKind)> = Vec::new();
    let mut both: Vec<String> = Vec::new();
    for line in lines {
        let Some(element) = document.get(line) else {
            continue;
        };
        match crate::metamodel::attributes(element) {
            crate::metamodel::Attributes {
                many: true,
                optional: true,
                ..
            } => both.push(line.to_owned()),
            crate::metamodel::Attributes { many: true, .. } => {
                balls.push((line.to_owned(), MultiplicityKind::Many));
            }
            crate::metamodel::Attributes { optional: true, .. } => {
                balls.push((line.to_owned(), MultiplicityKind::Optional));
            }
            _ => {}
        }
    }
    for line in both {
        builder.finding(Code::MultiplicityNotDrawn, &line, None);
    }
    for (line, kind) in balls {
        for edge in &mut builder.edges {
            if edge.relationship == line
                && !edge.to_relationship
                && matches!(edge.kind, EdgeKind::SupportedBy | EdgeKind::InContextOf)
                && edge.multiplicity.is_none()
            {
                edge.multiplicity = Some(Multiplicity { kind, label: None });
            }
        }
    }
}

/// The goals of the argument package `module` that a module reference
/// naming it stands for, in the view's order, where `view` is the whole
/// case's view of `document`: with an interface of its own (MX6 c, M7), the
/// goals that one publishes, those it promotes from a module inside among
/// them (W107), and not a goal only a module inside publishes; with none
/// but held in a module that has one, the goals of it that an interface of a
/// module around it publishes (#1755); otherwise its top goals, those held in it at any
/// depth that no `SupportedBy` line from another of its nodes reaches, but
/// not an ACP's own goal ([`AcpsOwn`], #1827). A
/// counter goal is neither, and nor is a goal of a contract module held in
/// it, which is a module of its own. For a contract module (R30) that a contract
/// reference names, its top goals alike: the away goals that no node of it
/// supports, whatever interface holds it. The evidence trace of SCCG's EV.1
/// and a review packet's `EVIDENCE_PATH` follow a module reference into
/// them, as they follow an away goal to the goal it cites (V16; decided by
/// the user on 6 December 2026), and a contract reference into its
/// contract module's (decided by the user on 6 December 2026, with the
/// contracts plan's K2).
pub fn referenced_goals<'v>(document: &Document, view: &'v View, module: &str) -> Vec<&'v str> {
    crate::across::goals_of(document, view, [module])
        .remove(module)
        .unwrap_or_default()
}

/// GF-1: whether a GSN Metamodel file marks the goal `node` of `module`
/// itself public in it, by `isPublic`.
pub(crate) fn marked_public(document: &Document, node: &Node, module: &str) -> bool {
    node.module.as_deref() == Some(module)
        && document
            .get(node.id.as_str())
            .is_some_and(|goal| crate::metamodel::attributes(goal).public)
}

/// The goals a module reference naming `module` may stand for, in the
/// view's order: each Goal held in it at any depth that is no counter goal,
/// nor of a contract module held in it.
pub(crate) fn goals_in<'v>(document: &Document, view: &'v View, module: &str) -> Vec<&'v Node> {
    // Held in it at any depth, but not in a contract module inside it, which
    // is a module of its own (R30), named by a contract reference.
    let held = |id: &str| crate::wellformed::within(document, id, module);
    let own = |node: &Node| {
        node.contract
            .as_deref()
            .is_none_or(|contract| contract == module)
    };
    let counter: HashSet<&str> = view
        .edges
        .iter()
        .filter(|edge| edge.kind == EdgeKind::Challenge)
        .map(|edge| edge.from.as_str())
        .collect();
    view.nodes
        .iter()
        .filter(|node| {
            node.kind == NodeKind::Goal
                && !counter.contains(node.id.as_str())
                && own(node)
                && held(&node.id)
        })
        .collect()
}

/// MX5: the module identifier GSN draws for an argument package or an
/// interface: its name, or its id when it has no name, or when another
/// argument package or interface of the document has the same name. "The
/// module identifier must uniquely identify an argument module" (GSN v2
/// §2.5.2.6). Nothing is stored.
pub fn module_identifier(document: &Document, module: &str) -> Option<String> {
    let module = document.get(module)?;
    Some(ModuleNames::new(document).identifier(module))
}

/// How many argument packages and interfaces have each name, counted once
/// for a view (MX5): the case's apart from each pattern package's, whose
/// names and identifiers are its own (R35, #889).
pub(crate) struct ModuleNames {
    /// The names of the case's modules (`None`), and of each pattern
    /// package's, by its id.
    scopes: HashMap<Option<Rc<str>>, Scope>,
    /// Each module's and contract module's scope, by its id. A pattern
    /// package's id is held once, however many modules it has.
    scope_of: HashMap<String, Option<Rc<str>>>,
    /// No names: the scope of a case with no module.
    none: Scope,
}

/// The modules' names of the case, or of one pattern package.
#[derive(Default)]
struct Scope {
    counts: HashMap<String, usize>,
    /// How many contract modules (`ArgumentPackageBinding`s) have each
    /// name: a contract identifier is unique among modules and contracts
    /// both (R28).
    contracts: HashMap<String, usize>,
    /// Every module's id: a name that is another module's id is not used,
    /// since that module may be named by its id.
    ids: HashSet<String>,
    /// Every contract module's id, which only a contract identifier avoids:
    /// a module's identifier is as MX5 gives it, contracts or none. A
    /// contract that falls back to its id, when that id is a module's
    /// name, is drawn alike with that module; no file has one.
    contract_ids: HashSet<String>,
}

impl ModuleNames {
    pub(crate) fn new(document: &Document) -> Self {
        let mut scopes: HashMap<Option<Rc<str>>, Scope> = HashMap::new();
        let mut scope_of = HashMap::new();
        let mut packages: HashMap<&str, Rc<str>> = HashMap::new();
        for module in document.elements() {
            let contract = module.kind() == SacmKind::ArgumentPackageBinding;
            if !contract && !is_module(module.kind()) {
                continue;
            }
            let held = af_terms::scope::pattern_package_of(document, module).map(|package| {
                let id = package.id().as_str();
                Rc::clone(packages.entry(id).or_insert_with(|| Rc::from(id)))
            });
            let scope = scopes.entry(held.clone()).or_default();
            scope_of.insert(module.id().as_str().to_owned(), held);
            let (counted, ids) = if contract {
                (&mut scope.contracts, &mut scope.contract_ids)
            } else {
                (&mut scope.counts, &mut scope.ids)
            };
            ids.insert(module.id().as_str().to_owned());
            if let Some(name) = module_name(module) {
                *counted.entry(name.to_owned()).or_default() += 1;
            }
        }
        ModuleNames {
            scopes,
            scope_of,
            none: Scope::default(),
        }
    }

    /// The names among which `module` is identified: its pattern
    /// package's, or else the case's. Anything else is in the scope of the
    /// pattern package among its containers that holds a module, if any.
    fn scope(&self, module: SacmElement<'_>) -> &Scope {
        let found = match self.scope_of.get(module.id().as_str()) {
            Some(held) => self.scopes.get(held),
            None => {
                let held = std::iter::once(module)
                    .chain(module.ancestors())
                    .map(|holder| Some(Rc::from(holder.id().as_str())))
                    .find(|held| self.scopes.contains_key(held));
                self.scopes.get(&held.flatten())
            }
        };
        found.unwrap_or(&self.none)
    }

    /// The module identifier of `module` (MX5): its name when no other
    /// module of its scope has that name or is that id, else its id. Ids
    /// are unique, so no two modules of a scope are named alike.
    fn of(&self, module: SacmElement<'_>) -> String {
        let own = module.id().as_str();
        let scope = self.scope(module);
        match module_name(module) {
            Some(name)
                if scope.counts.get(name).copied().unwrap_or_default() <= 1
                    && (name == own || !scope.ids.contains(name)) =>
            {
                name.to_owned()
            }
            _ => own.to_owned(),
        }
    }

    /// The identifier of `module` as GSN draws it: a contract module's
    /// (R28) for an `ArgumentPackageBinding`, a module's (MX5) for anything
    /// else.
    pub(crate) fn identifier(&self, module: SacmElement<'_>) -> String {
        if module.kind() == SacmKind::ArgumentPackageBinding {
            self.of_contract(module)
        } else {
            self.of(module)
        }
    }

    /// The contract identifier of the binding `contract` (R28): its name
    /// when no module or other contract has that name or is that id, else
    /// its id, as [`ModuleNames::of`] gives a module's (MX5).
    fn of_contract(&self, contract: SacmElement<'_>) -> String {
        let own = contract.id().as_str();
        let scope = self.scope(contract);
        match module_name(contract) {
            Some(name)
                if scope.counts.get(name).copied().unwrap_or_default()
                    + scope.contracts.get(name).copied().unwrap_or_default()
                    <= 1
                    && (name == own
                        || !(scope.ids.contains(name) || scope.contract_ids.contains(name))) =>
            {
                name.to_owned()
            }
            _ => own.to_owned(),
        }
    }
}

/// A module, for MX5: an argument package or an interface of one, which
/// SACM 2.3 makes a kind of argument package (§11.6).
pub(crate) fn is_module(kind: SacmKind) -> bool {
    matches!(
        kind,
        SacmKind::ArgumentPackage | SacmKind::ArgumentPackageInterface
    )
}

/// A module's name, trimmed, when it has one that is not blank.
fn module_name(module: SacmElement<'_>) -> Option<&str> {
    module
        .name()
        .and_then(|name| name.content())
        .map(str::trim)
        .filter(|name| !name.is_empty())
}

/// Where each node of the views cited into is, and which of them challenge:
/// this file's (`None`) and each linked file's, by its part. A case may cite
/// as many elements as it has.
#[derive(Default)]
struct Places(HashMap<Option<String>, Place>);

#[derive(Default)]
struct Place {
    nodes: HashMap<String, usize>,
    challenging: HashSet<String>,
}

impl Places {
    fn of(&mut self, part: Option<&str>, nodes: &[Node], edges: &[Edge]) -> &Place {
        self.0.entry(part.map(str::to_owned)).or_insert_with(|| {
            let mut place = Place::default();
            for (at, node) in nodes.iter().enumerate() {
                place.nodes.entry(node.id.clone()).or_insert(at);
            }
            let challenges = edges.iter().filter(|edge| edge.kind == EdgeKind::Challenge);
            place.challenging = challenges.map(|edge| edge.from.clone()).collect();
            place
        })
    }
}

/// R19 to R23 and R25: reads the citation drawn as `builder.nodes[index]`,
/// which `node` drew neutral, as an away goal, assumption or justification
/// (a `Claim`), or an away solution or context (an `ArtifactReference`), or
/// leaves it neutral with its code. Every other node is drawn by now, so
/// the cited element's kind and text are known. One that cites by `href`
/// an element of a linked file read is read the same way, against that
/// file's own view (module files plan SF3).
fn away(
    document: &Document,
    linked: &Linked<'_>,
    names: &ModuleNames,
    places: &mut Places,
    index: usize,
    builder: &mut Builder,
) {
    let id = builder.nodes[index].id.clone();
    let Some(element) = document.get(id.as_str()) else {
        return;
    };
    let Through {
        cited,
        interface,
        file,
    } = match cited_through(document, linked, element) {
        Ok(found) => found,
        Err(code) => {
            builder.finding(code, &id, None);
            return;
        }
    };
    let cited_id = cited.id().as_str();
    // The view the cited element is drawn in: this file's, or the linked
    // file's own.
    let (nodes, edges) = match &file {
        Some((_, read)) => (&read.view.nodes, &read.view.edges),
        None => (&builder.nodes, &builder.edges),
    };
    // The cited element as the view draws it; one it does not draw (a
    // placeholder, a description, a hidden element) is no away element's.
    let place = places.of(file.as_ref().map(|(part, _)| *part), nodes, edges);
    let Some(repeated) = place.nodes.get(cited_id).map(|at| nodes[*at].clone()) else {
        builder.finding(Code::NotAway, &id, None);
        return;
    };
    // MX7: which kinds repeat which. A counter goal or counter evidence
    // challenges; repeated as support it would argue for what it argues
    // against.
    let counter = place.challenging.contains(cited_id);
    // An element of its own module, argument package or contract module, is
    // not away (R22). One of a linked file is always another module's.
    let Some(home) = package_of(cited) else {
        builder.finding(Code::NotAway, &id, None);
        return;
    };
    if file.is_none()
        && package_of(element).map(|package| package.id().clone()) == Some(home.id().clone())
    {
        builder.finding(Code::Citation, &id, None);
        return;
    }
    let claimed = matches!(
        repeated.kind,
        NodeKind::Goal | NodeKind::Assumption | NodeKind::Justification
    ) && cited.kind() == SacmKind::Claim;
    // R25: an away solution or context repeats a Solution or a Context, an
    // `ArtifactReference` as the citing one is.
    let referenced = matches!(repeated.kind, NodeKind::Solution | NodeKind::Context)
        && cited.kind() == SacmKind::ArtifactReference;
    let declaration = element.assertion_declaration();
    match element.kind() {
        SacmKind::Claim if claimed && !counter => {
            // R23 (MX3): `asCited`, or the cited element's own kind.
            let agrees = match declaration.unwrap_or(AssertionDeclaration::Asserted) {
                AssertionDeclaration::AsCited => true,
                AssertionDeclaration::Asserted => repeated.kind == NodeKind::Goal,
                AssertionDeclaration::Assumed => repeated.kind == NodeKind::Assumption,
                AssertionDeclaration::Axiomatic => repeated.kind == NodeKind::Justification,
                _ => false,
            };
            if !agrees {
                builder.finding(Code::AwayDeclaration, &id, None);
                return;
            }
        }
        // An `ArtifactReference` has no declaration (SACM 2.3 §11.7, §11.9:
        // an `ArgumentAsset`, not an `Assertion`), so R23 has nothing to
        // read.
        SacmKind::ArtifactReference if referenced && !counter => {}
        _ => {
            builder.finding(Code::NotAway, &id, None);
            return;
        }
    }
    // R1: a recorded type on the away element agrees with its own class and
    // declaration, or is not used; the kind drawn is the cited element's
    // either way.
    match recorded_type(element) {
        Recorded::None => {}
        Recorded::Kind(kind) if agrees_with(kind, element.kind(), declaration) => {}
        Recorded::Declared(kind) if agrees_with_class(kind, element.kind()) => {}
        Recorded::Kind(_) | Recorded::Declared(_) | Recorded::Unusable => {
            builder.finding(Code::RecordedTypeNotUsed, &id, None);
        }
    }
    let module = interface.unwrap_or(home);
    // MX5 names a linked file's module as that file names it; its ids are
    // that file's, behind its document part.
    let (module_name, qualified) = match &file {
        Some((part, read)) => (read.modules().1.identifier(module), Some(*part)),
        None => (names.identifier(module), None),
    };
    let qualify = |id: &str| match qualified {
        Some(part) => format!("{part}#{id}"),
        None => id.to_owned(),
    };
    let node = &mut builder.nodes[index];
    node.kind = repeated.kind;
    node.undeveloped = repeated.undeveloped;
    // DF7: the cited element's defeat, which `asCited` derives (§11.8); an
    // away element is never defeated on its own (R23 reads its declaration).
    node.defeated = repeated.defeated;
    // R31: in a contract module the cited goal's to-be-supported-by-contract
    // mark is not repeated. The decorator "cannot be used within a contract
    // module" (GSN v3 Table 1:4-1), whose top away goal references just
    // such a goal (§2:9.4.3) and is drawn without it (Figure 2:9-1).
    node.supported_by_contract = repeated.supported_by_contract && node.contract.is_none();
    node.identifier = repeated.identifier;
    node.name = repeated.name;
    node.statement = repeated.statement;
    node.name_language = repeated.name_language;
    node.statement_language = repeated.statement_language;
    node.term = None;
    node.away = Some(Away {
        cites: qualify(cited_id),
        module: qualify(module.id().as_str()),
        module_name,
        package: qualify(home.id().as_str()),
        file: qualified.map(str::to_owned),
        differs: Vec::new(),
        unpublished: None,
    });
    if let Some((_, read)) = &file {
        let differs = crate::wellformed::differing(document, element, read.document, cited, node);
        // Cited through an interface, it is published by it (R20).
        let (interfaced, names) = read.modules();
        let unpublished = interface
            .is_none()
            .then(|| interfaced.withholds(read.document, cited_id, None))
            .flatten()
            .and_then(|module| read.document.get(module.as_str()))
            .map(|module| names.identifier(module));
        if let Some(away) = node.away.as_mut() {
            away.differs = differs;
            away.unpublished = unpublished;
        }
    }
}

/// What a citation repeats, read through: the element, the first interface
/// it goes through, which is the module it names, and the linked file that
/// holds them when the citation names one by `href`.
pub(crate) struct Through<'d, 'l> {
    pub(crate) cited: SacmElement<'d>,
    pub(crate) interface: Option<SacmElement<'d>>,
    pub(crate) file: Option<(&'l str, &'l LinkedDocument<'d>)>,
}

/// R20, R21, R22: the element a citation repeats, read through citations
/// in interfaces (MX9), and the first interface it goes through, which is
/// the module it names. A citation by `href` reads through into a linked
/// file read, once: there, the chain goes on in that file, and an `href`
/// out of it is not followed (module files plan SF3). A code when it
/// repeats none: an `href` into a file not read (AF-VIEW-020), into one
/// tried and not read (AF-VIEW-026), or of an id the file does not hold
/// (AF-VIEW-027); or a citation that names nothing, a citation of a
/// citation outside an interface, a chain that returns or goes through more
/// than [`crate::interfaces::PROMOTED_MAX`] interfaces, or an interface that
/// does not implement a package holding what it cites (AF-VIEW-019).
pub(crate) fn cited_through<'d, 'l>(
    document: &'d Document,
    linked: &'l Linked<'d>,
    element: SacmElement<'d>,
) -> Result<Through<'d, 'l>, Code> {
    let mut visited: HashSet<&str> = HashSet::from([element.id().as_str()]);
    let mut interfaces: Vec<SacmElement<'d>> = Vec::new();
    let mut within: &'d Document = document;
    let mut file: Option<(&'l str, &'l LinkedDocument<'d>)> = None;
    let mut citing = element;
    loop {
        let hrefs = citing.hrefs(ReferenceEnd::CitedElement);
        let cited = if let Some(href) = hrefs.first() {
            // Into a linked file, once, and only from this file's own
            // citations: an interface of this file cannot publish another
            // file's element (§11.6).
            if file.is_some() || !interfaces.is_empty() {
                return Err(Code::CitesAnotherFile);
            }
            let (part, read) = linked
                .files
                .get_key_value(href.document())
                .ok_or(Code::CitesAnotherFile)?;
            let read = read.as_ref().ok_or(Code::LinkedFileNotRead)?;
            let cited = read
                .document
                .get(href.fragment())
                .ok_or(Code::LinkedElementMissing)?;
            within = read.document;
            file = Some((part.as_str(), read));
            // Ids are each file's own: start counting again in this one.
            visited.clear();
            cited
        } else {
            citing
                .cited_element()
                .and_then(|cited| within.get(cited.as_str()))
                .ok_or(Code::NotAway)?
        };
        if !visited.insert(cited.id().as_str()) {
            return Err(Code::NotAway);
        }
        if !cited.is_citation() {
            // Each interface implements a package that holds the element,
            // at any depth: its own, or one it promotes from (§1:4.6.5).
            let held = |interface: &SacmElement<'d>| {
                interface.implements().is_some_and(|implemented| {
                    let mut holder = cited.parent();
                    while let Some(container) = holder {
                        if container.id() == implemented
                            && container.kind() == SacmKind::ArgumentPackage
                        {
                            return true;
                        }
                        holder = container.parent();
                    }
                    false
                })
            };
            if !interfaces.iter().all(held) {
                return Err(Code::NotAway);
            }
            return Ok(Through {
                cited,
                interface: interfaces.first().copied(),
                file,
            });
        }
        // A citation is read through only in an interface (§11.6); any
        // other is an ordinary away element, a signpost.
        let interface = cited
            .parent()
            .filter(|parent| parent.kind() == SacmKind::ArgumentPackageInterface)
            .ok_or(Code::NotAway)?;
        if interfaces.len() == crate::interfaces::PROMOTED_MAX {
            return Err(Code::NotAway);
        }
        interfaces.push(interface);
        citing = cited;
    }
}

/// Draws one node (R1 to R13) with its text (T1 to T3).
fn node(
    document: &Document,
    names: &ModuleNames,
    element: SacmElement<'_>,
    reached: Reach,
    language: &str,
    builder: &mut Builder,
) {
    let id = element.id().as_str();
    // DF3: a defeated Claim is read by the declaration DF2's tag records it
    // replaced; with none, by a type R1 records, and otherwise its kind is
    // unknown (R7). A citation's own declaration is R23's.
    let defeated = element.kind() == SacmKind::Claim
        && !element.is_citation()
        && element.assertion_declaration() == Some(AssertionDeclaration::Defeated);
    let replaced = defeated.then(|| replaced_declaration(element)).flatten();
    let declaration = replaced.or(element.assertion_declaration());
    let mut reference: Option<Reference> = None;

    // R12, then R1, then R27 and R28, then R2 to R11. A citation is neutral
    // until `away` reads it (R19 to R23), which sends its code.
    let (kind, mut undeveloped) = if element.is_citation() {
        (NodeKind::Neutral, false)
    } else {
        // A defeated Claim with no tag declares nothing a recorded type
        // could disagree with: the defeat took the one slot (DF3).
        let unrecorded = defeated && replaced.is_none();
        let recorded = match recorded_kind(element, declaration, unrecorded) {
            Ok(recorded) => recorded,
            Err(()) => {
                builder.finding(Code::RecordedTypeNotUsed, id, None);
                None
            }
        };
        // GF-1: a Claim read as a GSN class R1 does not draw (an away goal,
        // assumption or justification that is no citation) is drawn
        // neutral: its declaration, which v2.2 pins to `asserted`, cannot
        // say which it is (principle 3).
        let undrawn_gsn = element.kind() == SacmKind::Claim
            && crate::metamodel::gsn_class(element).is_some_and(|class| gsn_kind(class).is_none());
        match (recorded, referenced_module(document, element, reached)) {
            (None, _) if undrawn_gsn => {
                // Said once: a tag that disagrees has said it already.
                let said = builder.findings.iter().any(|finding| {
                    finding.code == Code::RecordedTypeNotUsed && finding.element == id
                });
                if !said {
                    builder.finding(Code::RecordedTypeNotUsed, id, None);
                }
                (NodeKind::Neutral, false)
            }
            (Some(kind), _) => (
                NodeKind::from_element_kind(kind),
                kind == ElementKind::Goal
                    && declaration == Some(AssertionDeclaration::NeedsSupport),
            ),
            (None, Some((kind, named))) => {
                // R28: a contract reference opens its contract module
                // (R30), unless R15 keeps that binding's elements out.
                let (identifier, opens) = if kind == NodeKind::ContractReference {
                    let opens = is_contract_module(named);
                    if !opens {
                        builder.finding(Code::ContractNotDrawn, id, None);
                    }
                    (names.of_contract(named), opens)
                } else {
                    // R27: a module reference opens its module: its
                    // argument view, or, for a module of modules with no
                    // argument (MX21), its architecture view (contracts
                    // plan CA9, K3).
                    (names.of(named), true)
                };
                reference = Some(Reference {
                    names: named.id().as_str().to_owned(),
                    identifier,
                    opens,
                });
                (kind, false)
            }
            (None, None) => by_class(element, declaration, reached, builder),
        }
    };

    // R37: an `ArgumentReasoning` drawn as a Strategy whose role tags all
    // say `Choice` is a choice; a role `Choice` anywhere else is not drawn.
    let kind = if element.is_citation() {
        kind
    } else {
        match choice_role(element) {
            None => kind,
            Some(true) if kind == NodeKind::Strategy => {
                choice_bounds_agree(element, builder);
                NodeKind::Choice
            }
            Some(_) => {
                builder.finding(Code::ChoiceNotDrawn, id, None);
                kind
            }
        }
    };

    // R29 (MX18): the declaration `needsSupport` is the one slot both marks
    // share, and the tag says which. A citation's own tags are kept and not
    // drawn (R12). A counter goal is not marked (W70, AF-EDIT-078): no away
    // goal repeats it (MX7), so no contract could take up its support.
    let mut supported_by_contract = false;
    if !element.is_citation() {
        let counter = || {
            builder
                .edges
                .iter()
                .any(|edge| edge.kind == EdgeKind::Challenge && edge.from == id)
        };
        match all_true(element, SUPPORTED_BY_CONTRACT_KEY) {
            None => {}
            Some(true) if kind == NodeKind::Goal && undeveloped && !counter() => {
                undeveloped = false;
                supported_by_contract = true;
            }
            Some(_) => builder.finding(Code::ContractMarkNotDrawn, id, None),
        }
        // R39: a Strategy has no declaration, so the tag alone marks it. A
        // Goal's mark is its declaration (R3), whatever a tag says.
        match all_true(element, UNDEVELOPED_KEY) {
            None => {}
            Some(true) if kind == NodeKind::Strategy => undeveloped = true,
            Some(_) => builder.finding(Code::UndevelopedMarkNotDrawn, id, None),
        }
    }

    // R13 is drawn, as the node's `uninstantiated`; E11.
    if !element.meta_claims().is_empty() {
        builder.finding(Code::MetaClaimNotDrawn, id, None);
    }
    // E12.
    if element.structure().is_some() {
        builder.finding(Code::StructureNotDrawn, id, None);
    }

    let (name, statement, term) = drawn_texts(document, element, kind, language);
    let (name_language, statement_language) =
        drawn_languages(document, element, term.as_ref(), language);
    // T1, and for a module or contract reference the identifier of what it
    // names (Table 1:4-1: "{module Identifier}"); its own is kept, not
    // drawn.
    let identifier = match &reference {
        Some(reference) => reference.identifier.clone(),
        None => tagged_value(element, GSN_IDENTIFIER_KEY)
            .filter(|identifier| !identifier.is_empty())
            .unwrap_or(id)
            .to_owned(),
    };

    builder.nodes.push(Node {
        id: id.to_owned(),
        elsewhere: None,
        kind,
        undeveloped,
        supported_by_contract,
        uninstantiated: element.is_abstract(),
        defeated,
        identifier,
        name,
        statement,
        name_language,
        statement_language,
        term,
        away: None,
        public: false,
        reference,
        contract: package_of(element)
            .filter(|module| module.kind() == SacmKind::ArgumentPackageBinding)
            .map(|module| module.id().as_str().to_owned()),
        module: package_of(element).map(|module| module.id().as_str().to_owned()),
        module_shown: None,
    });
}

/// R27, R28 (modular plan MX17): the module or contract module an
/// `ArtifactReference` names, read before R9 and R10, and what it is drawn
/// as: a module reference when it names, by id and with no `href`, exactly
/// one `ArgumentPackage`; a contract reference when that one element is an
/// `ArgumentPackageBinding`. Reached only as the source of `AssertedEvidence`
/// (support) or `AssertedContext` (context), either or both (Table 1:4-1:
/// "in support and/or as context"), or not at all; as a target too, a line
/// drawn from it as the file says, which AF-GSN-017 reports. As the source
/// of any other relationship, or as counter-evidence, R9 to R11 read it as
/// before. `None` for anything else.
fn referenced_module<'d>(
    document: &'d Document,
    element: SacmElement<'d>,
    reached: Reach,
) -> Option<(NodeKind, SacmElement<'d>)> {
    if element.kind() != SacmKind::ArtifactReference
        || reached.other
        || reached.counter_evidence_source
        || !element
            .hrefs(ReferenceEnd::ReferencedArtifactElement)
            .is_empty()
    {
        return None;
    }
    let [named] = element.references(ReferenceEnd::ReferencedArtifactElement) else {
        return None;
    };
    let named = document.get(named.as_str())?;
    match named.kind() {
        SacmKind::ArgumentPackage => Some((NodeKind::ModuleReference, named)),
        SacmKind::ArgumentPackageBinding => Some((NodeKind::ContractReference, named)),
        _ => None,
    }
}

/// The `lang` of the name and of the statement [`drawn_texts`] gives
/// `element`, whose term context is `term`: what shows the text gives it
/// (WCAG 3.1.2). `None` for a text with none (LG8) or no text; a term's
/// text (its `value`, drawn where it has no name) is in no language.
fn drawn_languages(
    document: &Document,
    element: SacmElement<'_>,
    term: Option<&TermContext>,
    language: &str,
) -> (Option<String>, Option<String>) {
    let of = |element: SacmElement<'_>| {
        let name = element
            .name()
            .filter(|name| {
                name.is_expression_lang_string()
                    || name.content().is_some_and(|text| !text.trim().is_empty())
            })
            .and_then(af_terms::text::marked_language)
            .map(str::to_owned);
        let statement = element
            .descriptions()
            .next()
            .and_then(|description| description.content())
            .and_then(|content| {
                af_terms::text::in_language_tag(document, content.values(), language)
            })
            .map(str::to_owned);
        (name, statement)
    };
    let (name, statement) = of(element);
    let Some(term) = term else {
        return (name, statement);
    };
    let term_element = document.get(term.term.as_str());
    let (term_name, term_statement) = term_element.map(of).unwrap_or_default();
    // A term with no name is labelled by its text, which is in no language
    // (L8, LG7): not read as English, as a name with no `lang` is (#1307).
    let term_named = term_element
        .and_then(|element| element.name())
        .and_then(|name| name.content())
        .is_some_and(|text| !text.trim().is_empty());
    let term_name = if term_named {
        term_name
    } else {
        Some(af_terms::text::NO_LANGUAGE.to_owned())
    };
    (
        if term.name { term_name } else { name },
        if term.statement {
            term_statement
        } else {
            statement
        },
    )
}

/// The name (T2) and statement (T3, in `language`) the view draws for
/// `element`, drawn as `kind`, and its term when it is a term context: each
/// text a term context has none of is its term's, label and definition
/// (T4). AF-GSN-015 compares an away element's own texts with these.
pub(crate) fn drawn_texts(
    document: &Document,
    element: SacmElement<'_>,
    kind: NodeKind,
    language: &str,
) -> (Option<String>, Option<String>, Option<TermContext>) {
    let mut name = element
        .name()
        .and_then(|name| name.content())
        .map(str::to_owned);
    let mut statement = element
        .descriptions()
        .next()
        .and_then(|description| description.content())
        .and_then(|content| af_terms::text::in_language(document, content.values(), language))
        .map(str::to_owned);
    // T4: each text the context has none of is the term's, read now.
    let term = (kind == NodeKind::Context)
        .then(|| context_term(document, element, language))
        .flatten()
        .map(|term| {
            let blank = |text: &Option<String>| text.as_deref().is_none_or(|t| t.trim().is_empty());
            let own_name = !blank(&name);
            let own_statement = !blank(&statement);
            if !own_name {
                name = Some(term.label().to_owned());
            }
            if !own_statement {
                statement = term.definition.clone();
            }
            TermContext {
                term: term.id,
                name: !own_name,
                statement: !own_statement,
            }
        });
    (name, statement, term)
}

/// T4: the term an `ArtifactReference` drawn as a Context names, when it
/// names exactly one element, by id and with no `href`, and that element is
/// a `Term` or an `Expression` of the document.
fn context_term(
    document: &Document,
    element: SacmElement<'_>,
    language: &str,
) -> Option<af_terms::Term> {
    if element.kind() != SacmKind::ArtifactReference
        || !element
            .hrefs(ReferenceEnd::ReferencedArtifactElement)
            .is_empty()
    {
        return None;
    }
    let [referenced] = element.references(ReferenceEnd::ReferencedArtifactElement) else {
        return None;
    };
    af_terms::term(document, document.get(referenced.as_str())?, language)
}

/// R2 to R11: the kind from the element's class, declaration and reach.
fn by_class(
    element: SacmElement<'_>,
    declaration: Option<AssertionDeclaration>,
    reached: Reach,
    builder: &mut Builder,
) -> (NodeKind, bool) {
    let id = element.id().as_str();
    match element.kind() {
        SacmKind::Claim => match declaration.unwrap_or(AssertionDeclaration::Asserted) {
            // R2, R6.
            AssertionDeclaration::Asserted => (NodeKind::Goal, false),
            // R3.
            AssertionDeclaration::NeedsSupport => (NodeKind::Goal, true),
            // R4.
            AssertionDeclaration::Assumed => (NodeKind::Assumption, false),
            // R5.
            AssertionDeclaration::Axiomatic => (NodeKind::Justification, false),
            // R7: `defeated`, `asCited`, and any literal a later SACM adds.
            _ => {
                builder.finding(Code::DeclarationHasNoShape, id, None);
                (NodeKind::Neutral, false)
            }
        },
        // R8.
        SacmKind::ArgumentReasoning => (NodeKind::Strategy, false),
        // R9, R10, R11. Evidence for, or against (counter-evidence), is a
        // Solution.
        _ => match (
            reached.evidence_source || reached.counter_evidence_source,
            reached.context_source,
            reached.other || reached.target,
        ) {
            (true, false, false) => (NodeKind::Solution, false),
            (false, true, false) => (NodeKind::Context, false),
            _ => {
                builder.finding(Code::ArtifactReferenceNotPlaced, id, None);
                (NodeKind::Neutral, false)
            }
        },
    }
}

/// R1: the type an element's tags or GSN class record, where it is used:
/// `Ok(None)` for none, `Err` for one that is not (AF-VIEW-001, said by
/// [`node`]). `unrecorded`: a defeated Claim with no tag of the
/// declaration it replaced (DF3).
fn recorded_kind(
    element: SacmElement<'_>,
    declaration: Option<AssertionDeclaration>,
    unrecorded: bool,
) -> Result<Option<ElementKind>, ()> {
    match recorded_type(element) {
        Recorded::None => Ok(None),
        Recorded::Kind(kind)
            if unrecorded
                && matches!(
                    kind,
                    ElementKind::Goal | ElementKind::Assumption | ElementKind::Justification
                ) =>
        {
            Ok(Some(kind))
        }
        Recorded::Kind(kind) if agrees_with(kind, element.kind(), declaration) => Ok(Some(kind)),
        Recorded::Declared(kind) if agrees_with_class(kind, element.kind()) => Ok(Some(kind)),
        Recorded::Kind(_) | Recorded::Declared(_) | Recorded::Unusable => Err(()),
    }
}

/// Whether the view draws `element` by the lines that reach it: an
/// `ArtifactReference` that is no citation and records no type it uses
/// (R1), drawn as a module or contract reference (R27, R28) or a
/// Solution, a Context or neutral (R9 to R11) by how live relationships
/// reach it, as [`node`] draws it. Any other element is drawn by its class,
/// declaration, recorded type or citation, which no line changes (#1365).
pub(crate) fn drawn_by_lines(element: SacmElement<'_>) -> bool {
    element.kind() == SacmKind::ArtifactReference
        && !element.is_citation()
        && matches!(
            recorded_kind(element, element.assertion_declaration(), false),
            Ok(None) | Err(())
        )
}

/// What an element's tagged values, or the GSN class it was read as,
/// record about its GSN type (R1).
enum Recorded {
    None,
    Kind(ElementKind),
    /// The GSN class the element was read as (`SacmElement::subclass`), a
    /// GSN Metamodel file's: drawn as that whatever its declaration says,
    /// which v2.2 pins to `asserted` (R1 extended, GSN Metamodel files plan
    /// GM3). Every tag on it names the same kind; one that does not makes
    /// it `Unusable`.
    Declared(ElementKind),
    /// A type this step does not draw, or tags that disagree.
    Unusable,
}

fn recorded_type(element: SacmElement<'_>) -> Recorded {
    let mut found: Vec<Option<ElementKind>> = Vec::new();
    // R1 extended (GM3): a GSN class declared as a subclass is a recorded
    // type, as `sacm.import.extensionType` is. One R1 does not draw (an
    // away class, a module reference) is drawn by the rule for its own
    // class (R19, R27), so it records nothing here.
    let declared = element
        .subclass()
        .filter(|class| GSN_NAMESPACES.contains(&class.namespace()))
        .and_then(|class| gsn_kind(class.name()));
    found.extend(declared.map(Some));
    for tag in element.tagged_values() {
        let Some(key) = first_content(tag.key()) else {
            continue;
        };
        let value = first_content(tag.content()).unwrap_or_default();
        match key {
            EXTENSION_TYPE_KEY => {
                if let Some(recorded) = extension_type(value) {
                    found.push(recorded);
                }
            }
            // Only `Justification` is a role the C++ application wrote.
            GSN_ROLE_KEY if value == "Justification" => {
                found.push(Some(ElementKind::Justification));
            }
            IMPORT_DECLARATION_KEY if value == "justification" => {
                found.push(Some(ElementKind::Justification));
            }
            _ => {}
        }
    }
    match found.split_first() {
        None => Recorded::None,
        Some((Some(first), rest)) if rest.iter().all(|kind| *kind == Some(*first)) => {
            if declared.is_some() {
                Recorded::Declared(*first)
            } else {
                Recorded::Kind(*first)
            }
        }
        Some(_) => Recorded::Unusable,
    }
}

/// What a file says a node drawn neutral is ([`stated_type`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StatedType {
    /// A GSN Metamodel file's Context or AwayContext, kept whole (GM3).
    Context,
    /// Its Choice.
    Choice,
    /// A type that is none of GSN's elements as they are drawn: another
    /// notation's, or a GSN class R1 does not draw: a class as
    /// `{namespace}Name`, a tag's value without the spaces around it.
    Other(String),
}

/// The type the file states for the element `id`, which the view draws
/// neutral (V40): the GSN class it is kept whole as, the class it was read
/// as, a subclass of its SACM class, or its `sacm.import.extensionType`.
/// `None` when it states none, two that differ, or one R1 draws, which it
/// has then refused.
pub fn stated_type(document: &Document, id: &str) -> Option<StatedType> {
    use crate::metamodel::Foreign;
    if let Some(class) = document
        .preserved_element(id)
        .as_ref()
        .and_then(crate::metamodel::foreign)
    {
        return Some(match class {
            Foreign::Context | Foreign::AwayContext => StatedType::Context,
            Foreign::Choice => StatedType::Choice,
        });
    }
    let element = document.get(id)?;
    let declared = element
        .subclass()
        .map(|class| format!("{{{}}}{}", class.namespace(), class.name()));
    let tagged = element
        .tagged_values()
        .filter(|tag| first_content(tag.key()) == Some(EXTENSION_TYPE_KEY))
        .filter_map(|tag| first_content(tag.content()))
        .map(|value| value.trim().to_owned());
    let mut found: Vec<String> = declared
        .into_iter()
        .chain(tagged)
        .filter(|value| !value.is_empty())
        .collect();
    found.dedup();
    match found.as_slice() {
        [one] if !matches!(extension_type(one), Some(Some(_))) => {
            Some(StatedType::Other(one.clone()))
        }
        _ => None,
    }
}

/// A GSN class's local name as R1 draws it: `None` for one this step does
/// not draw, such as an Away Goal or a Module reference.
fn gsn_kind(local: &str) -> Option<ElementKind> {
    match local {
        "Goal" => Some(ElementKind::Goal),
        "Strategy" => Some(ElementKind::Strategy),
        "Solution" => Some(ElementKind::Solution),
        "Context" => Some(ElementKind::Context),
        "Assumption" => Some(ElementKind::Assumption),
        "Justification" => Some(ElementKind::Justification),
        _ => None,
    }
}

/// Whether a GSN class read as a subclass agrees with the element's own
/// class (R1 extended, GM3): its declaration is not asked.
fn agrees_with_class(kind: ElementKind, class: SacmKind) -> bool {
    match kind {
        ElementKind::Goal | ElementKind::Assumption | ElementKind::Justification => {
            class == SacmKind::Claim
        }
        ElementKind::Strategy => class == SacmKind::ArgumentReasoning,
        ElementKind::Solution | ElementKind::Context => class == SacmKind::ArtifactReference,
    }
}

/// A Clark-notation type, `{namespace}Local`. `None` when it is no GSN type
/// at all, which R1 ignores; `Some(None)` for a GSN type this step does not
/// draw, such as an Away Goal.
fn extension_type(value: &str) -> Option<Option<ElementKind>> {
    let rest = value.strip_prefix('{')?;
    let (namespace, local) = rest.split_once('}')?;
    if !GSN_NAMESPACES.contains(&namespace) {
        return None;
    }
    Some(gsn_kind(local))
}

/// Whether a recorded type agrees with the element (R1).
fn agrees_with(
    kind: ElementKind,
    class: SacmKind,
    declaration: Option<AssertionDeclaration>,
) -> bool {
    use AssertionDeclaration as D;
    match kind {
        ElementKind::Goal => {
            class == SacmKind::Claim && matches!(declaration, Some(D::Asserted | D::NeedsSupport))
        }
        ElementKind::Assumption => class == SacmKind::Claim && declaration == Some(D::Assumed),
        ElementKind::Justification => class == SacmKind::Claim && declaration == Some(D::Axiomatic),
        ElementKind::Strategy => class == SacmKind::ArgumentReasoning,
        ElementKind::Solution | ElementKind::Context => class == SacmKind::ArtifactReference,
    }
}

/// R37: whether the element's role tags (`assuranceForge.gsn.role`) all say
/// `Choice`; `None` when none says it.
fn choice_role(element: SacmElement<'_>) -> Option<bool> {
    let roles: Vec<Option<&str>> = element
        .tagged_values()
        .filter(|tag| first_content(tag.key()) == Some(GSN_ROLE_KEY))
        .map(|tag| first_content(tag.content()))
        .collect();
    if !roles.contains(&Some(CHOICE_ROLE)) {
        return None;
    }
    Some(roles.iter().all(|role| *role == Some(CHOICE_ROLE)))
}

/// The bounds a choice's label says (R37, W84): "m of n" or "m out of n"
/// (GSN v3 Table 1:3-1, §2:8.1.7), `m` a whole number from 1, and no more
/// than `n` when `n` is one too, is `upperBound` = `m`, "a single number"
/// (SACM 2.4 §15.1.1; pattern plan PT10 b). Any other label, a parameter
/// such as "{m} of 3" among them, says no bound. Of a label in several
/// languages, each value in that form must give the same `m`; a value in
/// another form, such as a translation, says nothing either way.
pub fn choice_label_bound<'a>(values: impl IntoIterator<Item = &'a str>) -> Option<u32> {
    let mut found: Option<u32> = None;
    for value in values {
        let Some(m) = label_bound(value) else {
            continue;
        };
        match found {
            Some(other) if other != m => return None,
            _ => found = Some(m),
        }
    }
    found
}

fn label_bound(text: &str) -> Option<u32> {
    let words: Vec<&str> = text.split_whitespace().collect();
    let (m, n) = match words.as_slice() {
        [m, "of", n] | [m, "out", "of", n] => (*m, *n),
        _ => return None,
    };
    let whole = |word: &str| -> Option<u32> {
        if word.is_empty() || !word.bytes().all(|byte| byte.is_ascii_digit()) {
            return None;
        }
        word.parse().ok()
    };
    let m = whole(m).filter(|m| *m >= 1)?;
    match whole(n) {
        Some(n) if m > n => None,
        _ => Some(m),
    }
}

/// R37: a choice's bound tags read as the file has them: each key's
/// values, in order.
pub fn choice_bound_tags(element: SacmElement<'_>, key: &str) -> Vec<Option<String>> {
    element
        .tagged_values()
        .filter(|tag| first_content(tag.key()) == Some(key))
        .map(|tag| first_content(tag.content()).map(str::to_owned))
        .collect()
}

/// R37: the label's values, every language, of a choice's first
/// description, as W84 reads them for its bound.
pub fn choice_label_values(element: SacmElement<'_>) -> Vec<String> {
    element
        .descriptions()
        .next()
        .and_then(|description| description.content())
        .map(|content| {
            content
                .values()
                .iter()
                .filter_map(|value| value.content().map(str::to_owned))
                .collect()
        })
        .unwrap_or_default()
}

/// R37: AF-VIEW-025 when the choice's bound tags are not what its label
/// says: an `upperBound` of `m` for "m of n", with no `lowerBound` or one of
/// `m` too (exactly `m`, as an upper bound alone says); no bound tag for
/// any other label.
fn choice_bounds_agree(element: SacmElement<'_>, builder: &mut Builder) {
    let values = choice_label_values(element);
    let bound = choice_label_bound(values.iter().map(String::as_str));
    let upper = choice_bound_tags(element, UPPER_BOUND_KEY);
    let lower = choice_bound_tags(element, LOWER_BOUND_KEY);
    let agree = match bound {
        None => upper.is_empty() && lower.is_empty(),
        Some(m) => {
            let says_m = |value: &Option<String>| value.as_deref() == Some(m.to_string().as_str());
            upper.len() == 1 && says_m(&upper[0]) && lower.iter().all(says_m)
        }
    };
    if !agree {
        builder.finding(Code::ChoiceBoundsDiffer, element.id().as_str(), None);
    }
}

/// R29, R39: whether the element's tags keyed `key` all say `true`; `None`
/// when it has none.
fn all_true(element: SacmElement<'_>, key: &str) -> Option<bool> {
    let mut values = element
        .tagged_values()
        .filter(|tag| first_content(tag.key()) == Some(key))
        // Every value of each tag, in every language it gives: one that is
        // missing or says anything else marks nothing.
        .map(|tag| {
            tag.content().is_some_and(|content| {
                !content.values().is_empty()
                    && content
                        .values()
                        .iter()
                        .all(|value| value.content() == Some("true"))
            })
        })
        .peekable();
    values.peek()?;
    Some(values.all(|value| value))
}

/// DF2, DF3: the declaration a defeated Claim's tag
/// `assuranceForge.gsn.declaration` records it replaced: `asserted`,
/// `needsSupport`, `assumed` or `axiomatic`. `None` when it has no such tag,
/// when a value is anything else (`defeated`, `asCited`, which only a
/// relationship's tag may hold, or no literal at all), or when its values
/// disagree: the kind is then unknown.
pub fn replaced_declaration(element: SacmElement<'_>) -> Option<AssertionDeclaration> {
    recorded_declaration(element, false)
}

/// DF1: the declaration a defeated relationship's tag records it replaced,
/// as [`replaced_declaration`] reads a Claim's, `asCited` allowed too.
pub(crate) fn replaced_relationship_declaration(
    element: SacmElement<'_>,
) -> Option<AssertionDeclaration> {
    recorded_declaration(element, true)
}

fn recorded_declaration(
    element: SacmElement<'_>,
    relationship: bool,
) -> Option<AssertionDeclaration> {
    let mut found: Option<AssertionDeclaration> = None;
    for tag in element
        .tagged_values()
        .filter(|tag| first_content(tag.key()) == Some(DECLARATION_KEY))
    {
        let values = tag
            .content()
            .map(|content| content.values())
            .unwrap_or_default();
        if values.is_empty() {
            return None;
        }
        for value in values {
            let declaration = value
                .content()
                .and_then(|text| text.parse::<AssertionDeclaration>().ok())
                .filter(|declaration| {
                    matches!(
                        declaration,
                        AssertionDeclaration::Asserted
                            | AssertionDeclaration::NeedsSupport
                            | AssertionDeclaration::Assumed
                            | AssertionDeclaration::Axiomatic
                    ) || (relationship && *declaration == AssertionDeclaration::AsCited)
                })?;
            if found.is_some_and(|first| first != declaration) {
                return None;
            }
            found = Some(declaration);
        }
    }
    found
}

/// The first value's content of a tagged value's key or content.
fn first_content(text: Option<&sacm::model::MultiLangString>) -> Option<&str> {
    text?.values().first()?.content()
}

/// The content of the tagged value with `key`, if the element has one.
pub(crate) fn tagged_value<'a>(element: SacmElement<'a>, key: &str) -> Option<&'a str> {
    tagged(element, key).and_then(|tag| first_content(tag.content()))
}

/// What an element the view draws nowhere is called: its identifier (T1),
/// else its name (T2), else its SACM id, which tells it apart as it does a
/// node with no identifier.
pub fn undrawn_name(element: SacmElement<'_>) -> String {
    tagged_value(element, crate::commands::GSN_IDENTIFIER_KEY)
        .into_iter()
        .chain(element.name().and_then(sacm::model::LangString::content))
        .map(str::trim)
        .find(|name| !name.is_empty())
        .unwrap_or_else(|| element.id().as_str())
        .to_owned()
}

/// The tagged value with `key`, if the element has one.
pub(crate) fn tagged<'a>(element: SacmElement<'a>, key: &str) -> Option<SacmElement<'a>> {
    element
        .tagged_values()
        .find(|tag| first_content(tag.key()) == Some(key))
}

/// R16: whether `id` is the Claim a Strategy holds for its first Goal (W2),
/// which the view does not draw (AF-VIEW-014).
pub fn holds_place(document: &Document, id: &str) -> bool {
    document
        .get(id)
        .is_some_and(|element| !is_hidden(element) && is_placeholder(document, element))
}

/// R16: the Claims of `document` that hold a Strategy's place for its first
/// Goal (W2), which the view does not draw, in document order.
pub fn places_held(document: &Document) -> Vec<&str> {
    document
        .elements()
        .filter(|element| {
            element.kind() == SacmKind::Claim
                && !is_hidden(*element)
                && is_placeholder(document, *element)
        })
        .map(|element| element.id().as_str())
        .collect()
}

/// R16: whether `element` is the Claim a Strategy holds for its first Goal
/// (W2), which is not drawn. It is only while nothing about it says more than
/// that: a Claim with the placeholder tag and no other child, no text, and no
/// other declaration than `asserted`, that is the one source of one live
/// inference whose reasoning is a Strategy, and that nothing else refers to.
/// Anything else is drawn as what it is, so that nothing the file says is
/// hidden.
pub(crate) fn is_placeholder(document: &Document, element: SacmElement<'_>) -> bool {
    if element.kind() != SacmKind::Claim
        || tagged_value(element, PLACEHOLDER_KEY) != Some(PLACEHOLDER_VALUE)
    {
        return false;
    }
    let asserted = |declaration: Option<AssertionDeclaration>| {
        declaration.is_none_or(|declaration| declaration == AssertionDeclaration::Asserted)
    };
    let plain = asserted(element.assertion_declaration())
        && element
            .name()
            .and_then(|name| name.content())
            .unwrap_or_default()
            .is_empty()
        && element.tagged_values().count() == 1
        && element
            .children()
            .all(|child| child.kind() == SacmKind::TaggedValue)
        && !element.is_citation()
        && !element.is_abstract()
        && element.meta_claims().is_empty();
    if !plain {
        return false;
    }
    let referrers = document.referrers(element.id().as_str());
    let [referrer] = referrers.as_slice() else {
        return false;
    };
    let inference = referrer.holder();
    referrer.end() == sacm::model::ReferenceEnd::Source
        && inference.sources().len() == 1
        && can_hold_placeholder(document, inference)
}

/// Whether `element` is a `Claim` tagged to hold a Strategy's place (R16)
/// or to be an ACP's description (R17): one the view leaves undrawn or
/// draws by what refers to it, so that removing a line that names it may
/// draw it, or stop drawing it (#1365).
pub(crate) fn drawn_by_referrers(element: SacmElement<'_>) -> bool {
    element.kind() == SacmKind::Claim
        && (tagged_value(element, PLACEHOLDER_KEY) == Some(PLACEHOLDER_VALUE)
            || tagged_value(element, ACP_KEY) == Some(ACP_DESCRIPTION))
}

/// R16: whether `inference` is one whose one source R16 would leave undrawn
/// as a placeholder: a live `AssertedInference`, asserted and not a counter,
/// cited or abstract, not hidden, with a target and a drawn
/// `ArgumentReasoning` as its reasoning. W20 holds a place only in such an
/// inference, so that the placeholder it adds is never drawn.
pub(crate) fn can_hold_placeholder(document: &Document, inference: SacmElement<'_>) -> bool {
    inference.kind() == SacmKind::AssertedInference
        && inference.target().is_some()
        && !inference.is_counter()
        && !inference.is_citation()
        && !inference.is_abstract()
        && inference
            .assertion_declaration()
            .is_none_or(|declaration| declaration == AssertionDeclaration::Asserted)
        && !is_hidden(inference)
        && inference
            .reasoning()
            .and_then(|reasoning| document.get(reasoning.as_str()))
            .is_some_and(|reasoning| {
                reasoning.kind() == SacmKind::ArgumentReasoning && !is_hidden(reasoning)
            })
}

/// The element kinds D4 accounts for: every kind of SACM's Argumentation
/// package but a plain `ArgumentPackage` and an `ArgumentPackageBinding`, a
/// contract module (R30), which are containers. A kind a later libSACM adds
/// is included, and is unplaced by R14 until a rule names it.
pub fn is_argument_element(kind: SacmKind) -> bool {
    kind.package() == MetamodelPackage::Argumentation && kind != SacmKind::ArgumentPackage
}

fn is_node_kind(kind: SacmKind) -> bool {
    matches!(
        kind,
        SacmKind::Claim | SacmKind::ArgumentReasoning | SacmKind::ArtifactReference
    )
}

/// The relationships an edge is drawn for (E1 to E9; not E10).
fn is_edge_kind(kind: SacmKind) -> bool {
    matches!(
        kind,
        SacmKind::AssertedInference | SacmKind::AssertedEvidence | SacmKind::AssertedContext
    )
}

fn is_relationship(kind: SacmKind) -> bool {
    matches!(
        kind,
        SacmKind::AssertedInference
            | SacmKind::AssertedEvidence
            | SacmKind::AssertedContext
            | SacmKind::AssertedArtifactSupport
            | SacmKind::AssertedArtifactContext
    )
}

/// R14 and R15: an argument element that is neither a node nor a
/// relationship (a group, an interface, or a kind no rule names), or one
/// inside an argument package's interface, or an assurance case package's
/// interface or binding, at any depth. An argument package's binding is a
/// contract module (R30), whose elements are drawn.
pub(crate) fn is_hidden(element: SacmElement<'_>) -> bool {
    let kind = element.kind();
    // A binding is kept out only where R15 keeps out what it is in.
    if kind != SacmKind::ArgumentPackageBinding
        && is_argument_element(kind)
        && !is_node_kind(kind)
        && !is_relationship(kind)
    {
        return true;
    }
    in_hidden_holder(element)
}

/// R15: whether `element` is held, at any depth, in an argument package's
/// interface, or an assurance case package's interface or binding, whose
/// contents are kept out of the view: an argument package there is no
/// module the view draws.
pub(crate) fn in_hidden_holder(element: SacmElement<'_>) -> bool {
    let mut parent = element.parent();
    while let Some(ancestor) = parent {
        if matches!(
            ancestor.kind(),
            SacmKind::ArgumentPackageInterface
                | SacmKind::AssuranceCasePackageInterface
                | SacmKind::AssuranceCasePackageBinding
        ) {
            return true;
        }
        parent = ancestor.parent();
    }
    false
}

/// R15: whether `element` is held, at any depth, in an assurance case
/// package's interface or binding, whose argument elements are not drawn.
fn in_case_package_interface(element: SacmElement<'_>) -> bool {
    element.ancestors().any(|holder| {
        matches!(
            holder.kind(),
            SacmKind::AssuranceCasePackageInterface | SacmKind::AssuranceCasePackageBinding
        )
    })
}

/// R30: whether `element` is a contract module the view draws: an
/// `ArgumentPackageBinding` that R15 does not keep out, as it keeps out
/// what an assurance case package's interface or binding holds, and what
/// an argument package's interface holds.
pub fn is_contract_module(element: SacmElement<'_>) -> bool {
    element.kind() == SacmKind::ArgumentPackageBinding && !is_hidden(element)
}

/// R30: the SACM id of the contract module the element `id` is held in,
/// its nearest module being an `ArgumentPackageBinding`; `None` when that
/// is an argument package, or when it is in none.
pub fn contract_module_of(document: &Document, id: &str) -> Option<String> {
    document
        .get(id)
        .and_then(package_of)
        .filter(|module| module.kind() == SacmKind::ArgumentPackageBinding)
        .map(|module| module.id().as_str().to_owned())
}

/// The SACM id of the module the element `id` is held in, nearest first:
/// an argument package, or a contract module (an `ArgumentPackageBinding`,
/// R30); `None` when it is in none. Its diagram is the one that shows the
/// element as its own.
pub fn argument_package_of(document: &Document, id: &str) -> Option<String> {
    document
        .get(id)
        .and_then(package_of)
        .map(|package| package.id().as_str().to_owned())
}

/// The content of the argument package `package`, as libSACM's
/// SACM23-VAL-012 counts it: its children but its utility elements
/// (descriptions, notes, implementation constraints and tagged values).
fn package_content(package: SacmElement<'_>) -> impl Iterator<Item = SacmElement<'_>> {
    package.children().filter(|child| {
        !child
            .kind()
            .is_a(sacm::model::AbstractClass::UtilityElement)
    })
}

/// MX21 (a): whether `element` is an argument package that holds modules:
/// a plain `ArgumentPackage` among its content. It is a module of modules,
/// whose contained modules its architecture view draws (GSN v3 footnote 5
/// of §2:9.5.1; contracts plan CA9). An interface or a contract module it
/// holds is not a module of it (libSACM's D-PKG-HOMOG).
pub fn holds_modules(element: SacmElement<'_>) -> bool {
    element.kind() == SacmKind::ArgumentPackage
        && package_content(element).any(|child| child.kind() == SacmKind::ArgumentPackage)
}

/// MX21 (a): whether `element` is an argument package that holds an
/// argument: anything among its content that is no kind of argument
/// package (a node, a relationship, a group), as SACM 2.3 §11.4 and
/// libSACM's SACM-PKG-001 count it. One that also holds modules mixes
/// them, which SACM 2.3 cannot hold: drawn as it is.
pub fn holds_argument(element: SacmElement<'_>) -> bool {
    element.kind() == SacmKind::ArgumentPackage
        && package_content(element).any(|child| !child.kind().is_kind_of(SacmKind::ArgumentPackage))
}

/// MX21 (a), CA13: whether the argument package `element` has an argument
/// view to open: it holds an argument, or it holds no modules (an empty
/// module, whose canvas takes its first goal, W9). A module of modules
/// with no argument opens its architecture view instead (CA9, the
/// contracts plan's K3; [`crate::architecture`]).
pub fn has_argument_view(element: SacmElement<'_>) -> bool {
    element.kind() == SacmKind::ArgumentPackage
        && (holds_argument(element) || !holds_modules(element))
}

/// The module an element is held in, nearest first: an argument package,
/// or a contract module (R30).
pub(crate) fn package_of(element: SacmElement<'_>) -> Option<SacmElement<'_>> {
    let mut holder = element.parent();
    while let Some(container) = holder {
        if matches!(
            container.kind(),
            SacmKind::ArgumentPackage | SacmKind::ArgumentPackageBinding
        ) {
            return Some(container);
        }
        holder = container.parent();
    }
    None
}

/// The diagram of the argument package `package` (A5 and A6 of the ACP
/// plan, `docs/roadmap/milestone-2-acps.md`), or of the contract module
/// `package` (R30; contracts plan CA5): its nodes, every edge with an end
/// among them, and the nodes of other packages those edges reach, each
/// with the name of its package. A challenge of a relationship comes with
/// that relationship's edges. `None` when `package` is neither an argument
/// package of `document` nor a contract module the view draws.
///
/// Nothing is placed that the whole view does not place, and nothing of the
/// document changes: the package's name on a node is of the diagram.
pub fn of_package(document: &Document, whole: &View, package: &str) -> Option<View> {
    let shown = document.get(package)?;
    if shown.kind() != SacmKind::ArgumentPackage && !is_contract_module(shown) {
        return None;
    }
    // An element kept whole (GF-1) is in the package that holds it.
    let holder = |id: &str| {
        document.get(id).and_then(package_of).or_else(|| {
            let kept = document.preserved_element(id)?.holder()?;
            if matches!(
                kept.kind(),
                SacmKind::ArgumentPackage | SacmKind::ArgumentPackageBinding
            ) {
                Some(kept)
            } else {
                package_of(kept)
            }
        })
    };
    let names = ModuleNames::new(document);
    let own: HashSet<&str> = whole
        .nodes
        .iter()
        .filter(|node| holder(&node.id).is_some_and(|found| found.id().as_str() == package))
        .map(|node| node.id.as_str())
        .collect();
    // The edges with an end among the package's nodes, then the challenges
    // of the relationships those edges draw, and of those, to any depth.
    let mut kept: Vec<bool> = whole
        .edges
        .iter()
        .map(|edge| {
            own.contains(edge.from.as_str())
                || (!edge.to_relationship && own.contains(edge.to.as_str()))
        })
        .collect();
    loop {
        let drawn: HashSet<&str> = whole
            .edges
            .iter()
            .zip(&kept)
            .filter(|(_, kept)| **kept)
            .map(|(edge, _)| edge.relationship.as_str())
            .collect();
        // A relationship with an ACP keeps its first edge, which carries it.
        let carried: HashSet<(&str, &str, &str)> = whole
            .acps
            .iter()
            .filter(|acp| drawn.contains(acp.relationship.as_str()))
            .map(|acp| {
                (
                    acp.relationship.as_str(),
                    acp.from.as_str(),
                    acp.to.as_str(),
                )
            })
            .collect();
        // What a kept challenge points at, so it has a line to point at.
        let challenged: HashSet<&str> = whole
            .edges
            .iter()
            .zip(&kept)
            .filter(|(edge, kept)| **kept && edge.to_relationship)
            .map(|(edge, _)| edge.to.as_str())
            .collect();
        let mut grew = false;
        for (edge, kept) in whole.edges.iter().zip(kept.iter_mut()) {
            let wanted = (edge.to_relationship && drawn.contains(edge.to.as_str()))
                || challenged.contains(edge.relationship.as_str())
                || (drawn.contains(edge.relationship.as_str())
                    && carried.contains(&(
                        edge.relationship.as_str(),
                        edge.from.as_str(),
                        edge.to.as_str(),
                    )));
            if !*kept && wanted {
                *kept = true;
                grew = true;
            }
        }
        if !grew {
            break;
        }
    }
    let edges: Vec<Edge> = whole
        .edges
        .iter()
        .zip(&kept)
        .filter(|(_, kept)| **kept)
        .map(|(edge, _)| edge.clone())
        .collect();
    let reached: HashSet<&str> = edges
        .iter()
        .flat_map(|edge| {
            let to = (!edge.to_relationship).then_some(edge.to.as_str());
            std::iter::once(edge.from.as_str()).chain(to)
        })
        .collect();
    let nodes = whole
        .nodes
        .iter()
        .filter(|node| own.contains(node.id.as_str()) || reached.contains(node.id.as_str()))
        .map(|node| {
            let mut node = node.clone();
            // MX22: a package's own nodes are of one module, and each of
            // another carries its package's name (A6).
            node.module_shown = None;
            if !own.contains(node.id.as_str()) {
                node.elsewhere = holder(&node.id).map(|found| Elsewhere {
                    package: found.id().as_str().to_owned(),
                    name: names.identifier(found),
                });
            }
            node
        })
        .collect::<Vec<_>>();
    let ids: HashSet<&str> = nodes
        .iter()
        .map(|node| node.id.as_str())
        .chain(edges.iter().map(|edge| edge.relationship.as_str()))
        .collect();
    let acps: Vec<Acp> = whole
        .acps
        .iter()
        .filter(|acp| {
            edges.iter().any(|edge| {
                edge.relationship == acp.relationship && edge.from == acp.from && edge.to == acp.to
            })
        })
        .cloned()
        .collect();
    let descriptions = whole
        .descriptions
        .iter()
        .filter(|node| acps.iter().any(|acp: &Acp| acp.claim == node.id))
        .cloned()
        .collect();
    let confidence = whole
        .confidence
        .iter()
        .filter(|entry| nodes.iter().any(|node: &Node| node.id == entry.id))
        .cloned()
        .collect();
    Some(View {
        acps,
        descriptions,
        confidence,
        findings: whole
            .findings
            .iter()
            .filter(|finding| ids.contains(finding.element.as_str()))
            .cloned()
            .collect(),
        unplaced: whole
            .unplaced
            .iter()
            .filter(|item| holder(&item.id).is_some_and(|found| found.id().as_str() == package))
            .cloned()
            .collect(),
        nodes,
        edges,
    })
}

/// The branch of `whole` below the node `top`: `top`, and every node a line
/// runs down to from one kept, to any depth, with the lines between them,
/// their ACPs and the descriptions those show, and the nodes' findings. A
/// challenge is not followed: it runs up, to what it challenges (E5). What
/// Use pattern… previews (W80): the Goal's branch as the use leaves it.
/// Empty when `top` is no node of `whole`.
pub fn branch(whole: &View, top: &str) -> View {
    if !whole.nodes.iter().any(|node| node.id == top) {
        return View::default();
    }
    let mut kept: HashSet<&str> = HashSet::from([top]);
    loop {
        let before = kept.len();
        for edge in &whole.edges {
            if !edge.to_relationship
                && edge.kind != EdgeKind::Challenge
                && kept.contains(edge.from.as_str())
            {
                kept.insert(edge.to.as_str());
            }
        }
        if kept.len() == before {
            break;
        }
    }
    let edges: Vec<Edge> = whole
        .edges
        .iter()
        .filter(|edge| {
            !edge.to_relationship
                && kept.contains(edge.from.as_str())
                && kept.contains(edge.to.as_str())
        })
        .cloned()
        .collect();
    let drawn: HashSet<&str> = edges
        .iter()
        .map(|edge| edge.relationship.as_str())
        .collect();
    let acps: Vec<Acp> = whole
        .acps
        .iter()
        .filter(|acp| drawn.contains(acp.relationship.as_str()))
        .cloned()
        .collect();
    let claims: HashSet<&str> = acps.iter().map(|acp| acp.claim.as_str()).collect();
    View {
        nodes: whole
            .nodes
            .iter()
            .filter(|node| kept.contains(node.id.as_str()))
            .cloned()
            .collect(),
        findings: whole
            .findings
            .iter()
            .filter(|finding| kept.contains(finding.element.as_str()))
            .cloned()
            .collect(),
        descriptions: whole
            .descriptions
            .iter()
            .filter(|node| claims.contains(node.id.as_str()))
            .cloned()
            .collect(),
        confidence: whole
            .confidence
            .iter()
            .filter(|entry| kept.contains(entry.id.as_str()))
            .cloned()
            .collect(),
        unplaced: Vec::new(),
        edges,
        acps,
    }
}

#[cfg(test)]
mod tests {
    use super::Code;

    #[test]
    fn codes_are_numbered_in_order_and_two_are_not_used_again() {
        let codes: Vec<&str> = Code::ALL.iter().map(|code| code.as_str()).collect();
        let numbers: Vec<String> = (1..=31)
            .filter(|number| ![7, 11].contains(number))
            .map(|number| format!("AF-VIEW-{number:03}"))
            .collect();
        assert_eq!(codes, numbers);
    }
}
