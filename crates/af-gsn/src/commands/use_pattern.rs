//! Use pattern… (pattern templates plan, T4; TP10 to TP14; W80 and W81 of
//! `docs/standards/sacm-gsn-mapping.md`).
//!
//! [`pattern_form`] reads, from a pattern file, what a use asks (TP11): each
//! parameter asked once, and each ball, in the pattern's order from its top,
//! a solid ball with the parameters that vary per instance, a column each.
//! [`use_pattern`] builds the use as one `sacm::edit::batch`, one undo step:
//!
//! - **The copy** (TP14). The pattern's root package, abstract, is copied
//!   by `CopyElements` into the case's root `AssuranceCasePackage`, a pattern
//!   package (R35), once per identifier and version: a second use names the
//!   same copy. Its label tags (R18), which name a constraint by its id, are
//!   rewritten through the copy's id map, and a `gid` that one of the case's
//!   elements has is removed.
//! - **The instances** (TP12). The Goal the use is made on stands for the
//!   pattern's top Goal (TP10); with none, the top Goal is added at the top
//!   level of the package shown. Each other node of the pattern is copied
//!   into the case once, once per instance of the solid ball whose branch
//!   holds it, or not at all when a hollow ball above it is not included
//!   (TP11): concrete, its `abstractForm` the copy's element when the
//!   pattern's is uninstantiated, each token in its name and statement
//!   replaced by its value, numbered by W10 (TP13), with no implementation
//!   constraint, ball, label, participant text, or `gid` on it or on
//!   anything it holds. The pattern's
//!   lines are made between the instances, as an add makes a line (W1 to
//!   W7): an inference whose premise is below a solid ball takes every
//!   instance as a premise.
//!
//! What T4 does not build is refused with a code: a ball under a solid ball
//! (AF-EDIT-099, until T7 asks it per outer instance), and anything but
//! Goals, Strategies, Solutions, Contexts, Assumptions and Justifications
//! joined by support and context lines under one top Goal (AF-EDIT-100):
//! a ball the view does not draw, a node that names anything by reference
//! (an expression in its description among them), and a line into a
//! ball's branch from outside it besides the ball's own.

use std::collections::{HashMap, HashSet};

use sacm::edit::{
    self, BatchError, BatchMutation, CopyElements, CreateAssertedContext, CreateAssertedEvidence,
    CreateAssertedInference, CreateDescription, CreateTaggedValue, DeleteElement,
    SetAssertionDeclaration, SetContent, SetFlag, SetGid, SetName, SetReferences,
};
use sacm::model::{
    AssertionDeclaration, Document, ElementId, ElementKind as SacmKind, Flag, LangString,
    MultiLangString, ReferenceEnd, SacmElement,
};

use super::{AddError, Identifiers, Refusal, Target, plan};
use crate::ElementKind;
use crate::pattern::{PATTERN_PARTICIPANT_KEY, PatternTopic, is_pattern, pattern_text};
use crate::view::{
    Code, EdgeKind, GSN_IDENTIFIER_KEY, MULTIPLICITY_KEY, MULTIPLICITY_LABEL_KEY, MultiplicityKind,
    NodeKind, View,
};
use af_terms::scope::pattern_packages;
use af_terms::tokens::tokens;

/// A parameter a use asks a value for (TP11): its token and what it means.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FormParameter {
    /// The token, braces and all, such as `{command}`.
    pub token: String,
    /// Its definition, read in the language asked; `None` when it has none
    /// or no term declares it.
    pub definition: Option<String>,
}

/// A ball a use asks about (TP11).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FormBall {
    /// The SACM id of the pattern's element below the ball.
    pub element: String,
    /// Its GSN identifier in the pattern.
    pub identifier: String,
    /// Solid: how many instances, a list. Hollow: included or not.
    pub kind: MultiplicityKind,
    /// Its statement, in the language asked.
    pub statement: Option<String>,
    /// A solid ball's label: what the count must satisfy (Table 1:3-1),
    /// which the user reads and the tool does not check.
    pub label: Option<String>,
    /// A solid ball's columns: the parameters every use of which is in its
    /// branch, which vary per instance. Empty for a hollow ball.
    pub parameters: Vec<FormParameter>,
}

/// What a use of a pattern asks, in the pattern's order from its top
/// (TP11), with what the dialog shows of the pattern (TP4).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PatternForm {
    pub name: Option<String>,
    pub identifier: String,
    pub version: String,
    pub intent: Option<String>,
    pub applicability: Option<String>,
    pub consequences: Option<String>,
    /// The SACM id of the pattern's top Goal.
    pub top: String,
    /// Its statement, in the language asked, tokens and all: what the
    /// Goal the use is made on may take (TP10).
    pub top_statement: Option<String>,
    /// The parameters asked once: used above every ball, or not all within
    /// one solid ball's branch.
    pub parameters: Vec<FormParameter>,
    pub balls: Vec<FormBall>,
}

/// The answer for one ball (TP11).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BallAnswer {
    /// A solid ball: one entry per instance, each the values of its
    /// columns, token and value.
    Many {
        element: String,
        instances: Vec<Vec<(String, String)>>,
    },
    /// A hollow ball: whether its branch is built.
    Optional { element: String, included: bool },
}

impl BallAnswer {
    fn element(&self) -> &str {
        match self {
            BallAnswer::Many { element, .. } | BallAnswer::Optional { element, .. } => element,
        }
    }
}

/// A use of a pattern (TP10, TP11).
#[derive(Clone, Copy, Debug)]
pub struct PatternUse<'a> {
    /// The pattern file, read.
    pub pattern: &'a Document,
    /// The SACM id of the Goal the use is made on; `None` for a new
    /// top-level Goal.
    pub goal: Option<&'a str>,
    /// With no Goal: the argument package shown, where the new Goal goes
    /// (W9).
    pub package: Option<&'a str>,
    /// The value of each parameter asked once.
    pub values: &'a [(String, String)],
    /// The answer for each ball.
    pub balls: &'a [BallAnswer],
    /// Whether the Goal the use is made on takes the pattern's top
    /// statement, its tokens replaced (TP10); it keeps its own otherwise.
    pub take_statement: bool,
    /// The language the pattern's texts are read in.
    pub language: &'a str,
}

