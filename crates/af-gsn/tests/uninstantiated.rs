//! Setting the uninstantiated mark, against the writing rule W54 and the
//! reading rule R13 of `docs/standards/sacm-gsn-mapping.md`.

use std::collections::BTreeSet;

use af_gsn::commands::{AddError, Refusal, TextSet, set_uninstantiated, uninstantiated_change};
use af_gsn::view::{Code, view};
use sacm::model::Document;
use sacm::xmi::{self, Mode, ReadOptions, WriteOptions};

fn read(bytes: &[u8]) -> Document {
    match xmi::read(bytes, &ReadOptions::default().with_mode(Mode::Strict)) {
        Ok(output) => output.document().clone(),
        Err(error) => panic!("setup: a strict read refused the file: {error:?}"),
    }
}

/// A pattern file (TP2): its root package abstract, so the pattern editor's
/// commands are offered (W65).
fn pattern(body: &str) -> Document {
    let text = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case" isAbstract="true">
  <name content="Case"/>
  <argumentPackage xmi:id="p"><name content="P"/>
    {body}
  </argumentPackage>
</sacm:AssuranceCasePackage>"#
    );
    read(text.as_bytes())
}

fn element(kind: &str, id: &str, attributes: &str, body: &str) -> String {
    format!(
        r#"<argumentElement xmi:type="sacm:{kind}" xmi:id="{id}"{attributes}><name content="{id}"/>{body}</argumentElement>"#
    )
}

/// An implementation constraint (SACM 2.3 §8.8) with `text`.
fn constraint(id: &str, text: &str) -> String {
    format!(
        r#"<implementationConstraint xmi:id="{id}"><content><value lang="en" content="{text}"/></content></implementationConstraint>"#
    )
}

