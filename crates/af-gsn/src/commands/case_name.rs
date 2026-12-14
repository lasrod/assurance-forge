//! The case's own name set (W93): the name of an `AssuranceCasePackage` at
//! the top of a case file (W51 makes one, named as the interface words it),
//! which the Case Explorer shows and an export is titled by. It is the
//! case's text, not an identifier: it takes a language as a name does
//! (LG6), and nothing else of the file has to differ from it, unlike a
//! module's, which GSN draws as its identifier ([`super::rename_module`],
//! W58, MX5). In a pattern file the top package's name is the pattern's,
//! set as its description is ([`super::set_pattern_text`], W77), so it is
//! refused here.

use af_terms::scope::is_abstract_case_package;
use sacm::edit::{self, BatchError};
use sacm::model::{Document, ElementKind as SacmKind, SacmElement};

use super::{AddError, Refusal, TextSet, name_operation};

/// Whether `element` is the case's own package, whose name is the case's
/// (W93): an `AssuranceCasePackage` at the top of the file that is not
/// abstract, as a pattern's is, alone in its file or beside a case.
pub fn is_the_case(element: SacmElement<'_>) -> bool {
    element.kind() == SacmKind::AssuranceCasePackage
        && element.parent().is_none()
        && !is_abstract_case_package(element)
}

/// W93: sets the name of the case's package `package` to `name`, without
/// the space around it, as W16 sets a name: `SetName`, in `language` when
/// one is given (LG6), its own kept when none is.
/// [`TextSet::Unchanged`] when it is named that already.
///
/// # Errors
///
/// [`Refusal::NotTheCase`] when `package` is no `AssuranceCasePackage` at
/// the top of the file, or is a pattern's, an abstract one;
/// [`Refusal::CaseNameEmpty`] for a name with no text;
/// [`Refusal::TextIsExpression`] for a name that is an
/// `ExpressionLangString`; [`AddError::Edit`] when libSACM refuses it: a
/// name with a character a file cannot hold. The document is then
/// unchanged.
pub fn set_case_name(
    document: &mut Document,
    package: &str,
    name: &str,
    language: Option<&str>,
) -> Result<TextSet, AddError> {
    let element = document
        .get(package)
        .filter(|element| is_the_case(*element))
        .ok_or(AddError::Refused(Refusal::NotTheCase))?;
    let name = name.trim();
    if name.is_empty() {
        return Err(AddError::Refused(Refusal::CaseNameEmpty));
    }
    let Some(operation) = name_operation(element, name, language)? else {
        return Ok(TextSet::Unchanged);
    };
    let mutation = edit::batch(document, |tx| -> Result<(), BatchError> {
        tx.apply(operation)?;
        Ok(())
    })
    .map_err(AddError::Edit)?;
    Ok(TextSet::Changed(mutation))
}
