//! Setting a ball of multiplicity or optionality on a line, and a solid
//! ball's label (W55 and W56 in `docs/standards/sacm-gsn-mapping.md`): the
//! inverse of R18.
//!
//! The ball is stored on the element at the line's lower end (pattern plan
//! PT2): a `TaggedValue` `assuranceForge.gsn.multiplicity` = `many` or
//! `optional`. The element is abstract, as GSN's uninstantiated mark says a
//! class of instances is (PT6). A solid ball's label is an
//! `ImplementationConstraint` of the element (SACM 2.3 §8.8: what its
//! instances must satisfy), which a second tag on the element,
//! `assuranceForge.gsn.multiplicity.label`, names by its id (PT5, R18). Each
//! change is one `sacm::edit::batch`, applied all or not at all.

use sacm::edit::{
    self, BatchError, CreateImplementationConstraint, CreateTaggedValue, DeleteElement, SetContent,
    SetFlag,
};
use sacm::model::{Document, ElementId, Flag, LangString, MultiLangString, SacmElement};

use super::named::{unfreed, unnamed};
use super::{AddError, Line, Refusal, TextSet};
use crate::view::{
    EdgeKind, MULTIPLICITY_KEY, MULTIPLICITY_LABEL_KEY, MULTIPLICITY_MANY, MULTIPLICITY_OPTIONAL,
    MultiplicityKind, NodeKind, View,
};

/// The three a line's menu offers, in its order: none, a solid ball, a
/// hollow ball (pattern plan PT9).
pub const BALLS: [Option<MultiplicityKind>; 3] = [
    None,
    Some(MultiplicityKind::Many),
    Some(MultiplicityKind::Optional),
];

/// What a line's menu says of its ball (W55).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Balls {
    /// The SACM id of the element at the line's lower end, which holds the
    /// ball.
    pub element: String,
    /// The ball the line carries as drawn, or `None`.
    pub current: Option<MultiplicityKind>,
    /// Each of [`BALLS`], with why it cannot be chosen, or `None` when it
    /// can.
    pub choices: Vec<(Option<MultiplicityKind>, Option<Refusal>)>,
    /// A ball set marks the element uninstantiated too (PT6): it is not yet.
    pub marks: bool,
    /// The element has a label, a constraint its label tag names, which a
    /// hollow ball or none removes: a hollow ball takes no label (GSN v3
    /// Table 1:3-1).
    pub labelled: bool,
    /// The element records a ball, a multiplicity tag, which None removes:
    /// what a case's line menu offers (W65).
    pub removable: bool,
    /// None clears the element's uninstantiated mark too: a choice whose
    /// mark nothing but its ball needs (W91).
    pub unmarks: bool,
}

/// The tag's value for a ball.
fn value(kind: MultiplicityKind) -> &'static str {
    match kind {
        MultiplicityKind::Many => MULTIPLICITY_MANY,
        MultiplicityKind::Optional => MULTIPLICITY_OPTIONAL,
    }
}

fn first_content(text: Option<&MultiLangString>) -> Option<&str> {
    text?.values().first()?.content()
}

/// The element's tagged values with `key`, as R18 reads the key: its first
/// value's content. Each with its id and its content's first value.
fn tags<'a>(element: SacmElement<'a>, key: &str) -> Vec<(ElementId, Option<&'a str>)> {
    element
        .tagged_values()
        .filter(|tag| first_content(tag.key()) == Some(key))
        .map(|tag| (tag.id().clone(), first_content(tag.content())))
        .collect()
}

/// W54: whether the element records a ball R18 can draw, `many` or
/// `optional`, which needs it abstract.
pub(super) fn has_ball(element: SacmElement<'_>) -> bool {
    tags(element, MULTIPLICITY_KEY)
        .iter()
        .any(|(_, value)| matches!(*value, Some(MULTIPLICITY_MANY | MULTIPLICITY_OPTIONAL)))
}

