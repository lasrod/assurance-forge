//! GSN commands: what may be added where, the SACM operations each add is,
//! and the SACM operations a change of a node's text is.
//!
//! [`choices`] answers, for a node of the view or the empty canvas, which of
//! the six GSN element kinds can be added there and why each other one cannot.
//! [`add`] adds one, as one `sacm::edit::batch`: every operation is applied or
//! none is. What is added reads back, by the reading rules, as the kind chosen
//! joined to its parent as chosen. The writing rules (W1 to W14) are in
//! `docs/standards/sacm-gsn-mapping.md` ("Writing GSN as SACM"), which the
//! comments here cite.
//!
//! [`set_text`] changes a node's identifier, name or statement: the inverse of
//! the reading rules T1 to T3, as W15 to W17 record. [`removal`] and
//! [`remove()`] answer what removing a node deletes and remove it (W18 to W20);
//! [`acp_removal`] and [`remove_acp()`] do the same for an ACP (W35), and
//! [`line_removal`] and [`remove_line()`] for one line (W37).
//! [`connect_targets`] and [`connect_node`] give a node another parent, or
//! its first (W47 to W50); [`connect_children`] and [`connect_child`] do it
//! from the parent, citing an element of another module by an away element
//! (W96). [`new_case()`] makes the document of a new case (W51).
//! [`new_pattern`] makes the document of a new pattern (W64).
//! [`set_uninstantiated`] sets or clears a node's uninstantiated mark (W54).
//! [`choice_addable`] and [`add_choice`] add a choice below a Goal over its
//! support lines (W83), [`set_text`] with [`TextField::Statement`] on a
//! choice sets its label and bound (W84), and [`choice_removable`] and
//! [`remove_choice`] remove it (W85); a choice is added only in a pattern
//! file (W65).
//! [`balls`] and [`set_ball`] set a line's ball of multiplicity or
//! optionality (W55); [`set_text`] with [`TextField::MultiplicityLabel`] sets
//! a solid ball's label (W56). In a case, which is not a pattern file, each
//! only removes what the file has (W65, AF-EDIT-069).
//! [`add_module`], [`rename_module`] and [`remove_module`] add, rename and
//! remove an empty argument package (W57 to W59); [`module_removal`] says
//! whether one can be removed; [`add_module_inside`] adds one inside
//! another, a module of modules (MX21 a), which then holds no node
//! (AF-EDIT-086), as a package that holds an argument takes no module
//! (AF-EDIT-087).
//! [`set_statement_language`] says which language a text of a statement is
//! in, and [`remove_statement_text`] removes one (#1307).
//! [`add_description`], [`set_description_text`] and [`remove_description`]
//! add, edit and remove a node's further descriptions, those after the
//! first, which the diagram does not draw (W97 to W99, #1364);
//! [`further_descriptions`] reads them.
//! [`module_targets`] and [`move_to_module()`] move a node, with what is
//! under it only through it, into another module (W105, #1359): the one
//! gesture by which the editor makes a line between two modules (MX12 a,
//! amended).
//! [`set_case_name`] sets the case's own name, the one an export is titled
//! by (W93).
//! [`away_choices`] and [`add_away`] add an away goal, assumption,
//! justification, solution or context citing an element of another module
//! (W60 to W63, W66), only what an interface publishes when the module has
//! one. [`clear_away_text`] clears an away element's own identifier, name
//! and statement, which a file may give it (W95, AF-GSN-015's repair).
//! [`set_public`] sets or clears a node's public mark (W67), and
//! [`set_public_in`] in a module of modules around it (W107).
//! [`add_module_reference`] adds a module reference naming another module
//! (W68); [`AwayChoices::reference`] says where one can go.
//! [`set_supported_by_contract`] sets or clears a Goal's
//! to-be-supported-by-contract mark (W70).
//! [`defeat_change`] and [`set_defeated`] mark a node or a line defeated and
//! clear the defeat (W87, W88; DF1, DF2, DF5, DF6 of the challenges plan).
//! [`declaration_change`] and [`clear_declaration`] set a line's
//! declaration back to `asserted` (W89, #940); [`held_by`] names the line
//! a change of premises was refused for (AF-EDIT-015).
//! [`set_package_description`] sets the description of a module, a contract
//! module or the case, as a statement is written (W102, #1358).
//! [`set_pattern_text`] sets a topic of a pattern's description (W77), and
//! [`set_text`] with [`TextField::Participant`] an element's participant
//! text (W78): only in a pattern file ([`description_refusal`], AF-EDIT-090).
//! [`declare_parameter`] declares a token of a pattern's texts as its
//! parameter, an abstract term (W79), only in a pattern file
//! ([`declaration_refusal`], AF-EDIT-091 to 093); [`pattern_repairs`] gives
//! the pattern checks' repairs (`crate::parameters`).
//! [`pattern_form`] says what a use of a pattern asks, and [`use_pattern()`]
//! builds it in a case: the pattern copied in as a pattern package, and its
//! instances under a Goal, a ball under a ball asked per instance of the
//! outer one (W80, W81; pattern templates plan, T4, T7).
//! [`add_contract_module`] makes a contract module relating two or more
//! modules through their interfaces (W71), with [`contract_participants`]
//! for the modules that may take part; [`add_away`] adds its away elements
//! (W72); [`rename_module`] and [`remove_module`] rename and remove it
//! (W73); and what one may not hold is refused (W74).

use std::collections::{HashMap, HashSet};
use std::fmt;

use sacm::edit::{
    self, AddReference, BatchError, BatchMutation, CreateArgumentReasoning,
    CreateArtifactReference, CreateAssertedContext, CreateAssertedEvidence,
    CreateAssertedInference, CreateClaim, CreateDescription, CreateTaggedValue, DeleteElement,
    SetAssertionDeclaration, SetContent, SetName,
};
use sacm::model::{
    AssertionDeclaration, Document, ElementId, ElementKind as SacmKind, LangString,
    MultiLangString, ReferenceEnd, SacmElement,
};

use crate::ElementKind;
use crate::view::{Code, EdgeKind, NodeKind, PLACEHOLDER_KEY, PLACEHOLDER_VALUE, View};

mod acp;
mod away;
mod away_text;
mod case_name;
mod challenge;
mod choice;
mod connect;
mod contract;
mod contract_module;
mod declaration;
mod defeat;
mod descriptions;
mod fold;
mod free_id;
#[cfg(test)]
mod generated;
mod instantiate;
mod module;
mod module_reference;
mod move_node;
mod move_to_module;
mod multiplicity;
pub(crate) mod named;
mod new_case;
mod package_description;
mod parameters;
mod pattern_text;
mod public;
#[cfg(test)]
pub(crate) mod reference;
mod remove;
mod remove_acp;
mod remove_line;
mod remove_pattern;
mod renumber;
mod repair;
mod repairs;
mod statement_language;
mod tag_language;
mod term_context;
mod uninstantiated;
mod use_pattern;
pub use acp::{
    ACP_KINDS, ACP_PREFIX, AcpChoices, AcpGoal, AcpKind, acp_choices, acp_node_refusal, add_acp,
    link_acp,
};
pub use away::{
    AWAY_KINDS, AwayChoice, AwayChoices, AwayModule, add_away, add_away_linked, add_away_recorded,
    adds_in_contract, away_choices, away_choices_linked, linked_cite_refused,
};
pub use away_text::{away_text_clearing, clear_away_text, clear_away_text_recorded};
pub use case_name::{is_the_case, set_case_name};
pub use challenge::{
    CHALLENGERS, Challenged, LineTarget, challenge, challenge_choices, move_challenge,
};
pub use choice::{ChoicePlan, add_choice, choice_addable, choice_removable, remove_choice};
pub use connect::{
    ChildConnected, ConnectTarget, ConnectTargets, Connected, connect_child, connect_children,
    connect_node, connect_node_as, connect_targets,
};
pub use contract::{set_supported_by_contract, supported_by_contract_change};
pub use contract_module::{Participant, add_contract_module, contract_participants};
pub use declaration::{
    HeldLine, Holding, clear_declaration, declaration_change, held_by, line_declaration, watched,
};
pub(crate) use defeat::challenged_targets;
pub use defeat::{defeat_change, set_defeated};
pub use descriptions::{
    add_description, descriptions_refusal, further_description_ids, further_descriptions,
    remove_description, set_description_text,
};
pub use fold::{Fold, Folded, fold_strategy, strategy_fold};
pub use instantiate::{Instantiation, branch_pattern, instantiate, instantiate_top};
pub use module::{add_module, add_module_inside, module_removal, remove_module, rename_module};
pub use module_reference::{ReferenceChoice, add_module_reference, referable, reference_choice};
pub use move_node::{MoveTarget, MoveTargets, Moved, move_node, move_targets};
pub use move_to_module::{
    ModuleTarget, ModuleTargets, MovedToModule, module_targets, move_to_module,
};
pub use multiplicity::{BALLS, BallGone, Balls, balls, label_removal, label_settable, set_ball};
pub use named::{Named, named};
pub use new_case::{NewCase, PatternNamed, new_case, new_case_in, new_pattern};
pub use package_description::{describable, package_description_values, set_package_description};
pub use parameters::{
    Declarations, Declared, PatternRepairs, declaration_refusal, declare_parameter, pattern_repairs,
};
pub use pattern_text::{description_refusal, set_pattern_text};
pub use public::{
    Narrowing, PublicPlan, is_public_in, public_change, public_citers, public_citers_in,
    public_modules, public_narrowing, public_plan, public_widening, set_all_public, set_public,
    set_public_in,
};
pub use remove::{Removal, Removed, removal, removal_citers, remove};
pub use remove_acp::{AcpRemoval, ConfidenceArgument, acp_removal, remove_acp};
pub use remove_line::{LineRemoval, LineRemoved, line_removable, line_removal, remove_line};
pub use remove_pattern::{pattern_removal, remove_pattern};
pub use renumber::{Renumbered, renumber, renumbering};
pub use repair::{
    Repaired, repair_described, repair_join, repairable, set_undeveloped, undeveloped_change,
};
pub use repairs::{Repair, Repairs, repairs};
pub use statement_language::{remove_statement_text, set_statement_language};
pub use tag_language::{Untagged, tag_untagged, untagged};
pub use term_context::{add_term_context, term_context_refusal, term_contexts};
pub use uninstantiated::{set_uninstantiated, uninstantiated_change};
pub use use_pattern::{
    BallAnswer, ChoiceAnswer, FormAlternative, FormBall, FormChoice, FormParameter, PatternForm,
    PatternUse, Used, content_key, pattern_form, unbuilt_line, use_pattern,
};

/// One line of a relationship, from `from` to `to` as the view draws it:
/// what an ACP goes on (W33), and what a line's removal takes (W37).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Line<'a> {
    pub relationship: &'a str,
    pub from: &'a str,
    pub to: &'a str,
}

/// Where an element is to be added.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target<'a> {
    /// The empty canvas: a top-level Goal (W8).
    Canvas,
    /// Under the node with this SACM id.
    Node(&'a str),
}