/// What a use made.
#[derive(Clone, Debug)]
pub struct Used {
    /// The SACM id of the Goal that stands for the pattern's top.
    pub top: String,
    /// The SACM id of the pattern package (TP14).
    pub copy: String,
    /// Whether the pattern was copied in this use: `false` when a copy of
    /// its identifier and version with the same content was there.
    pub copied: bool,
    pub mutation: BatchMutation,
}

/// The pattern's shape, as a use reads it.
struct Shape {
    view: View,
    top: String,
    /// Each node reached from the top, in pre-order, each once.
    order: Vec<String>,
    /// Each node's lines down: the edge's index in `view.edges`.
    down: HashMap<String, Vec<usize>>,
    /// The balls, in `order`'s order: element, kind, label.
    balls: Vec<(String, MultiplicityKind, Option<String>)>,
    /// The balls whose branch holds each node, outermost first: indices
    /// into `balls`.
    chains: HashMap<String, Vec<usize>>,
    /// Each token, in the order first used, with the solid ball it is a
    /// column of.
    tokens: Vec<(String, Option<usize>)>,
}

impl Shape {
    /// The solid ball whose branch holds `node`, if any: with no ball under
    /// a solid ball (AF-EDIT-099), the innermost of its chain.
    fn solid(&self, node: &str) -> Option<usize> {
        self.chains
            .get(node)
            .and_then(|chain| chain.last())
            .copied()
            .filter(|ball| self.balls[*ball].1 == MultiplicityKind::Many)
    }
}

/// Whether `element`, or anything it holds (its descriptions, notes,
/// constraints and tags), names an element by reference, an expression's
/// included, or names one outside the file by an `href`.
fn names_by_reference(element: SacmElement<'_>) -> bool {
    let href = |text: Option<&MultiLangString>| {
        text.is_some_and(|text| {
            text.values()
                .iter()
                .any(|value| value.expression_href().is_some())
        })
    };
    std::iter::once(element)
        .chain(element.descendants().map(|(part, _)| part))
        .any(|part| {
            ReferenceEnd::ALL
                .iter()
                .any(|end| !part.references(*end).is_empty())
                || part
                    .name()
                    .is_some_and(|name| name.expression_href().is_some())
                || href(part.content())
                || href(part.key())
        })
}

