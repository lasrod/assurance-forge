//! A pattern's parameters, and the checks of a pattern file (pattern
//! templates plan, TP5 to TP8; R34 of `docs/standards/sacm-gsn-mapping.md`).
//!
//! A parameter is a token in curly brackets (GSN v3 Table 1:3-2; TP6) that
//! a node's texts use: its name, its statement in every language, and the
//! label of the solid ball on the line into it. A pattern declares each by
//! an abstract `Term` (SACM 2.3 §10.11: abstract terms "can be considered
//! placeholders for concrete terms") whose `value` is the token, braces and
//! all, and whose definition (W41) says what the parameter means (TP5):
//! [`af_terms::is_parameter`]. [`commands::declare_parameter`] declares one
//! (W79).
//!
//! [`check`] lists what is wrong with a pattern file's own form (TP8, the
//! plan's checks): a token no parameter declares (AF-GSN-027), a parameter
//! no text uses (AF-GSN-028), a token in an element that is not
//! uninstantiated (AF-GSN-029), a top that is not exactly one Goal
//! (AF-GSN-030), no identifier or no version (AF-GSN-031), and no intent,
//! applicability or consequences (AF-GSN-032). In a case its tokens are
//! plain text, but for one left in an instance of a pattern element whose
//! pattern declares it (AF-GSN-033, T5): a parameter left unfilled.
//!
//! [`commands::declare_parameter`]: crate::commands::declare_parameter

use std::collections::{HashMap, HashSet};

use sacm::model::{Document, ElementKind as SacmKind, SacmElement};

use af_terms::text::{in_language, value_text};
use af_terms::tokens::tokens;

use crate::pattern::{PatternTopic, is_pattern, pattern_text};
use crate::view::{EdgeKind, MULTIPLICITY_LABEL_KEY, Node, NodeKind, View};

/// A parameter the pattern declares (TP5, R34).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Parameter {
    /// The SACM id of the abstract `Term` that declares it.
    pub id: String,
    /// Its token, braces and all: the term's `value`.
    pub token: String,
    /// What it means: the term's definition, in the language read (T3);
    /// `None` when it has none.
    pub definition: Option<String>,
}

/// The parameters `document` declares, in document order, their definitions
/// read in `language` (TP5). A file's every abstract `Term` whose value is a
/// token; in a pattern file, every package is the pattern's.
pub fn parameters(document: &Document, language: &str) -> Vec<Parameter> {
    document
        .elements()
        .filter(|element| af_terms::is_parameter(*element))
        .filter_map(|element| {
            let term = af_terms::term(document, element, language)?;
            Some(Parameter {
                id: term.id,
                token: term.value,
                definition: term.definition.filter(|text| !text.trim().is_empty()),
            })
        })
        .collect()
}

/// The tokens the texts of the element `id` use, each once, in the order
/// found (TP5): its name, each value of each statement in every language,
/// and each value of the implementation constraint its ball's label tag
/// names (R18). Empty when it names no element.
pub fn node_tokens(document: &Document, id: &str) -> Vec<String> {
    texts_tokens(document, id, true)
}

/// The tokens of the element `id`'s own texts, its name and each value of
/// each statement, as [`node_tokens`] reads them, without its ball's label:
/// what needs its uninstantiated mark when its ball goes (W91).
pub fn own_tokens(document: &Document, id: &str) -> Vec<String> {
    texts_tokens(document, id, false)
}

/// The tokens the descriptions of the relationship `id` use (W109), each
/// once, in the order found: the texts of a line, which a use builds with
/// their tokens replaced (W81). Its name is no text of the argument.
pub fn line_tokens(document: &Document, id: &str) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    // Looked up, as in `texts_tokens`.
    let mut seen: HashSet<&str> = HashSet::new();
    let values = document
        .get(id)
        .into_iter()
        .flat_map(SacmElement::descriptions)
        .filter_map(SacmElement::content)
        .flat_map(|content| content.values());
    for token in values
        .filter_map(|value| value_text(document, value))
        .flat_map(tokens)
    {
        if seen.insert(token) {
            found.push(token.to_owned());
        }
    }
    found
}

