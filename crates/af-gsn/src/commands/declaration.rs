//! A line's declaration: what a relationship says beyond support, named
//! where a change of its premises is refused for it, and cleared from the
//! line's properties (W89 in `docs/standards/sacm-gsn-mapping.md`; #940).
//!
//! E6 draws a relationship declared `needsSupport`, `assumed`, `axiomatic`
//! or `asCited` as its kind, with AF-VIEW-008: GSN has no notation for it,
//! and none is added (decided 9 December 2026). W18 and W25 refuse a
//! change that would carry such a declaration, or a relationship's being
//! abstract, cited or described, to other premises unseen (AF-EDIT-015).
//! [`watched`] answers which relationship refused it, so the refusal can
//! name it; [`declaration_change`] and [`clear_declaration`] set the
//! declaration back to `asserted`, one `sacm::edit::batch`, one undo step.

use std::cell::RefCell;

use sacm::edit::{self, BatchError, SetAssertionDeclaration};
use sacm::model::{
    AbstractClass, AssertionDeclaration, Document, ElementId, ElementKind as SacmKind, SacmElement,
};

use super::{AddError, Refusal, TextSet};
use crate::view::{PLACEHOLDER_KEY, PLACEHOLDER_VALUE, View, tagged_value};

/// What a relationship says beyond its sources' support of its target,
/// which a change of its sources would change (#929, #937, #940).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Holding {
    /// Declared `assumed`.
    Assumed,
    /// Declared `axiomatic`.
    Axiomatic,
    /// Declared `needsSupport`.
    NeedsSupport,
    /// Declared `asCited`.
    AsCited,
    /// `isAbstract`: part of a pattern.
    Abstract,
    /// `isCitation`: it cites a relationship elsewhere.
    Cited,
    /// It holds a description, written for the target it has (W25).
    Described,
    /// It has a `reasoning` no line of it goes to (E5, E8), which would go
    /// unseen with it (W19): [`HeldLine::hidden`].
    Reasoning,
}

impl Holding {
    /// The word the frontend and an agent are given: the SACM literal of a
    /// declaration, or `abstract`, `cited`, `described` or `reasoning`.
    pub fn as_str(self) -> &'static str {
        match self {
            Holding::Assumed => "assumed",
            Holding::Axiomatic => "axiomatic",
            Holding::NeedsSupport => "needsSupport",
            Holding::AsCited => "asCited",
            Holding::Abstract => "abstract",
            Holding::Cited => "cited",
            Holding::Described => "described",
            Holding::Reasoning => "reasoning",
        }
    }

    /// What `element` declares beyond support, as [`super::plain`] reads
    /// it: its being cited, then abstract, then its declaration, so that a
    /// declaration is named only when clearing it would leave the line
    /// plain. `None` for one declared `asserted` (or not declared), or
    /// `defeated`, which DF8 refuses with its own code.
    pub fn of(element: SacmElement<'_>) -> Option<Holding> {
        if element.is_citation() {
            return Some(Holding::Cited);
        }
        if element.is_abstract() {
            return Some(Holding::Abstract);
        }
        match element.assertion_declaration() {
            Some(AssertionDeclaration::Assumed) => Some(Holding::Assumed),
            Some(AssertionDeclaration::Axiomatic) => Some(Holding::Axiomatic),
            Some(AssertionDeclaration::NeedsSupport) => Some(Holding::NeedsSupport),
            Some(AssertionDeclaration::AsCited) => Some(Holding::AsCited),
            _ => None,
        }
    }
}

/// A relationship a change was refused for, and what it holds (#940).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HeldLine {
    /// The relationship's SACM id.
    pub relationship: ElementId,
    pub holding: Holding,
    /// With [`Holding::Reasoning`], the element it names as its reasoning.
    pub hidden: Option<ElementId>,
}

thread_local! {
    /// The relationship the last check of W19 or W25 refused, while [`watched`]
    /// runs. The checks answer a `Refusal`, which is a code and carries no
    /// id; this is how the refusal is told which line it is for, without
    /// every command answering more than its code.
    static NOTED: RefCell<Option<HeldLine>> = const { RefCell::new(None) };
}

/// Notes `element` as what a check of W25 refused: for what it declares
/// beyond support ([`Holding::of`]), or with `described`, for a check that
/// refuses a relationship holding anything, for its description only. Such
/// a check does not refuse for a declaration, which goes with the line, so
/// it names none; nor anything when what it holds is no description.
pub(crate) fn note(element: SacmElement<'_>, described: bool) {
    let holding = if described {
        element
            .descriptions()
            .next()
            .is_some()
            .then_some(Holding::Described)
    } else {
        Holding::of(element)
    };
    if let Some(holding) = holding {
        note_line(HeldLine {
            relationship: element.id().clone(),
            holding,
            hidden: None,
        });
    }
}

/// Notes `element` as what a check of W19 refused for its reasoning, which
/// no line of it goes to.
pub(crate) fn note_reasoning(element: SacmElement<'_>, reasoning: &ElementId) {
    note_line(HeldLine {
        relationship: element.id().clone(),
        holding: Holding::Reasoning,
        hidden: Some(reasoning.clone()),
    });
}