/// Reads the shape of `pattern` (TP10, TP11), or why a use cannot be built
/// from it.
fn shape(pattern: &Document, language: &str) -> Result<Shape, Refusal> {
    if !is_pattern(pattern) {
        return Err(Refusal::NotAPattern);
    }
    let named = |topic| pattern_text(pattern, topic, language).is_some();
    if !named(PatternTopic::Identifier) || !named(PatternTopic::Version) {
        return Err(Refusal::PatternUnnamed);
    }
    if pattern.roots().count() != 1 {
        return Err(Refusal::PatternNotBuilt);
    }
    let view = crate::view::view(pattern, language);
    let tops = crate::parameters::tops(&view);
    let top = match tops.as_slice() {
        [top]
            if view
                .nodes
                .iter()
                .any(|node| node.id == *top && node.kind == NodeKind::Goal) =>
        {
            top.clone()
        }
        _ => return Err(Refusal::PatternTopNotOneGoal),
    };
    // Only what T4 builds: the six core kinds, joined by support and
    // context lines, no ACP, and nothing the view leaves out: no ball it
    // does not draw (AF-VIEW-016 to AF-VIEW-018), which a use would drop.
    // A node, and what it holds, names nothing by reference: an expression
    // in a description names a term of the pattern by its pattern id, which
    // an instance in the case would name across TP5's scopes, or name
    // nothing.
    let unbuilt = !view.unplaced.is_empty()
        || !view.acps.is_empty()
        || !view.descriptions.is_empty()
        || view.findings.iter().any(|finding| {
            matches!(
                finding.code,
                Code::MultiplicityNotDrawn
                    | Code::MultiplicityAmbiguous
                    | Code::MultiplicityLabelNotDrawn
            )
        })
        || view.nodes.iter().any(|node| {
            node.kind.element_kind().is_none()
                || node.away.is_some()
                || node.reference.is_some()
                || node.term.is_some()
                || pattern
                    .get(&node.id)
                    .is_none_or(|element| names_by_reference(element))
        })
        || view.edges.iter().any(|edge| {
            edge.to_relationship
                || !matches!(edge.kind, EdgeKind::SupportedBy | EdgeKind::InContextOf)
                || !pattern.get(&edge.relationship).is_some_and(|relationship| {
                    matches!(
                        relationship.kind(),
                        SacmKind::AssertedInference
                            | SacmKind::AssertedContext
                            | SacmKind::AssertedEvidence
                    ) && !relationship.flag(Flag::IsCounter)
                })
        });
    if unbuilt {
        return Err(Refusal::PatternNotBuilt);
    }
    let mut down: HashMap<String, Vec<usize>> = HashMap::new();
    for (index, edge) in view.edges.iter().enumerate() {
        down.entry(edge.from.clone()).or_default().push(index);
    }
    // Pre-order from the top; every node is reached from it.
    let mut order: Vec<String> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    let mut stack = vec![top.clone()];
    while let Some(node) = stack.pop() {
        if !seen.insert(node.clone()) {
            continue;
        }
        for index in down.get(&node).into_iter().flatten().rev() {
            stack.push(view.edges[*index].to.clone());
        }
        order.push(node);
    }
    if view.nodes.iter().any(|node| !seen.contains(&node.id)) {
        return Err(Refusal::PatternTopNotOneGoal);
    }
    let mut balls: Vec<(String, MultiplicityKind, Option<String>)> = Vec::new();
    for node in &order {
        if let Some(ball) = view
            .edges
            .iter()
            .find(|edge| edge.to == *node)
            .and_then(|edge| edge.multiplicity.as_ref())
        {
            balls.push((node.clone(), ball.kind, ball.label.clone()));
        }
    }
    let branch = |root: &str| -> HashSet<String> {
        let mut held = HashSet::new();
        let mut stack = vec![root.to_owned()];
        while let Some(node) = stack.pop() {
            if held.insert(node.clone()) {
                for index in down.get(&node).into_iter().flatten() {
                    stack.push(view.edges[*index].to.clone());
                }
            }
        }
        held
    };
    let branches: Vec<HashSet<String>> =
        balls.iter().map(|(element, ..)| branch(element)).collect();
    // A ball's branch is built per instance, or left out, as a whole: no
    // line comes into it from outside but the ball's own. A node there with
    // a second parent outside it (§1:2.2.2) would be copied per instance
    // under one parent, or dropped while the other still needs it.
    for ((element, ..), held) in balls.iter().zip(&branches) {
        for node in held {
            let outside = view
                .edges
                .iter()
                .filter(|edge| !edge.to_relationship && edge.to == *node)
                .filter(|edge| node == element || !held.contains(&edge.from))
                .count();
            if outside > usize::from(node == element) {
                return Err(Refusal::PatternNotBuilt);
            }
        }
    }
    // T4 asks one level: no ball in a solid ball's branch (T7 asks it per
    // outer instance).
    for (index, (_, kind, _)) in balls.iter().enumerate() {
        if *kind == MultiplicityKind::Many
            && balls
                .iter()
                .enumerate()
                .any(|(other, (element, ..))| other != index && branches[index].contains(element))
        {
            return Err(Refusal::BallUnderBall);
        }
    }
    let mut chains: HashMap<String, Vec<usize>> = HashMap::new();
    for node in &order {
        let mut chain: Vec<usize> = (0..balls.len())
            .filter(|ball| branches[*ball].contains(node))
            .collect();
        chain.sort_by_key(|ball| std::cmp::Reverse(branches[*ball].len()));
        // Branches that overlap, neither holding the other, would ask for
        // each pair of instances.
        let nested = chain
            .windows(2)
            .all(|pair| branches[pair[0]].is_superset(&branches[pair[1]]));
        if !nested {
            return Err(Refusal::PatternNotBuilt);
        }
        chains.insert(node.clone(), chain);
    }
    let mut users: Vec<(String, Vec<String>)> = Vec::new();
    for node in &order {
        for token in crate::parameters::node_tokens(pattern, node) {
            match users.iter_mut().find(|(each, _)| *each == token) {
                Some((_, nodes)) => nodes.push(node.clone()),
                None => users.push((token, vec![node.clone()])),
            }
        }
    }
    let tokens = users
        .into_iter()
        .map(|(token, nodes)| {
            let column = (0..balls.len()).find(|ball| {
                balls[*ball].1 == MultiplicityKind::Many
                    && nodes.iter().all(|node| branches[*ball].contains(node))
            });
            (token, column)
        })
        .collect();
    Ok(Shape {
        view,
        top,
        order,
        down,
        balls,
        chains,
        tokens,
    })
}

/// What a use of `pattern` asks (TP11), its texts read in `language`.
///
/// # Errors
///
/// AF-EDIT-094 for a file that is not a pattern; AF-EDIT-095 for one with
/// no identifier or no version (TP14); AF-EDIT-098 when its top is not one
/// Goal; AF-EDIT-099 for a ball under a solid ball; AF-EDIT-100 for what a
/// use does not build.
pub fn pattern_form(pattern: &Document, language: &str) -> Result<PatternForm, Refusal> {
    let shape = shape(pattern, language)?;
    let declared = crate::parameters::parameters(pattern, language);
    let parameter = |token: &str| FormParameter {
        token: token.to_owned(),
        definition: declared
            .iter()
            .find(|parameter| parameter.token == token)
            .and_then(|parameter| parameter.definition.clone()),
    };
    let node = |id: &str| shape.view.nodes.iter().find(|node| node.id == id);
    let text = |topic| pattern_text(pattern, topic, language);
    Ok(PatternForm {
        name: text(PatternTopic::Name),
        identifier: text(PatternTopic::Identifier).unwrap_or_default(),
        version: text(PatternTopic::Version).unwrap_or_default(),
        intent: text(PatternTopic::Intent),
        applicability: text(PatternTopic::Applicability),
        consequences: text(PatternTopic::Consequences),
        top: shape.top.clone(),
        top_statement: node(&shape.top).and_then(|top| top.statement.clone()),
        parameters: shape
            .tokens
            .iter()
            .filter(|(_, column)| column.is_none())
            .map(|(token, _)| parameter(token))
            .collect(),
        balls: shape
            .balls
            .iter()
            .enumerate()
            .map(|(index, (element, kind, label))| FormBall {
                element: element.clone(),
                identifier: node(element)
                    .map(|node| node.identifier.clone())
                    .unwrap_or_default(),
                kind: *kind,
                statement: node(element).and_then(|node| node.statement.clone()),
                label: label.clone(),
                parameters: shape
                    .tokens
                    .iter()
                    .filter(|(_, column)| *column == Some(index))
                    .map(|(token, _)| parameter(token))
                    .collect(),
            })
            .collect(),
    })
}

/// The pattern packages of `document` that hold a copy of the pattern
/// with `identifier` and `version` (TP14), in document order.
fn copies<'d>(document: &'d Document, identifier: &str, version: &str) -> Vec<SacmElement<'d>> {
    let text = |package: SacmElement<'_>, topic| {
        crate::pattern::root_text(document, package, topic, af_terms::text::DEFAULT_LANGUAGE)
    };
    pattern_packages(document)
        .into_iter()
        .filter(|package| {
            text(*package, PatternTopic::Identifier).as_deref() == Some(identifier)
                && text(*package, PatternTopic::Version).as_deref() == Some(version)
        })
        .collect()
}

