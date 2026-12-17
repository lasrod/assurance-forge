//! GSN's choice (GSN v3 Table 1:3-1, Figure 1:3-1): a solid diamond between
//! a Goal and its alternatives, with its optional label "m of n". W83 adds
//! one, W84 sets its label and the bound it says, W85 removes it, in
//! `docs/standards/sacm-gsn-mapping.md`: the inverse of R37.
//!
//! A choice is carried as pattern plan PT10 (b) decides: an
//! `ArgumentReasoning`, tagged `assuranceForge.gsn.role` = `Choice`, as the
//! `reasoning` of the one `AssertedInference` whose sources are the
//! alternatives, as a Strategy is (E1). SACM 2.4's `Join` sits "in a
//! structure like a Strategy", as an `ArgumentReasoning` whose statement is
//! the Join (§15.1.3), and its bounds are tagged values named as the `Join`
//! names its attributes, `lowerBound` and `upperBound` (§15.1.1). The label
//! is the statement; "1 of 3" is `upperBound` = 1, an upper bound alone
//! being "a single number"; a label that is a parameter is text, with no
//! bound. Each change is one `sacm::edit::batch`, applied all or not at all.
//!
//! A choice is added only in a pattern file (W65, AF-EDIT-069), and only
//! where PT10 (b) carries it: below a Goal over its support lines to Goals.
//! A ball on the line into the diamond is the choice's (G5-Q1, decided on
//! 13 December 2026: W91), set in `multiplicity`; a choice with a Strategy
//! on its line stays refused (G5-Q2, AF-EDIT-112).

use sacm::edit::{
    self, BatchError, BatchMutation, CreateArgumentReasoning, CreateTaggedValue, DeleteElement,
    SetContent, SetReferences,
};
use sacm::model::{
    AbstractClass, Document, ElementId, ElementKind as SacmKind, LangString, MultiLangString,
    ReferenceEnd, SacmElement,
};

use super::named::unnamed;
use super::{AddError, Added, Refusal, TextSet, argument_package, deletable, statement_operation};
use crate::view::{
    CHOICE_ROLE, EdgeKind, LOWER_BOUND_KEY, NodeKind, ROLE_KEY, UPPER_BOUND_KEY, View,
    choice_label_bound,
};

/// What adding a choice below a Goal does (W83): the one inference kept,
/// which takes every alternative as its source and the choice as its
/// reasoning, and the others, which go.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChoicePlan {
    /// The SACM id of the Goal.
    pub goal: String,
    /// The SACM id of the inference that keeps its id and target.
    pub inference: String,
    /// The SACM ids of the alternatives, in the order of their lines.
    pub alternatives: Vec<String>,
    /// The SACM ids of the other inferences, which go.
    pub merged: Vec<String>,
}

