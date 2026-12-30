//! GSN well-formedness: where the argument, as the view reads it, breaks the
//! rules of the GSN Community Standard v3.
//!
//! The view draws what the file says, even where GSN would not allow it
//! (principle 1 and D3 of `docs/standards/sacm-gsn-mapping.md`). These checks
//! say where that is. Each [`Rule`] names the GSN v3 requirement it enforces,
//! so a reader can take a problem back to the standard (GSN3-VAL-001). The
//! rules and their severities are the problem-list plan's (P2 to P4,
//! `docs/roadmap/milestone-1-problems.md`).
//!
//! Nothing is reported at a neutral node, whose GSN type the file leaves
//! unknown: a false structural error is worse than a missing one. A cycle is
//! the exception: support that goes round in a circle establishes nothing,
//! whatever the nodes on it are. A node
//! under more than one parent is not reported: GSN3-CORE-014 makes an
//! argument a directed acyclic support graph, not a tree.
//!
//! The Pattern Extension's checks (AF-GSN-011 to 013, pattern plan PT12,
//! `docs/roadmap/pattern-multiplicity.md`) say where the argument is a
//! pattern, as information: by §1:3.1.3 a pattern element is removed or
//! instantiated in the delivered argument, but the case may still be a
//! pattern. The other two are files this editor would not write. A pattern
//! file (`crate::pattern`) is no delivered argument, so AF-GSN-011 says
//! nothing there (pattern templates plan, TP8).
//!
//! The Modular Extension's checks (AF-GSN-014 and 015, modular plan M5,
//! `docs/roadmap/modular-extension.md`) are about away elements: one with a
//! line from it outside a contract module (§1:4.3.2), and one whose own text
//! differs from what it repeats (Table 1:4-1, MX4). Each names the
//! requirement of its element's kind ([`Finding::requirement`]). AF-GSN-016
//! (M7) is an away element citing what no interface of its module
//! publishes, when that module has one (§2:9.6.7). AF-GSN-017 to 019 (M8)
//! are about module and contract references (Table 1:4-1, Table 1:4-2,
//! §1:4.3.7): a line from one, a contract reference as context, and a
//! module reference naming a module it is part of. AF-GSN-020 (M9) is a
//! goal to be supported by contract that is supported in its module
//! (§1:4.3.2). AF-GSN-021 to 024 (the contracts plan's K1,
//! `docs/roadmap/modular-contracts.md`, CA6 and CA7) are about what a
//! contract module may not hold: a module or contract reference, the
//! to-be-supported-by-contract decorator, a public element (Table 1:4-1,
//! §1:4.7.3), and an away element citing what no interface taking part in
//! it publishes (§1:4.7.3). AF-GSN-025 and 026 (K4, CA12) are about support
//! between modules: support that, followed through away elements to what they
//! cite, module and contract references to the goals they stand for, and
//! contracts, comes back to where it began (§1:4.5.2, §2:9.4.2 step 1); and a
//! goal cited at the top of a contract that is supported in its own module
//! (§1:4.3.2, §2:9.4.3).
//!
//! AF-GSN-035 (#954) is a line part of its own confidence argument: the
//! argument of an ACP's Claim holds the line, below it or through a chain of
//! ACPs, as W36 refuses a link (AF-EDIT-034). GSN v3 §1:5 is silent on
//! circular confidence, so it is a warning.
//!
//! AF-GSN-036 (#1324) is an away element, outside a contract module, that no
//! line reaches: the last line to it removed leaves it repeating an element
//! of another module where nothing uses it. A warning: it stays, to be
//! connected again (W96) or removed.
//!
//! AF-GSN-037 (#1329) is a counter goal with nothing under it, not marked
//! undeveloped: "the challenge is complete only once an argument to support
//! the assertion is developed and evidenced" (§1:6.3.8). Information, as
//! for a claim SCCG's EV.1 pre-check is: a challenge may be in progress.
//! A challenge settled, its counter goal defeated or its every challenge
//! line defeated, is not to be completed, and is not reported.
//! SCCG gives a counter goal the role challenge, not claim, and EV.1 does
//! not apply to it, so this rule says it in EV.1's place.

use std::collections::{HashMap, HashSet};

use sacm::model::{Document, ElementKind as SacmKind, SacmElement};

use crate::across::References;
use crate::view::{
    EdgeKind, GSN_IDENTIFIER_KEY, MULTIPLICITY_LABEL_KEY, MultiplicityKind, Node, NodeKind, View,
    drawn_texts, tagged_value,
};

/// A GSN rule this module checks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Rule {
    /// AF-GSN-001: nodes support each other in a circle.
    Cycle,
    /// AF-GSN-002: a Solution, Context, Assumption or Justification is supported.
    LeafSupported,
    /// AF-GSN-003: a Solution, Context, Assumption or Justification has context.
    LeafHasContext,
    /// AF-GSN-004: a Context, Assumption or Justification supports.
    ContextualSupports,
    /// AF-GSN-005: a Goal, Strategy or Solution is given as context.
    NotContextual,
    /// AF-GSN-006: a Strategy is supported by something other than a Goal.
    StrategySupportedByNonGoal,
    /// AF-GSN-007: a Strategy stands at an end of a relationship instead of
    /// as its reasoning.
    StrategyAtEnd,
    /// AF-GSN-008: a Strategy supports nothing.
    StrategyUnsupported,
    /// AF-GSN-009: two or more nodes have one identifier.
    DuplicateIdentifier,
    /// AF-GSN-010: an undeveloped element is supported; not an away element,
    /// whose mark is the cited one's (AF-GSN-014).
    UndevelopedSupported,
    /// AF-GSN-011: a node is pattern notation: it is uninstantiated, or the
    /// line into it carries a ball of multiplicity or optionality, or it is
    /// a choice (GSN v3 §1:3.1.3; pattern plan PT12). Information.
    PatternNotation,
    /// AF-GSN-012: a ball on a line to an element that is not
    /// uninstantiated (pattern plan PT6): the element below a ball stands
    /// for a class of instances.
    BallOnInstantiated,
    /// AF-GSN-013: a hollow ball with a label, which only a solid ball takes
    /// (GSN v3 Table 1:3-1; pattern plan PT5).
    LabelOnHollowBall,
    /// AF-GSN-014: a line from an away element, outside a contract module:
    /// an away element is developed in the module it cites (GSN v3
    /// §1:4.3.2, Table 1:4-2; modular plan MX8).
    AwayDeveloped,
    /// AF-GSN-015: an away element's own identifier, name or statement,
    /// which the file gives and the view does not draw, differs from the
    /// element it cites (GSN v3 Table 1:4-1: "an exact repetition"; modular
    /// plan MX4).
    AwayTextDiffers,
    /// AF-GSN-016: an away element cites an element that no interface of
    /// its module publishes, when that module has one: "an away-goal
    /// reference can only be made to a goal that exists in an interface"
    /// (GSN v3 §2:9.6.7; modular plan M7, MX6, MX16).
    AwayNotPublished,
    /// AF-GSN-017: a line from a module or contract reference: it stands
    /// for the whole argument of the module it names, developed there (GSN
    /// v3 Table 1:4-1; Table 1:4-2 lists no line from either).
    ReferenceDeveloped,
    /// AF-GSN-018: a contract reference given as context: Table 1:4-2 joins
    /// a contract reference by `SupportedBy` only, from a goal.
    ContractAsContext,
    /// AF-GSN-019: a module reference naming the module that holds it, or
    /// one that holds that, or one whose own module references lead back to
    /// one of those: "the parent goal is supported by the entire argument
    /// made in the referenced argument module" (GSN v3 §1:4.3.7), which then
    /// holds the parent goal itself, so the argument would support itself.
    ReferenceToOwnModule,
    /// AF-GSN-020: a goal to be supported by contract is supported: "the
    /// goal requiring support, which is addressed via a contract, must not
    /// be decomposed in its host module" (GSN v3 §1:4.3.2; Table 1:4-1;
    /// modular plan MX18). Not an away goal, whose mark is the cited
    /// goal's (AF-GSN-014).
    ContractGoalSupported,
    /// AF-GSN-021: a module or contract reference held in a contract module:
    /// each "cannot be used within a contract module" (GSN v3 Table 1:4-1;
    /// contracts plan CA7).
    ReferenceInContract,
    /// AF-GSN-022: a goal of a contract module marked to be supported by
    /// contract: the decorator "cannot be used within a contract module"
    /// (GSN v3 Table 1:4-1; CA7).
    ContractMarkInContract,
    /// AF-GSN-023: a public element of a contract module: it "does not have
    /// a module interface of its own and cannot publish public elements"
    /// (GSN v3 §1:4.7.3; CA7).
    PublicInContract,
    /// AF-GSN-024: an away element of a contract module citing an element
    /// that no interface taking part in the contract publishes: its
    /// references "can only be made to elements that exist in module
    /// interfaces that have been made visible to it" (GSN v3 §1:4.7.3;
    /// CA6). It takes the place of AF-GSN-016 there.
    AwayOutsideContract,
    /// AF-GSN-025: support, followed through away elements to what they
    /// cite, module and contract references to the goals they stand for, and
    /// contracts, comes back to where it began: a module may support another
    /// and be supported by it "provided that this does not create
    /// circularity within the argument" (GSN v3 §1:4.5.2; §2:9.4.2 step 1;
    /// contracts plan CA12). A circle of `SupportedBy` lines alone is
    /// AF-GSN-001's, and one through a module reference AF-GSN-019 reports
    /// is that one's.
    CycleAcrossModules,
    /// AF-GSN-026: a goal that the top away goal of a contract module cites,
    /// the goal requiring support, is supported in its own module: it "must
    /// not be decomposed in its host module" (GSN v3 §1:4.3.2), "explicitly
    /// not supported elsewhere than in the contract" (§2:9.4.3). A goal
    /// marked to be supported by contract is AF-GSN-020's.
    ContractTopSupported,
    /// AF-GSN-034: a node or a line marked defeated that no challenge
    /// targets: "defeat is the outcome of a valid challenge" (GSN v3
    /// §1:6.3.7, §1:6.3.11; DF6 of the challenges plan,
    /// `docs/roadmap/milestone-2-challenges.md`). A file from another tool
    /// may say so; the editor marks only what a challenge targets (W87).
    /// Not an away element, which shows the defeat of what it cites (DF7).
    DefeatUnchallenged,
    /// AF-GSN-035: a line is part of its own confidence argument: the Claim
    /// of an ACP E11 draws on it holds, below it by `SupportedBy`,
    /// `InContextOf` or neutral lines, or through the confidence argument of
    /// a line there in turn, the line's upper end (#954). W36 refuses such a
    /// link (AF-EDIT-034), and a connection or a move refuses to close one
    /// (AF-EDIT-122); a file from another tool may hold one. GSN v3 §1:5
    /// does not say whether confidence may be circular.
    CircularConfidence,
    /// AF-GSN-036: an away element, outside a contract module, that no line
    /// reaches: joined to nothing, it repeats an element of another module
    /// where nothing uses it, as the last line to it removed leaves it
    /// (#1324). A warning: it stays, and is connected again (W96) or
    /// removed. Table 1:4-1 defines each away element as a reference to an
    /// element used in this module. In a contract module, the top away goal
    /// is joined to nothing by design (W72).
    AwayUnjoined,
    /// AF-GSN-037: a counter goal, a Goal a challenge line leaves, that no
    /// `SupportedBy` line leaves, a defeated one not counted (DF4), and
    /// that is not marked undeveloped or to be supported by contract (R29):
    /// "the challenge is complete only once
    /// an argument to support the assertion is developed and evidenced and
    /// so a counter argument is formed" (GSN v3 §1:6.3.8). Not a challenge
    /// settled, which is not to be completed: a counter goal itself
    /// defeated, nor one whose every challenge line is defeated (rebutted,
    /// CR8). Not a node of another package drawn here, nor an away goal,
    /// supported where it belongs (MX20). A Goal no challenge line leaves is a claim, which
    /// SCCG's EV.1 pre-check reports (#1329).
    CounterGoalUndeveloped,
}