/// The pairs of a pattern's root and a copy of it, element for element in
/// pre-order, when the copy has the same content (TP14): the same kinds,
/// names, texts, values, flags and declarations, and references naming the
/// paired elements. A `gid` is not compared: a copy may lose one (W81).
/// `None` when the content differs.
fn same_copy(root: SacmElement<'_>, copy: SacmElement<'_>) -> Option<HashMap<String, String>> {
    let left: Vec<SacmElement<'_>> = std::iter::once(root)
        .chain(root.descendants().map(|(element, _)| element))
        .collect();
    let right: Vec<SacmElement<'_>> = std::iter::once(copy)
        .chain(copy.descendants().map(|(element, _)| element))
        .collect();
    if left.len() != right.len() {
        return None;
    }
    let map: HashMap<String, String> = left
        .iter()
        .zip(&right)
        .map(|(from, to)| (from.id().as_str().to_owned(), to.id().as_str().to_owned()))
        .collect();
    let mapped = |id: &str| map.get(id).cloned().unwrap_or_else(|| id.to_owned());
    let texts = |text: Option<&MultiLangString>,
                 copied: bool|
     -> Vec<(Option<String>, Option<String>, Option<String>)> {
        text.map(|text| {
            text.values()
                .iter()
                .map(|value| {
                    (
                        value.lang().map(str::to_owned),
                        value.content().map(str::to_owned),
                        value.expression().map(|id| {
                            if copied {
                                id.as_str().to_owned()
                            } else {
                                mapped(id.as_str())
                            }
                        }),
                    )
                })
                .collect()
        })
        .unwrap_or_default()
    };
    for (from, to) in left.iter().zip(&right) {
        let label = from
            .key()
            .and_then(|key| key.values().first())
            .and_then(|value| value.content())
            == Some(MULTIPLICITY_LABEL_KEY);
        let mut content = texts(from.content(), false);
        if label {
            for value in &mut content {
                value.1 = value.1.as_deref().map(&mapped);
            }
        }
        let same = from.kind() == to.kind()
            && from.name().map(LangString::content) == to.name().map(LangString::content)
            && from.name().map(LangString::lang) == to.name().map(LangString::lang)
            && content == texts(to.content(), true)
            && texts(from.key(), false) == texts(to.key(), true)
            && from.value() == to.value()
            && from.external_reference() == to.external_reference()
            && Flag::ALL
                .iter()
                .all(|flag| from.flag(*flag) == to.flag(*flag))
            && from.assertion_declaration() == to.assertion_declaration()
            && ReferenceEnd::ALL.iter().all(|end| {
                from.references(*end)
                    .iter()
                    .map(|id| mapped(id.as_str()))
                    .eq(to.references(*end).iter().map(|id| id.as_str().to_owned()))
            });
        if !same {
            return None;
        }
    }
    Some(map)
}

/// The content of the pattern file `pattern` as a copy of it is compared
/// (TP14, [`same_copy`]): every element of its roots in pre-order, with its
/// kind, name, texts, values, flags and declarations, and each reference,
/// expression and label tag naming an element by its place in that order,
/// not its id. A `gid` is left out, as a copy may lose one (W81). Two files
/// whose keys are equal hold the same pattern however their ids are
/// written; the library marks two patterns with one identifier and version
/// and different keys (TP9).
pub fn content_key(pattern: &Document) -> String {
    let elements: Vec<SacmElement<'_>> = pattern
        .roots()
        .flat_map(|root| {
            std::iter::once(root).chain(root.descendants().map(|(element, _)| element))
        })
        .collect();
    let places: HashMap<&str, usize> = elements
        .iter()
        .enumerate()
        .map(|(place, element)| (element.id().as_str(), place))
        .collect();
    // An id outside the file, or an `href`, is kept as written.
    let mapped = |id: &str| {
        places
            .get(id)
            .map_or_else(|| format!("'{id}'"), |place| format!("#{place}"))
    };
    let texts = |text: Option<&MultiLangString>, label: bool| -> Vec<String> {
        text.map(|text| {
            text.values()
                .iter()
                .map(|value| {
                    let content = value.content().map(|content| {
                        if label {
                            mapped(content)
                        } else {
                            format!("{content:?}")
                        }
                    });
                    format!(
                        "{:?}|{content:?}|{:?}",
                        value.lang(),
                        value.expression().map(|id| mapped(id.as_str()))
                    )
                })
                .collect()
        })
        .unwrap_or_default()
    };
    let mut key = String::new();
    for element in &elements {
        let label = element
            .key()
            .and_then(|key| key.values().first())
            .and_then(|value| value.content())
            == Some(MULTIPLICITY_LABEL_KEY);
        let line = format!(
            "{:?}|{:?}|{:?}|{:?}|{:?}|{:?}|{:?}|{:?}|{:?}\n",
            element.kind(),
            element.name().map(|name| (name.content(), name.lang())),
            texts(element.content(), label),
            texts(element.key(), false),
            element.value(),
            element.external_reference(),
            Flag::ALL
                .iter()
                .map(|flag| element.flag(*flag))
                .collect::<Vec<_>>(),
            element.assertion_declaration(),
            ReferenceEnd::ALL
                .iter()
                .map(|end| {
                    element
                        .references(*end)
                        .iter()
                        .map(|id| mapped(id.as_str()))
                        .collect::<Vec<_>>()
                })
                .collect::<Vec<_>>(),
        );
        key.push_str(&line);
    }
    key
}

