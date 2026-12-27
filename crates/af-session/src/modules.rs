//! The changes of the case's packages: its modules, their contracts, and the
//! away elements that reach from one to another.

use crate::Session;
use crate::command::Command;
use crate::record::ChangeRecord;
use af_gsn::commands::{self, AddError, Added, TextSet};
use af_gsn::view::View;
use af_gsn::{ElementKind, view as gsn_view};
use sacm::model::Document;

impl Session {
    /// Adds an empty argument package named `name` beside `beside` (W57).
    /// The record's first created id is the package; it holds the name as
    /// written, without the space around it.
    ///
    /// # Errors
    ///
    /// What [`commands::add_module`] refuses; the document and the revision
    /// are then unchanged.
    pub fn add_module(
        &mut self,
        beside: Option<&str>,
        name: &str,
    ) -> Result<(Added, ChangeRecord), AddError> {
        let before = self.document.clone();
        let added = commands::add_module(&mut self.document, beside, name)?;
        let command = Command::AddModule {
            beside: beside.map(str::to_owned),
            name: name.trim().to_owned(),
        };
        let record = self.made(before, command, &added.mutation)?;
        Ok((added, record))
    }

    /// Adds an empty argument package named `name` inside the argument
    /// package `inside` (W57, MX21 a). The record's first created id is the
    /// package; it holds the name as written, without the space around it.
    ///
    /// # Errors
    ///
    /// What [`commands::add_module_inside`] refuses; the document and the
    /// revision are then unchanged.
    pub fn add_module_inside(
        &mut self,
        inside: &str,
        name: &str,
    ) -> Result<(Added, ChangeRecord), AddError> {
        let before = self.document.clone();
        let added = commands::add_module_inside(&mut self.document, inside, name)?;
        let command = Command::AddModuleInside {
            inside: inside.to_owned(),
            name: name.trim().to_owned(),
        };
        let record = self.made(before, command, &added.mutation)?;
        Ok((added, record))
    }

    /// Renames the argument package `element` (W58). `None` when it was
    /// named that already.
    ///
    /// # Errors
    ///
    /// What [`commands::rename_module`] refuses; the document and the
    /// revision are then unchanged.
    pub fn rename_module(
        &mut self,
        element: &str,
        name: &str,
    ) -> Result<Option<ChangeRecord>, AddError> {
        let before = self.document.clone();
        let set = commands::rename_module(&mut self.document, element, name)?;
        let TextSet::Changed(mutation) = set else {
            return Ok(None);
        };
        let command = Command::RenameModule {
            element: element.to_owned(),
            name: name.trim().to_owned(),
        };
        Ok(Some(self.made(before, command, &mutation)?))
    }

    /// Sets the name of the case's package `element` (W93), in `language`
    /// when one is given (LG6), its own kept when none is. `None` when it
    /// was named that already.
    ///
    /// # Errors
    ///
    /// What [`commands::set_case_name`] refuses; the document and the
    /// revision are then unchanged.
    pub fn set_case_name(
        &mut self,
        element: &str,
        name: &str,
        language: Option<&str>,
    ) -> Result<Option<ChangeRecord>, AddError> {
        let before = self.document.clone();
        let set = commands::set_case_name(&mut self.document, element, name, language)?;
        let TextSet::Changed(mutation) = set else {
            return Ok(None);
        };
        let command = Command::SetCaseName {
            element: element.to_owned(),
            name: name.trim().to_owned(),
            language: language.map(str::to_owned),
        };
        Ok(Some(self.made(before, command, &mutation)?))
    }

    /// Sets the description of the module, contract module or case
    /// `element` to `text` in `language` (W102, #1358), one undo step.
    /// `None` when it said that already: nothing is recorded.
    ///
    /// # Errors
    ///
    /// What [`commands::set_package_description`] refuses; the document
    /// and the revision are then unchanged.
    pub fn set_package_description(
        &mut self,
        element: &str,
        text: &str,
        language: &str,
    ) -> Result<Option<ChangeRecord>, AddError> {
        let before = self.document.clone();
        let set = commands::set_package_description(&mut self.document, element, text, language)?;
        let TextSet::Changed(mutation) = set else {
            return Ok(None);
        };
        let command = Command::SetPackageDescription {
            element: element.to_owned(),
            text: text.to_owned(),
            language: language.to_owned(),
        };
        Ok(Some(self.made(before, command, &mutation)?))
    }

    /// Adds an away element of `kind` under the node `parent`, citing
    /// `cites` (W60 to W62), where `view` is the whole case's view of the
    /// document as it is. The record's first created id is the away
    /// element's, unless it took a Strategy's held place (W3).
    ///
    /// # Errors
    ///
    /// What [`commands::add_away`] refuses; the document and the revision
    /// are then unchanged.
    pub fn add_away(
        &mut self,
        view: &View,
        parent: &str,
        kind: ElementKind,
        cites: &str,
        as_context: bool,
    ) -> Result<(Added, ChangeRecord), AddError> {
        self.add_away_linked(
            view,
            &gsn_view::Linked::default(),
            parent,
            kind,
            cites,
            as_context,
            None,
        )
    }