/// W83: whether a choice can be added below the node `goal`, over its
/// support lines, and what that does.
///
/// # Errors
///
/// [`Refusal::NotANode`] for no node; [`Refusal::ChoiceWithStrategy`] for a
/// Strategy (G5-Q2); [`Refusal::AtChoice`] for a choice, or a Goal with one
/// below it; [`Refusal::NotAGoal`] for any other node;
/// [`Refusal::InContractModule`], [`Refusal::UnderAway`];
/// [`Refusal::PatternOnly`] in a case (W65); then, over the Goal's lines:
/// [`Refusal::ChoiceWithStrategy`] for a line into a Strategy (G5-Q2),
/// [`Refusal::ChoiceOverNonGoal`] for a line that is not support by
/// inference to a Goal, [`Refusal::ChoiceTooFew`] for fewer than two
/// alternatives, [`Refusal::Entangled`] for an inference that says more than
/// that its sources support the Goal, and [`Refusal::NamedByMetadata`] for
/// one XMI metadata names (#799).
pub fn choice_addable(document: &Document, view: &View, goal: &str) -> Result<ChoicePlan, Refusal> {
    let node = view
        .nodes
        .iter()
        .find(|node| node.id == goal)
        .ok_or(Refusal::NotANode)?;
    match node.kind {
        NodeKind::Goal => {}
        NodeKind::Strategy => return Err(Refusal::ChoiceWithStrategy),
        NodeKind::Choice => return Err(Refusal::AtChoice),
        _ => return Err(Refusal::NotAGoal),
    }
    if node.contract.is_some() {
        return Err(Refusal::InContractModule);
    }
    if node.away.is_some() {
        return Err(Refusal::UnderAway);
    }
    // W65 (TP20): a case only removes pattern notation.
    if !crate::pattern::is_pattern(document) {
        return Err(Refusal::PatternOnly);
    }
    let kind = |id: &str| {
        view.nodes
            .iter()
            .find(|node| node.id == id)
            .map(|node| node.kind)
    };
    let mut alternatives: Vec<String> = Vec::new();
    let mut relationships: Vec<String> = Vec::new();
    for edge in view
        .edges
        .iter()
        .filter(|edge| edge.from == goal && !edge.to_relationship)
    {
        match edge.kind {
            // Context stays the Goal's.
            EdgeKind::InContextOf => continue,
            // A challenge is the challenger's line, from it.
            EdgeKind::Challenge => continue,
            // A cited line says something a choice does not. A defeated
            // one is refused below, as no relationship that says more is
            // merged (`deletable`, DF8).
            EdgeKind::Neutral => return Err(Refusal::ChoiceOverNonGoal),
            EdgeKind::SupportedBy => {}
        }
        match kind(&edge.to) {
            Some(NodeKind::Goal) => {}
            Some(NodeKind::Strategy) => return Err(Refusal::ChoiceWithStrategy),
            Some(NodeKind::Choice) => return Err(Refusal::AtChoice),
            _ => return Err(Refusal::ChoiceOverNonGoal),
        }
        let relationship = document.get(&edge.relationship).ok_or(Refusal::NotANode)?;
        // The Goal is the inference's conclusion: a line the view draws
        // from it some other way is not one a choice can take.
        if relationship.kind() != SacmKind::AssertedInference
            || relationship.reasoning().is_some()
            || relationship.target().map(|target| target.as_str()) != Some(goal)
        {
            return Err(Refusal::ChoiceOverNonGoal);
        }
        if !alternatives.contains(&edge.to) {
            alternatives.push(edge.to.clone());
        }
        if !relationships.contains(&edge.relationship) {
            relationships.push(edge.relationship.clone());
        }
    }
    if alternatives.len() < 2 {
        return Err(Refusal::ChoiceTooFew);
    }
    for id in &relationships {
        let relationship = document.get(id).ok_or(Refusal::NotANode)?;
        // Every source is an alternative drawn: one the view does not draw
        // would be dropped from the sources unseen.
        if relationship
            .sources()
            .iter()
            .any(|source| !alternatives.iter().any(|known| known == source.as_str()))
        {
            return Err(Refusal::Entangled);
        }
        // W25: a relationship that says more than "these support the Goal",
        // an ACP on it, a challenge of it, a description, is about one line,
        // not the choice; it is neither merged nor kept as the choice's.
        deletable(document, relationship.id())?;
    }
    let (inference, merged) = relationships.split_first().ok_or(Refusal::ChoiceTooFew)?;
    let merged_ids: Vec<ElementId> = merged
        .iter()
        .filter_map(|id| document.get(id).map(|element| element.id().clone()))
        .collect();
    unnamed(document, &merged_ids)?;
    Ok(ChoicePlan {
        goal: goal.to_owned(),
        inference: inference.clone(),
        alternatives,
        merged: merged.to_vec(),
    })
}

