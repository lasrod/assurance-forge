//! The changes of a node: added, worded, moved, joined, marked, removed.

use crate::Session;
use crate::command::Command;
use crate::record::ChangeRecord;
use af_gsn::ElementKind;
use af_gsn::commands::{
    self, AddError, Added, Challenged, ChildConnected, Connected, Line, Moved, Removed, Repaired,
    Target, TextField, TextSet,
};
use af_gsn::view::View;

impl Session {
    /// Adds an element of `kind` at `target`. `view` is the view of the
    /// document as it is now.
    ///
    /// # Errors
    ///
    /// What [`commands::add`] refuses; the document and the revision are then
    /// unchanged.
    pub fn add(
        &mut self,
        view: &View,
        target: Target<'_>,
        kind: ElementKind,
    ) -> Result<(Added, ChangeRecord), AddError> {
        self.add_in(view, target, kind, None)
    }

    /// [`Session::add`], with a top-level Goal going into the argument
    /// package `home`, the one whose diagram is shown (W9).
    ///
    /// # Errors
    ///
    /// As [`Session::add`].
    pub fn add_in(
        &mut self,
        view: &View,
        target: Target<'_>,
        kind: ElementKind,
        home: Option<&str>,
    ) -> Result<(Added, ChangeRecord), AddError> {
        let before = self.document.clone();
        let added = commands::add_in(&mut self.document, view, target, kind, home)?;
        let command = Command::Add {
            parent: match target {
                Target::Canvas => None,
                Target::Node(id) => Some(id.to_owned()),
            },
            kind,
            // The package a top-level Goal went into, as made.
            package: match target {
                Target::Canvas => af_gsn::view::argument_package_of(&self.document, &added.element),
                Target::Node(_) => None,
            },
        };
        let record = self.made(before, command, &added.mutation)?;
        Ok((added, record))
    }

    /// Sets the identifier, name or statement of the node `element` to
    /// `text`. `view` is the view of the document as it is now, made for
    /// `language`. `None` when the text was already that: nothing is recorded
    /// and there is nothing to undo.
    ///
    /// # Errors
    ///
    /// What [`commands::set_text`] refuses; the document and the revision are
    /// then unchanged.
    pub fn set_text(
        &mut self,
        view: &View,
        element: &str,
        field: TextField,
        text: &str,
        language: &str,
    ) -> Result<Option<ChangeRecord>, AddError> {
        let before = self.document.clone();
        let set = commands::set_text(&mut self.document, view, element, field, text, language)?;
        let TextSet::Changed(mutation) = set else {
            return Ok(None);
        };
        let command = Command::SetText {
            element: element.to_owned(),
            field,
            text: text.to_owned(),
            language: language.to_owned(),
        };
        Ok(Some(self.made(before, command, &mutation)?))
    }

    /// Says the text of the node `element`'s statement in `from` is in `to`
    /// (#1307), one undo step; `view` is the view of the document as it is
    /// now. `None` when it is in `to` already: nothing is recorded.
    ///
    /// # Errors
    ///
    /// What [`commands::set_statement_language`] refuses; the document and
    /// the revision are then unchanged.
    pub fn set_statement_language(
        &mut self,
        view: &View,
        element: &str,
        from: &str,
        to: &str,
        when_held: af_terms::text::WhenHeld,
    ) -> Result<Option<ChangeRecord>, AddError> {
        let before = self.document.clone();
        let set = commands::set_statement_language(
            &mut self.document,
            view,
            element,
            from,
            to,
            when_held,
        )?;
        let TextSet::Changed(mutation) = set else {
            return Ok(None);
        };
        let command = Command::SetStatementLanguage {
            element: element.to_owned(),
            from: from.to_owned(),
            to: to.to_owned(),
            when_held,
        };
        Ok(Some(self.made(before, command, &mutation)?))
    }

    /// Removes the text of the node `element`'s statement in `language`
    /// (#1307), one undo step.
    ///
    /// # Errors
    ///
    /// What [`commands::remove_statement_text`] refuses; the document and
    /// the revision are then unchanged.
    pub fn remove_statement_text(
        &mut self,
        view: &View,
        element: &str,
        language: &str,
    ) -> Result<Option<ChangeRecord>, AddError> {
        let before = self.document.clone();
        let set = commands::remove_statement_text(&mut self.document, view, element, language)?;
        let TextSet::Changed(mutation) = set else {
            return Ok(None);
        };
        let command = Command::RemoveStatementText {
            element: element.to_owned(),
            language: language.to_owned(),
        };
        Ok(Some(self.made(before, command, &mutation)?))
    }