/// Why a kind cannot be added where it was asked for. The frontend words it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Refusal {
    /// AF-EDIT-001: a Solution, Context, Assumption or Justification is a leaf.
    Leaf,
    /// AF-EDIT-002: the node's GSN kind is not known (a neutral node).
    KindUnknown,
    /// AF-EDIT-003: GSN does not allow it: a Strategy is supported only by
    /// Goals.
    NotUnderStrategy,
    /// AF-EDIT-004: the Strategy is the reasoning of no inference, or of
    /// several, so there is no one inference to add a premise to.
    NoOneInference,
    /// AF-EDIT-005: there is no `ArgumentPackage` to add to.
    NoPackage,
    /// AF-EDIT-006: only a Goal can be added at the top level.
    TopLevelGoalOnly,
    /// AF-EDIT-011: the id is of no node (or line) the diagram draws, or of
    /// one not of a kind the command takes there: a line as a parent, a
    /// node other than a Strategy to fold.
    NotANode,
    /// AF-EDIT-015: something the diagram does not draw refers to what a
    /// removal would delete, or it holds more than its text, or a line that
    /// would go is not drawn (#1757) or has an end in another file (#1830), so it is not removed
    /// (W19).
    Entangled,
    /// AF-EDIT-016: the node is drawn under several nodes, so there is no
    /// one line to move (W21).
    SeveralParents,
    /// AF-EDIT-017: the node is joined in a way a move does not carry: it
    /// challenges something, or its line is not a plain `SupportedBy` or
    /// `InContextOf` (W21).
    JoinNotMoved,
    /// AF-EDIT-018: the place is the node itself or under it (W22).
    UnderItself,
    /// AF-EDIT-019: the node is there already (W22).
    AlreadyThere,
    /// AF-EDIT-020: the place is in another argument package (W22).
    OtherPackage,
    /// AF-EDIT-021: only a Goal (W26) or a Strategy (W113) is marked
    /// undeveloped.
    NotAGoal,
    /// AF-EDIT-022: the element is supported, and an undeveloped one has no
    /// support (W26, W113).
    GoalSupported,
    /// AF-EDIT-023: the element is not joined in a way a repair mends (W27).
    NothingToRepair,
    /// AF-EDIT-024: the Strategy supports no Goal, so there is no line to
    /// move it by (W21).
    StrategyAlone,
    /// AF-EDIT-025: the element keeps a support line where GSN has context,
    /// and the Goal is undeveloped: the move would support it (W22).
    WouldSupportUndeveloped,
    /// AF-EDIT-026: only a Goal or a Solution challenges (W30).
    NotAChallenger,
    /// AF-EDIT-027: the line is not the first of the relationship it is
    /// drawn for, where a challenge of that relationship is drawn (W29).
    NotTheFirstLine,
    /// AF-EDIT-028: a counter goal or counter evidence stays a challenge: it
    /// is moved onto what it is to challenge, not to the top level (W32).
    ChallengeStays,
    /// AF-EDIT-029: an ACP goes on a `SupportedBy` or `InContextOf` line, or
    /// a Solution or a Context; GSN v3 puts none elsewhere (W33).
    NotAnAcpPlace,
    /// AF-EDIT-030: an ACP on a Solution or a Context comes with SACM 2.4:
    /// SACM 2.3 cannot hold it (W33, gap row 7).
    AcpNeedsSacm24,
    /// AF-EDIT-031: the line carries no ACP the diagram draws for that
    /// Claim (W35).
    NotAnAcp,
    /// AF-EDIT-033: the goal is already an ACP of the line (W36).
    AlreadyAnAcp,
    /// AF-EDIT-034: the line is part of the goal's own argument, directly
    /// or through the confidence argument of a line in it, a chain of ACPs
    /// among them, which cannot be its own confidence argument (W36, #949).
    AcpOfItself,
    /// AF-EDIT-035: an ACP names a goal that exists only when it is the top
    /// goal of an argument package (W36).
    NotATopGoal,
    /// AF-EDIT-036: the line from a Goal to its Strategy is removed only
    /// with the Strategy: an inference keeps its target (W37).
    StrategyLine,
    /// AF-EDIT-037: removing the line would change what a node at its end
    /// is drawn as, such as a Solution or a Context known only by its line
    /// (W37).
    KindFromLine,
    /// AF-EDIT-038: the line is challenged, so it is not removed alone
    /// (W37).
    LineChallenged,
    /// AF-EDIT-039: only a support or context line is removed alone, by a
    /// relationship that names its lower end once (W37).
    NotARemovableLine,
    /// AF-EDIT-040: the nodes no longer share one identifier, or one is not
    /// drawn: there is nothing to renumber (W38).
    NothingToRenumber,
    /// AF-EDIT-041: the Strategy supports no Goal, several, or one together
    /// with something else: there is no one line above it to make it the
    /// reasoning of (W39).
    StrategyNotAtOneGoal,
    /// AF-EDIT-042: something below the Strategy is not a Goal, or is the
    /// Goal above it (W39).
    NotOnlyGoalsBelow,
    /// AF-EDIT-043: the Strategy is already the reasoning of an inference
    /// (W39).
    AlreadyReasoning,
    /// AF-EDIT-044: the one relationship above the Strategy is evidence, or
    /// an inference with a reasoning of its own (W39).
    NotAPlainInferenceAbove,
    /// AF-EDIT-046: the id is of no `Term` or `Expression` of the document
    /// (W44).
    NotATerm,
    /// AF-EDIT-047: a term context of the term is already joined to the
    /// node (W44).
    AlreadyTermContext,
    /// AF-EDIT-048: a Strategy, a counter goal or counter evidence is not
    /// given another parent (W47).
    NotConnectable,
    /// AF-EDIT-049: the node is joined to nothing and its kind takes either
    /// line, support or context (an away goal, a module reference), the
    /// place allows both, and the connection does not say which (W47, W96;
    /// #1324). Where the place allows one, that one is drawn.
    JoinUnsaid,
    /// AF-EDIT-050: the element has an implementation constraint, which
    /// only an abstract element has (SACM 2.3 §8.6), so its uninstantiated
    /// mark is not cleared (W54).
    ConstraintNeedsMark,
    /// AF-EDIT-051: another element names it as its abstract form, which
    /// is abstract (§8.2), so its uninstantiated mark is not cleared (W54).
    PatternOfInstance,
    /// AF-EDIT-052: the element names an abstract form: it is an instance of
    /// a pattern element, which is concrete (§8.2), so it is not marked
    /// uninstantiated (W54).
    InstanceOfPattern,
    /// AF-EDIT-053: a ball of multiplicity or optionality goes only on a
    /// line drawn as `SupportedBy` or `InContextOf`: not on a challenge, nor
    /// on a line drawn neutral, such as a cited one (W55).
    NotABallPlace,
    /// AF-EDIT-054: the element at the line's lower end is drawn under
    /// several nodes, so a ball on it could not say which line it decorates
    /// (W55, pattern plan PT7).
    BallOnSeveralParents,
    /// AF-EDIT-055: the node carries a ball of multiplicity or optionality,
    /// which decorates its one line, so it is not given another parent (W47,
    /// pattern plan PT7).
    BallHasOneParent,
    /// AF-EDIT-056: the line into the element carries a ball, which stands
    /// for a class of instances, so its uninstantiated mark is not cleared
    /// (W54, pattern plan PT9).
    BallNeedsMark,
    /// AF-EDIT-057: only a solid ball has a label: the line into the element
    /// carries none (W56, GSN v3 Table 1:3-1).
    NoSolidBall,
    /// AF-EDIT-058: a module's name cannot be empty (W57, W58; modular plan
    /// MX5, MX15).
    ModuleNameEmpty,
    /// AF-EDIT-059: another argument package or interface of the file has
    /// the name, or is identified by it, so the name would not identify the
    /// module (W57, W58; MX5).
    ModuleNameTaken,
    /// AF-EDIT-060: the element is not an argument package of the file
    /// (W57 to W59), or is one in a pattern's copy, no module of the case
    /// (R35): no contract module relates it (W71) and no module reference
    /// names it (W68).
    NotAModule,
    /// AF-EDIT-061: the module holds elements, so it is not removed (W59,
    /// MX15).
    ModuleNotEmpty,
    /// AF-EDIT-062: something outside the module refers to it, or into it,
    /// so it is not removed (W59, MX15).
    ModuleReferredTo,
    /// AF-EDIT-063: the module is the only element at the top of the file,
    /// which cannot be written with none, so it is not removed (W59).
    ModuleIsTheFile,
    /// AF-EDIT-064: the element an away element is to cite is not in another
    /// argument package of the file than the one the away element goes
    /// into, or no other argument package holds an element of the kind
    /// (W60; modular plan MX6).
    AwayNotElsewhere,
    /// AF-EDIT-065: the element is not one an away element of the kind
    /// repeats: not drawn as that kind, a counter goal or counter evidence,
    /// a placeholder, not of the citing element's class (a `Claim` for an
    /// away goal, assumption or justification, an `ArtifactReference` for
    /// an away solution or context), or itself a citation; or the kind is
    /// no away kind, a Strategy (W60, W66; MX7, MX9).
    AwayNotOfKind,
    /// AF-EDIT-066: nothing goes under an away element: it is developed in
    /// the module it cites (W61; MX8, GSN v3 §1:4.3.2).
    UnderAway,
    /// AF-EDIT-067: an away element's identifier, name, statement and
    /// undeveloped mark are the cited element's, so they are changed there
    /// (W62; MX4).
    AwayRepeats,
    /// AF-EDIT-068: away elements cite the element, or one a removal would
    /// delete, directly or through interface citations, so it is not
    /// removed; [`removal_citers`] names them (W63; MX13).
    CitedByAway,
    /// AF-EDIT-069: pattern notation is added only in a pattern file: in a
    /// case the uninstantiated mark is not set, no ball of multiplicity or
    /// optionality is put on a line and no label is given, and the case
    /// editor only removes them (W65; pattern templates plan, TP19, TP20).
    PatternOnly,
    /// AF-EDIT-070: only what an away element may repeat is made public: a
    /// Goal, a Solution, a Context, an Assumption or a Justification that
    /// is not a counter goal or counter evidence, a placeholder, or itself
    /// a citation (W67; GSN v3 Table 1:4-1; modular plan MX7, MX9, MX16).
    NotPublishable,
    /// AF-EDIT-071: several interfaces implement the element's module, and
    /// which one it is to be published in cannot be told (W67; MX16).
    SeveralInterfaces,
    /// AF-EDIT-072: away elements cite the element through a citation in an
    /// interface that clearing its public mark would remove, so it is not
    /// cleared; [`public_citers`] names them (W67; MX16, MX13).
    PublicCitedByAway,
    /// AF-EDIT-073: the element's module has an interface, which does not
    /// publish it, so an away element does not cite it (W60, W66; MX6 c,
    /// GSN v3 §2:9.6.7).
    AwayNotPublished,
    /// AF-EDIT-074: nothing is joined to a module or contract reference but
    /// the line it is used by: nothing goes under it, and it is not
    /// challenged (W69; GSN v3 Table 1:4-2 lists no line from either).
    UnderReference,
    /// AF-EDIT-075: a module or contract reference's identifier is the
    /// module's it names (GSN v3 Table 1:4-1), changed by renaming that
    /// module (W69; modular plan MX17).
    ReferenceIdentifier,
    /// AF-EDIT-076: the module a module reference is to name is not another
    /// argument package of the file than the one it goes into, or one that
    /// holds that one, or one whose module references lead back to either:
    /// its argument would support itself (W68; GSN v3 §1:4.3.7). Or there
    /// is no such module.
    ReferenceNotElsewhere,
    /// AF-EDIT-077: a goal to be supported by contract has no support in
    /// its module: the mark is not set on a supported Goal, and nothing is
    /// added, moved or connected in support under a marked one (W70; GSN v3
    /// §1:4.3.2; modular plan MX18).
    ContractGoalSupported,
    /// AF-EDIT-078: only a Goal is marked to be supported by contract, and
    /// not a counter goal, which no away goal repeats (W70; GSN v3 Table
    /// 1:4-1; MX7, MX18).
    NotAContractGoal,
    /// AF-EDIT-079: the element is in a contract module, where the editor
    /// does not make this change: only away elements are added there, and
    /// the lines between them, and removed (R30; contracts plan K2, CA8).
    /// A move, a connection, a repair, a renumbering, a fold, an ACP linked,
    /// and the undeveloped, uninstantiated and multiplicity marks stay
    /// refused there.
    InContractModule,
    /// AF-EDIT-080: a contract module holds away elements and the
    /// relationships between them, nothing else: SACM 2.3 cannot hold an
    /// element of its own there (§11.5's OCL; contracts plan CA4, gap row
    /// 18), so no Goal, Strategy, Solution, Context, Assumption,
    /// Justification, counter goal, counter evidence or ACP is added in
    /// one, and nothing is added under an element of its own that a file
    /// holds.
    ContractOwnElement,
    /// AF-EDIT-081: a module or contract reference "cannot be used within a
    /// contract module" (GSN v3 Table 1:4-1; contracts plan CA7).
    ReferenceInContract,
    /// AF-EDIT-082: the public and to-be-supported-by-contract decorators
    /// are not set within a contract module, which "does not have a module
    /// interface of its own and cannot publish public elements" (GSN v3
    /// §1:4.7.3) and where the contract mark "cannot be used" (Table 1:4-1;
    /// contracts plan CA7). Clearing either is allowed.
    DecoratorInContract,
    /// AF-EDIT-083: a contract module's participants are the interfaces of
    /// the modules it relates (SACM 2.3 §11.5; contracts plan CA2, CA8):
    /// the module named has no interface.
    ParticipantWithoutInterface,
    /// AF-EDIT-084: a contract module relates two or more modules (SACM 2.3
    /// §11.5, `participantPackage[2..*]`; contracts plan CA2).
    TooFewParticipants,
    /// AF-EDIT-085: an away element of a contract module cites only what
    /// the interface of one of its participants publishes (GSN v3 §1:4.7.3;
    /// contracts plan CA6).
    NotAParticipant,
    /// AF-EDIT-086: the argument package holds modules, and a package that
    /// holds modules holds nothing else (SACM 2.3 §11.4; modular plan MX21
    /// a), so no node is added to it: its argument goes into a module it
    /// holds (GSN v3 §1:4.1.3).
    HoldsModules,
    /// AF-EDIT-087: the argument package holds an argument, and a package
    /// that holds modules holds nothing else (SACM 2.3 §11.4; modular plan
    /// MX21 a), so no module is added to it.
    HoldsArgument,
    /// AF-EDIT-089: XMI metadata in the file (an `xmi:Add`'s `addition`,
    /// an `xmi:Difference`'s `container`, an `xmi:Replace`'s
    /// `replacement`) names an element the change would delete, or what it
    /// holds, or a value a text set would drop, and would then name
    /// nothing: libSACM refuses it (LIB-EDIT-026), so it is refused before
    /// it is offered (#799, #802).
    NamedByMetadata,
    /// AF-EDIT-090: a pattern's description is set only in a pattern file
    /// (R24): in a case no topic of it is set, nor an element's participant
    /// text (W77, W78; pattern templates plan, TP4, TP19).
    DescriptionPatternOnly,
    /// AF-EDIT-091: a parameter is declared only in a pattern file (R24):
    /// a case's terms are concrete, and a token in a case is plain text
    /// (W79; pattern templates plan, TP5, TP19).
    ParameterPatternOnly,
    /// AF-EDIT-092: a parameter is one token in curly brackets, such as
    /// `{command}` (GSN v3 Table 1:3-2; TP6, W79).
    NotAToken,
    /// AF-EDIT-093: a term of the file is written as the token already: a
    /// parameter declared, or a term the token would be told from by
    /// nothing (W79, W40's AF-TERM-002).
    TokenTaken,
    /// AF-EDIT-094: the file a use is made from is not a pattern: not every
    /// element at its top is an abstract `AssuranceCasePackage` (R24; T4).
    NotAPattern,
    /// AF-EDIT-095: the pattern has no identifier or no version, which tell
    /// its copy in a case apart (TP3, TP14).
    PatternUnnamed,
    /// AF-EDIT-096: the case holds a copy of a pattern with this identifier
    /// and version and other content: the pattern needs a new version
    /// (TP14).
    PatternCopyDiffers,
    /// AF-EDIT-097: a pattern is used on a Goal with no support line below
    /// it, so the use does not mix with support already there (TP10).
    PatternGoalSupported,
    /// AF-EDIT-098: the pattern's top is not exactly one Goal, which a use
    /// builds from (TP10, AF-GSN-030).
    PatternTopNotOneGoal,
    /// AF-EDIT-100: the pattern holds what a use does not build: something
    /// other than Goals, Strategies, Solutions, Contexts, Assumptions and
    /// Justifications joined by support and context lines under one top
    /// Goal, such as an away element, a challenge or a second root (T4); an
    /// ACP is built (#962) where its confidence argument is its own: no line
    /// outside a ball's or an alternative's branch shares it, and a package
    /// of its own holds nothing else; a choice is built (T9) where it is between Goals, below a Goal,
    /// with no ball on the line into it, and asks no more alternatives than
    /// it has. Also content the pattern keeps unread (preserved content)
    /// that holds an id, or names an element the copy or an instance gives
    /// another id, one the case has or reserves (libSACM's `DuplicateId`;
    /// #1136).
    PatternNotBuilt,
    /// AF-EDIT-145: a line of the pattern has a text a use cannot build
    /// (#1770): a note, a tag or a description that names an element by
    /// reference, which would name the pattern's from the case; or a
    /// description with a token whose value a list below the line gives each
    /// instance, where the line is made once for all of them and
    /// AF-GSN-033 would not say it was left. `unbuilt_line` names the line.
    PatternLine,
    /// AF-EDIT-146: the pattern has more lines, or repeats more text, than a
    /// file is opened with ([`crate::lines`]), or would leave the case so.
    PatternLines,
    /// AF-EDIT-101: the answers are not those the use asks: a value missing
    /// or empty, a ball not answered, or an answer for what the pattern
    /// does not have (TP11).
    PatternAnswers,
    /// AF-EDIT-115: a choice is answered with a number of alternatives its
    /// label does not allow: exactly `m` for "m of n", one at least for any
    /// other label or none (T9; GSN v3 Table 1:3-1).
    PatternChoiceCount,
    /// AF-EDIT-102: a pattern is used in a case, not in a pattern: a pattern
    /// that uses another is out of the plan's scope.
    PatternInPattern,
    /// AF-EDIT-103: the element is in a pattern package of the case, which
    /// is the pattern's, read only (TP14).
    InPatternPackage,
    /// AF-EDIT-104: the case has no root `AssuranceCasePackage` to hold the
    /// pattern's copy as a package of its own (TP14).
    NoCaseForPattern,
    /// AF-EDIT-105: the Goal a use is made on is already an instance, its
    /// `abstractForm` naming a pattern element, and the pattern's top is
    /// uninstantiated: SACM holds one `abstractForm` (§8.2, `[0..1]`), which
    /// a use does not overwrite (TP12).
    PatternGoalInstance,
    /// AF-EDIT-106: a concrete element of the case names an element of the
    /// pattern package as its `abstractForm`, an instance of it (R36), so the
    /// package is not removed: the instance would name nothing (W82; T5,
    /// TP14).
    PatternInUse,
    /// AF-EDIT-107: the element is not a pattern package of the case (R35),
    /// which is what is removed as a pattern (W82).
    NotAPatternPackage,
    /// AF-EDIT-108: the pattern package holds a link to an element of
    /// another file, or content libSACM keeps without reading it, which its
    /// removal would lose unseen, as W59 refuses for a module (W82).
    PatternHoldsUnread,
    /// AF-EDIT-109: a use names no pattern, or names two: a pattern file's
    /// text and a copy in the case; or the copy it names is no pattern
    /// package of the case (T8; TP15).
    PatternSourceUnknown,
    /// AF-EDIT-012: an identifier cannot be empty.
    IdentifierEmpty,
    /// AF-EDIT-013: another element of the node's module has the
    /// identifier (MX22).
    IdentifierTaken,
    /// AF-EDIT-014: the text is the value of a terminology expression, which
    /// is not edited as text.
    TextIsExpression,
    /// W83: a choice ranges over two lines or more, and the Goal has fewer
    /// support lines (GSN v3 Table 1:3-1: "alternatives").
    ChoiceTooFew,
    /// W83: a choice ranges over Goals: a line it would take is not a
    /// support line by inference to a Goal, or a kind other than a Goal
    /// would go under a choice.
    ChoiceOverNonGoal,
    /// W83, G5-Q2 of the pattern plan: a choice and a Strategy on one line,
    /// either above the other, need a second inference with an element
    /// between them, which PT10 (b) does not give.
    ChoiceWithStrategy,
    /// W83: a choice takes a new Goal under it and is removed by its own
    /// command; it is not moved, connected, challenged or given context,
    /// and nothing is moved or connected under it.
    AtChoice,
    /// DF8 of the challenges plan: a defeated element's declaration says
    /// `defeated`, and the declaration it replaced is kept in a tag (DF1,
    /// DF2), so no command writes the declaration, or adds a source to or
    /// moves a defeated relationship, while it is defeated: the defeat is
    /// cleared first.
    Defeated,
    /// DF5 of the challenges plan (W87): only a node drawn as a Goal, an
    /// Assumption or a Justification, and a line drawn as `SupportedBy`,
    /// `InContextOf` or a challenge, is marked defeated. SACM 2.3 holds
    /// defeat on a `Claim` and an `AssertedRelationship` only: a Strategy,
    /// a Solution or a Context has no declaration to hold it (gap row 3),
    /// and a module, a contract or a reference to one is no assertion.
    NotDefeatable,
    /// DF6 (W87): defeat is the outcome of a valid challenge (GSN v3
    /// §1:6.3.7, §1:6.3.11), so only what a challenge targets is marked.
    NotChallenged,
    /// W88: the defeat is not cleared when the element records no
    /// declaration it replaced (DF1, DF2's tag), as in a file from another
    /// tool: which declaration to restore is not known.
    DefeatUnrecorded,
    /// AF-EDIT-120: a line the removal would take a premise out of is
    /// challenged: a challenge of "A and B support C" is not one of "B
    /// supports C" (W18, #929).
    PremiseLineChallenged,
    /// AF-EDIT-121: the line is declared `asCited`, or is a citation: its
    /// declaration is the cited relationship's, and is not cleared here
    /// (W89, #940).
    DeclarationCited,
    /// AF-EDIT-122: the place is in the confidence argument of a line in
    /// the node's own argument, through an ACP: under it, that line would be
    /// part of its own confidence argument (W48, W22, #954), as AF-EDIT-034
    /// refuses a link (W36).
    ConfidenceOfItself,
    /// AF-EDIT-123: Instantiate… (pattern templates plan, T10; TP17): the
    /// Goal's branch holds no pattern notation (an uninstantiated node, a
    /// ball or a choice), so there is nothing to instantiate.
    InstantiateNothing,
    /// AF-EDIT-124: Instantiate… finds no Goal to instantiate the pattern
    /// notation on: no concrete Goal above it whose line in carries no ball
    /// and that nothing of the pattern is above, or a node below that Goal
    /// on the way up has more than one parent, so which branch is meant is
    /// not known.
    InstantiateNoGoal,
    /// AF-EDIT-125: Instantiate… would move a branch that the rest of the
    /// case names: a line into it from outside (a second parent), an
    /// element outside it that refers to one of its elements (a context on
    /// one of its lines among them), a confidence argument of one of its
    /// lines that the rest of the case shares, or whose package it does, or
    /// the Goal's own context also reached from below.
    InstantiateBranchShared,
    /// AF-EDIT-128: the language the case's texts with none are to be
    /// tagged with is not shaped as a BCP 47 language tag (W92, #1195).
    LanguageTagMalformed,
    /// AF-EDIT-129: the case holds a second language, and the language its
    /// texts with none are to be tagged with is neither English nor that
    /// one: it would add a third, whose texts are read only (W92, LG2,
    /// decided on 14 December 2026, #1219).
    LanguageThird,
    /// AF-EDIT-130: the element is no `AssuranceCasePackage` at the top of
    /// the file, whose name is the case's, or is a pattern's, whose name is
    /// set as a topic of its description (W93, W77; #1235).
    NotTheCase,
    /// AF-EDIT-131: the case's name cannot be empty (W93, #1235).
    CaseNameEmpty,
    /// AF-EDIT-134: the node's statement holds no text in the language
    /// named, so there is none to move to another language or remove
    /// (#1307).
    TextNotHeld,
    /// AF-EDIT-135: the node's statement holds a text in the language the
    /// text is to be moved to, and the move was not asked to swap the two
    /// or replace it: nothing is replaced unasked (#1307).
    LanguageHeld,
    /// AF-EDIT-136: the node holds no further description at the place
    /// named: 1 is the second description, and the first, the statement,
    /// is set as the statement is (W98, W99; #1364).
    NoFurtherDescription,
    /// AF-EDIT-137: the node has no description, so a description added
    /// would be its first, its statement, which is set as the statement is
    /// (W17, W97; #1364).
    NoStatement,
    /// AF-EDIT-138: the node's statement would be left with no text while
    /// further descriptions follow it: its description removed, the next
    /// would become the statement the diagram draws, so the change is
    /// refused (W17, W94; review of #1376).
    DescriptionsFollow,
    /// AF-EDIT-139: the element is no module, contract module or case
    /// whose description is set (W102, #1358): an interface, a pattern's
    /// copy or what it holds, an element of a pattern file, whose root's
    /// description is the pattern's (W77), or no package.
    NotDescribable,
    /// AF-EDIT-140: the module a node is moved into has a node with the
    /// identifier of one that moves: "each argument module has its own
    /// namespace for identifiers" (GSN v3 §1:4.2.2; W105, #1359).
    ModuleIdentifierTaken,
    /// AF-EDIT-141: the node, or one that would move with it, is public:
    /// its module's interface cites it (R26), and would then publish an
    /// element of another module (W105, #1359).
    MovePublic,
    /// AF-EDIT-142: an away element would cite an element of its own
    /// module (R22): one of the module a node is moved into cites a node
    /// that moves, or one that moves cites an element of that module
    /// (W105, #1359).
    AwayOwnModule,
    /// AF-EDIT-143: a module or contract reference names a module whose
    /// referenced goals the move would change (its top goals, with no
    /// interface): the reference would then stand for other goals, which
    /// the evidence trace and the review packets follow (V16; W105, #1359).
    ReferencedGoalsChange,
    /// AF-EDIT-144: the module named is neither the element's own nor one
    /// around it, so it is not made public or private there (W107; GSN v3
    /// §1:4.6.5).
    NotAround,
}