/// What the element's label is made of: its label tags, and the
/// implementation constraints of its own that they name, each once.
fn label_parts(element: SacmElement<'_>) -> (Vec<ElementId>, Vec<ElementId>) {
    let labels = tags(element, MULTIPLICITY_LABEL_KEY);
    let mut constraints: Vec<ElementId> = Vec::new();
    for (_, named) in &labels {
        let Some(named) = named else { continue };
        if let Some(constraint) = element
            .implementation_constraints()
            .find(|constraint| constraint.id().as_str() == *named)
        {
            if !constraints.contains(constraint.id()) {
                constraints.push(constraint.id().clone());
            }
        }
    }
    (labels.into_iter().map(|(id, _)| id).collect(), constraints)
}

/// What None removes (W55): every multiplicity tag of the element, its
/// label tags and the implementation constraints of its own they name.
fn ball_parts(element: SacmElement<'_>) -> Vec<ElementId> {
    let (labels, constraints) = label_parts(element);
    tags(element, MULTIPLICITY_KEY)
        .into_iter()
        .map(|(tag, _)| tag)
        .chain(labels)
        .chain(constraints)
        .collect()
}

/// W37 and W21: what goes with the line into the node `id` when that line
/// goes, the node staying: the ball R18 draws on it, as None removes it
/// (W55), and its label. A ball decorates its line (GSN v3 §1:3.2.2), and a
/// tag left on an element no line reaches would decorate the next line made
/// to it, which the user never chose. The uninstantiated mark stays, the
/// user's to clear (W54). Empty where the line draws no ball: a tag the
/// view does not draw (AF-VIEW-016, 017) is the file's, and stays; so does
/// a label tag naming no constraint of the element's own (AF-VIEW-018).
pub(super) fn going_with_line(document: &Document, view: &View, id: &str) -> Vec<ElementId> {
    let Some(element) = document.get(id) else {
        return Vec::new();
    };
    if ball_going(document, view, id).is_none() {
        return Vec::new();
    }
    let (_, constraints) = label_parts(element);
    let labels = tags(element, MULTIPLICITY_LABEL_KEY)
        .into_iter()
        .filter(|(_, named)| {
            named.is_some_and(|named| constraints.iter().any(|id| id.as_str() == named))
        })
        .map(|(tag, _)| tag);
    tags(element, MULTIPLICITY_KEY)
        .into_iter()
        .map(|(tag, _)| tag)
        .chain(labels)
        .chain(constraints.iter().cloned())
        .collect()
}

/// A ball that goes with its line (W37, W21), for the interface to say.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BallGone {
    pub kind: MultiplicityKind,
    /// A label goes with it: a constraint of the element its label tag
    /// names, as [`Balls::labelled`] says.
    pub labelled: bool,
    /// The element is uninstantiated, and stays so: the mark is not the
    /// ball's (W54). Another tool's ball may be on an element it did not
    /// mark (AF-GSN-012).
    pub marked: bool,
}

/// The ball that goes with the line into the node `id` when that line goes
/// (W37, W21), or `None` where the line draws none.
pub fn ball_going(document: &Document, view: &View, id: &str) -> Option<BallGone> {
    let kind = view
        .edges
        .iter()
        .filter(|edge| edge.to == id && !edge.to_relationship)
        .find_map(|edge| edge.multiplicity.as_ref())?
        .kind;
    let element = document.get(id)?;
    Some(BallGone {
        kind,
        labelled: !label_parts(element).1.is_empty(),
        marked: element.is_abstract(),
    })
}

/// The tag `tag` of `element` set to `value`, or, with none, a tag `key` =
/// `value` made on `element`.
fn tagged(element: &ElementId, tag: Option<&ElementId>, key: &str, value: &str) -> edit::Operation {
    match tag {
        Some(tag) => SetContent::new(tag.clone(), MultiLangString::from(value)).into(),
        None => CreateTaggedValue::new(
            element.clone(),
            LangString::new(key),
            LangString::new(value),
        )
        .into(),
    }
}

