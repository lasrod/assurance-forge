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
//!   elements has is removed. Neither it nor an instance keeps an id the
//!   case reserves, such as a counter goal's a review names (#1094, #1136):
//!   the copy gives the element another, and what names it in the copy
//!   follows.
//! - **The instances** (TP12). The Goal the use is made on stands for the
//!   pattern's top Goal (TP10); with none, the top Goal is added at the top
//!   level of the package shown. Each other node of the pattern is copied
//!   into the case once, once per instance of the solid ball whose branch
//!   holds it, or not at all when a hollow ball above it is not included
//!   (TP11): concrete, its `abstractForm` the copy's element when the
//!   pattern's is uninstantiated, each token in its name and statement
//!   replaced by its value, numbered by W10 (TP13), with no implementation
//!   constraint, ball, label, participant text, or `gid` on it or on
//!   anything it holds. Each of its texts is built in the case's own two
//!   languages alone, English and its second (LG4), as they were before
//!   the use; a text that holds neither is built as it is, and the copy
//!   keeps every language (#1222). The pattern's
//!   lines are made between the instances, as an add makes a line (W1 to
//!   W7): an inference whose premise is below a solid ball takes every
//!   instance as a premise.
//!
//! A ball under a solid ball (T7) is asked once per instance of the outer
//! one, and its count may differ for each (GSN v3 §2:8.2.7): an answer names
//! the instance it is given for by `within`, the row of each solid ball whose
//! branch holds it, outermost first. A ball under a hollow ball is asked only
//! where the hollow ball is included.
//!
//! A choice (T9; R37) is answered by the alternatives the instance keeps:
//! exactly `m` for a label "m of n", one at least with any other label. The
//! use builds the chosen alternatives' branches and no diamond, as a
//! concrete argument holds no choice (GSN v3 §1:3.1.3), and asks no ball or
//! choice of a branch left out: an alternative acts as a hollow ball would
//! on its line, included when chosen. A parameter is asked as for a hollow
//! ball, whatever is chosen (TP11). A choice inside a solid ball's branch is
//! answered per instance of it, `within` as for a ball. A Goal has one
//! choice below it at most, as the editor makes it (W83).
//!
//! A ball on the line into a choice (G5-Q1, decided 13 December 2026: the
//! choice's, as a ball on the line into a Strategy is the Strategy's) holds
//! the choice in its branch: "for each of n items, choose m of the
//! alternatives" (GSN v3 §2:8.1.6). A solid one is asked first, its list's
//! columns the parameters its alternatives use, and the choice answered
//! once per instance; a hollow one, where included, asks the choice once.
//! The alternatives chosen for every instance support the Goal's instance
//! through one inference, as an inference whose premise is below a solid
//! ball takes every instance as a premise.
//!
//! An assurance claim point on a line of the pattern (E11, #962) belongs to
//! the line's relationship: each relationship the use makes names, by its
//! `metaClaim`, an instance of its own of the confidence `Claim`, with the
//! confidence argument below it, built as the pattern's nodes are. A Claim
//! numbered `ACPn` is numbered so again (W34). One in a package of its own
//! is built in a new argument package beside the use's, as W34 makes one,
//! named as the pattern's with the Claim's new identifier in the place of
//! the pattern's. A line the answers leave out takes its points with it.
//!
//! What a use does not build is refused with a code: anything but
//! Goals, Strategies, Solutions, Contexts, Assumptions and Justifications
//! joined by support and context lines under one top Goal, with the
//! assurance claim points on those lines (AF-EDIT-100):
//! a ball the view does not draw, a node that names anything by reference
//! (an expression in its description among them), a line into a ball's or
//! an alternative's branch from outside it besides its own (an assurance
//! claim point's Claim shared with a line outside it among them), a
//! confidence argument's package that holds anything but one argument, a
//! relationship to a relationship, which GSN does not draw (E7), and a choice
//! that is not between Goals, or whose label asks more alternatives than
//! it has; and content the pattern
//! keeps unread that holds an id, or names an element a copy gives another
//! id, one the case has or reserves (#1136). A line whose note, tag or
//! description names an element by reference, or whose description has a
//! token of a list below it that nothing would say was left, is refused with
//! AF-EDIT-145 (#1770).

use std::collections::{HashMap, HashSet};

use sacm::edit::{
    self, BatchError, BatchMutation, CopyElements, CreateArgumentPackage, CreateAssertedContext,
    CreateAssertedEvidence, CreateAssertedInference, CreateDescription, CreateTaggedValue,
    DeleteElement, SetAssertionDeclaration, SetContent, SetFlag, SetGid, SetName, SetReferences,
};
use sacm::model::{
    AssertionDeclaration, Document, ElementId, ElementKind as SacmKind, Flag, LangString,
    MultiLangString, ReferenceEnd, SacmElement,
};

use super::acp::ACP_PREFIX;
use super::{AddError, Identifiers, Refusal, Target, plan};
use crate::ElementKind;
use crate::pattern::{PATTERN_PARTICIPANT_KEY, PatternTopic, is_pattern, pattern_text};
use crate::view::{
    Code, EdgeKind, GSN_IDENTIFIER_KEY, MULTIPLICITY_KEY, MULTIPLICITY_LABEL_KEY, MultiplicityKind,
    NodeKind, View, choice_label_bound, choice_label_values,
};
use af_terms::scope::pattern_packages;
use af_terms::text::EditLanguages;
use af_terms::tokens::tokens;

/// A parameter a use asks a value for (TP11): its token and what it means.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FormParameter {
    /// The token, braces and all, such as `{command}`.
    pub token: String,
    /// Its definition, read in the language asked; `None` when it has none
    /// or no term declares it.
    pub definition: Option<String>,
    /// The `lang` of the definition's value read (#1190): `None` for one in
    /// no language.
    pub definition_language: Option<String>,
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
    /// The `lang` of the statement's value read (#1190): `None` for one in
    /// no language.
    pub statement_language: Option<String>,
    /// A solid ball's label: what the count must satisfy (Table 1:3-1),
    /// which the user reads and the tool does not check.
    pub label: Option<String>,
    /// The `lang` of the label's value read (#1190).
    pub label_language: Option<String>,
    /// A solid ball's columns: the parameters every use of which is in its
    /// branch, and in no inner solid ball's, which vary per instance. Empty
    /// for a hollow ball.
    pub parameters: Vec<FormParameter>,
    /// The element of the innermost other ball whose branch holds this one,
    /// solid or hollow (T7), or of the choice one of whose alternatives'
    /// branches holds it (T9), `alternative` naming that alternative: the
    /// ball is asked once per instance of each solid ball around it, and
    /// only where each hollow ball around it is included and each
    /// alternative around it chosen. `None` for a ball nothing holds.
    pub within: Option<String>,
    /// When `within` is a choice: the alternative whose branch holds it.
    pub alternative: Option<String>,
    /// A ball on the line into a choice (G5-Q1): the GSN identifier of the
    /// Goal above the choice, which names it as it names the choice; its
    /// `identifier` is then empty, a choice having none, and its
    /// `statement` the choice's label. `None` for a ball on any other line.
    pub choice: Option<String>,
}

/// An alternative of a choice (T9): a Goal below the diamond.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FormAlternative {
    /// The SACM id of the pattern's Goal.
    pub element: String,
    /// Its GSN identifier in the pattern.
    pub identifier: String,
    /// Its statement, in the language asked.
    pub statement: Option<String>,
    /// The `lang` of the statement's value read (#1190).
    pub statement_language: Option<String>,
}

/// A choice a use asks about (T9; R37): which of its alternatives the
/// instance keeps.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FormChoice {
    /// The SACM id of the pattern's choice, its `ArgumentReasoning`.
    pub element: String,
    /// The GSN identifier of the Goal above it, which the dialog names it by.
    pub goal: String,
    /// Its label, in the language asked.
    pub label: Option<String>,
    /// The `lang` of the label's value read (#1190).
    pub label_language: Option<String>,
    /// The number to choose, `m` of a label "m of n" (R37); `None` for any
    /// other label or none: one at least, up to all.
    pub bound: Option<u32>,
    /// Its alternatives, in the pattern's order.
    pub alternatives: Vec<FormAlternative>,
    /// As a ball's `within`: the innermost ball, or choice with
    /// `alternative`, whose branch holds the choice.
    pub within: Option<String>,
    pub alternative: Option<String>,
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
    /// The `lang` of the name, the intent, the applicability and the
    /// consequences read (#1190): `None` for one in no language.
    pub name_language: Option<String>,
    pub intent_language: Option<String>,
    pub applicability_language: Option<String>,
    pub consequences_language: Option<String>,
    /// The SACM id of the pattern's top Goal.
    pub top: String,
    /// Its statement, in the language asked, tokens and all: what the
    /// Goal the use is made on may take (TP10).
    pub top_statement: Option<String>,
    /// The `lang` of its value read (#1190).
    pub top_statement_language: Option<String>,
    /// The parameters asked once: used above every ball, or not all within
    /// one solid ball's branch.
    pub parameters: Vec<FormParameter>,
    pub balls: Vec<FormBall>,
    /// The choices, in the pattern's order from its top (T9).
    pub choices: Vec<FormChoice>,
}

