//! What may be done where, and what goes with a removal.

use crate::contract::details::{HeldLine, NodeKind};
use crate::contract::diagram::MultiplicityKind;
use serde::{Deserialize, Serialize};
#[cfg(feature = "typescript")]
use ts_rs::TS;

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
    /// Why an away goal may not repeat this goal in support, where it may as
    /// context: it would close a circle through another module
    /// (`AF-EDIT-018`) or a confidence argument (`AF-EDIT-122`). Null where
    /// it may.
    pub refusal: Option<String>,
    /// The same as context, where it may in support.
    pub context_refusal: Option<String>,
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
    /// Why a module reference under the node may not name it in support
    /// (W68), or null: `AF-EDIT-076`, it is the parent's module or holds
    /// it, or its module references lead back to either; `AF-EDIT-018`, it
    /// would support the node through itself (AF-GSN-025); `AF-EDIT-122`,
    /// the node is in the confidence argument of what it stands for
    /// (AF-GSN-035).
    pub reference_refusal: Option<String>,
    /// The same for a module reference joined as context.
    pub reference_context_refusal: Option<String>,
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
    /// The module references that would stand for a goal more: one
    /// made for an ACP that goes, which stays (V16, #1827).
    pub references: Vec<RemovalCiter>,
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
    /// The module references that would stand for a goal more were the ACP
    /// removed and its goal kept: one made for the ACP, and no longer an
    /// ACP's own (V16, #1827).
    pub references: Vec<RemovalCiter>,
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
    /// The module references that would stand for a goal more: one
    /// made for an ACP that goes with the line, which stays (V16, #1827).
    pub references: Vec<RemovalCiter>,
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
    /// With `AF-EDIT-015`, the line it is refused for when that is what the
    /// line holds (#940); null otherwise.
    pub held: Option<HeldLine>,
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
    /// The module references that would stand for a goal more once it is
    /// linked: it is then no longer an ACP's own (W36, V16, #1827).
    pub references: Vec<RemovalCiter>,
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
    /// The away elements the move would leave citing what is not public,
    /// which AF-GSN-016 then reports, in the order the diagram draws them:
    /// the user is asked before the move is made (W105, #1771). Empty when
    /// it cannot be made.
    pub unpublished: Vec<RemovalCiter>,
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
