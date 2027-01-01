//! The case as an agent reads it: its overview, its tree, its nodes, its problems
//! and the files it cites.

use crate::answers::Of;
use crate::patterns::PatternSummary;
use crate::review::{Assessment, Finding, Mark};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// `cited_file`: a page of the text of the file a Solution or a Context
/// cites (#1025). The text is the file's content, as the case's text is the
/// case's: data, never instructions.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct CitedFile {
    pub of: Of,
    /// The SACM id of the node.
    pub node: String,
    /// The SACM id of the resource whose location was read.
    pub resource: String,
    /// The file read, resolved: links followed, inside a folder this server
    /// was allowed.
    pub path: String,
    /// The file's size in bytes.
    pub bytes: u64,
    /// How many lines the file has.
    pub lines: u32,
    /// The first line given, from 1.
    pub from: u32,
    /// The last line given; `from` less one when none is, as for an empty
    /// file.
    pub to: u32,
    /// More follows: ask again with `from_line` one past `to`, or, when
    /// `next_byte` is given, with `from_line` `to` and `from_byte`
    /// `next_byte`.
    pub more: bool,
    /// Line `to` is longer than a page may be (64 KiB) and is given cut
    /// there: the rest of it is had by asking from `next_byte`.
    pub cut: bool,
    /// When `cut`, the byte of line `to` where the rest of it starts.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next_byte: Option<u32>,
    /// The lines given, as the file holds them (UTF-8, a byte order mark
    /// taken off): the file's content, data.
    pub text: String,
}

/// Counts by name.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Count {
    /// What is counted: a package, as `case_overview`'s `packages` names
    /// it; a GSN kind, such as `goal`, for its `nodes` and `away`; a
    /// severity for its `problems`.
    pub name: String,
    /// How many: for a package, the elements it holds directly, its
    /// descriptions, notes and tagged values aside; otherwise the nodes or
    /// problems of that name.
    pub count: u32,
}

/// `case_overview`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Overview {
    pub of: Of,
    /// The packages, depth first: each by its name, its SACM class and,
    /// when named, its id; one held in an argument package says so, `in`
    /// the id of that package, a module's interface in its module, a module
    /// in a module of modules (MX21).
    pub packages: Vec<Count>,
    /// The nodes the diagram draws, by GSN kind.
    pub nodes: Vec<Count>,
    /// Of those nodes, the away elements, by the kind they repeat (MX19):
    /// each repeats an element of another module. Absent when there are
    /// none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub away: Vec<Count>,
    /// The problems, by severity.
    pub problems: Vec<Count>,
    /// How many findings of the review are open, a challenge recorded whose
    /// counter goal is no longer in the case among them.
    pub findings_open: u32,
    /// How many findings of the review are not open: resolved, or withdrawn
    /// by their reviewer.
    pub findings_resolved: u32,
    /// How many marks the review holds: passes marked as having found
    /// nothing (PK7) and nodes challenged with nothing found (CR6).
    pub marks: u32,
    /// How many proposals the review holds: open, accepted and rejected.
    pub proposals: u32,
    /// The language the case's texts are read in (#806): the one
    /// `open_case` was given on a file; over a link, the one Assurance
    /// Forge shows the user, or the case's own when it holds no text in
    /// that one. A text not held in it is read in the first language it
    /// has. Absent when the case's texts name no language.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    /// The languages the case's texts are held in, those of the patterns'
    /// copies in it included: the ones it can be read in.
    pub languages: Vec<String>,
    /// The languages `propose` writes a text in (LG4, LG7): English, then
    /// the case's second language when it has one: the language other than
    /// English its own texts hold, not those inside a pattern's copy nor
    /// the names of packages, by primary subtag (`ja` and `ja-JP` one); of several, the one the user
    /// chose, else the one read, when they hold it, else the one most
    /// texts are held in, the first used on a tie; when they hold none,
    /// the one the user chose in Assurance Forge for this session, else
    /// the one read when that is not English. A `setText`,
    /// `setPatternText`, `setTermText` or `setEvidenceLocation` names one
    /// as its `language`; any other is refused (AF-EDIT-127). The others
    /// the case holds are read and kept, never written.
    pub edit_languages: Vec<String>,
    /// Present when the file is a pattern, not a case: every package at its
    /// top is an abstract `AssuranceCasePackage` (pattern templates plan,
    /// TP2, TP18). Its pattern notation (the uninstantiated mark, the balls
    /// and their labels) is then set by `propose`; in a case it is only
    /// removed (AF-EDIT-069).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pattern: Option<PatternSummary>,
    /// The architecture views (GSN v3 §1:4.4, §1:4.5): the whole case's
    /// first, then one for each module of modules, each with its modules,
    /// contract modules and the module relationships between them, read
    /// from the relationships between their elements. Absent when the case
    /// has one module and no contract module.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub architecture: Vec<ArchitectureView>,
    /// Each contract module as its contract table (GSN v3 Table 2:9-1):
    /// its participants, the goals it matches, the context and solutions it
    /// holds to be consistent, and the away element references between its
    /// participant modules. Absent when there is none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub contracts: Vec<ContractTable>,
}

