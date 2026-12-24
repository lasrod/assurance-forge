//! The to-be-supported-by-contract mark of a Goal set and cleared (W70 in
//! `docs/standards/sacm-gsn-mapping.md`; M9 of the modular plan,
//! `docs/roadmap/modular-extension.md`, MX18): the inverse of R29.
//!
//! GSN v3 Table 1:4-1: the decorator "denotes that support for the claim
//! presented by the attached goal is intended to be provided from an
//! argument in another module linked by an as-yet-undisclosed contract". It
//! "can only be applied to goal elements" and "is mutually exclusive with
//! the 'to be developed' annotation", so the one declaration slot,
//! `needsSupport`, carries both, and the tag
//! `assuranceForge.gsn.supportedByContract` = `true` says it is this one
//! (MX18 a). Each change is one `sacm::edit::batch`.
//!
//! "This decorator cannot be used within a contract module" (Table 1:4-1;
//! contracts plan CA7): a contract module is an `ArgumentPackageBinding`,
//! drawn since the contracts plan's K1 (R30), where a file's mark is
//! reported (AF-GSN-022). A goal of its own is a file's only (CA4): the
//! mark is not set on one (AF-EDIT-082, the contracts plan's K2), and is
//! cleared.

use sacm::edit::{
    self, BatchError, CreateTaggedValue, DeleteElement, SetAssertionDeclaration, SetContent,
};
use sacm::model::{
    AssertionDeclaration, Document, ElementId, ElementKind as SacmKind, LangString,
    MultiLangString, SacmElement,
};

use super::named::{unfreed, unnamed};
use super::{AddError, Refusal, TextSet};
use crate::view::{
    EdgeKind, NodeKind, SUPPORTED_BY_CONTRACT_KEY, SUPPORTED_BY_CONTRACT_VALUE, View,
};

/// W70: why the to-be-supported-by-contract mark of the node `id` cannot be
/// set to `contract`, or `Ok` with whether that would change anything.
///
/// # Errors
///
/// [`Refusal::NotANode`]; [`Refusal::AwayRepeats`] for an away goal, whose
/// mark is the cited goal's (W62, MX4); [`Refusal::NotAContractGoal`] for
/// anything but a Goal whose declaration is `asserted` or `needsSupport`,
/// and for a counter goal; [`Refusal::ContractGoalSupported`] when a
/// supported Goal would be marked (GSN v3 §1:4.3.2); and
/// [`Refusal::NamedByMetadata`] when XMI metadata names a tag the change
/// deletes (#799), or a value of the first tag that setting it to `true`
/// drops (#802). Clearing is otherwise always allowed on a Goal, so a
/// mark the file left on a supported Goal (AF-GSN-020) is cleared.
pub fn supported_by_contract_change(
    document: &Document,
    view: &View,
    id: &str,
    contract: bool,
) -> Result<bool, Refusal> {
    let node = view
        .nodes
        .iter()
        .find(|node| node.id == id)
        .ok_or(Refusal::NotANode)?;
    let element = document.get(id).ok_or(Refusal::NotANode)?;
    // An away goal shows the cited goal's mark (R19, R29): it is set there
    // (W62, MX4).
    if node.kind == NodeKind::Goal && node.away.is_some() {
        return Err(Refusal::AwayRepeats);
    }
    // CA7 (W74): the decorator "cannot be used within a contract module"
    // (Table 1:4-1). A mark a file left there (AF-GSN-022) is still
    // cleared.
    if contract && node.contract.is_some() && !node.supported_by_contract {
        return Err(Refusal::DecoratorInContract);
    }
    // The declaration is the one slot: it says `needsSupport`, or it says
    // what else the Claim is.
    let free = element.kind() == SacmKind::Claim
        && matches!(
            element.assertion_declaration(),
            None | Some(AssertionDeclaration::Asserted | AssertionDeclaration::NeedsSupport)
        );
    // DF8: the declaration of a defeated Goal says `defeated` until the
    // defeat is cleared.
    if node.kind == NodeKind::Goal && node.defeated {
        return Err(Refusal::Defeated);
    }
    if node.kind != NodeKind::Goal || !free {
        return Err(Refusal::NotAContractGoal);
    }
    if node.supported_by_contract == contract {
        return Ok(false);
    }
    if contract {
        // A counter goal challenges (§1:6): no away goal repeats one (MX7),
        // so no contract module could take up its support.
        let challenges = view
            .edges
            .iter()
            .any(|edge| edge.kind == EdgeKind::Challenge && edge.from == id);
        if challenges {
            return Err(Refusal::NotAContractGoal);
        }
        // §1:4.3.2: "the goal requiring support, which is addressed via a
        // contract, must not be decomposed in its host module".
        let supported = view
            .edges
            .iter()
            .any(|edge| edge.kind == EdgeKind::SupportedBy && edge.from == id);
        if supported {
            return Err(Refusal::ContractGoalSupported);
        }
    }
    // #799: a tag the change deletes (every one when clearing, all but the
    // first when setting) is not deleted while XMI metadata names it.
    let tags = contract_tags(element);
    let deleted = if contract {
        tags.get(1..)
    } else {
        tags.get(..)
    };
    unnamed(document, deleted.unwrap_or_default())?;
    // #802: setting the first tag to the one value `true` drops its other
    // values, which are not dropped while XMI metadata names one.
    if let Some(first) = tags.first().filter(|_| contract) {
        unfreed(document, [&marked(first)])?;
    }
    Ok(true)
}

