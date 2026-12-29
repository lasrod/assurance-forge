//! Instantiate… (pattern templates plan, T10; TP17; W90 of
//! `docs/standards/sacm-gsn-mapping.md`): a pattern drawn inside a case,
//! with the uninstantiated mark, balls or a choice, instantiated through a
//! pattern package of the case.
//!
//! [`instantiate_top`] finds the Goal the branch hangs from: the nearest
//! concrete Goal at or above the node asked on whose line in carries no
//! ball and above which, on the way up, nothing is pattern notation.
//! [`instantiate`] then, as one `sacm::edit::batch` and one undo step:
//!
//! - makes a pattern package of the case (TP14): an abstract
//!   `AssuranceCasePackage` below the case's root, named and identified by
//!   the Goal's GSN identifier, version `1`, holding an argument package
//!   named as the Goal's own;
//! - copies the Goal into it, the pattern's top (TP10), and **moves** what
//!   is below the Goal into it, each element with its SACM id, its GSN
//!   identifier and its notation as it was (TP13: a pattern's identifiers
//!   are its own); the lines from the Goal down name the copy. The Goal's
//!   own context stays with it, unless it is pattern notation itself. The
//!   assurance claim points on the lines moved go with them (#962), each
//!   confidence `Claim` with what is below it; a confidence argument in a
//!   package of its own goes as that package, beside the pattern's argument;
//! - uses the package as Use pattern… uses a copy (T4 to T9; TP10 to TP14):
//!   the Goal stands for the pattern's top, and the instances are built
//!   below it, where the branch was, in every language the branch's texts
//!   hold: they are the case's own, where a pattern from a file may bring a
//!   language the case does not have (#1222).
//!
//! [`branch_pattern`] gives the pattern as the package would hold it, made on
//! a copy of the case: what the dialog asks (`pattern_form`) and what its
//! answers name, the moved elements keeping their ids.
//!
//! Refused with a code, the document left as it was: in a pattern file
//! (AF-EDIT-102), inside a pattern package the case holds (AF-EDIT-103), on
//! what the view does not draw (AF-EDIT-011), with no
//! pattern notation in the branch (AF-EDIT-123), with no Goal to hang it from
//! or a fork below it (AF-EDIT-124), for a branch the rest of the case names,
//! the Goal's own context reached from below, a context on one of its lines,
//! which GSN does not draw (E7), and a confidence argument it shares with the
//! rest of the case among them (AF-EDIT-125), and
//! for whatever Use pattern… refuses of the pattern the branch makes.

use std::collections::HashSet;

use sacm::edit::{
    self, CopyElements, CreateArgumentPackage, CreateAssuranceCasePackage, CreateTaggedValue,
    MoveElement, SetFlag, SetGid, SetReferences,
};
use sacm::model::{
    AbstractClass, Document, ElementId, ElementKind as SacmKind, Flag, LangString, ReferenceEnd,
};

use super::use_pattern::{copy_in, use_in, within_the_limit};
use super::{AddError, BallAnswer, ChoiceAnswer, PatternUse, Refusal, Used};
use crate::pattern::{PATTERN_IDENTIFIER_KEY, PATTERN_VERSION_KEY, PatternTopic, is_pattern};
use crate::view::{EdgeKind, NodeKind, View};

/// The version a pattern package made by Instantiate… is given.
const VERSION: &str = "1";

/// An Instantiate… asked on a node of a case (T10).
#[derive(Clone, Copy, Debug)]
pub struct Instantiation<'a> {
    /// The SACM id of the node asked on: a node with pattern notation, or a
    /// Goal whose branch holds it.
    pub node: &'a str,
    /// The value of each parameter asked once, as a use's.
    pub values: &'a [(String, String)],
    /// The answer for each ball, by the moved element's id.
    pub balls: &'a [BallAnswer],
    /// The answer for each choice.
    pub choices: &'a [ChoiceAnswer],
    /// The language the texts are read in.
    pub language: &'a str,
}