/// How much a [`Finding`] of a [`Rule`] matters.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Severity {
    /// The argument is wrong.
    Error,
    /// Unfinished, stale, or written as this editor would not write it.
    Warning,
    /// Nothing is wrong: something the user should know.
    Info,
}

impl Rule {
    /// Every rule, in the order of their codes.
    pub const ALL: [Rule; 30] = [
        Rule::Cycle,
        Rule::LeafSupported,
        Rule::LeafHasContext,
        Rule::ContextualSupports,
        Rule::NotContextual,
        Rule::StrategySupportedByNonGoal,
        Rule::StrategyAtEnd,
        Rule::StrategyUnsupported,
        Rule::DuplicateIdentifier,
        Rule::UndevelopedSupported,
        Rule::PatternNotation,
        Rule::BallOnInstantiated,
        Rule::LabelOnHollowBall,
        Rule::AwayDeveloped,
        Rule::AwayTextDiffers,
        Rule::AwayNotPublished,
        Rule::ReferenceDeveloped,
        Rule::ContractAsContext,
        Rule::ReferenceToOwnModule,
        Rule::ContractGoalSupported,
        Rule::ReferenceInContract,
        Rule::ContractMarkInContract,
        Rule::PublicInContract,
        Rule::AwayOutsideContract,
        Rule::CycleAcrossModules,
        Rule::ContractTopSupported,
        Rule::DefeatUnchallenged,
        Rule::CircularConfidence,
        Rule::AwayUnjoined,
        Rule::CounterGoalUndeveloped,
    ];

    /// The code, such as `AF-GSN-001`.
    pub fn code(self) -> &'static str {
        match self {
            Rule::Cycle => "AF-GSN-001",
            Rule::LeafSupported => "AF-GSN-002",
            Rule::LeafHasContext => "AF-GSN-003",
            Rule::ContextualSupports => "AF-GSN-004",
            Rule::NotContextual => "AF-GSN-005",
            Rule::StrategySupportedByNonGoal => "AF-GSN-006",
            Rule::StrategyAtEnd => "AF-GSN-007",
            Rule::StrategyUnsupported => "AF-GSN-008",
            Rule::DuplicateIdentifier => "AF-GSN-009",
            Rule::UndevelopedSupported => "AF-GSN-010",
            Rule::PatternNotation => "AF-GSN-011",
            Rule::BallOnInstantiated => "AF-GSN-012",
            Rule::LabelOnHollowBall => "AF-GSN-013",
            Rule::AwayDeveloped => "AF-GSN-014",
            Rule::AwayTextDiffers => "AF-GSN-015",
            Rule::AwayNotPublished => "AF-GSN-016",
            Rule::ReferenceDeveloped => "AF-GSN-017",
            Rule::ContractAsContext => "AF-GSN-018",
            Rule::ReferenceToOwnModule => "AF-GSN-019",
            Rule::ContractGoalSupported => "AF-GSN-020",
            Rule::ReferenceInContract => "AF-GSN-021",
            Rule::ContractMarkInContract => "AF-GSN-022",
            Rule::PublicInContract => "AF-GSN-023",
            Rule::AwayOutsideContract => "AF-GSN-024",
            Rule::CycleAcrossModules => "AF-GSN-025",
            Rule::ContractTopSupported => "AF-GSN-026",
            Rule::DefeatUnchallenged => "AF-GSN-034",
            Rule::CircularConfidence => "AF-GSN-035",
            Rule::AwayUnjoined => "AF-GSN-036",
            Rule::CounterGoalUndeveloped => "AF-GSN-037",
        }
    }

    /// The GSN Community Standard v3 requirement it enforces, as
    /// `docs/reference/cpp-gsn-v3-conformance-matrix.md` names it. The two
    /// away rules give the away goal's, GSN3-MOD-003; a finding about an
    /// away element of another kind names that kind's
    /// ([`Finding::requirement`]).
    pub fn requirement(self) -> &'static str {
        match self {
            Rule::Cycle => "GSN3-CORE-014",
            Rule::LeafSupported
            | Rule::LeafHasContext
            | Rule::ContextualSupports
            | Rule::NotContextual
            | Rule::StrategySupportedByNonGoal => "GSN3-CORE-015",
            Rule::StrategyAtEnd | Rule::StrategyUnsupported => "GSN3-CORE-002",
            Rule::DuplicateIdentifier => "GSN3-CORE-010",
            Rule::UndevelopedSupported => "GSN3-CORE-009",
            // §1:3.1.3: the delivered argument holds no pattern element.
            Rule::PatternNotation => "GSN3-PAT-014",
            // Table 1:3-2: the element below a ball is uninstantiated.
            Rule::BallOnInstantiated => "GSN3-PAT-001",
            // Table 1:3-1: the hollow ball takes no label.
            Rule::LabelOnHollowBall => "GSN3-PAT-004",
            // Table 1:4-1 defines each away element, and §1:4.3.2 forbids
            // developing an away goal: the C++ application named the
            // element's own requirement for its away checks.
            Rule::AwayDeveloped
            | Rule::AwayTextDiffers
            | Rule::AwayNotPublished
            | Rule::AwayOutsideContract
            | Rule::AwayUnjoined => "GSN3-MOD-003",
            // Table 1:4-1 defines the module reference (GSN3-MOD-008) and
            // the contract reference (GSN3-MOD-009); a line from one names
            // its kind's ([`Finding::requirement`]).
            Rule::ReferenceDeveloped | Rule::ReferenceToOwnModule | Rule::ReferenceInContract => {
                "GSN3-MOD-008"
            }
            Rule::ContractAsContext => "GSN3-MOD-009",
            // Table 1:4-1 defines the decorator, §1:4.3.2 forbids
            // decomposing the goal it marks.
            Rule::ContractGoalSupported | Rule::ContractMarkInContract => "GSN3-MOD-013",
            // Table 1:4-1 defines the public decorator; §1:4.7.3 forbids it
            // in a contract module.
            Rule::PublicInContract => "GSN3-MOD-012",
            // The conformance matrix's cross-module contract and dependency
            // rules, circular module dependency among them.
            Rule::CycleAcrossModules | Rule::ContractTopSupported => "GSN3-MOD-014",
            // The defeated decorator (Tables 1:6-1, 1:6-2), applied where
            // a valid challenge has defeated what it targets (§1:6.3.7).
            Rule::DefeatUnchallenged => "GSN3-DIA-007",
            // The ACP associates the line with a confidence argument about
            // it, which cannot then be an argument holding the line.
            Rule::CircularConfidence => "GSN3-ACP-005",
            // A counter argument expressed by a goal (§1:6.3.8).
            Rule::CounterGoalUndeveloped => "GSN3-DIA-001",
        }
    }

    /// How much it matters. A Strategy with no Goal yet is how the editor
    /// adds one (W2), and an undeveloped decorator on a supported element is
    /// stale: warnings. So are the two pattern files this editor would not
    /// write (PT12). Pattern notation is information: §1:3.1.3 makes it a
    /// finding in a delivered argument, not an error, as the case may still
    /// be a pattern.
    pub fn severity(self) -> Severity {
        match self {
            Rule::StrategyUnsupported
            | Rule::UndevelopedSupported
            | Rule::BallOnInstantiated
            | Rule::LabelOnHollowBall
            | Rule::AwayTextDiffers
            | Rule::AwayNotPublished
            | Rule::AwayOutsideContract
            | Rule::DefeatUnchallenged
            | Rule::CircularConfidence
            | Rule::AwayUnjoined => Severity::Warning,
            Rule::PatternNotation | Rule::CounterGoalUndeveloped => Severity::Info,
            _ => Severity::Error,
        }
    }

    /// Whether it makes the argument wrong: [`Severity::Error`].
    pub fn is_error(self) -> bool {
        self.severity() == Severity::Error
    }
}

