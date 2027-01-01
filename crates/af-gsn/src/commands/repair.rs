//! Setting the undeveloped mark, and repairing an element the file joins as
//! GSN does not allow (W26 to W28 in `docs/standards/sacm-gsn-mapping.md`).
//!
//! Each is one `sacm::edit::batch`, asked for by the user: the undeveloped
//! mark from Element Properties or a node's menu, the repair from the
//! problem that reports the join.

use sacm::edit::{
    self, BatchError, BatchMutation, CreateAssertedContext, CreateTaggedValue, DeleteElement,
    EditError, Operation, RemoveReference, SetAssertionDeclaration, SetContent, SetName,
};
use sacm::model::{
    AssertionDeclaration, Document, ElementId, ElementKind as SacmKind, LangString,
    MultiLangString, ReferenceEnd, SacmElement,
};

use super::contract::tags_with;
use super::named::{unfreed, unnamed};
use super::{AddError, Refusal, TextSet, deletable, narrowable, package_of};
use crate::view::{EdgeKind, NodeKind, UNDEVELOPED_KEY, UNDEVELOPED_VALUE, View};

/// W26: why the undeveloped mark of the node `id` cannot be set to
/// `undeveloped`, or `Ok` with whether that would change anything.
///
/// # Errors
///
/// [`Refusal::NotANode`]; [`Refusal::NotAGoal`] for anything but a Goal
/// whose declaration is `asserted` or `needsSupport`, or a Strategy;
/// [`Refusal::AwayRepeats`] for an away goal, whose mark is the cited
/// goal's (W62); [`Refusal::GoalSupported`] when a supported element would
/// be marked; [`Refusal::NamedByMetadata`] when XMI metadata names a tag
/// the change deletes (#799), or a value it drops (#802).
pub fn undeveloped_change(
    document: &Document,
    view: &View,
    id: &str,
    undeveloped: bool,
) -> Result<bool, Refusal> {
    let node = view
        .nodes
        .iter()
        .find(|node| node.id == id)
        .ok_or(Refusal::NotANode)?;
    let element = document.get(id).ok_or(Refusal::NotANode)?;
    // The declaration is the one slot: it says `needsSupport`, or it says
    // what else the Claim is.
    let free = element.kind() == SacmKind::Claim
        && matches!(
            element.assertion_declaration(),
            None | Some(AssertionDeclaration::Asserted | AssertionDeclaration::NeedsSupport)
        );
    // An away goal shows the cited goal's mark (R19): it is set there
    // (W62, MX4).
    if node.kind == NodeKind::Goal && node.away.is_some() {
        return Err(Refusal::AwayRepeats);
    }
    // W74: not in a contract module, where the editor does not set it.
    if node.contract.is_some() {
        return Err(Refusal::InContractModule);
    }
    // DF8: the declaration of a defeated Goal says `defeated`; its mark is
    // the tag's, which no command but Clear Defeat writes.
    if node.kind == NodeKind::Goal && node.defeated {
        return Err(Refusal::Defeated);
    }
    // W113: a Strategy has no declaration; its mark is a tag (R39).
    let strategy = node.kind == NodeKind::Strategy;
    if !strategy && (node.kind != NodeKind::Goal || !free) {
        return Err(Refusal::NotAGoal);
    }
    if node.undeveloped == undeveloped {
        return Ok(false);
    }
    // GSN: an undeveloped element has no support. Clearing is always allowed.
    let supported = view
        .edges
        .iter()
        .any(|edge| edge.kind == EdgeKind::SupportedBy && edge.from == id);
    if undeveloped && supported {
        return Err(Refusal::GoalSupported);
    }
    if strategy {
        unfreed(document, &strategy_mark(element, undeveloped))?;
        return Ok(true);
    }
    // #799: marking it deletes its to-be-supported-by-contract tags, which
    // are not deleted while XMI metadata names one.
    if undeveloped {
        unnamed(document, &super::contract::contract_tags(element))?;
    }
    Ok(true)
}