/// The answer for one choice (T9), for one instance of the solid balls
/// around it: `within` as a ball's answer has it, and the SACM ids of the
/// alternatives the instance keeps.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChoiceAnswer {
    pub element: String,
    pub within: Vec<usize>,
    pub chosen: Vec<String>,
}

/// The answer for one ball (TP11), for one instance of the solid balls
/// around it (T7).
///
/// `within` names that instance: for each solid ball whose branch holds the
/// ball, outermost first, the index of its row in that ball's answer for the
/// instance around it. Empty for a ball no solid ball holds. A hollow ball
/// around it adds no index: the ball is answered only where it is included.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BallAnswer {
    /// A solid ball: one entry per instance, each the values of its
    /// columns, token and value.
    Many {
        element: String,
        within: Vec<usize>,
        instances: Vec<Vec<(String, String)>>,
    },
    /// A hollow ball: whether its branch is built.
    Optional {
        element: String,
        within: Vec<usize>,
        included: bool,
    },
}

impl BallAnswer {
    fn element(&self) -> &str {
        match self {
            BallAnswer::Many { element, .. } | BallAnswer::Optional { element, .. } => element,
        }
    }

    fn within(&self) -> &[usize] {
        match self {
            BallAnswer::Many { within, .. } | BallAnswer::Optional { within, .. } => within,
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
    /// The answer for each choice (T9).
    pub choices: &'a [ChoiceAnswer],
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
    /// The balls, in `order`'s order: element, kind, label; and each
    /// alternative of a choice, a gate on its line as a hollow ball is,
    /// before a ball on the same line, which it holds (T9).
    balls: Vec<(String, Gate, Option<String>)>,
    /// The choices, in `order`'s order (T9).
    choices: Vec<ChoiceShape>,
    /// The balls and alternatives whose branch holds each node, outermost
    /// first: indices into `balls`.
    chains: HashMap<String, Vec<usize>>,
    /// Each token, in the order first used, with the solid ball it is a
    /// column of.
    tokens: Vec<(String, Option<usize>)>,
    /// The assurance claim points on its lines (E11), in the view's order.
    points: Vec<Point>,
    /// The packages that hold a confidence argument of their own, each with
    /// the Claim at its top: built once per instance of that Claim.
    confidence: HashMap<String, String>,
}

/// An assurance claim point of the pattern (E11).
struct Point {
    relationship: String,
    /// The upper end of its relationship ([`upper`]), one instance of which
    /// the relationship is made for.
    upper: String,
    /// The confidence `Claim`.
    claim: String,
}

/// The upper end of `relationship` in the view: its reasoning Strategy, else
/// its target. A use makes the relationship once per instance of it. A
/// choice is no node of a use (T9), so it is none.
fn upper(relationship: SacmElement<'_>, is_choice: impl Fn(&str) -> bool) -> Option<String> {
    relationship
        .reasoning()
        .filter(|reasoning| !is_choice(reasoning.as_str()))
        .or(relationship.target())
        .map(|id| id.as_str().to_owned())
}

/// The id of the argument package that holds the element `id`.
fn held_in(document: &Document, id: &str) -> Option<String> {
    crate::view::package_of(document.get(id)?).map(|package| package.id().as_str().to_owned())
}

/// The packages of `pattern` that hold a confidence argument a point of
/// `points` names from a line in another package, each with its Claim (W34's
/// "confidence argument"), or AF-EDIT-100 for one a use would not build
/// whole: one that holds anything but the Claim, what is `below` it and
/// their lines, one several Claims of which are named, or one with a line in
/// from another package or out to one.
fn confidence_packages(
    pattern: &Document,
    view: &View,
    points: &[Point],
    below: impl Fn(&str) -> HashSet<String>,
) -> Result<HashMap<String, String>, Refusal> {
    let mut packages: HashMap<String, String> = HashMap::new();
    for point in points {
        let (Some(line), Some(own)) = (
            held_in(pattern, &point.relationship),
            held_in(pattern, &point.claim),
        ) else {
            return Err(Refusal::PatternNotBuilt);
        };
        if line == own {
            continue;
        }
        let claim = packages.entry(own).or_insert_with(|| point.claim.clone());
        if *claim != point.claim {
            return Err(Refusal::PatternNotBuilt);
        }
    }
    let lines: HashSet<&str> = view
        .edges
        .iter()
        .map(|edge| edge.relationship.as_str())
        .collect();
    for (package, claim) in &packages {
        let held = below(claim);
        let whole = pattern.get(package).is_some_and(|package| {
            Flag::ALL.iter().all(|flag| !package.flag(*flag))
                && package.children().all(|child| {
                    held.contains(child.id().as_str()) || lines.contains(child.id().as_str())
                })
        });
        let inside = |id: &str| held_in(pattern, id).as_deref() == Some(package.as_str());
        let apart = view.edges.iter().all(|edge| {
            let line = inside(&edge.relationship);
            inside(&edge.from) == line && inside(&edge.to) == line
        });
        if !whole || !apart {
            return Err(Refusal::PatternNotBuilt);
        }
    }
    Ok(packages)
}

/// What decides whether a branch is built, and how often: a ball, or an
/// alternative of a choice (T9), the index of its choice in
/// `Shape::choices`, built where the choice's answer keeps it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Gate {
    Many,
    Optional,
    Alternative(usize),
}

impl From<MultiplicityKind> for Gate {
    fn from(kind: MultiplicityKind) -> Self {
        match kind {
            MultiplicityKind::Many => Gate::Many,
            MultiplicityKind::Optional => Gate::Optional,
        }
    }
}

/// A choice of the pattern (T9; R37).
struct ChoiceShape {
    /// The SACM id of its `ArgumentReasoning`.
    element: String,
    /// The Goal above it.
    goal: String,
    /// `m` of a label "m of n"; `None` for any other.
    bound: Option<u32>,
    /// Its alternatives, the Goals below it, in the view's order.
    alternatives: Vec<String>,
}

/// The answers a use gives, as the gates read them.
#[derive(Clone, Copy)]
struct Answers<'b> {
    balls: &'b [BallAnswer],
    choices: &'b [ChoiceAnswer],
}

/// An instance of a pattern node in a use: for each solid ball whose branch
/// holds it, outermost first, the index of its row (T7).
type Path = Vec<usize>;

impl Shape {
    /// The node `id`, or the Claim an assurance claim point shows as its
    /// description (R17), which the view does not draw as one.
    fn node(&self, id: &str) -> Option<&crate::view::Node> {
        self.view
            .nodes
            .iter()
            .chain(&self.view.descriptions)
            .find(|node| node.id == id)
    }

    /// The identifier the next instance of `node` takes (W10): a confidence
    /// Claim numbered `ACPn` in the pattern, as W34 numbers one, is numbered
    /// so again; any other node by its kind.
    fn numbered(&self, node: &crate::view::Node, numbers: &mut Identifiers) -> String {
        let acp = self.points.iter().any(|point| point.claim == node.id)
            && node
                .identifier
                .strip_prefix(ACP_PREFIX)
                .is_some_and(|number| {
                    !number.is_empty() && number.bytes().all(|byte| byte.is_ascii_digit())
                });
        if acp {
            numbers.next_prefixed(ACP_PREFIX)
        } else {
            numbers.next(node.kind.element_kind().unwrap_or(ElementKind::Goal))
        }
    }

    /// The balls whose branch holds `node`, outermost first.
    fn chain(&self, node: &str) -> &[usize] {
        self.chains.get(node).map_or(&[], Vec::as_slice)
    }

    /// The balls around ball `ball`: those whose branch holds its element
    /// and that hold it, outermost first. An alternative holds a ball on its
    /// own line (T9).
    fn around(&self, ball: usize) -> &[usize] {
        let chain = self.chain(&self.balls[ball].0);
        let at = chain
            .iter()
            .position(|each| *each == ball)
            .unwrap_or(chain.len());
        &chain[..at]
    }

    /// The solid balls whose branch holds `node`, outermost first.
    fn solids(&self, node: &str) -> Vec<usize> {
        self.chain(node)
            .iter()
            .copied()
            .filter(|ball| self.balls[*ball].1 == Gate::Many)
            .collect()
    }

    /// The index of the choice whose element is `node`.
    fn choice(&self, node: &str) -> Option<usize> {
        self.choices
            .iter()
            .position(|choice| choice.element == node)
    }

    /// What holds whatever the gates `around` hold, innermost, as a form
    /// names it: a ball's element, or a choice's with the alternative.
    fn holder(&self, around: &[usize]) -> (Option<String>, Option<String>) {
        match around.last().map(|ball| &self.balls[*ball]) {
            Some((element, Gate::Alternative(choice), _)) => (
                Some(self.choices[*choice].element.clone()),
                Some(element.clone()),
            ),
            Some((element, ..)) => (Some(element.clone()), None),
            None => (None, None),
        }
    }