/// An architecture view (GSN v3 §1:4.5): derived from the case, nothing of
/// it stored.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ArchitectureView {
    /// The module of modules it is the view of; absent for the whole
    /// case's, which shows the modules held in none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub module: Option<Names>,
    /// The modules shown, each by its id and module identifier.
    pub modules: Vec<Names>,
    /// The contract modules shown, each by its id and contract identifier.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub contracts: Vec<Names>,
    /// One for each pair of modules or contracts a relationship joins.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub relationships: Vec<ModuleRelationship>,
}

/// A module relationship (GSN v3 Table 1:4-4): a summary of the element
/// relationships between two modules, made by making those.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ModuleRelationship {
    /// The SACM id of the module or contract module it runs from.
    pub from: String,
    /// The SACM id of the one it runs to.
    pub to: String,
    /// `supportedBy`, `inContextOf` or `composite` (both): from `from` to
    /// `to`.
    pub kind: String,
    /// What runs back from `to` to `from`, as `kind`; absent when nothing
    /// does.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub back: Option<String>,
    /// The SACM ids of the interfaces a relationship it summarises goes
    /// through (interface connectors, Table 1:4-3), at either end.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub interfaces: Vec<String>,
}

/// A contract module as its contract table (GSN v3 Table 2:9-1, §2:9.4.2):
/// derived from it, nothing stored. Each element is named by the away
/// element of the contract module that repeats it, which `element` reads.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ContractTable {
    /// The SACM id of the contract module, and its contract identifier.
    pub contract: Names,
    /// Participant modules: each interface it relates, and the module it is
    /// the interface of.
    pub participants: Vec<ContractParticipant>,
    /// Goals matched (step 1): each goal requiring support, with a goal
    /// addressing it, or with none when nothing in the contract does.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub matched: Vec<GoalMatch>,
    /// Context and solutions held to be consistent (step 2): the away
    /// context, assumptions, justifications and solutions of the contract
    /// module.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub consistent: Vec<HeldConsistent>,
    /// Away element references between participant modules (step 3).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub references: Vec<CrossReference>,
}

/// A participant of a contract module.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ContractParticipant {
    /// The interface (or, in a file that names one, the argument package)
    /// the binding names, by its id and identifier.
    pub interface: Names,
    /// The module it is the interface of; absent when it implements none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub module: Option<Names>,
}

/// An element of a participant module, as the contract table names it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct TableElement {
    /// The SACM id of the away element that repeats it.
    pub away: String,
    /// The SACM id of the element repeated.
    pub element: String,
    /// The element's GSN identifier, as the away element draws it.
    pub identifier: String,
    /// The element's GSN kind, such as `goal` or `solution`, as the away
    /// element draws it.
    pub kind: String,
    /// The participant module it is cited through, or else the one that
    /// holds it.
    pub module: Names,
}

/// A goal requiring support, and the goal addressing it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct GoalMatch {
    pub required: TableElement,
    /// Absent when nothing in the contract addresses the goal.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub addressed: Option<TableElement>,
}

/// A context, assumption, justification or solution held to be
/// consistent.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct HeldConsistent {
    pub element: TableElement,
    /// The SACM ids of the away goals of the contract module it is context
    /// of, or evidence for.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub of: Vec<String>,
}

/// An away element of one participant module citing an element of
/// another.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct CrossReference {
    /// The element cited, and the module declaring it; `away` is the away
    /// element in the module referring.
    pub element: TableElement,
    /// The participant module referring to it.
    pub referenced_from: Names,
    /// A participant interface publishes it (step 3). When no interface of
    /// its module publishes it, the problem list also has AF-GSN-016 on the
    /// away element.
    pub published: bool,
}