/// The set of the to-be-supported-by-contract tag `tag` to `true`, its one
/// value.
fn marked(tag: &ElementId) -> edit::Operation {
    SetContent::new(
        tag.clone(),
        MultiLangString::from(SUPPORTED_BY_CONTRACT_VALUE),
    )
    .into()
}

/// W70: marks the Goal `id` to be supported by contract, or clears the
/// mark. Marking declares it `needsSupport`, as W26 marks it undeveloped,
/// and sets its tag to `true`, the first tag with the key changed and any
/// other removed, or one made; an undeveloped Goal so becomes one to be
/// supported by contract, the two being exclusive. Clearing removes the
/// tags and declares it `asserted`.
///
/// # Errors
///
/// What [`supported_by_contract_change`] refuses, as [`AddError::Refused`].
pub fn set_supported_by_contract(
    document: &mut Document,
    view: &View,
    id: &str,
    contract: bool,
) -> Result<TextSet, AddError> {
    if !supported_by_contract_change(document, view, id, contract).map_err(AddError::Refused)? {
        return Ok(TextSet::Unchanged);
    }
    let element = document
        .get(id)
        .ok_or(AddError::Refused(Refusal::NotANode))?;
    let claim = element.id().clone();
    let declared = element.assertion_declaration();
    let tags = contract_tags(element);
    let mutation = edit::batch(document, |tx| -> Result<(), BatchError> {
        if contract {
            if declared != Some(AssertionDeclaration::NeedsSupport) {
                tx.apply(SetAssertionDeclaration::new(
                    claim.clone(),
                    AssertionDeclaration::NeedsSupport,
                ))?;
            }
            match tags.split_first() {
                Some((first, rest)) => {
                    tx.apply(marked(first))?;
                    for tag in rest {
                        tx.apply(DeleteElement::new(tag.clone()))?;
                    }
                }
                None => {
                    tx.apply(CreateTaggedValue::new(
                        claim.clone(),
                        LangString::new(SUPPORTED_BY_CONTRACT_KEY),
                        LangString::new(SUPPORTED_BY_CONTRACT_VALUE),
                    ))?;
                }
            }
        } else {
            for tag in &tags {
                tx.apply(DeleteElement::new(tag.clone()))?;
            }
            tx.apply(SetAssertionDeclaration::new(
                claim.clone(),
                AssertionDeclaration::Asserted,
            ))?;
        }
        Ok(())
    })
    .map_err(AddError::Edit)?;
    Ok(TextSet::Changed(mutation))
}

/// The ids of the element's to-be-supported-by-contract tags (R29), in
/// document order.
pub(super) fn contract_tags(element: SacmElement<'_>) -> Vec<ElementId> {
    tags_with(element, SUPPORTED_BY_CONTRACT_KEY)
}

/// The ids of the element's tags keyed `key`, in document order.
pub(super) fn tags_with(element: SacmElement<'_>, key: &str) -> Vec<ElementId> {
    element
        .tagged_values()
        .filter(|tag| {
            tag.key()
                .and_then(|key| key.values().first())
                .and_then(|value| value.content())
                == Some(key)
        })
        .map(|tag| tag.id().clone())
        .collect()
}