    /// Adds a description holding `text` in `language` to the node
    /// `element` after its others (W97, #1364), one undo step. `None` for
    /// an empty text: nothing is recorded.
    ///
    /// # Errors
    ///
    /// What [`commands::add_description`] refuses; the document and the
    /// revision are then unchanged.
    pub fn add_description(
        &mut self,
        view: &View,
        element: &str,
        text: &str,
        language: &str,
    ) -> Result<Option<ChangeRecord>, AddError> {
        let before = self.document.clone();
        let set = commands::add_description(&mut self.document, view, element, text, language)?;
        let TextSet::Changed(mutation) = set else {
            return Ok(None);
        };
        let command = Command::AddDescription {
            element: element.to_owned(),
            text: text.to_owned(),
            language: language.to_owned(),
        };
        Ok(Some(self.made(before, command, &mutation)?))
    }

    /// Sets the text in `language` of the node `element`'s further
    /// description at `index` (W98, #1364), one undo step. `None` when it
    /// was that already: nothing is recorded.
    ///
    /// # Errors
    ///
    /// What [`commands::set_description_text`] refuses; the document and
    /// the revision are then unchanged.
    pub fn set_description_text(
        &mut self,
        view: &View,
        element: &str,
        index: usize,
        text: &str,
        language: &str,
    ) -> Result<Option<ChangeRecord>, AddError> {
        let before = self.document.clone();
        let set = commands::set_description_text(
            &mut self.document,
            view,
            element,
            index,
            text,
            language,
        )?;
        let TextSet::Changed(mutation) = set else {
            return Ok(None);
        };
        let command = Command::SetDescriptionText {
            element: element.to_owned(),
            index,
            text: text.to_owned(),
            language: language.to_owned(),
        };
        Ok(Some(self.made(before, command, &mutation)?))
    }

    /// Removes the node `element`'s further description at `index` (W99,
    /// #1364), one undo step.
    ///
    /// # Errors
    ///
    /// What [`commands::remove_description`] refuses; the document and the
    /// revision are then unchanged.
    pub fn remove_description(
        &mut self,
        view: &View,
        element: &str,
        index: usize,
    ) -> Result<Option<ChangeRecord>, AddError> {
        let before = self.document.clone();
        let set = commands::remove_description(&mut self.document, view, element, index)?;
        let TextSet::Changed(mutation) = set else {
            return Ok(None);
        };
        let command = Command::RemoveDescription {
            element: element.to_owned(),
            index,
        };
        Ok(Some(self.made(before, command, &mutation)?))
    }

    /// Clears the away element `element`'s own identifier, name and
    /// statement (W95, #742), one undo step. `None` when it gives none:
    /// nothing is recorded.
    ///
    /// # Errors
    ///
    /// What [`commands::clear_away_text`] refuses; the document and the
    /// revision are then unchanged.
    pub fn clear_away_text(
        &mut self,
        view: &View,
        element: &str,
    ) -> Result<Option<ChangeRecord>, AddError> {
        self.cleared_away_text(view, element, false)
    }

    /// [`Session::clear_away_text`], `recorded` as
    /// [`commands::clear_away_text_recorded`] takes it.
    pub(crate) fn cleared_away_text(
        &mut self,
        view: &View,
        element: &str,
        recorded: bool,
    ) -> Result<Option<ChangeRecord>, AddError> {
        let before = self.document.clone();
        let set = if recorded {
            commands::clear_away_text_recorded(&mut self.document, view, element)?
        } else {
            commands::clear_away_text(&mut self.document, view, element)?
        };
        let TextSet::Changed(mutation) = set else {
            return Ok(None);
        };
        let command = Command::ClearAwayText {
            element: element.to_owned(),
        };
        Ok(Some(self.made(before, command, &mutation)?))
    }

    /// Tags each text of the case that has no language with `language`
    /// (W92, #1195), one undo step. `None` when no text was tagged.
    ///
    /// # Errors
    ///
    /// What [`commands::tag_untagged`] refuses; the document and the
    /// revision are then unchanged.
    pub fn tag_untagged(&mut self, language: &str) -> Result<Option<ChangeRecord>, AddError> {
        let before = self.document.clone();
        let set = commands::tag_untagged(&mut self.document, language)?;
        let TextSet::Changed(mutation) = set else {
            return Ok(None);
        };
        let command = Command::TagUntagged {
            language: language.to_owned(),
        };
        Ok(Some(self.made(before, command, &mutation)?))
    }