    /// [`Session::add_away`], where `cites` may name an element of a linked
    /// file read, `linked`, qualified as `part#id`: the away element cites
    /// it by `href` (module files plan SF4), as one command undo takes back.
    /// In a contract module it cites the element through the interface of
    /// the participant `module`, when one is named (W72, #1771).
    ///
    /// # Errors
    ///
    /// What [`commands::add_away_linked`] refuses; the document and the
    /// revision are then unchanged.
    #[allow(clippy::too_many_arguments)]
    pub fn add_away_linked(
        &mut self,
        view: &View,
        linked: &gsn_view::Linked<'_>,
        parent: &str,
        kind: ElementKind,
        cites: &str,
        as_context: bool,
        module: Option<&str>,
    ) -> Result<(Added, ChangeRecord), AddError> {
        let before = self.document.clone();
        let module = module.filter(|_| commands::adds_in_contract(&before, view, parent));
        let added = commands::add_away_linked(
            &mut self.document,
            view,
            linked,
            parent,
            kind,
            cites,
            as_context,
            module,
        )?;
        self.away_made(before, added, parent, kind, cites, as_context, module)
    }

    /// [`Session::add_away`] made again from its record: a qualified
    /// `cites` into a file the case cites is cited by that `href` again,
    /// without the file (SF4; [`commands::add_away_recorded`]).
    ///
    /// # Errors
    ///
    /// What [`commands::add_away_recorded`] refuses; the document and the
    /// revision are then unchanged.
    pub fn add_away_recorded(
        &mut self,
        view: &View,
        parent: &str,
        kind: ElementKind,
        cites: &str,
        as_context: bool,
        module: Option<&str>,
    ) -> Result<(Added, ChangeRecord), AddError> {
        let before = self.document.clone();
        let module = module.filter(|_| commands::adds_in_contract(&before, view, parent));
        let added = commands::add_away_recorded(
            &mut self.document,
            view,
            parent,
            kind,
            cites,
            as_context,
            module,
        )?;
        self.away_made(before, added, parent, kind, cites, as_context, module)
    }

    #[allow(clippy::too_many_arguments)]
    fn away_made(
        &mut self,
        before: Document,
        added: Added,
        parent: &str,
        kind: ElementKind,
        cites: &str,
        as_context: bool,
        module: Option<&str>,
    ) -> Result<(Added, ChangeRecord), AddError> {
        let command = Command::AddAway {
            parent: parent.to_owned(),
            kind,
            cites: cites.to_owned(),
            as_context: as_context && kind == ElementKind::Goal,
            module: module.map(str::to_owned),
        };
        let record = self.made(before, command, &added.mutation)?;
        Ok((added, record))
    }

    /// Adds a module reference under the node `parent`, naming the argument
    /// package `module`, where `view` is the whole case's view of the
    /// document as it is (W68).
    ///
    /// # Errors
    ///
    /// What [`commands::add_module_reference`] refuses; the document and
    /// the revision are then unchanged.
    pub fn add_module_reference(
        &mut self,
        view: &View,
        parent: &str,
        module: &str,
        as_context: bool,
    ) -> Result<(Added, ChangeRecord), AddError> {
        let before = self.document.clone();
        let added =
            commands::add_module_reference(&mut self.document, view, parent, module, as_context)?;
        let command = Command::AddModuleReference {
            parent: parent.to_owned(),
            module: module.to_owned(),
            as_context,
        };
        let record = self.made(before, command, &added.mutation)?;
        Ok((added, record))
    }

    /// Makes a contract module named `name` relating the argument packages
    /// `participants` (W71). The record's first created id is the binding;
    /// it holds the name as written, without the space around it.
    ///
    /// # Errors
    ///
    /// What [`commands::add_contract_module`] refuses; the document and the
    /// revision are then unchanged.
    pub fn add_contract_module(
        &mut self,
        name: &str,
        participants: &[String],
    ) -> Result<(Added, ChangeRecord), AddError> {
        let before = self.document.clone();
        let modules: Vec<&str> = participants.iter().map(String::as_str).collect();
        let added = commands::add_contract_module(&mut self.document, name, &modules)?;
        let command = Command::AddContractModule {
            name: name.trim().to_owned(),
            participants: participants.to_vec(),
        };
        let record = self.made(before, command, &added.mutation)?;
        Ok((added, record))
    }

    /// Removes the argument package `element` (W59).
    ///
    /// # Errors
    ///
    /// What [`commands::remove_module`] refuses; the document and the
    /// revision are then unchanged.
    pub fn remove_module(&mut self, element: &str) -> Result<ChangeRecord, AddError> {
        let before = self.document.clone();
        let mutation = commands::remove_module(&mut self.document, element)?;
        let command = Command::RemoveModule {
            element: element.to_owned(),
        };
        Ok(self.made(before, command, &mutation)?)
    }
}
