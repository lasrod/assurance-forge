//! A pattern copied into a case is a scope of its own (pattern templates
//! plan, TP5, TP13, TP14; R35 of `docs/standards/sacm-gsn-mapping.md`).
//!
//! A pattern file is one whose every element at the top is an abstract
//! `AssuranceCasePackage` (TP2, R24). Used in a case (T4), the pattern is
//! copied into it as a sub-package of the case's root package, still
//! abstract: a **pattern package**. Its argument, its terms and its
//! identifiers are its own: the case's checks, numbering and term matching
//! count none of them, and each pattern package is checked on its own.
//!
//! In a pattern file nothing is a pattern package: the whole file is the
//! pattern.

use sacm::model::{Document, ElementKind as SacmKind, SacmElement};

/// Whether `document` is a pattern file (TP2, R24): it has an element at
/// its top, and every element there is an abstract `AssuranceCasePackage`.
/// A file with a case package beside a pattern package is a case.
pub fn is_pattern_file(document: &Document) -> bool {
    let mut roots = document.roots().peekable();
    roots.peek().is_some() && roots.all(is_abstract_case_package)
}

/// An abstract `AssuranceCasePackage`: a pattern's root (TP2), and in a
/// case, below the top, a pattern package (TP14).
pub fn is_abstract_case_package(element: SacmElement<'_>) -> bool {
    element.kind() == SacmKind::AssuranceCasePackage && element.is_abstract()
}

/// The pattern package of a case that holds `element`, or is it: the
/// outermost abstract `AssuranceCasePackage` among it and its containers
/// that is not at the top (TP14). `None` in a pattern file, and for an
/// element of the case's own.
pub fn pattern_package_of<'d>(
    document: &'d Document,
    element: SacmElement<'d>,
) -> Option<SacmElement<'d>> {
    if is_pattern_file(document) {
        return None;
    }
    let mut found = None;
    let mut at = Some(element);
    while let Some(here) = at {
        let parent = here.parent();
        if parent.is_some() && is_abstract_case_package(here) {
            found = Some(here);
        }
        at = parent;
    }
    found
}

/// The SACM id of the pattern package that holds the element `id`, or is
/// it ([`pattern_package_of`]); `None` for an element of the case's own or
/// one the document lacks.
pub fn pattern_package_id(document: &Document, id: &str) -> Option<String> {
    let element = document.get(id)?;
    pattern_package_of(document, element).map(|package| package.id().as_str().to_owned())
}

/// The pattern packages of a case, in document order, each once: the
/// outermost abstract `AssuranceCasePackage`s that are not at the top.
/// Empty for a pattern file.
pub fn pattern_packages(document: &Document) -> Vec<SacmElement<'_>> {
    if is_pattern_file(document) {
        return Vec::new();
    }
    document
        .elements()
        .filter(|element| {
            is_abstract_case_package(*element)
                && element.parent().is_some()
                && pattern_package_of(document, *element)
                    .is_some_and(|outermost| outermost.id() == element.id())
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use sacm::edit::{
        self, CreateArgumentPackage, CreateAssuranceCasePackage, CreateClaim, SetFlag,
    };
    use sacm::model::{Flag, LangString};

    fn case_with_pattern() -> Document {
        let name = LangString::new;
        let mut document = Document::new();
        edit::apply(
            &mut document,
            CreateAssuranceCasePackage::root(name("Case")).with_id("case"),
        )
        .unwrap();
        edit::apply(
            &mut document,
            CreateArgumentPackage::new("case", name("A")).with_id("a"),
        )
        .unwrap();
        edit::apply(
            &mut document,
            CreateClaim::new("a", name("G1")).with_id("g1"),
        )
        .unwrap();
        edit::apply(
            &mut document,
            CreateAssuranceCasePackage::new("case", name("P")).with_id("p"),
        )
        .unwrap();
        edit::apply(&mut document, SetFlag::new("p", Flag::IsAbstract, true)).unwrap();
        edit::apply(
            &mut document,
            CreateArgumentPackage::new("p", name("PA")).with_id("pa"),
        )
        .unwrap();
        edit::apply(
            &mut document,
            CreateClaim::new("pa", name("G1")).with_id("pg1"),
        )
        .unwrap();
        document
    }

    #[test]
    fn an_abstract_package_below_the_top_of_a_case_holds_its_own() {
        let document = case_with_pattern();
        assert!(!is_pattern_file(&document));
        assert_eq!(pattern_package_id(&document, "pg1").as_deref(), Some("p"));
        assert_eq!(pattern_package_id(&document, "p").as_deref(), Some("p"));
        assert_eq!(pattern_package_id(&document, "g1"), None);
        assert_eq!(pattern_package_id(&document, "case"), None);
        let ids: Vec<&str> = pattern_packages(&document)
            .iter()
            .map(|p| p.id().as_str())
            .collect();
        assert_eq!(ids, ["p"]);
    }

    #[test]
    fn a_pattern_file_has_no_pattern_package() {
        let name = LangString::new;
        let mut document = Document::new();
        edit::apply(
            &mut document,
            CreateAssuranceCasePackage::root(name("P")).with_id("p"),
        )
        .unwrap();
        edit::apply(&mut document, SetFlag::new("p", Flag::IsAbstract, true)).unwrap();
        edit::apply(
            &mut document,
            CreateAssuranceCasePackage::new("p", name("Q")).with_id("q"),
        )
        .unwrap();
        edit::apply(&mut document, SetFlag::new("q", Flag::IsAbstract, true)).unwrap();
        assert!(is_pattern_file(&document));
        assert_eq!(pattern_package_id(&document, "q"), None);
        assert!(pattern_packages(&document).is_empty());
    }
}