    /// Removes the node `element` and what goes with it. `view` is the view
    /// of the document as it is now.
    ///
    /// # Errors
    ///
    /// What [`commands::remove`] refuses; the document and the revision are
    /// then unchanged.
    pub fn remove(
        &mut self,
        view: &View,
        element: &str,
    ) -> Result<(Removed, ChangeRecord), AddError> {
        let before = self.document.clone();
        let removed = commands::remove(&mut self.document, view, element)?;
        let command = Command::Remove {
            element: element.to_owned(),
        };
        let record = self.made(before, command, &removed.mutation)?;
        Ok((removed, record))
    }

    /// Moves the node `element`, with what is under it, to `target`. `view`
    /// is the view of the document as it is now.
    ///
    /// # Errors
    ///
    /// What [`commands::move_node`] refuses; the document and the revision
    /// are then unchanged.
    pub fn move_node(
        &mut self,
        view: &View,
        element: &str,
        target: Target<'_>,
    ) -> Result<(Moved, ChangeRecord), AddError> {
        let before = self.document.clone();
        let moved = commands::move_node(&mut self.document, view, element, target)?;
        let command = Command::Move {
            element: element.to_owned(),
            to: match target {
                Target::Canvas => None,
                Target::Node(id) => Some(id.to_owned()),
            },
        };
        let record = self.made(before, command, &moved.mutation)?;
        Ok((moved, record))
    }

    /// Moves the node `element`, with what is under it only through it,
    /// into the module `module` (W105, #1359), one undo step. `view` is the
    /// whole case's view of the document as it is now.
    ///
    /// # Errors
    ///
    /// What [`commands::move_to_module`] refuses; the document and the
    /// revision are then unchanged.
    pub fn move_to_module(
        &mut self,
        view: &View,
        element: &str,
        module: &str,
    ) -> Result<(commands::MovedToModule, ChangeRecord), AddError> {
        let before = self.document.clone();
        let moved = commands::move_to_module(&mut self.document, view, element, module)?;
        let command = Command::MoveToModule {
            element: element.to_owned(),
            module: module.to_owned(),
        };
        let record = self.made(before, command, &moved.mutation)?;
        Ok((moved, record))
    }

    /// Gives the node `element` another parent, the node `to` (W47 to W50),
    /// as one command. `view` is the view of the document as it is now.
    ///
    /// # Errors
    ///
    /// What [`commands::connect_node`] refuses; the document and the
    /// revision are then unchanged.
    pub fn connect_node(
        &mut self,
        view: &View,
        element: &str,
        to: &str,
    ) -> Result<(Connected, ChangeRecord), AddError> {
        self.connect_node_as(view, element, to, None)
    }

    /// [`Session::connect_node`], as context or by support as `as_context`
    /// says, where the node takes either line (W47, #1324).
    ///
    /// # Errors
    ///
    /// What [`commands::connect_node_as`] refuses; the document and the
    /// revision are then unchanged.
    pub fn connect_node_as(
        &mut self,
        view: &View,
        element: &str,
        to: &str,
        as_context: Option<bool>,
    ) -> Result<(Connected, ChangeRecord), AddError> {
        let before = self.document.clone();
        let connected =
            commands::connect_node_as(&mut self.document, view, element, to, as_context)?;
        let command = Command::Connect {
            element: element.to_owned(),
            to: to.to_owned(),
            as_context: connected.as_context,
        };
        let record = self.made(before, command, &connected.mutation)?;
        Ok((connected, record))
    }

    /// Connects the node `child` under the node `parent`, from the parent
    /// (W96), as one command: by itself, or by an away element of the
    /// parent's module citing it, reused or made. `view` is the whole
    /// case's view of the document as it is now.
    ///
    /// # Errors
    ///
    /// What [`commands::connect_child`] refuses; the document and the
    /// revision are then unchanged.
    pub fn connect_child(
        &mut self,
        view: &View,
        parent: &str,
        child: &str,
        as_context: Option<bool>,
    ) -> Result<(ChildConnected, ChangeRecord), AddError> {
        let before = self.document.clone();
        let connected =
            commands::connect_child(&mut self.document, view, parent, child, as_context)?;
        let command = Command::ConnectChild {
            parent: parent.to_owned(),
            child: child.to_owned(),
            as_context: connected.as_context,
        };
        let mut record = self.made(before, command, &connected.mutation)?;
        // The element connected is given first, made or reused (#1324): a
        // later command's name for it means the away element either way,
        // and a reuse gives as many ids as a new one, the line after it.
        let element = connected.element.clone();
        let given: Vec<String> = std::iter::once(element.clone())
            .chain(record.given.iter().filter(|id| **id != element).cloned())
            .collect();
        record.given.clone_from(&given);
        // Each copy the command keeps: its record, and undo's, which a
        // proposal's steps and redo read.
        if let Some(kept) = self.undo.last_mut() {
            kept.record.given.clone_from(&given);
        }
        if let Some(kept) = self.records.last_mut() {
            kept.given = given;
        }
        Ok((connected, record))
    }