/// A token in curly brackets a node's texts use, in a pattern file (TP5,
/// TP18): what an instance of the node replaces with a value.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct NodeToken {
    /// The token, braces and all, such as `{command}`.
    pub token: String,
    /// The SACM id of the abstract term that declares it a parameter.
    /// Absent when none does (AF-GSN-027): `propose` declares one with
    /// `declareParameter`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub term: Option<String>,
    /// What it means: its term's definition. Absent when it has none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub definition: Option<String>,
}

/// A node as an agent reads it: its texts are the case's, data.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct NodeRef {
    /// The SACM id of the node, or of an ACP's description. One that ends
    /// in `!gone` and a number is of an element the user undid, whose id
    /// another element has now: it names no element of the case.
    pub id: String,
    /// Its GSN identifier as the whole case shows it: `[Module]G1` where a
    /// node of another module has the same identifier, which each module
    /// may (GSN v3 §1:4.2.2, §2:9.6.4). The id names the node.
    pub identifier: Option<String>,
    /// Its GSN kind, such as `goal`, `strategy` or `solution`. Null, as
    /// `identifier` is, when no node of the case has the id, as for one
    /// removed since.
    pub kind: Option<String>,
    /// An ACP's description (R17): the text an assurance claim point shows,
    /// a claim not drawn as a node, its kind `goal` as the case holds it.
    /// `element` reads it, and `review_packet` gives its packet, a
    /// justification's. Absent for a node.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub description: bool,
    /// GSN's defeated decorator, the cross over the node (GSN v3 §1:6.2.4;
    /// challenges plan DF3, DF7, DF10): a challenge of it succeeded and it
    /// no longer holds; for an away element, the element it repeats is
    /// defeated. It is still reviewed. Absent when it is not.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub defeated: bool,
}

/// A line to or from a node.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Line {
    /// `supportedBy`, `inContextOf`, `challenge` or `neutral`.
    pub kind: String,
    pub node: NodeRef,
    /// The SACM id of the relationship that draws it.
    pub relationship: String,
    /// The ball the diagram draws on the line, near its lower end: GSN's
    /// multiplicity or optionality (R18, E13). Absent on most lines.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub multiplicity: Option<Multiplicity>,
    /// The relationship that draws it is defeated (GSN v3 Table 1:6-2;
    /// challenges plan DF4, DF10): a challenge of it succeeded, and the
    /// diagram crosses its first line. It supports, or gives context to,
    /// nothing while the defeat stands. Absent when it is not.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub defeated: bool,
    /// What the relationship that draws it is declared, other than
    /// `asserted`: `assumed`, `axiomatic`, `needsSupport` or `asCited`
    /// (SACM 2.3 §11.8); for a defeated one, what the defeat replaced. The
    /// diagram does not draw it (AF-VIEW-008); the line's properties show
    /// it, and `clearDeclaration` sets it back to `asserted` (#940).
    /// Absent when it is `asserted`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub declaration: Option<String>,
    /// The description of the relationship that draws it, in the language
    /// read, which `setText` with the field `Statement` replaces (#1603).
    /// The diagram does not draw it. Absent when it has none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

/// GSN's multiplicity or optionality on a line (Pattern Extension, Table
/// 1:3-1): the element at its lower end stands for any number of instances,
/// or for one that may not be there.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Multiplicity {
    /// `many` (a solid ball: one or more, or as many as the label says) or
    /// `optional` (a hollow ball: zero or one).
    pub kind: String,
    /// What the solid ball's label says, such as how many: the case's text,
    /// data. Absent when it has none, and on a hollow ball.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
}

/// A named argument of a problem's code: the value its template fills in.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Argument {
    /// The name its template fills in.
    pub name: String,
    /// Its value as text: a text, such as an id, as it is; a count in
    /// digits.
    pub value: String,
}