/// W55: the element at the lower end of `line`, which may take a ball, and
/// whether several lines reach it, where none may be set (PT7).
fn lower<'d>(
    document: &'d Document,
    view: &View,
    line: Line<'_>,
) -> Result<(SacmElement<'d>, bool, bool), Refusal> {
    let edge = view
        .edges
        .iter()
        .find(|edge| {
            edge.relationship == line.relationship && edge.from == line.from && edge.to == line.to
        })
        .ok_or(Refusal::NotANode)?;
    // GSN v3 §1:3.2.2: "decorators on all existing GSN relation types". A
    // challenge is no such relation, and a line drawn neutral is none GSN
    // names (a cited relationship, E9). A defeated line is drawn as its
    // relationship, with the cross (DF4), and takes a ball as any.
    if edge.to_relationship || !matches!(edge.kind, EdgeKind::SupportedBy | EdgeKind::InContextOf) {
        return Err(Refusal::NotABallPlace);
    }
    let node = view
        .nodes
        .iter()
        .find(|node| node.id == edge.to)
        .ok_or(Refusal::NotANode)?;
    if node.kind == NodeKind::Neutral {
        return Err(Refusal::KindUnknown);
    }
    // W74: not in a contract module, where the editor does not set it.
    if node.contract.is_some() {
        return Err(Refusal::InContractModule);
    }
    // PT7: the ball is the element's, and GSN means it on one line. R18
    // draws none on an element several lines reach (AF-VIEW-017); a tag a
    // file has there may still be removed.
    let lines = view
        .edges
        .iter()
        .filter(|other| {
            other.to == edge.to
                && !other.to_relationship
                && matches!(other.kind, EdgeKind::SupportedBy | EdgeKind::InContextOf)
        })
        .count();
    let element = document.get(&edge.to).ok_or(Refusal::NotANode)?;
    // G5-Q1 of the pattern plan, decided (a): a ball before a choice ranges
    // over all its alternatives (§2:8.1.6), and is the choice's, as a ball
    // on the line into a Strategy is the Strategy's (E13).
    Ok((element, lines > 1, node.kind == NodeKind::Choice))
}

/// W55 and PT6: a ball set on an element that is not abstract marks it, so
/// an element that names an `abstractForm`, an instance, takes none (§8.2,
/// SACM-ABS-001).
fn markable(element: SacmElement<'_>) -> Result<(), Refusal> {
    if !element.is_abstract() && element.abstract_form().is_some() {
        return Err(Refusal::InstanceOfPattern);
    }
    Ok(())
}

/// W55: what the line's menu offers for `line`.
///
/// # Errors
///
/// Why no ball can be set on the line at all: [`Refusal::NotANode`] for a
/// line the view does not draw, [`Refusal::NotABallPlace`],
/// [`Refusal::KindUnknown`], or [`Refusal::BallOnSeveralParents`] for an
/// element several lines reach that has no multiplicity tag to remove, in a
/// pattern file. In a case that line is answered, its Many and Optional
/// refused with [`Refusal::PatternOnly`] and its None with
/// [`Refusal::BallOnSeveralParents`], and nothing is removable (W65).
pub fn balls(document: &Document, view: &View, line: Line<'_>) -> Result<Balls, Refusal> {
    let (element, several, choice) = lower(document, view, line)?;
    let tagged = !tags(element, MULTIPLICITY_KEY).is_empty();
    // W65 (TP20): a case only removes a ball; one is set in a pattern file.
    let case = !crate::pattern::is_pattern(document);
    // In a case the menu answers why nothing is added (AF-EDIT-069), and
    // None says why there is nothing to remove, so no choice is offered.
    if several && !tagged && !case {
        return Err(Refusal::BallOnSeveralParents);
    }
    let current = view
        .edges
        .iter()
        .find(|edge| {
            edge.relationship == line.relationship && edge.from == line.from && edge.to == line.to
        })
        .and_then(|edge| edge.multiplicity.as_ref())
        .map(|ball| ball.kind);
    let instance = markable(element).err();
    let choices = BALLS
        .iter()
        .map(|kind| {
            let refusal = match kind {
                // None where there is no tag to remove, under several parents.
                None if several && !tagged => Some(Refusal::BallOnSeveralParents),
                None => None,
                Some(_) if case => Some(Refusal::PatternOnly),
                Some(_) if several => Some(Refusal::BallOnSeveralParents),
                Some(_) => instance,
            };
            // #799, #802: what the choice deletes, or the values it drops
            // from the tag it sets, go nowhere while XMI metadata names one.
            let refusal = refusal
                .or_else(|| unfreed(document, &ball_steps(document, element, choice, *kind)).err());
            (*kind, refusal)
        })
        .collect();
    Ok(Balls {
        element: element.id().as_str().to_owned(),
        current,
        choices,
        marks: !element.is_abstract(),
        labelled: !label_parts(element).1.is_empty(),
        removable: tagged,
        unmarks: tagged && unmarks(document, element, choice),
    })
}