/// `text` with each token that `values` gives a value replaced by it, in
/// one pass: a value that holds a token is not read again.
fn replaced(text: &str, values: &HashMap<&str, &str>) -> String {
    let mut out = String::with_capacity(text.len());
    let mut at = 0;
    for token in tokens(text) {
        // `tokens` gives slices of `text`, in order.
        let start = token.as_ptr() as usize - text.as_ptr() as usize;
        if let Some(value) = values.get(token) {
            out.push_str(&text[at..start]);
            out.push_str(value);
            at = start + token.len();
        }
    }
    out.push_str(&text[at..]);
    out
}

/// A text with each of its values' tokens replaced; `None` when nothing in
/// it changes.
fn replaced_all(text: &MultiLangString, values: &HashMap<&str, &str>) -> Option<MultiLangString> {
    let mut changed = false;
    let replaced: MultiLangString = text
        .values()
        .iter()
        .map(|value| {
            let mut value = value.clone();
            if let Some(content) = value.content() {
                let new = replaced(content, values);
                if new != content {
                    changed = true;
                    value.set_content(Some(new));
                }
            }
            value
        })
        .collect();
    changed.then_some(replaced)
}

/// Why `request` cannot be built from `shape`: the answers it gives must be
/// exactly those the form asks, each value given (AF-EDIT-101).
fn answers_refusal(shape: &Shape, request: &PatternUse<'_>) -> Option<Refusal> {
    let given = |value: &str| !value.trim().is_empty();
    let once: Vec<&str> = shape
        .tokens
        .iter()
        .filter(|(_, column)| column.is_none())
        .map(|(token, _)| token.as_str())
        .collect();
    let values_fit = request.values.len() == once.len()
        && once.iter().all(|token| {
            request
                .values
                .iter()
                .filter(|(each, value)| each == token && given(value))
                .count()
                == 1
        });
    let balls_fit = request.balls.len() == shape.balls.len()
        && shape
            .balls
            .iter()
            .enumerate()
            .all(|(index, (element, kind, _))| {
                let columns: Vec<&str> = shape
                    .tokens
                    .iter()
                    .filter(|(_, column)| *column == Some(index))
                    .map(|(token, _)| token.as_str())
                    .collect();
                let answers: Vec<&BallAnswer> = request
                    .balls
                    .iter()
                    .filter(|answer| answer.element() == element)
                    .collect();
                match (kind, answers.as_slice()) {
                    (MultiplicityKind::Optional, [BallAnswer::Optional { .. }]) => true,
                    (MultiplicityKind::Many, [BallAnswer::Many { instances, .. }]) => {
                        instances.iter().all(|instance| {
                            instance.len() == columns.len()
                                && columns.iter().all(|token| {
                                    instance
                                        .iter()
                                        .filter(|(each, value)| each == token && given(value))
                                        .count()
                                        == 1
                                })
                        })
                    }
                    _ => false,
                }
            });
    (!values_fit || !balls_fit).then_some(Refusal::PatternAnswers)
}