/// [`node_tokens`], with its ball's label when `label`.
fn texts_tokens(document: &Document, id: &str, label: bool) -> Vec<String> {
    let Some(element) = document.get(id) else {
        return Vec::new();
    };
    let mut found: Vec<String> = Vec::new();
    // Looked up, not searched for in `found`: a text may hold very many.
    let mut seen: HashSet<&str> = HashSet::new();
    let mut add = |text| {
        for token in tokens(text) {
            if seen.insert(token) {
                found.push(token.to_owned());
            }
        }
    };
    if let Some(name) = element.name().and_then(|name| name.content()) {
        add(name);
    }
    for description in element.descriptions() {
        for value in description.content().into_iter().flat_map(|c| c.values()) {
            if let Some(text) = value_text(document, value) {
                add(text);
            }
        }
    }
    for constraint in labels(element).into_iter().filter(|_| label) {
        for value in constraint.content().into_iter().flat_map(|c| c.values()) {
            if let Some(text) = value_text(document, value) {
                add(text);
            }
        }
    }
    found
}

/// The implementation constraints of `element` its ball's label tags name
/// (R18), each once.
fn labels(element: SacmElement<'_>) -> Vec<SacmElement<'_>> {
    let named: HashSet<&str> = element
        .tagged_values()
        .filter(|tag| {
            tag.key()
                .and_then(|key| key.values().first())
                .and_then(|value| value.content())
                == Some(MULTIPLICITY_LABEL_KEY)
        })
        .filter_map(|tag| tag.content()?.values().first()?.content())
        .collect();
    element
        .implementation_constraints()
        .filter(|constraint| named.contains(constraint.id().as_str()))
        .collect()
}

/// The nodes whose texts are their own: not an away element, whose texts
/// are the cited element's (R19), nor a module or contract reference, whose
/// identifier is what it names (R27, R28).
fn own_texts(node: &Node) -> bool {
    node.away.is_none() && node.reference.is_none()
}

/// Each token the nodes of `view`, the view of `document`, use, with the
/// SACM ids of the nodes that use it, in the order first used (TP5): its
/// nodes, then the claims its ACPs show as their description (R17), whose
/// text is drawn and edited as a node's is, then its lines, by the id of
/// their relationship, whose description may use one too (W109, #1770).
pub fn token_uses(document: &Document, view: &View) -> Vec<(String, Vec<String>)> {
    let mut uses: Vec<(String, Vec<String>)> = Vec::new();
    // Where each token is in `uses`.
    let mut places: HashMap<String, usize> = HashMap::new();
    let mut seen: HashSet<&str> = HashSet::new();
    let mut add = |id: &str, used: Vec<String>| {
        for token in used {
            match places.get(&token) {
                Some(at) => uses[*at].1.push(id.to_owned()),
                None => {
                    places.insert(token.clone(), uses.len());
                    uses.push((token, vec![id.to_owned()]));
                }
            }
        }
    };
    let texts = view.nodes.iter().chain(&view.descriptions);
    for node in texts.filter(|node| own_texts(node)) {
        if seen.insert(node.id.as_str()) {
            add(&node.id, node_tokens(document, &node.id));
        }
    }
    for edge in &view.edges {
        if seen.insert(edge.relationship.as_str()) {
            add(
                &edge.relationship,
                line_tokens(document, &edge.relationship),
            );
        }
    }
    uses
}

/// A check of a pattern file (TP8).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PatternRule {
    /// AF-GSN-027: a token no parameter declares (TP5). Repaired by
    /// declaring it (W79).
    UndeclaredToken,
    /// AF-GSN-028: a parameter no text uses (TP5). Repaired by removing it
    /// (W43).
    UnusedParameter,
    /// AF-GSN-029: a token in an element that is not uninstantiated: Table
    /// 1:3-2's token is what an uninstantiated element instantiates, and a
    /// concrete element is copied as it is (TP12), its token with it.
    /// Repaired by marking it (W54).
    TokenOnConcrete,
    /// AF-GSN-030: the pattern's top is not exactly one Goal, which Use
    /// pattern… builds from (TP10).
    TopNotOneGoal,
    /// AF-GSN-031: no identifier, or no version (TP3): a copy of a pattern
    /// in a case is told apart by both (TP14).
    NotIdentified,
    /// AF-GSN-032: no intent, applicability or consequences: §1:3.4.1 says
    /// a pattern "should" have its description, and §1:3.4.9's consequences
    /// say what work remains.
    NotDescribed,
    /// AF-GSN-033, in a case (T5): a concrete element whose `abstractForm`
    /// names an element of a pattern package (W81, R36) still holds a token
    /// that pattern declares: a parameter left unfilled (the plan's
    /// direction, item 2), where §1:3.1.3 asks the delivered argument to
    /// hold every pattern element "removed, or instantiated". No repair:
    /// the value is the author's.
    TokenInInstance,
}