impl Refusal {
    /// The stable code the frontend words.
    pub fn code(self) -> &'static str {
        match self {
            Refusal::Leaf => "AF-EDIT-001",
            Refusal::KindUnknown => "AF-EDIT-002",
            Refusal::NotUnderStrategy => "AF-EDIT-003",
            Refusal::NoOneInference => "AF-EDIT-004",
            Refusal::NoPackage => "AF-EDIT-005",
            Refusal::TopLevelGoalOnly => "AF-EDIT-006",
            Refusal::NotANode => "AF-EDIT-011",
            Refusal::Entangled => "AF-EDIT-015",
            Refusal::SeveralParents => "AF-EDIT-016",
            Refusal::JoinNotMoved => "AF-EDIT-017",
            Refusal::UnderItself => "AF-EDIT-018",
            Refusal::AlreadyThere => "AF-EDIT-019",
            Refusal::OtherPackage => "AF-EDIT-020",
            Refusal::NotAGoal => "AF-EDIT-021",
            Refusal::GoalSupported => "AF-EDIT-022",
            Refusal::NothingToRepair => "AF-EDIT-023",
            Refusal::StrategyAlone => "AF-EDIT-024",
            Refusal::WouldSupportUndeveloped => "AF-EDIT-025",
            Refusal::NotAChallenger => "AF-EDIT-026",
            Refusal::NotTheFirstLine => "AF-EDIT-027",
            Refusal::ChallengeStays => "AF-EDIT-028",
            Refusal::NotAnAcpPlace => "AF-EDIT-029",
            Refusal::AcpNeedsSacm24 => "AF-EDIT-030",
            Refusal::NotAnAcp => "AF-EDIT-031",
            Refusal::AlreadyAnAcp => "AF-EDIT-033",
            Refusal::AcpOfItself => "AF-EDIT-034",
            Refusal::NotATopGoal => "AF-EDIT-035",
            Refusal::StrategyLine => "AF-EDIT-036",
            Refusal::KindFromLine => "AF-EDIT-037",
            Refusal::LineChallenged => "AF-EDIT-038",
            Refusal::NotARemovableLine => "AF-EDIT-039",
            Refusal::NothingToRenumber => "AF-EDIT-040",
            Refusal::StrategyNotAtOneGoal => "AF-EDIT-041",
            Refusal::NotOnlyGoalsBelow => "AF-EDIT-042",
            Refusal::AlreadyReasoning => "AF-EDIT-043",
            Refusal::NotAPlainInferenceAbove => "AF-EDIT-044",
            Refusal::NotATerm => "AF-EDIT-046",
            Refusal::AlreadyTermContext => "AF-EDIT-047",
            Refusal::NotConnectable => "AF-EDIT-048",
            Refusal::JoinUnsaid => "AF-EDIT-049",
            Refusal::ConstraintNeedsMark => "AF-EDIT-050",
            Refusal::PatternOfInstance => "AF-EDIT-051",
            Refusal::InstanceOfPattern => "AF-EDIT-052",
            Refusal::NotABallPlace => "AF-EDIT-053",
            Refusal::BallOnSeveralParents => "AF-EDIT-054",
            Refusal::BallHasOneParent => "AF-EDIT-055",
            Refusal::BallNeedsMark => "AF-EDIT-056",
            Refusal::NoSolidBall => "AF-EDIT-057",
            Refusal::ModuleNameEmpty => "AF-EDIT-058",
            Refusal::ModuleNameTaken => "AF-EDIT-059",
            Refusal::NotAModule => "AF-EDIT-060",
            Refusal::ModuleNotEmpty => "AF-EDIT-061",
            Refusal::ModuleReferredTo => "AF-EDIT-062",
            Refusal::ModuleIsTheFile => "AF-EDIT-063",
            Refusal::AwayNotElsewhere => "AF-EDIT-064",
            Refusal::AwayNotOfKind => "AF-EDIT-065",
            Refusal::UnderAway => "AF-EDIT-066",
            Refusal::AwayRepeats => "AF-EDIT-067",
            Refusal::CitedByAway => "AF-EDIT-068",
            Refusal::PatternOnly => "AF-EDIT-069",
            Refusal::NotPublishable => "AF-EDIT-070",
            Refusal::SeveralInterfaces => "AF-EDIT-071",
            Refusal::PublicCitedByAway => "AF-EDIT-072",
            Refusal::AwayNotPublished => "AF-EDIT-073",
            Refusal::UnderReference => "AF-EDIT-074",
            Refusal::ReferenceIdentifier => "AF-EDIT-075",
            Refusal::ReferenceNotElsewhere => "AF-EDIT-076",
            Refusal::ContractGoalSupported => "AF-EDIT-077",
            Refusal::NotAContractGoal => "AF-EDIT-078",
            Refusal::InContractModule => "AF-EDIT-079",
            Refusal::ContractOwnElement => "AF-EDIT-080",
            Refusal::ReferenceInContract => "AF-EDIT-081",
            Refusal::DecoratorInContract => "AF-EDIT-082",
            Refusal::ParticipantWithoutInterface => "AF-EDIT-083",
            Refusal::TooFewParticipants => "AF-EDIT-084",
            Refusal::NotAParticipant => "AF-EDIT-085",
            Refusal::HoldsModules => "AF-EDIT-086",
            Refusal::HoldsArgument => "AF-EDIT-087",
            Refusal::NamedByMetadata => "AF-EDIT-089",
            Refusal::DescriptionPatternOnly => "AF-EDIT-090",
            Refusal::ParameterPatternOnly => "AF-EDIT-091",
            Refusal::NotAToken => "AF-EDIT-092",
            Refusal::TokenTaken => "AF-EDIT-093",
            Refusal::NotAPattern => "AF-EDIT-094",
            Refusal::PatternUnnamed => "AF-EDIT-095",
            Refusal::PatternCopyDiffers => "AF-EDIT-096",
            Refusal::PatternGoalSupported => "AF-EDIT-097",
            Refusal::PatternTopNotOneGoal => "AF-EDIT-098",
            Refusal::PatternNotBuilt => "AF-EDIT-100",
            Refusal::PatternLine => "AF-EDIT-145",
            Refusal::PatternLines => "AF-EDIT-146",
            Refusal::PatternAnswers => "AF-EDIT-101",
            Refusal::PatternChoiceCount => "AF-EDIT-115",
            Refusal::PatternInPattern => "AF-EDIT-102",
            Refusal::InPatternPackage => "AF-EDIT-103",
            Refusal::NoCaseForPattern => "AF-EDIT-104",
            Refusal::PatternGoalInstance => "AF-EDIT-105",
            Refusal::PatternInUse => "AF-EDIT-106",
            Refusal::NotAPatternPackage => "AF-EDIT-107",
            Refusal::PatternHoldsUnread => "AF-EDIT-108",
            Refusal::PatternSourceUnknown => "AF-EDIT-109",
            Refusal::IdentifierEmpty => "AF-EDIT-012",
            Refusal::IdentifierTaken => "AF-EDIT-013",
            Refusal::TextIsExpression => "AF-EDIT-014",
            Refusal::ChoiceTooFew => "AF-EDIT-110",
            Refusal::ChoiceOverNonGoal => "AF-EDIT-111",
            Refusal::ChoiceWithStrategy => "AF-EDIT-112",
            Refusal::AtChoice => "AF-EDIT-114",
            Refusal::Defeated => "AF-EDIT-116",
            Refusal::NotDefeatable => "AF-EDIT-117",
            Refusal::NotChallenged => "AF-EDIT-118",
            Refusal::DefeatUnrecorded => "AF-EDIT-119",
            Refusal::PremiseLineChallenged => "AF-EDIT-120",
            Refusal::DeclarationCited => "AF-EDIT-121",
            Refusal::ConfidenceOfItself => "AF-EDIT-122",
            Refusal::InstantiateNothing => "AF-EDIT-123",
            Refusal::InstantiateNoGoal => "AF-EDIT-124",
            Refusal::InstantiateBranchShared => "AF-EDIT-125",
            Refusal::LanguageTagMalformed => "AF-EDIT-128",
            Refusal::LanguageThird => "AF-EDIT-129",
            Refusal::NotTheCase => "AF-EDIT-130",
            Refusal::CaseNameEmpty => "AF-EDIT-131",
            Refusal::TextNotHeld => "AF-EDIT-134",
            Refusal::LanguageHeld => "AF-EDIT-135",
            Refusal::NoFurtherDescription => "AF-EDIT-136",
            Refusal::NoStatement => "AF-EDIT-137",
            Refusal::DescriptionsFollow => "AF-EDIT-138",
            Refusal::NotDescribable => "AF-EDIT-139",
            Refusal::ModuleIdentifierTaken => "AF-EDIT-140",
            Refusal::MovePublic => "AF-EDIT-141",
            Refusal::AwayOwnModule => "AF-EDIT-142",
            Refusal::ReferencedGoalsChange => "AF-EDIT-143",
            Refusal::NotAround => "AF-EDIT-144",
        }
    }
}

