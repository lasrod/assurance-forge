//! The glossary: its terms and categories, where each is used, and their
//! changes.

use crate::contract::{self, EditResult};
use crate::refusals::{NOTHING_OPEN, OUT_OF_DATE, not_made, refused, term_refused};
use crate::{Core, convert, kept};
use af_gsn::commands;

/// The most bytes the uses of terms in a case's texts take, as the marks of
/// a diagram's terms may (FL2 of `docs/security/threat-model.md`).
const TERM_USES_MAX: usize = 32 * 1024 * 1024;

impl Core {
    /// Adds the term `term` as context of the node `node` (W44), as asked
    /// at `revision`: asked at another, it is refused (AF-EDIT-009). The new
    /// context is the element answered.
    pub fn add_term_context(&mut self, node: &str, term: &str, revision: u32) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        if revision != self.revision {
            return refused(OUT_OF_DATE);
        }
        match open.session.add_term_context(&open.view, node, term) {
            Ok((added, record)) => self.changed(&record, Some(added.element)),
            Err(commands::AddError::Refused(refusal)) => refused(refusal.code()),
            Err(commands::AddError::Edit(error)) => not_made(&error),
        }
    }

    /// The case's glossary (L1, L2), its definitions in the interface
    /// language; `None` when nothing is open.
    pub fn glossary(&self) -> Option<contract::Glossary> {
        let open = self.open.as_ref()?;
        kept(&open.kept.glossary, || self.glossary_made())
    }

    /// The glossary, made from the document shown (`glossary`).
    fn glossary_made(&self) -> Option<contract::Glossary> {
        let open = self.open.as_ref()?;
        let document = open.session.document();
        let found = af_terms::glossary(document, &open.reads);
        // A case has no parameters (R34): a token there is plain text.
        let pattern = af_gsn::pattern::is_pattern(open.session.document());
        Some(contract::Glossary {
            revision: self.revision,
            language: open.reads.clone(),
            packages: found
                .packages
                .into_iter()
                .map(|package| contract::GlossaryPackage {
                    name_language: convert::name_language(document.get(&package.id)),
                    id: package.id,
                    name: package.name,
                    addable: package.addable,
                    categories: package
                        .categories
                        .into_iter()
                        .map(|category| contract::GlossaryCategory {
                            name_language: convert::name_language(document.get(&category.id)),
                            id: category.id,
                            name: category.name,
                            uses: u32::try_from(category.uses).unwrap_or(u32::MAX),
                        })
                        .collect(),
                    terms: package
                        .terms
                        .into_iter()
                        .map(|term| contract::GlossaryTerm {
                            name_language: convert::name_language(document.get(&term.id)),
                            definition_texts: convert::lang_text(
                                document,
                                &convert::description_values(document.get(&term.id)),
                                &open.reads,
                            ),
                            id: term.id,
                            kind: match term.kind {
                                af_terms::TermKind::Term => contract::TermKind::Term,
                                af_terms::TermKind::Expression => contract::TermKind::Expression,
                            },
                            name: term.name,
                            value: term.value,
                            definition: term.definition,
                            categories: term
                                .categories
                                .into_iter()
                                .map(|category| contract::GlossaryCategoryName {
                                    id: category.id,
                                    name: category.name,
                                })
                                .collect(),
                            source: term.source,
                            parameter: pattern && term.parameter,
                        })
                        .collect(),
                })
                .collect(),
        })
    }

    /// What refers to the term or category `id`, or to what it holds (L9),
    /// at the revision; `None` when nothing is open.
    pub fn glossary_uses(&self, id: &str) -> Option<contract::GlossaryUses> {
        let open = self.open.as_ref()?;
        let document = open.session.document();
        let uses = af_terms::edit::uses(document, id)
            .into_iter()
            .map(|found| {
                let in_text = found.in_description;
                let node = open
                    .view
                    .nodes
                    .iter()
                    .chain(&open.view.descriptions)
                    .find(|node| node.id == found.element);
                let element = document.get(found.element.as_str());
                let named = |element: sacm::model::SacmElement<'_>| {
                    // A name may be a term's text (L8, #1772).
                    element
                        .name()
                        .and_then(|name| af_terms::text::value_text(document, name))
                        .map(str::to_owned)
                };
                let (kind, label) = match (node, element.map(|element| element.kind())) {
                    (Some(node), _) => (contract::GlossaryUseKind::Node, node.identifier.clone()),
                    (
                        None,
                        Some(sacm::model::ElementKind::Term | sacm::model::ElementKind::Expression),
                    ) => (
                        contract::GlossaryUseKind::Term,
                        element
                            .and_then(named)
                            .or_else(|| element.and_then(|term| term.value()).map(str::to_owned))
                            .unwrap_or_else(|| found.element.clone()),
                    ),
                    (None, Some(sacm::model::ElementKind::Category)) => (
                        contract::GlossaryUseKind::Category,
                        element
                            .and_then(named)
                            .unwrap_or_else(|| found.element.clone()),
                    ),
                    _ => (contract::GlossaryUseKind::Other, found.element.clone()),
                };
                contract::GlossaryUse {
                    element: found.element,
                    kind,
                    label,
                    in_text,
                }
            })
            .collect();
        Some(contract::GlossaryUses {
            revision: self.revision,
            element: id.to_owned(),
            uses,
        })
    }

    /// Adds a term written `text`, defined as `definition` (none when
    /// empty) in `language`, one of the two ([`Core::edit_languages`]; else
    /// `AF-EDIT-127`), to the terminology package `package`, or to the
    /// file's one; with none, to a new one named `new_package_name` (W40).
    /// It is put in `categories`, each a category (AF-TERM-006, #1657).
    /// One undo step. The term is the element answered.
    pub fn add_term(
        &mut self,
        package: Option<&str>,
        new_package_name: &str,
        text: &str,
        definition: &str,
        language: &str,
        categories: &[String],
    ) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let language = match self.written_in(language) {
            Ok(language) => language,
            Err(code) => return refused(code),
        };
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        let place = af_terms::edit::Place {
            package,
            new_package_name,
            new_package_language: Some(&self.language),
        };
        let definition = (!definition.trim().is_empty()).then_some(af_terms::edit::Definition {
            text: definition,
            language: &language,
        });
        match open
            .session
            .add_term(place, "", text, definition, categories)
        {
            Ok((made, record)) => self.changed(&record, Some(made.element)),
            Err(error) => term_refused(&error),
        }
    }

    /// The term's text written in the interface language, unchecked, as
    /// [`Core::set_text`].
    pub fn set_term_text(
        &mut self,
        id: &str,
        field: contract::TermField,
        text: &str,
    ) -> EditResult {
        let language = self.language.clone();
        self.set_term_text_as(id, field, text, &language, false)
    }

    /// [`Core::set_term_text_as`], `language` checked to be one of the
    /// case's two.
    pub fn set_term_text_in(
        &mut self,
        id: &str,
        field: contract::TermField,
        text: &str,
        language: &str,
    ) -> EditResult {
        self.set_term_text_as(id, field, text, language, true)
    }

    /// Sets the name, text, definition or source of the term `id` (W41):
    /// a definition in `language`, one of the two
    /// ([`Core::edit_languages`]; else `AF-EDIT-127`), into its value in it
    /// or a new one (LG1); a name replaced, taking `language` (LG6); a text
    /// and a source in none. `Unchanged` when it was that already.
    ///
    /// With `checked` false, `language` is written without that check: the
    /// interface language the page writes in until it chooses (LG2).
    fn set_term_text_as(
        &mut self,
        id: &str,
        field: contract::TermField,
        text: &str,
        language: &str,
        checked: bool,
    ) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let language = match field {
            contract::TermField::Name if !checked => Ok(self.kept_name_language(Some(id))),
            _ if !checked => Ok(language.to_owned()),
            contract::TermField::Name => self.name_written_in(self.name_language(id), language),
            contract::TermField::Definition => self.written_in(language),
            contract::TermField::Text | contract::TermField::Source => Ok(language.to_owned()),
        };
        let language = match language {
            Ok(language) => language,
            Err(code) => return refused(code),
        };
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        let field = match field {
            contract::TermField::Name => af_terms::edit::TermField::Name,
            contract::TermField::Text => af_terms::edit::TermField::Text,
            contract::TermField::Definition => af_terms::edit::TermField::Definition,
            contract::TermField::Source => af_terms::edit::TermField::Source,
        };
        match open.session.set_term_text(id, field, text, &language) {
            Ok(Some(record)) => self.changed(&record, None),
            Ok(None) => EditResult::Unchanged,
            Err(error) => term_refused(&error),
        }
    }

    /// Sets the categories of the term `id` (W41). `Unchanged` when they were
    /// those already.
    pub fn set_term_categories(&mut self, id: &str, categories: &[String]) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        match open.session.set_term_categories(id, categories) {
            Ok(Some(record)) => self.changed(&record, None),
            Ok(None) => EditResult::Unchanged,
            Err(error) => term_refused(&error),
        }
    }

    /// Removes the term `id` (W43): refused while anything refers to it
    /// (AF-TERM-009), as [`Core::glossary_uses`] says.
    pub fn remove_term(&mut self, id: &str) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        match open.session.remove_term(id) {
            Ok(record) => self.changed(&record, None),
            Err(error) => term_refused(&error),
        }
    }

    /// Adds a glossary named `name` (W110), an empty terminology package, in
    /// `language` when one is given (LG6): English or the case's second
    /// language, else `AF-EDIT-127`; with none, English. The glossary is the
    /// element answered.
    pub fn add_glossary(&mut self, name: &str, language: Option<&str>) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let language = match language.map(|asked| self.written_in(asked)).transpose() {
            Ok(language) => language,
            Err(code) => return refused(code),
        };
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        match open.session.add_glossary(name, language.as_deref()) {
            Ok((made, record)) => self.changed(&record, Some(made.element)),
            Err(error) => term_refused(&error),
        }
    }

    /// Renames the glossary `id` (W111), a terminology package of the case,
    /// in `language` when one is given (LG6): English, the case's second
    /// language, or the one the name has (empty for none; else
    /// `AF-EDIT-127`), which the name then takes; with none, its own kept.
    /// `Unchanged` when it was named that.
    pub fn set_glossary_name(
        &mut self,
        id: &str,
        name: &str,
        language: Option<&str>,
    ) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let language = match language {
            None => None,
            Some(asked) => match self.name_written_in(self.name_language(id), asked) {
                Ok(language) => Some(language),
                Err(code) => return refused(code),
            },
        };
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        match open
            .session
            .set_glossary_name(id, name, language.as_deref())
        {
            Ok(Some(record)) => self.changed(&record, None),
            Ok(None) => EditResult::Unchanged,
            Err(error) => term_refused(&error),
        }
    }

    /// Adds a category named `name`, placed as [`Core::add_term`] places a
    /// term (W42). The category is the element answered.
    pub fn add_category(
        &mut self,
        package: Option<&str>,
        new_package_name: &str,
        name: &str,
        language: Option<&str>,
    ) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let language = match language.map(|asked| self.written_in(asked)).transpose() {
            Ok(language) => language,
            Err(code) => return refused(code),
        };
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        let place = af_terms::edit::Place {
            package,
            new_package_name,
            new_package_language: Some(&self.language),
        };
        match open.session.add_category(place, name, language.as_deref()) {
            Ok((made, record)) => self.changed(&record, Some(made.element)),
            Err(error) => term_refused(&error),
        }
    }

    /// Renames the category `id` (W42), its language kept (W16): what the
    /// page does until it offers the name's language (LG6). `Unchanged`
    /// when it was named that.
    pub fn set_category_name(&mut self, id: &str, name: &str) -> EditResult {
        self.set_category_name_in(id, name, None)
    }

    /// Renames the category `id` (W42), in `language` when one is given
    /// (LG6): English, the case's second language, or the one the name has
    /// (empty for none; else `AF-EDIT-127`), which the name then takes;
    /// with none, its own kept. `Unchanged` when it was named that.
    pub fn set_category_name_in(
        &mut self,
        id: &str,
        name: &str,
        language: Option<&str>,
    ) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let language = match language {
            None => None,
            Some(asked) => match self.name_written_in(self.name_language(id), asked) {
                Ok(language) => Some(language),
                Err(code) => return refused(code),
            },
        };
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        match open
            .session
            .set_category_name(id, name, language.as_deref())
        {
            Ok(Some(record)) => self.changed(&record, None),
            Ok(None) => EditResult::Unchanged,
            Err(error) => term_refused(&error),
        }
    }

    /// Removes the category `id` (W43): refused while anything refers to it
    /// (AF-TERM-009).
    pub fn remove_category(&mut self, id: &str) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        match open.session.remove_category(id) {
            Ok(record) => self.changed(&record, None),
            Err(error) => term_refused(&error),
        }
    }

    /// Where the statements of the whole case's nodes, and of the ACP
    /// descriptions, use the glossary's terms (L3, L4), derived at the
    /// revision in the interface language; `None` when nothing is open.
    pub fn term_uses(&self) -> Option<contract::TermUses> {
        let open = self.open.as_ref()?;
        kept(&open.kept.term_uses, || self.term_uses_made())
    }

    /// The term uses, made from the document shown (`term_uses`).
    fn term_uses_made(&self) -> Option<contract::TermUses> {
        let open = self.open.as_ref()?;
        let found = af_terms::glossary(open.session.document(), &open.reads);
        let matcher = af_terms::Matcher::new(&found);
        // The ids said at the uses are held to what the diagram's marks are:
        // past it, the rest have no link.
        let mut left = TERM_USES_MAX;
        // The ACPs' descriptions too, whose text is edited as a node's is.
        let nodes = open
            .view
            .nodes
            .iter()
            .chain(&open.view.descriptions)
            .filter_map(|node| {
                let text = node.statement.as_deref()?;
                // The byte offset `at` as JavaScript counts, in UTF-16 code
                // units: counted on from the last asked, as the uses are in
                // text order.
                let (mut byte, mut unit) = (0, 0_usize);
                let mut utf16 = |at: usize| {
                    unit += text[byte..at].encode_utf16().count();
                    byte = at;
                    u32::try_from(unit).unwrap_or(u32::MAX)
                };
                let uses: Vec<contract::TermUse> = matcher
                    .find(text)
                    .into_iter()
                    .take_while(|occurrence| {
                        let said = occurrence.term.len() + size_of::<contract::TermUse>();
                        let fits = said <= left;
                        left = if fits { left - said } else { 0 };
                        fits
                    })
                    .map(|occurrence| contract::TermUse {
                        start: utf16(occurrence.start),
                        end: utf16(occurrence.end),
                        term: occurrence.term.to_string(),
                    })
                    .collect();
                (!uses.is_empty()).then(|| contract::NodeTermUses {
                    node: node.id.clone(),
                    uses,
                })
            })
            .collect();
        Some(contract::TermUses {
            revision: self.revision,
            language: open.reads.clone(),
            nodes,
        })
    }
}