/// W83: adds a choice below the Goal `goal`, over its support lines, as
/// [`choice_addable`] says: a new `ArgumentReasoning` tagged
/// `assuranceForge.gsn.role` = `Choice`, with no label, in the kept
/// inference's argument package; the other inferences deleted; the kept one
/// given every alternative as its sources and the choice as its reasoning.
/// The choice is the element answered.
///
/// # Errors
///
/// What [`choice_addable`] refuses, as [`AddError::Refused`];
/// [`AddError::Edit`] when libSACM refused an operation, which is a fault
/// in these rules. The document is then unchanged.
pub fn add_choice(document: &mut Document, view: &View, goal: &str) -> Result<Added, AddError> {
    let plan = choice_addable(document, view, goal).map_err(AddError::Refused)?;
    let id = |text: &str| -> Result<ElementId, AddError> {
        document
            .get(text)
            .map(|element| element.id().clone())
            .ok_or(AddError::Refused(Refusal::NotANode))
    };
    let inference = id(&plan.inference)?;
    let alternatives = plan
        .alternatives
        .iter()
        .map(|alternative| id(alternative))
        .collect::<Result<Vec<_>, _>>()?;
    let merged = plan
        .merged
        .iter()
        .map(|other| id(other))
        .collect::<Result<Vec<_>, _>>()?;
    let package = document
        .get(plan.inference.as_str())
        .and_then(argument_package)
        .ok_or(AddError::Refused(Refusal::NoPackage))?;
    let mut made: Option<ElementId> = None;
    let mutation = edit::batch(document, |tx| -> Result<(), BatchError> {
        let created = tx.apply(CreateArgumentReasoning::new(
            package.clone(),
            LangString::default(),
        ))?;
        let choice = created.created_ids()[0].clone();
        tx.apply(CreateTaggedValue::new(
            choice.clone(),
            LangString::new(ROLE_KEY),
            LangString::new(CHOICE_ROLE),
        ))?;
        for other in merged {
            tx.apply(DeleteElement::new(other))?;
        }
        tx.apply(SetReferences::new(
            inference.clone(),
            ReferenceEnd::Source,
            alternatives,
        ))?;
        tx.apply(SetReferences::new(
            inference,
            ReferenceEnd::Reasoning,
            [choice.clone()],
        ))?;
        made = Some(choice);
        Ok(())
    })
    .map_err(AddError::Edit)?;
    Ok(Added {
        element: made
            .map(|made| made.as_str().to_owned())
            .unwrap_or_default(),
        mutation,
    })
}

/// W85: whether the choice `choice` can be removed: the relationships whose
/// reasoning it is, which keep their sources and lose it.
///
/// # Errors
///
/// [`Refusal::NotANode`] for anything but a choice the view draws;
/// [`Refusal::InContractModule`]; [`Refusal::Entangled`] when anything but a
/// relationship's reasoning refers to it, a challenge or a context of it,
/// which would be left naming nothing; [`Refusal::NamedByMetadata`] when XMI
/// metadata names it (#799).
pub fn choice_removable(
    document: &Document,
    view: &View,
    choice: &str,
) -> Result<Vec<String>, Refusal> {
    let node = view
        .nodes
        .iter()
        .find(|node| node.id == choice && node.kind == NodeKind::Choice)
        .ok_or(Refusal::NotANode)?;
    if node.contract.is_some() {
        return Err(Refusal::InContractModule);
    }
    let element = document.get(choice).ok_or(Refusal::NotANode)?;
    let mut reasoned: Vec<String> = Vec::new();
    for referrer in document.referrers(choice) {
        let holder = referrer.holder();
        let is_reasoning = referrer.end() == ReferenceEnd::Reasoning
            && holder.kind().is_a(AbstractClass::AssertedRelationship);
        if !is_reasoning {
            return Err(Refusal::Entangled);
        }
        let id = holder.id().as_str().to_owned();
        if !reasoned.contains(&id) {
            reasoned.push(id);
        }
    }
    unnamed(document, [element.id()])?;
    Ok(reasoned)
}