/// One kind the menu lists.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Choice {
    pub kind: ElementKind,
    /// Why it cannot be added, or `None` when it can.
    pub refusal: Option<Refusal>,
    /// Adding it also clears the undeveloped decorator of the parent, a Goal
    /// or a Strategy (W11).
    pub develops: bool,
    /// The relationship that gains it as a premise and keeps its
    /// description, written for the premises it had (W3, W25, #944): said,
    /// as a move's `described`. Empty when refused.
    pub described: Vec<String>,
    /// With [`Refusal::Entangled`], the line it is refused for, as a
    /// move's (#940).
    pub held: Option<HeldLine>,
}

/// What an add made.
#[derive(Clone, Debug)]
pub struct Added {
    /// The SACM id of the element of the kind chosen.
    pub element: String,
    /// What libSACM changed: the ids created and changed.
    pub mutation: BatchMutation,
}

/// Why an add did not happen. The document is unchanged.
#[derive(Debug)]
pub enum AddError {
    /// The kind cannot be added there; [`choices`] says the same.
    Refused(Refusal),
    /// libSACM refused an operation: a text given holds a character a file
    /// cannot hold (`EditError::UnrepresentableCharacter`), which the user
    /// typed; any other refusal is a bug in these rules.
    Edit(BatchError),
}