    /// The columns of solid ball `ball`: the tokens that vary per instance
    /// of it.
    fn columns(&self, ball: usize) -> Vec<&str> {
        self.tokens
            .iter()
            .filter(|(_, column)| *column == Some(ball))
            .map(|(token, _)| token.as_str())
            .collect()
    }
}

/// The answer `balls` give for ball `ball` of `shape` in the instance
/// `within` of the solid balls around it.
fn answer<'b>(
    shape: &Shape,
    balls: &'b [BallAnswer],
    ball: usize,
    within: &[usize],
) -> Option<&'b BallAnswer> {
    balls
        .iter()
        .find(|answer| answer.element() == shape.balls[ball].0 && answer.within() == within)
}

/// The answer `choices` give for choice `choice` of `shape` in the
/// instance `within` of the solid balls around it (T9).
fn choice_answer<'b>(
    shape: &Shape,
    choices: &'b [ChoiceAnswer],
    choice: usize,
    within: &[usize],
) -> Option<&'b ChoiceAnswer> {
    choices
        .iter()
        .find(|answer| answer.element == shape.choices[choice].element && answer.within == within)
}

/// The instances that `balls` give for what the balls `chain` hold,
/// outermost first (T7): one per row of each solid ball, in the instance
/// around it, none where a hollow ball is not included. `None` when a ball
/// of `chain` is not answered for an instance it is asked for.
fn paths(shape: &Shape, answers: Answers<'_>, chain: &[usize]) -> Option<Vec<Path>> {
    Some(
        marked_paths(shape, answers, chain)?
            .into_iter()
            .filter_map(|(path, built)| built.then_some(path))
            .collect(),
    )
}

/// As [`paths`], with each instance marked built or not: an instance under a
/// hollow ball left out is kept, not built, so that an answer given there is
/// told from one for an instance the pattern does not have. A use recorded
/// before T7 answered every ball once, those under a hollow ball left out
/// included. Nothing under a solid ball is kept there. An alternative is a
/// hollow ball whose answer is its choice's (T9): built where chosen.
fn marked_paths(shape: &Shape, answers: Answers<'_>, chain: &[usize]) -> Option<Vec<(Path, bool)>> {
    let mut paths: Vec<(Path, bool)> = vec![(Vec::new(), true)];
    for ball in chain {
        let mut next = Vec::new();
        for (path, built) in paths {
            let gate = shape.balls[*ball].1;
            if !built {
                if gate != Gate::Many {
                    next.push((path, false));
                }
                continue;
            }
            if let Gate::Alternative(choice) = gate {
                let answer = choice_answer(shape, answers.choices, choice, &path)?;
                let chosen = answer.chosen.contains(&shape.balls[*ball].0);
                next.push((path, chosen));
                continue;
            }
            match answer(shape, answers.balls, *ball, &path)? {
                BallAnswer::Many { instances, .. } => {
                    for row in 0..instances.len() {
                        let mut deeper = path.clone();
                        deeper.push(row);
                        next.push((deeper, true));
                    }
                }
                BallAnswer::Optional { included, .. } => next.push((path, *included)),
            }
        }
        paths = next;
    }
    Some(paths)
}

/// Whether one of two instances is the other or holds it: a node no solid
/// ball holds has one instance for every row, a node in a solid ball's
/// branch one per row of it.
fn on_path(one: &[usize], other: &[usize]) -> bool {
    one.iter().zip(other).all(|(a, b)| a == b)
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

/// The key of the tag `tag`.
fn key_of(tag: SacmElement<'_>) -> Option<&str> {
    tag.key()
        .and_then(|key| key.values().first())
        .and_then(|value| value.content())
}

/// What a line's relationship holds that each line made of it holds too
/// (#1770): its descriptions, notes and tags. Not a constraint nor a
/// participant's text, the pattern's alone on a node too (W81): SACM 2.3
/// §8.6 has a constraint on an abstract element only, and what is built is
/// concrete.
fn line_parts<'d>(relationship: SacmElement<'d>) -> impl Iterator<Item = SacmElement<'d>> {
    relationship.children().filter(|held| {
        held.kind() != SacmKind::ImplementationConstraint
            && key_of(*held) != Some(PATTERN_PARTICIPANT_KEY)
    })
}

/// The relationship of the line [`Refusal::PatternLine`] refuses `pattern`
/// for; `None` when it is not refused so.
pub fn unbuilt_line(pattern: &Document, language: &str) -> Option<String> {
    let mut line = None;
    let _ = shape_naming(pattern, language, &mut line);
    line
}

/// Reads the shape of `pattern` (TP10, TP11), or why a use cannot be built
/// from it.
fn shape(pattern: &Document, language: &str) -> Result<Shape, Refusal> {
    shape_naming(pattern, language, &mut None)
}

