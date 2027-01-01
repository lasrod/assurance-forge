//! A new assurance case (W51): an `AssuranceCasePackage` holding one
//! `ArgumentPackage` with one top-level Goal, from which the user builds the
//! argument. Built with libSACM's own operations on an empty document, the
//! Goal as an add from the empty canvas makes one (W8 to W10, W12).
//!
//! A new pattern (W64) is the same, its root abstract with its identifier
//! and version (pattern templates plan, TP2, TP3).

use af_terms::text::DEFAULT_LANGUAGE;
use sacm::edit::{
    self, BatchError, CreateArgumentPackage, CreateAssuranceCasePackage, CreateTaggedValue, SetFlag,
};
use sacm::model::{Document, Flag, LangString};

use super::{AddError, Target, add};
use crate::ElementKind;
use crate::pattern::{PATTERN_IDENTIFIER_KEY, PATTERN_VERSION_KEY};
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
/// interface's words: the case's is the case's text, tagged `language`, the
/// interface's (#1772); the module's is its identifier, in no language, as
/// a package W34 makes is named.
///
/// # Errors
///
/// [`AddError::Edit`] when libSACM refuses an operation: a name holds a
/// character a file cannot hold. [`AddError::Refused`] would be a fault in
/// these rules.
pub fn new_case_in(
    case_name: &str,
    package_name: &str,
    language: &str,
) -> Result<NewCase, AddError> {
    // As given: a character a file cannot hold is refused, not dropped with
    // the space around the name.
    let name = LangString::new(case_name).with_lang(language);
    made(name, package_name, None)
}

/// [`new_case_in`] English.
///
/// # Errors
///
/// As [`new_case_in`].
pub fn new_case(case_name: &str, package_name: &str) -> Result<NewCase, AddError> {
    new_case_in(case_name, package_name, DEFAULT_LANGUAGE)
}

/// What [`new_pattern`] writes of the pattern beside its packages (TP3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PatternNamed<'a> {
    /// Its identifier, `assuranceForge.pattern.identifier`.
    pub identifier: &'a str,
    /// Its version, `assuranceForge.pattern.version`.
    pub version: &'a str,
}

/// A new pattern (W64, TP2, TP3): a new case as W51 makes it, its root
/// `AssuranceCasePackage` named `pattern_name` and abstract (`SetFlag`
/// `isAbstract`), with its identifier and version as tagged values of that
/// package, each written without the space around it; a blank one is not
/// written. The Goal is concrete, as W8 adds one: whether it is
/// uninstantiated is the author's to say (W54).
///
/// # Errors
///
/// As [`new_case`]: [`AddError::Edit`] for a text a file cannot hold.
pub fn new_pattern(
    pattern_name: &str,
    package_name: &str,
    named: PatternNamed<'_>,
) -> Result<NewCase, AddError> {
    // The dialog has the author type the name, in any language, and nothing
    // says which, so it is given none (#1772).
    made(LangString::new(pattern_name), package_name, Some(named))
}

/// W51, and with `pattern` W64: the root abstract and the pattern's tags.
fn made(
    case_name: LangString,
    package_name: &str,
    pattern: Option<PatternNamed<'_>>,
) -> Result<NewCase, AddError> {
    let mut document = Document::new();
    edit::batch(&mut document, |tx| -> Result<(), BatchError> {
        let case = tx.apply(CreateAssuranceCasePackage::root(case_name))?;
        let case = case.created_ids()[0].clone();
        if let Some(named) = pattern {
            tx.apply(SetFlag::new(case.clone(), Flag::IsAbstract, true))?;
            for (key, text) in [
                (PATTERN_IDENTIFIER_KEY, named.identifier),
                (PATTERN_VERSION_KEY, named.version),
            ] {
                let text = text.trim();
                if !text.is_empty() {
                    tx.apply(CreateTaggedValue::new(
                        case.clone(),
                        LangString::new(key),
                        LangString::new(text),
                    ))?;
                }
            }
        }
        tx.apply(CreateArgumentPackage::new(
            case,
            LangString::new(package_name),
        ))?;
        Ok(())
    })
    .map_err(AddError::Edit)?;
    // W8, W9: the one argument package is the first in document order.
    let shown = view(&document, DEFAULT_LANGUAGE);
    let added = add(&mut document, &shown, Target::Canvas, ElementKind::Goal)?;
    Ok(NewCase {
        document,
        goal: added.element,
    })
}