/// W113: what marks the Strategy `element` undeveloped, or clears the mark
/// (R39): marked, its first tag with the key says `true` and any other goes,
/// or one is made; cleared, every one goes.
fn strategy_mark(element: SacmElement<'_>, undeveloped: bool) -> Vec<Operation> {
    let tags = tags_with(element, UNDEVELOPED_KEY);
    let deleted = tags.iter().skip(usize::from(undeveloped));
    let mut steps: Vec<Operation> = deleted
        .map(|tag| DeleteElement::new(tag.clone()).into())
        .collect();
    if undeveloped {
        steps.push(match tags.first() {
            Some(tag) => {
                SetContent::new(tag.clone(), MultiLangString::from(UNDEVELOPED_VALUE)).into()
            }
            None => CreateTaggedValue::new(
                element.id().clone(),
                LangString::new(UNDEVELOPED_KEY),
                LangString::new(UNDEVELOPED_VALUE),
            )
            .into(),
        });
    }
    steps
}

/// W11: what develops the element `id`, support added under it: a Goal
/// declared `asserted`, a Strategy's undeveloped tags deleted (W113).
pub(super) fn developing(document: &Document, id: &ElementId) -> Vec<Operation> {
    match document.get(id.as_str()) {
        Some(element) if element.kind() == SacmKind::ArgumentReasoning => {
            strategy_mark(element, false)
        }
        _ => vec![SetAssertionDeclaration::new(id.clone(), AssertionDeclaration::Asserted).into()],
    }
}

/// W11 under the Strategy `id`: whether support added there clears its
/// undeveloped mark, refused while XMI metadata names a tag that goes
/// (#799).
///
/// # Errors
///
/// [`Refusal::NamedByMetadata`] or [`Refusal::Entangled`], as
/// [`unfreed`] says.
pub(super) fn develops_strategy(
    document: &Document,
    id: &str,
    undeveloped: bool,
) -> Result<bool, Refusal> {
    if undeveloped && let Some(element) = document.get(id) {
        unfreed(document, &strategy_mark(element, false))?;
    }
    Ok(undeveloped)
}

/// W26: marks the Goal `id` undeveloped, or clears the mark. A Goal
/// marked undeveloped loses its to-be-supported-by-contract tags (W70),
/// drawn or not: the two marks share the declaration `needsSupport` and
/// exclude each other (GSN v3 Table 1:4-1), so the one set replaces the
/// other, and a stray tag left would make R29 read the other. W113: a
/// Strategy is marked by its own tag (R39).
///
/// # Errors
///
/// What [`undeveloped_change`] refuses, as [`AddError::Refused`].
pub fn set_undeveloped(
    document: &mut Document,
    view: &View,
    id: &str,
    undeveloped: bool,
) -> Result<TextSet, AddError> {
    if !undeveloped_change(document, view, id, undeveloped).map_err(AddError::Refused)? {
        return Ok(TextSet::Unchanged);
    }
    let held = document
        .get(id)
        .ok_or(AddError::Refused(Refusal::NotANode))?;
    if held.kind() == SacmKind::ArgumentReasoning {
        let steps = strategy_mark(held, undeveloped);
        let mutation = edit::batch(document, |tx| -> Result<(), BatchError> {
            for step in steps {
                tx.apply(step)?;
            }
            Ok(())
        })
        .map_err(AddError::Edit)?;
        return Ok(TextSet::Changed(mutation));
    }
    let element = held.id().clone();
    // Every tag with the key goes, the view's mark or one it does not draw
    // (AF-VIEW-023): kept, a `true` one would make the goal read as to be
    // supported by contract once it is declared `needsSupport` (R29).
    let tags = if undeveloped {
        super::contract::contract_tags(held)
    } else {
        Vec::new()
    };
    let declaration = if undeveloped {
        AssertionDeclaration::NeedsSupport
    } else {
        AssertionDeclaration::Asserted
    };
    let mutation = edit::batch(document, |tx| -> Result<(), BatchError> {
        for tag in tags {
            tx.apply(DeleteElement::new(tag))?;
        }
        tx.apply(SetAssertionDeclaration::new(element, declaration))?;
        Ok(())
    })
    .map_err(AddError::Edit)?;
    Ok(TextSet::Changed(mutation))
}

/// What a repair of a join made.
#[derive(Clone, Debug)]
pub struct Repaired {
    /// The SACM id of the `AssertedContext` that now joins the node: the one
    /// made, or the one the file already had.
    pub relationship: String,
    pub mutation: BatchMutation,
}