/// W85: removes the choice `choice`: each relationship whose reasoning it
/// is keeps its target and sources, so the Goal is supported by each
/// alternative as before the choice was added, and the `ArgumentReasoning`
/// is deleted, with its label and bounds. Allowed in a case too, where it
/// is the removal of pattern notation (W65).
///
/// # Errors
///
/// What [`choice_removable`] refuses, as [`AddError::Refused`];
/// [`AddError::Edit`] when libSACM refused an operation. The document is
/// then unchanged.
pub fn remove_choice(
    document: &mut Document,
    view: &View,
    choice: &str,
) -> Result<BatchMutation, AddError> {
    let reasoned = choice_removable(document, view, choice).map_err(AddError::Refused)?;
    let ids = |text: &str| -> Result<ElementId, AddError> {
        document
            .get(text)
            .map(|element| element.id().clone())
            .ok_or(AddError::Refused(Refusal::NotANode))
    };
    let element = ids(choice)?;
    let reasoned = reasoned
        .iter()
        .map(|id| ids(id))
        .collect::<Result<Vec<_>, _>>()?;
    edit::batch(document, |tx| -> Result<(), BatchError> {
        for relationship in reasoned {
            tx.apply(SetReferences::new(
                relationship,
                ReferenceEnd::Reasoning,
                Vec::<ElementId>::new(),
            ))?;
        }
        tx.apply(DeleteElement::new(element))?;
        Ok(())
    })
    .map_err(AddError::Edit)
}

/// The tags of `element` with `key`, each with its id and first value.
fn tags(element: SacmElement<'_>, key: &str) -> Vec<(ElementId, Option<String>)> {
    element
        .tagged_values()
        .filter(|tag| {
            tag.key()
                .and_then(|key| key.values().first())
                .and_then(|value| value.content())
                == Some(key)
        })
        .map(|tag| {
            (
                tag.id().clone(),
                tag.content()
                    .and_then(|content| content.values().first())
                    .and_then(|value| value.content())
                    .map(str::to_owned),
            )
        })
        .collect()
}

