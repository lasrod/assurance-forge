//! A command run again from its record, and a list of them made again on another
//! document: how a proposal is shown, accepted and made again.

use crate::Session;
use crate::command::Command;
use crate::record::{ChangeRecord, Step};
use af_gsn::commands::{self, AddError, Challenged, Line, Target};
use af_gsn::view as gsn_view;
use af_registers::covers::Covering;
use af_registers::edit as registers;
use af_registers::edit::LocationError;
use af_terms::edit::{Place, TermError};
use sacm::model::Document;
use std::collections::HashMap;

/// Why a command was not run again from its record.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RunError {
    /// The rules refused it, with their code, as they would the interface.
    Refused(&'static str),
    /// libSACM refused an operation the rules made.
    Edit(String),
    /// Undo, Redo, Restore and Accept are not run from a record.
    NotRunnable,
}

/// Why a list of commands was not made again ([`Session::replayed`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Replayed {
    /// The place of the command in the list, from 0.
    pub index: usize,
    /// Why it was not run, or `None` when it ran but created a different
    /// number of elements than its record says.
    pub error: Option<RunError>,
}

impl Session {
    /// Runs `command` again from its record, on the document as it is now,
    /// with the view made for `language`. `None` when it changed nothing (a
    /// text set to what it was): nothing is recorded.
    ///
    /// # Errors
    ///
    /// What the command's own rules refuse, as they would the interface's
    /// call; and Undo, Redo, Restore and Accept, which are not run from a
    /// record. The document and the revision are then unchanged.
    pub fn run(
        &mut self,
        command: &Command,
        language: &str,
    ) -> Result<Option<ChangeRecord>, RunError> {
        fn gsn<T>(result: Result<T, AddError>) -> Result<T, RunError> {
            result.map_err(|error| match error {
                AddError::Refused(refusal) => RunError::Refused(refusal.code()),
                AddError::Edit(error) => RunError::Edit(error.to_string()),
            })
        }
        fn location(error: LocationError) -> RunError {
            match error {
                LocationError::Refused(refusal) => RunError::Refused(refusal.code()),
                LocationError::Edit(error) => RunError::Edit(error.to_string()),
            }
        }
        fn term<T>(result: Result<T, TermError>) -> Result<T, RunError> {
            result.map_err(|error| match error {
                TermError::Refused(refusal) => RunError::Refused(refusal.code()),
                TermError::Edit(error) => RunError::Edit(error.to_string()),
            })
        }
        let view = gsn_view::view(&self.document, language);
        fn node(id: &Option<String>) -> Target<'_> {
            match id {
                Some(id) => Target::Node(id.as_str()),
                None => Target::Canvas,
            }
        }
        let record = match command {
            Command::Add {
                parent,
                kind,
                package,
            } => Some(gsn(self.add_in(&view, node(parent), *kind, package.as_deref()))?.1),
            Command::SetText {
                element,
                field,
                text,
                language,
            } => gsn(self.set_text(&view, element, *field, text, language))?,
            Command::SetStatementLanguage {
                element,
                from,
                to,
                when_held,
            } => gsn(self.set_statement_language(&view, element, from, to, *when_held))?,
            Command::RemoveStatementText { element, language } => {
                gsn(self.remove_statement_text(&view, element, language))?
            }
            Command::AddDescription {
                element,
                text,
                language,
            } => gsn(self.add_description(&view, element, text, language))?,
            Command::SetDescriptionText {
                element,
                index,
                text,
                language,
            } => gsn(self.set_description_text(&view, element, *index, text, language))?,
            Command::RemoveDescription { element, index } => {
                gsn(self.remove_description(&view, element, *index))?
            }
            // Made again with no linked file read: an away element citing
            // into one is taken as the one the proposal was made on (R21).
            Command::ClearAwayText { element } => {
                gsn(self.cleared_away_text(&view, element, true))?
            }
            Command::SetPatternText {
                topic,
                text,
                language,
            } => gsn(self.set_pattern_text(*topic, text, language))?,
            Command::DeclareParameter {
                token,
                definition,
                new_package_name,
                new_package_language,
            } => Some(
                gsn(self.declare_parameter(
                    token,
                    definition,
                    new_package_name,
                    new_package_language.as_deref(),
                ))?
                .1,
            ),
            Command::UsePattern {
                pattern,
                copy,
                goal,
                package,
                values,
                balls,
                choices,
                take_statement,
                language: read_in,
            } => Some(
                gsn(self.use_pattern(
                    &view,
                    pattern,
                    copy.as_deref(),
                    goal.as_deref(),
                    package.as_deref(),
                    values,
                    balls,
                    choices,
                    *take_statement,
                    read_in,
                    language,
                ))?
                .1,
            ),
            Command::Instantiate {
                element,
                values,
                balls,
                choices,
                language: read_in,
            } => Some(gsn(self.instantiate(&view, element, values, balls, choices, read_in))?.1),
            Command::Remove { element } => Some(gsn(self.remove(&view, element))?.1),
            Command::Move { element, to } => Some(gsn(self.move_node(&view, element, node(to)))?.1),
            Command::MoveToModule { element, module } => {
                Some(gsn(self.move_to_module(&view, element, module))?.1)
            }
            Command::Connect {
                element,
                to,
                as_context,
            } => Some(gsn(self.connect_node_as(&view, element, to, *as_context))?.1),
            Command::ConnectChild {
                parent,
                child,
                as_context,
            } => Some(gsn(self.connect_child(&view, parent, child, *as_context))?.1),
            Command::MoveToLine {
                element,
                relationship,
                from,
                to,
            } => Some(gsn(self.move_to_line(&view, element, relationship, from, to))?.1),
            Command::SetUndeveloped {
                element,
                undeveloped,
            } => gsn(self.set_undeveloped(&view, element, *undeveloped))?,
            Command::SetUninstantiated {
                element,
                uninstantiated,
            } => gsn(self.set_uninstantiated(&view, element, *uninstantiated))?,
            Command::SetPublic {
                element,
                public,
                module,
            } => gsn(self.set_public(&view, element, *public, module.as_deref()))?,
            Command::SetSupportedByContract {
                element,
                supported_by_contract,
            } => gsn(self.set_supported_by_contract(&view, element, *supported_by_contract))?,
            Command::SetMultiplicity {
                relationship,
                from,
                to,
                multiplicity,
            } => {
                let line = Line {
                    relationship,
                    from,
                    to,
                };
                gsn(self.set_multiplicity(&view, line, *multiplicity))?
            }
            Command::RepairJoin {
                element,
                relationship,
            } => Some(gsn(self.repair_join(&view, element, relationship))?.1),
            Command::AddTermContext { node, term } => {
                Some(gsn(self.add_term_context(&view, node, term))?.1)
            }
            Command::Challenge { at, line, kind } => {
                let at = match line {
                    Some((from, to)) => Challenged::Line {
                        relationship: at,
                        from,
                        to,
                    },
                    None => Challenged::Node(at),
                };
                Some(gsn(self.challenge(&view, at, *kind))?.1)
            }
            Command::SetDefeated { at, line, defeated } => {
                let at = match line {
                    Some((from, to)) => Challenged::Line {
                        relationship: at,
                        from,
                        to,
                    },
                    None => Challenged::Node(at),
                };
                gsn(self.set_defeated(&view, at, *defeated))?
            }
            Command::AddAcp {
                relationship,
                from,
                to,
                kind,
                package_name,
            } => {
                let line = Line {
                    relationship,
                    from,
                    to,
                };
                Some(gsn(self.add_acp(&view, line, *kind, package_name))?.1)
            }
            Command::LinkAcp {
                relationship,
                from,
                to,
                claim,
            } => {
                let line = Line {
                    relationship,
                    from,
                    to,
                };
                Some(gsn(self.link_acp(&view, line, claim))?)
            }
            Command::RemoveAcp {
                relationship,
                claim,
                with_argument,
            } => Some(gsn(self.remove_acp(
                &view,
                relationship,
                claim,
                *with_argument,
            ))?),
            Command::RemoveLine {
                relationship,
                from,
                to,
            } => {
                let line = Line {
                    relationship,
                    from,
                    to,
                };
                Some(gsn(self.remove_line(&view, line))?)
            }
            Command::Renumber { elements } => Some(gsn(self.renumber(&view, elements))?),
            Command::FoldStrategy { element } => Some(gsn(self.fold_strategy(&view, element))?),
            Command::AddChoice { element } => Some(gsn(self.add_choice(&view, element))?.1),
            Command::RemoveChoice { element } => Some(gsn(self.remove_choice(&view, element))?),
            Command::ClearDeclaration { relationship } => {
                gsn(self.clear_declaration(&view, relationship))?
            }
            // W92: English or the second language, which a file that holds
            // several takes from the interface's (LG4), so that no text
            // becomes read only (#1219): as a proposal is filed, previewed
            // and accepted alike.
            Command::TagUntagged { language: asked } => {
                if af_terms::text::is_well_formed_tag(asked)
                    && af_terms::text::EditLanguages::of(&self.document, language)
                        .is_third(&self.document, asked)
                {
                    return Err(RunError::Refused(commands::Refusal::LanguageThird.code()));
                }
                gsn(self.tag_untagged(asked))?
            }
            Command::AddTerm {
                package,
                new_package_name,
                new_package_language,
                name,
                text,
                definition,
                language,
                categories,
            } => {
                let place = Place {
                    package: package.as_deref(),
                    new_package_name,
                    new_package_language: new_package_language.as_deref(),
                };
                let definition = (!definition.is_empty()).then(|| af_terms::edit::Definition {
                    text: definition,
                    language: language.as_deref().unwrap_or("en"),
                });
                Some(term(self.add_term(place, name, text, definition, categories))?.1)
            }
            Command::SetTermText {
                element,
                field,
                text,
                language,
            } => term(self.set_term_text(element, *field, text, language))?,
            Command::SetTermCategories {
                element,
                categories,
            } => term(self.set_term_categories(element, categories))?,
            Command::RemoveTerm { element } => Some(term(self.remove_term(element))?),
            Command::AddGlossary { name, language } => {
                Some(term(self.add_glossary(name, language.as_deref()))?.1)
            }
            Command::SetGlossaryName {
                element,
                name,
                language,
            } => term(self.set_glossary_name(element, name, language.as_deref()))?,
            Command::AddCategory {
                package,
                new_package_name,
                new_package_language,
                name,
                language,
            } => {
                let place = Place {
                    package: package.as_deref(),
                    new_package_name,
                    new_package_language: new_package_language.as_deref(),
                };
                Some(term(self.add_category(place, name, language.as_deref()))?.1)
            }
            Command::SetCategoryName {
                element,
                name,
                language,
            } => term(self.set_category_name(element, name, language.as_deref()))?,
            Command::RemoveCategory { element } => Some(term(self.remove_category(element))?),
            Command::SetEvidenceLocation {
                evidence,
                resource,
                new_package_name,
                new_package_language,
                text,
                language,
            } => {
                let place = registers::Place {
                    resource: resource.as_deref(),
                    new_package_name,
                    new_package_language: new_package_language.as_deref(),
                };
                self.set_evidence_location(&view, evidence, place, text, language)
                    .map_err(location)?
            }
            Command::RemoveResource { resource } => {
                Some(self.remove_resource(resource).map_err(location)?)
            }
            Command::RemoveArtifact { artifact } => {
                Some(self.remove_artifact(artifact).map_err(location)?)
            }
            Command::SetEvidenceArtifact {
                evidence,
                artifact,
                new_package_name,
                new_package_language,
                field,
                text,
                language,
            } => {
                let place = registers::ArtifactPlace {
                    artifact: artifact.as_deref(),
                    new_package_name,
                    new_package_language: new_package_language.as_deref(),
                };
                self.set_evidence_artifact(
                    &view,
                    evidence,
                    place,
                    *field,
                    text,
                    language.as_deref(),
                )
                .map_err(location)?
            }
            Command::CiteEvidence { evidence, element } => Some(
                self.cite_evidence(&view, evidence, element)
                    .map_err(location)?,
            ),
            Command::StopCiting { evidence, element } => Some(
                self.stop_citing(&view, evidence, element)
                    .map_err(location)?,
            ),
            Command::SetCovers {
                artifact,
                key,
                name,
                language,
                version,
            } => self
                .set_covers(Covering {
                    artifact,
                    key,
                    name: name.as_deref(),
                    language: language.as_deref(),
                    version: version.as_deref(),
                })
                .map_err(location)?,
            Command::AddModule { beside, name } => {
                Some(gsn(self.add_module(beside.as_deref(), name))?.1)
            }
            Command::AddModuleInside { inside, name } => {
                Some(gsn(self.add_module_inside(inside, name))?.1)
            }
            Command::RenameModule { element, name } => gsn(self.rename_module(element, name))?,
            Command::SetCaseName {
                element,
                name,
                language,
            } => gsn(self.set_case_name(element, name, language.as_deref()))?,
            Command::SetPackageDescription {
                element,
                text,
                language,
            } => gsn(self.set_package_description(element, text, language))?,
            Command::RemoveModule { element } => Some(gsn(self.remove_module(element))?),
            Command::RemovePattern { element } => Some(gsn(self.remove_pattern(element))?),
            Command::AddContractModule { name, participants } => {
                Some(gsn(self.add_contract_module(name, participants))?.1)
            }
            Command::AddAway {
                parent,
                kind,
                cites,
                as_context,
                module,
            } => Some(
                gsn(self.add_away_recorded(
                    &view,
                    parent,
                    *kind,
                    cites,
                    *as_context,
                    module.as_deref(),
                ))?
                .1,
            ),
            Command::AddModuleReference {
                parent,
                module,
                as_context,
            } => Some(gsn(self.add_module_reference(&view, parent, module, *as_context))?.1),
            Command::Restore
            | Command::Relink { .. }
            | Command::Accept { .. }
            | Command::Undo { .. }
            | Command::Redo { .. } => return Err(RunError::NotRunnable),
        };
        Ok(record)
    }

    /// A session over `document` at `revision`, with every one of `steps`
    /// made again on it in order, and a history that keeps them all: how a
    /// proposal is opened, accepted and made again (PP3, PP7).
    ///
    /// An element a step created may get another id this time, when the
    /// document has used its id since; a later step naming it is given the
    /// new id. Nothing else in a step changes.
    ///
    /// # Errors
    ///
    /// The first step refused, or that created a different number of
    /// elements than its record says while a later step names one of them,
    /// so cannot be told which it means; nothing is given then. A step that
    /// creates otherwise, named by none (a statement set on a node that has
    /// one since), is made as it is.
    pub fn replayed(
        document: Document,
        revision: u32,
        steps: &[Step],
        language: &str,
    ) -> Result<Self, Replayed> {
        Self::replayed_each(document, revision, steps, language).map(|(session, _)| session)
    }

    /// [`Session::replayed`], with what each of `steps` did this time, in
    /// their order: its record, or `None` when it changed nothing. A review
    /// proposal made again after the case changed is judged by them (AU2).
    ///
    /// # Errors
    ///
    /// As [`Session::replayed`].
    pub fn replayed_each(
        document: Document,
        revision: u32,
        steps: &[Step],
        language: &str,
    ) -> Result<(Self, Vec<Option<ChangeRecord>>), Replayed> {
        Self::replayed_given(document, revision, steps, language, &HashMap::new())
    }

    /// [`Session::replayed_each`] with `given`, ids an earlier list created
    /// that now stand for others: a review proposal built on another names
    /// what that one created, by the ids it had when this one was made
    /// (AU4). Each id of `steps`, as written, is looked up once: an id of
    /// the earlier list and one these steps create are never taken for one
    /// another.
    ///
    /// # Errors
    ///
    /// As [`Session::replayed`].
    pub fn replayed_given(
        document: Document,
        revision: u32,
        steps: &[Step],
        language: &str,
        given: &HashMap<String, String>,
    ) -> Result<(Self, Vec<Option<ChangeRecord>>), Replayed> {
        let mut session = Self::unbounded(document, revision);
        let mut ids = given.clone();
        let mut records = Vec::with_capacity(steps.len());
        for (index, step) in steps.iter().enumerate() {
            let mut command = step.command.with_ids(&ids);
            // LG7, checked again as each step is made: a step kept in a
            // review since, or made before the two languages were, writes
            // in one of the two on the document as it is then, or in the
            // interface language `language`, as the page writes until it
            // offers the two (LG2). The preview and the accept are both
            // made here, so the change accepted is the change shown.
            // So is the name of a package it makes (#1772).
            let two = af_terms::text::EditLanguages::of(session.document(), language);
            let makes = command.package_made(session.document()).is_some();
            let text = command.edit_language(session.document(), &two).err();
            let named = command
                .package_language_mut()
                .filter(|asked| makes && two.written_in(asked).is_none())
                .cloned();
            if [text, named]
                .iter()
                .flatten()
                .any(|asked| !af_terms::text::is_same_language(asked, language))
            {
                return Err(Replayed {
                    index,
                    error: Some(RunError::Refused(af_terms::text::LANGUAGE_NOT_EDITED)),
                });
            }
            let record = session.run(&command, language).map_err(|error| Replayed {
                index,
                error: Some(error),
            })?;
            let created = match &record {
                Some(record) => record
                    .pairing(&step.created)
                    .filter(|_| !record.misses_copy(session.document(), &step.created))
                    .map(<[String]>::to_vec),
                None => step.created.is_empty().then(Vec::new),
            };
            records.push(record);
            let Some(created) = created else {
                let named = steps[index + 1..]
                    .iter()
                    .any(|later| step.created.iter().any(|id| later.command.names(id)));
                if named {
                    return Err(Replayed { index, error: None });
                }
                continue;
            };
            for (was, is) in step.created.iter().zip(created) {
                if *was != is {
                    ids.insert(was.clone(), is);
                }
            }
        }
        Ok((session, records))
    }

    /// Replaces the document by `document`, the one the review proposal
    /// `proposal` leaves, as one command undo takes back (PP5). `None` when
    /// the document is that already: nothing is recorded. The record lists
    /// what libSACM's comparison finds created, changed and deleted.
    pub fn accept(&mut self, document: Document, proposal: &str) -> Option<ChangeRecord> {
        if document == self.document {
            return None;
        }
        let changes = sacm::compare::changes(&self.document, &document);
        let ids = |list: &[sacm::model::ElementId]| {
            list.iter()
                .map(|id| id.as_str().to_owned())
                .collect::<Vec<_>>()
        };
        let (created, changed, deleted) = (
            ids(changes.created_ids()),
            ids(changes.changed_ids()),
            ids(changes.deleted_ids()),
        );
        let before = std::mem::replace(&mut self.document, document);
        self.keep_reserved();
        let record = self.record(
            Command::Accept {
                proposal: proposal.to_owned(),
            },
            created,
            changed,
            deleted,
        );
        Some(self.step(before, record))
    }
}