/// A repair worked out, before anything is changed.
struct Plan {
    node: ElementId,
    relationship: ElementId,
    /// The node is the relationship's only source: the relationship goes.
    sole: bool,
    target: ElementId,
    package: ElementId,
    name: LangString,
    /// A live `AssertedContext` from the node to the target the file already
    /// has: the repair only takes the support line away.
    joined: Option<ElementId>,
    /// The line in `joined` has no name, and takes that of the relationship
    /// deleted.
    rename: bool,
    /// The relationship, when it stays, loses the node as a premise and
    /// keeps its description (W25, #944).
    described: Vec<String>,
}

/// W27: the Context, Assumption or Justification `id` joined by the
/// `SupportedBy` line that `relationship` draws.
fn plan(document: &Document, view: &View, id: &str, relationship: &str) -> Result<Plan, Refusal> {
    let node = view
        .nodes
        .iter()
        .find(|node| node.id == id)
        .ok_or(Refusal::NotANode)?;
    if !matches!(
        node.kind,
        NodeKind::Context | NodeKind::Assumption | NodeKind::Justification
    ) {
        return Err(Refusal::NothingToRepair);
    }
    let edge = view
        .edges
        .iter()
        .find(|edge| {
            edge.relationship == relationship && edge.to == id && edge.kind == EdgeKind::SupportedBy
        })
        .ok_or(Refusal::NothingToRepair)?;
    let held = document.get(relationship).ok_or(Refusal::NothingToRepair)?;
    let element = document.get(id).ok_or(Refusal::NotANode)?;
    // Only a plain relationship from the node to what the line leaves: with
    // a Strategy as its reasoning the node is one of the Strategy's
    // premises, and whether it is context of the Strategy or of its Goal is
    // not the editor's to say.
    let target = held.target().ok_or(Refusal::JoinNotMoved)?;
    let once = held
        .sources()
        .iter()
        .filter(|source| source.as_str() == id)
        .count()
        == 1;
    if held.reasoning().is_some() || target.as_str() != edge.from || !once {
        return Err(Refusal::JoinNotMoved);
    }
    // What takes the context: a Goal or a Strategy.
    let parent = view
        .nodes
        .iter()
        .find(|node| node.id == edge.from)
        .ok_or(Refusal::JoinNotMoved)?;
    if !matches!(parent.kind, NodeKind::Goal | NodeKind::Strategy) {
        return Err(Refusal::JoinNotMoved);
    }
    let sole = held.sources().len() == 1;
    // W28, as W25 for a move: a relationship something refers to, that
    // holds more than its name, or that says more than that its sources
    // support its target, is not replaced, nor has a source taken out.
    if sole {
        deletable(document, held.id())?;
        // #799: nor one XMI metadata names, which libSACM would refuse.
        unnamed(document, [held.id()])?;
    } else {
        // As W18 and W37 take a premise out (#937).
        narrowable(document, held.id())?;
    }
    // The node may already be context of the target as well: context lines
    // the diagram draws, so that the node stays joined where it is seen. One
    // it does not draw (cited, abstract, hidden, or not plain) is not leaned on.
    let lines: Vec<SacmElement<'_>> = view
        .edges
        .iter()
        .filter(|line| {
            line.kind == EdgeKind::InContextOf && line.from == edge.from && line.to == id
        })
        .filter_map(|line| document.get(&line.relationship))
        .filter(|other| {
            other.kind() == SacmKind::AssertedContext
                && other.target() == Some(target)
                && other.reasoning().is_none()
                && !other.is_abstract()
                && !other.is_citation()
                && other
                    .assertion_declaration()
                    .is_none_or(|declaration| declaration == AssertionDeclaration::Asserted)
        })
        .collect();
    // The support line's name is kept (W27): by the context line that takes
    // its place, which has the same one or is given it when it has none. Only
    // one of the node alone: a name says what the line joins, so one it
    // shares would say it of the others too. Where none can take the name, it
    // is not dropped unseen (#1771).
    let name = held.name().cloned().unwrap_or_default();
    let (joined, rename) = if lines.is_empty() || !sole || !says(&name) {
        (lines.first(), false)
    } else {
        let mut own = lines.iter().filter(|line| {
            line.sources().len() == 1 && line.hrefs(ReferenceEnd::Source).is_empty()
        });
        let same = own.clone().find(|line| line.name() == Some(&name));
        let unnamed = own.find(|line| !line.name().is_some_and(says));
        match (same, unnamed) {
            (Some(line), _) => (Some(line), false),
            (None, Some(line)) => (Some(line), true),
            (None, None) => return Err(Refusal::Entangled),
        }
    };
    let joined = joined.map(|line| line.id().clone());
    Ok(Plan {
        node: element.id().clone(),
        relationship: held.id().clone(),
        sole,
        target: target.clone(),
        package: package_of(held)?,
        name,
        joined,
        rename,
        // It stays, without the node, and keeps its description, written
        // for the premises it had: said, as a removal says it (#929, #944).
        described: if sole {
            Vec::new()
        } else {
            super::described(document, [held.id()])
        },
    })
}