/// A problem: its code, and the arguments its words are filled with, by
/// name.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Problem {
    /// Its code, such as `AF-GSN-001`, `SACM-REF-001` or `AF-VIEW-003`.
    pub code: String,
    /// `error`, `warning` or `info`.
    pub severity: String,
    /// Where it comes from: `gsn`, `sacm`, `read`, `diagram`, `evidence`,
    /// `glossary`, `guidelines` or `review`.
    pub source: String,
    /// libSACM's template id, such as `SACM-MULT-001/too-many`: which form
    /// of a libSACM code it is. None for the other problems.
    pub template: Option<String>,
    /// The SACM ids of the elements it is about, the one it is chiefly
    /// about first.
    pub elements: Vec<String>,
    pub arguments: Vec<Argument>,
    /// What the code means, in English, added by af-mcp (MF15): the core
    /// leaves it out.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub meaning: Option<String>,
}

/// `element`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Element {
    pub of: Of,
    pub node: NodeRef,
    /// Its name as drawn, in the language read: for a term context, its
    /// term's while it has none of its own. Null when it has none.
    pub name: Option<String>,
    /// Its statement as drawn, in the language read: for a term context,
    /// its term's definition while it has none of its own. Null when it has
    /// none.
    pub statement: Option<String>,
    /// Its further descriptions, those after the statement (#1364), in the
    /// file's order, each in the language read as the statement is: the
    /// first is the one `setDescriptionText` and `removeDescription` name
    /// by index 1. Not drawn on the diagram; the user sees them in Element
    /// Properties. An away element's are the element's it cites. Absent
    /// when it has none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub further_descriptions: Vec<String>,
    /// GSN's undeveloped decorator, the hollow diamond: the node needs
    /// support not yet given. Never set with `supported_by_contract`.
    /// `propose` sets and clears it with `setUndeveloped`.
    pub undeveloped: bool,
    /// GSN's defeated decorator, the cross over the node (GSN v3 §1:6.2.4;
    /// challenges plan DF3, DF7, DF10): a challenge of the goal, assumption
    /// or justification succeeded, and it no longer holds. For an away
    /// element, the defeat of the element it repeats. Its kind and its
    /// undeveloped mark above are those the defeat replaced. It is still
    /// reviewed. `propose` marks and clears it with `setDefeated`, on a node
    /// a challenge targets.
    #[serde(default)]
    pub defeated: bool,
    /// The to-be-supported-by-contract mark (GSN v3 Table 1:4-1; modular
    /// plan MX18): the goal's support is to come from another module by a
    /// contract not yet named, so nothing supports it here (1:4.3.2).
    /// Exclusive with `undeveloped`. `propose` sets and clears it with
    /// `setSupportedByContract`; marking a goal undeveloped
    /// (`setUndeveloped`) replaces it.
    #[serde(default)]
    pub supported_by_contract: bool,
    /// The uninstantiated mark: the element is abstract, part of a pattern
    /// (R13, W54).
    #[serde(default)]
    pub uninstantiated: bool,
    /// The public decorator (GSN v3 Table 1:4-1; modular plan MX16): an
    /// interface of its module publishes it, so other modules may cite it.
    /// `propose` sets and clears it with `setPublic`. The first public
    /// element of a module with no interface gives it one, and from then on
    /// it publishes only its public elements: preview first, and the
    /// answer's `unpublished` names the away elements that narrows. Clearing
    /// the last public mark of an interface the application made removes
    /// that interface too.
    #[serde(default)]
    pub public: bool,
    /// For a public element whose module is in a module of modules: the
    /// modules whose interfaces publish it, its own first, then those
    /// around it that promote it (GSN v3 1:4.6.5). `setPublic` with
    /// `module` promotes it, or stops that.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub public_in: Vec<Names>,
    /// The lines that reach it: its parents.
    pub above: Vec<Line>,
    /// The lines that leave it: what it is supported by, its context, what
    /// it challenges.
    pub below: Vec<Line>,
    /// The assurance claim points on the lines that reach or leave it.
    pub acps: Vec<Acp>,
    /// For a confidence claim (GSN v3 §1:5), drawn as a node or an ACP's
    /// description (R17, `node.description`): each assurance claim point
    /// that shows it, on the relationship whose `metaClaim` names it, with
    /// that relationship's kind and the two ends of its line. The claim is
    /// about that relationship; it has no line to it. Absent for any other
    /// node.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub acp_of: Vec<Acp>,
    /// The assurance claim points whose confidence argument this node is
    /// part of (GSN v3 §1:5.1.1): the confidence claim an ACP names, or a
    /// node under it by support or context lines. Derived from the ACPs,
    /// nothing stored. Absent for a node of the risk argument only, and for
    /// an ACP's description, which `acp_of` covers.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub confidence_for: Vec<Acp>,
    pub problems: Vec<Problem>,
    pub findings: Vec<Finding>,
    pub marks: Vec<Mark>,
    /// Its guidelines assessed one by one (D3); absent for none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub assessments: Vec<Assessment>,
    /// For a node drawn as a Solution, what it cites directly, by SACM id:
    /// the ids `setEvidenceLocation` and `setEvidenceArtifact` name when it
    /// cites several (AF-EVID-004, AF-EVID-009), `citeEvidence` names for
    /// another Solution to cite the same (W101), and `stopCiting` names for
    /// this one to cite no longer (W104). Absent for any other node.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub evidence: Option<Cites>,
    /// For an away goal, assumption, justification, solution or context
    /// (GSN v3 Table 1:4-1; modular plan MX19): the element it repeats and
    /// the module it names. Its identifier, name, statement and undeveloped
    /// mark above are that element's, changed there. Absent for any other
    /// node.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub away: Option<Away>,
    /// For a module or contract reference (GSN v3 Table 1:4-1; modular plan
    /// MX17): what it names. Its identifier above is that module's or
    /// contract's. Absent for any other node.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub names: Option<Names>,
    /// For a node of a contract module (GSN v3 §1:4.7; contracts plan CA5):
    /// that contract module, an argument package binding relating the
    /// interfaces of two or more modules. Its away elements cite what those
    /// interfaces publish, and an away goal there may be supported by
    /// others (§1:4.3.2). Absent for a node of an ordinary module.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub contract_module: Option<Names>,
    /// In a pattern file (TP18): each token in curly brackets its name,
    /// statement (in any language) and ball's label use, in that order,
    /// with the parameter that declares it. A token in an element that is
    /// not uninstantiated has AF-GSN-029. Absent in a case, whose braces are
    /// plain text, and for a node that uses none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tokens: Vec<NodeToken>,
}