/// What setting the ball of the line into `element` to `kind` does, as
/// in a pattern file, where a ball is set (W55): the first multiplicity
/// tag R18 reads set to the ball's value, or one made, and any other
/// deleted; for a hollow ball the label deleted too, its tags and the
/// constraints they name, as a hollow ball takes none; and the element
/// marked uninstantiated if it is not (PT6). For `None`, every part of the
/// ball deleted. Nothing when it would change nothing: the ball the line
/// already has, on an abstract element, with no label a hollow ball would
/// remove; or `None` where no ball is recorded, a label tag where none is
/// (AF-VIEW-018) not being what the menu shows, and left as the file has
/// it.
///
/// On a `choice` (G5-Q1), `None` clears the mark too, where nothing else
/// needs it ([`unmarks`]): the mark is the ball's there, a choice being no
/// element the user marks (AF-EDIT-114) and its mark not drawn (E14).
fn ball_steps(
    document: &Document,
    element: SacmElement<'_>,
    choice: bool,
    kind: Option<MultiplicityKind>,
) -> Vec<edit::Operation> {
    let balls = tags(element, MULTIPLICITY_KEY);
    let delete = |part: &ElementId| -> edit::Operation { DeleteElement::new(part.clone()).into() };
    let Some(kind) = kind else {
        if balls.is_empty() {
            return Vec::new();
        }
        let mut steps: Vec<edit::Operation> = ball_parts(element).iter().map(delete).collect();
        if unmarks(document, element, choice) {
            steps.push(SetFlag::new(element.id().clone(), Flag::IsAbstract, false).into());
        }
        return steps;
    };
    let (labels, constraints) = label_parts(element);
    let held = matches!(balls.as_slice(), [(_, Some(held))] if *held == value(kind));
    let label_kept = kind == MultiplicityKind::Many || labels.is_empty();
    if held && label_kept && element.is_abstract() {
        return Vec::new();
    }
    let id = element.id();
    let mut steps = vec![tagged(
        id,
        balls.first().map(|(tag, _)| tag),
        MULTIPLICITY_KEY,
        value(kind),
    )];
    steps.extend(balls.iter().skip(1).map(|(tag, _)| delete(tag)));
    if kind == MultiplicityKind::Optional {
        steps.extend(labels.iter().chain(&constraints).map(delete));
    }
    if !element.is_abstract() {
        steps.push(SetFlag::new(id.clone(), Flag::IsAbstract, true).into());
    }
    steps
}

/// W91 (G5-Q1): whether removing the ball of the `choice` `element` clears
/// its uninstantiated mark: it is a choice, marked, and nothing but its ball
/// needs the mark. Its own texts hold no parameter token, as a label "{k}
/// of 3" does, whose choice the pattern leaves to instantiate (Table 1:3-2,
/// T3); no implementation constraint of its own is left when the ball's go
/// (SACM 2.3 §8.6); and nothing names it as its `abstractForm` (§8.2). A
/// mark the file had before the ball was set is then kept.
fn unmarks(document: &Document, element: SacmElement<'_>, choice: bool) -> bool {
    if !choice || !element.is_abstract() {
        return false;
    }
    let parts = ball_parts(element);
    element
        .implementation_constraints()
        .all(|constraint| parts.contains(constraint.id()))
        && crate::parameters::own_tokens(document, element.id().as_str()).is_empty()
        && !document
            .referrers(element.id().as_str())
            .iter()
            .any(|referrer| referrer.end() == sacm::model::ReferenceEnd::AbstractForm)
}