impl PatternRule {
    /// Every rule, in the order of their codes.
    pub const ALL: [PatternRule; 7] = [
        PatternRule::UndeclaredToken,
        PatternRule::UnusedParameter,
        PatternRule::TokenOnConcrete,
        PatternRule::TopNotOneGoal,
        PatternRule::NotIdentified,
        PatternRule::NotDescribed,
        PatternRule::TokenInInstance,
    ];

    /// The code, such as `AF-GSN-027`.
    pub fn code(self) -> &'static str {
        match self {
            PatternRule::UndeclaredToken => "AF-GSN-027",
            PatternRule::UnusedParameter => "AF-GSN-028",
            PatternRule::TokenOnConcrete => "AF-GSN-029",
            PatternRule::TopNotOneGoal => "AF-GSN-030",
            PatternRule::NotIdentified => "AF-GSN-031",
            PatternRule::NotDescribed => "AF-GSN-032",
            PatternRule::TokenInInstance => "AF-GSN-033",
        }
    }

    /// The requirement it enforces, as
    /// `docs/reference/cpp-gsn-v3-conformance-matrix.md` names it: the
    /// uninstantiated decorator (GSN3-PAT-001), whose token Table 1:3-2
    /// gives; the pattern argument (GSN3-PAT-007); the pattern definition
    /// and its identifier (GSN3-PAT-009, §1:3.4); and, for a token left in
    /// an instance, the delivered argument's (GSN3-PAT-014, §1:3.1.3), as
    /// AF-GSN-011 names it.
    pub fn requirement(self) -> &'static str {
        match self {
            PatternRule::TokenInInstance => "GSN3-PAT-014",
            PatternRule::TokenOnConcrete => "GSN3-PAT-001",
            PatternRule::UndeclaredToken
            | PatternRule::UnusedParameter
            | PatternRule::TopNotOneGoal => "GSN3-PAT-007",
            PatternRule::NotIdentified | PatternRule::NotDescribed => "GSN3-PAT-009",
        }
    }

    /// Whether it is a warning; else information (the plan's checks): only
    /// a missing part of the description is, as §1:3.4.1 says "should".
    pub fn is_warning(self) -> bool {
        self != PatternRule::NotDescribed
    }
}

/// One place a pattern file breaks a [`PatternRule`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PatternFinding {
    pub rule: PatternRule,
    /// The SACM ids it is about, the first the one to show: the nodes that
    /// use the token, an ACP's description or a line, by its relationship,
    /// among them (AF-GSN-027), the parameter's term (AF-GSN-028), the node
    /// (AF-GSN-029), the node, the description or the line (AF-GSN-033), the
    /// tops (AF-GSN-030); none for the pattern's own identifier and description (AF-GSN-031, AF-GSN-032).
    pub elements: Vec<String>,
    /// The value its words take, by name: `token` (AF-GSN-027, 028),
    /// `tokens`, separated by spaces (AF-GSN-029, AF-GSN-033), or `topic`, the
    /// [`PatternTopic`] missing as Pattern Properties names it (AF-GSN-031,
    /// 032). `None` for AF-GSN-030, whose count is its elements'.
    pub argument: Option<(&'static str, String)>,
}