/// One place the argument breaks a [`Rule`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finding {
    pub rule: Rule,
    /// The SACM ids of the nodes it is about. For a relationship, the node
    /// the arrow leaves and the one it points at, or only the first for a
    /// challenge of a line (AF-GSN-034); for a cycle or a shared
    /// identifier, every node, in document order; for a line part of its
    /// own confidence argument (AF-GSN-035), the ACP's Claim, then the
    /// line's two ends.
    pub nodes: Vec<String>,
    /// The SACM id of the relationship it is about, if it is about one.
    pub relationship: Option<String>,
}

/// What many findings of one view ask of it and of its document, each found
/// once: a case may have as many findings as nodes.
pub struct Lookup<'a> {
    document: &'a Document,
    nodes: HashMap<&'a str, &'a Node>,
    interfaced: std::cell::OnceCell<crate::interfaces::Interfaced>,
    names: std::cell::OnceCell<crate::view::ModuleNames>,
}

impl<'a> Lookup<'a> {
    pub fn new(document: &'a Document, view: &'a View) -> Self {
        let mut nodes = HashMap::new();
        for node in &view.nodes {
            nodes.entry(node.id.as_str()).or_insert(node);
        }
        Lookup {
            document,
            nodes,
            interfaced: std::cell::OnceCell::new(),
            names: std::cell::OnceCell::new(),
        }
    }

    /// The node `id` of the view.
    pub fn node(&self, id: &str) -> Option<&'a Node> {
        self.nodes.get(id).copied()
    }

    fn first(&self, finding: &Finding) -> Option<&'a Node> {
        self.node(finding.nodes.first()?)
    }

    /// As [`crate::view::module_identifier`].
    pub fn module_identifier(&self, module: &str) -> Option<String> {
        let module = self.document.get(module)?;
        let names = self
            .names
            .get_or_init(|| crate::view::ModuleNames::new(self.document));
        Some(names.identifier(module))
    }

    /// As [`unpublished_module`].
    pub fn unpublished_module(&self, finding: &Finding) -> Option<String> {
        let node = self.first(finding)?;
        let away = node.away.as_ref()?;
        if away.file.is_some() {
            return away.unpublished.clone();
        }
        let interfaced = self
            .interfaced
            .get_or_init(|| crate::interfaces::Interfaced::of(self.document));
        let module = interfaced.withholds(self.document, &away.cites, node.module.as_deref())?;
        self.module_identifier(&module)
    }

    /// As [`contract_of_finding`].
    pub fn contract_of_finding(&self, finding: &Finding) -> Option<String> {
        self.node(finding.nodes.get(1)?)?.contract.clone()
    }

    /// As [`Finding::requirement`].
    pub fn requirement(&self, finding: &Finding) -> &'static str {
        finding.requirement_of(self.first(finding).map(|node| node.kind))
    }
}

impl Finding {
    /// The requirement it enforces, `view` being the view it was found in:
    /// its rule's ([`Rule::requirement`]), except that an away rule names
    /// the requirement of the kind of away element it is about, its first
    /// node (GSN v3 Table 1:4-1): GSN3-MOD-003 to 007 for an away goal,
    /// solution, context, assumption and justification.
    pub fn requirement(&self, view: &View) -> &'static str {
        let first = self.nodes.first();
        self.requirement_of(
            first
                .and_then(|id| view.nodes.iter().find(|node| node.id == *id))
                .map(|node| node.kind),
        )
    }

    /// [`Finding::requirement`], `kind` being its first node's.
    fn requirement_of(&self, kind: Option<NodeKind>) -> &'static str {
        if matches!(
            self.rule,
            Rule::ReferenceDeveloped | Rule::ReferenceInContract
        ) {
            return if kind == Some(NodeKind::ContractReference) {
                "GSN3-MOD-009"
            } else {
                self.rule.requirement()
            };
        }
        if !matches!(
            self.rule,
            Rule::AwayDeveloped
                | Rule::AwayTextDiffers
                | Rule::AwayNotPublished
                | Rule::AwayOutsideContract
                | Rule::AwayUnjoined
        ) {
            return self.rule.requirement();
        }
        match kind {
            Some(NodeKind::Solution) => "GSN3-MOD-004",
            Some(NodeKind::Context) => "GSN3-MOD-005",
            Some(NodeKind::Assumption) => "GSN3-MOD-006",
            Some(NodeKind::Justification) => "GSN3-MOD-007",
            _ => self.rule.requirement(),
        }
    }
}

/// A text of an away element's own that differs from the element it cites
/// (AF-GSN-015).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum OwnText {
    /// Its GSN identifier tag (T1). Its SACM id is no identifier it gives.
    Identifier,
    /// Its name (T2).
    Name,
    /// A value of its statement (T3), in any language.
    Statement,
}

impl OwnText {
    /// As a problem's `differs` argument names it.
    pub fn as_str(self) -> &'static str {
        match self {
            OwnText::Identifier => "identifier",
            OwnText::Name => "name",
            OwnText::Statement => "statement",
        }
    }
}

/// Where the argument `view` reads from `document` breaks the GSN rules: per
/// relationship, then per node, then identifiers, then the Pattern
/// Extension's (per node, then per line), then away elements' own texts,
/// then the Modular Extension's, then defeats no challenge targets (per
/// node, then per line), then counter goals with nothing under them, then
/// cycles, each in document order, then lines
/// part of their own confidence argument, in the order of the view's ACPs.
pub fn check(document: &Document, view: &View) -> Vec<Finding> {
    let notation = !crate::pattern::is_pattern(document);
    check_in(document, view, &Shared::of(document), notation, true)
}

/// [`check`] for `view`, the view of a pattern package of a case
/// ([`crate::view::pattern_view`]; TP8, TP14): checked on its own, as a
/// pattern file is, so AF-GSN-011 is not raised in it (§1:3.1.3 is about
/// the delivered argument), and its identifiers are counted apart (TP13).
/// AF-GSN-034 is not asked there: the case's challenges are not in its view.
pub fn check_pattern(document: &Document, view: &View, shared: &Shared<'_>) -> Vec<Finding> {
    check_in(document, view, shared, false, false)
}