impl From<BatchError> for AddError {
    fn from(error: BatchError) -> Self {
        AddError::Edit(error)
    }
}

impl fmt::Display for AddError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AddError::Refused(refusal) => write!(f, "{}", refusal.code()),
            AddError::Edit(error) => write!(f, "{error}"),
        }
    }
}

impl std::error::Error for AddError {}

/// The tagged value that holds the GSN identifier (T1, W10).
pub(crate) const GSN_IDENTIFIER_KEY: &str = "assuranceForge.gsn.identifier";

pub use af_terms::text::DEFAULT_LANGUAGE;

/// A text of a node that can be changed.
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
pub enum TextField {
    /// The GSN identifier (T1).
    Identifier,
    /// The name (T2).
    Name,
    /// The statement (T3).
    Statement,
    /// The label of the solid ball on the line into the node: an
    /// implementation constraint of its element (R18, W56).
    MultiplicityLabel,
    /// Its participant text in a pattern (GSN v3 §1:3.4.6): the tagged
    /// value `assuranceForge.pattern.participant` of its element (R33,
    /// W78). Set only in a pattern file (AF-EDIT-090).
    Participant,
}

/// What a change of text made.
#[derive(Clone, Debug)]
pub enum TextSet {
    /// The document changed.
    Changed(BatchMutation),
    /// The text was already that: the document is as it was.
    Unchanged,
}

/// W62 (MX4): [`Refusal::AwayRepeats`] when `view` draws the node `id`
/// as an away element, whose identifier, name and statement, and further
/// descriptions, are the cited element's, read at every revision and
/// changed there; `None` otherwise. What [`set_text`] refuses a text for,
/// and the statement's and further descriptions' commands too, asked of a
/// view with the linked files read where the commands are made on one
/// without them, as an agent's proposal is (#1366).
#[must_use]
pub fn away_text_refused(view: &View, id: &str) -> Option<Refusal> {
    view.nodes
        .iter()
        .any(|node| node.id == id && node.away.is_some())
        .then_some(Refusal::AwayRepeats)
}

/// W109: whether `view` draws a line for the relationship `id`, whose
/// description [`set_text`] writes as its [`TextField::Statement`].
#[must_use]
pub fn draws_line(view: &View, id: &str) -> bool {
    view.edges.iter().any(|edge| edge.relationship == id)
}

/// Sets the identifier, name or statement of the node `id` to `text`, or the
/// description of the relationship `id` a line is drawn for (W109), where
/// `view` is the view of `document` as it is, made for `language`. The text
/// then reads back as `text` by T1 to T3, but for an emptied statement, which
/// reads back as T3 gives it from what the file still holds.
///
/// # Errors
///
/// [`AddError::Refused`] when `id` is no node of the view, and no line's
/// relationship whose description is set, the identifier is empty or another element's, or the text is an expression's value; and
/// [`Refusal::DescriptionsFollow`] when the statement's last text would be
/// cleared while further descriptions follow it (#1364).
pub fn set_text(
    document: &mut Document,
    view: &View,
    id: &str,
    field: TextField,
    text: &str,
    language: &str,
) -> Result<TextSet, AddError> {
    // A node, or a confidence Claim an ACP shows (R17).
    if !view
        .nodes
        .iter()
        .chain(&view.descriptions)
        .any(|node| node.id == id)
        // W109: a line's relationship, whose one text here is its description.
        && !(field == TextField::Statement && draws_line(view, id))
    {
        return Err(AddError::Refused(Refusal::NotANode));
    }
    // A ball's label on the line into a choice is the choice's ball's (W56,
    // W91): set as any ball's label is (G5-Q1).
    if field == TextField::MultiplicityLabel {
        return multiplicity::set_label(document, view, id, text, language);
    }
    // W84: a choice's one text is its label, the statement, with the bound
    // it says; the diamond draws no identifier or name (Table 1:3-1).
    if view
        .nodes
        .iter()
        .any(|node| node.id == id && node.kind == NodeKind::Choice)
    {
        if field != TextField::Statement {
            return Err(AddError::Refused(Refusal::AtChoice));
        }
        return choice::set_label(document, id, text, language);
    }
    // W78: the pattern's own text about the element, not one an away
    // element repeats.
    if field == TextField::Participant {
        return pattern_text::set_participant(document, view, id, text, language);
    }
    // W62 (MX4): an away element's texts are the cited element's, read at
    // every revision; they are changed there.
    if let Some(refusal) = away_text_refused(view, id) {
        return Err(AddError::Refused(refusal));
    }
    // W69 (Table 1:4-1): a reference's identifier is its module's; its own
    // name and statement, its module description (§2:5.2.6), are its own.
    if field == TextField::Identifier
        && view
            .nodes
            .iter()
            .any(|node| node.id == id && node.reference.is_some())
    {
        return Err(AddError::Refused(Refusal::ReferenceIdentifier));
    }
    let element = document
        .get(id)
        .ok_or(AddError::Refused(Refusal::NotANode))?;
    let operation: Option<edit::Operation> = match field {
        TextField::Identifier => identifier_operation(document, view, element, text)?,
        TextField::Name => name_operation(element, text, Some(language))?,
        TextField::Statement => {
            // W109: nothing draws a line's, so its place is kept.
            let emptied = if draws_line(view, id) {
                Emptied::KeptEmpty
            } else {
                Emptied::Refused
            };
            statement_operation(document, element, text, language, emptied)?
        }
        TextField::MultiplicityLabel | TextField::Participant => unreachable!("set above"),
    };
    let Some(operation) = operation else {
        return Ok(TextSet::Unchanged);
    };
    // A cleared statement drops its value, or its description (#1307): one
    // named by metadata or by a part is refused, not dropped (#802).
    named::unfreed(document, [&operation]).map_err(AddError::Refused)?;
    let mutation = edit::batch(document, |tx| -> Result<(), BatchError> {
        tx.apply(operation)?;
        Ok(())
    })
    .map_err(AddError::Edit)?;
    if mutation.created_ids().is_empty()
        && mutation.changed_ids().is_empty()
        && mutation.deleted_ids().is_empty()
    {
        return Ok(TextSet::Unchanged);
    }
    Ok(TextSet::Changed(mutation))
}

/// The values a text of the element `id` is held in, in the order the file
/// holds them, each with its `lang` (LG2, LG5 of the languages plan): what
/// the page shows a field per language from. The name is one value; the
/// statement is the first description's; a ball's label the constraint
/// R18 draws; a participant text its tag's. An identifier is in no
/// language: none. Empty where the element holds none.
pub fn text_values(document: &Document, id: &str, field: TextField) -> Vec<LangString> {
    let Some(element) = document.get(id) else {
        return Vec::new();
    };
    let values = |holder: Option<SacmElement<'_>>| {
        holder
            .and_then(|holder| holder.content())
            .map(|content| content.values().to_vec())
            .unwrap_or_default()
    };
    match field {
        TextField::Identifier => Vec::new(),
        TextField::Name => element.name().cloned().into_iter().collect(),
        TextField::Statement => values(element.descriptions().next()),
        TextField::MultiplicityLabel => values(multiplicity::current_label(element)),
        TextField::Participant => values(crate::view::tagged(
            element,
            crate::pattern::PATTERN_PARTICIPANT_KEY,
        )),
    }
}

/// W15: the identifier's tagged value is set, or made when there is none.
/// It is set without the space around it, which no identifier has meaning in
/// and which would let two read alike.
fn identifier_operation(
    document: &Document,
    view: &View,
    element: SacmElement<'_>,
    text: &str,
) -> Result<Option<edit::Operation>, AddError> {
    let id = element.id().as_str();
    identifier_operation_with(element, text, |text| {
        identifier_taken(document, view, id, text)
    })
}

/// Whether the identifier `text` is taken by something other than `id` in
/// the module that holds `id`, as W10 counts them: a drawn node's
/// identifier, and every element's tagged identifier and SACM id, drawn or
/// not, of that module. "Each argument module has its own namespace for
/// identifiers" (GSN v3 §1:4.2.2; modular plan MX22): another module's are
/// not counted. A module or contract reference's identifier is its
/// module's (W69), and an away element's is that of the element it cites,
/// of the cited module's namespace (MX4), which AF-GSN-009 does not count:
/// neither takes one here.
fn identifier_taken(document: &Document, view: &View, id: &str, text: &str) -> bool {
    let module = module_of(document, id);
    view.nodes.iter().any(|node| {
        node.id != id
            && node.reference.is_none()
            && node.away.is_none()
            && node.identifier == text
            && node.module.as_deref() == module.as_deref()
    }) || document.elements().any(|other| {
        other.id().as_str() != id
            && af_terms::scope::pattern_package_of(document, other).is_none()
            && (other.id().as_str() == text
                || crate::view::tagged_value(other, GSN_IDENTIFIER_KEY) == Some(text))
            && crate::view::package_of(other).map(|held| held.id().as_str().to_owned()) == module
    })
}

/// The SACM id of the module that holds the element `id`, as
/// [`crate::view::Node::module`] gives it (MX22).
fn module_of(document: &Document, id: &str) -> Option<String> {
    document
        .get(id)
        .and_then(crate::view::package_of)
        .map(|module| module.id().as_str().to_owned())
}

/// [`identifier_operation`], with `taken` saying whether an identifier,
/// trimmed, is taken by something other than `element`.
fn identifier_operation_with(
    element: SacmElement<'_>,
    text: &str,
    taken: impl FnOnce(&str) -> bool,
) -> Result<Option<edit::Operation>, AddError> {
    let text = text.trim();
    if text.is_empty() {
        return Err(AddError::Refused(Refusal::IdentifierEmpty));
    }
    if taken(text) {
        return Err(AddError::Refused(Refusal::IdentifierTaken));
    }
    let Some(tag) = crate::view::tagged(element, GSN_IDENTIFIER_KEY) else {
        return Ok(Some(
            CreateTaggedValue::new(
                element.id().clone(),
                LangString::new(GSN_IDENTIFIER_KEY),
                LangString::new(text),
            )
            .into(),
        ));
    };
    // T1 reads the first value: it is the one replaced, and the others stay.
    let mut values = tag
        .content()
        .map(|content| content.values().to_vec())
        .unwrap_or_default();
    match values.first_mut() {
        Some(first) if first.is_expression_lang_string() => {
            return Err(AddError::Refused(Refusal::TextIsExpression));
        }
        Some(first) => first.set_content(Some(text.to_owned())),
        None => values.push(LangString::new(text)),
    }
    Ok(Some(
        SetContent::new(
            tag.id().clone(),
            values.into_iter().collect::<MultiLangString>(),
        )
        .into(),
    ))
}

/// W16 as LG6 changes it: the name's content is set; with a `language`
/// chosen the name takes it, with none it keeps its own
/// ([`af_terms::text::renamed`]).
fn name_operation(
    element: SacmElement<'_>,
    text: &str,
    language: Option<&str>,
) -> Result<Option<edit::Operation>, AddError> {
    let name = element.name().cloned().unwrap_or_default();
    if name.is_expression_lang_string() {
        return Err(AddError::Refused(Refusal::TextIsExpression));
    }
    Ok(af_terms::text::renamed(&name, text, language)
        .map(|name| SetName::new(element.id().clone(), name).into()))
}

/// What an emptied first description becomes while further descriptions
/// follow it, the next of which its removal would put in its place (#1364).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Emptied {
    /// A node's statement (W17, W94, W84): refused, AF-EDIT-138.
    Refused,
    /// A pattern's intent (W77) or a line's description (W109): the
    /// description kept, with an empty value in the language, so the next
    /// is not read as it.
    KeptEmpty,
}

