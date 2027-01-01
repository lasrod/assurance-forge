//! The changes of the case's modules and contracts, and what a contract holds.

use crate::contract::{self, EditResult};
use crate::refusals::{NOTHING_OPEN, OUT_OF_DATE, not_made, refused};
use crate::{Core, convert};
use af_gsn::commands;

impl Core {
    /// Adds a module reference under the node `parent`, naming the argument
    /// package `module` (W68): in support of a Goal, by evidence, or as
    /// context of a Goal or a Strategy when `as_context`. `revision` is the
    /// one the add menu was made for: another is refused (AF-EDIT-009). The
    /// reference is the element answered.
    pub fn add_module_reference(
        &mut self,
        parent: &str,
        module: &str,
        as_context: bool,
        revision: u32,
    ) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        if revision != self.revision {
            return refused(OUT_OF_DATE);
        }
        match open
            .session
            .add_module_reference(&open.view, parent, module, as_context)
        {
            Ok((added, record)) => self.changed(&record, Some(added.element)),
            Err(commands::AddError::Refused(refusal)) => refused(refusal.code()),
            Err(commands::AddError::Edit(error)) => not_made(&error),
        }
    }

    /// Adds an empty argument package named `name` beside the argument
    /// package `beside`, or where W57 puts one when it is `None`. The
    /// package made is the element answered, which the interface then shows.
    pub fn add_module(&mut self, beside: Option<&str>, name: &str) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        match open.session.add_module(beside, name) {
            Ok((added, record)) => self.changed(&record, Some(added.element)),
            Err(commands::AddError::Refused(refusal)) => refused(refusal.code()),
            Err(commands::AddError::Edit(error)) => not_made(&error),
        }
    }

    /// Adds an empty argument package named `name` inside the argument
    /// package `inside`, which then holds modules (W57, MX21 a). The
    /// package made is the element answered, which the interface then
    /// shows.
    pub fn add_module_inside(&mut self, inside: &str, name: &str) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        match open.session.add_module_inside(inside, name) {
            Ok((added, record)) => self.changed(&record, Some(added.element)),
            Err(commands::AddError::Refused(refusal)) => refused(refusal.code()),
            Err(commands::AddError::Edit(error)) => not_made(&error),
        }
    }

    /// The modules a new contract module may relate (W71), each with why
    /// it cannot when it has no interface or several. `None` when nothing
    /// is open.
    pub fn contract_participants(&self) -> Option<contract::ContractParticipants> {
        let open = self.open.as_ref()?;
        Some(contract::ContractParticipants {
            revision: self.revision,
            modules: commands::contract_participants(open.session.document())
                .into_iter()
                .map(|participant| contract::ContractParticipant {
                    id: participant.package,
                    identifier: participant.identifier,
                    refusal: participant.refusal.map(|refusal| refusal.code().to_owned()),
                })
                .collect(),
        })
    }

    /// The contract table of the contract module `id` (GSN v3 Table 2:9-1;
    /// contracts plan CA14), derived from the case as it is; `None` when
    /// nothing is open or `id` is no contract module the view draws.
    pub fn contract_table(&self, id: &str) -> Option<contract::ContractTable> {
        let open = self.open.as_ref()?;
        let table =
            af_gsn::contract_table::contract_table(open.session.document(), &open.view, id)?;
        Some(convert::contract_table(table, self.revision))
    }

    /// Makes a contract module named `name` relating the argument packages
    /// `participants`, through their interfaces (W71). The binding made is
    /// the element answered, which the interface then shows.
    pub fn add_contract_module(&mut self, name: &str, participants: &[String]) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        match open.session.add_contract_module(name, participants) {
            Ok((added, record)) => self.changed(&record, Some(added.element)),
            Err(commands::AddError::Refused(refusal)) => refused(refusal.code()),
            Err(commands::AddError::Edit(error)) => not_made(&error),
        }
    }

    /// Renames the argument package or contract module `id` (W58, W73).
    /// `Unchanged` when it was named that already.
    pub fn rename_module(&mut self, id: &str, name: &str) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        match open.session.rename_module(id, name) {
            Ok(Some(record)) => self.changed(&record, None),
            Ok(None) => EditResult::Unchanged,
            Err(commands::AddError::Refused(refusal)) => refused(refusal.code()),
            Err(commands::AddError::Edit(error)) => not_made(&error),
        }
    }

    /// Sets the name of the case's package `id` (W93), as the Case Explorer
    /// of `revision` offered it: one asked for at another revision is
    /// refused (AF-EDIT-009). In `language` when one is given (LG6):
    /// English, the case's second language, or the one the name has (empty
    /// for none; else `AF-EDIT-127`), which the name then takes; with none,
    /// its own kept. `Unchanged` when it was named that already.
    pub fn set_case_name(
        &mut self,
        id: &str,
        name: &str,
        language: Option<&str>,
        revision: u32,
    ) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        if self.open.is_none() {
            return refused(NOTHING_OPEN);
        }
        if revision != self.revision {
            return refused(OUT_OF_DATE);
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
        match open.session.set_case_name(id, name, language.as_deref()) {
            Ok(Some(record)) => self.changed(&record, None),
            Ok(None) => EditResult::Unchanged,
            Err(commands::AddError::Refused(refusal)) => refused(refusal.code()),
            Err(commands::AddError::Edit(error)) => not_made(&error),
        }
    }

    /// Sets the description of the module, contract module or case `id`
    /// to `text` in `language`, one of the case's two
    /// ([`Core::edit_languages`]; else `AF-EDIT-127`), as a statement is
    /// written (W102, #1358): one SACM edit and one undo step. An empty
    /// text removes that language's, and the description with its last.
    /// `AF-EDIT-139` for any other element; `Unchanged` when it says that
    /// already.
    pub fn set_package_description(&mut self, id: &str, text: &str, language: &str) -> EditResult {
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
        match open.session.set_package_description(id, text, &language) {
            Ok(Some(record)) => self.changed(&record, None),
            Ok(None) => EditResult::Unchanged,
            Err(commands::AddError::Refused(refusal)) => refused(refusal.code()),
            Err(commands::AddError::Edit(error)) => not_made(&error),
        }
    }

    /// Removes the argument package or contract module `id` (W59, W73), as
    /// the Case Explorer of
    /// `revision` offered it: one asked for at another revision is refused
    /// (AF-EDIT-009). Shown, the whole case is shown after it.
    pub fn remove_module(&mut self, id: &str, revision: u32) -> EditResult {
        if let Some(refused) = self.read_only_refusal() {
            return refused;
        }
        let Some(open) = self.open.as_mut() else {
            return refused(NOTHING_OPEN);
        };
        if revision != self.revision {
            return refused(OUT_OF_DATE);
        }
        match open.session.remove_module(id) {
            Ok(record) => self.changed(&record, None),
            Err(commands::AddError::Refused(refusal)) => refused(refusal.code()),
            Err(commands::AddError::Edit(error)) => not_made(&error),
        }
    }
}