/// The branch Instantiate… moves: the Goal it hangs from, the nodes and
/// lines below it, and the lines that name the Goal.
struct Branch {
    top: String,
    /// The nodes and relationships moved, each once.
    moved: HashSet<String>,
    /// The relationships moved whose target is the Goal.
    retargeted: Vec<String>,
    /// The packages moved whole, each a confidence argument's own (#962);
    /// `moved` holds them and what they hold.
    packages: Vec<ElementId>,
}

/// Whether `node` is pattern notation: uninstantiated, a choice, or on a
/// line that carries a ball.
fn notation(view: &View, node: &str) -> bool {
    view.nodes
        .iter()
        .any(|each| each.id == node && (each.uninstantiated || each.kind == NodeKind::Choice))
        || view
            .edges
            .iter()
            .any(|edge| edge.to == node && edge.multiplicity.is_some())
}

/// The SACM id of the Goal Instantiate… asked on `node` hangs the pattern
/// from (T10), or why there is none.
///
/// # Errors
///
/// AF-EDIT-102 in a pattern file; AF-EDIT-103 inside a pattern package the
/// case holds; AF-EDIT-011 for what the view does not
/// draw; AF-EDIT-124 with no Goal to hang it from; AF-EDIT-123 when the
/// Goal's branch holds no pattern notation; AF-EDIT-125 when the rest of the
/// case names the branch.
pub fn instantiate_top(document: &Document, view: &View, node: &str) -> Result<String, Refusal> {
    branch(document, view, node).map(|branch| branch.top)
}

fn branch(document: &Document, view: &View, node: &str) -> Result<Branch, Refusal> {
    if is_pattern(document) {
        return Err(Refusal::PatternInPattern);
    }
    if !view.nodes.iter().any(|each| each.id == node) {
        return Err(Refusal::NotANode);
    }
    // Up from the node, one parent at a time, to the root or to a node with
    // more than one parent: a fork at or below the highest notation leaves
    // no Goal above it to hang it from (AF-EDIT-124); one above the Goal is
    // no concern of the branch, which the Goal keeps in the case. From the
    // Claim of an assurance claim point, which no line reaches, the way goes
    // on from the upper end of the point's line, whose branch takes it (#962).
    let mut chain = vec![node.to_owned()];
    let mut by_point = None;
    loop {
        let at = chain.last().map_or("", String::as_str);
        let mut parents: HashSet<&str> = view
            .edges
            .iter()
            .filter(|edge| !edge.to_relationship && edge.to == at)
            .map(|edge| edge.from.as_str())
            .collect();
        if parents.is_empty() {
            parents = view
                .acps
                .iter()
                .filter(|acp| acp.claim == at)
                .map(|acp| acp.from.as_str())
                .collect();
            if !parents.is_empty() {
                by_point.get_or_insert(chain.len());
            }
        }
        match parents.len() {
            0 => break,
            1 => {
                let parent = parents.into_iter().next().unwrap_or_default().to_owned();
                if chain.contains(&parent) {
                    break;
                }
                chain.push(parent);
            }
            _ => break,
        }
    }
    let highest = chain.iter().rposition(|each| notation(view, each));
    let from = highest.map_or(0, |at| at + 1);
    let top = chain[from..]
        .iter()
        .find(|each| {
            view.nodes.iter().any(|drawn| {
                drawn.id == **each
                    && drawn.kind == NodeKind::Goal
                    && !drawn.uninstantiated
                    && drawn.away.is_none()
                    && drawn.reference.is_none()
            })
        })
        .cloned()
        .ok_or(Refusal::InstantiateNoGoal)?;

    // Everything below the Goal, its own context only where it is notation.
    let mut nodes: HashSet<String> = HashSet::new();
    let mut stack: Vec<String> = view
        .edges
        .iter()
        .filter(|edge| !edge.to_relationship && edge.from == top)
        .filter(|edge| edge.kind != EdgeKind::InContextOf || notation(view, &edge.to))
        .map(|edge| edge.to.clone())
        .collect();
    while let Some(each) = stack.pop() {
        if each == top || !nodes.insert(each.clone()) {
            continue;
        }
        stack.extend(
            view.edges
                .iter()
                .filter(|edge| !edge.to_relationship && edge.from == each)
                .map(|edge| edge.to.clone()),
        );
    }
    // Nothing of a pattern package the case holds: its copies are not
    // edited in the case (AF-EDIT-103).
    let packaged = |each: &str| af_terms::scope::pattern_package_id(document, each).is_some();
    if packaged(&top) || nodes.iter().any(|each| packaged(each)) {
        return Err(Refusal::InPatternPackage);
    }
    let relationships = with_confidence(view, &top, &mut nodes);
    if !nodes.iter().any(|each| notation(view, each)) {
        return Err(Refusal::InstantiateNothing);
    }
    // Reached over a point whose line stays, on the Goal's own context: the
    // branch is not the one asked for.
    let over_point = by_point.is_some_and(|at| !chain[..at].contains(&top));
    if over_point && !nodes.contains(node) {
        return Err(Refusal::InstantiateNoGoal);
    }
    if nodes.iter().any(|each| packaged(each)) {
        return Err(Refusal::InPatternPackage);
    }
    let mut moved = nodes.clone();
    moved.extend(relationships.iter().cloned());
    let packages = confidence_packages(document, view, &relationships, &moved)?;
    moved.extend(packages.iter().map(|package| package.as_str().to_owned()));
    let retargeted: Vec<String> = relationships
        .iter()
        .filter(|id| {
            document
                .get(id)
                .and_then(|relationship| relationship.target())
                .is_some_and(|target| target.as_str() == top)
        })
        .cloned()
        .collect();
    // A moved relationship names only the branch, and the Goal as its
    // target, which the copy takes; nothing else in the case names what
    // moves.
    let inside = |id: &ElementId| moved.contains(id.as_str());
    for id in &relationships {
        let Some(relationship) = document.get(id) else {
            continue;
        };
        let foreign = ReferenceEnd::ALL.iter().any(|end| {
            relationship.references(*end).iter().any(|named| {
                let goal = named.as_str() == top && *end == ReferenceEnd::Target;
                !inside(named) && !goal
            })
        });
        if foreign {
            return Err(Refusal::InstantiateBranchShared);
        }
    }
    let held_by_moved = |element: sacm::model::SacmElement<'_>| {
        std::iter::once(element)
            .chain(element.ancestors())
            .any(|holder| moved.contains(holder.id().as_str()))
    };
    for element in document.elements() {
        if held_by_moved(element) {
            continue;
        }
        let names = ReferenceEnd::ALL
            .iter()
            .any(|end| element.references(*end).iter().any(inside));
        if names {
            return Err(Refusal::InstantiateBranchShared);
        }
    }
    Ok(Branch {
        top,
        moved,
        retargeted,
        packages,
    })
}