/// Builds the use `request` of a pattern in the case `document`, whose view
/// is `view` (TP10 to TP14; W80, W81): the copy of the pattern, and its
/// instances under the Goal the use is made on, as one batch.
///
/// # Errors
///
/// As [`pattern_form`]; AF-EDIT-102 in a pattern file; AF-EDIT-011 for a
/// Goal the view does not draw, AF-EDIT-021 for a node that is no Goal,
/// AF-EDIT-097 for a Goal with a support line below it (TP10); AF-EDIT-105
/// for a Goal that is already an instance, when the pattern's top is
/// uninstantiated (TP12); AF-EDIT-005,
/// AF-EDIT-006 as an add from the empty canvas refuses; AF-EDIT-101 for
/// answers that are not those the form asks; AF-EDIT-104 for a case with
/// no root `AssuranceCasePackage` to hold the copy; AF-EDIT-096 for a case
/// that holds a copy of the pattern's identifier and version with other
/// content (TP14). [`AddError::Edit`] for what libSACM refuses.
#[allow(clippy::too_many_lines)]
pub fn use_pattern(
    document: &mut Document,
    view: &View,
    request: &PatternUse<'_>,
) -> Result<Used, AddError> {
    let refused = |refusal: Refusal| Err(AddError::Refused(refusal));
    if is_pattern(document) {
        return refused(Refusal::PatternInPattern);
    }
    let shape = shape(request.pattern, request.language).map_err(AddError::Refused)?;
    // TP10: on a Goal with no support line below it.
    let package: ElementId = match request.goal {
        Some(goal) => {
            let Some(node) = view.nodes.iter().find(|node| node.id == goal) else {
                return refused(Refusal::NotANode);
            };
            if node.kind != NodeKind::Goal || node.away.is_some() {
                return refused(Refusal::NotAGoal);
            }
            if view
                .edges
                .iter()
                .any(|edge| edge.from == goal && edge.kind == EdgeKind::SupportedBy)
            {
                return refused(Refusal::PatternGoalSupported);
            }
            // TP12: an instance already, linked to a pattern element, is not
            // linked again: SACM holds one abstractForm.
            let linked = document
                .get(goal)
                .is_some_and(|goal| !goal.references(ReferenceEnd::AbstractForm).is_empty());
            if linked
                && request
                    .pattern
                    .get(&shape.top)
                    .is_some_and(|top| top.is_abstract())
            {
                return refused(Refusal::PatternGoalInstance);
            }
            // As an add under the Goal is refused: by contract (W70), in a
            // contract module (CA4), in a package that holds modules (MX21).
            plan(document, view, Target::Node(goal), ElementKind::Goal, None)
                .map_err(AddError::Refused)?
                .package
        }
        None => {
            plan(
                document,
                view,
                Target::Canvas,
                ElementKind::Goal,
                request.package,
            )
            .map_err(AddError::Refused)?
            .package
        }
    };
    if let Some(refusal) = answers_refusal(&shape, request) {
        return refused(refusal);
    }
    let Some(case) = document
        .roots()
        .find(|root| root.kind() == SacmKind::AssuranceCasePackage && !root.is_abstract())
        .map(|root| root.id().clone())
    else {
        return refused(Refusal::NoCaseForPattern);
    };
    let pattern = request.pattern;
    let language = request.language;
    let Some(root) = pattern.roots().next() else {
        return refused(Refusal::NotAPattern);
    };
    let identifier = pattern_text(pattern, PatternTopic::Identifier, language).unwrap_or_default();
    let version = pattern_text(pattern, PatternTopic::Version, language).unwrap_or_default();
    let existing = copies(document, &identifier, &version);
    let reused = existing
        .iter()
        .find_map(|copy| Some((copy.id().as_str().to_owned(), same_copy(root, *copy)?)));
    if reused.is_none() && !existing.is_empty() {
        return refused(Refusal::PatternCopyDiffers);
    }
    let gids: HashSet<String> = document
        .elements()
        .filter_map(|element| element.gid().map(str::to_owned))
        .collect();
    let mut numbers = Identifiers::of(document, view);

    // The instances to build: per node, per instance of its solid ball (a
    // row), whether a hollow ball above it leaves it out.
    let included = |node: &str| -> bool {
        shape.chains.get(node).into_iter().flatten().all(|ball| {
            let element = &shape.balls[*ball].0;
            request.balls.iter().all(|answer| match answer {
                BallAnswer::Optional {
                    element: each,
                    included,
                } if each == element => *included,
                _ => true,
            })
        })
    };
    let rows = |ball: usize| -> &[Vec<(String, String)>] {
        request
            .balls
            .iter()
            .find_map(|answer| match answer {
                BallAnswer::Many { element, instances } if *element == shape.balls[ball].0 => {
                    Some(instances.as_slice())
                }
                _ => None,
            })
            .unwrap_or(&[])
    };
    // A Strategy is built only while a Goal below it is: alive nodes, from
    // the top, pruned until no Strategy is left with no support below it.
    let mut alive: HashSet<String> = shape
        .order
        .iter()
        .filter(|node| {
            included(node) && shape.solid(node).is_none_or(|ball| !rows(ball).is_empty())
        })
        .cloned()
        .collect();
    loop {
        let mut reached: HashSet<String> = HashSet::new();
        let mut stack = vec![shape.top.clone()];
        while let Some(node) = stack.pop() {
            if alive.contains(&node) && reached.insert(node.clone()) {
                for index in shape.down.get(&node).into_iter().flatten() {
                    stack.push(shape.view.edges[*index].to.clone());
                }
            }
        }
        let bare: Vec<String> = reached
            .iter()
            .filter(|node| {
                shape
                    .view
                    .nodes
                    .iter()
                    .any(|each| each.id == **node && each.kind == NodeKind::Strategy)
                    && !shape.down.get(*node).into_iter().flatten().any(|index| {
                        let edge = &shape.view.edges[*index];
                        edge.kind == EdgeKind::SupportedBy && reached.contains(&edge.to)
                    })
            })
            .cloned()
            .collect();
        let pruned = reached.len() != alive.len() || !bare.is_empty();
        alive = reached;
        for node in bare {
            alive.remove(&node);
        }
        if !pruned {
            break;
        }
    }

    // The copies, built from the pattern before the batch: each names an
    // element the pattern has.
    let root_copy = match &reused {
        Some(_) => None,
        None => Some(
            CopyElements::new(pattern, [root.id().clone()], case.clone())
                .map_err(|_| AddError::Refused(Refusal::PatternNotBuilt))?,
        ),
    };
    let mut node_copies: HashMap<String, CopyElements> = HashMap::new();
    for node in shape.order.iter().filter(|node| alive.contains(*node)) {
        let copy = CopyElements::new(pattern, [ElementId::from(node.as_str())], package.clone())
            .map_err(|_| AddError::Refused(Refusal::PatternNotBuilt))?;
        node_copies.insert(node.clone(), copy);
    }
    let once: HashMap<&str, &str> = request
        .values
        .iter()
        .map(|(token, value)| (token.as_str(), value.trim()))
        .collect();
    let mut top_made = String::new();
    let mut copy_made = String::new();
    let copied = reused.is_none();
    let mutation = edit::batch(document, |tx| -> Result<(), BatchError> {
        // TP14: the copy, or the one there.
        let map: HashMap<String, String> = match &reused {
            Some((copy, map)) => {
                copy_made = copy.clone();
                map.clone()
            }
            None => {
                let Some(copy) = root_copy.clone() else {
                    return Ok(());
                };
                let sources: Vec<String> = copy
                    .source_ids()
                    .iter()
                    .map(|id| id.as_str().to_owned())
                    .collect();
                let made = tx.apply(copy)?;
                let map: HashMap<String, String> = sources
                    .into_iter()
                    .zip(made.created_ids().iter().map(|id| id.as_str().to_owned()))
                    .collect();
                copy_made = map[root.id().as_str()].clone();
                // The label tags name a constraint by its id (R18).
                let mut relabel: Vec<(ElementId, MultiLangString)> = Vec::new();
                let mut ungid: Vec<ElementId> = Vec::new();
                for id in map.values() {
                    let Some(element) = tx.document().get(id) else {
                        continue;
                    };
                    if element.gid().is_some_and(|gid| gids.contains(gid)) {
                        ungid.push(element.id().clone());
                    }
                    let label = element
                        .key()
                        .and_then(|key| key.values().first())
                        .and_then(|value| value.content())
                        == Some(MULTIPLICITY_LABEL_KEY);
                    if !label {
                        continue;
                    }
                    let Some(content) = element.content() else {
                        continue;
                    };
                    let mut changed = false;
                    let rewritten: MultiLangString = content
                        .values()
                        .iter()
                        .map(|value| {
                            let mut value = value.clone();
                            if let Some(named) = value.content().and_then(|named| map.get(named)) {
                                if Some(named.as_str()) != value.content() {
                                    changed = true;
                                    value.set_content(Some(named.clone()));
                                }
                            }
                            value
                        })
                        .collect();
                    if changed {
                        relabel.push((element.id().clone(), rewritten));
                    }
                }
                for (tag, content) in relabel {
                    tx.apply(SetContent::new(tag, content))?;
                }
                for element in ungid {
                    tx.apply(SetGid::remove(element))?;
                }
                map
            }
        };

        // The instances, in the pattern's order from its top.
        let mut instances: HashMap<String, Vec<(Option<usize>, ElementId)>> = HashMap::new();
        for node in shape.order.iter().filter(|node| alive.contains(*node)) {
            let Some(drawn) = shape.view.nodes.iter().find(|each| each.id == *node) else {
                continue;
            };
            let kind = drawn.kind.element_kind().unwrap_or(ElementKind::Goal);
            let (Some(source), Some(copy)) = (pattern.get(node), node_copies.get(node)) else {
                continue;
            };
            if *node == shape.top {
                if let Some(goal) = request.goal {
                    let goal = ElementId::from(goal);
                    // TP12: linked when the top is uninstantiated.
                    if source.is_abstract() {
                        tx.apply(SetReferences::new(
                            goal.clone(),
                            ReferenceEnd::AbstractForm,
                            [ElementId::from(map[node.as_str()].as_str())],
                        ))?;
                    }
                    if request.take_statement {
                        take_statement(tx, &goal, source, &once)?;
                    }
                    instances.insert(node.clone(), vec![(None, goal)]);
                    continue;
                }
            }
            let ball = shape.solid(node);
            let made: Vec<(Option<usize>, ElementId)> = match ball {
                Some(ball) => (0..rows(ball).len()).map(Some).collect(),
                None => vec![None],
            }
            .into_iter()
            .map(|row| {
                let mut values = once.clone();
                if let (Some(ball), Some(row)) = (ball, row) {
                    for (token, value) in &rows(ball)[row] {
                        values.insert(token.as_str(), value.trim());
                    }
                }
                let identifier = numbers.next(kind);
                let id = instance(tx, copy.clone(), source, &map, &values, identifier)?;
                Ok((row, id))
            })
            .collect::<Result<_, BatchError>>()?;
            instances.insert(node.clone(), made);
        }
        top_made = instances
            .get(&shape.top)
            .and_then(|made| made.first())
            .map(|(_, id)| id.as_str().to_owned())
            .unwrap_or_default();

        // The lines, once per relationship of the pattern and instance of
        // the solid ball its upper end is in.
        let mut supported_top = false;
        let mut done: HashSet<&str> = HashSet::new();
        for edge in &shape.view.edges {
            if !done.insert(edge.relationship.as_str()) {
                continue;
            }
            let Some(relationship) = pattern.get(&edge.relationship) else {
                continue;
            };
            let Some(target) = relationship.target().map(|id| id.as_str().to_owned()) else {
                continue;
            };
            // The view's upper end: the target, or, under a Strategy, the
            // Strategy whose reasoning it is.
            let reasoning = relationship
                .reasoning()
                .map(|id| id.as_str().to_owned())
                .filter(|id| alive.contains(id));
            if !alive.contains(&target) {
                continue;
            }
            // The line's upper end in the view is the Strategy, when there
            // is one: a solid ball on the Strategy makes an inference per
            // instance of it, each with its own premises.
            let ball = reasoning
                .as_deref()
                .and_then(|reasoning| shape.solid(reasoning))
                .or_else(|| shape.solid(&target));
            let target_rows: Vec<Option<usize>> = match ball {
                Some(ball) => (0..rows(ball).len()).map(Some).collect(),
                None => vec![None],
            };
            for row in target_rows {
                let pick = |node: &str| -> Vec<ElementId> {
                    instances
                        .get(node)
                        .into_iter()
                        .flatten()
                        // A node no ball holds has one instance, for every row.
                        .filter(|(at, _)| row.is_none() || at.is_none() || *at == row)
                        .map(|(_, id)| id.clone())
                        .collect()
                };
                let Some(target_id) = pick(&target).into_iter().next() else {
                    continue;
                };
                let sources: Vec<ElementId> = relationship
                    .sources()
                    .iter()
                    .filter(|source| alive.contains(source.as_str()))
                    .flat_map(|source| pick(source.as_str()))
                    .collect();
                if sources.is_empty() {
                    continue;
                }
                let reasoning_id = reasoning
                    .as_deref()
                    .and_then(|reasoning| pick(reasoning).into_iter().next());
                let made = match relationship.kind() {
                    SacmKind::AssertedInference => {
                        let mut create = CreateAssertedInference::new(
                            package.clone(),
                            LangString::default(),
                            sources,
                            target_id.clone(),
                        );
                        if let Some(reasoning) = reasoning_id {
                            create = create.with_reasoning(reasoning);
                        }
                        if target == shape.top {
                            supported_top = true;
                        }
                        tx.apply(create)?
                    }
                    SacmKind::AssertedEvidence => {
                        if target == shape.top {
                            supported_top = true;
                        }
                        tx.apply(CreateAssertedEvidence::new(
                            package.clone(),
                            LangString::default(),
                            sources,
                            target_id.clone(),
                        ))?
                    }
                    _ => tx.apply(CreateAssertedContext::new(
                        package.clone(),
                        LangString::default(),
                        sources,
                        target_id.clone(),
                    ))?,
                };
                let made = made.created_ids()[0].clone();
                if let Some(declaration) = relationship.assertion_declaration() {
                    if declaration != AssertionDeclaration::Asserted {
                        tx.apply(SetAssertionDeclaration::new(made, declaration))?;
                    }
                }
            }
        }
        // W11: support added under an undeveloped Goal develops it.
        if let Some(goal) = request.goal {
            let undeveloped = tx
                .document()
                .get(goal)
                .and_then(SacmElement::assertion_declaration)
                == Some(AssertionDeclaration::NeedsSupport);
            if supported_top && undeveloped {
                tx.apply(SetAssertionDeclaration::new(
                    ElementId::from(goal),
                    AssertionDeclaration::Asserted,
                ))?;
            }
        }
        Ok(())
    })
    .map_err(AddError::Edit)?;
    Ok(Used {
        top: top_made,
        copy: copy_made,
        copied,
        mutation,
    })
}