/// W17 as LG1 changes it: the value in `language` is set, in the first
/// description, or added beside the others; with no description, one is
/// made, its value tagged `language`. Its last value cleared while further
/// descriptions follow is what `emptied` says.
fn statement_operation(
    document: &Document,
    element: SacmElement<'_>,
    text: &str,
    language: &str,
    emptied: Emptied,
) -> Result<Option<edit::Operation>, AddError> {
    let Some(description) = element.descriptions().next() else {
        if text.is_empty() {
            return Ok(None);
        }
        return Ok(Some(
            CreateDescription::new(
                element.id().clone(),
                LangString::new(text).with_lang(language),
            )
            .into(),
        ));
    };
    let before = description
        .content()
        .map(|content| content.values().to_vec())
        .unwrap_or_default();
    let values = match af_terms::text::written(document, &before, text, language) {
        af_terms::text::Written::Values(values) => values,
        af_terms::text::Written::Unchanged => return Ok(None),
        af_terms::text::Written::Expression => {
            return Err(AddError::Refused(Refusal::TextIsExpression));
        }
    };
    if emptied == Emptied::KeptEmpty && values.is_empty() && element.descriptions().nth(1).is_some()
    {
        let kept = vec![LangString::new("").with_lang(language)];
        return Ok(Some(description_written(description, &before, kept, None)));
    }
    statement_written(element, description, &before, values, None).map(Some)
}

/// [`description_written`] for a node's first description, its statement:
/// [`Refusal::DescriptionsFollow`] where it would be removed while further
/// descriptions follow, which would make the next one the statement (#1364).
pub(crate) fn statement_written(
    element: SacmElement<'_>,
    description: SacmElement<'_>,
    before: &[LangString],
    values: Vec<LangString>,
    dropped: Option<usize>,
) -> Result<edit::Operation, AddError> {
    if values.is_empty() && element.descriptions().nth(1).is_some() {
        return Err(AddError::Refused(Refusal::DescriptionsFollow));
    }
    Ok(description_written(description, before, values, dropped))
}

/// The description `description` holding `values`: set to them, or, where
/// none is left, deleted, as a node with no statement has none (#1307: a
/// text cleared or removed leaves no empty value, nor an empty description).
///
/// Where a value is dropped and a value at or after it carries an
/// `xmi:id`, which `SetContent` keeps by position, the dropped one is kept
/// in its place with no text instead, so no id moves onto another
/// language's text (W46's rule for a location). `dropped` is its place in
/// `before`, which a text that takes another's place needs said (#1757);
/// with `None`, `values` is `before` with one value at most changed or
/// gone, and its place is where the two first differ.
pub(crate) fn description_written(
    description: SacmElement<'_>,
    before: &[LangString],
    values: Vec<LangString>,
    dropped: Option<usize>,
) -> edit::Operation {
    if values.is_empty() {
        return DeleteElement::new(description.id().clone()).into();
    }
    let values = ids_kept(description.content_value_ids(), before, values, dropped);
    SetContent::new(
        description.id().clone(),
        values.into_iter().collect::<MultiLangString>(),
    )
    .into()
}

/// `after`, which is `before` with the value at `dropped` gone (and, for a
/// move that replaces, one other changed), with the dropped value kept in its
/// place emptied where an id at or after it would otherwise move; else
/// `after`.
fn ids_kept(
    ids: &[Option<ElementId>],
    before: &[LangString],
    after: Vec<LangString>,
    dropped: Option<usize>,
) -> Vec<LangString> {
    if after.len() + 1 != before.len() {
        return after;
    }
    let dropped = dropped.unwrap_or_else(|| {
        before
            .iter()
            .zip(&after)
            .take_while(|(was, now)| was == now)
            .count()
    });
    if !ids.iter().skip(dropped).any(Option::is_some) {
        return after;
    }
    let mut kept = after;
    let mut emptied = before[dropped].clone();
    emptied.set_content(Some(String::new()));
    kept.insert(dropped, emptied);
    kept
}

/// The six kinds, in [`ElementKind::ALL`] order, for `target` in `view` of
/// `document`.
pub fn choices(document: &Document, view: &View, target: Target<'_>) -> Vec<Choice> {
    choices_in(document, view, target, None)
}

/// [`choices`], with the canvas of the package `home` shown, as [`add_in`]
/// adds there: none in a contract module (AF-EDIT-080, W74).
pub fn choices_in(
    document: &Document,
    view: &View,
    target: Target<'_>,
    home: Option<&str>,
) -> Vec<Choice> {
    ElementKind::ALL
        .iter()
        .map(|&kind| {
            let (plan, held) = held_by(|| plan(document, view, target, kind, home));
            Choice {
                kind,
                refusal: plan.as_ref().err().copied(),
                held,
                develops: plan.as_ref().is_ok_and(|plan| plan.develops),
                described: plan
                    .map(|plan| plan.described(document))
                    .unwrap_or_default(),
            }
        })
        .collect()
}

/// Adds an element of `kind` at `target`, where `view` is the view of
/// `document` as it is.
///
/// # Errors
///
/// [`AddError::Refused`] when [`choices`] greys the kind out there.
pub fn add(
    document: &mut Document,
    view: &View,
    target: Target<'_>,
    kind: ElementKind,
) -> Result<Added, AddError> {
    add_in(document, view, target, kind, None)
}

/// [`add`], with a top-level Goal going into the argument package `home`
/// when it is one: the package whose diagram is shown (W9).
///
/// # Errors
///
/// As [`add`].
pub fn add_in(
    document: &mut Document,
    view: &View,
    target: Target<'_>,
    kind: ElementKind,
    home: Option<&str>,
) -> Result<Added, AddError> {
    let plan = plan(document, view, target, kind, home).map_err(AddError::Refused)?;
    // W11.
    let developed = plan.developed(document);
    let mut numbers = Identifiers::of(document, view);
    let mut made: Option<String> = None;
    let mutation = edit::batch(document, |tx| -> Result<(), BatchError> {
        let package = plan.package.clone();
        // W11, also where the Goal takes a held place.
        for step in developed {
            tx.apply(step)?;
        }
        // W3: the place a Strategy holds for its first Goal becomes that Goal.
        if let Parent::Strategy {
            placeholder: Some((claim, tag)),
            ..
        } = &plan.parent
        {
            tx.apply(DeleteElement::new(tag.clone()))?;
            tx.apply(CreateTaggedValue::new(
                claim.clone(),
                LangString::new(GSN_IDENTIFIER_KEY),
                LangString::new(numbers.next(ElementKind::Goal)),
            ))?;
            made = Some(claim.as_str().to_owned());
            return Ok(());
        }
        let element = new_node(tx, &package, kind, numbers.next(kind))?;
        match (&plan.parent, kind) {
            // W8.
            (Parent::Canvas, _) => {}
            // W2: a Strategy, and the place its first Goal will take.
            (Parent::Goal(goal), ElementKind::Strategy) => {
                let premise = placeholder(tx, &package)?;
                tx.apply(
                    CreateAssertedInference::new(
                        package.clone(),
                        LangString::default(),
                        [premise],
                        goal.clone(),
                    )
                    .with_reasoning(element.clone()),
                )?;
            }
            // W1.
            (Parent::Goal(goal), ElementKind::Goal) => {
                tx.apply(CreateAssertedInference::new(
                    package.clone(),
                    LangString::default(),
                    [element.clone()],
                    goal.clone(),
                ))?;
            }
            // W4.
            (Parent::Goal(goal), ElementKind::Solution) => {
                tx.apply(CreateAssertedEvidence::new(
                    package.clone(),
                    LangString::default(),
                    [element.clone()],
                    goal.clone(),
                ))?;
            }
            // W3.
            (
                Parent::Strategy {
                    inference: Some(inference),
                    ..
                },
                ElementKind::Goal,
            ) => {
                tx.apply(AddReference::new(
                    inference.clone(),
                    ReferenceEnd::Source,
                    element.clone(),
                ))?;
            }
            // W5 to W7.
            (Parent::Goal(node) | Parent::Strategy { node, .. }, _) => {
                tx.apply(CreateAssertedContext::new(
                    package.clone(),
                    LangString::default(),
                    [element.clone()],
                    node.clone(),
                ))?;
            }
        }
        made = Some(element.as_str().to_owned());
        Ok(())
    })
    .map_err(AddError::Edit)?;
    Ok(Added {
        element: made.unwrap_or_default(),
        mutation,
    })
}

/// A new node of `kind` in `package`, as an add makes one: the SACM element
/// its kind is written as, the declaration that tells an Assumption and a
/// Justification from a Goal (R4, R5), and `identifier` (W10).
pub(crate) fn new_node(
    tx: &mut edit::Batch<'_>,
    package: &ElementId,
    kind: ElementKind,
    identifier: String,
) -> Result<ElementId, BatchError> {
    let created = match kind {
        ElementKind::Strategy => tx.apply(CreateArgumentReasoning::new(
            package.clone(),
            LangString::default(),
        ))?,
        ElementKind::Solution | ElementKind::Context => tx.apply(CreateArtifactReference::new(
            package.clone(),
            LangString::default(),
        ))?,
        ElementKind::Goal | ElementKind::Assumption | ElementKind::Justification => {
            tx.apply(CreateClaim::new(package.clone(), LangString::default()))?
        }
    };
    let id = created.created_ids()[0].clone();
    let declaration = match kind {
        ElementKind::Assumption => Some(AssertionDeclaration::Assumed),
        ElementKind::Justification => Some(AssertionDeclaration::Axiomatic),
        _ => None,
    };
    if let Some(declaration) = declaration {
        tx.apply(SetAssertionDeclaration::new(id.clone(), declaration))?;
    }
    tx.apply(CreateTaggedValue::new(
        id.clone(),
        LangString::new(GSN_IDENTIFIER_KEY),
        LangString::new(identifier),
    ))?;
    Ok(id)
}

/// W2: the Claim that holds a Strategy's place for its first Goal, which R16
/// does not draw. It has no identifier: it takes one when it becomes the
/// Goal (W3).
pub(crate) fn placeholder(
    tx: &mut edit::Batch<'_>,
    package: &ElementId,
) -> Result<ElementId, BatchError> {
    let created = tx.apply(CreateClaim::new(package.clone(), LangString::default()))?;
    let id = created.created_ids()[0].clone();
    tx.apply(CreateTaggedValue::new(
        id.clone(),
        LangString::new(PLACEHOLDER_KEY),
        LangString::new(PLACEHOLDER_VALUE),
    ))?;
    Ok(id)
}

/// What a node is to an add.
#[derive(Clone, Debug)]
enum Parent {
    Canvas,
    Goal(ElementId),
    /// A Strategy, and for a sub-goal the one live inference it is the
    /// reasoning of (W3), and the placeholder that inference holds for its
    /// first Goal, with the placeholder's tag, when it has no Goal yet.
    Strategy {
        node: ElementId,
        inference: Option<ElementId>,
        placeholder: Option<(ElementId, ElementId)>,
    },
}

/// An add that may be made.
#[derive(Clone, Debug)]
struct Plan {
    parent: Parent,
    /// The package the new elements go into (W9).
    package: ElementId,
    develops: bool,
}

impl Plan {
    /// W3: a Goal added under a Strategy, or a choice (W83), is one more
    /// premise of its inference, which keeps its description (W25), written
    /// for the premises it had: that inference, when it holds one (#944).
    /// The first Goal takes the place held for it, adding no premise; a
    /// context, an assumption or a justification joins no inference.
    fn described(&self, document: &Document) -> Vec<String> {
        match &self.parent {
            Parent::Strategy {
                inference: Some(inference),
                placeholder: None,
                ..
            } => described(document, [inference]),
            _ => Vec::new(),
        }
    }

    /// W11: what clears the undeveloped mark of the parent, where the add
    /// supports it.
    fn developed(&self, document: &Document) -> Vec<edit::Operation> {
        match &self.parent {
            Parent::Goal(node) | Parent::Strategy { node, .. } if self.develops => {
                repair::developing(document, node)
            }
            _ => Vec::new(),
        }
    }
}