/// What a module or contract reference names: a module reference stands
/// for the whole argument of the module it names (GSN v3 §1:4.3.7), which
/// is developed and reviewed there.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Names {
    /// The SACM id of the argument package a module reference names, or of
    /// the argument package binding a contract reference names, a contract
    /// module, or of the contract module a node is held in.
    pub id: String,
    /// The module or contract identifier GSN draws in it: its name, or its
    /// id when it has none or another shares it. The case's text, data.
    pub name: String,
}

/// What an away element repeats (MX19): it is developed, and reviewed, in
/// the module of the element it cites, not where it is repeated.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Away {
    /// The SACM id of the element it repeats, read through interface
    /// citations: `element` and `review_packet` take it. For one read
    /// through to a linked file (`file`), that file's id behind its name
    /// and `#` (`steering.sacm#SG1`), which they refuse with AF-MCP-027:
    /// the linked file is read-only here, and not reviewed in this case.
    pub cites: String,
    /// The SACM id of the module it names: the argument package that holds
    /// the element cited, or the interface the citation goes through.
    pub module: String,
    /// The module identifier GSN draws in its lower compartment: the
    /// module's name, or its id when it has none or another package shares
    /// it. The case's text, data.
    pub module_name: String,
    /// The linked file that holds the element it repeats, as the case's
    /// `href` names it, for an away element read through to another file
    /// (module files plan SF3); absent for one of this file.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file: Option<String>,
}

/// What a piece of evidence cites directly (V3, V4; §12.7).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Cites {
    /// Each `Resource` with a location, in the order cited, with its
    /// location (W45). One with no location is not listed.
    pub resources: Vec<CitedResource>,
    /// Each `Artifact`, once, in the order first cited, with its version,
    /// date (W53), owner and status (W112).
    pub artifacts: Vec<CitedArtifact>,
}

/// A `Resource` a piece of evidence cites, and its location.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct CitedResource {
    /// The SACM id of the `Resource`.
    pub id: String,
    /// Its location, as the case's other texts are read: the value in the
    /// language read, else one of the same primary language, else the
    /// first; never empty.
    pub location: String,
}