/// The topics a pattern file is checked for, with their names.
const IDENTIFIED: [(PatternTopic, &str); 2] = [
    (PatternTopic::Identifier, "identifier"),
    (PatternTopic::Version, "version"),
];
const DESCRIBED: [(PatternTopic, &str); 3] = [
    (PatternTopic::Intent, "intent"),
    (PatternTopic::Applicability, "applicability"),
    (PatternTopic::Consequences, "consequences"),
];

/// What is wrong with the pattern file `document`, whose view is `view`
/// (TP8): its tokens in the order first used, its parameters in document
/// order, its nodes in the view's, then its top, its identifier and version
/// and its description. In a case, only the tokens left in its instances
/// ([`tokens_left`]).
pub fn check(document: &Document, view: &View) -> Vec<PatternFinding> {
    if !is_pattern(document) {
        return tokens_left(document, view);
    }
    let mut findings = Vec::new();
    let declared = parameters(document, af_terms::text::DEFAULT_LANGUAGE);
    let uses = token_uses(document, view);
    let declares: HashSet<&str> = declared.iter().map(|each| each.token.as_str()).collect();
    let used: HashSet<&str> = uses.iter().map(|(token, _)| token.as_str()).collect();
    for (token, nodes) in &uses {
        if !declares.contains(token.as_str()) {
            findings.push(PatternFinding {
                rule: PatternRule::UndeclaredToken,
                elements: nodes.clone(),
                argument: Some(("token", token.clone())),
            });
        }
    }
    for parameter in &declared {
        if !used.contains(parameter.token.as_str()) {
            findings.push(PatternFinding {
                rule: PatternRule::UnusedParameter,
                elements: vec![parameter.id.clone()],
                argument: Some(("token", parameter.token.clone())),
            });
        }
    }
    // Nodes only: a claim an ACP shows as its description (R17) takes no
    // uninstantiated mark (W54 marks a node), so it is not asked for one.
    let mut seen: HashSet<&str> = HashSet::new();
    for node in view.nodes.iter().filter(|node| own_texts(node)) {
        if node.uninstantiated || !seen.insert(node.id.as_str()) {
            continue;
        }
        let used = node_tokens(document, &node.id);
        if !used.is_empty() {
            findings.push(PatternFinding {
                rule: PatternRule::TokenOnConcrete,
                elements: vec![node.id.clone()],
                argument: Some(("tokens", used.join(" "))),
            });
        }
    }
    let tops = tops(view);
    let one_goal = matches!(tops.as_slice(), [top] if view
        .nodes
        .iter()
        .any(|node| node.id == *top && node.kind == NodeKind::Goal));
    if !one_goal {
        findings.push(PatternFinding {
            rule: PatternRule::TopNotOneGoal,
            elements: tops,
            argument: None,
        });
    }
    // Read in any language: a topic held in one is there (T3 falls back).
    let missing = |topic| pattern_text(document, topic, af_terms::text::DEFAULT_LANGUAGE).is_none();
    for (rule, topics) in [
        (PatternRule::NotIdentified, &IDENTIFIED[..]),
        (PatternRule::NotDescribed, &DESCRIBED[..]),
    ] {
        for (topic, name) in topics {
            if missing(*topic) {
                findings.push(PatternFinding {
                    rule,
                    elements: Vec::new(),
                    argument: Some(("topic", (*name).to_owned())),
                });
            }
        }
    }
    findings
}