    /// Moves the challenge the node `element` makes onto `line`, one line of
    /// a relationship (W32), as one command.
    ///
    /// # Errors
    ///
    /// What [`commands::move_challenge`] refuses; the document and the
    /// revision are then unchanged.
    pub fn move_to_line(
        &mut self,
        view: &View,
        element: &str,
        relationship: &str,
        from: &str,
        to: &str,
    ) -> Result<(Moved, ChangeRecord), AddError> {
        let before = self.document.clone();
        let line = Challenged::Line {
            relationship,
            from,
            to,
        };
        let moved = commands::move_challenge(&mut self.document, view, element, line)?;
        let command = Command::MoveToLine {
            element: element.to_owned(),
            relationship: relationship.to_owned(),
            from: from.to_owned(),
            to: to.to_owned(),
        };
        let record = self.made(before, command, &moved.mutation)?;
        Ok((moved, record))
    }

    /// Marks the Goal or Strategy `element` undeveloped, or clears the mark. `None` when
    /// it was that already.
    ///
    /// # Errors
    ///
    /// What [`commands::set_undeveloped`] refuses; the document and the
    /// revision are then unchanged.
    pub fn set_undeveloped(
        &mut self,
        view: &View,
        element: &str,
        undeveloped: bool,
    ) -> Result<Option<ChangeRecord>, AddError> {
        let before = self.document.clone();
        let set = commands::set_undeveloped(&mut self.document, view, element, undeveloped)?;
        let TextSet::Changed(mutation) = set else {
            return Ok(None);
        };
        let command = Command::SetUndeveloped {
            element: element.to_owned(),
            undeveloped,
        };
        Ok(Some(self.made(before, command, &mutation)?))
    }

    /// Marks the node `element` uninstantiated, or clears the mark (W54).
    /// `None` when it was that already.
    ///
    /// # Errors
    ///
    /// What [`commands::set_uninstantiated`] refuses; the document and the
    /// revision are then unchanged.
    pub fn set_uninstantiated(
        &mut self,
        view: &View,
        element: &str,
        uninstantiated: bool,
    ) -> Result<Option<ChangeRecord>, AddError> {
        let before = self.document.clone();
        let set = commands::set_uninstantiated(&mut self.document, view, element, uninstantiated)?;
        let TextSet::Changed(mutation) = set else {
            return Ok(None);
        };
        let command = Command::SetUninstantiated {
            element: element.to_owned(),
            uninstantiated,
        };
        Ok(Some(self.made(before, command, &mutation)?))
    }

    /// Makes the node `element` public, or clears the mark, in `module`,
    /// or in its own module with none named (W67, W107). `None` when it was
    /// that already.
    ///
    /// # Errors
    ///
    /// What [`commands::set_public_in`] refuses; the document and the
    /// revision are then unchanged.
    pub fn set_public(
        &mut self,
        view: &View,
        element: &str,
        public: bool,
        module: Option<&str>,
    ) -> Result<Option<ChangeRecord>, AddError> {
        let before = self.document.clone();
        let set = commands::set_public_in(&mut self.document, view, element, public, module)?;
        let TextSet::Changed(mutation) = set else {
            return Ok(None);
        };
        let command = Command::SetPublic {
            element: element.to_owned(),
            public,
            module: module.map(str::to_owned),
        };
        Ok(Some(self.made(before, command, &mutation)?))
    }

    /// Marks the Goal `element` to be supported by contract, or clears the
    /// mark (W70). `None` when it was that already.
    ///
    /// # Errors
    ///
    /// What [`commands::set_supported_by_contract`] refuses; the document
    /// and the revision are then unchanged.
    pub fn set_supported_by_contract(
        &mut self,
        view: &View,
        element: &str,
        supported_by_contract: bool,
    ) -> Result<Option<ChangeRecord>, AddError> {
        let before = self.document.clone();
        let set = commands::set_supported_by_contract(
            &mut self.document,
            view,
            element,
            supported_by_contract,
        )?;
        let TextSet::Changed(mutation) = set else {
            return Ok(None);
        };
        let command = Command::SetSupportedByContract {
            element: element.to_owned(),
            supported_by_contract,
        };
        Ok(Some(self.made(before, command, &mutation)?))
    }