/// The relationships of the lines that move with `nodes`, the nodes below the
/// Goal `top`; and `nodes` with each confidence argument of those lines
/// added: the Claim of each assurance claim point on one (E11) and what is
/// below it, through any chain of points (#962).
fn with_confidence(view: &View, top: &str, nodes: &mut HashSet<String>) -> HashSet<String> {
    loop {
        let relationships: HashSet<String> = view
            .edges
            .iter()
            .filter(|edge| !edge.to_relationship && nodes.contains(&edge.to))
            // The Goal's own context stays with it, even where a node below
            // also has it: then the line names what moves (AF-EDIT-125).
            .filter(|edge| {
                edge.from != top || edge.kind != EdgeKind::InContextOf || notation(view, &edge.to)
            })
            .map(|edge| edge.relationship.clone())
            .collect();
        let mut stack: Vec<&str> = view
            .acps
            .iter()
            .filter(|acp| relationships.contains(&acp.relationship))
            .map(|acp| acp.claim.as_str())
            .filter(|claim| !nodes.contains(*claim) && *claim != top)
            .collect();
        if stack.is_empty() {
            return relationships;
        }
        while let Some(each) = stack.pop() {
            if each == top || !nodes.insert(each.to_owned()) {
                continue;
            }
            stack.extend(
                view.edges
                    .iter()
                    .filter(|edge| !edge.to_relationship && edge.from == each)
                    .map(|edge| edge.to.as_str()),
            );
        }
    }
}

