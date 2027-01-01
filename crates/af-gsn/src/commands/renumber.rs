//! Renumbering nodes that share one identifier (W38 in
//! `docs/standards/sacm-gsn-mapping.md`; F5 of
//! `docs/roadmap/milestone-2-repair.md`).
//!
//! [`renumbering`] answers the identifiers a repair of AF-GSN-009 would give,
//! which the problem shows; [`renumber`] gives them, as one
//! `sacm::edit::batch`: the first node keeps the identifier, and each other
//! is given the next of its own prefix, by W15. Both work from one plan, so
//! what the problem offers is what the edit makes, refusals included.

use std::cell::RefCell;
use std::collections::HashMap;

use sacm::edit::{self, BatchError, BatchMutation};
use sacm::model::Document;

use super::{
    AddError, Free, GSN_IDENTIFIER_KEY, Identifiers, Nodes, Refusal, Series,
    identifier_operation_with,
};
use crate::ElementKind;
use crate::view::{Node, NodeKind, View};

/// What a renumbering made.
#[derive(Clone, Debug)]
pub struct Renumbered {
    /// What libSACM changed.
    pub mutation: BatchMutation,
}

/// The identifiers renumbering `nodes` would give, where `nodes` are the
/// nodes AF-GSN-009 reports and `view` is the view of `document` as it is:
/// each node but the first, with its new identifier.
///
/// # Errors
///
/// [`Refusal::NothingToRenumber`] unless `nodes` are, each once and in the
/// view's order, every node the view draws with one identifier, at least
/// two; and what W15 refuses for an identifier, such as
/// [`Refusal::TextIsExpression`].
pub fn renumbering(
    document: &Document,
    view: &View,
    nodes: &[String],
) -> Result<Vec<(String, String)>, Refusal> {
    Numbering::of(document, view).renumbering(nodes)
}

/// What renumbering reads of a view and its document, made once for every
/// identifier a problem list offers to renumber: each renumbering looks up
/// the nodes, the identifiers taken and whose each is, where each searched
/// the whole case, which made the list grow with the square of the case
/// when many identifiers are shared (H4 of
/// `docs/roadmap/responsiveness.md`).
pub(crate) struct Numbering<'v> {
    document: &'v Document,
    /// The view, for the searches the fixes replaced (`reference`).
    #[cfg(test)]
    view: &'v View,
    nodes: Nodes<'v>,
    /// The nodes a renumbering counts as sharing an identifier, of a GSN
    /// kind, not away and no module or contract reference, as AF-GSN-009
    /// counts them, by their module and identifier (MX22), in the view's
    /// order.
    sharing: HashMap<(Option<&'v str>, &'v str), Vec<&'v str>>,
    /// The identifiers taken, as W10 counts them.
    taken: Vec<String>,
    /// The highest number taken after each prefix that ends in no digit:
    /// what a search of `taken` for that prefix finds (`highest`).
    highest: HashMap<String, u64>,
    /// The numbers free, once a prefix has none above its highest: made once
    /// for every renumbering, as each gives the same lowest ones.
    free: RefCell<Option<Free>>,
    /// Each identifier taken in a module, with the SACM ids of whose it is:
    /// a drawn node's identifier, an element's SACM id or its tagged
    /// identifier, by the module that holds it (MX22).
    owners: HashMap<(Option<String>, String), Vec<String>>,
}

impl<'v> Numbering<'v> {
    pub(crate) fn of(document: &'v Document, view: &'v View) -> Self {
        let mut sharing: HashMap<(Option<&str>, &str), Vec<&str>> = HashMap::new();
        for node in &view.nodes {
            // A choice shows no identifier (Table 1:3-1), and AF-GSN-009
            // does not count it.
            if !matches!(node.kind, NodeKind::Neutral | NodeKind::Choice)
                && node.away.is_none()
                && node.reference.is_none()
            {
                sharing
                    .entry((node.module.as_deref(), node.identifier.as_str()))
                    .or_default()
                    .push(node.id.as_str());
            }
        }
        let mut owners: HashMap<(Option<String>, String), Vec<String>> = HashMap::new();
        // An away element shows the cited element's identifier, of the cited
        // module (MX4): it takes none here, as `identifier_taken` says.
        for node in view
            .nodes
            .iter()
            .filter(|node| node.reference.is_none() && node.away.is_none())
        {
            owners
                .entry((node.module.clone(), node.identifier.clone()))
                .or_default()
                .push(node.id.clone());
        }
        for element in document.elements() {
            let id = element.id().as_str();
            let module = crate::view::package_of(element).map(|held| held.id().as_str().to_owned());
            owners
                .entry((module.clone(), id.to_owned()))
                .or_default()
                .push(id.to_owned());
            if let Some(identifier) = crate::view::tagged_value(element, GSN_IDENTIFIER_KEY) {
                owners
                    .entry((module, identifier.to_owned()))
                    .or_default()
                    .push(id.to_owned());
            }
        }
        let taken = Identifiers::of(document, view).taken;
        let mut highest: HashMap<String, u64> = HashMap::new();
        for identifier in &taken {
            let stem = identifier.trim_end_matches(|character: char| character.is_ascii_digit());
            let digits = &identifier[stem.len()..];
            if let (false, Ok(number)) = (digits.is_empty(), digits.parse::<u64>()) {
                let kept = highest.entry(stem.to_owned()).or_insert(number);
                *kept = (*kept).max(number);
            }
        }
        Self {
            document,
            #[cfg(test)]
            view,
            nodes: Nodes::of(view),
            sharing,
            taken,
            highest,
            free: RefCell::new(None),
            owners,
        }
    }

