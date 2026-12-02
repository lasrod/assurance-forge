//! A new assurance case (W51): an `AssuranceCasePackage` holding one
//! `ArgumentPackage` with one top-level Goal, from which the user builds the
//! argument. Built with libSACM's own operations on an empty document, the
//! Goal as an add from the empty canvas makes one (W8 to W10, W12).

use sacm::edit::{self, BatchError, CreateArgumentPackage, CreateAssuranceCasePackage};
use sacm::model::{Document, LangString};

use super::{AddError, Target, add};
use crate::ElementKind;
use crate::view::view;

/// What [`new_case`] made: the document and the SACM id of its Goal.
#[derive(Clone, Debug)]
pub struct NewCase {
    pub document: Document,
    /// The SACM id of the top-level Goal, `G1` by its identifier.
    pub goal: String,
}

/// A new case (W51): a root `AssuranceCasePackage` named `case_name`, an
/// `ArgumentPackage` in it named `package_name`, and in that package one
/// Goal added as W8 adds a top-level Goal, so asserted, with the identifier
/// `G1` (W10), an empty name and no statement (W12). The two names are the
/// interface's words, written as a package W34 makes is named: without a
/// language, as the interface gave them.
///
/// # Errors
///
/// [`AddError::Edit`] when libSACM refuses an operation: a name holds a
/// character a file cannot hold. [`AddError::Refused`] would be a fault in
/// these rules.
pub fn new_case(case_name: &str, package_name: &str) -> Result<NewCase, AddError> {
    let mut document = Document::new();
    edit::batch(&mut document, |tx| -> Result<(), BatchError> {
        let case = tx.apply(CreateAssuranceCasePackage::root(LangString::new(case_name)))?;
        let case = case.created_ids()[0].clone();
        tx.apply(CreateArgumentPackage::new(
            case,
            LangString::new(package_name),
        ))?;
        Ok(())
    })
    .map_err(AddError::Edit)?;
    // W8, W9: the one argument package is the first in document order.
    let shown = view(&document, crate::commands::DEFAULT_LANGUAGE);
    let added = add(&mut document, &shown, Target::Canvas, ElementKind::Goal)?;
    Ok(NewCase {
        document,
        goal: added.element,
    })
}
