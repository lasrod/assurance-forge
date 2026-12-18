//! The description of a module, a contract module or the case set (W102 in
//! `docs/standards/sacm-gsn-mapping.md`, #1358).
//!
//! GSN v3 §2:5.2.6: "the module element should carry a description of the
//! nature of the argument contained within the argument module"; Table
//! 1:4-3 draws a module's and a contract's description on its symbol. SACM
//! 2.3 §8.6 gives every `ModelElement` its `description`, and an
//! `ArgumentPackage` (§11.4), an `ArgumentPackageBinding` (§11.5) and an
//! `AssuranceCasePackage` (§9.2) are ModelElements. The case has no GSN
//! element: its description is SACM's alone, shown in Element Properties
//! and drawn nowhere.
//!
//! It is written as a node's statement is (W17, LG1): the value in the
//! language chosen set in the first `description`, or added beside the
//! others; with none, one made; an emptied last value removes it (#1307).
//! One `sacm::edit::batch`, one undo step.
//!
//! Only a module, a contract module the view draws, or the case's own
//! package: an interface, a pattern package of a case and what it holds,
//! and anything of a pattern file, whose root's description is the
//! pattern's (W77), are refused with AF-EDIT-139.

use af_terms::scope::{is_pattern_file, pattern_package_of};
use sacm::edit::{self, BatchError};
use sacm::model::{Document, ElementKind as SacmKind, LangString, SacmElement};

use super::{AddError, Emptied, Refusal, TextSet, is_the_case};
use crate::view::{in_hidden_holder, is_contract_module};

/// Whether `element` is a package whose description W102 sets: an
/// argument package the view draws as a module (a module, or a module of
/// modules; none R15 keeps out inside an interface or a case package's
/// binding), a contract module
/// the view draws, or the case's own package; none of a pattern file, and
/// none a pattern's copy in a case holds (TP14).
pub fn describable(document: &Document, element: SacmElement<'_>) -> bool {
    !is_pattern_file(document)
        && pattern_package_of(document, element).is_none()
        && ((element.kind() == SacmKind::ArgumentPackage && !in_hidden_holder(element))
            || is_contract_module(element)
            || is_the_case(element))
}

/// The values of the description of the package `id`, its first, in the
/// order the file holds them, each with its `lang` (LG2): what Element
/// Properties shows a field per language from. Empty where it has none.
pub fn package_description_values(document: &Document, id: &str) -> Vec<LangString> {
    document
        .get(id)
        .and_then(|element| element.descriptions().next())
        .and_then(|description| description.content())
        .map(|content| content.values().to_vec())
        .unwrap_or_default()
}

/// W102: sets the description of the module, contract module or case
/// `package` to `text` in `language`, as W17 writes a statement:
/// `SetContent` of the value in the language, or `CreateDescription` where
/// the package has none; an emptied last value removes the description.
/// [`TextSet::Unchanged`] when it says that already.
///
/// # Errors
///
/// [`Refusal::NotDescribable`] for any other element ([`describable`]);
/// [`Refusal::TextIsExpression`] where the value in the language is a
/// term's; [`Refusal::DescriptionsFollow`] where the description's last
/// text would be cleared while further descriptions follow it;
/// [`Refusal::NamedByMetadata`] where the description a removal would
/// delete is named by XMI metadata. [`AddError::Edit`] for a text a file
/// cannot hold. The document is then unchanged.
pub fn set_package_description(
    document: &mut Document,
    package: &str,
    text: &str,
    language: &str,
) -> Result<TextSet, AddError> {
    let element = document
        .get(package)
        .filter(|element| describable(document, *element))
        .ok_or(AddError::Refused(Refusal::NotDescribable))?;
    let Some(operation) =
        super::statement_operation(document, element, text, language, Emptied::Refused)?
    else {
        return Ok(TextSet::Unchanged);
    };
    super::named::unfreed(document, [&operation]).map_err(AddError::Refused)?;
    let mutation = edit::batch(document, |tx| -> Result<(), BatchError> {
        tx.apply(operation)?;
        Ok(())
    })
    .map_err(AddError::Edit)?;
    if mutation.created_ids().is_empty()
        && mutation.changed_ids().is_empty()
        && mutation.deleted_ids().is_empty()
    {
        return Ok(TextSet::Unchanged);
    }
    Ok(TextSet::Changed(mutation))
}