/// W55: sets the ball of `line` to `kind`, or removes it for `None`.
///
/// A ball set writes the tag on the element at the line's lower end (one,
/// any others with the key removed) and marks the element uninstantiated if
/// it is not (PT6). A hollow ball takes no label: the element's label tags
/// and the constraints they name are removed with a solid ball changed to
/// it. `None` removes the tag, and the label with it; the uninstantiated
/// mark stays, the user's to clear (PT6), but on a choice, whose mark is
/// its ball's, `None` clears it too where nothing else needs it (W91,
/// [`Balls::unmarks`]). The element's other constraints
/// are its own rules and are never changed (PT5).
///
/// # Errors
///
/// What [`balls`] refuses, [`Refusal::PatternOnly`] for a ball set in a
/// case, which is not a pattern file (W65; `None` removes one there),
/// [`Refusal::BallOnSeveralParents`] for a ball set
/// on an element several lines reach (`None` removes a tag there), and
/// [`Refusal::InstanceOfPattern`] for a ball set on an instance, as
/// [`AddError::Refused`]; [`AddError::Edit`] when
/// libSACM refused an operation, which is a fault in these rules. The
/// document is then unchanged.
pub fn set_ball(
    document: &mut Document,
    view: &View,
    line: Line<'_>,
    kind: Option<MultiplicityKind>,
) -> Result<TextSet, AddError> {
    let (element, several, choice) = lower(document, view, line).map_err(AddError::Refused)?;
    let steps = ball_steps(document, element, choice, kind);
    match kind {
        // W65 (TP20): a case only removes a ball. The ball a line already
        // has, on an abstract element, changes nothing, as in a pattern.
        Some(_) if !crate::pattern::is_pattern(document) => {
            if steps.is_empty() {
                return Ok(TextSet::Unchanged);
            }
            return Err(AddError::Refused(Refusal::PatternOnly));
        }
        Some(_) if several => return Err(AddError::Refused(Refusal::BallOnSeveralParents)),
        Some(_) => markable(element).map_err(AddError::Refused)?,
        None => {}
    }
    if steps.is_empty() {
        return Ok(TextSet::Unchanged);
    }
    // #799, #802: as `balls` refuses it.
    unfreed(document, &steps).map_err(AddError::Refused)?;
    let mutation = edit::batch(document, |tx| -> Result<(), BatchError> {
        for step in steps {
            tx.apply(step)?;
        }
        Ok(())
    })
    .map_err(AddError::Edit)?;
    Ok(TextSet::Changed(mutation))
}

/// W56 and W65: whether the label of the ball on the line into the node
/// `id` can be removed, as an empty label removes it: `Ok(true)` when there
/// is one to remove, `Ok(false)` when there is none. A label is removed in a
/// case too, and from a hollow ball, which takes none (AF-GSN-013's repair
/// in a case: the label alone, the ball and the mark as the file has them).
///
/// # Errors
///
/// [`Refusal::NotANode`]; [`Refusal::NoSolidBall`] when the line into the
/// node draws no ball.
pub fn label_removal(document: &Document, view: &View, id: &str) -> Result<bool, Refusal> {
    if !view.nodes.iter().any(|node| node.id == id) {
        return Err(Refusal::NotANode);
    }
    let ball = view
        .edges
        .iter()
        .any(|edge| edge.to == id && !edge.to_relationship && edge.multiplicity.is_some());
    if !ball {
        return Err(Refusal::NoSolidBall);
    }
    let element = document.get(id).ok_or(Refusal::NotANode)?;
    if tags(element, MULTIPLICITY_LABEL_KEY).is_empty() {
        return Ok(false);
    }
    // #799: the label's tags and constraints are not deleted while XMI
    // metadata names one.
    let (labels, constraints) = label_parts(element);
    unnamed(document, labels.iter().chain(&constraints))?;
    Ok(true)
}