/// `g` is supported through the Strategy `s` by `sub`, which `e` is evidence
/// for, in the context `c`; `todo` is undeveloped. `pattern` is abstract with
/// an implementation constraint; `form` is abstract and `instance` names it
/// as its abstract form. `cited` is a citation, drawn neutral.
fn argument() -> Document {
    pattern(
        &[
            element("Claim", "g", "", ""),
            element("Claim", "sub", "", ""),
            element(
                "Claim",
                "todo",
                r#" assertionDeclaration="needsSupport""#,
                "",
            ),
            element("ArgumentReasoning", "s", "", ""),
            element("ArtifactReference", "e", "", ""),
            element("ArtifactReference", "c", "", ""),
            element(
                "AssertedInference",
                "is",
                r#" source="sub" target="g" reasoning="s""#,
                "",
            ),
            element("AssertedEvidence", "ie", r#" source="e" target="sub""#, ""),
            element("AssertedContext", "ic", r#" source="c" target="g""#, ""),
            element(
                "Claim",
                "pattern",
                r#" isAbstract="true""#,
                &constraint("rule", "one per command (99)"),
            ),
            element("Claim", "form", r#" isAbstract="true""#, ""),
            element("Claim", "instance", r#" abstractForm="form""#, ""),
            element(
                "Claim",
                "cited",
                r#" isCitation="true" citedElement="g""#,
                "",
            ),
        ]
        .concat(),
    )
}

fn ids(document: &Document) -> BTreeSet<String> {
    document
        .elements()
        .map(|element| element.id().as_str().to_owned())
        .collect()
}

fn uninstantiated(document: &Document, id: &str) -> Option<bool> {
    view(document, "en")
        .nodes
        .iter()
        .find(|node| node.id == id)
        .map(|node| node.uninstantiated)
}

fn mark(document: &mut Document, id: &str, on: bool) -> Result<TextSet, AddError> {
    let shown = view(document, "en");
    set_uninstantiated(document, &shown, id, on)
}

fn refusal(result: Result<TextSet, AddError>) -> Option<Refusal> {
    match result {
        Err(AddError::Refused(refusal)) => Some(refusal),
        _ => None,
    }
}

fn written(document: &Document) -> Document {
    let bytes = xmi::write(document, &WriteOptions::default().with_mode(Mode::Strict))
        .unwrap_or_else(|error| panic!("{error:?}"));
    read(bytes.as_bytes())
}

#[test]
fn w54_every_gsn_element_is_marked_and_cleared() {
    let mut document = argument();
    let problems = sacm::validation::validate(&document).len();
    // Table 1:3-2: "any GSN element type": a Goal, a Strategy, a Solution
    // and a Context, and an undeveloped Goal, whose marks are overlaid.
    for id in ["g", "s", "e", "c", "todo"] {
        assert_eq!(uninstantiated(&document, id), Some(false), "{id}");
        assert!(
            matches!(mark(&mut document, id, true), Ok(TextSet::Changed(_))),
            "{id}"
        );
        assert_eq!(uninstantiated(&document, id), Some(true), "{id}");
        assert!(
            document
                .get(id)
                .is_some_and(|element| element.is_abstract()),
            "{id}: isAbstract"
        );
        // Set to what it is: nothing changes.
        assert!(
            matches!(mark(&mut document, id, true), Ok(TextSet::Unchanged)),
            "{id}"
        );
    }
    // Only the flag changed: the kinds, the undeveloped mark and the lines
    // are as they were, and no node sends a code for its mark.
    let shown = view(&document, "en");
    let todo = shown.nodes.iter().find(|node| node.id == "todo");
    assert!(todo.is_some_and(|node| node.undeveloped && node.uninstantiated));
    assert!(
        !shown
            .findings
            .iter()
            .any(|finding| finding.code == Code::UninstantiatedNotDrawn),
        "{:?}",
        shown.findings
    );
    assert_eq!(sacm::validation::validate(&document).len(), problems);
    // It reads back from the bytes as it was set.
    let back = written(&document);
    for id in ["g", "s", "e", "c", "todo"] {
        assert_eq!(uninstantiated(&back, id), Some(true), "{id}");
    }
    for id in ["g", "s", "e", "c", "todo"] {
        assert!(
            matches!(mark(&mut document, id, false), Ok(TextSet::Changed(_))),
            "{id}"
        );
        assert_eq!(uninstantiated(&document, id), Some(false), "{id}");
    }
    let back = written(&document);
    for id in ["g", "s", "e", "c", "todo"] {
        assert_eq!(uninstantiated(&back, id), Some(false), "{id}");
    }
    assert_eq!(sacm::validation::validate(&document).len(), problems);
}

#[test]
fn w54_a_mark_another_element_needs_is_not_cleared() {
    let mut document = argument();
    let before = ids(&document);
    let problems = sacm::validation::validate(&document).len();
    // §8.6: an implementation constraint is only on an abstract element.
    assert_eq!(
        refusal(mark(&mut document, "pattern", false)),
        Some(Refusal::ConstraintNeedsMark)
    );
    // §8.2: an element's abstract form is abstract.
    assert_eq!(
        refusal(mark(&mut document, "form", false)),
        Some(Refusal::PatternOfInstance)
    );
    // §8.2: an element that names an abstract form is concrete.
    assert_eq!(
        refusal(mark(&mut document, "instance", true)),
        Some(Refusal::InstanceOfPattern)
    );
    // A node drawn neutral is no GSN element; an id of no node is refused.
    assert_eq!(
        refusal(mark(&mut document, "cited", true)),
        Some(Refusal::KindUnknown)
    );
    assert_eq!(
        refusal(mark(&mut document, "is", true)),
        Some(Refusal::NotANode)
    );
    assert_eq!(
        refusal(mark(&mut document, "nothing", true)),
        Some(Refusal::NotANode)
    );
    assert_eq!(ids(&document), before);
    assert_eq!(uninstantiated(&document, "pattern"), Some(true));
    assert_eq!(uninstantiated(&document, "form"), Some(true));
    assert_eq!(uninstantiated(&document, "instance"), Some(false));
    assert_eq!(sacm::validation::validate(&document).len(), problems);
    // Each refusal is of the one direction: the other is allowed or is
    // already so.
    let shown = view(&document, "en");
    assert_eq!(
        uninstantiated_change(&document, &shown, "pattern", true),
        Ok(false)
    );
    assert_eq!(
        uninstantiated_change(&document, &shown, "instance", false),
        Ok(false)
    );
    assert_eq!(
        uninstantiated_change(&document, &shown, "form", true),
        Ok(false)
    );
}

#[test]
fn w54_the_mark_is_cleared_once_nothing_needs_it() {
    // The abstract form named by nothing, and an abstract element with no
    // constraint, clear as any other.
    let mut document = pattern(
        &[
            element("Claim", "form", r#" isAbstract="true""#, ""),
            element("Claim", "instance", "", ""),
        ]
        .concat(),
    );
    assert!(matches!(
        mark(&mut document, "form", false),
        Ok(TextSet::Changed(_))
    ));
    assert!(matches!(
        mark(&mut document, "instance", true),
        Ok(TextSet::Changed(_))
    ));
    assert!(sacm::validation::validate(&document).is_empty());
}