    /// [`renumbering`] of `nodes`.
    pub(crate) fn renumbering(&self, nodes: &[String]) -> Result<Vec<(String, String)>, Refusal> {
        plan(self, nodes).map(|given| {
            given
                .into_iter()
                .map(|(id, identifier, _)| (id, identifier))
                .collect()
        })
    }

    /// The nodes of a GSN kind, not away and no reference, of `module`,
    /// whose identifier is `identifier`, in the view's order.
    fn sharing(&self, module: Option<&str>, identifier: &str) -> Vec<&'v str> {
        #[cfg(test)]
        if super::reference::searching() {
            return self
                .view
                .nodes
                .iter()
                .filter(|node| {
                    !matches!(node.kind, NodeKind::Neutral | NodeKind::Choice)
                        && node.away.is_none()
                        && node.reference.is_none()
                        && node.identifier == identifier
                        && node.module.as_deref() == module
                })
                .map(|node| node.id.as_str())
                .collect();
        }
        self.sharing
            .get(&(module, identifier))
            .cloned()
            .unwrap_or_default()
    }

    /// Whether `text` is taken by something other than `id` in the module
    /// that holds `id`, as W15 counts it (`identifier_operation`).
    fn taken(&self, id: &str, text: &str) -> bool {
        #[cfg(test)]
        if super::reference::searching() {
            return super::identifier_taken(self.document, self.view, id, text);
        }
        let module = super::module_of(self.document, id);
        self.owners
            .get(&(module, text.to_owned()))
            .is_some_and(|owners| owners.iter().any(|owner| owner != id))
    }

    fn node(&self, id: &str) -> Option<&'v Node> {
        self.nodes.get(id)
    }
}

/// The identifiers one renumbering gives, after those [`Numbering`] found
/// taken: as `Identifiers::next_prefixed` gives them, each then taken too.
struct Given<'n> {
    numbering: &'n Numbering<'n>,
    series: HashMap<String, Series>,
}

impl Given<'_> {
    /// `prefix`, which ends in no digit, and the next number after it.
    fn next_prefixed(&mut self, prefix: &str) -> String {
        let numbering = self.numbering;
        self.series
            .entry(prefix.to_owned())
            .or_insert_with(|| {
                // After a prefix that ends in no digit, an identifier's
                // number is all the digits it ends in, so it is filed under
                // the rest of it.
                #[cfg(test)]
                if super::reference::searching() {
                    return Series::above(super::highest(&numbering.taken, prefix));
                }
                Series::above(numbering.highest.get(prefix).copied())
            })
            .next(prefix, |place| {
                let mut free = numbering.free.borrow_mut();
                free.get_or_insert_with(|| Free::of(&numbering.taken))
                    .number(prefix, place)
            })
    }
}

/// Gives each node but the first of `nodes` the identifier [`renumbering`]
/// says (W38).
///
/// # Errors
///
/// What [`renumbering`] refuses, as [`AddError::Refused`];
/// [`AddError::Edit`] when libSACM refused an operation. The document is
/// then unchanged.
pub fn renumber(
    document: &mut Document,
    view: &View,
    nodes: &[String],
) -> Result<Renumbered, AddError> {
    let given = plan(&Numbering::of(document, view), nodes).map_err(AddError::Refused)?;
    let mutation = edit::batch(document, |tx| -> Result<(), BatchError> {
        for (_, _, operation) in given {
            tx.apply(operation)?;
        }
        Ok(())
    })
    .map_err(AddError::Edit)?;
    Ok(Renumbered { mutation })
}

/// Each node but the first, its new identifier, and the W15 operation that
/// gives it.
fn plan(
    numbering: &Numbering<'_>,
    nodes: &[String],
) -> Result<Vec<(String, String, edit::Operation)>, Refusal> {
    let document = numbering.document;
    let first = nodes
        .first()
        .and_then(|id| numbering.node(id))
        .ok_or(Refusal::NothingToRenumber)?;
    // W74: nothing in a contract module, where the editor does not renumber.
    if nodes
        .iter()
        .filter_map(|id| numbering.node(id))
        .any(|node| node.contract.is_some())
    {
        return Err(Refusal::InContractModule);
    }
    // Exactly the nodes that share it in its module, as AF-GSN-009 names
    // them (MX22): a node given twice, one left out, or one of another
    // module, would keep the problem or renumber a node the standard allows
    // its identifier (GSN v3 §1:4.2.2).
    let sharing = numbering.sharing(first.module.as_deref(), &first.identifier);
    if sharing.len() < 2 || sharing != nodes.iter().map(String::as_str).collect::<Vec<_>>() {
        return Err(Refusal::NothingToRenumber);
    }
    let mut identifiers = Given {
        numbering,
        series: HashMap::new(),
    };
    let mut given = Vec::new();
    for id in &sharing[1..] {
        let node = numbering.node(id).ok_or(Refusal::NothingToRenumber)?;
        let identifier = identifiers.next_prefixed(&prefix(&node.identifier, node.kind));
        let element = document.get(*id).ok_or(Refusal::NothingToRenumber)?;
        // W15's own checks, so a refusal is known before it is offered.
        let operation =
            match identifier_operation_with(element, &identifier, |text| numbering.taken(id, text))
            {
                Ok(Some(operation)) => operation,
                Ok(None) => return Err(Refusal::NothingToRenumber),
                Err(AddError::Refused(refusal)) => return Err(refusal),
                Err(AddError::Edit(_)) => return Err(Refusal::Entangled),
            };
        given.push(((*id).to_owned(), identifier, operation));
    }
    Ok(given)
}

