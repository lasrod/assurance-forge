//! The glossary and a pattern's description compared by meaning: each
//! category's name; each term's text, name, definition, source and
//! categories, whether it is a pattern's parameter (R34), and the glossary
//! that holds it; each terminology package's name; and each topic
//! of a pattern's description (R33) by language.

use std::collections::BTreeSet;

use af_gsn::pattern::{Carrier, PatternTopic};
use sacm::model::{ElementKind as SacmKind, ReferenceEnd, SacmElement};

use super::{Compare, EXTRA, GLOSSARY, NOT_MADE, PATTERN, made_for_the_sample, mapped};
use crate::texts;

impl Compare<'_> {
    pub(super) fn glossary(&mut self) {
        let (sample, rebuilt) = (self.sample, self.rebuilt);
        for package in texts::glossaries(sample) {
            let id = package.id().as_str();
            let Some(other) = mapped(self.map, id).and_then(|id| rebuilt.get(id)) else {
                self.differ(
                    format!("glossary {id}"),
                    NOT_MADE,
                    "the terminology package is not in the rebuilt case".to_owned(),
                );
                continue;
            };
            let name = |element| texts::name_alike(texts::name(element));
            let (a, b) = (name(package), name(other));
            if a != b {
                self.differ(
                    format!("glossary name {id}"),
                    GLOSSARY,
                    format!("terminology package named {a:?} rebuilt as {b:?}"),
                );
            }
        }
        for element in sample.elements().filter(|e| own_entry(sample, *e)) {
            let id = element.id().as_str().to_owned();
            let word = if element.kind() == SacmKind::Category {
                "category"
            } else {
                "term"
            };
            let Some(other) = mapped(self.map, &id).and_then(|id| rebuilt.get(id)) else {
                self.differ(
                    format!("{word} {id}"),
                    NOT_MADE,
                    format!("the {word} is not in the rebuilt case"),
                );
                continue;
            };
            let name = |element| texts::name_alike(texts::name(element));
            let (a, b) = (name(element), name(other));
            if a != b {
                self.differ(
                    format!("{word} name {id}"),
                    GLOSSARY,
                    format!("name {a:?} rebuilt as {b:?}"),
                );
            }
            // The glossary that lists it.
            let held = texts::glossary_of(element).map(|id| self.to_rebuilt(&id));
            if held != texts::glossary_of(other) {
                self.differ(
                    format!("{word} glossary {id}"),
                    GLOSSARY,
                    "in another glossary".to_owned(),
                );
            }
            if word == "category" {
                continue;
            }
            for (what, a, b) in [
                ("text", element.value(), other.value()),
                (
                    "source",
                    element.external_reference(),
                    other.external_reference(),
                ),
            ] {
                if a != b {
                    self.differ(
                        format!("term {what} {id}"),
                        GLOSSARY,
                        format!("{what} {a:?} rebuilt as {b:?}"),
                    );
                }
            }
            let definitions = |element| -> Vec<texts::Texts> {
                texts::every_description(element)
                    .into_iter()
                    .map(texts::alike)
                    .filter(|texts| !texts.is_empty())
                    .collect()
            };
            let (a, b) = (definitions(element), definitions(other));
            if a != b {
                self.differ(
                    format!("definition {id}"),
                    GLOSSARY,
                    format!("definition {a:?} rebuilt as {b:?}"),
                );
            }
            let categories = |element: SacmElement<'_>| -> BTreeSet<String> {
                element
                    .references(ReferenceEnd::Category)
                    .iter()
                    .map(|id| id.as_str().to_owned())
                    .collect()
            };
            let a: BTreeSet<String> = categories(element)
                .iter()
                .map(|category| self.to_rebuilt(category))
                .collect();
            if a != categories(other) {
                self.differ(
                    format!("term categories {id}"),
                    GLOSSARY,
                    "in other categories".to_owned(),
                );
            }
            if element.is_abstract() != other.is_abstract() {
                self.differ(
                    format!("parameter {id}"),
                    GLOSSARY,
                    format!(
                        "abstract: {} rebuilt as {}",
                        element.is_abstract(),
                        other.is_abstract()
                    ),
                );
            }
        }
        let made = made_for_the_sample(self.map);
        let extra: Vec<String> = rebuilt
            .elements()
            .filter(|element| {
                own_entry(rebuilt, *element) || element.kind() == SacmKind::TerminologyPackage
            })
            .filter(|element| af_terms::scope::pattern_package_of(rebuilt, *element).is_none())
            .filter(|element| !made.contains(element.id().as_str()))
            .map(|element| format!("{:?} {}", element.kind(), element.id().as_str()))
            .collect();
        for named in extra {
            self.differ(
                format!("extra {named}"),
                EXTRA,
                "the rebuilt case's glossary holds it, the sample's does not".to_owned(),
            );
        }
    }

    pub(super) fn pattern_topics(&mut self) {
        let (Some(a), Some(b)) = (self.sample.roots().next(), self.rebuilt.roots().next()) else {
            return;
        };
        let (pa, pb) = (
            af_gsn::pattern::is_pattern(self.sample),
            af_gsn::pattern::is_pattern(self.rebuilt),
        );
        if pa != pb {
            self.differ(
                "pattern file".to_owned(),
                PATTERN,
                format!("a pattern file: {pa} rebuilt as {pb}"),
            );
        }
        if !pa {
            return;
        }
        for topic in PatternTopic::ALL {
            let (Carrier::Text(key) | Carrier::Translated(key)) = topic.carrier() else {
                continue;
            };
            let (a, b) = (
                texts::alike(texts::tag(a, key)),
                texts::alike(texts::tag(b, key)),
            );
            for language in a.keys().chain(b.keys()).collect::<BTreeSet<_>>() {
                if a.get(language) != b.get(language) {
                    self.differ(
                        format!("pattern {topic:?}@{language}"),
                        PATTERN,
                        format!("{:?} rebuilt as {:?}", a.get(language), b.get(language)),
                    );
                }
            }
        }
    }
}

/// A category or a term of the document's own, not of a pattern's copy
/// (TP14).
fn own_entry(document: &sacm::model::Document, element: SacmElement<'_>) -> bool {
    (element.kind() == SacmKind::Category || texts::is_term(&element))
        && af_terms::scope::pattern_package_of(document, element).is_none()
}