/// The packages the confidence arguments of `relationships` have of their own
/// (W34): each moves whole, so AF-EDIT-125 for one that holds an argument
/// element that is not `moved`, as it is not this argument's alone.
fn confidence_packages(
    document: &Document,
    view: &View,
    relationships: &HashSet<String>,
    moved: &HashSet<String>,
) -> Result<Vec<ElementId>, Refusal> {
    let mut packages: Vec<ElementId> = Vec::new();
    for acp in &view.acps {
        let Some(package) = acp
            .package
            .as_deref()
            .filter(|_| relationships.contains(&acp.relationship))
            .and_then(|package| document.get(package))
        else {
            continue;
        };
        if packages.contains(package.id()) {
            continue;
        }
        let whole = package.kind() == SacmKind::ArgumentPackage
            && package.children().all(|child| {
                child.kind().is_a(AbstractClass::UtilityElement)
                    || moved.contains(child.id().as_str())
            });
        if !whole {
            return Err(Refusal::InstantiateBranchShared);
        }
        packages.push(package.id().clone());
    }
    Ok(packages)
}

/// Moves `branch` into a new pattern package of the case in the batch `tx`
/// (T10; TP14): the package's id.
fn move_branch(
    tx: &mut edit::Batch<'_>,
    view: &View,
    branch: &Branch,
) -> Result<ElementId, AddError> {
    let document = tx.document();
    let Some(case) = document
        .roots()
        .find(|root| root.kind() == SacmKind::AssuranceCasePackage && !root.is_abstract())
        .map(|root| root.id().clone())
    else {
        return Err(AddError::Refused(Refusal::NoCaseForPattern));
    };
    let Some(goal) = document.get(&branch.top) else {
        return Err(AddError::Refused(Refusal::NotANode));
    };
    let package_name = goal
        .parent()
        .and_then(|package| package.name().cloned())
        .unwrap_or_default();
    let identifier = view
        .nodes
        .iter()
        .find(|node| node.id == branch.top)
        .map_or_else(|| branch.top.clone(), |node| node.identifier.clone());
    // One identifier per pattern package: a second Instantiate… on the same
    // Goal's identifier takes the next free suffix.
    let taken: HashSet<String> = af_terms::scope::pattern_packages(document)
        .into_iter()
        .filter_map(|package| {
            crate::pattern::root_text(
                document,
                package,
                PatternTopic::Identifier,
                af_terms::text::DEFAULT_LANGUAGE,
            )
        })
        .collect();
    let identifier = (1..)
        .map(|n| {
            if n == 1 {
                identifier.clone()
            } else {
                format!("{identifier}-{n}")
            }
        })
        .find(|each| !taken.contains(each))
        .unwrap_or(identifier);
    // The order the case holds them in, so the pattern draws as the case did.
    // What a package moved whole holds goes with it.
    let with_package = |id: &ElementId| branch.packages.contains(id);
    let order: Vec<ElementId> = document
        .elements()
        .filter(|element| {
            branch.moved.contains(element.id().as_str())
                && !with_package(element.id())
                && !element.ancestors().any(|holder| with_package(holder.id()))
        })
        .map(|element| element.id().clone())
        .collect();
    let top = ElementId::from(branch.top.as_str());

    let made = tx.apply(CreateAssuranceCasePackage::new(
        case,
        LangString::new(identifier.clone()),
    ))?;
    let package = made.created_ids()[0].clone();
    tx.apply(SetFlag::new(package.clone(), Flag::IsAbstract, true))?;
    for (key, text) in [
        (PATTERN_IDENTIFIER_KEY, identifier.as_str()),
        (PATTERN_VERSION_KEY, VERSION),
    ] {
        tx.apply(CreateTaggedValue::new(
            package.clone(),
            LangString::new(key),
            LangString::new(text),
        ))?;
    }
    let made = tx.apply(CreateArgumentPackage::new(package.clone(), package_name))?;
    let arguments = made.created_ids()[0].clone();
    // The pattern's top: a copy of the Goal, with no gid of the case's and
    // linked to no pattern element (SACM-ABS-001: an abstract form is the
    // case's Goal's, not the pattern's).
    let copy = CopyElements::new(tx.document(), [top.clone()], arguments.clone())
        .map_err(|_| AddError::Refused(Refusal::PatternNotBuilt))?;
    // Content it keeps unread that holds an id clashes with the original's:
    // refused as a use refuses it (AF-EDIT-100, #1161).
    let made = copy_in(tx, copy)?;
    let top_copy = made.created_ids()[0].clone();
    let gidded: Vec<ElementId> = made
        .created_ids()
        .iter()
        .filter(|id| {
            tx.document()
                .get(id.as_str())
                .is_some_and(|element| element.gid().is_some())
        })
        .cloned()
        .collect();
    for id in gidded {
        tx.apply(SetGid::remove(id))?;
    }
    let linked = tx
        .document()
        .get(top_copy.as_str())
        .is_some_and(|copy| !copy.references(ReferenceEnd::AbstractForm).is_empty());
    if linked {
        tx.apply(SetReferences::clear(
            top_copy.clone(),
            ReferenceEnd::AbstractForm,
        ))?;
    }
    for id in order {
        tx.apply(MoveElement::new(id, arguments.clone()))?;
    }
    for confidence in &branch.packages {
        tx.apply(MoveElement::new(confidence.clone(), package.clone()))?;
    }
    for relationship in &branch.retargeted {
        tx.apply(SetReferences::new(
            ElementId::from(relationship.as_str()),
            ReferenceEnd::Target,
            [top_copy.clone()],
        ))?;
    }
    Ok(package)
}