/// Whether a relationship's name says anything: a text, or a terminology
/// expression, whose text is the term's.
fn says(name: &LangString) -> bool {
    name.expression().is_some()
        || name.expression_href().is_some()
        || name.content().is_some_and(|name| !name.trim().is_empty())
}

/// Whether the join of the node `id` that `relationship` draws can be
/// repaired (W27), for the problem list to offer it.
///
/// # Errors
///
/// [`Refusal::NothingToRepair`] when it is not a Context, Assumption or
/// Justification joined by that `SupportedBy` line;
/// [`Refusal::JoinNotMoved`], [`Refusal::Entangled`] or
/// [`Refusal::NoPackage`] when it is, and cannot be repaired.
pub fn repairable(
    document: &Document,
    view: &View,
    id: &str,
    relationship: &str,
) -> Result<(), Refusal> {
    repair_described(document, view, id, relationship).map(|_| ())
}

/// [`repairable`], answering the relationship that stays, loses the node
/// `id` as a premise and keeps its description, written for the premises
/// it had (W25, #944): empty when the relationship goes with the repair or
/// holds no description.
///
/// # Errors
///
/// As [`repairable`].
pub fn repair_described(
    document: &Document,
    view: &View,
    id: &str,
    relationship: &str,
) -> Result<Vec<String>, Refusal> {
    plan(document, view, id, relationship).map(|plan| plan.described)
}

/// W27: joins the node `id` by an `AssertedContext` in place of the
/// `SupportedBy` line that `relationship` draws.
///
/// # Errors
///
/// What [`repairable`] refuses, as [`AddError::Refused`]; the document is
/// then unchanged.
pub fn repair_join(
    document: &mut Document,
    view: &View,
    id: &str,
    relationship: &str,
) -> Result<Repaired, AddError> {
    let plan = plan(document, view, id, relationship).map_err(AddError::Refused)?;
    let mut made: Option<String> = None;
    let mutation = edit::batch(document, |tx| -> Result<(), BatchError> {
        if plan.sole {
            tx.apply(DeleteElement::new(plan.relationship.clone()))?;
        } else {
            tx.apply(RemoveReference::new(
                plan.relationship.clone(),
                ReferenceEnd::Source,
                plan.node.clone(),
            ))?;
        }
        if let Some(joined) = &plan.joined {
            if plan.rename {
                tx.apply(SetName::new(joined.clone(), plan.name.clone()))?;
            }
            made = Some(joined.as_str().to_owned());
            return Ok(());
        }
        let created = tx.apply(CreateAssertedContext::new(
            plan.package.clone(),
            // The relationship's name is kept when it takes the place of the
            // one deleted; a relationship that stays keeps its own.
            if plan.sole {
                plan.name.clone()
            } else {
                LangString::default()
            },
            [plan.node.clone()],
            plan.target.clone(),
        ))?;
        made = Some(created.created_ids()[0].as_str().to_owned());
        Ok(())
    })
    .map_err(|error| match error.error() {
        EditError::Referenced { .. } | EditError::NotEmpty { .. } => {
            AddError::Refused(Refusal::Entangled)
        }
        _ => AddError::Edit(error),
    })?;
    Ok(Repaired {
        relationship: made.unwrap_or_default(),
        mutation,
    })
}