/// W56 and W65: whether a label can be given to the ball on the line into
/// the node `id`, as a text that is not empty gives one.
///
/// # Errors
///
/// [`Refusal::NotANode`]; [`Refusal::PatternOnly`] in a case, which is not a
/// pattern file (W65); [`Refusal::NoSolidBall`] when the line into the node
/// draws no solid ball; [`Refusal::InstanceOfPattern`] for an element that
/// is not abstract and names an `abstractForm`, which the label would mark.
pub fn label_settable(document: &Document, view: &View, id: &str) -> Result<(), Refusal> {
    if !view.nodes.iter().any(|node| node.id == id) {
        return Err(Refusal::NotANode);
    }
    // W65 (TP20): a case only removes a label; one is given in a pattern.
    if !crate::pattern::is_pattern(document) {
        return Err(Refusal::PatternOnly);
    }
    // A solid ball as drawn (R18): one line, a known value.
    let solid = view.edges.iter().any(|edge| {
        edge.to == id
            && edge
                .multiplicity
                .as_ref()
                .is_some_and(|ball| ball.kind == MultiplicityKind::Many)
    });
    if !solid {
        return Err(Refusal::NoSolidBall);
    }
    let element = document.get(id).ok_or(Refusal::NotANode)?;
    markable(element)?;
    // #799: a new label deletes the label tags but the first, which are
    // not deleted while XMI metadata names one.
    if current_label(element).is_none() {
        let labels = tags(element, MULTIPLICITY_LABEL_KEY);
        unnamed(document, labels.iter().skip(1).map(|(tag, _)| tag))?;
        // #802: and sets the first to the new constraint's id, its one
        // value, dropping its others. That id is the batch's to give, but
        // any one value drops the same ones: libSACM keeps a value's id by
        // its position.
        if let Some((first, _)) = labels.first() {
            let set = tagged(element.id(), Some(first), MULTIPLICITY_LABEL_KEY, "label");
            unfreed(document, [&set])?;
        }
    }
    Ok(())
}

/// LG1: whether one language of the label of the ball on the line into
/// the node `id` can be emptied: as [`label_removal`] asks, a node with a
/// ball of either kind on the line into it.
fn label_emptiable(view: &View, id: &str) -> Result<(), Refusal> {
    if !view.nodes.iter().any(|node| node.id == id) {
        return Err(Refusal::NotANode);
    }
    let ball = view
        .edges
        .iter()
        .any(|edge| edge.to == id && !edge.to_relationship && edge.multiplicity.is_some());
    if ball {
        Ok(())
    } else {
        Err(Refusal::NoSolidBall)
    }
}

/// LG1: the label's value in `language` emptied, as W17 empties a
/// statement's, the others kept; the node is not marked.
fn clear_one(document: &mut Document, id: &str, language: &str) -> Result<TextSet, AddError> {
    let refused = AddError::Refused;
    let element = document.get(id).ok_or(refused(Refusal::NotANode))?;
    let Some(constraint) = current_label(element) else {
        return Ok(TextSet::Unchanged);
    };
    let values = constraint
        .content()
        .map(|content| content.values().to_vec())
        .unwrap_or_default();
    let step: edit::Operation = match af_terms::text::written(document, &values, "", language) {
        af_terms::text::Written::Values(values) => SetContent::new(
            constraint.id().clone(),
            values.into_iter().collect::<MultiLangString>(),
        )
        .into(),
        af_terms::text::Written::Unchanged => return Ok(TextSet::Unchanged),
        af_terms::text::Written::Expression => return Err(refused(Refusal::TextIsExpression)),
    };
    let mutation = edit::batch(document, |tx| -> Result<(), BatchError> {
        tx.apply(step)?;
        Ok(())
    })
    .map_err(AddError::Edit)?;
    Ok(TextSet::Changed(mutation))
}