/// The prefix a node is renumbered under: its identifier, without the space
/// around it (as W15 sets one) and without the digits it ends in; or its
/// kind's (W10) when it ends in none or is only digits.
fn prefix(identifier: &str, kind: NodeKind) -> String {
    let identifier = identifier.trim();
    let stem = identifier.trim_end_matches(|character: char| character.is_ascii_digit());
    if !stem.is_empty() && stem.len() < identifier.len() {
        return stem.to_owned();
    }
    let kind = match kind {
        NodeKind::Strategy => ElementKind::Strategy,
        NodeKind::Solution => ElementKind::Solution,
        NodeKind::Context => ElementKind::Context,
        NodeKind::Assumption => ElementKind::Assumption,
        NodeKind::Justification => ElementKind::Justification,
        // A reference is never renumbered: its identifier is its module's
        // (R27, R28), which AF-GSN-009 does not count.
        NodeKind::Goal
        | NodeKind::Choice
        | NodeKind::Neutral
        | NodeKind::ModuleReference
        | NodeKind::ContractReference
        | NodeKind::Module
        | NodeKind::Contract => ElementKind::Goal,
    };
    kind.identifier_prefix().to_owned()
}

#[cfg(test)]
mod tests {
    use super::super::{generated, identifier_taken, reference};
    use super::{Given, Numbering};
    use crate::view::view;
    use std::collections::HashMap;

    #[test]
    fn identifiers_are_taken_and_numbered_as_before_the_index() {
        // H4: what renumbering finds taken, and the number it gives after
        // a prefix, looked up, are what the searches found.
        let mut cases = generated::samples();
        cases.push(("generated".to_owned(), generated::case(300), "en"));
        let mut checked = 0;
        for (name, document, language) in &cases {
            let shown = view(document, language);
            let numbering = Numbering::of(document, &shown);
            let mut texts: Vec<&str> = numbering.taken.iter().map(String::as_str).collect();
            texts.sort_unstable();
            texts.dedup();
            let mut ids: Vec<&str> = shown
                .nodes
                .iter()
                .step_by(25)
                .map(|node| node.id.as_str())
                .collect();
            for sharing in numbering.sharing.values().filter(|ids| ids.len() > 1) {
                ids.extend(sharing.iter().copied());
            }
            for id in &ids {
                for text in &texts {
                    let searched = identifier_taken(document, &shown, id, text);
                    assert_eq!(numbering.taken(id, text), searched, "{name}: {id} {text}");
                    checked += usize::from(searched);
                }
            }
            for prefix in numbering.highest.keys() {
                let given = |numbering: &Numbering<'_>| {
                    let mut given = Given {
                        numbering,
                        series: HashMap::new(),
                    };
                    [given.next_prefixed(prefix), given.next_prefixed(prefix)]
                };
                let searched = reference::with(|| given(&numbering));
                assert_eq!(given(&numbering), searched, "{name}: {prefix}");
            }
        }
        assert!(checked > 1000, "setup: {checked} identifiers taken");
    }

    /// With the largest number taken, each renumbering gives the lowest
    /// numbers free, as if it were made alone, and the numbers taken below
    /// them are passed once for all of them: a list of many identifiers
    /// shared in pairs passed them for each.
    #[test]
    fn many_renumberings_past_the_largest_number_pass_the_taken_ones_once() {
        let document = generated::case(300);
        let shown = view(&document, "en");
        let mut numbering = Numbering::of(&document, &shown);
        for number in 1..=300 {
            numbering.taken.push(format!("Q{number}"));
        }
        numbering.taken.retain(|identifier| identifier != "Q7");
        numbering.highest.insert("Q".to_owned(), u64::MAX);
        for _ in 0..200 {
            let mut given = Given {
                numbering: &numbering,
                series: HashMap::new(),
            };
            let three = [(); 3].map(|()| given.next_prefixed("Q"));
            assert_eq!(three, ["Q7", "Q301", "Q302"]);
        }
        let free = numbering.free.borrow();
        let looked = free.as_ref().map(|free| free.looked);
        assert_eq!(looked, Some(299), "each taken number once");
    }
}
