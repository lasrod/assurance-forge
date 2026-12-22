//! What a command did: its record, the step a later command of a list names,
//! and which elements it touched.

use crate::Origin;
use crate::command::Command;
use sacm::model::Document;

/// One command of a list made again: the command, and the ids it created
/// that a later command may name, its record's [`ChangeRecord::given`].
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Step {
    pub command: Command,
    pub created: Vec<String>,
}

/// One accepted command: what it was and what it changed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChangeRecord {
    /// The revision the command made.
    pub revision: u32,
    pub command: Command,
    /// The SACM ids it created, changed and deleted.
    pub created: Vec<String>,
    pub changed: Vec<String>,
    pub deleted: Vec<String>,
    /// What it gives a later command of a list to name, a [`Step`]'s
    /// `created`: the ids it created, in libSACM's order, but a placeholder
    /// that holds a Strategy's place for its first Goal (W2), which the view
    /// does not draw (R16), and its tag; and first, a placeholder that became
    /// a node (W3). So an Add Strategy gives its placeholder to the Add Goal
    /// that takes it, and a Goal added under a Strategy gives its Claim
    /// either way (issue #669). A use of a pattern gives none of what the
    /// copy holds, and last the copy, the pattern package it made or took
    /// (TP14; #881).
    pub given: Vec<String>,
    pub origin: Origin,
}

impl ChangeRecord {
    /// The ids of this record that the ids `step` gives stand for, in
    /// order: [`ChangeRecord::given`], or for a step recorded before a
    /// placeholder was given by the Goal that takes it, the ids it created,
    /// which it then gave. `None` when neither is as many.
    pub fn pairing(&self, step: &[String]) -> Option<&[String]> {
        if self.given.len() == step.len() {
            Some(&self.given)
        } else if self.created.len() == step.len() {
            Some(&self.created)
        } else {
            None
        }
    }

    /// Whether `step`, the ids a use of a pattern gave when it was
    /// recorded, cannot be paired with this record of it made again in
    /// `document` (#881): its last id, which stands for the copy as this
    /// record's last does, names in `document` what is no pattern package.
    /// A use recorded before it gave its copy, which made one element more
    /// then than now (a statement its Goal has since), is as many, and
    /// would pair each id with the next one's element.
    pub fn misses_copy(&self, document: &Document, step: &[String]) -> bool {
        matches!(self.command, Command::UsePattern { .. })
            && step.last().is_some_and(|last| {
                document.get(last).is_some()
                    && af_terms::scope::pattern_package_id(document, last).as_deref()
                        != Some(last.as_str())
            })
    }
}

/// What one command's batches created, changed and deleted, each id once:
/// one changed after it was created is created.
pub(crate) struct Touched {
    pub(crate) created: Vec<sacm::model::ElementId>,
    pub(crate) changed: Vec<sacm::model::ElementId>,
    pub(crate) deleted: Vec<sacm::model::ElementId>,
}

impl Touched {
    pub(crate) fn of(mutation: &sacm::edit::BatchMutation) -> Self {
        Self {
            created: mutation.created_ids().to_vec(),
            changed: mutation.changed_ids().to_vec(),
            deleted: mutation.deleted_ids().to_vec(),
        }
    }

    /// With what the later batch `mutation` touched.
    pub(crate) fn and(&mut self, mutation: &sacm::edit::BatchMutation) {
        for id in mutation.created_ids() {
            if !self.created.contains(id) {
                self.created.push(id.clone());
            }
        }
        for id in mutation.changed_ids() {
            if !self.created.contains(id) && !self.changed.contains(id) {
                self.changed.push(id.clone());
            }
        }
        for id in mutation.deleted_ids() {
            self.changed.retain(|each| each != id);
            // Made and taken away in one command: neither, to its record.
            let made = self.created.len();
            self.created.retain(|each| each != id);
            if made == self.created.len() && !self.deleted.contains(id) {
                self.deleted.push(id.clone());
            }
        }
    }

    pub(crate) fn created_ids(&self) -> &[sacm::model::ElementId] {
        &self.created
    }

    pub(crate) fn changed_ids(&self) -> &[sacm::model::ElementId] {
        &self.changed
    }

    pub(crate) fn deleted_ids(&self) -> &[sacm::model::ElementId] {
        &self.deleted
    }
}
