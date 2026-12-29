//! How many lines a document would have drawn, counted before anything is
//! made of them (FL2 of `docs/security/threat-model.md`).

use sacm::model::Document;
use std::collections::HashSet;

/// The most lines a file is opened with, and a pattern may bring a case to.
/// A case where each element has one line to what it supports is over the
/// size a file may have before it has as many; one of some megabytes where
/// each goal is under every one before it has millions, and laying those out
/// takes minutes and gigabytes.
pub const LINES_MAX: usize = 200_000;

/// The lines of `document`: for each relationship, one from each element it
/// names as a source, named twice or not, drawn or not.
pub fn lines(document: &Document) -> usize {
    document
        .elements()
        .map(|element| match element.sources() {
            [] => 0,
            [_] => 1,
            sources => sources
                .iter()
                .map(|source| source.as_str())
                .collect::<HashSet<_>>()
                .len(),
        })
        .sum()
}

/// Whether `document` has more lines than [`LINES_MAX`].
pub fn too_many(document: &Document) -> bool {
    lines(document) > LINES_MAX
}