/// AF-GSN-033 (T5): each node of `view`, the view of the case `document`,
/// that is an instance of an element of a pattern package (R36) and whose
/// texts, as [`node_tokens`] reads them, still hold a token a parameter of
/// that package declares, an ACP's description (R17) among them, then each
/// line one of whose ends is such an instance and whose description does
/// (#1770); in the view's order, its argument `tokens` those tokens in the
/// order used. A token no parameter of that pattern declares is plain text,
/// as any other in a case.
pub fn tokens_left(document: &Document, view: &View) -> Vec<PatternFinding> {
    let mut declared: HashMap<String, HashSet<String>> = HashMap::new();
    let mut seen: HashSet<&str> = HashSet::new();
    let mut findings = Vec::new();
    // Those of `used`, the tokens of `element`, that a pattern one of
    // `instances` is of declares.
    let mut find = |element: &str, instances: &[&str], used: Vec<String>| {
        let mut left: HashSet<String> = HashSet::new();
        for instance in instances {
            let Some((package, _)) = crate::pattern::instantiated(document, instance) else {
                continue;
            };
            let tokens = declared
                .entry(package.id().as_str().to_owned())
                .or_insert_with(|| {
                    std::iter::once(package)
                        .chain(package.descendants().map(|(held, _)| held))
                        .filter(|element| af_terms::is_parameter(*element))
                        .filter_map(|element| element.value().map(str::to_owned))
                        .collect()
                });
            left.extend(used.iter().filter(|token| tokens.contains(*token)).cloned());
        }
        let left: Vec<String> = used
            .into_iter()
            .filter(|token| left.contains(token))
            .collect();
        if !left.is_empty() {
            findings.push(PatternFinding {
                rule: PatternRule::TokenInInstance,
                elements: vec![element.to_owned()],
                argument: Some(("tokens", left.join(" "))),
            });
        }
    };
    let texts = view.nodes.iter().chain(&view.descriptions);
    for node in texts.filter(|node| own_texts(node)) {
        if seen.insert(node.id.as_str()) {
            find(&node.id, &[&node.id], node_tokens(document, &node.id));
        }
    }
    // The ends of each relationship, in one pass: it may be drawn as several
    // lines.
    let mut lines: Vec<(&str, Vec<&str>)> = Vec::new();
    let mut places: HashMap<&str, usize> = HashMap::new();
    for edge in &view.edges {
        let at = *places.entry(&edge.relationship).or_insert_with(|| {
            lines.push((&edge.relationship, Vec::new()));
            lines.len() - 1
        });
        lines[at].1.extend([edge.from.as_str(), edge.to.as_str()]);
    }
    for (relationship, ends) in lines {
        let used = line_tokens(document, relationship);
        if !used.is_empty() {
            find(relationship, &ends, used);
        }
    }
    findings
}

/// The tops of the pattern's main module in `view`, in its order, each
/// once: the nodes of the module its first node is held in that no line
/// reaches, and that challenge nothing, since a challenge stands beside
/// what it challenges (E5). A cited line (E9) reaches its
/// node as a support or context line does: it is drawn below its
/// conclusion. The main module is the one Use pattern… builds from (TP10);
/// another module, such as an ACP's confidence argument (W34), has a top
/// of its own. So has a confidence argument in the main module (A9, #962):
/// the Claim an ACP names is no top of the pattern's argument, and the
/// module first in the file is not the main one when all it holds is
/// confidence arguments.
pub fn tops(view: &View) -> Vec<String> {
    let reached: HashSet<&str> = view
        .edges
        .iter()
        .filter(|edge| {
            !edge.to_relationship
                && matches!(
                    edge.kind,
                    EdgeKind::SupportedBy | EdgeKind::InContextOf | EdgeKind::Neutral
                )
        })
        .map(|edge| edge.to.as_str())
        .collect();
    let named: HashSet<&str> = view.acps.iter().map(|acp| acp.claim.as_str()).collect();
    let confidence: HashSet<&str> = view
        .confidence
        .iter()
        .map(|node| node.id.as_str())
        .collect();
    let main = view
        .nodes
        .iter()
        .find(|node| !confidence.contains(node.id.as_str()))
        .or(view.nodes.first())
        .map(|node| node.module.as_deref());
    let challenging: HashSet<&str> = view
        .edges
        .iter()
        .filter(|edge| edge.to_relationship || edge.kind == EdgeKind::Challenge)
        .map(|edge| edge.from.as_str())
        .collect();
    let mut seen: HashSet<&str> = HashSet::new();
    view.nodes
        .iter()
        .filter(|node| {
            main == Some(node.module.as_deref())
                && !reached.contains(node.id.as_str())
                && !challenging.contains(node.id.as_str())
                && !named.contains(node.id.as_str())
                && seen.insert(node.id.as_str())
        })
        .map(|node| node.id.clone())
        .collect()
}