/// What the checks read of the whole document, made once for all its patterns:
/// a case may have thousands.
pub struct Shared<'d> {
    interfaced: crate::interfaces::Interfaced,
    references: References<'d>,
}

impl<'d> Shared<'d> {
    pub fn of(document: &'d Document) -> Self {
        Self {
            interfaced: crate::interfaces::Interfaced::of(document),
            references: References::of(document),
        }
    }
}

/// The checks of `view`; AF-GSN-011 raised only when `notation` says that
/// pattern notation is out of place: in the delivered argument; AF-GSN-034
/// only when `whole`, `view` drawing every challenge of what it draws.
fn check_in(
    document: &Document,
    view: &View,
    shared: &Shared<'_>,
    notation: bool,
    whole: bool,
) -> Vec<Finding> {
    let Shared {
        interfaced,
        references,
    } = shared;
    let kinds: HashMap<&str, NodeKind> = view
        .nodes
        .iter()
        .map(|node| (node.id.as_str(), node.kind))
        .collect();
    let kind = |id: &str| kinds.get(id).copied().unwrap_or(NodeKind::Neutral);
    // An away goal may be context, in place of a justification (GSN v3
    // §1:4.3.8, Table 1:4-2: "goal-to-away_goal" under InContextOf).
    let away_goals: HashSet<&str> = view
        .nodes
        .iter()
        .filter(|node| node.kind == NodeKind::Goal && node.away.is_some())
        .map(|node| node.id.as_str())
        .collect();
    // AF-GSN-014: the away elements a line may not leave, those outside a
    // contract module (§1:4.3.2, MX8; R31).
    let undevelopable: HashSet<&str> = view
        .nodes
        .iter()
        .filter(|node| node.away.is_some() && node.contract.is_none())
        .map(|node| node.id.as_str())
        .collect();
    let mut findings = Vec::new();

    // Per edge: the first rule it breaks (AF-GSN-002 to 006), so each bad
    // premise of a relationship is named. An edge drawn twice (the same
    // relationship and ends) is reported once.
    let mut reported: HashSet<(&str, &str, &str)> = HashSet::new();
    for edge in &view.edges {
        let key = (
            edge.relationship.as_str(),
            edge.from.as_str(),
            edge.to.as_str(),
        );
        if edge.to_relationship || reported.contains(&key) {
            continue;
        }
        let (from, to) = (kind(&edge.from), kind(&edge.to));
        if from == NodeKind::Neutral || to == NodeKind::Neutral {
            continue;
        }
        let rule = match edge.kind {
            // AF-GSN-017: nothing goes under a module or contract reference
            // (Table 1:4-2).
            EdgeKind::SupportedBy | EdgeKind::InContextOf if from.is_reference() => {
                Some(Rule::ReferenceDeveloped)
            }
            // A line from an away Solution, Context, Assumption or
            // Justification is the leaf's rule, which holds in a contract
            // module too; from an away goal, it is AF-GSN-014.
            EdgeKind::SupportedBy | EdgeKind::InContextOf
                if !is_leaf(from) && undevelopable.contains(edge.from.as_str()) =>
            {
                Some(Rule::AwayDeveloped)
            }
            EdgeKind::SupportedBy if is_leaf(from) => Some(Rule::LeafSupported),
            EdgeKind::SupportedBy if is_contextual(to) => Some(Rule::ContextualSupports),
            EdgeKind::SupportedBy if from == NodeKind::Strategy && to != NodeKind::Goal => {
                Some(Rule::StrategySupportedByNonGoal)
            }
            EdgeKind::InContextOf if is_leaf(from) => Some(Rule::LeafHasContext),
            // AF-GSN-018: Table 1:4-2 gives a contract reference no
            // `InContextOf`; a module reference is context of a goal or a
            // strategy.
            EdgeKind::InContextOf if to == NodeKind::ContractReference => {
                Some(Rule::ContractAsContext)
            }
            EdgeKind::InContextOf
                if !is_contextual(to)
                    && to != NodeKind::ModuleReference
                    && !away_goals.contains(edge.to.as_str()) =>
            {
                Some(Rule::NotContextual)
            }
            _ => None,
        };
        if let Some(rule) = rule {
            reported.insert(key);
            findings.push(Finding {
                rule,
                nodes: vec![edge.from.clone(), edge.to.clone()],
                relationship: Some(edge.relationship.clone()),
            });
        }
    }

    // AF-GSN-007 (R8): a Strategy at an end of an inference or of evidence,
    // where it is a premise or a conclusion. Its reasoning is where a
    // Strategy belongs. A Strategy as the target of an `AssertedContext` is
    // the Strategy's context, which GSN allows (R8); one as its source is
    // AF-GSN-005.
    let mut seen: HashSet<&str> = HashSet::new();
    for edge in &view.edges {
        if edge.kind != EdgeKind::SupportedBy || !seen.insert(edge.relationship.as_str()) {
            continue;
        }
        let Some(relationship) = document.get(edge.relationship.as_str()).filter(|element| {
            matches!(
                element.kind(),
                SacmKind::AssertedInference | SacmKind::AssertedEvidence
            )
        }) else {
            continue;
        };
        let mut strategies: Vec<String> = Vec::new();
        for end in relationship
            .target()
            .into_iter()
            .chain(relationship.sources().iter())
        {
            // As the view draws it: a cited reasoning is neutral (R12), and
            // nothing is reported at a neutral node. A choice is a reasoning
            // too (R37), and at an end it is reported as a Strategy is.
            let is_strategy = document
                .get(end.as_str())
                .is_some_and(|element| element.kind() == SacmKind::ArgumentReasoning)
                && matches!(kind(end.as_str()), NodeKind::Strategy | NodeKind::Choice);
            if is_strategy && !strategies.iter().any(|known| known == end.as_str()) {
                strategies.push(end.as_str().to_owned());
            }
        }
        if !strategies.is_empty() {
            findings.push(Finding {
                rule: Rule::StrategyAtEnd,
                nodes: strategies,
                relationship: Some(edge.relationship.clone()),
            });
        }
    }

    // Per node.
    let supports: HashSet<&str> = view
        .edges
        .iter()
        .filter(|edge| edge.kind == EdgeKind::SupportedBy)
        .map(|edge| edge.from.as_str())
        .collect();
    for node in &view.nodes {
        // An undeveloped Strategy (R39) is left without support on purpose
        // (GSN v3 Table 1:2-1).
        if matches!(node.kind, NodeKind::Strategy | NodeKind::Choice)
            && !node.undeveloped
            && !supports.contains(node.id.as_str())
        {
            findings.push(Finding {
                rule: Rule::StrategyUnsupported,
                nodes: vec![node.id.clone()],
                relationship: None,
            });
        }
        // Once per element, however many relationships support it. An away
        // element's mark is the cited element's and cannot be cleared here
        // (W62): what goes under it is AF-GSN-014, repaired by removing the
        // line.
        if node.undeveloped
            && node.kind != NodeKind::Neutral
            && node.away.is_none()
            && supports.contains(node.id.as_str())
        {
            findings.push(Finding {
                rule: Rule::UndevelopedSupported,
                nodes: vec![node.id.clone()],
                relationship: None,
            });
        }
        // AF-GSN-020, likewise once per goal: §1:4.3.2 forbids what
        // AF-GSN-010 finds stale. Which of the mark and the support is
        // wrong is the author's to say, so it has no repair.
        if node.supported_by_contract && node.away.is_none() && supports.contains(node.id.as_str())
        {
            findings.push(Finding {
                rule: Rule::ContractGoalSupported,
                nodes: vec![node.id.clone()],
                relationship: None,
            });
        }
    }

    // AF-GSN-009: identifiers, once per identifier shared within one module.
    // "Each argument module has its own namespace for identifiers" (GSN v3
    // §1:4.2.2; modular plan MX22), so two modules may each have a G1. An
    // away element carries the identifier of the element it repeats (GSN v3
    // Table 1:4-1), so it is not counted (MX11); nor is a module or contract
    // reference, which carries its module's (R27, R28).
    let mut by_identifier: HashMap<(Option<&str>, &str), Vec<&str>> = HashMap::new();
    let mut identifiers: Vec<(Option<&str>, &str)> = Vec::new();
    // Nor is a choice, whose diamond shows none (Table 1:3-1).
    for node in view.nodes.iter().filter(|node| {
        !matches!(node.kind, NodeKind::Neutral | NodeKind::Choice)
            && node.away.is_none()
            && node.reference.is_none()
    }) {
        let key = (node.module.as_deref(), node.identifier.as_str());
        let holders = by_identifier.entry(key).or_default();
        if holders.is_empty() {
            identifiers.push(key);
        }
        holders.push(node.id.as_str());
    }
    for identifier in identifiers {
        let holders = &by_identifier[&identifier];
        if holders.len() > 1 {
            findings.push(Finding {
                rule: Rule::DuplicateIdentifier,
                nodes: holders.iter().map(|id| (*id).to_owned()).collect(),
                relationship: None,
            });
        }
    }

    findings.extend(patterns(document, view, notation));

    // AF-GSN-015: once per away element whose own text differs (MX4).
    for node in view.nodes.iter().filter(|node| node.away.is_some()) {
        if !differing_texts(document, node).is_empty() {
            findings.push(Finding {
                rule: Rule::AwayTextDiffers,
                nodes: vec![node.id.clone()],
                relationship: None,
            });
        }
    }

    // AF-GSN-036: once per away element outside a contract module that no
    // line reaches (#1324); a contract module's top away goal is joined to
    // nothing by design (W72). A challenge joins both its ends: the away
    // element a counter goal or counter evidence challenges, and an away
    // element that is itself the counter (W32). An ACP joins the
    // confidence Claim it names, which no line reaches (E11).
    let mut reached: HashSet<&str> = HashSet::new();
    for edge in &view.edges {
        if !edge.to_relationship {
            reached.insert(edge.to.as_str());
        }
        if edge.kind == EdgeKind::Challenge {
            reached.insert(edge.from.as_str());
        }
    }
    for acp in &view.acps {
        reached.insert(acp.claim.as_str());
    }
    for node in view
        .nodes
        .iter()
        .filter(|node| node.away.is_some() && node.contract.is_none())
    {
        if !reached.contains(node.id.as_str()) {
            findings.push(Finding {
                rule: Rule::AwayUnjoined,
                nodes: vec![node.id.clone()],
                relationship: None,
            });
        }
    }

    // AF-GSN-016: once per away element citing what its module's
    // interfaces do not publish (§2:9.6.7, MX16).
    // AF-GSN-024 in its place in a contract module (§1:4.7.3, CA6).
    for node in &view.nodes {
        let Some(away) = &node.away else {
            continue;
        };
        let rule = match &node.contract {
            None => {
                not_published(interfaced, document, node, away).then_some(Rule::AwayNotPublished)
            }
            Some(contract) => outside_contract(interfaced, document, away, contract)
                .then_some(Rule::AwayOutsideContract),
        };
        if let Some(rule) = rule {
            findings.push(Finding {
                rule,
                nodes: vec![node.id.clone()],
                relationship: None,
            });
        }
    }

    // AF-GSN-021 to 023: once per node of a contract module that is what
    // one may not hold (Table 1:4-1, §1:4.7.3; CA7). An away goal there
    // does not repeat the cited goal's contract mark (R31).
    for node in view.nodes.iter().filter(|node| node.contract.is_some()) {
        for (breaks, rule) in [
            (node.kind.is_reference(), Rule::ReferenceInContract),
            (node.supported_by_contract, Rule::ContractMarkInContract),
            (node.public, Rule::PublicInContract),
        ] {
            if breaks {
                findings.push(Finding {
                    rule,
                    nodes: vec![node.id.clone()],
                    relationship: None,
                });
            }
        }
    }

    // AF-GSN-019: once per module reference naming a module it is part of,
    // or one that leads back to one by its own module references (§1:4.3.7).
    for node in &view.nodes {
        let Some(reference) = node
            .reference
            .as_ref()
            .filter(|_| node.kind == NodeKind::ModuleReference)
        else {
            continue;
        };
        if references.back(&node.id, &reference.names) {
            findings.push(Finding {
                rule: Rule::ReferenceToOwnModule,
                nodes: vec![node.id.clone()],
                relationship: None,
            });
        }
    }

    // AF-GSN-026: once per goal and contract module whose top away goal
    // cites it, the goal being supported in its own module (§1:4.3.2).
    let tops = contract_tops(document, view);
    findings.extend(contract_tops_supported(view, &tops));

    // AF-GSN-034: once per defeated node, then once per defeated line,
    // that no challenge targets (DF6), as the menu asks before it marks
    // one (W87). A line names the ends of its first edge, where its cross
    // is drawn (DF4); a challenge of a line, only its challenger. Not in a
    // pattern package's view, which leaves out a challenge from the case.
    let challenged = if whole {
        crate::commands::challenged_targets(document, view)
    } else {
        HashSet::new()
    };
    for node in view
        .nodes
        .iter()
        .filter(|node| whole && node.defeated && node.away.is_none())
    {
        if !challenged.contains(&node.id) {
            findings.push(Finding {
                rule: Rule::DefeatUnchallenged,
                nodes: vec![node.id.clone()],
                relationship: None,
            });
        }
    }
    let mut defeated_lines: HashSet<&str> = HashSet::new();
    for edge in view.edges.iter().filter(|edge| whole && edge.defeated) {
        if !defeated_lines.insert(edge.relationship.as_str())
            || challenged.contains(&edge.relationship)
        {
            continue;
        }
        let mut nodes = vec![edge.from.clone()];
        if !edge.to_relationship {
            nodes.push(edge.to.clone());
        }
        findings.push(Finding {
            rule: Rule::DefeatUnchallenged,
            nodes,
            relationship: Some(edge.relationship.clone()),
        });
    }

    // AF-GSN-037: once per counter goal with nothing under it, not marked
    // undeveloped (§1:6.3.8; #1329), in the view's order. A defeated line
    // supports nothing (DF4). A challenge settled is not to be completed:
    // not a counter goal itself defeated, nor one whose every challenge
    // line is defeated (rebutted, CR8), which the undeveloped mark is
    // refused on (DF8). Not in a pattern package's view, which leaves out a
    // challenge from the case.
    let counters: HashSet<&str> = view
        .edges
        .iter()
        .filter(|edge| whole && edge.kind == EdgeKind::Challenge && !edge.defeated)
        .map(|edge| edge.from.as_str())
        .collect();
    let supported: HashSet<&str> = view
        .edges
        .iter()
        .filter(|edge| edge.kind == EdgeKind::SupportedBy && !edge.defeated)
        .map(|edge| edge.from.as_str())
        .collect();
    for node in view.nodes.iter().filter(|node| {
        node.kind == NodeKind::Goal
            && counters.contains(node.id.as_str())
            && !node.defeated
            && !supported.contains(node.id.as_str())
            && !node.needs_support()
            && node.elsewhere.is_none()
            && node.away.is_none()
    }) {
        findings.push(Finding {
            rule: Rule::CounterGoalUndeveloped,
            nodes: vec![node.id.clone()],
            relationship: None,
        });
    }

    // AF-GSN-001: cycles of support (P4).
    findings.extend(cycles(view).into_iter().map(|nodes| Finding {
        rule: Rule::Cycle,
        nodes,
        relationship: None,
    }));

    // AF-GSN-025: cycles of support between modules (CA12).
    let across = crate::across::support(document, view, &tops, references);
    findings.extend(
        cycles_across_modules(view, &across)
            .into_iter()
            .map(|nodes| Finding {
                rule: Rule::CycleAcrossModules,
                nodes,
                relationship: None,
            }),
    );

    // AF-GSN-035: lines part of their own confidence argument (#954).
    findings.extend(circular_confidence(view, &across));
    findings
}