/// The label of the ball on the line into `element` as R18 draws it: the
/// constraint of its own that every label tag names.
pub(super) fn current_label(element: SacmElement<'_>) -> Option<SacmElement<'_>> {
    let labels = tags(element, MULTIPLICITY_LABEL_KEY);
    let agreed = labels
        .first()
        .and_then(|(_, named)| *named)
        .filter(|named| labels.iter().all(|(_, other)| *other == Some(*named)))?;
    element
        .implementation_constraints()
        .find(|constraint| constraint.id().as_str() == agreed)
}

/// W56: sets the label of the solid ball on the line into the node `id` to
/// `text`, without the space around it, in `language` as a statement is
/// written (W17). An empty text removes the label: its tags and the
/// constraints of the element's own they name, under a hollow ball too,
/// which takes none (W65: AF-GSN-013's repair in a case, the ball and the
/// mark left as they are); but in a pattern, when `language`'s value holds
/// text and another language's does too, an empty text empties
/// `language`'s value alone, under either ball, and marks nothing (LG1).
///
/// The label is the constraint the element's label tag names, when that is
/// one of its own: its value read in `language` (T3) is replaced, the others
/// kept. With none, a constraint is made, tagged `en` as a first text is
/// (W17), and the tag set to name it; a label tag naming no constraint of
/// the element is pointed at the new one, and any other label tag removed.
/// An element that is not abstract is marked, as a ball set marks it (PT6).
///
/// # Errors
///
/// [`Refusal::NotANode`]; [`Refusal::PatternOnly`] for a text in a case,
/// which is not a pattern file (W65); [`Refusal::NoSolidBall`] when the
/// line into the node draws no solid ball, or for an empty text no ball;
/// [`Refusal::InstanceOfPattern`] for an element
/// it would mark that names an `abstractForm`; [`Refusal::TextIsExpression`]
/// for a value that is a terminology expression's.
pub(super) fn set_label(
    document: &mut Document,
    view: &View,
    id: &str,
    text: &str,
    language: &str,
) -> Result<TextSet, AddError> {
    let refused = AddError::Refused;
    let text = text.trim();
    // LG1: one language's field emptied in a pattern, while another
    // language holds the label, empties that language's value alone.
    let clears_one = text.is_empty()
        && crate::pattern::is_pattern(document)
        && document
            .get(id)
            .and_then(current_label)
            .is_some_and(|constraint| {
                let values = constraint
                    .content()
                    .map(|content| content.values().to_vec())
                    .unwrap_or_default();
                af_terms::text::held_in(document, &values, language)
                    && af_terms::text::held_elsewhere(document, &values, language)
            });
    if clears_one {
        // A label is emptied where it may be removed: under either ball,
        // in a pattern; nothing is marked (W65, W56).
        label_emptiable(view, id).map_err(refused)?;
        return clear_one(document, id, language);
    }
    if text.is_empty() {
        label_removal(document, view, id).map_err(refused)?;
    } else {
        label_settable(document, view, id).map_err(refused)?;
    }
    let element = document.get(id).ok_or(refused(Refusal::NotANode))?;
    let element_id = element.id().clone();
    let labels = tags(element, MULTIPLICITY_LABEL_KEY);
    let (label_tags, constraints) = label_parts(element);
    let mut steps: Vec<edit::Operation> = Vec::new();
    let mut made: Option<CreateImplementationConstraint> = None;
    if text.is_empty() {
        if label_tags.is_empty() {
            return Ok(TextSet::Unchanged);
        }
        for tag in &label_tags {
            steps.push(DeleteElement::new(tag.clone()).into());
        }
        for constraint in &constraints {
            steps.push(DeleteElement::new(constraint.clone()).into());
        }
    } else {
        markable(element).map_err(refused)?;
        // The label as R18 draws it: every tag names the same constraint, one
        // of the element's own.
        match current_label(element) {
            Some(constraint) => {
                let values = constraint
                    .content()
                    .map(|content| content.values().to_vec())
                    .unwrap_or_default();
                match af_terms::text::written(document, &values, text, language) {
                    af_terms::text::Written::Values(values) => steps.push(
                        SetContent::new(
                            constraint.id().clone(),
                            values.into_iter().collect::<MultiLangString>(),
                        )
                        .into(),
                    ),
                    af_terms::text::Written::Unchanged => {}
                    af_terms::text::Written::Expression => {
                        return Err(refused(Refusal::TextIsExpression));
                    }
                }
            }
            None => {
                made = Some(CreateImplementationConstraint::new(
                    element_id.clone(),
                    LangString::new(text).with_lang(language),
                ));
                for (tag, _) in labels.iter().skip(1) {
                    steps.push(DeleteElement::new(tag.clone()).into());
                }
            }
        }
        if !element.is_abstract() {
            steps.push(SetFlag::new(element_id.clone(), Flag::IsAbstract, true).into());
        }
        if steps.is_empty() && made.is_none() {
            return Ok(TextSet::Unchanged);
        }
    }
    let first = labels.first().map(|(tag, _)| tag.clone());
    let mutation = edit::batch(document, |tx| -> Result<(), BatchError> {
        if let Some(constraint) = made {
            let created = tx.apply(constraint)?;
            let constraint = created.created_ids()[0].as_str().to_owned();
            tx.apply(tagged(
                &element_id,
                first.as_ref(),
                MULTIPLICITY_LABEL_KEY,
                &constraint,
            ))?;
        }
        for step in steps {
            tx.apply(step)?;
        }
        Ok(())
    })
    .map_err(AddError::Edit)?;
    Ok(TextSet::Changed(mutation))
}