/// [`shape`], `line` set to the relationship of the line it is refused for.
fn shape_naming(
    pattern: &Document,
    language: &str,
    line: &mut Option<String>,
) -> Result<Shape, Refusal> {
    if !is_pattern(pattern) {
        return Err(Refusal::NotAPattern);
    }
    // Before its view is made, which every reading of a pattern begins with.
    if crate::lines::too_many(pattern) {
        return Err(Refusal::PatternLines);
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
    // context lines, the ACPs on those lines with every element they name
    // drawn (#962), no interface (which the view leaves out
    // without a code since #1327, drawn as the public decorator), and
    // nothing the view leaves out: no ball it does not draw (AF-VIEW-016
    // to AF-VIEW-018), no `metaClaim` it does not (AF-VIEW-012), which a
    // use would drop, and no end it cannot place (AF-VIEW-009). A
    // description an ACP shows is left out as a node, and built (R17).
    // A node, and what it holds, names nothing by reference: an expression
    // in a description names a term of the pattern by its pattern id, which
    // an instance in the case would name across TP5's scopes, or name
    // nothing.
    let unbuilt = view
        .unplaced
        .iter()
        .any(|unplaced| unplaced.code != Code::AcpDescription)
        || pattern
            .elements()
            .any(|element| element.kind() == SacmKind::ArgumentPackageInterface)
        || view.findings.iter().any(|finding| {
            matches!(
                finding.code,
                Code::MultiplicityNotDrawn
                    | Code::MultiplicityAmbiguous
                    | Code::MultiplicityLabelNotDrawn
                    | Code::ChoiceNotDrawn
                    | Code::ChoiceBoundsDiffer
                    | Code::MetaClaimNotDrawn
                    | Code::EndNotPlaced
            )
        })
        || view.nodes.iter().chain(&view.descriptions).any(|node| {
            (node.kind.element_kind().is_none() && node.kind != NodeKind::Choice)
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
    // What a line holds is built as what a node holds is (W109, #1770), so
    // it names nothing by reference either.
    if let Some(edge) = view.edges.iter().find(|edge| {
        pattern
            .get(&edge.relationship)
            .is_some_and(|relationship| line_parts(relationship).any(names_by_reference))
    }) {
        *line = Some(edge.relationship.clone());
        return Err(Refusal::PatternLine);
    }
    let mut down: HashMap<String, Vec<usize>> = HashMap::new();
    for (index, edge) in view.edges.iter().enumerate() {
        down.entry(edge.from.clone()).or_default().push(index);
    }
    let is_choice = |id: &str| {
        view.nodes
            .iter()
            .any(|node| node.id == id && node.kind == NodeKind::Choice)
    };
    let points: Vec<Point> = view
        .acps
        .iter()
        .filter_map(|acp| {
            Some(Point {
                relationship: acp.relationship.clone(),
                upper: upper(pattern.get(&acp.relationship)?, is_choice)?,
                claim: acp.claim.clone(),
            })
        })
        .collect();
    if points.len() != view.acps.len() {
        return Err(Refusal::PatternNotBuilt);
    }
    // What is below a node: its lines' lower ends, in the view's order, then
    // the confidence arguments of the lines made for it, which are built
    // where it is.
    let steps = |node: &str| -> Vec<&str> {
        let lines = down.get(node).into_iter().flatten();
        lines
            .map(|index| view.edges[*index].to.as_str())
            .chain(
                points
                    .iter()
                    .filter(|point| point.upper == node)
                    .map(|point| point.claim.as_str()),
            )
            .collect()
    };
    // Pre-order from the top; every node is reached from it.
    let mut order: Vec<String> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    let mut stack = vec![top.clone()];
    while let Some(node) = stack.pop() {
        if !seen.insert(node.clone()) {
            continue;
        }
        for below in steps(&node).into_iter().rev() {
            stack.push(below.to_owned());
        }
        order.push(node);
    }
    let mut drawn = view.nodes.iter().chain(&view.descriptions);
    if drawn.any(|node| !seen.contains(&node.id)) {
        return Err(Refusal::PatternTopNotOneGoal);
    }
    let choices = choices(pattern, &view, &order)?;
    let mut balls: Vec<(String, Gate, Option<String>)> = Vec::new();
    for node in &order {
        // An alternative holds a ball on its own line (§2:8.1.6: "just
        // prior to the sink", a multiplicity over that relation only).
        if let Some(choice) = choices
            .iter()
            .position(|choice| choice.alternatives.contains(node))
        {
            balls.push((node.clone(), Gate::Alternative(choice), None));
        }
        if let Some(ball) = view
            .edges
            .iter()
            .find(|edge| edge.to == *node)
            .and_then(|edge| edge.multiplicity.as_ref())
        {
            balls.push((node.clone(), ball.kind.into(), ball.label.clone()));
        }
    }
    let branch = |root: &str| -> HashSet<String> {
        let mut held = HashSet::new();
        let mut stack = vec![root.to_owned()];
        while let Some(node) = stack.pop() {
            if held.insert(node.clone()) {
                stack.extend(steps(&node).into_iter().map(str::to_owned));
            }
        }
        held
    };
    let branches: Vec<HashSet<String>> =
        balls.iter().map(|(element, ..)| branch(element)).collect();
    // A ball's branch, or an alternative's, is built per instance, or left
    // out, as a whole: no line comes into it from outside but its own. A node there with
    // a second parent outside it (§1:2.2.2) would be copied per instance
    // under one parent, or dropped while the other still needs it. So would
    // a confidence argument that a line outside it names too.
    for ((element, ..), held) in balls.iter().zip(&branches) {
        for node in held {
            let outside = view
                .edges
                .iter()
                .filter(|edge| !edge.to_relationship && edge.to == *node)
                .filter(|edge| node == element || !held.contains(&edge.from))
                .count();
            let named = points.iter().any(|point| {
                point.claim == *node && (node == element || !held.contains(&point.upper))
            });
            if named || outside > usize::from(node == element) {
                return Err(Refusal::PatternNotBuilt);
            }
        }
    }
    // A ball in a solid ball's branch is asked per instance of the outer
    // one (T7, §2:8.2.7).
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
    let confidence = confidence_packages(pattern, &view, &points, branch)?;
    // A choice is not built (T9), so its label's tokens are not asked.
    let mut users: Vec<(String, Vec<String>)> = Vec::new();
    for node in order
        .iter()
        .filter(|node| !choices.iter().any(|choice| choice.element == **node))
    {
        for token in crate::parameters::node_tokens(pattern, node) {
            match users.iter_mut().find(|(each, _)| *each == token) {
                Some((_, nodes)) => nodes.push(node.clone()),
                None => users.push((token, vec![node.clone()])),
            }
        }
    }
    // The description of a line uses a token as its upper end does, for
    // whose instance the line is made (W109, #1770): each such line, with
    // its upper end and the solid balls it is above. Those it leads to, by
    // its lower ends or the confidence arguments on it.
    let mut lines: Vec<(&str, String, HashSet<usize>, Vec<String>)> = Vec::new();
    let mut seen: HashSet<&str> = HashSet::new();
    for edge in &view.edges {
        if !seen.insert(edge.relationship.as_str()) {
            continue;
        }
        let tokens = crate::parameters::line_tokens(pattern, &edge.relationship);
        let Some(upper) = pattern
            .get(&edge.relationship)
            .filter(|_| !tokens.is_empty())
            .and_then(|relationship| upper(relationship, is_choice))
        else {
            continue;
        };
        let lower = view
            .edges
            .iter()
            .filter(|each| each.relationship == edge.relationship)
            .map(|each| each.to.as_str());
        let claims = points
            .iter()
            .filter(|point| point.relationship == edge.relationship)
            .map(|point| point.claim.as_str());
        let below: HashSet<String> = lower.chain(claims).flat_map(branch).collect();
        let above = (0..balls.len())
            .filter(|ball| !branches[*ball].contains(&upper) && below.contains(&balls[*ball].0))
            .collect();
        for token in &tokens {
            if !users.iter().any(|(each, _)| each == token) {
                users.push((token.clone(), Vec::new()));
            }
        }
        lines.push((edge.relationship.as_str(), upper, above, tokens));
    }
    // A token kept is said of the line built (AF-GSN-033) where the pattern
    // declares it and an end of the line is an instance whatever is
    // answered: not a choice, which is not built, nor an end that may be
    // left out while another is built.
    let declared: HashSet<String> = crate::parameters::parameters(pattern, language)
        .into_iter()
        .map(|parameter| parameter.token)
        .collect();
    let uninstantiated = |id: &ElementId| pattern.get(id).is_some_and(SacmElement::is_abstract);
    let always = |id: &ElementId, upper: &str| {
        let gates = |node: &str| chains.get(node).into_iter().flatten();
        gates(id.as_str())
            .all(|ball| balls[*ball].1 == Gate::Many || gates(upper).any(|each| each == ball))
    };
    let said = |relationship: &str, upper: &str| {
        pattern.get(relationship).is_some_and(|line| {
            line.target().is_some_and(uninstantiated)
                || line
                    .reasoning()
                    .is_some_and(|id| !is_choice(id.as_str()) && uninstantiated(id))
                || line.sources().iter().all(uninstantiated)
                || line
                    .sources()
                    .iter()
                    .any(|id| uninstantiated(id) && always(id, upper))
        })
    };
    // A token is a column of the innermost solid ball whose branch holds
    // every use of it (TP11): the balls that hold them all are nested, so
    // the smallest branch is the innermost. But a line above the ball takes
    // it from no list: it is made once for all the ball's instances, which
    // each have their own value, so it keeps the token, and is refused where
    // nothing would say so.
    let mut tokens: Vec<(String, Option<usize>)> = Vec::new();
    for (token, nodes) in users {
        let using = || lines.iter().filter(|(.., tokens)| tokens.contains(&token));
        let column = (0..balls.len())
            .filter(|ball| {
                let held = &branches[*ball];
                balls[*ball].1 == Gate::Many
                    && nodes.iter().all(|node| held.contains(node))
                    && using()
                        .all(|(_, upper, above, _)| held.contains(upper) || above.contains(ball))
                    && (!nodes.is_empty() || using().any(|(_, upper, ..)| held.contains(upper)))
            })
            .min_by_key(|ball| branches[*ball].len());
        if let Some(ball) = column
            && let Some((relationship, ..)) = using().find(|(relationship, upper, ..)| {
                !branches[ball].contains(upper)
                    && !(declared.contains(&token) && said(relationship, upper))
            })
        {
            *line = Some((*relationship).to_owned());
            return Err(Refusal::PatternLine);
        }
        tokens.push((token, column));
    }
    Ok(Shape {
        view,
        top,
        order,
        down,
        balls,
        choices,
        chains,
        tokens,
        points,
        confidence,
    })
}

/// The choices of the pattern whose view is `view`, in `order` (T9; R37),
/// or AF-EDIT-100 for one a use does not build faithfully: a choice is
/// between Goals, below one Goal, and its bound no more than its
/// alternatives. A ball on the line into it is the choice's (G5-Q1), read
/// as any ball is. A Strategy above or below it (G5-Q2) is no Goal.
fn choices(pattern: &Document, view: &View, order: &[String]) -> Result<Vec<ChoiceShape>, Refusal> {
    let kind = |id: &str| {
        view.nodes
            .iter()
            .find(|node| node.id == id)
            .map(|node| node.kind)
    };
    let mut found = Vec::new();
    for node in order
        .iter()
        .filter(|node| kind(node) == Some(NodeKind::Choice))
    {
        let into: Vec<&crate::view::Edge> =
            view.edges.iter().filter(|edge| edge.to == *node).collect();
        let goal = match into.as_slice() {
            [edge]
                if edge.kind == EdgeKind::SupportedBy
                    && kind(&edge.from) == Some(NodeKind::Goal) =>
            {
                edge.from.clone()
            }
            _ => return Err(Refusal::PatternNotBuilt),
        };
        // A second choice below the same Goal: the editor makes one over all
        // its support lines (W83), and the dialog names a choice by its Goal.
        if found.iter().any(|choice: &ChoiceShape| choice.goal == goal) {
            return Err(Refusal::PatternNotBuilt);
        }
        let below: Vec<&crate::view::Edge> = view
            .edges
            .iter()
            .filter(|edge| edge.from == *node)
            .collect();
        if below.is_empty()
            || below.iter().any(|edge| {
                edge.kind != EdgeKind::SupportedBy || kind(&edge.to) != Some(NodeKind::Goal)
            })
        {
            return Err(Refusal::PatternNotBuilt);
        }
        let mut alternatives: Vec<String> = Vec::new();
        for edge in below {
            if !alternatives.contains(&edge.to) {
                alternatives.push(edge.to.clone());
            }
        }
        let bound = pattern.get(node).and_then(|element| {
            let values = choice_label_values(element);
            choice_label_bound(values.iter().map(String::as_str))
        });
        if bound.is_some_and(|m| usize::try_from(m).map_or(true, |m| m > alternatives.len())) {
            return Err(Refusal::PatternNotBuilt);
        }
        found.push(ChoiceShape {
            element: node.clone(),
            goal,
            bound,
            alternatives,
        });
    }
    Ok(found)
}

/// What a use of `pattern` asks (TP11), its texts read in `language`.
///
/// # Errors
///
/// AF-EDIT-094 for a file that is not a pattern; AF-EDIT-095 for one with
/// no identifier or no version (TP14); AF-EDIT-098 when its top is not one
/// Goal; AF-EDIT-100 for what a use does not build, AF-EDIT-145 for a line
/// whose texts it cannot ([`unbuilt_line`] names it); AF-EDIT-146 for more
/// lines than a file is opened with.
pub fn pattern_form(pattern: &Document, language: &str) -> Result<PatternForm, Refusal> {
    let shape = shape(pattern, language)?;
    let declared = crate::parameters::parameters(pattern, language);
    // The `lang` of the value a text of the element `id` is read in (#1190).
    let language_of = |id: &str, field: super::TextField| {
        let values = super::text_values(pattern, id, field);
        af_terms::text::in_language_tag(pattern, &values, language).map(str::to_owned)
    };
    let parameter = |token: &str| {
        let declaring = declared.iter().find(|parameter| parameter.token == token);
        FormParameter {
            token: token.to_owned(),
            definition: declaring.and_then(|parameter| parameter.definition.clone()),
            definition_language: declaring
                .filter(|parameter| parameter.definition.is_some())
                .and_then(|parameter| language_of(&parameter.id, super::TextField::Statement)),
        }
    };
    let node = |id: &str| shape.view.nodes.iter().find(|node| node.id == id);
    let text = |topic| pattern_text(pattern, topic, language);
    let text_language = |topic| crate::pattern::topic_language(pattern, topic, language);
    Ok(PatternForm {
        name_language: text_language(PatternTopic::Name),
        intent_language: text_language(PatternTopic::Intent),
        applicability_language: text_language(PatternTopic::Applicability),
        consequences_language: text_language(PatternTopic::Consequences),
        name: text(PatternTopic::Name),
        identifier: text(PatternTopic::Identifier).unwrap_or_default(),
        version: text(PatternTopic::Version).unwrap_or_default(),
        intent: text(PatternTopic::Intent),
        applicability: text(PatternTopic::Applicability),
        consequences: text(PatternTopic::Consequences),
        top: shape.top.clone(),
        top_statement: node(&shape.top).and_then(|top| top.statement.clone()),
        top_statement_language: node(&shape.top).and_then(|top| top.statement_language.clone()),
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
            .filter_map(|(index, (element, gate, label))| {
                let kind = match gate {
                    Gate::Many => MultiplicityKind::Many,
                    Gate::Optional => MultiplicityKind::Optional,
                    Gate::Alternative(_) => return None,
                };
                let (within, alternative) = shape.holder(shape.around(index));
                let choice = shape.choice(element).map(|choice| {
                    node(&shape.choices[choice].goal)
                        .map(|node| node.identifier.clone())
                        .unwrap_or_default()
                });
                Some(FormBall {
                    element: element.clone(),
                    // A choice shows no identifier (R37): the view's is its id.
                    identifier: node(element)
                        .filter(|_| choice.is_none())
                        .map(|node| node.identifier.clone())
                        .unwrap_or_default(),
                    kind,
                    statement: node(element).and_then(|node| node.statement.clone()),
                    statement_language: node(element)
                        .and_then(|node| node.statement_language.clone()),
                    label: label.clone(),
                    label_language: label
                        .as_ref()
                        .and_then(|_| language_of(element, super::TextField::MultiplicityLabel)),
                    parameters: shape.columns(index).into_iter().map(parameter).collect(),
                    within,
                    alternative,
                    choice,
                })
            })
            .collect(),
        choices: shape
            .choices
            .iter()
            .map(|choice| {
                let (within, alternative) = shape.holder(shape.chain(&choice.element));
                FormChoice {
                    element: choice.element.clone(),
                    goal: node(&choice.goal)
                        .map(|node| node.identifier.clone())
                        .unwrap_or_default(),
                    label: node(&choice.element).and_then(|node| node.statement.clone()),
                    label_language: node(&choice.element)
                        .and_then(|node| node.statement_language.clone()),
                    bound: choice.bound,
                    alternatives: choice
                        .alternatives
                        .iter()
                        .map(|element| FormAlternative {
                            element: element.clone(),
                            identifier: node(element)
                                .map(|node| node.identifier.clone())
                                .unwrap_or_default(),
                            statement: node(element).and_then(|node| node.statement.clone()),
                            statement_language: node(element)
                                .and_then(|node| node.statement_language.clone()),
                        })
                        .collect(),
                    within,
                    alternative,
                }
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
/// pre-order, when the copy has the same content (TP14): the same tree, kinds,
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
    // A value's language, content, and the element its expression names, in
    // the file or outside it by an `href`.
    let read = |value: &LangString, copied: bool| {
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
            value.expression_href().cloned(),
        )
    };
    let texts = |text: Option<&MultiLangString>, copied: bool| -> Vec<_> {
        text.into_iter()
            .flat_map(|text| text.values())
            .map(|value| read(value, copied))
            .collect()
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
        // The root's holder is the file, the copy's the case.
        let in_place = from.id() == root.id()
            || from.parent().map(|parent| mapped(parent.id().as_str()))
                == to.parent().map(|parent| parent.id().as_str().to_owned());
        let same = in_place
            && from.kind() == to.kind()
            && from.name().map(|name| read(name, false)) == to.name().map(|name| read(name, true))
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
/// (TP14, [`same_copy`]): every element of its roots in pre-order, with the
/// place of what holds it, its kind, name, texts, values, flags and declarations, and each reference,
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
    let read = |value: &LangString, label: bool| {
        let content = value.content().map(|content| {
            if label {
                mapped(content)
            } else {
                format!("{content:?}")
            }
        });
        format!(
            "{:?}|{content:?}|{:?}|{:?}",
            value.lang(),
            value.expression().map(|id| mapped(id.as_str())),
            value.expression_href()
        )
    };
    let texts = |text: Option<&MultiLangString>, label: bool| -> Vec<String> {
        text.into_iter()
            .flat_map(|text| text.values())
            .map(|value| read(value, label))
            .collect()
    };
    let mut key = String::new();
    for element in &elements {
        let label = element
            .key()
            .and_then(|key| key.values().first())
            .and_then(|value| value.content())
            == Some(MULTIPLICITY_LABEL_KEY);
        let line = format!(
            "{:?}|{:?}|{:?}|{:?}|{:?}|{:?}|{:?}|{:?}|{:?}|{:?}\n",
            element.parent().map(|parent| mapped(parent.id().as_str())),
            element.kind(),
            element.name().map(|name| read(name, false)),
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
/// exactly those the form asks, each value given (AF-EDIT-101). A ball is
/// asked once per instance of the solid balls around it, and only where the
/// hollow balls around it are included (T7). Under a hollow ball left out,
/// an answer is not asked but is taken, well formed, and nothing is built
/// from it: T4 asked every ball once, so a use it recorded answers them.
/// A choice is answered as a ball is, and where an alternative is not
/// chosen, nothing in its branch is asked (T9); AF-EDIT-115 for a choice
/// answered with a number of alternatives its label does not allow, of those
/// chosen the ones that are built.
fn answers_refusal(shape: &Shape, request: &PatternUse<'_>) -> Option<Refusal> {
    let answers = Answers {
        balls: request.balls,
        choices: request.choices,
    };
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
    if !values_fit {
        return Some(Refusal::PatternAnswers);
    }
    // The balls in the pattern's order from its top, so a ball's answers
    // are checked before those of the balls inside it are asked.
    let mut asked = 0;
    for (index, (element, kind, _)) in shape.balls.iter().enumerate() {
        if matches!(kind, Gate::Alternative(_)) {
            continue;
        }
        let columns = shape.columns(index);
        let Some(within) = marked_paths(shape, answers, shape.around(index)) else {
            return Some(Refusal::PatternAnswers);
        };
        for (path, built) in within {
            let answers: Vec<&BallAnswer> = request
                .balls
                .iter()
                .filter(|answer| answer.element() == element && answer.within() == path)
                .collect();
            if !built && answers.is_empty() {
                continue;
            }
            asked += 1;
            let fits = match (kind, answers.as_slice()) {
                (Gate::Optional, [BallAnswer::Optional { .. }]) => true,
                (Gate::Many, [BallAnswer::Many { instances, .. }]) => {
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
            };
            if !fits {
                return Some(Refusal::PatternAnswers);
            }
        }
    }
    if request.balls.len() != asked {
        return Some(Refusal::PatternAnswers);
    }
    // Each choice, where it is asked: one answer, each alternative chosen
    // one of its own and chosen once, as many as its label allows.
    let mut asked = 0;
    for choice in &shape.choices {
        let Some(within) = marked_paths(shape, answers, shape.chain(&choice.element)) else {
            return Some(Refusal::PatternAnswers);
        };
        for (path, built) in within {
            let given: Vec<&ChoiceAnswer> = request
                .choices
                .iter()
                .filter(|answer| answer.element == choice.element && answer.within == path)
                .collect();
            if !built && given.is_empty() {
                continue;
            }
            asked += 1;
            let [answer] = given.as_slice() else {
                return Some(Refusal::PatternAnswers);
            };
            let chosen: HashSet<&String> = answer.chosen.iter().collect();
            if chosen.len() != answer.chosen.len()
                || !chosen
                    .iter()
                    .all(|alternative| choice.alternatives.contains(alternative))
            {
                return Some(Refusal::PatternAnswers);
            }
            // One chosen and left out by the ball on its own line is not
            // built, so it does not count (#1770). Under a ball left out
            // nothing is built, and the answer is only to be well formed.
            // Read from that ball's own answer here, not from every instance.
            let mut count = answer.chosen.len();
            if built {
                for alternative in &answer.chosen {
                    let own = shape.balls.iter().position(|(element, gate, _)| {
                        element == alternative && !matches!(gate, Gate::Alternative(_))
                    });
                    let Some(own) = own else { continue };
                    match self::answer(shape, request.balls, own, &path) {
                        Some(BallAnswer::Optional { included: true, .. }) => {}
                        Some(BallAnswer::Many { instances, .. }) if !instances.is_empty() => {}
                        Some(_) => count -= 1,
                        None => return Some(Refusal::PatternAnswers),
                    }
                }
            }
            let fits = match choice.bound {
                Some(m) => usize::try_from(m).is_ok_and(|m| count == m),
                None => count >= 1,
            };
            if !fits {
                return Some(Refusal::PatternChoiceCount);
            }
        }
    }
    // Nothing the pattern does not ask: an answer for a ball or a choice it
    // does not have, or for an instance it does not have.
    (request.choices.len() != asked).then_some(Refusal::PatternAnswers)
}

/// Builds the use `request` of a pattern in the case `document`, whose view
/// is `view` (TP10 to TP14; W80, W81): the copy of the pattern, and its
/// instances under the Goal the use is made on, as one batch. The instances
/// are built in the case's own two languages alone (#1222), read before the
/// use with the interface language `interface` (LG4).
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
pub fn use_pattern(
    document: &mut Document,
    view: &View,
    request: &PatternUse<'_>,
    interface: &str,
) -> Result<Used, AddError> {
    // The case's two languages before the use, so nothing of the pattern's
    // counts among them (#1222).
    let languages = EditLanguages::of(document, interface);
    let mut built = None;
    let mutation = edit::batch(document, |tx| -> Result<(), AddError> {
        built = Some(use_in(tx, view, request, Some(&languages))?);
        within_the_limit(tx.document())
    })?;
    let (top, copy, copied) = built.unwrap_or_default();
    Ok(Used {
        top,
        copy,
        copied,
        mutation,
    })
}

/// Refused when a use has left `document` with more than a file is opened
/// with: a list in a pattern makes its lines again for each instance, and a
/// case saved with more would not open again.
pub(super) fn within_the_limit(document: &Document) -> Result<(), AddError> {
    if crate::lines::too_many(document) {
        return Err(AddError::Refused(Refusal::PatternLines));
    }
    Ok(())
}

/// [`use_pattern`] made in the batch `tx`, whose document `view` is the view
/// of: the Goal that stands for the pattern's top, the pattern package, and
/// whether the use copied it. A refusal leaves the batch to be dropped, so
/// the document is as it was (T10 makes a move and a use one batch).
///
/// The texts built are in `languages` alone (#1222); with `None`, in every
/// language the pattern's hold.
#[allow(clippy::too_many_lines)]
pub(super) fn use_in(
    tx: &mut edit::Batch<'_>,
    view: &View,
    request: &PatternUse<'_>,
    languages: Option<&EditLanguages>,
) -> Result<(String, String, bool), AddError> {
    let refused = |refusal: Refusal| Err(AddError::Refused(refusal));
    let document = tx.document();
    if is_pattern(document) {
        return refused(Refusal::PatternInPattern);
    }
    let shape = shape(request.pattern, request.language).map_err(AddError::Refused)?;
    let rows: usize = request
        .balls
        .iter()
        .map(|ball| match ball {
            BallAnswer::Many { instances, .. } => instances.len(),
            BallAnswer::Optional { .. } => 0,
        })
        .sum();
    let longest = request
        .balls
        .iter()
        .filter_map(|ball| match ball {
            BallAnswer::Many { instances, .. } => Some(instances.iter().flatten()),
            BallAnswer::Optional { .. } => None,
        })
        .flatten()
        .chain(request.values)
        .map(|(_, value)| value.len())
        .max()
        .unwrap_or(0);
    if crate::lines::too_many_instances(request.pattern, rows, longest) {
        return refused(Refusal::PatternLines);
    }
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
    // A confidence argument in a package of its own goes beside the use's,
    // as W34 makes one: refused where a module may not (MX21).
    let holder = document
        .get(package.as_str())
        .and_then(|package| package.parent())
        .map(|parent| parent.id().clone());
    if !shape.confidence.is_empty() {
        super::takes_modules(document, holder.as_ref()).map_err(AddError::Refused)?;
    }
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

    // The instances to build (T7): per node, one per row of each solid ball
    // whose branch holds it, in the row around it, and none where a hollow
    // ball around it is not included. The answers fit (AF-EDIT-101), so
    // every ball around a node is answered for each instance asked.
    let answers = Answers {
        balls: request.balls,
        choices: request.choices,
    };
    let candidates: HashMap<&str, Vec<Path>> = shape
        .order
        .iter()
        .map(|node| {
            (
                node.as_str(),
                paths(&shape, answers, shape.chain(node)).unwrap_or_default(),
            )
        })
        .collect();
    let is_strategy = |node: &str| {
        shape
            .view
            .nodes
            .iter()
            .any(|each| each.id == node && each.kind == NodeKind::Strategy)
    };
    // A Strategy is built only while a Goal below it is: the instances
    // reached from the top, pruned until no Strategy's instance is left with
    // no support below it.
    let mut alive: HashSet<(String, Path)> = candidates
        .iter()
        .flat_map(|(node, paths)| paths.iter().map(|path| ((*node).to_owned(), path.clone())))
        .collect();
    // Whether the relationship `id` is made for the instance `at` of its
    // upper end, of the instances `alive`: its target is, and a source.
    let made_at = |alive: &HashSet<(String, Path)>, id: &str, at: &[usize]| {
        let built = |node: &ElementId| {
            candidates
                .get(node.as_str())
                .into_iter()
                .flatten()
                .any(|path| {
                    on_path(path, at) && alive.contains(&(node.as_str().to_owned(), path.clone()))
                })
        };
        pattern.get(id).is_some_and(|relationship| {
            relationship.target().is_some_and(built) && relationship.sources().iter().any(built)
        })
    };
    loop {
        let mut reached: HashSet<(String, Path)> = HashSet::new();
        let mut stack = vec![(shape.top.clone(), Path::new())];
        while let Some(instance) = stack.pop() {
            if alive.contains(&instance) && reached.insert(instance.clone()) {
                for index in shape.down.get(&instance.0).into_iter().flatten() {
                    let child = &shape.view.edges[*index].to;
                    for path in candidates.get(child.as_str()).into_iter().flatten() {
                        if on_path(path, &instance.1) {
                            stack.push((child.clone(), path.clone()));
                        }
                    }
                }
                // A confidence argument is built where its line is (#962).
                for point in &shape.points {
                    if point.upper != instance.0
                        || !made_at(&alive, &point.relationship, &instance.1)
                    {
                        continue;
                    }
                    for path in candidates.get(point.claim.as_str()).into_iter().flatten() {
                        if on_path(path, &instance.1) {
                            stack.push((point.claim.clone(), path.clone()));
                        }
                    }
                }
            }
        }
        let bare: Vec<(String, Path)> =
            reached
                .iter()
                .filter(|(node, path)| {
                    is_strategy(node)
                        && !shape.down.get(node).into_iter().flatten().any(|index| {
                            let edge = &shape.view.edges[*index];
                            edge.kind == EdgeKind::SupportedBy
                                && candidates.get(edge.to.as_str()).into_iter().flatten().any(
                                    |at| {
                                        on_path(at, path)
                                            && reached.contains(&(edge.to.clone(), at.clone()))
                                    },
                                )
                        })
                })
                .cloned()
                .collect();
        let pruned = reached.len() != alive.len() || !bare.is_empty();
        alive = reached;
        for instance in bare {
            alive.remove(&instance);
        }
        if !pruned {
            break;
        }
    }
    let alive_nodes: HashSet<&str> = alive.iter().map(|(node, _)| node.as_str()).collect();

    // The copies, built from the pattern before the batch: each names an
    // element the pattern has, and keeps no id the case reserves (#1136).
    let root_copy = match &reused {
        Some(_) => None,
        None => Some(
            CopyElements::new(pattern, [root.id().clone()], case.clone())
                .map_err(|_| AddError::Refused(Refusal::PatternNotBuilt))?
                .avoiding_reserved(),
        ),
    };
    // A choice is no node of the instance (T9): its chosen alternatives are
    // the Goal's support, with no diamond (§1:3.1.3).
    let copy_of = |node: &str, into: &ElementId| -> Result<CopyElements, AddError> {
        Ok(
            CopyElements::new(pattern, [ElementId::from(node)], into.clone())
                .map_err(|_| AddError::Refused(Refusal::PatternNotBuilt))?
                .avoiding_reserved(),
        )
    };
    let mut node_copies: HashMap<String, CopyElements> = HashMap::new();
    for node in shape
        .order
        .iter()
        .filter(|node| alive_nodes.contains(node.as_str()) && shape.choice(node).is_none())
    {
        node_copies.insert(node.clone(), copy_of(node, &package)?);
    }
    let once: HashMap<&str, &str> = request
        .values
        .iter()
        .map(|(token, value)| (token.as_str(), value.trim()))
        .collect();
    // The values of an instance: those asked once, and each solid ball's
    // row around it.
    let values_at = |node: &str, path: &[usize]| -> HashMap<&str, &str> {
        let mut values = once.clone();
        for (depth, ball) in shape.solids(node).into_iter().enumerate() {
            let (Some(around), Some(row)) = (path.get(..depth), path.get(depth)) else {
                continue;
            };
            if let Some(BallAnswer::Many { instances, .. }) =
                answer(&shape, request.balls, ball, around)
            {
                for (token, value) in instances.get(*row).into_iter().flatten() {
                    values.insert(token.as_str(), value.trim());
                }
            }
        }
        values
    };
    let top_made: String;
    let copy_made: String;
    let copied = reused.is_none();
    {
        // TP14: the copy, or the one there.
        let map: HashMap<String, String> = match &reused {
            Some((copy, map)) => {
                copy_made = copy.clone();
                map.clone()
            }
            None => {
                let Some(copy) = root_copy.clone() else {
                    return refused(Refusal::PatternNotBuilt);
                };
                let sources: Vec<String> = copy
                    .source_ids()
                    .iter()
                    .map(|id| id.as_str().to_owned())
                    .collect();
                let made = copy_in(tx, copy)?;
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
                            if let Some(named) = value.content().and_then(|named| map.get(named))
                                && Some(named.as_str()) != value.content()
                            {
                                changed = true;
                                value.set_content(Some(named.clone()));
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

        // The instances, in the pattern's order from its top, each node's
        // in the order of its rows.
        let mut instances: HashMap<String, Vec<(Path, ElementId)>> = HashMap::new();
        // The packages made for the confidence arguments that have their own,
        // by the pattern's, one per instance of its Claim (#962).
        let mut homes: HashMap<&str, Vec<(Path, ElementId)>> = HashMap::new();
        for node in shape
            .order
            .iter()
            .filter(|node| alive_nodes.contains(node.as_str()))
        {
            let Some(drawn) = shape.node(node) else {
                continue;
            };
            let (Some(source), Some(copy)) = (pattern.get(node), node_copies.get(node)) else {
                continue;
            };
            if *node == shape.top
                && let Some(goal) = request.goal
            {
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
                    take_statement(tx, &goal, source, &once, languages)?;
                }
                instances.insert(node.clone(), vec![(Path::new(), goal)]);
                continue;
            }
            let own = held_in(pattern, node)
                .and_then(|package| shape.confidence.get_key_value(package.as_str()));
            let mut made: Vec<(Path, ElementId)> = Vec::new();
            for path in candidates.get(node.as_str()).into_iter().flatten() {
                if !alive.contains(&(node.clone(), path.clone())) {
                    continue;
                }
                let values = values_at(node, path);
                let identifier = shape.numbered(drawn, &mut numbers);
                let copy = match own {
                    None => copy.clone(),
                    Some((own, claim)) => {
                        if claim == node {
                            let name = pattern.get(own).and_then(SacmElement::name);
                            let name = package_name(
                                tx.document(),
                                name,
                                (&drawn.identifier, &identifier),
                                &values,
                                languages,
                            );
                            let created = tx.apply(match holder.clone() {
                                Some(holder) => CreateArgumentPackage::new(holder, name),
                                None => CreateArgumentPackage::root(name),
                            })?;
                            homes
                                .entry(own.as_str())
                                .or_default()
                                .push((path.clone(), created.created_ids()[0].clone()));
                        }
                        let Some(home) = home(&homes, own, path) else {
                            return refused(Refusal::PatternNotBuilt);
                        };
                        copy_of(node, home)?
                    }
                };
                let id = instance(tx, copy, source, &map, &values, languages, identifier)?;
                made.push((path.clone(), id));
            }
            instances.insert(node.clone(), made);
        }
        top_made = instances
            .get(&shape.top)
            .and_then(|made| made.first())
            .map(|(_, id)| id.as_str().to_owned())
            .unwrap_or_default();

        // The lines, once per relationship of the pattern and instance of
        // its upper end in the view: its reasoning Strategy, else its
        // target. A node on that instance's path has one instance there; a
        // node in a solid ball's branch below it one per row, every one a
        // source.
        let pick = |node: &str, at: &[usize]| -> Vec<ElementId> {
            instances
                .get(node)
                .into_iter()
                .flatten()
                .filter(|(path, _)| on_path(path, at))
                .map(|(_, id)| id.clone())
                .collect()
        };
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
            // A choice's inference is made again from the Goal above it to
            // the alternatives chosen, with no reasoning: one inference with
            // several sources means as several do (W1, W85).
            let reasoning = relationship
                .reasoning()
                .map(|id| id.as_str().to_owned())
                .filter(|reasoning| shape.choice(reasoning).is_none());
            let upper = upper(relationship, |id| shape.choice(id).is_some())
                .unwrap_or_else(|| target.clone());
            let own = held_in(pattern, &edge.relationship);
            let uppers: Vec<(Path, ElementId)> = instances.get(&upper).cloned().unwrap_or_default();
            for (at, upper_id) in uppers {
                let Some(target_id) = pick(&target, &at).into_iter().next() else {
                    continue;
                };
                let sources: Vec<ElementId> = relationship
                    .sources()
                    .iter()
                    .flat_map(|source| pick(source.as_str(), &at))
                    .collect();
                if sources.is_empty() {
                    continue;
                }
                let reasoning_id = reasoning.as_ref().map(|_| upper_id.clone());
                // In its package, or in its confidence argument's own.
                let package = own
                    .as_deref()
                    .and_then(|own| home(&homes, own, &at))
                    .unwrap_or(&package);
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
                // What it holds (W109, #1770), as an instance's: in the
                // case's languages, a description's tokens replaced by the
                // values of its upper end. Its declaration's tag (DF1) is
                // among it, so a defeat is cleared as on the pattern's.
                let values = values_at(&upper, &at);
                let parts: Vec<ElementId> = line_parts(relationship)
                    .map(|part| part.id().clone())
                    .collect();
                if !parts.is_empty() {
                    let copy = CopyElements::new(pattern, parts, made.clone())
                        .map_err(|_| AddError::Refused(Refusal::PatternNotBuilt))?
                        .avoiding_reserved();
                    let held = copy_in(tx, copy)?.created_ids().to_vec();
                    build_parts(tx, &made, &held, &values, languages)?;
                }
                // Its assurance claim points (E11), in the pattern's order,
                // each naming the Claim's instance made for this one (#962).
                let mut claims: Vec<ElementId> = Vec::new();
                for claim in relationship.meta_claims() {
                    let named = pick(claim.as_str(), &at);
                    let [named] = named.as_slice() else {
                        return refused(Refusal::PatternNotBuilt);
                    };
                    if !claims.contains(named) {
                        claims.push(named.clone());
                    }
                }
                if !claims.is_empty() {
                    tx.apply(SetReferences::new(
                        made.clone(),
                        ReferenceEnd::MetaClaim,
                        claims,
                    ))?;
                }
                if let Some(declaration) = relationship.assertion_declaration()
                    && declaration != AssertionDeclaration::Asserted
                {
                    tx.apply(SetAssertionDeclaration::new(made, declaration))?;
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
    }
    Ok((top_made, copy_made, copied))
}

/// The package made for the pattern's package `own` on the instance `path`,
/// or `None` where a use makes none: the pattern's argument is built in the
/// use's own package.
fn home<'h>(
    homes: &'h HashMap<&str, Vec<(Path, ElementId)>>,
    own: &str,
    path: &[usize],
) -> Option<&'h ElementId> {
    homes
        .get(own)?
        .iter()
        .find(|(at, _)| on_path(at, path))
        .map(|(_, package)| package)
}

/// The name of the package a use makes for a confidence argument that has its
/// own (#962): the pattern's, `name`, with the Claim's identifier in it, as
/// W34 names one ("Confidence ACP1"), changed from the pattern's to the
/// instance's (`identifiers`), its tokens replaced, and `-2`, `-3` … after
/// it where a module of the case has that name (AF-EDIT-059).
fn package_name(
    document: &Document,
    name: Option<&LangString>,
    identifiers: (&str, &str),
    values: &HashMap<&str, &str>,
    languages: Option<&EditLanguages>,
) -> LangString {
    let Some(name) = name else {
        return LangString::default();
    };
    let mut name = built_name(document, name, languages).unwrap_or_else(|| name.clone());
    let renamed = replaced(
        &reidentified(
            name.content().unwrap_or_default(),
            identifiers.0,
            identifiers.1,
        ),
        values,
    );
    let free = |name: &str| {
        !matches!(
            super::module::checked_name(document, None, name),
            Err(Refusal::ModuleNameTaken)
        )
    };
    let unique = (1..)
        .map(|n| {
            if n == 1 {
                renamed.clone()
            } else {
                format!("{renamed}-{n}")
            }
        })
        .find(|name| free(name))
        .unwrap_or(renamed);
    name.set_content(Some(unique));
    name
}

/// `text` with `from`, where it stands as a word of its own, changed to `to`.
fn reidentified(text: &str, from: &str, to: &str) -> String {
    if from.is_empty() {
        return text.to_owned();
    }
    let mut out = String::with_capacity(text.len());
    let mut at = 0;
    for (start, _) in text.match_indices(from) {
        let end = start + from.len();
        let word = |each: Option<char>| each.is_some_and(|each| each.is_ascii_alphanumeric());
        if word(text[..start].chars().next_back()) || word(text[end..].chars().next()) {
            continue;
        }
        out.push_str(&text[at..start]);
        out.push_str(to);
        at = end;
    }
    out.push_str(&text[at..]);
    out
}

/// The text `text` of the pattern as a use builds it in the case
/// `document`: in `languages` alone ([`EditLanguages::built`], #1222), with
/// the tokens of each value kept replaced by `values`; `None` when it is
/// built as it is. No text of a node a use builds names an expression
/// (AF-EDIT-100), nor one of a line (AF-EDIT-145), so each reads the same in the case as in the pattern.
///
/// With `in_language`, for a text in a language as Set language of
/// untagged texts… reads one (a description, a ball's label, a translated
/// tag; not a note or another tag, which are values), the value with no
/// language read as English ([`af_terms::text::read_as_english`], #1307) is
/// built tagged as the case's English: the text is the case's own and new
/// (W81), so it is written in the language it is read in, and a case made
/// in the editor holds no text with no language after a use (AF-LANG-001).
/// Another value with none is left so, as that command leaves it. With no
/// `languages`, as Instantiate builds the case's own texts again, every
/// value is kept as it is.
fn built_text(
    document: &Document,
    text: &MultiLangString,
    languages: Option<&EditLanguages>,
    values: &HashMap<&str, &str>,
    in_language: bool,
) -> Option<MultiLangString> {
    let kept = languages
        .and_then(|languages| languages.built(document, text.values()))
        .map(|kept| kept.into_iter().collect::<MultiLangString>());
    let built = replaced_all(kept.as_ref().unwrap_or(text), values).or(kept);
    let Some(languages) = languages.filter(|_| in_language) else {
        return built;
    };
    let read = built.as_ref().unwrap_or(text);
    match af_terms::text::read_as_english(document, read.values()) {
        Some(index) => {
            let mut values: Vec<LangString> = read.values().to_vec();
            values[index].set_lang(Some(languages.english.clone()));
            Some(values.into_iter().collect())
        }
        None => built,
    }
}

/// A node's name `name` as a use builds it (#1307): tagged as the case's
/// English when it has no language and reads as something, as
/// [`built_text`] builds a text; `None` when it is built as it is.
fn built_name(
    document: &Document,
    name: &LangString,
    languages: Option<&EditLanguages>,
) -> Option<LangString> {
    let languages = languages?;
    af_terms::text::read_as_english(document, std::slice::from_ref(name))?;
    let mut name = name.clone();
    name.set_lang(Some(languages.english.clone()));
    Some(name)
}

/// The Goal `goal` takes the statement of the pattern's top `source`, its
/// tokens replaced by `values` (TP10), in `languages` alone (#1222).
fn take_statement(
    tx: &mut edit::Batch<'_>,
    goal: &ElementId,
    source: SacmElement<'_>,
    values: &HashMap<&str, &str>,
    languages: Option<&EditLanguages>,
) -> Result<(), BatchError> {
    let Some(content) = source
        .descriptions()
        .next()
        .and_then(|description| description.content())
    else {
        return Ok(());
    };
    let content = built_text(tx.document(), content, languages, values, true)
        .unwrap_or_else(|| content.clone());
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

/// `copy`, of the pattern's elements into the case, applied in `tx`. Made
/// by a use, it keeps no id the case reserves (#1136), so content the pattern holds and
/// no edit reads, copied as it is, may name an id the copy gives another
/// element or drops: libSACM refuses it (`DuplicateId`), as it does content
/// that holds an id the case has. The use is then refused as one the
/// pattern does not build (AF-EDIT-100), the case as it was; Instantiate's
/// copy of the branch's top within the case too (#1161).
pub(super) fn copy_in(
    tx: &mut edit::Batch<'_>,
    copy: CopyElements,
) -> Result<edit::Mutation, AddError> {
    tx.apply(copy).map_err(|error| match error.error() {
        edit::EditError::DuplicateId { .. } => AddError::Refused(Refusal::PatternNotBuilt),
        _ => AddError::Edit(error),
    })
}

/// One instance of the pattern's node `source` (TP12), made by `copy`,
/// its copy into the package of the use: concrete, its `abstractForm` the pattern copy's element when it
/// is uninstantiated, its tokens replaced by `values`, numbered
/// `identifier` (W10), with no implementation constraint, ball, label,
/// participant text or `gid`, and every text it holds, a note's or
/// another tag's too, in `languages` alone (#1222). Its name holds one value
/// (SACM 2.3 §8.6) and is kept, in whatever language it is; with no
/// language, it is tagged as the case's English, as it is read (#1307).
fn instance(
    tx: &mut edit::Batch<'_>,
    copy: CopyElements,
    source: SacmElement<'_>,
    map: &HashMap<String, String>,
    values: &HashMap<&str, &str>,
    languages: Option<&EditLanguages>,
    identifier: String,
) -> Result<ElementId, AddError> {
    let made = copy_in(tx, copy)?;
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
    let deleted: Vec<ElementId> = element
        .implementation_constraints()
        .map(|constraint| constraint.id().clone())
        .chain(
            element
                .tagged_values()
                .filter(|tag| key_of(*tag).is_some_and(|key| pattern_only.contains(&key)))
                .map(|tag| tag.id().clone()),
        )
        .collect();
    let identifier_tag = element
        .tagged_values()
        .find(|tag| key_of(*tag) == Some(GSN_IDENTIFIER_KEY))
        .map(|tag| tag.id().clone());
    let name = element.name().and_then(|name| {
        let replaced_name = name.content().and_then(|content| {
            let new = replaced(content, values);
            (Some(new.as_str()) != name.content()).then(|| {
                let mut name = name.clone();
                name.set_content(Some(new));
                name
            })
        });
        let held = replaced_name.as_ref().unwrap_or(name);
        built_name(tx.document(), held, languages).or(replaced_name)
    });
    for part in deleted {
        tx.apply(DeleteElement::new(part))?;
    }
    build_parts(tx, &id, &created, values, languages)?;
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
    if let Some(name) = name {
        tx.apply(SetName::new(id.clone(), name))?;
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

/// The parts `created` of the instance `id`, a node or a line, that are
/// still there, as a use builds them: the texts in `languages` alone
/// (#1222), a token replaced by `values` in its own descriptions alone
/// (TP12), and no `gid` of the pattern's repeated, its own among them.
fn build_parts(
    tx: &mut edit::Batch<'_>,
    id: &ElementId,
    created: &[ElementId],
    values: &HashMap<&str, &str>,
    languages: Option<&EditLanguages>,
) -> Result<(), BatchError> {
    let document = tx.document();
    // Its texts in a language, which a use tags English where they are read
    // so (#1307); its notes and other tags are values, kept as they are.
    let in_language: HashSet<ElementId> = document
        .get(id.as_str())
        .map(super::tag_language::holders)
        .unwrap_or_default()
        .into_iter()
        .map(|holder| holder.id().clone())
        .collect();
    let none = HashMap::new();
    let mut texts: Vec<(ElementId, MultiLangString)> = Vec::new();
    let mut gidded: Vec<ElementId> = Vec::new();
    for part in created {
        let Some(held) = document.get(part.as_str()) else {
            continue;
        };
        if held.gid().is_some() {
            gidded.push(part.clone());
        }
        let own = held.kind() == SacmKind::Description
            && held.parent().is_some_and(|parent| parent.id() == id);
        let values = if own { values } else { &none };
        if let Some(text) = held.content().and_then(|content| {
            built_text(
                document,
                content,
                languages,
                values,
                in_language.contains(part),
            )
        }) {
            texts.push((part.clone(), text));
        }
    }
    for part in gidded {
        tx.apply(SetGid::remove(part))?;
    }
    for (part, content) in texts {
        tx.apply(SetContent::new(part, content))?;
    }
    Ok(())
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
    fn an_identifier_is_changed_only_where_it_is_a_word() {
        let changed = |text| reidentified(text, "ACP1", "ACP7");
        assert_eq!(changed("Confidence ACP1"), "Confidence ACP7");
        assert_eq!(changed("ACP12 and ACP1の確信"), "ACP12 and ACP7の確信");
        assert_eq!(changed("Confidence"), "Confidence");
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
