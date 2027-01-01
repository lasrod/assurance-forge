//! The changes of a name, a statement or a description, in the language it is
//! written in.

use crate::contract::{self, EditResult};
use crate::refusals::{NOTHING_OPEN, OUT_OF_DATE, not_made, refused};
use crate::registers::evidence_target;
use crate::{Core, Open, convert};
use af_gsn::{commands, view};

pub(crate) fn citers(
    document: &sacm::model::Document,
    view: &view::View,
    ids: &[String],
) -> Vec<contract::RemovalCiter> {
    ids.iter()
        .filter_map(|citer| {
            let node = view.nodes.iter().find(|node| node.id == *citer)?;
            let package = view::argument_package_of(document, citer);
            Some(contract::RemovalCiter {
                id: node.id.clone(),
                kind: convert::node_kind(node.kind),
                identifier: node.identifier.clone(),
                module: package
                    .as_deref()
                    .and_then(|package| view::module_identifier(document, package))
                    .or(package)
                    .unwrap_or_else(|| node.id.clone()),
            })
        })
        .collect()
}

/// Whether proposal `id` has a step that writes a node's own text (W62,
/// #1366, `Command::own_text_of`).
fn writes_own_text(open: &Open, id: &str) -> bool {
    open.review.proposal(id).is_some_and(|proposal| {
        proposal
            .steps
            .iter()
            .any(|step| step.command.own_text_of().is_some())
    })
}

/// W62 (#1366): the first command of `run`, each as it ran by the place,
/// from 0, of its step ([`af_review::Review::made_run`], `Since::run`),
/// that writes the own text of a node `on_view` draws away on `on`, where
/// it is, or `left` draws away on what the commands leave, with that
/// place and AF-EDIT-067.
pub(crate) fn own_text_refused(
    on: &sacm::model::Document,
    on_view: &view::View,
    left: &view::View,
    run: &[(usize, af_session::Command)],
) -> Option<(usize, &'static str)> {
    run.iter().find_map(|(index, command)| {
        let element = command.own_text_of()?;
        on.get(element)
            .and_then(|_| commands::away_text_refused(on_view, element))
            .or_else(|| commands::away_text_refused(left, element))
            .map(|refusal| (*index, refusal.code()))
    })
}

/// The elements whose own text proposal `id` clears (W95, #742), each with
/// the place of its step, from 0.
fn clears_away_text<'o>(open: &'o Open, id: &str) -> Vec<(usize, &'o str)> {
    open.review
        .proposal(id)
        .map(|proposal| {
            proposal
                .steps
                .iter()
                .enumerate()
                .filter_map(|(index, step)| match &step.command {
                    af_session::Command::ClearAwayText { element } => {
                        Some((index, element.as_str()))
                    }
                    _ => None,
                })
                .collect()
        })
        .unwrap_or_default()
}

/// What a piece of evidence supports or challenges through an away
/// solution, in the contract's form.
pub(crate) fn evidence_away(
    through: af_registers::evidence::ThroughAway,
) -> contract::EvidenceAway {
    contract::EvidenceAway {
        target: evidence_target(through.target),
        away: through.away,
        module: through.module,
    }
}

/// The place among the node `id`'s descriptions (1 for the second) of its
/// further description `key`, its SACM id, or `None` where `key` is none of
/// them now (#1364).
fn further_place(document: &sacm::model::Document, id: &str, key: &str) -> Option<usize> {
    commands::further_description_ids(document, id)
        .iter()
        .position(|each| each == key)
        .map(|at| at + 1)
}

impl Core {
    /// The text written in the interface language, unchecked: what the page
    /// writes until it offers the two languages to write in (LG2), and what
    /// a shell's `set_text` without a language does. A Japanese interface on
    /// a case in English and German then adds Japanese beside them (LG1),
    /// as the page wrote before LG7, rather than refuse every edit.
    pub fn set_text(&mut self, id: &str, field: contract::TextField, text: &str) -> EditResult {
        let language = self.language.clone();
        self.set_text_as(id, field, text, &language, false)
    }

    /// Sets the identifier, name or statement of the node with SACM id `id`
    /// to `text` in `language`, checked to be one of the case's two
    /// ([`Core::set_text_as`]).
    pub fn set_text_in(
        &mut self,
        id: &str,
        field: contract::TextField,
        text: &str,
        language: &str,
    ) -> EditResult {
        self.set_text_as(id, field, text, language, true)
    }