/// The Goal `goal` takes the statement of the pattern's top `source`, its
/// tokens replaced by `values`, in every language it holds (TP10).
fn take_statement(
    tx: &mut edit::Batch<'_>,
    goal: &ElementId,
    source: SacmElement<'_>,
    values: &HashMap<&str, &str>,
) -> Result<(), BatchError> {
    let Some(content) = source
        .descriptions()
        .next()
        .and_then(|description| description.content())
    else {
        return Ok(());
    };
    let content = replaced_all(content, values).unwrap_or_else(|| content.clone());
    let description = tx
        .document()
        .get(goal.as_str())
        .and_then(|goal| goal.descriptions().next())
        .map(|description| description.id().clone());
    match description {
        Some(description) => tx.apply(SetContent::new(description, content))?,
        None => tx.apply(CreateDescription::new(goal.clone(), content))?,
    };
    Ok(())
}

/// One instance of the pattern's node `source` (TP12), made by `copy`,
/// its copy into the package of the use: concrete, its `abstractForm` the pattern copy's element when it
/// is uninstantiated, its tokens replaced by `values`, numbered
/// `identifier` (W10), with no implementation constraint, ball, label,
/// participant text or `gid`.
fn instance(
    tx: &mut edit::Batch<'_>,
    copy: CopyElements,
    source: SacmElement<'_>,
    map: &HashMap<String, String>,
    values: &HashMap<&str, &str>,
    identifier: String,
) -> Result<ElementId, BatchError> {
    let made = tx.apply(copy)?;
    let id = made.created_ids()[0].clone();
    let created: Vec<ElementId> = made.created_ids().to_vec();
    let Some(element) = tx.document().get(id.as_str()) else {
        return Ok(id);
    };
    let pattern_only = [
        MULTIPLICITY_KEY,
        MULTIPLICITY_LABEL_KEY,
        PATTERN_PARTICIPANT_KEY,
    ];
    let key = |tag: SacmElement<'_>| {
        tag.key()
            .and_then(|key| key.values().first())
            .and_then(|value| value.content())
            .map(str::to_owned)
    };
    let deleted: Vec<ElementId> = element
        .implementation_constraints()
        .map(|constraint| constraint.id().clone())
        .chain(
            element
                .tagged_values()
                .filter(|tag| key(*tag).is_some_and(|key| pattern_only.contains(&key.as_str())))
                .map(|tag| tag.id().clone()),
        )
        .collect();
    let identifier_tag = element
        .tagged_values()
        .find(|tag| key(*tag).as_deref() == Some(GSN_IDENTIFIER_KEY))
        .map(|tag| tag.id().clone());
    let name = element.name().and_then(|name| {
        let new = replaced(name.content()?, values);
        (Some(new.as_str()) != name.content()).then(|| {
            let mut name = name.clone();
            name.set_content(Some(new));
            name
        })
    });
    let texts: Vec<(ElementId, MultiLangString)> = element
        .descriptions()
        .filter_map(|description| {
            Some((
                description.id().clone(),
                replaced_all(description.content()?, values)?,
            ))
        })
        .collect();
    for part in deleted {
        tx.apply(DeleteElement::new(part))?;
    }
    // No gid of the pattern's is repeated: the node's, and those of what it
    // holds that is still there (descriptions, notes, tags).
    let gidded: Vec<ElementId> = created
        .iter()
        .filter(|part| {
            tx.document()
                .get(part.as_str())
                .is_some_and(|part| part.gid().is_some())
        })
        .cloned()
        .collect();
    if source.is_abstract() {
        tx.apply(SetFlag::new(id.clone(), Flag::IsAbstract, false))?;
        if let Some(form) = map.get(source.id().as_str()) {
            tx.apply(SetReferences::new(
                id.clone(),
                ReferenceEnd::AbstractForm,
                [ElementId::from(form.as_str())],
            ))?;
        }
    }
    for part in gidded {
        tx.apply(SetGid::remove(part))?;
    }
    if let Some(name) = name {
        tx.apply(SetName::new(id.clone(), name))?;
    }
    for (description, content) in texts {
        tx.apply(SetContent::new(description, content))?;
    }
    match identifier_tag {
        Some(tag) => tx.apply(SetContent::new(tag, LangString::new(identifier)))?,
        None => tx.apply(CreateTaggedValue::new(
            id.clone(),
            LangString::new(GSN_IDENTIFIER_KEY),
            LangString::new(identifier),
        ))?,
    };
    Ok(id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_token_is_replaced_once_and_a_value_is_not_read_again() {
        let values: HashMap<&str, &str> = [("{a}", "{b}"), ("{b}", "x")].into_iter().collect();
        assert_eq!(
            replaced("{a} and {b} and {c}", &values),
            "{b} and x and {c}"
        );
        assert_eq!(replaced("no token", &values), "no token");
        assert_eq!(replaced("{a}", &values), "{b}");
    }

    #[test]
    fn a_language_tag_is_kept() {
        let values: HashMap<&str, &str> = [("{c}", "open")].into_iter().collect();
        let text: MultiLangString = [
            LangString::new("{c} checks").with_lang("en"),
            LangString::new("{c} は検査する").with_lang("ja"),
        ]
        .into_iter()
        .collect();
        let new = replaced_all(&text, &values).expect("changed");
        assert_eq!(new.values()[0].content(), Some("open checks"));
        assert_eq!(new.values()[1].lang(), Some("ja"));
        assert_eq!(new.values()[1].content(), Some("open は検査する"));
    }
}