/// Notes `held`, for the refusal about to be answered.
pub(crate) fn note_line(held: HeldLine) {
    NOTED.with(|noted| *noted.borrow_mut() = Some(held));
}

/// Runs `run`, answering with it the relationship the last check of W19 or
/// W25 it made refused for what the relationship holds, if any (#940). The
/// caller names it only when what `run` answers is that refusal
/// (`AF-EDIT-015`): a check whose refusal was passed over leaves one too.
/// What an outer call noted is kept for it.
pub fn watched<T>(run: impl FnOnce() -> T) -> (T, Option<HeldLine>) {
    let outer = NOTED.with(|noted| noted.borrow_mut().take());
    let answer = run();
    let held = NOTED.with(|noted| std::mem::replace(&mut *noted.borrow_mut(), outer));
    (answer, held)
}

/// [`watched`] for a check that answers a [`Refusal`]: the relationship,
/// only when it refused with [`Refusal::Entangled`].
pub fn held_by<T>(
    run: impl FnOnce() -> Result<T, Refusal>,
) -> (Result<T, Refusal>, Option<HeldLine>) {
    let (answer, held) = watched(run);
    let held = held.filter(|_| matches!(answer, Err(Refusal::Entangled)));
    (answer, held)
}

/// The declaration a relationship says it has, as its line's properties
/// show it: its own, and for one declared `defeated`, the one DF1's tag
/// records the defeat replaced (E5a). `None` for what is no relationship.
pub fn line_declaration(
    document: &Document,
    relationship: &str,
) -> Option<(AssertionDeclaration, Option<AssertionDeclaration>)> {
    let element = document.get(relationship)?;
    if !element.kind().is_a(AbstractClass::AssertedRelationship) {
        return None;
    }
    let declared = element
        .assertion_declaration()
        .unwrap_or(AssertionDeclaration::Asserted);
    let replaced = (declared == AssertionDeclaration::Defeated)
        .then(|| crate::view::replaced_relationship_declaration(element))
        .flatten();
    Some((declared, replaced))
}

/// W89: whether the declaration of `relationship`, a relationship the view
/// draws a line for, may be set back to `asserted`, and whether that would
/// change anything.
///
/// # Errors
///
/// [`Refusal::NotANode`] for what the view draws no line for, or what is no
/// relationship; [`Refusal::Defeated`] for one declared `defeated`, whose
/// declaration DF8 leaves alone until the defeat is cleared;
/// [`Refusal::DeclarationCited`] for one declared `asCited`, or a citation,
/// whose declaration is the cited relationship's; [`Refusal::Entangled`]
/// when clearing it would hide a source the view draws, a held place (R16)
/// an asserted inference would no longer draw.
pub fn declaration_change(
    document: &Document,
    view: &View,
    relationship: &str,
) -> Result<bool, Refusal> {
    if !view
        .edges
        .iter()
        .any(|edge| edge.relationship == relationship)
    {
        return Err(Refusal::NotANode);
    }
    let element = document.get(relationship).ok_or(Refusal::NotANode)?;
    if !element.kind().is_a(AbstractClass::AssertedRelationship) {
        return Err(Refusal::NotANode);
    }
    match element.assertion_declaration() {
        None | Some(AssertionDeclaration::Asserted) => Ok(false),
        Some(AssertionDeclaration::Defeated) => Err(Refusal::Defeated),
        Some(AssertionDeclaration::AsCited) => Err(Refusal::DeclarationCited),
        Some(_) if element.is_citation() => Err(Refusal::DeclarationCited),
        Some(_) => {
            // R16 draws a held place only under an asserted inference: a
            // Claim tagged as one, its one source, is drawn while the
            // inference is declared otherwise, and would be hidden.
            let holds_place = element.kind() == SacmKind::AssertedInference
                && element.sources().len() == 1
                && element.sources().iter().any(|source| {
                    document.get(source.as_str()).is_some_and(|source| {
                        source.kind() == SacmKind::Claim
                            && tagged_value(source, PLACEHOLDER_KEY) == Some(PLACEHOLDER_VALUE)
                    })
                });
            if holds_place {
                return Err(Refusal::Entangled);
            }
            Ok(true)
        }
    }
}

/// W89: sets the declaration of `relationship` back to `asserted`
/// (`SetAssertionDeclaration`), one batch.
///
/// # Errors
///
/// What [`declaration_change`] refuses, as [`AddError::Refused`]; the
/// document is then unchanged.
pub fn clear_declaration(
    document: &mut Document,
    view: &View,
    relationship: &str,
) -> Result<TextSet, AddError> {
    if !declaration_change(document, view, relationship).map_err(AddError::Refused)? {
        return Ok(TextSet::Unchanged);
    }
    let id = ElementId::from(relationship);
    let mutation = edit::batch(document, |tx| -> Result<(), BatchError> {
        tx.apply(SetAssertionDeclaration::new(
            id.clone(),
            AssertionDeclaration::Asserted,
        ))?;
        Ok(())
    })
    .map_err(AddError::Edit)?;
    Ok(TextSet::Changed(mutation))
}