    /// Sets the identifier, name or statement of the node with SACM id `id`
    /// to `text` (W15 to W17), in `language`, one of the case's two
    /// ([`Core::edit_languages`]; else `AF-EDIT-127`): a statement, a
    /// participant text or a ball's label into its value in `language`, or
    /// a new one beside the others, which are kept (LG1); a name replaced,
    /// taking `language` (LG6). An identifier is in no language.
    ///
    /// With `checked` false, `language` is written without that check: the
    /// interface language the page writes in until it chooses (LG2).
    fn set_text_as(
        &mut self,
        id: &str,
        field: contract::TextField,
        text: &str,
        language: &str,
        checked: bool,
    ) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let language = match field {
            contract::TextField::Name if !checked => Ok(self.kept_name_language(Some(id))),
            _ if !checked => Ok(language.to_owned()),
            contract::TextField::Identifier => Ok(language.to_owned()),
            contract::TextField::Name => self.name_written_in(self.name_language(id), language),
            _ => self.written_in(language),
        };
        let language = match language {
            Ok(language) => language,
            Err(code) => return refused(code),
        };
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        let field = match field {
            contract::TextField::Identifier => commands::TextField::Identifier,
            contract::TextField::Name => commands::TextField::Name,
            contract::TextField::Statement => commands::TextField::Statement,
            contract::TextField::MultiplicityLabel => commands::TextField::MultiplicityLabel,
            contract::TextField::Participant => commands::TextField::Participant,
        };
        match open
            .session
            .set_text(&open.view, id, field, text, &language)
        {
            Ok(Some(record)) => self.changed(&record, None),
            Ok(None) => EditResult::Unchanged,
            Err(commands::AddError::Refused(refusal)) => refused(refusal.code()),
            Err(commands::AddError::Edit(error)) => not_made(&error),
        }
    }

    /// Says the text of the node `id`'s statement in `from` (a language tag
    /// as the file has it; empty for a text with none) is in `to` (#1307),
    /// one of the case's two languages ([`Core::edit_languages`]; else
    /// `AF-EDIT-127`), its words unchanged: one SACM edit and one undo step.
    /// Where `to` holds a text, `when_held` says whether it is refused
    /// (`AF-EDIT-135`), swapped or replaced. `AF-EDIT-134` when the
    /// statement holds no text in `from`; `Unchanged` when it is in `to`
    /// already.
    pub fn set_statement_language(
        &mut self,
        id: &str,
        from: &str,
        to: &str,
        when_held: contract::WhenHeld,
    ) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let to = match self.written_in(to) {
            Ok(to) => to,
            Err(code) => return refused(code),
        };
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        let when_held = convert::when_held(when_held);
        match open
            .session
            .set_statement_language(&open.view, id, from, &to, when_held)
        {
            Ok(Some(record)) => self.changed(&record, None),
            Ok(None) => EditResult::Unchanged,
            Err(commands::AddError::Refused(refusal)) => refused(refusal.code()),
            Err(commands::AddError::Edit(error)) => not_made(&error),
        }
    }

    /// Removes the text of the node `id`'s statement in `language` (a
    /// language tag as the file has it; empty for a text with none), the
    /// others kept (#1307): one SACM edit and one undo step. `AF-EDIT-134`
    /// when the statement holds no text in it. The last one removed leaves
    /// the node with no statement.
    pub fn remove_statement_text(&mut self, id: &str, language: &str) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        match open.session.remove_statement_text(&open.view, id, language) {
            Ok(Some(record)) => self.changed(&record, None),
            Ok(None) => EditResult::Unchanged,
            Err(commands::AddError::Refused(refusal)) => refused(refusal.code()),
            Err(commands::AddError::Edit(error)) => not_made(&error),
        }
    }

    /// Adds a description to the node `id` after its others, holding `text`
    /// in `language`, one of the case's two ([`Core::edit_languages`]; else
    /// `AF-EDIT-127`): a further description (W97, #1364), one SACM edit
    /// and one undo step. `AF-EDIT-137` where the node has no description,
    /// whose first is its statement; `Unchanged` for an empty text. Neither
    /// shell offers it, as a node has one description (#2017): only a
    /// proposal kept from before makes one, and the tests of those.
    pub fn add_description(&mut self, id: &str, text: &str, language: &str) -> EditResult {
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
        match open
            .session
            .add_description(&open.view, id, text, &language)
        {
            Ok(Some(record)) => self.changed(&record, None),
            Ok(None) => EditResult::Unchanged,
            Err(commands::AddError::Refused(refusal)) => refused(refusal.code()),
            Err(commands::AddError::Edit(error)) => not_made(&error),
        }
    }

    /// Sets the text in `language`, one of the case's two (else
    /// `AF-EDIT-127`), of the node `id`'s further description `key` to
    /// `text`, as a statement is written (W98, #1364): one SACM edit and
    /// one undo step. An empty text removes that language's, and the
    /// description with its last. `key` is the description's SACM id, as
    /// the details give it (`further_description_keys`): it names the
    /// description wherever an edit or an undo made meanwhile has moved
    /// it, so the edit is never made on another (review of #1376).
    /// `AF-EDIT-136` where `key` is no further description of the node now.
    pub fn set_description_text(
        &mut self,
        id: &str,
        key: &str,
        text: &str,
        language: &str,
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
        let Some(index) = further_place(open.session.document(), id, key) else {
            return refused(commands::Refusal::NoFurtherDescription.code());
        };
        match open
            .session
            .set_description_text(&open.view, id, index, text, &language)
        {
            Ok(Some(record)) => self.changed(&record, None),
            Ok(None) => EditResult::Unchanged,
            Err(commands::AddError::Refused(refusal)) => refused(refusal.code()),
            Err(commands::AddError::Edit(error)) => not_made(&error),
        }
    }

    /// Removes the node `id`'s further description `key`, its SACM id,
    /// with every language it holds (W99, #1364): one SACM edit and one
    /// undo step. `AF-EDIT-136` where `key` is no further description of
    /// the node now, as [`Core::set_description_text`] says.
    pub fn remove_description(&mut self, id: &str, key: &str) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        let Some(index) = further_place(open.session.document(), id, key) else {
            return refused(commands::Refusal::NoFurtherDescription.code());
        };
        match open.session.remove_description(&open.view, id, index) {
            Ok(Some(record)) => self.changed(&record, None),
            Ok(None) => EditResult::Unchanged,
            Err(commands::AddError::Refused(refusal)) => refused(refusal.code()),
            Err(commands::AddError::Edit(error)) => not_made(&error),
        }
    }

    /// Clears the away element `id`'s own identifier, name and statement
    /// (W95, #742), as the problem list of `revision` offered AF-GSN-015's
    /// repair: asked at another revision, it is refused (AF-EDIT-009). What
    /// the diagram draws, the cited element's text, stays; one undo step.
    /// `AF-EDIT-011` for anything but an away element; `Unchanged` when it
    /// gives none.
    pub fn clear_away_text(&mut self, id: &str, revision: u32) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        if revision != self.revision {
            return refused(OUT_OF_DATE);
        }
        match open.session.clear_away_text(&open.view, id) {
            Ok(Some(record)) => self.changed(&record, None),
            Ok(None) => EditResult::Unchanged,
            Err(commands::AddError::Refused(refusal)) => refused(refusal.code()),
            Err(commands::AddError::Edit(error)) => not_made(&error),
        }
    }

    /// W95 (#742), W62 (#1366): why accepting `ids`, one proposal or a
    /// chain, is refused when one of them clears the own text of an element
    /// that the view with the linked files read no longer draws away, or
    /// writes the own text of one it draws away, on what it is made on: the
    /// case for the first, and what the one before leaves for each after it
    /// (AU4). `None` when nothing of theirs clears or writes such a text.
    pub(crate) fn away_text_refused(&self, ids: &[String]) -> Option<&'static str> {
        let open = self.open.as_ref()?;
        if ids
            .iter()
            .all(|id| clears_away_text(open, id).is_empty() && !writes_own_text(open, id))
        {
            return None;
        }
        let case = open.case().document();
        // A stale one is refused as stale, which says why (SF6).
        let stale = |id: &String| {
            open.review.proposal(id).is_none_or(|proposal| {
                open.review.proposal_state(proposal, case) == af_review::ProposalState::Stale
            })
        };
        if ids.iter().any(stale) {
            return None;
        }
        // What each of the chain leaves: one the accept refuses on its own.
        let left = match ids {
            [_, .., last] => open.review.leaves(last, case, &self.fallback()).ok()?,
            _ => Vec::new(),
        };
        ids.iter().enumerate().find_map(|(index, id)| {
            let on = match index {
                0 => case,
                _ => &left.get(index - 1)?.1,
            };
            self.away_text_refused_on(open, id, on)
                .map(|(_, code)| code)
        })
    }

    /// W95 (#742), W62 (#1366): why proposal `id`, made on `on`, may not
    /// clear the own text it clears, or write the own text it writes, with
    /// the place of that step, from 0. An agent's `clearAwayText` was checked against the
    /// view with the linked files read when it was filed, and is made again
    /// from its record without them (`clear_away_text_recorded`); a linked
    /// file changed or not read since leaves the node drawn with its own
    /// text (AF-VIEW-026, AF-VIEW-027), which the proposal would delete.
    pub(crate) fn away_text_refused_on(
        &self,
        open: &Open,
        id: &str,
        on: &sacm::model::Document,
    ) -> Option<(usize, &'static str)> {
        let elements = clears_away_text(open, id);
        // W62 (#1366) only where a file is read: without one, the view with
        // the files read draws no away element the steps' view does not.
        let texts = open.linked.any_read() && writes_own_text(open, id);
        if elements.is_empty() && !texts {
            return None;
        }
        let view = open.linked.view(on, &open.reads);
        let cleared = elements.into_iter().find_map(|(index, element)| {
            on.get(element).and_then(|_| {
                af_gsn::commands::away_text_clearing(on, &view, element)
                    .err()
                    .map(|refusal| (index, refusal.code()))
            })
        });
        if cleared.is_some() || !texts {
            return cleared;
        }
        // W62 (#1366): its steps are made again without the linked files,
        // which draw an away element of one neutral (AF-VIEW-020), so a
        // text of its own is checked here, as `agent_propose` checks it: of
        // the node on what it is made on, and of the node it leaves, an
        // away element it adds among them, each as its command ran there.
        // One the steps no longer make is refused as the accept refuses it.
        let steps = &open.review.proposal(id)?.steps;
        #[cfg(test)]
        crate::W62_REMADE.with(|remade| remade.set(remade.get() + 1));
        let (made, _, run) = af_review::Review::made_run(on, steps, &self.fallback()).ok()?;
        let left = open.linked.view(made.document(), &open.reads);
        own_text_refused(on, &view, &left, &run)
    }
}