/// Whether a text of `document` outside its glossaries uses `token`, as
/// [`tokens_used`] reads them.
pub fn token_used(document: &Document, token: &str) -> bool {
    tokens_used(document).contains(token)
}

/// The tokens the texts of `document` outside its glossaries use: a
/// name, or a value of a description, a tagged value or an implementation
/// constraint, of any element, drawn or not. What a repair that removes a
/// parameter asks before it is offered (AF-GSN-028), beside the check's
/// reading of what the view draws.
pub(crate) fn tokens_used(document: &Document) -> HashSet<&str> {
    let in_glossary = |element: SacmElement<'_>| {
        std::iter::successors(Some(element), |each| each.parent())
            .any(|each| each.kind() == SacmKind::TerminologyPackage)
    };
    document
        .elements()
        .filter(|element| !in_glossary(*element))
        .flat_map(|element| {
            let name = element.name().and_then(|name| name.content());
            let values = element
                .content()
                .into_iter()
                .flat_map(|content| content.values())
                .filter_map(|value| value_text(document, value));
            name.into_iter().chain(values).flat_map(tokens)
        })
        .collect()
}

/// The definition of the parameter written `token` in `document`, read in
/// `language`, and the SACM id of its term: what an agent's `element` says
/// of each token of a node (TP18). `None` when no parameter declares it.
pub fn declared(document: &Document, token: &str, language: &str) -> Option<Parameter> {
    let element = document
        .elements()
        .find(|element| af_terms::is_parameter(*element) && element.value() == Some(token))?;
    let definition = element
        .descriptions()
        .next()
        .and_then(|description| description.content())
        .and_then(|content| in_language(document, content.values(), language))
        .filter(|text| !text.trim().is_empty())
        .map(str::to_owned);
    Some(Parameter {
        id: element.id().as_str().to_owned(),
        token: token.to_owned(),
        definition,
    })
}

/// One row of a pattern's parameters as Pattern Properties lists them
/// (TP5): a token its texts use, with the parameter that declares it if
/// any, or a parameter no text uses.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Listed {
    /// The token, braces and all.
    pub token: String,
    /// The parameter that declares it; `None` when none does (AF-GSN-027).
    pub parameter: Option<Parameter>,
    /// The SACM ids of the nodes whose texts use it, an ACP's description
    /// or a line, by its relationship, among them, in the view's order;
    /// empty for a parameter no text uses (AF-GSN-028).
    pub nodes: Vec<String>,
}

/// The parameters of the pattern `document`, whose view is `view`, as
/// Pattern Properties lists them, their definitions in `language`: each
/// token in the order its texts first use it, declared or not, then each
/// parameter no text uses, in document order. A token two parameters
/// declare is the first's (AF-GLOS-001 says the two are written alike).
pub fn listed(document: &Document, view: &View, language: &str) -> Vec<Listed> {
    let declared = parameters(document, language);
    let mut first: HashMap<&str, &Parameter> = HashMap::new();
    for parameter in &declared {
        first.entry(&parameter.token).or_insert(parameter);
    }
    let mut rows: Vec<Listed> = token_uses(document, view)
        .into_iter()
        .map(|(token, nodes)| Listed {
            parameter: first.get(token.as_str()).map(|each| (*each).clone()),
            token,
            nodes,
        })
        .collect();
    let mut listed: HashSet<String> = rows.iter().map(|row| row.token.clone()).collect();
    for parameter in declared {
        if listed.insert(parameter.token.clone()) {
            rows.push(Listed {
                token: parameter.token.clone(),
                parameter: Some(parameter),
                nodes: Vec::new(),
            });
        }
    }
    rows
}
