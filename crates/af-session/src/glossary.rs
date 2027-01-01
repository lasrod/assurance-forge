//! The changes of the glossary: its terms, their categories, the glossaries
//! that hold them, and a term as a node's context.

use crate::Session;
use crate::command::Command;
use crate::record::ChangeRecord;
use af_gsn::commands::{self, AddError, Added};
use af_gsn::view::View;
use af_terms::edit as terms;
use af_terms::edit::{Made, Place, TermError, TermField};

impl Session {
    /// Adds the term `term` as context of the node `node` (W44), as one
    /// command.
    ///
    /// # Errors
    ///
    /// What [`commands::add_term_context`] refuses; the document and the
    /// revision are then unchanged.
    pub fn add_term_context(
        &mut self,
        view: &View,
        node: &str,
        term: &str,
    ) -> Result<(Added, ChangeRecord), AddError> {
        let before = self.document.clone();
        let added = commands::add_term_context(&mut self.document, view, node, term)?;
        let command = Command::AddTermContext {
            node: node.to_owned(),
            term: term.to_owned(),
        };
        let record = self.made(before, command, &added.mutation)?;
        Ok((added, record))
    }

    /// Adds a term to the glossary (W40).
    ///
    /// # Errors
    ///
    /// What [`terms::add_term`] refuses; the document and the revision are
    /// then unchanged.
    pub fn add_term(
        &mut self,
        place: Place<'_>,
        name: &str,
        text: &str,
        definition: Option<terms::Definition<'_>>,
        categories: &[String],
    ) -> Result<(Made, ChangeRecord), TermError> {
        let before = self.document.clone();
        let made = terms::add_term(
            &mut self.document,
            place,
            name,
            text,
            definition,
            categories,
        )?;
        let command = Command::AddTerm {
            package: place.package.map(str::to_owned),
            new_package_name: place.new_package_name.to_owned(),
            new_package_language: place.new_package_language.map(str::to_owned),
            name: name.to_owned(),
            text: text.to_owned(),
            definition: definition.map_or_else(String::new, |given| given.text.to_owned()),
            language: definition.map(|given| given.language.to_owned()),
            categories: categories.to_vec(),
        };
        let record = self.made(before, command, &made.mutation)?;
        Ok((made, record))
    }

    /// Sets a text of the term `element` (W41). `None` when it was that
    /// already: nothing is recorded.
    ///
    /// # Errors
    ///
    /// What [`terms::set_term_text`] refuses; the document and the revision
    /// are then unchanged.
    pub fn set_term_text(
        &mut self,
        element: &str,
        field: TermField,
        text: &str,
        language: &str,
    ) -> Result<Option<ChangeRecord>, TermError> {
        let before = self.document.clone();
        let set = terms::set_term_text(&mut self.document, element, field, text, language)?;
        let command = Command::SetTermText {
            element: element.to_owned(),
            field,
            text: text.to_owned(),
            language: language.to_owned(),
        };
        Ok(set
            .map(|mutation| self.made(before, command, &mutation))
            .transpose()?)
    }

    /// Sets the categories of the term `element` (W41). `None` when they
    /// were those already.
    ///
    /// # Errors
    ///
    /// What [`terms::set_term_categories`] refuses; the document and the
    /// revision are then unchanged.
    pub fn set_term_categories(
        &mut self,
        element: &str,
        categories: &[String],
    ) -> Result<Option<ChangeRecord>, TermError> {
        let before = self.document.clone();
        let set = terms::set_term_categories(&mut self.document, element, categories)?;
        let command = Command::SetTermCategories {
            element: element.to_owned(),
            categories: categories.to_vec(),
        };
        Ok(set
            .map(|mutation| self.made(before, command, &mutation))
            .transpose()?)
    }

    /// Removes the term `element` (W43).
    ///
    /// # Errors
    ///
    /// What [`terms::remove_term`] refuses; the document and the revision
    /// are then unchanged.
    pub fn remove_term(&mut self, element: &str) -> Result<ChangeRecord, TermError> {
        let before = self.document.clone();
        let mutation = terms::remove_term(&mut self.document, element)?;
        let command = Command::RemoveTerm {
            element: element.to_owned(),
        };
        Ok(self.made(before, command, &mutation)?)
    }

    /// Adds a glossary named `name` (W110).
    ///
    /// # Errors
    ///
    /// What [`terms::add_glossary`] refuses; the document and the revision
    /// are then unchanged.
    pub fn add_glossary(
        &mut self,
        name: &str,
        language: Option<&str>,
    ) -> Result<(Made, ChangeRecord), TermError> {
        let before = self.document.clone();
        let made = terms::add_glossary(&mut self.document, name, language)?;
        let command = Command::AddGlossary {
            name: name.to_owned(),
            language: language.map(str::to_owned),
        };
        let record = self.made(before, command, &made.mutation)?;
        Ok((made, record))
    }

    /// Renames the glossary `element` (W111). `None` when it was named that
    /// already.
    ///
    /// # Errors
    ///
    /// What [`terms::set_glossary_name`] refuses; the document and the
    /// revision are then unchanged.
    pub fn set_glossary_name(
        &mut self,
        element: &str,
        name: &str,
        language: Option<&str>,
    ) -> Result<Option<ChangeRecord>, TermError> {
        let before = self.document.clone();
        let set = terms::set_glossary_name(&mut self.document, element, name, language)?;
        let command = Command::SetGlossaryName {
            element: element.to_owned(),
            name: name.to_owned(),
            language: language.map(str::to_owned),
        };
        Ok(set
            .map(|mutation| self.made(before, command, &mutation))
            .transpose()?)
    }

    /// Adds a category to the glossary (W42).
    ///
    /// # Errors
    ///
    /// What [`terms::add_category`] refuses; the document and the revision
    /// are then unchanged.
    pub fn add_category(
        &mut self,
        place: Place<'_>,
        name: &str,
        language: Option<&str>,
    ) -> Result<(Made, ChangeRecord), TermError> {
        let before = self.document.clone();
        let made = terms::add_category(&mut self.document, place, name, language)?;
        let command = Command::AddCategory {
            package: place.package.map(str::to_owned),
            new_package_name: place.new_package_name.to_owned(),
            new_package_language: place.new_package_language.map(str::to_owned),
            name: name.to_owned(),
            language: language.map(str::to_owned),
        };
        let record = self.made(before, command, &made.mutation)?;
        Ok((made, record))
    }

    /// Renames the category `element` (W42). `None` when it was named that
    /// already.
    ///
    /// # Errors
    ///
    /// What [`terms::set_category_name`] refuses; the document and the
    /// revision are then unchanged.
    pub fn set_category_name(
        &mut self,
        element: &str,
        name: &str,
        language: Option<&str>,
    ) -> Result<Option<ChangeRecord>, TermError> {
        let before = self.document.clone();
        let set = terms::set_category_name(&mut self.document, element, name, language)?;
        let command = Command::SetCategoryName {
            element: element.to_owned(),
            name: name.to_owned(),
            language: language.map(str::to_owned),
        };
        Ok(set
            .map(|mutation| self.made(before, command, &mutation))
            .transpose()?)
    }

    /// Removes the category `element` (W43).
    ///
    /// # Errors
    ///
    /// What [`terms::remove_category`] refuses; the document and the
    /// revision are then unchanged.
    pub fn remove_category(&mut self, element: &str) -> Result<ChangeRecord, TermError> {
        let before = self.document.clone();
        let mutation = terms::remove_category(&mut self.document, element)?;
        let command = Command::RemoveCategory {
            element: element.to_owned(),
        };
        Ok(self.made(before, command, &mutation)?)
    }
}