/// AF-GSN-035: each ACP the view draws whose Claim holds the upper end of
/// its line, below it by lines other than challenges or through the
/// confidence argument of a line there, or through another module
/// (`across`, [`crate::across::support`]), through any chain of ACPs: the
/// Claim and the line's ends, in that order, and the line's relationship,
/// in the order of [`View::acps`]. Found as the strongly connected parts of
/// those lines and ACPs: an ACP whose Claim is in its line's upper end's.
fn circular_confidence(view: &View, across: &[(&str, &str)]) -> Vec<Finding> {
    let index: HashMap<&str, usize> = view
        .nodes
        .iter()
        .enumerate()
        .map(|(at, node)| (node.id.as_str(), at))
        .collect();
    let mut next: Vec<Vec<usize>> = vec![Vec::new(); view.nodes.len()];
    let lines = view
        .edges
        .iter()
        .filter(|edge| edge.kind != EdgeKind::Challenge)
        .map(|edge| (edge.from.as_str(), edge.to.as_str()));
    let acps = view
        .acps
        .iter()
        .map(|acp| (acp.from.as_str(), acp.claim.as_str()));
    for (upper, lower) in lines.chain(acps).chain(across.iter().copied()) {
        if let (Some(&upper), Some(&lower)) = (index.get(upper), index.get(lower)) {
            next[upper].push(lower);
        }
    }
    let mut part = vec![usize::MAX; view.nodes.len()];
    for (at, set) in strongly_connected(&next).into_iter().enumerate() {
        for node in set {
            part[node] = at;
        }
    }
    view.acps
        .iter()
        .filter(
            |acp| match (index.get(acp.from.as_str()), index.get(acp.claim.as_str())) {
                (Some(&from), Some(&claim)) => part[from] == part[claim],
                _ => false,
            },
        )
        .map(|acp| Finding {
            rule: Rule::CircularConfidence,
            nodes: vec![acp.claim.clone(), acp.from.clone(), acp.to.clone()],
            relationship: Some(acp.relationship.clone()),
        })
        .collect()
}