/// The rules of "What may be added where" in the plan, and W9.
fn plan(
    document: &Document,
    view: &View,
    target: Target<'_>,
    kind: ElementKind,
    home: Option<&str>,
) -> Result<Plan, Refusal> {
    let Target::Node(id) = target else {
        if kind != ElementKind::Goal {
            return Err(Refusal::TopLevelGoalOnly);
        }
        // W9: the package whose diagram is shown, or else the first
        // ArgumentPackage in document order. A contract module shown takes
        // no Goal of its own (CA4), rather than another module taking it:
        // its top away goal is added from its canvas (W72).
        let shown = home.and_then(|home| document.get(home));
        if shown.is_some_and(|element| element.kind() == SacmKind::ArgumentPackageBinding) {
            return Err(Refusal::ContractOwnElement);
        }
        // TP14: a pattern package, shown as the pattern's diagram, or any
        // package inside one, is read only.
        if shown
            .is_some_and(|element| af_terms::scope::pattern_package_of(document, element).is_some())
        {
            return Err(Refusal::InPatternPackage);
        }
        let shown = shown.filter(|element| element.kind() == SacmKind::ArgumentPackage);
        // MX21 (a): a module of modules holds no argument of its own; with
        // none shown, the first that holds no modules takes the goal.
        if shown.is_some_and(crate::view::holds_modules) {
            return Err(Refusal::HoldsModules);
        }
        let package = shown
            .or_else(|| {
                document.elements().find(|element| {
                    element.kind() == SacmKind::ArgumentPackage
                        && !crate::view::holds_modules(*element)
                        && af_terms::scope::pattern_package_of(document, *element).is_none()
                })
            })
            // The innermost of any nesting holds none, so one is found
            // whenever the file has an argument package.
            .ok_or(Refusal::NoPackage)?;
        return Ok(Plan {
            parent: Parent::Canvas,
            package: package.id().clone(),
            develops: false,
        });
    };
    let node = view
        .nodes
        .iter()
        .find(|node| node.id == id)
        .ok_or(Refusal::KindUnknown)?;
    // CA4 (W74): a contract module holds no element of its own, so none is
    // added under any of its nodes; its away elements are added by W72.
    if node.contract.is_some() {
        return Err(Refusal::ContractOwnElement);
    }
    // W61 (MX8): an away element is developed in the module it cites.
    if node.away.is_some() {
        return Err(Refusal::UnderAway);
    }
    let element = document.get(id).ok_or(Refusal::KindUnknown)?;
    let supports = matches!(
        kind,
        ElementKind::Goal | ElementKind::Strategy | ElementKind::Solution
    );
    let (parent, develops) = match node.kind {
        NodeKind::Neutral | NodeKind::Module | NodeKind::Contract => {
            return Err(Refusal::KindUnknown);
        }
        NodeKind::Solution | NodeKind::Context | NodeKind::Assumption | NodeKind::Justification => {
            return Err(Refusal::Leaf);
        }
        // W69 (Table 1:4-2): nothing goes under a module or contract
        // reference; its module's argument is developed there.
        NodeKind::ModuleReference | NodeKind::ContractReference => {
            return Err(Refusal::UnderReference);
        }
        // W70 (§1:4.3.2): a goal to be supported by contract is not
        // decomposed in its module.
        NodeKind::Goal if supports && node.supported_by_contract => {
            return Err(Refusal::ContractGoalSupported);
        }
        NodeKind::Goal if supports && node.undeveloped && node.defeated => {
            // DF8: developing it would write the declaration of a
            // defeated Goal, which says `defeated` until the defeat is
            // cleared.
            return Err(Refusal::Defeated);
        }
        NodeKind::Goal => (
            Parent::Goal(element.id().clone()),
            supports && node.undeveloped,
        ),
        // W83: a new Goal under a choice is one more alternative, a source
        // of the inference whose reasoning the choice is, as W3 adds one
        // under a Strategy. Nothing else goes under it.
        NodeKind::Choice => match kind {
            ElementKind::Goal => {
                let inference = one_inference(document, view, id).ok_or(Refusal::NoOneInference)?;
                // A choice whose last alternative was removed holds its
                // place as a Strategy's does (W20, R16): the first Goal
                // takes it, as under a Strategy.
                let placeholder = held_place(document, view, &inference);
                // W25, as under a Strategy (#937).
                if placeholder.is_none() {
                    changeable(document, &inference)?;
                }
                if let Some((_, tag)) = &placeholder {
                    named::unnamed(document, [tag])?;
                }
                (
                    Parent::Strategy {
                        node: element.id().clone(),
                        placeholder,
                        inference: Some(inference),
                    },
                    false,
                )
            }
            ElementKind::Strategy => return Err(Refusal::ChoiceWithStrategy),
            _ => return Err(Refusal::ChoiceOverNonGoal),
        },
        NodeKind::Strategy => match kind {
            // GSN: a Strategy is supported only by Goals.
            ElementKind::Strategy | ElementKind::Solution => {
                return Err(Refusal::NotUnderStrategy);
            }
            ElementKind::Goal => {
                let inference = one_inference(document, view, id).ok_or(Refusal::NoOneInference)?;
                let placeholder = held_place(document, view, &inference);
                // W25: a new premise would change what an ACP on the
                // inference, a challenge of it or its declaration is about,
                // "A and B support C" not being "A supports C" (#937). The
                // first Goal takes a held place, adding none.
                if placeholder.is_none() {
                    changeable(document, &inference)?;
                }
                // W3 deletes the held place's tag, which is not deleted
                // while XMI metadata names it (#799).
                if let Some((_, tag)) = &placeholder {
                    named::unnamed(document, [tag])?;
                }
                (
                    Parent::Strategy {
                        node: element.id().clone(),
                        placeholder,
                        inference: Some(inference),
                    },
                    // W11: a Goal develops an undeveloped Strategy.
                    repair::develops_strategy(document, id, node.undeveloped)?,
                )
            }
            ElementKind::Context | ElementKind::Assumption | ElementKind::Justification => (
                Parent::Strategy {
                    node: element.id().clone(),
                    inference: None,
                    placeholder: None,
                },
                false,
            ),
        },
    };
    let package = package_of(element)?;
    // MX21 (a): not into a package that holds modules too, as a file may.
    takes_nodes(document, &package)?;
    Ok(Plan {
        parent,
        package,
        develops,
    })
}

/// The one live inference whose reasoning is the Strategy `id` and that the
/// view draws through it (E1), or `None` when there is not exactly one.
pub(crate) fn one_inference(document: &Document, view: &View, id: &str) -> Option<ElementId> {
    let mut found = document.elements().filter(|element| {
        element.kind() == SacmKind::AssertedInference
            && element
                .reasoning()
                .is_some_and(|reasoning| reasoning.as_str() == id)
            && view.edges.iter().any(|edge| {
                edge.relationship == element.id().as_str()
                    && edge.kind == EdgeKind::SupportedBy
                    && edge.to == id
            })
    });
    let first = found.next()?;
    if found.next().is_some() {
        return None;
    }
    Some(first.id().clone())
}

/// The placeholder `inference` holds for a Strategy's first Goal (R16), and
/// its tag, when the view did not draw it for that reason.
pub(crate) fn held_place(
    document: &Document,
    view: &View,
    inference: &ElementId,
) -> Option<(ElementId, ElementId)> {
    let source = document.get(inference.as_str())?.sources().first()?.clone();
    let unplaced = view
        .unplaced
        .iter()
        .any(|item| item.id == source.as_str() && item.code == Code::Placeholder);
    if !unplaced {
        return None;
    }
    let claim = document.get(source.as_str())?;
    let tag = crate::view::tagged(claim, PLACEHOLDER_KEY)?.id().clone();
    Some((source, tag))
}

/// W25: nothing makes a claim about the relationship `id`: it is not
/// defeated, nothing refers to it (a challenge of it, a group) and it
/// refers to no meta-claim. A challenge of, or a claim about, "A and B
/// support C" is not one of "A supports C", nor of "A supports D".
fn unclaimed(document: &Document, id: &ElementId) -> Result<(), Refusal> {
    let element = document.get(id.as_str()).ok_or(Refusal::JoinNotMoved)?;
    // DF8: what is defeated is "A and B support C" as it stands; a source
    // added, taken out or given another target would carry the defeat to
    // a relationship nothing defeated. Said first, as the defeat is what
    // the user clears, even where something also refers to it.
    if element.assertion_declaration() == Some(AssertionDeclaration::Defeated) {
        return Err(Refusal::Defeated);
    }
    if !document.referrers(id.as_str()).is_empty()
        || !element.meta_claims().is_empty()
        || !element.hrefs(ReferenceEnd::MetaClaim).is_empty()
    {
        return Err(Refusal::Entangled);
    }
    Ok(())
}

/// W25: a source may be added to, or taken out of, the relationship `id`,
/// which stays, only when it then says of its sources only what it said of
/// them before: nothing makes a claim about it, and it declares nothing
/// but support ([`plain`]), as W37 and W18 ask (#929, #937). An `assumed`
/// declaration of "A and B support C" is not one of "A supports C", nor of
/// "A, B and D support C".
pub(crate) fn changeable(document: &Document, id: &ElementId) -> Result<(), Refusal> {
    unclaimed(document, id)?;
    let element = document.get(id.as_str()).ok_or(Refusal::JoinNotMoved)?;
    if !plain(element) {
        declaration::note(element, false);
        return Err(Refusal::Entangled);
    }
    Ok(())
}

/// W25, as W18 asks it (#929, #937): a source may be taken out of the
/// relationship `id`, which stays, only as [`changeable`] says; a challenge
/// of it refuses with its own code (AF-EDIT-120), as a removal's does, since
/// the line would then say less than what was challenged.
pub(crate) fn narrowable(document: &Document, id: &ElementId) -> Result<(), Refusal> {
    let element = document.get(id.as_str()).ok_or(Refusal::JoinNotMoved)?;
    if element.assertion_declaration() != Some(AssertionDeclaration::Defeated)
        && document.referrers(id.as_str()).iter().any(|referrer| {
            referrer.end() == ReferenceEnd::Target && referrer.holder().is_counter()
        })
    {
        return Err(Refusal::PremiseLineChallenged);
    }
    changeable(document, id)
}

/// W25: the relationship `id` may be given another target, the whole line
/// moving with its sources, only when nothing makes a claim about it and
/// it holds nothing but its name: a description of "A supports B" is not
/// carried to "A supports C" unseen, nor is what another tool wrote on it
/// (#1530), nor an element of another file it names, which no diagram
/// draws. Its declaration goes with it (W25).
pub(crate) fn retargetable(document: &Document, id: &ElementId) -> Result<(), Refusal> {
    unclaimed(document, id)?;
    let element = document.get(id.as_str()).ok_or(Refusal::JoinNotMoved)?;
    if element.children().next().is_some() || element.has_preserved_content() {
        declaration::note(element, true);
        return Err(Refusal::Entangled);
    }
    if joins_another_file(element) {
        return Err(Refusal::Entangled);
    }
    Ok(())
}

/// Whether an end of the relationship `element`, or its reasoning, is in
/// another file (an `href`): the diagram does not draw that part of the
/// line, so deleting the relationship would take it unseen (#1830).
pub(crate) fn joins_another_file(element: SacmElement<'_>) -> bool {
    [
        ReferenceEnd::Source,
        ReferenceEnd::Target,
        ReferenceEnd::Reasoning,
    ]
    .into_iter()
    .any(|end| !element.hrefs(end).is_empty())
}

/// Whether the view says it could not place `end`, an end of the
/// relationship `id`: a `reasoning` no line goes to is said so even when it
/// is also the target or a source, which a line does go to.
pub(crate) fn unlinked(view: &View, id: &str, end: &str) -> bool {
    view.findings.iter().any(|finding| {
        finding.code == crate::view::Code::EndNotPlaced
            && finding.element == id
            && finding.end.as_deref() == Some(end)
    })
}

/// What the lines `view` draws show of each relationship: an end of one in
/// this file that no line of it goes to would go unseen with it, as one in
/// another file would ([`joins_another_file`]).
pub(crate) struct DrawnEnds<'v> {
    /// Each relationship with a line, and each node, or relationship
    /// challenged, a line of it joins.
    joined: HashSet<(&'v str, &'v str)>,
    lines: HashSet<&'v str>,
    /// Each relationship and the end of it the view says it could not
    /// place, as [`unlinked`] answers for one.
    unlinked: HashSet<(&'v str, &'v str)>,
    /// What a Strategy's inference holds the place of a Goal with (W20):
    /// never shown.
    placeholders: HashSet<&'v str>,
}

