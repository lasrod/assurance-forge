//! Adding a term of the glossary as context of a Goal or a Strategy (W44,
//! L7): an `ArtifactReference` naming the term, joined to the node as W5
//! joins a Context. Its own name and description stay empty, so the view
//! draws it with the term's (T4).

use sacm::edit::{self, AddReference, BatchError, CreateAssertedContext};
use sacm::model::{Document, LangString, ReferenceEnd};

use super::{AddError, Added, ElementKind, Identifiers, Refusal, Target, new_node, plan};
use crate::view::{EdgeKind, Node, View};

/// Why no term can be added as context of the node `node`, as an add of a
/// Context is refused there (AF-EDIT-001, AF-EDIT-002, AF-EDIT-005); `None`
/// when one can.
pub fn term_context_refusal(document: &Document, view: &View, node: &str) -> Option<Refusal> {
    plan(
        document,
        view,
        Target::Node(node),
        ElementKind::Context,
        None,
    )
    .err()
}

/// The term contexts (T4) of the node `node`: the Contexts it is drawn in
/// the context of that name a term, in the order of its lines.
pub fn term_contexts<'v>(view: &'v View, node: &str) -> Vec<&'v Node> {
    view.edges
        .iter()
        .filter(|edge| edge.kind == EdgeKind::InContextOf && edge.from == node)
        .filter_map(|edge| {
            view.nodes
                .iter()
                .find(|context| context.id == edge.to && context.term.is_some())
        })
        .collect()
}

/// Adds the term `term` as context of the node `node` (W44), as one batch:
/// a new `ArtifactReference` with no name or description of its own and the
/// next `C` identifier, in the node's package (W9, W10, W12); its
/// `referencedArtifactElement`, the term; and an `AssertedContext` from it to
/// the node. The new context is the element answered. The term is not
/// changed, and no text of it is copied.
///
/// # Errors
///
/// [`AddError::Refused`] as an add of a Context is refused there
/// (AF-EDIT-001, AF-EDIT-002, AF-EDIT-005); with AF-EDIT-046 when `term` is
/// no `Term` or `Expression` of the document with a `value`; with AF-EDIT-103
/// when it is a term of a pattern package of the case (TP5, TP14); with
/// AF-EDIT-047 when a term
/// context of that term is already joined to the node. [`AddError::Edit`]
/// when libSACM refuses an operation. The document is then unchanged.
pub fn add_term_context(
    document: &mut Document,
    view: &View,
    node: &str,
    term: &str,
) -> Result<Added, AddError> {
    let plan = plan(
        document,
        view,
        Target::Node(node),
        ElementKind::Context,
        None,
    )
    .map_err(AddError::Refused)?;
    // A term as T4 reads one: a `Term` or an `Expression` with a `value`,
    // so that what is added is drawn as a term context, and a second add of
    // it is seen.
    let is_term = document
        .get(term)
        .and_then(|element| af_terms::term(document, element, ""))
        .is_some();
    if !is_term {
        return Err(AddError::Refused(Refusal::NotATerm));
    }
    // TP5, TP14: a pattern package's terms are its own, and the case does
    // not cite them.
    if af_terms::scope::pattern_package_id(document, term).is_some() {
        return Err(AddError::Refused(Refusal::InPatternPackage));
    }
    let already = term_contexts(view, node)
        .iter()
        .any(|context| context.term.as_ref().is_some_and(|of| of.term == term));
    if already {
        return Err(AddError::Refused(Refusal::AlreadyTermContext));
    }
    let mut numbers = Identifiers::of(document, view);
    let mut made = None;
    let mutation = edit::batch(document, |tx| -> Result<(), BatchError> {
        let package = plan.package.clone();
        let context = new_node(
            tx,
            &package,
            ElementKind::Context,
            numbers.next(ElementKind::Context),
        )?;
        tx.apply(AddReference::new(
            context.clone(),
            ReferenceEnd::ReferencedArtifactElement,
            term,
        ))?;
        tx.apply(CreateAssertedContext::new(
            package,
            LangString::default(),
            [context.clone()],
            node,
        ))?;
        made = Some(context.as_str().to_owned());
        Ok(())
    })
    .map_err(AddError::Edit)?;
    Ok(Added {
        element: made.unwrap_or_default(),
        mutation,
    })
}