/// The top away goals of every contract module `view` draws, each with the
/// SACM id of its contract module: the away goals no node of the contract
/// module supports, as a contract reference stands for them
/// ([`crate::view::referenced_goals`]; K2's evidence trace). Each cites a goal
/// requiring support (GSN v3 §2:9.4.3), so the contract supports the goal it
/// cites, where an away goal elsewhere is supported by the goal it cites.
pub(crate) fn contract_tops<'v>(document: &Document, view: &'v View) -> HashMap<&'v str, &'v str> {
    let mut seen: HashSet<&str> = HashSet::new();
    let contracts: Vec<&str> = view
        .nodes
        .iter()
        .filter_map(|node| node.contract.as_deref())
        .filter(|contract| seen.insert(contract))
        .collect();
    let away: HashSet<&str> = view
        .nodes
        .iter()
        .filter(|node| node.away.is_some())
        .map(|node| node.id.as_str())
        .collect();
    let mut tops = HashMap::new();
    for (contract, goals) in crate::across::goals_of(document, view, contracts) {
        for goal in goals {
            if away.contains(goal) {
                tops.insert(goal, contract);
            }
        }
    }
    tops
}

/// The SACM ids of the goals a contract module supports (GSN v3 §1:4.3.2,
/// §2:9.4.3; CA12): those [`support_by_contracts`] gives. Such a goal is
/// supported though no line leaves it in its own module, which must not
/// decompose it.
pub fn supported_by_contracts<'v>(document: &Document, view: &'v View) -> HashSet<&'v str> {
    support_by_contracts(document, view)
        .into_iter()
        .map(|(goal, _)| goal)
        .collect()
}

/// Each goal the top away goals of `view`'s contract modules cite, with the
/// top away goal, where a `SupportedBy` line that is not defeated leaves
/// that: the contract supports the goal, and its support goes on from the
/// away goal, whether or not a contract reference says so. In the view's
/// order of the top away goals.
pub fn support_by_contracts<'v>(document: &Document, view: &'v View) -> Vec<(&'v str, &'v str)> {
    let tops = contract_tops(document, view);
    let supported: HashSet<&str> = view
        .edges
        .iter()
        .filter(|edge| edge.kind == EdgeKind::SupportedBy && !edge.defeated)
        .map(|edge| edge.from.as_str())
        .collect();
    view.nodes
        .iter()
        .filter(|node| tops.contains_key(node.id.as_str()) && supported.contains(node.id.as_str()))
        .filter_map(|node| Some((node.away.as_ref()?.cites.as_str(), node.id.as_str())))
        .collect()
}

/// The nodes something not defeated supports: a `SupportedBy` line, or a
/// contract. What [`left_undeveloped`] and the Overview tell a gap by.
pub fn supported<'v>(document: &Document, view: &'v View) -> HashSet<&'v str> {
    view.edges
        .iter()
        .filter(|edge| edge.kind == EdgeKind::SupportedBy && !edge.defeated)
        .map(|edge| edge.from.as_str())
        .chain(supported_by_contracts(document, view))
        .collect()
}

/// Whether `node` is left without support on purpose: marked so, not in
/// `supported` ([`supported`]), as a mark left on a supported goal is a
/// warning (AF-GSN-010, AF-GSN-020) and not a gap, and not defeated, which
/// settles it (DF8).
pub fn left_undeveloped(node: &Node, supported: &HashSet<&str>) -> bool {
    node.needs_support() && !node.defeated && !supported.contains(node.id.as_str())
}

/// AF-GSN-026: a goal cited by a top away goal of a contract module (`tops`,
/// [`contract_tops`]) that a `SupportedBy` line leaves for anything but a
/// contract reference naming that contract module: such a reference stands
/// for the contract's support, not its own module's (GSN v3 §2:9.4.3,
/// "explicitly not supported elsewhere than in the contract";
/// `contract.sacm.xmi` holds the goal so). Only a top away goal that
/// something of its contract module supports is counted: one with nothing
/// under it there may as well be a lower away goal not yet joined, and a
/// false error is worse than a missing one; decomposed, it refers to a goal
/// requiring support (§1:4.3.2). A goal marked to be supported by contract
/// is left to AF-GSN-020, which reports any line from it. Once per goal and
/// contract module, the goal first, then the top away goal; in the view's
/// order of the top away goals.
fn contract_tops_supported(view: &View, tops: &HashMap<&str, &str>) -> Vec<Finding> {
    let nodes: HashMap<&str, &Node> = view
        .nodes
        .iter()
        .map(|node| (node.id.as_str(), node))
        .collect();
    // What each node is supported by, by `SupportedBy` lines.
    let mut below: HashMap<&str, Vec<&Node>> = HashMap::new();
    for edge in view
        .edges
        .iter()
        .filter(|edge| edge.kind == EdgeKind::SupportedBy && !edge.to_relationship)
    {
        if let Some(to) = nodes.get(edge.to.as_str()) {
            below.entry(edge.from.as_str()).or_default().push(to);
        }
    }
    let names = |node: &Node, contract: &str| {
        node.kind == NodeKind::ContractReference
            && node
                .reference
                .as_ref()
                .is_some_and(|reference| reference.names == contract)
    };
    let mut reported: HashSet<(&str, &str)> = HashSet::new();
    let mut findings = Vec::new();
    for top in view
        .nodes
        .iter()
        .filter(|node| tops.contains_key(node.id.as_str()) && below.contains_key(node.id.as_str()))
    {
        let Some(cited) = top
            .away
            .as_ref()
            .and_then(|away| nodes.get(away.cites.as_str()))
        else {
            continue;
        };
        let contract = tops[top.id.as_str()];
        let supported = below
            .get(cited.id.as_str())
            .is_some_and(|under| under.iter().any(|node| !names(node, contract)));
        if cited.kind == NodeKind::Goal
            && cited.away.is_none()
            && !cited.supported_by_contract
            && supported
            && reported.insert((cited.id.as_str(), contract))
        {
            findings.push(Finding {
                rule: Rule::ContractTopSupported,
                nodes: vec![cited.id.clone(), top.id.clone()],
                relationship: None,
            });
        }
    }
    findings
}

/// The contract module whose top away goal an AF-GSN-026 finding names, its
/// second node: the SACM id of the `ArgumentPackageBinding`. Its identifier
/// (R28) is the problem's `contract`.
pub fn contract_of_finding(view: &View, finding: &Finding) -> Option<String> {
    let top = finding.nodes.get(1)?;
    view.nodes
        .iter()
        .find(|node| node.id == *top)
        .and_then(|node| node.contract.clone())
}