/// The pattern Instantiate… on `node` makes of its branch (T10), as the
/// pattern package would hold it, made on a copy of `document`: the Goal it
/// hangs from, and the pattern, whose moved elements keep their ids, so an
/// answer to its form names them as [`instantiate`] reads them.
///
/// # Errors
///
/// As [`instantiate_top`]; AF-EDIT-104 for a case with no root
/// `AssuranceCasePackage`; [`AddError::Edit`] for what libSACM refuses.
pub fn branch_pattern(
    document: &Document,
    view: &View,
    node: &str,
) -> Result<(String, Document), AddError> {
    let branch = branch(document, view, node).map_err(AddError::Refused)?;
    let mut moved = document.clone();
    let mut package = None;
    edit::batch(&mut moved, |tx| -> Result<(), AddError> {
        package = Some(move_branch(tx, view, &branch)?);
        Ok(())
    })?;
    let package = package.ok_or(AddError::Refused(Refusal::PatternNotBuilt))?;
    let pattern = crate::pattern::copy_as_pattern(&moved, package.as_str())
        .ok_or(AddError::Refused(Refusal::PatternNotBuilt))?;
    Ok((branch.top, pattern))
}

/// Instantiate… on a node of the case `document`, whose view is `view`
/// (T10; TP17): the branch moved into a new pattern package and used there,
/// as one batch. [`Used::top`] is the Goal the branch hangs from.
///
/// # Errors
///
/// As [`branch_pattern`], and what [`super::use_pattern()`] refuses of the
/// pattern and the answers. The document is then as it was.
pub fn instantiate(
    document: &mut Document,
    view: &View,
    request: &Instantiation<'_>,
) -> Result<Used, AddError> {
    let branch = branch(document, view, request.node).map_err(AddError::Refused)?;
    let mut built = None;
    let mutation = edit::batch(document, |tx| -> Result<(), AddError> {
        let package = move_branch(tx, view, &branch)?;
        let pattern = crate::pattern::copy_as_pattern(tx.document(), package.as_str())
            .ok_or(AddError::Refused(Refusal::PatternNotBuilt))?;
        let moved = crate::view::view(tx.document(), request.language);
        let used = use_in(
            tx,
            &moved,
            &PatternUse {
                pattern: &pattern,
                goal: Some(branch.top.as_str()),
                package: None,
                values: request.values,
                balls: request.balls,
                choices: request.choices,
                take_statement: false,
                language: request.language,
            },
            // Every language: the branch's texts are the case's own, and
            // those beyond its two are kept (LG2), so a use of them brings
            // in no language the case does not hold (#1222).
            None,
        )?;
        built = Some(used);
        within_the_limit(tx.document())
    })?;
    let (top, copy, _) = built.unwrap_or_default();
    Ok(Used {
        top,
        copy,
        copied: true,
        mutation,
    })
}
