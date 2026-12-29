//! How much a document would have drawn, counted before anything is made of
//! it (FL2 of `docs/security/threat-model.md`): a view and its layout hold an
//! entry for each line and each assurance claim point, with the ids it names,
//! and a text again at each element that cites it and under each parent that
//! shares it. A file of a few
//! megabytes can ask for gigabytes of either.

use sacm::model::{Document, LangString, SacmElement};
use std::collections::{HashMap, HashSet};

use crate::view::{Linked, cited_through};

/// The most lines and assurance claim points a file is opened with, and a
/// pattern may bring a case to. Goals with a name and a statement, one line
/// each, are over the size a file may have before they have as many.
pub const LINES_MAX: usize = 200_000;

/// The most text, in bytes, that a view may hold again: ids at the lines that
/// name them, cited texts at the elements that cite them, and texts of shared
/// elements under each of their parents. Twice the size a file may have.
pub const REPEATED_MAX: usize = 64 * 1024 * 1024;

/// How many times [`LINES_MAX`] and [`REPEATED_MAX`] the instances of a
/// pattern may come to by the count made before they are, which takes every
/// line of the pattern for one in each instance. What they come to is
/// counted once they are made.
const BEFORE_BUILDING: usize = 5;

/// The names in `ids`, each once.
fn distinct<'d>(ids: impl Iterator<Item = &'d str>) -> HashSet<&'d str> {
    ids.collect()
}

/// The lines and assurance claim points of `document`: for each relationship,
/// one for each element it names as a source, and one for each it names as a
/// meta-claim, named twice or not, drawn or not.
pub fn lines(document: &Document) -> usize {
    document
        .elements()
        .map(|element| {
            // Most name one: no set is made for it.
            let sources = match element.sources() {
                [] => 0,
                [_] => 1,
                sources => distinct(sources.iter().map(|id| id.as_str())).len(),
            };
            let points = match element.meta_claims() {
                [] => 0,
                [_] => 1,
                claims => distinct(claims.iter().map(|id| id.as_str())).len(),
            };
            sources + points
        })
        .sum()
}

/// The text of `element` drawn again where it is cited or shared: its name
/// and its descriptions, in every language.
fn text_of(element: SacmElement<'_>) -> usize {
    let long = |value: &LangString| value.content().map_or(0, str::len);
    let name = element.name().map_or(0, long);
    let said: usize = element
        .descriptions()
        .filter_map(|description| description.content())
        .flat_map(|content| content.values())
        .map(long)
        .sum();
    name + said
}

/// The text, in bytes, that the view of `document`, read through to the files
/// `linked`, would hold again ([`REPEATED_MAX`]).
pub fn repeated(document: &Document, linked: &Linked<'_>) -> usize {
    // A solution or a context is drawn under each parent, and any element is
    // listed under each in the outline.
    let mut parents: HashMap<&str, usize> = HashMap::new();
    for element in document.elements() {
        for source in distinct(element.sources().iter().map(|id| id.as_str())) {
            *parents.entry(source).or_default() += 1;
        }
    }
    let shared = parents
        .into_iter()
        .filter(|(_, parents)| *parents > 1)
        .filter_map(|(id, parents)| Some(text_of(document.get(id)?).saturating_mul(parents - 1)))
        .fold(0, usize::saturating_add);
    document
        .elements()
        .map(|element| {
            let own = element.id().as_str().len();
            let target = element.target().map_or(0, |id| id.as_str().len());
            let sources: usize = distinct(element.sources().iter().map(|id| id.as_str()))
                .iter()
                .map(|id| id.len() + target + own)
                .sum();
            let points: usize = distinct(element.meta_claims().iter().map(|id| id.as_str()))
                .iter()
                .map(|id| id.len() + own)
                .sum();
            let cited = if element.is_citation() {
                cited_through(document, linked, element).map_or(0, |through| text_of(through.cited))
            } else {
                0
            };
            sources + points + cited
        })
        .fold(shared, usize::saturating_add)
}

/// Whether `document`, on its own, is over [`LINES_MAX`] or [`REPEATED_MAX`].
pub fn too_many(document: &Document) -> bool {
    lines(document) > LINES_MAX || repeated(document, &Linked::default()) > REPEATED_MAX
}

/// Whether `rows` instances of `pattern` are too many to make, to count what
/// they come to after.
pub(crate) fn too_many_instances(pattern: &Document, rows: usize) -> bool {
    let text: usize = pattern.elements().map(text_of).sum();
    lines(pattern).saturating_mul(rows) > BEFORE_BUILDING * LINES_MAX
        || text.saturating_mul(rows) > BEFORE_BUILDING * REPEATED_MAX
}