/// AF-GSN-025 (CA12): the sets of nodes that support each other in a circle
/// that goes through an away element, a module or contract reference, or a
/// contract. Support is followed as the evidence trace follows it (EV.1,
/// V16, K2), in the direction of support, each node once: a `SupportedBy`
/// line; an away element to the element it cites (R20, read through
/// interface citations, MX9), except that a contract module's top away goal
/// (`tops`) is reached from the goal it cites, which the contract supports
/// (§2:9.4.3; CA10, as the architecture view reads it); and a module or
/// contract reference to the goals it stands for
/// ([`crate::view::referenced_goals`]: an interface's published goals, else
/// the top goals; a contract module's top away goals). A module reference
/// AF-GSN-019 reports (`refers_back`) is not followed: its circle is that
/// one's. A set is reported when a citation or a reference joins two of its
/// nodes, so that a circle goes through it; one of `SupportedBy` lines alone
/// is AF-GSN-001's. Each set names its nodes that are neither away elements
/// nor references, which repeat or stand for others on it, in document
/// order, or every node of it when none is left; the sets in the document
/// order of their first node.
fn cycles_across_modules(view: &View, across: &[(&str, &str)]) -> Vec<Vec<String>> {
    let crossing = |node: &Node| node.away.is_some() || node.kind.is_reference();
    if across.is_empty() {
        return Vec::new();
    }
    let index: HashMap<&str, usize> = view
        .nodes
        .iter()
        .enumerate()
        .map(|(at, node)| (node.id.as_str(), at))
        .collect();
    let count = view.nodes.len();
    let mut next: Vec<Vec<usize>> = vec![Vec::new(); count];
    for edge in view
        .edges
        .iter()
        .filter(|edge| edge.kind == EdgeKind::SupportedBy)
    {
        if let (Some(&from), Some(&to)) =
            (index.get(edge.from.as_str()), index.get(edge.to.as_str()))
        {
            next[from].push(to);
        }
    }
    let across: Vec<(usize, usize)> = across
        .iter()
        .filter_map(|(from, to)| Some((*index.get(from)?, *index.get(to)?)))
        .collect();
    for &(from, to) in &across {
        next[from].push(to);
    }
    let sets = strongly_connected(&next);
    let mut part = vec![usize::MAX; count];
    for (number, set) in sets.iter().enumerate() {
        for &member in set {
            part[member] = number;
        }
    }
    let mut circling = vec![false; sets.len()];
    for &(from, to) in &across {
        if part[from] == part[to] {
            circling[part[from]] = true;
        }
    }
    let mut found: Vec<Vec<usize>> = sets
        .into_iter()
        .zip(circling)
        .filter(|(_, circling)| *circling)
        .map(|(mut set, _)| {
            set.sort_unstable();
            let named: Vec<usize> = set
                .iter()
                .copied()
                .filter(|&at| !crossing(&view.nodes[at]))
                .collect();
            if named.is_empty() { set } else { named }
        })
        .collect();
    found.sort_unstable_by_key(|set| set[0]);
    found
        .into_iter()
        .map(|set| {
            set.into_iter()
                .map(|at| view.nodes[at].id.clone())
                .collect()
        })
        .collect()
}

/// AF-GSN-019 (and W68's refusal, AF-EDIT-076): whether a module reference
/// held where `from` is, `from` being the reference itself or the argument
/// package it goes into, would name an argument it is part of by naming the
/// package `module` (§1:4.3.7): `module` is `from` or holds it, at any
/// depth, or a module reference held in `module`, at any depth, names a
/// package that is or does, and so on. Each package is followed once, so a
/// cycle of references that does not come back ends. A module reference is
/// read here as R27 reads one, however a line reaches it, by either join.
pub fn refers_back(document: &Document, from: &str, module: &str) -> bool {
    References::of(document).back(from, module)
}

/// Whether the element `id` is held, at any depth, in the package `module`.
pub fn within(document: &Document, id: &str, module: &str) -> bool {
    let mut holder = document.get(id).and_then(|element| element.parent());
    while let Some(container) = holder {
        if container.id().as_str() == module {
            return true;
        }
        holder = container.parent();
    }
    false
}

/// AF-GSN-016: whether a module keeps the element `away` repeats from being
/// cited where the away element `node` is
/// ([`crate::interfaces::Interfaced::withholds`]). One read through an
/// interface citation is published by that interface (R20).
fn not_published(
    interfaced: &crate::interfaces::Interfaced,
    document: &Document,
    node: &Node,
    away: &crate::view::Away,
) -> bool {
    // One of a linked file is that file's to publish: the view, which has
    // both files, says it (SF4).
    if away.file.is_some() {
        return away.unpublished.is_some();
    }
    !through_interface(document, away)
        && interfaced
            .withholds(document, &away.cites, node.module.as_deref())
            .is_some()
}

/// Whether `away` cites an interface's citation, not the element (R20).
pub(crate) fn through_interface(document: &Document, away: &crate::view::Away) -> bool {
    document
        .get(&away.module)
        .is_some_and(|module| module.kind() == SacmKind::ArgumentPackageInterface)
}

/// The away elements AF-GSN-016 reports in `document`, as `view` draws
/// it, in the view's order: each cites what its module's interfaces do not
/// publish. What a proposal that gives a module its first interface tells
/// an agent it narrows (W67; MX16, decided 6 December 2026).
pub fn unpublished(document: &Document, view: &View) -> Vec<String> {
    let interfaced = crate::interfaces::Interfaced::of(document);
    view.nodes
        .iter()
        .filter(|node| {
            // An away element in a contract module is AF-GSN-024's, whose
            // participants a new interface does not narrow alike (CA6).
            node.contract.is_none()
                && node
                    .away
                    .as_ref()
                    .is_some_and(|away| not_published(&interfaced, document, node, away))
        })
        .map(|node| node.id.clone())
        .collect()
}

/// The module identifier (MX5) of the module whose interfaces do not
/// publish what an AF-GSN-016 finding's away element cites
/// ([`crate::interfaces::Interfaced::withholds`]), which may
/// hold the cited element's own package (§1:4.6.5), in the linked file for
/// one read through to it. The problem's `module`.
pub fn unpublished_module(document: &Document, view: &View, finding: &Finding) -> Option<String> {
    Lookup::new(document, view).unpublished_module(finding)
}

/// What AF-GSN-024 lets be cited in a contract module (CA6), found once for
/// many questions: the contract table's resolved references (§2:9.4.2
/// step 3, CA14) are counted as the check counts them.
pub(crate) struct CitedInContract {
    interfaced: crate::interfaces::Interfaced,
}

impl CitedInContract {
    pub(crate) fn new(document: &Document) -> Self {
        CitedInContract {
            interfaced: crate::interfaces::Interfaced::of(document),
        }
    }

    /// Whether what `away` repeats is published by an interface taking
    /// part in the contract module `contract`: what AF-GSN-024 does not
    /// report.
    pub(crate) fn allows(
        &self,
        document: &Document,
        away: &crate::view::Away,
        contract: &str,
    ) -> bool {
        !outside_contract(&self.interfaced, document, away, contract)
    }
}

/// AF-GSN-024: whether the element the away element `away`, held in the
/// contract module `contract`, repeats is published by no interface taking
/// part in the contract (§1:4.7.3; CA6). Published by one when its citation
/// goes through a participant interface (R20), or a citation in a
/// participant interface publishes it (R26). A participant that is an
/// argument package, not an interface (SACM 2.3 §11.5's OCL asks for
/// interfaces), takes part with what its own interface publishes, not
/// what only a module inside it does; with no interface of its own, with any
/// element it holds that no module withholds there.
fn outside_contract(
    interfaced: &crate::interfaces::Interfaced,
    document: &Document,
    away: &crate::view::Away,
    contract: &str,
) -> bool {
    // One read through to a linked file names a module of that file, which
    // no binding of this file can name as a participant: whether a linked
    // module takes part in a contract is not decided (module files plan),
    // so it is not counted as citing what none publishes.
    if away.file.is_some() {
        return false;
    }
    let Some(binding) = document.get(contract) else {
        return false;
    };
    let participants: HashSet<&str> = binding
        .participant_packages()
        .iter()
        .map(|id| id.as_str())
        .collect();
    let through = document.get(&away.module).is_some_and(|module| {
        module.kind() == SacmKind::ArgumentPackageInterface
            && participants.contains(module.id().as_str())
    });
    if through {
        return false;
    }
    let published = crate::interfaces::interface_citations(document, &away.cites)
        .iter()
        .filter_map(|citation| document.get(citation.as_str())?.parent())
        .any(|interface| participants.contains(interface.id().as_str()));
    if published {
        return false;
    }
    !participants.iter().any(|participant| {
        document
            .get(participant)
            .is_some_and(|package| package.kind() == SacmKind::ArgumentPackage)
            && within(document, &away.cites, participant)
            && interfaced.lends(document, &away.cites, participant)
    })
}