/// W84: sets the label of the choice `id`, its statement, to `text`,
/// without the space around it, in `language` as W17 writes a statement,
/// and its bound to what the label then says (R37): `upperBound` = `m` for
/// "m of n", the first such tag set or one made and any other deleted, and
/// every `lowerBound` deleted, an upper bound alone being "a single number";
/// for any other label, every bound tag deleted. An empty text removes the
/// label, its descriptions, and the bounds with it: a choice with no label
/// is "any value from one to the number of supporting elements" (Table
/// 1:3-1); but in a pattern, when `language`'s value holds text and another
/// language's does too, an empty text empties `language`'s value alone, as
/// W17 writes a statement, and the bound follows the values left (LG1).
///
/// # Errors
///
/// [`Refusal::PatternOnly`] for a text in a case (W65; an empty one removes
/// the label there); [`Refusal::TextIsExpression`] for a value that is a
/// terminology expression's; [`Refusal::NamedByMetadata`] when XMI metadata
/// names what it deletes (#799).
pub(super) fn set_label(
    document: &mut Document,
    id: &str,
    text: &str,
    language: &str,
) -> Result<TextSet, AddError> {
    let refused = AddError::Refused;
    let text = text.trim();
    if !text.is_empty() && !crate::pattern::is_pattern(document) {
        return Err(refused(Refusal::PatternOnly));
    }
    let element = document.get(id).ok_or(refused(Refusal::NotANode))?;
    let element_id = element.id().clone();
    let uppers = tags(element, UPPER_BOUND_KEY);
    let lowers = tags(element, LOWER_BOUND_KEY);
    let mut steps: Vec<edit::Operation> = Vec::new();
    let delete = |id: &ElementId| -> edit::Operation { DeleteElement::new(id.clone()).into() };
    // LG1: one language's field emptied in a pattern, while another
    // language holds the label, empties that language's value alone.
    let held: Vec<LangString> = element
        .descriptions()
        .next()
        .and_then(|description| description.content())
        .map(|content| content.values().to_vec())
        .unwrap_or_default();
    let clears_one = text.is_empty()
        && crate::pattern::is_pattern(document)
        && af_terms::text::held_in(document, &held, language)
        && af_terms::text::held_elsewhere(document, &held, language);
    if text.is_empty() && !clears_one {
        let descriptions: Vec<ElementId> = element
            .descriptions()
            .map(|description| description.id().clone())
            .collect();
        steps.extend(descriptions.iter().map(delete));
        steps.extend(uppers.iter().chain(&lowers).map(|(tag, _)| delete(tag)));
    } else {
        // The label's values once it is written, as R37 reads its bound.
        let current: Vec<sacm::model::LangString> = element
            .descriptions()
            .next()
            .and_then(|description| description.content())
            .map(|content| content.values().to_vec())
            .unwrap_or_default();
        let after: Vec<String> = if element.descriptions().next().is_none() {
            vec![text.to_owned()]
        } else {
            match af_terms::text::written(document, &current, text, language) {
                af_terms::text::Written::Values(values) => values
                    .iter()
                    .filter_map(|value| value.content().map(str::to_owned))
                    .collect(),
                af_terms::text::Written::Unchanged => current
                    .iter()
                    .filter_map(|value| value.content().map(str::to_owned))
                    .collect(),
                af_terms::text::Written::Expression => {
                    return Err(refused(Refusal::TextIsExpression));
                }
            }
        };
        if let Some(operation) =
            statement_operation(document, element, text, language, super::Emptied::Refused)?
        {
            steps.push(operation);
        }
        // The bound the value written says; when it says none, the one the
        // values say as R37 reads them. Values in that form that disagree,
        // as another language's not yet edited, keep the tags as they are:
        // an edit in one language never deletes the bound (LG1, W84).
        let bound = match choice_label_bound([text]) {
            Some(m) => Bound::Set(m),
            None if after
                .iter()
                .all(|value| choice_label_bound([value.as_str()]).is_none()) =>
            {
                Bound::Removed
            }
            None => match choice_label_bound(after.iter().map(String::as_str)) {
                Some(m) => Bound::Set(m),
                None => Bound::Kept,
            },
        };
        match bound {
            Bound::Kept => {}
            Bound::Set(m) => {
                let value = m.to_string();
                match uppers.split_first() {
                    Some(((first, held), rest)) => {
                        if held.as_deref() != Some(value.as_str()) {
                            steps.push(
                                SetContent::new(
                                    first.clone(),
                                    MultiLangString::from(value.as_str()),
                                )
                                .into(),
                            );
                        }
                        steps.extend(rest.iter().map(|(tag, _)| delete(tag)));
                    }
                    None => steps.push(
                        CreateTaggedValue::new(
                            element_id.clone(),
                            LangString::new(UPPER_BOUND_KEY),
                            LangString::new(value.as_str()),
                        )
                        .into(),
                    ),
                }
            }
            Bound::Removed => steps.extend(uppers.iter().map(|(tag, _)| delete(tag))),
        }
        if !matches!(bound, Bound::Kept) {
            steps.extend(lowers.iter().map(|(tag, _)| delete(tag)));
        }
    }
    if steps.is_empty() {
        return Ok(TextSet::Unchanged);
    }
    // #799, #802: what it deletes, or the values it drops, go nowhere while
    // XMI metadata names one.
    super::named::unfreed(document, &steps).map_err(refused)?;
    let mutation = edit::batch(document, |tx| -> Result<(), BatchError> {
        for step in steps {
            tx.apply(step)?;
        }
        Ok(())
    })
    .map_err(AddError::Edit)?;
    Ok(TextSet::Changed(mutation))
}

/// What writing a choice's label does to its bound tags (W84).
enum Bound {
    /// The first `upperBound` set to m, any other deleted.
    Set(u32),
    /// Every `upperBound` deleted: no value says a bound.
    Removed,
    /// Left as they are: the values that say a bound disagree.
    Kept,
}