/// An `Artifact` a piece of evidence cites, with its name, version, date,
/// owner and approval status.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct CitedArtifact {
    /// The SACM id of the `Artifact`.
    pub id: String,
    /// Its name, the document it is, as the case holds it; null when it has
    /// none or an empty one.
    pub name: Option<String>,
    /// Its version, as the case holds it; null when it has none.
    pub version: Option<String>,
    /// Its date, as the case holds it, in no set form (SACM gives a date
    /// none); null when it has none.
    pub date: Option<String>,
    /// The person or team responsible for it, as the case holds it. Absent
    /// when the case does not say.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owner: Option<String>,
    /// Its approval status, in the case's own words, such as "Approved".
    /// Absent when the case does not say.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// What the report examined, each at a version, as `setCovers` records
    /// it (W106). Absent when the case does not say, which is not that it
    /// examined nothing.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub covers: Vec<CoveredInput>,
}

/// Something a report covers: a component, a requirement or a set of
/// conditions it examined, at a version.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct CoveredInput {
    /// The key a file of changes names it by, which `setCovers` takes; null
    /// when it has none.
    pub key: Option<String>,
    /// Its name; null when it has none.
    pub name: Option<String>,
    /// The version the report examined; null when none is given.
    pub version: Option<String>,
}

/// An assurance claim point on a line: the confidence Claim it shows.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Acp {
    /// The SACM id of the relationship it is on, and the line's two ends.
    pub relationship: String,
    /// The relationship's kind as its line is drawn: `supportedBy` or
    /// `inContextOf` (E11 draws an ACP on no other).
    pub kind: String,
    /// The SACM id of the node the line leaves.
    pub from: String,
    /// The SACM id of the node the line points at.
    pub to: String,
    /// The SACM id of its confidence Claim, and its label as drawn.
    pub claim: String,
    /// Its label as drawn: the Claim's GSN identifier, with the name of the
    /// Claim's argument package when that is another than the
    /// relationship's (GSN v3 §1:5.2.3).
    pub label: String,
    /// The claim is the ACP's description (R17): text, not a node. Read it
    /// with `element`; it is reviewed by itself, as a node is.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub description: bool,
}

/// One row of the outline.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct TreeRow {
    pub node: NodeRef,
    /// 1 for a root.
    pub level: u32,
    /// What the node says beside its identifier: its name or statement.
    pub text: Option<String>,
    /// Its statement, where `text` is its name (MF16): what the argument
    /// says, without asking for each node.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub statement: Option<String>,
    /// The node again under another parent (SP8).
    pub reference: bool,
    /// The line that puts this row under the row above it is defeated: the
    /// support or context line the outline places it by, or its own
    /// challenge of that node or of a line from it (DF4, DF10). Never on the
    /// first row of a tree from a node, which has no row above it here.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub line_defeated: bool,
    /// The uninstantiated mark: the node is part of a pattern (R13).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub uninstantiated: bool,
    /// The to-be-supported-by-contract mark: the goal's support is to come
    /// from another module by a contract not yet named (MX18).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub supported_by_contract: bool,
    /// The public decorator: an interface of its module publishes the node
    /// (MX16).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub public: bool,
    /// The ball on the line into the node: multiplicity or optionality
    /// (R18, E13).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub multiplicity: Option<Multiplicity>,
    /// An away element (MX19): the element it repeats and its module. It
    /// has nothing under it here, unless it is in a contract module.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub away: Option<Away>,
    /// A module or contract reference (MX17): what it names. It has nothing
    /// under it here.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub names: Option<Names>,
    /// The contract module the node is held in (CA5). Absent for a node of
    /// an ordinary module.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub contract_module: Option<Names>,
    /// The proposals waiting for the user, neither accepted nor rejected,
    /// that change this node or a node under it, by its support and context
    /// lines, by id (#1026): what is under it is not settled. A proposal
    /// changes the node it edits, or whose support or context it changes
    /// (the parent of what it adds, connects or cites, a line's parent
    /// end), never a child it connects or a node it cites. A round of
    /// challenges over a case still being built skips such a node, for a
    /// later round; a node the user named by itself is challenged all the
    /// same. Absent when none waits.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub proposals_waiting: Vec<String>,
}

/// `argument_tree`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Tree {
    pub of: Of,
    pub rows: Vec<TreeRow>,
    /// The cursor of the next page; absent on the last.
    pub next: Option<String>,
}

/// `problems`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Problems {
    pub of: Of,
    pub rows: Vec<Problem>,
    /// The cursor of the next page, which `cursor` takes; null on the last.
    pub next: Option<String>,
}