/// AF-GSN-011 to 013: the Pattern Extension (pattern plan PT12). Per node
/// that is pattern notation, then per line with a ball that GSN would not
/// draw so. A choice (G5) is not yet read, so not reported. In a pattern
/// file AF-GSN-011 is not raised: §1:3.1.3 is about the delivered argument,
/// which a pattern is not (TP8, R24); the other two are.
fn patterns(document: &Document, view: &View, notation: bool) -> Vec<Finding> {
    let mut findings = Vec::new();
    let mut nodes: HashMap<&str, &Node> = HashMap::with_capacity(view.nodes.len());
    for node in &view.nodes {
        nodes.entry(node.id.as_str()).or_insert(node);
    }
    let known = |id: &str| {
        nodes
            .get(id)
            .copied()
            .filter(|node| node.kind != NodeKind::Neutral)
    };
    // R18 draws a ball on one line only, the one line into its element.
    let balled: HashSet<&str> = view
        .edges
        .iter()
        .filter(|edge| edge.multiplicity.is_some() && !edge.to_relationship)
        .map(|edge| edge.to.as_str())
        .collect();
    // AF-GSN-011: once per node, mark or ball or both, or a choice (§1:3.1.3;
    // PT12). An abstract relationship is no GSN element (R13, AF-VIEW-005).
    for node in &view.nodes {
        if notation
            && node.kind != NodeKind::Neutral
            && (node.uninstantiated
                || balled.contains(node.id.as_str())
                || node.kind == NodeKind::Choice)
        {
            findings.push(Finding {
                rule: Rule::PatternNotation,
                nodes: vec![node.id.clone()],
                relationship: None,
            });
        }
    }
    for edge in &view.edges {
        let Some(ball) = edge.multiplicity.as_ref() else {
            continue;
        };
        // The lower end holds the ball (PT2), whatever is above it, as
        // AF-GSN-011 reports it.
        let Some(lower) = known(&edge.to) else {
            continue;
        };
        let line = || Finding {
            rule: Rule::BallOnInstantiated,
            nodes: vec![edge.from.clone(), edge.to.clone()],
            relationship: Some(edge.relationship.clone()),
        };
        // AF-GSN-012 (PT6): the element below a ball is a class of instances.
        if !lower.uninstantiated {
            findings.push(line());
        }
        // AF-GSN-013 (PT5): a label tag naming a constraint of the element's
        // own is a label; one naming none is the view's (AF-VIEW-018).
        if ball.kind == MultiplicityKind::Optional
            && document
                .get(&edge.to)
                .is_some_and(|element| labelled(element))
        {
            findings.push(Finding {
                rule: Rule::LabelOnHollowBall,
                ..line()
            });
        }
    }
    findings
}

/// Whether `element` has a label tag (R18) naming one of its own
/// implementation constraints.
fn labelled(element: sacm::model::SacmElement<'_>) -> bool {
    let first = |text: Option<&sacm::model::MultiLangString>| {
        text.and_then(|text| text.values().first())
            .and_then(|value| value.content())
            .map(str::to_owned)
    };
    element
        .tagged_values()
        .filter(|tag| first(tag.key()).as_deref() == Some(MULTIPLICITY_LABEL_KEY))
        .filter_map(|tag| first(tag.content()))
        .any(|named| {
            element
                .implementation_constraints()
                .any(|constraint| constraint.id().as_str() == named)
        })
}

/// What of the away element `node`'s own text differs from the element it
/// cites (AF-GSN-015; GSN v3 Table 1:4-1, MX4), in the order identifier,
/// name, statement: each text it gives, one that reads as something once
/// trimmed, that is not the cited element's, trimmed. Its identifier is its
/// `assuranceForge.gsn.identifier` tag, against the cited element's (T1);
/// its name against the name the view draws on it, the cited one's (T2);
/// each value of its first statement against the cited statement as the
/// view draws it in that value's language (T3), so the check is the same
/// whatever language is shown. A cited term context's texts are its
/// term's where it has none of its own (T4), as the view draws them. Empty for
/// a node that is no away element, and for one that gives no text, as the
/// editor writes it (W60).
pub fn differing_texts(document: &Document, node: &Node) -> Vec<OwnText> {
    let Some(away) = node.away.as_ref() else {
        return Vec::new();
    };
    if away.file.is_some() {
        return away.differs.clone();
    }
    let (Some(own), Some(cited)) = (document.get(&node.id), document.get(&away.cites)) else {
        return Vec::new();
    };
    differing(document, own, document, cited, node)
}

/// Which texts of `own`, an away element of `document`, differ from those
/// drawn on `node` and from `cited`'s statement in `cited_in`: this
/// document, or the linked file it is read through to (module files plan
/// SF3).
pub(crate) fn differing(
    document: &Document,
    own: SacmElement<'_>,
    cited_in: &Document,
    cited: SacmElement<'_>,
    node: &Node,
) -> Vec<OwnText> {
    let given = |text: Option<&str>| {
        text.map(str::trim)
            .filter(|text| !text.is_empty())
            .map(str::to_owned)
    };
    let name = |element: SacmElement<'_>| given(element.name().and_then(|name| name.content()));
    let mut differs = Vec::new();
    // The view draws the cited identifier (T1) on the away node.
    if given(tagged_value(own, GSN_IDENTIFIER_KEY))
        .is_some_and(|identifier| identifier != node.identifier.trim())
    {
        differs.push(OwnText::Identifier);
    }
    // The name drawn is the cited element's, a term context's term's
    // label where it has none (T4), the same in every language.
    if name(own).is_some_and(|text| Some(text) != given(node.name.as_deref())) {
        differs.push(OwnText::Name);
    }
    let values = |element: SacmElement<'_>| {
        element
            .descriptions()
            .next()
            .and_then(|description| description.content())
            .map(|content| content.values().to_vec())
            .unwrap_or_default()
    };
    let statement_differs = values(own).iter().any(|value| {
        given(af_terms::text::value_text(document, value)).is_some_and(|text| {
            let language = value.lang().unwrap_or_default();
            let (_, drawn, _) = drawn_texts(cited_in, cited, node.kind, language);
            given(drawn.as_deref()) != Some(text)
        })
    });
    if statement_differs {
        differs.push(OwnText::Statement);
    }
    differs
}

/// A Solution, Context, Assumption or Justification: nothing goes under it.
fn is_leaf(kind: NodeKind) -> bool {
    matches!(
        kind,
        NodeKind::Solution | NodeKind::Context | NodeKind::Assumption | NodeKind::Justification
    )
}

/// What `InContextOf` may point at.
fn is_contextual(kind: NodeKind) -> bool {
    matches!(
        kind,
        NodeKind::Context | NodeKind::Assumption | NodeKind::Justification
    )
}

/// The sets of nodes that support each other in a circle: the strongly
/// connected parts of the `SupportedBy` graph with more than one node, or one
/// node that supports itself. Each set in document order, the sets in the
/// document order of their first node.
fn cycles(view: &View) -> Vec<Vec<String>> {
    let index: HashMap<&str, usize> = view
        .nodes
        .iter()
        .enumerate()
        .map(|(at, node)| (node.id.as_str(), at))
        .collect();
    let count = view.nodes.len();
    let mut next: Vec<Vec<usize>> = vec![Vec::new(); count];
    let mut looped = vec![false; count];
    for edge in &view.edges {
        if edge.kind != EdgeKind::SupportedBy {
            continue;
        }
        if let (Some(&from), Some(&to)) =
            (index.get(edge.from.as_str()), index.get(edge.to.as_str()))
        {
            if from == to {
                looped[from] = true;
            }
            next[from].push(to);
        }
    }
    let mut sets: Vec<Vec<usize>> = strongly_connected(&next)
        .into_iter()
        .filter(|set| set.len() > 1 || looped[set[0]])
        .map(|mut set| {
            set.sort_unstable();
            set
        })
        .collect();
    sets.sort_unstable_by_key(|set| set[0]);
    sets.into_iter()
        .map(|set| {
            set.into_iter()
                .map(|at| view.nodes[at].id.clone())
                .collect()
        })
        .collect()
}

/// Tarjan's strongly connected components, without recursion: a large case
/// must not overflow the stack. Each comes after those it leads to.
pub(crate) fn strongly_connected(next: &[Vec<usize>]) -> Vec<Vec<usize>> {
    const UNSEEN: usize = usize::MAX;
    let count = next.len();
    let mut order = vec![UNSEEN; count];
    let mut low = vec![0; count];
    let mut on_stack = vec![false; count];
    let mut stack: Vec<usize> = Vec::new();
    let mut sets = Vec::new();
    let mut counter = 0;
    for start in 0..count {
        if order[start] != UNSEEN {
            continue;
        }
        // (node, the next of its successors to look at)
        let mut path: Vec<(usize, usize)> = vec![(start, 0)];
        order[start] = counter;
        low[start] = counter;
        counter += 1;
        stack.push(start);
        on_stack[start] = true;
        while let Some(&mut (node, ref mut at)) = path.last_mut() {
            if let Some(&successor) = next[node].get(*at) {
                *at += 1;
                if order[successor] == UNSEEN {
                    order[successor] = counter;
                    low[successor] = counter;
                    counter += 1;
                    stack.push(successor);
                    on_stack[successor] = true;
                    path.push((successor, 0));
                } else if on_stack[successor] {
                    low[node] = low[node].min(order[successor]);
                }
                continue;
            }
            path.pop();
            if let Some(&(parent, _)) = path.last() {
                low[parent] = low[parent].min(low[node]);
            }
            if low[node] == order[node] {
                let mut set = Vec::new();
                while let Some(member) = stack.pop() {
                    on_stack[member] = false;
                    set.push(member);
                    if member == node {
                        break;
                    }
                }
                sets.push(set);
            }
        }
    }
    sets
}