    /// Marks the node or line `at` defeated, or clears its defeat (W87,
    /// W88). `None` when it was that already.
    ///
    /// # Errors
    ///
    /// What [`commands::set_defeated`] refuses; the document and the
    /// revision are then unchanged.
    pub fn set_defeated(
        &mut self,
        view: &View,
        at: Challenged<'_>,
        defeated: bool,
    ) -> Result<Option<ChangeRecord>, AddError> {
        let before = self.document.clone();
        let set = commands::set_defeated(&mut self.document, view, at, defeated)?;
        let TextSet::Changed(mutation) = set else {
            return Ok(None);
        };
        let (id, line) = match at {
            Challenged::Node(id) => (id, None),
            Challenged::Line {
                relationship,
                from,
                to,
            } => (relationship, Some((from.to_owned(), to.to_owned()))),
        };
        let command = Command::SetDefeated {
            at: id.to_owned(),
            line,
            defeated,
        };
        Ok(Some(self.made(before, command, &mutation)?))
    }

    /// Sets the declaration of the relationship `relationship` back to
    /// `asserted` (W89). `None` when it was that already.
    ///
    /// # Errors
    ///
    /// What [`commands::clear_declaration`] refuses; the document and the
    /// revision are then unchanged.
    pub fn clear_declaration(
        &mut self,
        view: &View,
        relationship: &str,
    ) -> Result<Option<ChangeRecord>, AddError> {
        let before = self.document.clone();
        let set = commands::clear_declaration(&mut self.document, view, relationship)?;
        let TextSet::Changed(mutation) = set else {
            return Ok(None);
        };
        let command = Command::ClearDeclaration {
            relationship: relationship.to_owned(),
        };
        Ok(Some(self.made(before, command, &mutation)?))
    }

    /// Joins the node `element` by context in place of the support line
    /// that `relationship` draws.
    ///
    /// # Errors
    ///
    /// What [`commands::repair_join`] refuses; the document and the revision
    /// are then unchanged.
    pub fn repair_join(
        &mut self,
        view: &View,
        element: &str,
        relationship: &str,
    ) -> Result<(Repaired, ChangeRecord), AddError> {
        let before = self.document.clone();
        let repaired = commands::repair_join(&mut self.document, view, element, relationship)?;
        let command = Command::RepairJoin {
            element: element.to_owned(),
            relationship: relationship.to_owned(),
        };
        let record = self.made(before, command, &repaired.mutation)?;
        Ok((repaired, record))
    }

    /// Removes `line`, the nodes at its ends staying (W37). `view` is the
    /// view of the document as it is now.
    ///
    /// # Errors
    ///
    /// What [`commands::remove_line`] refuses; the document and the revision
    /// are then unchanged.
    pub fn remove_line(&mut self, view: &View, line: Line<'_>) -> Result<ChangeRecord, AddError> {
        let before = self.document.clone();
        let removed = commands::remove_line(&mut self.document, view, line)?;
        let command = Command::RemoveLine {
            relationship: line.relationship.to_owned(),
            from: line.from.to_owned(),
            to: line.to.to_owned(),
        };
        Ok(self.made(before, command, &removed.mutation)?)
    }

    /// Renumbers the nodes `elements`, which share one identifier, the first
    /// keeping it (W38). `view` is the view of the document as it is now.
    ///
    /// # Errors
    ///
    /// What [`commands::renumber`] refuses; the document and the revision
    /// are then unchanged.
    pub fn renumber(&mut self, view: &View, elements: &[String]) -> Result<ChangeRecord, AddError> {
        let before = self.document.clone();
        let renumbered = commands::renumber(&mut self.document, view, elements)?;
        let command = Command::Renumber {
            elements: elements.to_vec(),
        };
        Ok(self.made(before, command, &renumbered.mutation)?)
    }

    /// Makes the Strategy `element` the reasoning of the one relationship
    /// above it (W39). `view` is the view of the document as it is now.
    ///
    /// # Errors
    ///
    /// What [`commands::fold_strategy`] refuses; the document and the
    /// revision are then unchanged.
    pub fn fold_strategy(&mut self, view: &View, element: &str) -> Result<ChangeRecord, AddError> {
        let before = self.document.clone();
        let folded = commands::fold_strategy(&mut self.document, view, element)?;
        let command = Command::FoldStrategy {
            element: element.to_owned(),
        };
        Ok(self.made(before, command, &folded.mutation)?)
    }
}