impl<'v> DrawnEnds<'v> {
    pub(crate) fn of(view: &'v View) -> Self {
        DrawnEnds {
            joined: view
                .edges
                .iter()
                .flat_map(|edge| {
                    let line = edge.relationship.as_str();
                    [(line, edge.from.as_str()), (line, edge.to.as_str())]
                })
                .collect(),
            lines: view
                .edges
                .iter()
                .map(|edge| edge.relationship.as_str())
                .collect(),
            unlinked: view
                .findings
                .iter()
                .filter(|finding| finding.code == crate::view::Code::EndNotPlaced)
                .filter_map(|finding| Some((finding.element.as_str(), finding.end.as_deref()?)))
                .collect(),
            placeholders: view
                .unplaced
                .iter()
                .filter(|item| item.code == crate::view::Code::Placeholder)
                .map(|item| item.id.as_str())
                .collect(),
        }
    }

    /// Whether a line is drawn for the relationship `id`.
    pub(crate) fn draws(&self, id: &str) -> bool {
        self.lines.contains(id)
    }

    /// Whether every source, the target and the reasoning that
    /// `relationship` has in this file are drawn at its lines. A reasoning
    /// that is not is noted, for the refusal to name it ([`held_by`]).
    pub(crate) fn whole(&self, relationship: SacmElement<'_>) -> bool {
        let id = relationship.id().as_str();
        let shown = |end: &ElementId| {
            self.joined.contains(&(id, end.as_str())) || self.placeholders.contains(end.as_str())
        };
        let unseen = |end: &&ElementId| !shown(end) || self.unlinked.contains(&(id, end.as_str()));
        if let Some(reasoning) = relationship.reasoning().filter(unseen) {
            declaration::note_reasoning(relationship, reasoning);
            return false;
        }
        relationship
            .sources()
            .iter()
            .chain(relationship.target())
            .all(shown)
    }
}

/// W25: the relationship `id` may be deleted only when it may be given
/// another target and it says nothing but that its sources support its
/// target: declared `asserted` (or not declared), not abstract and not a
/// citation.
pub(crate) fn deletable(document: &Document, id: &ElementId) -> Result<(), Refusal> {
    retargetable(document, id)?;
    let element = document.get(id.as_str()).ok_or(Refusal::JoinNotMoved)?;
    if !plain(element) {
        declaration::note(element, false);
        return Err(Refusal::Entangled);
    }
    Ok(())
}

/// The relationships among `relationships` that hold a description, each
/// once, in their order: one that stays and gains or loses a source keeps
/// it (W25), and it was written for the sources it had, so it is said
/// (#929, #937).
pub(crate) fn described<'a>(
    document: &Document,
    relationships: impl IntoIterator<Item = &'a ElementId>,
) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    for id in relationships {
        let holds = document
            .get(id.as_str())
            .is_some_and(|element| element.descriptions().next().is_some());
        if holds && !found.iter().any(|known| known == id.as_str()) {
            found.push(id.as_str().to_owned());
        }
    }
    found
}

/// W25: the relationship `element` says nothing but that its sources
/// support its target: declared `asserted` (or not declared), not abstract
/// and not a citation.
pub(crate) fn plain(element: SacmElement<'_>) -> bool {
    element
        .assertion_declaration()
        .is_none_or(|declaration| declaration == AssertionDeclaration::Asserted)
        && !element.is_abstract()
        && !element.is_citation()
}

/// The nodes of a view by their SACM id, made once for the many places a
/// menu asks about (H4 of `docs/roadmap/responsiveness.md`): a lookup finds
/// what a search of the nodes in their order finds, the first with the id.
pub(crate) struct Nodes<'v> {
    by_id: std::collections::HashMap<&'v str, &'v crate::view::Node>,
    #[cfg(test)]
    view: &'v View,
}

impl<'v> Nodes<'v> {
    pub(crate) fn of(view: &'v View) -> Self {
        let mut by_id = std::collections::HashMap::with_capacity(view.nodes.len());
        for node in &view.nodes {
            by_id.entry(node.id.as_str()).or_insert(node);
        }
        Self {
            by_id,
            #[cfg(test)]
            view,
        }
    }

    /// The first node with the SACM id `id`, as `view.nodes.iter().find`
    /// gives it.
    pub(crate) fn get(&self, id: &str) -> Option<&'v crate::view::Node> {
        #[cfg(test)]
        if reference::searching() {
            return self.view.nodes.iter().find(|node| node.id == id);
        }
        self.by_id.get(id).copied()
    }
}

/// The `ArgumentPackage` that holds `element`, at any depth (W9).
pub(crate) fn argument_package(element: SacmElement<'_>) -> Option<ElementId> {
    package_of(element).ok()
}

/// The `ArgumentPackage` nearest above `element`, where a command puts what
/// it makes: refused when the nearest module is an
/// `ArgumentPackageBinding`, a contract module, where only away elements
/// and the lines between them are added (W72) and this command is not made
/// (AF-EDIT-079, R30), so nothing goes into a module around it; and when
/// there is none (AF-EDIT-005).
pub(crate) fn package_of(element: SacmElement<'_>) -> Result<ElementId, Refusal> {
    let mut holder = element.parent();
    while let Some(container) = holder {
        match container.kind() {
            SacmKind::ArgumentPackage => return Ok(container.id().clone()),
            SacmKind::ArgumentPackageBinding => return Err(Refusal::InContractModule),
            _ => holder = container.parent(),
        }
    }
    Err(Refusal::NoPackage)
}

/// [`package_of`] for a command that makes an element of its own, such as
/// a counter goal or an ACP's Claim: refused in a contract module with
/// [`Refusal::ContractOwnElement`], which SACM 2.3 cannot hold (CA4, W74).
pub(crate) fn own_package_of(element: SacmElement<'_>) -> Result<ElementId, Refusal> {
    package_of(element).map_err(|refusal| match refusal {
        Refusal::InContractModule => Refusal::ContractOwnElement,
        other => other,
    })
}

/// MX21 (a): refuses a node added to the argument package `package` when it
/// holds modules (AF-EDIT-086): SACM 2.3 lets a package that holds modules
/// hold nothing else (§11.4). A file that mixes them is drawn as it is,
/// and the editor does not add to the mix.
pub(crate) fn takes_nodes(document: &Document, package: &ElementId) -> Result<(), Refusal> {
    match document.get(package.as_str()) {
        Some(element) if crate::view::holds_modules(element) => Err(Refusal::HoldsModules),
        _ => Ok(()),
    }
}

/// MX21 (a): refuses a module added to `holder`, an argument package, when
/// it holds an argument (AF-EDIT-087), as SACM 2.3 §11.4 does. `None`, the
/// top of the file, and an assurance case package take any.
pub(crate) fn takes_modules(
    document: &Document,
    holder: Option<&ElementId>,
) -> Result<(), Refusal> {
    match holder.and_then(|holder| document.get(holder.as_str())) {
        Some(element) if crate::view::holds_argument(element) => Err(Refusal::HoldsArgument),
        _ => Ok(()),
    }
}

/// The next free GSN identifier of each kind (W10).
pub(crate) struct Identifiers {
    pub(crate) taken: Vec<String>,
    /// The numbers given after each prefix asked for. No prefix is another
    /// and a digit, so none gives an identifier of another's.
    series: HashMap<String, Series>,
    /// The numbers free, once none is above the highest.
    free: Option<Free>,
}

impl Identifiers {
    /// Every identifier the file already uses: each drawn node's, a
    /// reference's left out as `identifier_taken` leaves it, and each
    /// element's tagged identifier and SACM id, so that an element the view
    /// does not draw keeps its identifier to itself. A pattern package's are
    /// the pattern's own, and count for nothing here (TP13, R35).
    pub(crate) fn of(document: &Document, view: &View) -> Self {
        let mut taken: Vec<String> = view
            .nodes
            .iter()
            .filter(|node| node.reference.is_none())
            .map(|node| node.identifier.clone())
            .collect();
        let patterns = af_terms::scope::pattern_packages(document);
        let in_pattern = |element: SacmElement<'_>| {
            !patterns.is_empty()
                && element
                    .ancestors()
                    .any(|holder| patterns.iter().any(|pattern| pattern.id() == holder.id()))
        };
        for element in document.elements().filter(|element| !in_pattern(*element)) {
            taken.push(element.id().as_str().to_owned());
            if let Some(identifier) = crate::view::tagged_value(element, GSN_IDENTIFIER_KEY) {
                taken.push(identifier.to_owned());
            }
        }
        Self {
            taken,
            series: HashMap::new(),
            free: None,
        }
    }

    /// The kind's prefix and the lowest number above every identifier of
    /// that prefix; then that one is taken too. After the largest number
    /// there is, the lowest that is free ([`Series`]).
    pub(crate) fn next(&mut self, kind: ElementKind) -> String {
        self.next_prefixed(kind.identifier_prefix())
    }

    /// The same, for `prefix`, such as `CG` for a counter goal (W31).
    pub(crate) fn next_prefixed(&mut self, prefix: &str) -> String {
        let (taken, free) = (&self.taken, &mut self.free);
        self.series
            .entry(prefix.to_owned())
            .or_insert_with(|| Series::above(highest(taken, prefix)))
            .next(prefix, |place| {
                free.get_or_insert_with(|| Free::of(taken))
                    .number(prefix, place)
            })
    }
}

/// The highest number `prefix` is followed by, and nothing else, in `taken`.
pub(crate) fn highest(taken: &[String], prefix: &str) -> Option<u64> {
    taken
        .iter()
        .filter_map(|identifier| identifier.strip_prefix(prefix))
        .filter(|digits| !digits.is_empty() && digits.bytes().all(|byte| byte.is_ascii_digit()))
        .filter_map(|digits| digits.parse::<u64>().ok())
        .max()
}

/// The numbers given after one prefix, each once. A file may hold the
/// largest number there is, above which there is none: the lowest number
/// free is then given, and the next free after it ([`Free`]).
pub(crate) struct Series {
    last: u64,
    /// How many of the lowest free are given; none while one is above.
    again: usize,
}

impl Series {
    /// Numbers above `highest`, the highest taken.
    pub(crate) fn above(highest: Option<u64>) -> Self {
        Self {
            last: highest.unwrap_or(0),
            again: 0,
        }
    }

    /// `prefix` and the next number. `free` answers the lowest numbers no
    /// identifier taken before the first was given has, by their place.
    pub(crate) fn next(&mut self, prefix: &str, free: impl FnOnce(usize) -> u64) -> String {
        let number = match self.last.checked_add(1) {
            Some(next) => {
                self.last = next;
                next
            }
            None => {
                self.again += 1;
                free(self.again - 1)
            }
        };
        format!("{prefix}{number}")
    }
}

/// The lowest numbers free after each prefix, once none is above the highest:
/// each looked for once, whoever asks, as a problem list numbers anew for
/// every identifier shared.
pub(crate) struct Free {
    taken: HashSet<String>,
    /// Those found so far, from the lowest, by prefix.
    found: HashMap<String, Vec<u64>>,
    /// How many identifiers were looked up.
    #[cfg(test)]
    pub(crate) looked: usize,
}

impl Free {
    pub(crate) fn of(taken: &[String]) -> Self {
        Self {
            taken: taken.iter().cloned().collect(),
            found: HashMap::new(),
            #[cfg(test)]
            looked: 0,
        }
    }

    /// The lowest number free after `prefix` but for `place` lower ones.
    pub(crate) fn number(&mut self, prefix: &str, place: usize) -> u64 {
        let found = self.found.entry(prefix.to_owned()).or_default();
        loop {
            if let Some(number) = found.get(place) {
                return *number;
            }
            let mut next = found.last().map_or(1, |last| last + 1);
            while self.taken.contains(&format!("{prefix}{next}")) {
                next += 1;
                #[cfg(test)]
                {
                    self.looked += 1;
                }
            }
            found.push(next);
        }
    }
}
