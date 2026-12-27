//! The glossary's part of the plan (W40 to W42, W79, W110, W111): the
//! glossaries, each by its name, then their categories, then
//! its terms, each with its name, definition, source and categories, before
//! the arguments, whose term contexts name them (T4). A pattern's
//! parameters are declared, as Pattern Properties declares them (R34).

use af_session::Command;
use af_terms::edit::TermField;
use sacm::model::{ElementKind as SacmKind, ReferenceEnd, SacmElement};

use super::{Made, Planner, Why};
use crate::texts::{self, ENGLISH};

/// The name the first terminology package is made with, for a first term or
/// by Add Glossary: the interface's word (`glossary`, W40, W110).
pub const GLOSSARY_PACKAGE: &str = "Glossary";

impl Planner<'_> {
    /// The terminology packages of the sample's own, not a pattern copy's
    /// (TP14), in document order.
    pub(super) fn glossary(&mut self) {
        let packages = crate::texts::glossaries(self.document);
        for (at, package) in packages.iter().enumerate() {
            let id = package.id().as_str().to_owned();
            let (language, name) =
                texts::name(*package).unwrap_or_else(|| (ENGLISH.to_owned(), String::new()));
            // The first is made as the interface names one, then renamed;
            // another is asked for by its name.
            let made_as = if at == 0 { GLOSSARY_PACKAGE } else { &name };
            self.step(
                format!("glossary {id}"),
                Command::AddGlossary {
                    name: made_as.to_owned(),
                    language: None,
                },
                Made::Glossary(id.clone()),
            );
            self.step(
                format!("glossary name {id}"),
                Command::SetGlossaryName {
                    element: id,
                    name,
                    language: Some(language),
                },
                Made::Nothing,
            );
        }
        let held: Vec<SacmElement<'_>> = self
            .document
            .elements()
            .filter(|element| {
                af_terms::scope::pattern_package_of(self.document, *element).is_none()
            })
            .collect();
        for category in held.iter().filter(|e| e.kind() == SacmKind::Category) {
            self.category(*category);
        }
        for term in held.iter().filter(|e| texts::is_term(e)) {
            self.term(*term);
        }
        // A term's class shows nowhere: both are terms to the editor (L1).
        let expressions = held
            .iter()
            .filter(|element| element.kind() == SacmKind::Expression)
            .count();
        if expressions > 0 {
            self.unplanned(
                "terms held as an Expression".to_owned(),
                Why::NoCommand,
                format!("terms that are SACM Expressions, where every add makes a Term (W40), shown alike (L1): {expressions}"),
            );
        }
    }

    fn category(&mut self, category: SacmElement<'_>) {
        let id = category.id().as_str().to_owned();
        let (language, name) =
            texts::name(category).unwrap_or_else(|| (ENGLISH.to_owned(), String::new()));
        self.step(
            format!("category {id}"),
            Command::AddCategory {
                package: texts::glossary_of(category),
                new_package_name: GLOSSARY_PACKAGE.to_owned(),
                new_package_language: None,
                name: name.clone(),
                language: None,
            },
            Made::Category(id.clone()),
        );
        self.step(
            format!("category name {id}"),
            Command::SetCategoryName {
                element: id,
                name,
                language: Some(language),
            },
            Made::Nothing,
        );
    }

    fn term(&mut self, term: SacmElement<'_>) {
        let id = term.id().as_str().to_owned();
        let text = term.value().unwrap_or_default().to_owned();
        let command = if af_terms::is_parameter(term) {
            Command::DeclareParameter {
                token: text,
                definition: String::new(),
                new_package_name: GLOSSARY_PACKAGE.to_owned(),
                new_package_language: None,
            }
        } else {
            // As the interface adds one: its text first, its name after.
            Command::AddTerm {
                package: texts::glossary_of(term),
                new_package_name: GLOSSARY_PACKAGE.to_owned(),
                new_package_language: None,
                name: String::new(),
                text,
                definition: String::new(),
                language: None,
                categories: Vec::new(),
            }
        };
        self.step(format!("term {id}"), command, Made::Term(id.clone()));
        if let Some((language, name)) = texts::name(term) {
            self.term_text(
                format!("term name {id}"),
                &id,
                TermField::Name,
                name,
                language,
            );
        }
        for (language, mut values) in texts::statement(term) {
            self.term_text(
                format!("definition@{} {id}", texts::language_key(&language)),
                &id,
                TermField::Definition,
                values.remove(0),
                language,
            );
        }
        if texts::names_a_term(term) {
            self.unplanned(
                format!("term in term {id}"),
                Why::NoCommand,
                "a term's name or definition that is itself a term (an ExpressionLangString, L8): no edit makes one",
            );
        }
        if let Some(source) = term.external_reference() {
            self.term_text(
                format!("term source {id}"),
                &id,
                TermField::Source,
                source.to_owned(),
                ENGLISH.to_owned(),
            );
        }
        let categories: Vec<String> = term
            .references(ReferenceEnd::Category)
            .iter()
            .map(|category| category.as_str().to_owned())
            .collect();
        if !categories.is_empty() {
            self.step(
                format!("term categories {id}"),
                Command::SetTermCategories {
                    element: id,
                    categories,
                },
                Made::Nothing,
            );
        }
    }

    fn term_text(
        &mut self,
        construct: String,
        id: &str,
        field: TermField,
        text: String,
        language: String,
    ) {
        self.step(
            construct,
            Command::SetTermText {
                element: id.to_owned(),
                field,
                text,
                language,
            },
            Made::Nothing,
        );
    }
}
