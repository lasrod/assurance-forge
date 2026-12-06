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
//! it publishes (§1:4.7.3).

use std::collections::{HashMap, HashSet};

use sacm::model::{Document, ElementKind as SacmKind, ReferenceEnd, SacmElement};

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
    /// line into it carries a ball of multiplicity or optionality (GSN v3
    /// §1:3.1.3). Information.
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
    pub const ALL: [Rule; 24] = [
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
            | Rule::AwayOutsideContract => "GSN3-MOD-003",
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
            | Rule::AwayOutsideContract => Severity::Warning,
            Rule::PatternNotation => Severity::Info,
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
    /// the arrow leaves and the one it points at; for a cycle or a shared
    /// identifier, every node, in document order.
    pub nodes: Vec<String>,
    /// The SACM id of the relationship it is about, if it is about one.
    pub relationship: Option<String>,
}

impl Finding {
    /// The requirement it enforces, `view` being the view it was found in:
    /// its rule's ([`Rule::requirement`]), except that an away rule names
    /// the requirement of the kind of away element it is about, its first
    /// node (GSN v3 Table 1:4-1): GSN3-MOD-003 to 007 for an away goal,
    /// solution, context, assumption and justification.
    pub fn requirement(&self, view: &View) -> &'static str {
        if matches!(
            self.rule,
            Rule::ReferenceDeveloped | Rule::ReferenceInContract
        ) {
            let contract = self
                .nodes
                .first()
                .and_then(|id| view.nodes.iter().find(|node| node.id == *id))
                .is_some_and(|node| node.kind == NodeKind::ContractReference);
            return if contract {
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
        ) {
            return self.rule.requirement();
        }
        let kind = self
            .nodes
            .first()
            .and_then(|id| view.nodes.iter().find(|node| node.id == *id))
            .map(|node| node.kind);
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
/// then cycles, each in document order.
pub fn check(document: &Document, view: &View) -> Vec<Finding> {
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
    let elements: HashMap<&str, sacm::model::SacmElement<'_>> = document
        .elements()
        .map(|element| (element.id().as_str(), element))
        .collect();
    let mut seen: HashSet<&str> = HashSet::new();
    for edge in &view.edges {
        if edge.kind != EdgeKind::SupportedBy || !seen.insert(edge.relationship.as_str()) {
            continue;
        }
        let Some(relationship) = elements.get(edge.relationship.as_str()).filter(|element| {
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
            // nothing is reported at a neutral node.
            let is_strategy = elements
                .get(end.as_str())
                .is_some_and(|element| element.kind() == SacmKind::ArgumentReasoning)
                && kind(end.as_str()) == NodeKind::Strategy;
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
        if node.kind == NodeKind::Strategy && !supports.contains(node.id.as_str()) {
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
    for node in view.nodes.iter().filter(|node| {
        node.kind != NodeKind::Neutral && node.away.is_none() && node.reference.is_none()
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

    findings.extend(patterns(document, view));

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

    // AF-GSN-016: once per away element citing what its module's
    // interfaces do not publish (§2:9.6.7, MX16).
    let interfaced = crate::interfaces::Interfaced::of(document);
    let public: HashMap<&str, bool> = view
        .nodes
        .iter()
        .map(|node| (node.id.as_str(), node.public))
        .collect();
    // AF-GSN-024 in its place in a contract module (§1:4.7.3, CA6).
    for node in &view.nodes {
        let Some(away) = &node.away else {
            continue;
        };
        let rule = match &node.contract {
            None => not_published(&public, &interfaced, document, away)
                .then_some(Rule::AwayNotPublished),
            Some(contract) => outside_contract(&public, &interfaced, document, away, contract)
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
        if refers_back(document, &node.id, &reference.names) {
            findings.push(Finding {
                rule: Rule::ReferenceToOwnModule,
                nodes: vec![node.id.clone()],
                relationship: None,
            });
        }
    }

    // AF-GSN-001: cycles of support (P4).
    findings.extend(cycles(view).into_iter().map(|nodes| Finding {
        rule: Rule::Cycle,
        nodes,
        relationship: None,
    }));
    findings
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
    let references: Vec<(&str, &str)> = document
        .elements()
        .filter(|element| {
            element.kind() == SacmKind::ArtifactReference
                && element
                    .hrefs(ReferenceEnd::ReferencedArtifactElement)
                    .is_empty()
        })
        .filter_map(|element| {
            let [named] = element.references(ReferenceEnd::ReferencedArtifactElement) else {
                return None;
            };
            document
                .get(named.as_str())
                .filter(|named| named.kind() == SacmKind::ArgumentPackage)
                .map(|named| (element.id().as_str(), named.id().as_str()))
        })
        .collect();
    let mut followed: HashSet<&str> = HashSet::from([module]);
    let mut stack: Vec<&str> = vec![module];
    while let Some(at) = stack.pop() {
        if at == from || within(document, from, at) {
            return true;
        }
        for (reference, named) in &references {
            if within(document, reference, at) && followed.insert(named) {
                stack.push(named);
            }
        }
    }
    false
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

/// AF-GSN-016: whether the element `away` repeats is in a module an
/// interface implements, and no interface publishes it (R26). One read
/// through an interface citation is published by it (R20).
fn not_published(
    public: &HashMap<&str, bool>,
    interfaced: &crate::interfaces::Interfaced,
    document: &Document,
    away: &crate::view::Away,
) -> bool {
    !public.get(away.cites.as_str()).copied().unwrap_or(false)
        && interfaced.holds(document, &away.cites)
}

/// The away elements AF-GSN-016 reports in `document`, as `view` draws
/// it, in the view's order: each cites what its module's interfaces do not
/// publish. What a proposal that gives a module its first interface tells
/// an agent it narrows (W67; MX16, decided 6 December 2026).
pub fn unpublished(document: &Document, view: &View) -> Vec<String> {
    let interfaced = crate::interfaces::Interfaced::of(document);
    let public: HashMap<&str, bool> = view
        .nodes
        .iter()
        .map(|node| (node.id.as_str(), node.public))
        .collect();
    view.nodes
        .iter()
        .filter(|node| {
            // An away element in a contract module is AF-GSN-024's, whose
            // participants a new interface does not narrow alike (CA6).
            node.contract.is_none()
                && node
                    .away
                    .as_ref()
                    .is_some_and(|away| not_published(&public, &interfaced, document, away))
        })
        .map(|node| node.id.clone())
        .collect()
}

/// The module identifier (MX5) of the module whose interfaces do not
/// publish what an AF-GSN-016 finding's away element cites: the nearest
/// argument package holding it that an interface implements, which may
/// hold the cited element's own package (§1:4.6.5). The problem's
/// `module`.
pub fn unpublished_module(document: &Document, view: &View, finding: &Finding) -> Option<String> {
    let away = finding
        .nodes
        .first()
        .and_then(|id| view.nodes.iter().find(|node| node.id == *id))
        .and_then(|node| node.away.as_ref())?;
    let module = crate::interfaces::Interfaced::of(document).module(document, &away.cites)?;
    crate::view::module_identifier(document, &module)
}

/// AF-GSN-024: whether the element the away element `away`, held in the
/// contract module `contract`, repeats is published by no interface taking
/// part in the contract (§1:4.7.3; CA6). Published by one when its citation
/// goes through a participant interface (R20), or a citation in a
/// participant interface publishes it (R26). A participant that is an
/// argument package, not an interface (SACM 2.3 §11.5's OCL asks for
/// interfaces), takes part with what AF-GSN-016 lets be cited of it: any
/// element it holds when it has no interface, else what an interface
/// publishes.
fn outside_contract(
    public: &HashMap<&str, bool>,
    interfaced: &crate::interfaces::Interfaced,
    document: &Document,
    away: &crate::view::Away,
    contract: &str,
) -> bool {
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
    let held = participants.iter().any(|participant| {
        document
            .get(participant)
            .is_some_and(|package| package.kind() == SacmKind::ArgumentPackage)
            && within(document, &away.cites, participant)
    });
    !(held && !not_published(public, interfaced, document, away))
}

/// AF-GSN-011 to 013: the Pattern Extension (pattern plan PT12). Per node
/// that is pattern notation, then per line with a ball that GSN would not
/// draw so. A choice (G5) is not yet read, so not reported. In a pattern
/// file AF-GSN-011 is not raised: §1:3.1.3 is about the delivered argument,
/// which a pattern is not (TP8, R24); the other two are.
fn patterns(document: &Document, view: &View) -> Vec<Finding> {
    let mut findings = Vec::new();
    let notation = !crate::pattern::is_pattern(document);
    let known = |id: &str| {
        view.nodes
            .iter()
            .find(|node| node.id == id)
            .filter(|node| node.kind != NodeKind::Neutral)
    };
    // R18 draws a ball on one line only, the one line into its element.
    let balled: HashSet<&str> = view
        .edges
        .iter()
        .filter(|edge| edge.multiplicity.is_some() && !edge.to_relationship)
        .map(|edge| edge.to.as_str())
        .collect();
    // AF-GSN-011: once per node, mark or ball or both (§1:3.1.3). An
    // abstract relationship is no GSN element (R13, AF-VIEW-005).
    for node in &view.nodes {
        if notation
            && node.kind != NodeKind::Neutral
            && (node.uninstantiated || balled.contains(node.id.as_str()))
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
    let (Some(own), Some(cited)) = (document.get(&node.id), document.get(&away.cites)) else {
        return Vec::new();
    };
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
            let (_, drawn, _) = drawn_texts(document, cited, node.kind, language);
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
/// must not overflow the stack.
fn strongly_connected(next: &[Vec<usize>]) -> Vec<Vec<usize>> {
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
