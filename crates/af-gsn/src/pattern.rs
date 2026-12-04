//! A pattern file (TP2, TP3 of `docs/roadmap/pattern-templates.md`; W64 and
//! R24 of `docs/standards/sacm-gsn-mapping.md`).
//!
//! A file is a pattern when every element at its top is an abstract
//! `AssuranceCasePackage`: SACM 2.3 §8.2 gives `isAbstract` "to indicate
//! whether an element is part of a pattern or template", on any element, and
//! §9.2 makes the `AssuranceCasePackage` the unit a file exchanges. Its
//! identifier and version are tagged values of that package (TP3): SACM has
//! no attribute for either.
//!
//! What a file is decides the editor (TP19): a pattern file is edited in the
//! pattern editor, where the uninstantiated mark, the balls and their labels
//! are set; a case only removes them (TP20, AF-EDIT-069).

use sacm::model::{Document, ElementKind as SacmKind, SacmElement};

/// The tagged value of a pattern's root package that holds its identifier
/// (TP3): what a catalogue knows it by (GSN v3 §1:3.4.1).
pub const PATTERN_IDENTIFIER_KEY: &str = "assuranceForge.pattern.identifier";

/// The tagged value of a pattern's root package that holds its version
/// (TP3): the author's text, compared as written.
pub const PATTERN_VERSION_KEY: &str = "assuranceForge.pattern.version";

/// Whether `document` is a pattern file (TP2, R24): it has an element at its
/// top, and every element there is an abstract `AssuranceCasePackage`. A
/// file with a case package beside a pattern package is a case.
pub fn is_pattern(document: &Document) -> bool {
    let mut roots = document.roots().peekable();
    roots.peek().is_some() && roots.all(is_pattern_package)
}

/// An abstract `AssuranceCasePackage`: what a pattern's root is (TP2).
fn is_pattern_package(element: SacmElement<'_>) -> bool {
    element.kind() == SacmKind::AssuranceCasePackage && element.is_abstract()
}

/// What a pattern file says of itself (TP3, TP4): read from its first root
/// package that carries each.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PatternFile {
    /// The name of its first root package (TP4: the pattern's name).
    pub name: Option<String>,
    /// Its identifier, `assuranceForge.pattern.identifier`, or `None`.
    pub identifier: Option<String>,
    /// Its version, `assuranceForge.pattern.version`, or `None`.
    pub version: Option<String>,
}

/// What the pattern file `document` says of itself, or `None` when it is a
/// case (TP2). A tag's text is its first value's, as every tag here is read
/// (T1); an empty one is none.
pub fn pattern(document: &Document) -> Option<PatternFile> {
    if !is_pattern(document) {
        return None;
    }
    let tag = |key: &str| {
        document.roots().find_map(|root| {
            crate::view::tagged_value(root, key)
                .map(str::trim)
                .filter(|text| !text.is_empty())
                .map(str::to_owned)
        })
    };
    Some(PatternFile {
        name: document
            .roots()
            .next()
            .and_then(|root| root.name())
            .and_then(|name| name.content())
            .map(str::trim)
            .filter(|name| !name.is_empty())
            .map(str::to_owned),
        identifier: tag(PATTERN_IDENTIFIER_KEY),
        version: tag(PATTERN_VERSION_KEY),
    })
}
