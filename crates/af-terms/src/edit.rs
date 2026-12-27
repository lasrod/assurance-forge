//! Changing the glossary (G2 of `docs/roadmap/milestone-3-terminology.md`;
//! W40 to W43 of `docs/standards/sacm-gsn-mapping.md`): adding, changing and
//! removing terms and categories, and adding and renaming the glossaries
//! that hold them (W110, W111; #1602), each as one `sacm::edit::batch`, so every
//! operation is applied or none is.
//!
//! A term added here is a SACM `Term`. A term or a category is not removed
//! while anything refers to it, or to what it holds ([`uses`], L9): the
//! refusal is [`Refusal::InUse`], and [`uses`] says what the uses are.

use std::collections::BTreeSet;
use std::fmt;

use sacm::edit::{
    self, BatchError, BatchMutation, CreateCategory, CreateDescription, CreateTerm,
    CreateTerminologyPackage, CrossPackageReferencePolicy, DeleteElement, EditError, Operation,
    PackageDeletePolicy, ReferenceDeletePolicy, SetContent, SetExternalReference, SetName,
    SetReferences, SetValue,
};
use sacm::model::{
    AbstractClass, Document, ElementId, ElementKind as SacmKind, LangString, MultiLangString,
    ReferenceEnd, SacmElement,
};

use crate::text::{self, DEFAULT_LANGUAGE, Written};

/// Why a change of the glossary is not made. The document is unchanged.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// A term needs a text: an empty one is never found (W40, W41).
    TextEmpty,
    /// Another term is written the same: which of the two a statement uses
    /// could not be told (W40, W41).
    TextTaken,
    /// Another category of the package has the name (W42).
    CategoryNameTaken,
    /// Only a `Term` has a source, its `externalReference` (§10.11).
    NoSource,
    /// No term, a `Term` or an `Expression`, has the id.
    NotATerm,
    /// No category has the id.
    NotACategory,
    /// No `TerminologyPackage` has the id: a term or a category goes in one.
    NotAPackage,
    /// The file has several terminology packages, and none was chosen (L1).
    ChoosePackage,
    /// Something refers to it or to what it holds (L9).
    InUse,
    /// The text is an `ExpressionLangString`, whose text is its term's.
    TextIsExpression,
    /// A category needs a name: it is shown by it (W42).
    CategoryNameEmpty,
    /// XMI metadata in the file (an `xmi:Add`'s `addition`, an
    /// `xmi:Difference`'s `container`, an `xmi:Replace`'s `replacement`)
    /// names it or what it holds, and would then name nothing: libSACM
    /// refuses the delete (LIB-EDIT-026), so it is refused first (#799).
    NamedByMetadata,
    /// Another glossary of the case has the name (W110, W111).
    GlossaryNameTaken,
    /// A glossary needs a name: it is shown and chosen by it (W110, W111).
    GlossaryNameEmpty,
    /// It is inside a pattern package of the case, a copy of a pattern
    /// that a use made, which no edit changes (pattern templates plan,
    /// TP14).
    InPatternPackage,
}

impl Refusal {
    /// The `AF-TERM-*` code, which the interface words.
    pub fn code(self) -> &'static str {
        match self {
            Refusal::TextEmpty => "AF-TERM-001",
            Refusal::TextTaken => "AF-TERM-002",
            Refusal::CategoryNameTaken => "AF-TERM-003",
            Refusal::NoSource => "AF-TERM-004",
            Refusal::NotATerm => "AF-TERM-005",
            Refusal::NotACategory => "AF-TERM-006",
            Refusal::NotAPackage => "AF-TERM-007",
            Refusal::ChoosePackage => "AF-TERM-008",
            Refusal::InUse => "AF-TERM-009",
            Refusal::TextIsExpression => "AF-TERM-010",
            Refusal::CategoryNameEmpty => "AF-TERM-011",
            Refusal::NamedByMetadata => "AF-TERM-012",
            Refusal::GlossaryNameTaken => "AF-TERM-013",
            Refusal::GlossaryNameEmpty => "AF-TERM-014",
            // One rule for every edit, whichever command made it.
            Refusal::InPatternPackage => "AF-EDIT-103",
        }
    }
}

/// Why a change was not made. The document is unchanged.
#[derive(Debug)]
pub enum TermError {
    Refused(Refusal),
    /// libSACM refused an operation: a text given holds a character a file
    /// cannot hold (`EditError::UnrepresentableCharacter`), which the user
    /// typed; any other refusal is a bug in these rules.
    Edit(BatchError),
}

impl fmt::Display for TermError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TermError::Refused(refusal) => write!(f, "{}", refusal.code()),
            TermError::Edit(error) => write!(f, "{error}"),
        }
    }
}

impl std::error::Error for TermError {}

impl From<Refusal> for TermError {
    fn from(refusal: Refusal) -> Self {
        TermError::Refused(refusal)
    }
}

/// What an add made.
#[derive(Clone, Debug)]
pub struct Made {
    /// The SACM id of the term, category or glossary made.
    pub element: String,
    pub mutation: BatchMutation,
}

/// A text of a term that can be changed.
#[derive(
    Clone,
    Copy,
    Debug,
    PartialEq,
    Eq,
    Hash,
    serde::Serialize,
    serde::Deserialize,
    schemars::JsonSchema,
)]
pub enum TermField {
    /// Its name (W16).
    Name,
    /// Its text, the `value` matched (§10.9).
    Text,
    /// Its definition, its description as T3 reads it (W17).
    Definition,
    /// Its source, a `Term`'s `externalReference` (§10.11).
    Source,
}

/// Where an add goes: a package named, or the one the file has.
#[derive(Clone, Copy, Debug)]
pub struct Place<'a> {
    /// The `TerminologyPackage` chosen, if any.
    pub package: Option<&'a str>,
    /// The name of the package made when the file has none (L1), in the
    /// interface language: the frontend's word for a glossary.
    pub new_package_name: &'a str,
    /// The language of `new_package_name`, the interface's (#1772): English
    /// for none.
    pub new_package_language: Option<&'a str>,
}

impl Place<'_> {
    /// The name of the package made when the file has none.
    fn package_name(&self) -> LangString {
        text::new_name(self.new_package_name, self.new_package_language)
    }
}

/// What a new term says it is: `text`, in `language`.
#[derive(Clone, Copy, Debug)]
pub struct Definition<'a> {
    pub text: &'a str,
    pub language: &'a str,
}

/// W40: adds a `Term` written `text`, named `name` (none when empty), and
/// defined as `definition` says (not when it reads as nothing), to
/// the package `place` names; with none named, to the file's one
/// `TerminologyPackage`, or to a new one, named `place.new_package_name`, in
/// the file's first `AssuranceCasePackage` (a root when it has none) when it
/// has none. The text is held without the space around it. It names
/// `categories` as [`set_term_categories`] sets them, in the same step (#1657).
///
/// # Errors
///
/// AF-TERM-001 for an empty text, AF-TERM-002 for one another term is
/// written as, AF-TERM-007 for a package that is no `TerminologyPackage`,
/// AF-TERM-008 when none is named and the file has several; AF-TERM-006 for
/// a category that is none, AF-EDIT-103 for one of a pattern's copy.
pub fn add_term(
    document: &mut Document,
    place: Place<'_>,
    name: &str,
    text: &str,
    definition: Option<Definition<'_>>,
    categories: &[String],
) -> Result<Made, TermError> {
    let text = text.trim();
    if text.is_empty() {
        return Err(Refusal::TextEmpty.into());
    }
    if written_by_another(document, None, text) {
        return Err(Refusal::TextTaken.into());
    }
    let package = package_for(document, place.package)?;
    let categories = category_ids(document, &[], categories)?;
    let name = text::new_name(name, None);
    let mut made = None;
    let mutation = edit::batch(document, |tx| -> Result<(), BatchError> {
        let package = match &package {
            Some(package) => package.clone(),
            None => make_package(tx, place.package_name())?,
        };
        let created = tx.apply(CreateTerm::new(package, name.clone(), text))?;
        let term = created.created_ids()[0].clone();
        made = Some(term.as_str().to_owned());
        if let Some(definition) = definition.filter(|definition| !definition.text.trim().is_empty())
        {
            tx.apply(CreateDescription::new(
                term.clone(),
                LangString::new(definition.text).with_lang(definition.language),
            ))?;
        }
        if !categories.is_empty() {
            tx.apply(SetReferences::new(term, ReferenceEnd::Category, categories))?;
        }
        Ok(())
    })
    .map_err(TermError::Edit)?;
    let element = made.ok_or(TermError::Refused(Refusal::NotAPackage))?;
    Ok(Made { element, mutation })
}

/// W41: sets a text of the term `id`: its name (W16), in `language` (LG6),
/// its text and its source (removed when empty), each held without the
/// space around it, or its definition in `language` (W17, LG1). `None` when
/// it was that already.
///
/// # Errors
///
/// AF-TERM-005 when `id` is no term; for the text, AF-TERM-001 and
/// AF-TERM-002 as [`add_term`]; AF-TERM-004 for an `Expression`'s source;
/// AF-TERM-010 for a name or a definition that is an `ExpressionLangString`.
pub fn set_term_text(
    document: &mut Document,
    id: &str,
    field: TermField,
    text: &str,
    language: &str,
) -> Result<Option<BatchMutation>, TermError> {
    let term = term(document, id)?;
    let operation: Option<Operation> = match field {
        TermField::Name => name_operation(term, text.trim(), Some(language))?,
        TermField::Text => {
            let text = text.trim();
            if text.is_empty() {
                return Err(Refusal::TextEmpty.into());
            }
            if term.value() == Some(text) {
                None
            } else if written_by_another(document, Some(id), text) {
                return Err(Refusal::TextTaken.into());
            } else {
                Some(SetValue::new(term.id().clone(), text).into())
            }
        }
        TermField::Definition => definition_operation(document, term, text, language)?,
        TermField::Source => {
            if term.kind() != SacmKind::Term {
                return Err(Refusal::NoSource.into());
            }
            let text = text.trim();
            match (term.external_reference(), text.is_empty()) {
                (None, true) => None,
                (Some(source), false) if source == text => None,
                (Some(_), true) => Some(SetExternalReference::remove(term.id().clone()).into()),
                (_, false) => Some(SetExternalReference::new(term.id().clone(), text).into()),
            }
        }
    };
    apply(document, operation)
}

/// W41: sets the categories of the term `id` to `categories`, in the order
/// given, each once. `None` when they were those already. An id the term
/// names already is kept as it is, even one that names no category of the
/// document: the file's own, which is not this change's to judge.
///
/// # Errors
///
/// AF-TERM-005 when `id` is no term, AF-TERM-006 when an id it does not
/// name already is no category.
pub fn set_term_categories(
    document: &mut Document,
    id: &str,
    categories: &[String],
) -> Result<Option<BatchMutation>, TermError> {
    let term = term(document, id)?;
    let ids = category_ids(
        document,
        term.references(ReferenceEnd::Category),
        categories,
    )?;
    if term.references(ReferenceEnd::Category) == ids.as_slice() {
        return Ok(None);
    }
    let operation = SetReferences::new(term.id().clone(), ReferenceEnd::Category, ids);
    apply(document, Some(operation.into()))
}

/// The ids of `categories`, each once, in order: each one of `named`, which
/// is kept as it is, or a `Category` of the document (AF-TERM-006), and not
/// one of a pattern's copy in a case, whose glossary is its own (TP5,
/// AF-EDIT-103).
fn category_ids(
    document: &Document,
    named: &[ElementId],
    categories: &[String],
) -> Result<Vec<ElementId>, Refusal> {
    let mut seen = BTreeSet::new();
    let mut ids = Vec::new();
    for category in categories {
        if !named.iter().any(|id| id.as_str() == category) {
            let found = document
                .get(category.as_str())
                .filter(|element| element.kind() == SacmKind::Category)
                .ok_or(Refusal::NotACategory)?;
            if crate::scope::pattern_package_of(document, found).is_some() {
                return Err(Refusal::InPatternPackage);
            }
        }
        if seen.insert(category.as_str()) {
            ids.push(ElementId::from(category.as_str()));
        }
    }
    Ok(ids)
}

/// W42: adds a `Category` named `name` to the package `place` names, chosen
/// or made as [`add_term`] does. The name is in `language` when one is
/// chosen (LG6), else in English (W16).
///
/// # Errors
///
/// AF-TERM-011 for an empty name, AF-TERM-003 for one another category of
/// the package has; AF-TERM-007 and AF-TERM-008 as [`add_term`].
pub fn add_category(
    document: &mut Document,
    place: Place<'_>,
    name: &str,
    language: Option<&str>,
) -> Result<Made, TermError> {
    let name = name.trim();
    if name.is_empty() {
        return Err(Refusal::CategoryNameEmpty.into());
    }
    let package = package_for(document, place.package)?;
    if let Some(package) = &package
        && category_named(document, package.as_str(), None, name)
    {
        return Err(Refusal::CategoryNameTaken.into());
    }
    let named = LangString::new(name).with_lang(language.unwrap_or(DEFAULT_LANGUAGE));
    let mut made = None;
    let mutation = edit::batch(document, |tx| -> Result<(), BatchError> {
        let package = match &package {
            Some(package) => package.clone(),
            None => make_package(tx, place.package_name())?,
        };
        let created = tx.apply(CreateCategory::new(package, named.clone()))?;
        made = Some(created.created_ids()[0].as_str().to_owned());
        Ok(())
    })
    .map_err(TermError::Edit)?;
    let element = made.ok_or(TermError::Refused(Refusal::NotAPackage))?;
    Ok(Made { element, mutation })
}

/// W42: renames the category `id`, as W16 sets a name, without the space
/// around it: in `language` when one is chosen (LG6), keeping its own when
/// none is. `None` when it was named that already.
///
/// # Errors
///
/// AF-TERM-006 when `id` is no category, AF-TERM-011 for an empty name,
/// AF-TERM-003 for one another category of its package has, AF-TERM-010
/// for a name that is an `ExpressionLangString`.
pub fn set_category_name(
    document: &mut Document,
    id: &str,
    name: &str,
    language: Option<&str>,
) -> Result<Option<BatchMutation>, TermError> {
    let category = category(document, id)?;
    let name = name.trim();
    if name.is_empty() {
        return Err(Refusal::CategoryNameEmpty.into());
    }
    if let Some(package) = package_of(category)
        && category_named(document, package.id().as_str(), Some(id), name)
    {
        return Err(Refusal::CategoryNameTaken.into());
    }
    let operation = name_operation(category, name, language)?;
    apply(document, operation)
}

/// W110: adds a glossary, an empty `TerminologyPackage`, named `name`,
/// without the space around it and in `language` (LG6; tagged as W16 tags a
/// name first written when none is given), where W40 makes the file's
/// first: in the first `AssuranceCasePackage`, or a root when there is none.
///
/// # Errors
///
/// AF-TERM-014 for an empty name, AF-TERM-013 for one another glossary of
/// the case has.
pub fn add_glossary(
    document: &mut Document,
    name: &str,
    language: Option<&str>,
) -> Result<Made, TermError> {
    let name = name.trim();
    if name.is_empty() {
        return Err(Refusal::GlossaryNameEmpty.into());
    }
    if glossary_named(document, None, name) {
        return Err(Refusal::GlossaryNameTaken.into());
    }
    let name = LangString::new(name).with_lang(language.unwrap_or(DEFAULT_LANGUAGE));
    let mut made = None;
    let mutation = edit::batch(document, |tx| -> Result<(), BatchError> {
        made = Some(make_package(tx, name)?.as_str().to_owned());
        Ok(())
    })
    .map_err(TermError::Edit)?;
    let element = made.ok_or(TermError::Refused(Refusal::NotAPackage))?;
    Ok(Made { element, mutation })
}

/// W111: renames the glossary `id`, a `TerminologyPackage`, as W16 sets a
/// name, without the space around it: in `language` when one is chosen
/// (LG6), keeping its own when none is. `None` when it was named that
/// already.
///
/// # Errors
///
/// AF-TERM-007 when `id` is no `TerminologyPackage`, AF-TERM-014 for an
/// empty name, AF-TERM-013 for one another glossary of the case has,
/// AF-TERM-010 for a name that is an `ExpressionLangString`.
pub fn set_glossary_name(
    document: &mut Document,
    id: &str,
    name: &str,
    language: Option<&str>,
) -> Result<Option<BatchMutation>, TermError> {
    let glossary = document
        .get(id)
        .filter(|element| element.kind() == SacmKind::TerminologyPackage)
        .ok_or(TermError::Refused(Refusal::NotAPackage))?;
    let name = name.trim();
    if name.is_empty() {
        return Err(Refusal::GlossaryNameEmpty.into());
    }
    // A file may hold two alike: each keeps its name, and may change only
    // the language it is in.
    let kept = glossary.name().and_then(LangString::content).map(str::trim) == Some(name);
    if !kept && glossary_named(document, Some(id), name) {
        return Err(Refusal::GlossaryNameTaken.into());
    }
    let operation = name_operation(glossary, name, language)?;
    apply(document, operation)
}

/// One use of a term or a category, or of what it holds (L9): the element
/// that refers to it, the nearest that is not a description, a note, a
/// constraint or a tagged value (so a statement's `ExpressionLangString` is
/// a use by its node), and the end it refers by.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Use {
    pub element: String,
    pub end: ReferenceEnd,
    /// Held by its description: its statement, or a term's definition, is
    /// (or names) the term; not its name or another reference.
    pub in_description: bool,
}

/// What refers to `id`, or to anything it holds, from outside it, by any
/// reference libSACM knows (L9): each element, end and place once; for what
/// it holds in document order, `id` first, the referrers of each in
/// document order.
pub fn uses(document: &Document, id: &str) -> Vec<Use> {
    let Some(element) = document.get(id) else {
        return Vec::new();
    };
    let inside = subtree(element);
    let held: BTreeSet<&str> = inside.iter().map(|element| element.id().as_str()).collect();
    let mut found: Vec<Use> = Vec::new();
    for inner in &inside {
        for referrer in document.referrers(inner.id().as_str()) {
            let holder = referrer.holder();
            if held.contains(holder.id().as_str()) {
                continue;
            }
            let found_use = Use {
                element: owner(holder).id().as_str().to_owned(),
                end: referrer.end(),
                in_description: holder.kind() == SacmKind::Description,
            };
            if !found.contains(&found_use) {
                found.push(found_use);
            }
        }
    }
    found
}

/// W43: removes the term `id` with what it holds, its definition among them.
///
/// # Errors
///
/// AF-TERM-005 when `id` is no term, AF-TERM-009 when [`uses`] finds any,
/// AF-TERM-012 when XMI metadata names it or what it holds (#799).
pub fn remove_term(document: &mut Document, id: &str) -> Result<BatchMutation, TermError> {
    term(document, id)?;
    remove(document, id)
}

/// W43: removes the category `id` with what it holds.
///
/// # Errors
///
/// AF-TERM-006 when `id` is no category, AF-TERM-009 when [`uses`] finds
/// any, AF-TERM-012 when XMI metadata names it or what it holds (#799).
pub fn remove_category(document: &mut Document, id: &str) -> Result<BatchMutation, TermError> {
    category(document, id)?;
    remove(document, id)
}

/// Why the term `id` cannot be removed (W43), or `None` when it can: what
/// [`remove_term`] refuses, asked without changing anything, as a repair
/// that removes a pattern's unused parameter is offered (R34).
pub fn term_removal(document: &Document, id: &str) -> Option<Refusal> {
    match term(document, id) {
        Ok(_) => removal(document, id),
        Err(TermError::Refused(refusal)) => Some(refusal),
        Err(TermError::Edit(_)) => Some(Refusal::NotATerm),
    }
}

/// Why `id` cannot be removed with what it holds, or `None` when it can.
fn removal(document: &Document, id: &str) -> Option<Refusal> {
    if !uses(document, id).is_empty() {
        return Some(Refusal::InUse);
    }
    // #799: asked with every reference scrubbed, so that only what names it
    // from where no reference is read refuses it: XMI metadata, or a
    // reference to its name or a text, which `uses` does not list.
    let scrubbed = DeleteElement::new(id)
        .with_package_policy(PackageDeletePolicy::DeleteRecursively)
        .with_reference_policy(ReferenceDeletePolicy::ScrubReferences)
        .with_cross_package_policy(CrossPackageReferencePolicy::ApplyReferencePolicy);
    match edit::check(document, &scrubbed.into()) {
        Err(EditError::MetadataReference { .. }) => Some(Refusal::NamedByMetadata),
        Err(EditError::PartReference { .. }) => Some(Refusal::InUse),
        _ => None,
    }
}

fn remove(document: &mut Document, id: &str) -> Result<BatchMutation, TermError> {
    if let Some(refusal) = removal(document, id) {
        return Err(refusal.into());
    }
    let operation =
        DeleteElement::new(id).with_package_policy(PackageDeletePolicy::DeleteRecursively);
    edit::batch(document, |tx| -> Result<(), BatchError> {
        tx.apply(operation)?;
        Ok(())
    })
    .map_err(TermError::Edit)
}

/// The term `id`: a `Term` or an `Expression`.
fn term<'a>(document: &'a Document, id: &str) -> Result<SacmElement<'a>, TermError> {
    document
        .get(id)
        .filter(|element| matches!(element.kind(), SacmKind::Term | SacmKind::Expression))
        .ok_or(TermError::Refused(Refusal::NotATerm))
}

fn category<'a>(document: &'a Document, id: &str) -> Result<SacmElement<'a>, TermError> {
    document
        .get(id)
        .filter(|element| element.kind() == SacmKind::Category)
        .ok_or(TermError::Refused(Refusal::NotACategory))
}

/// The package an add goes in (L1): the one named, which must be a
/// `TerminologyPackage`; with none named, the file's one; `None` when the
/// file has none and one is to be made.
fn package_for(document: &Document, package: Option<&str>) -> Result<Option<ElementId>, TermError> {
    if let Some(package) = package {
        return document
            .get(package)
            .filter(|element| element.kind() == SacmKind::TerminologyPackage)
            .map(|element| Some(element.id().clone()))
            .ok_or(TermError::Refused(Refusal::NotAPackage));
    }
    // A pattern package's glossary is the pattern's own (TP5).
    let mut packages = document.elements().filter(|element| {
        element.kind() == SacmKind::TerminologyPackage
            && crate::scope::pattern_package_of(document, *element).is_none()
    });
    match (packages.next(), packages.next()) {
        (None, _) => Ok(None),
        (Some(only), None) => Ok(Some(only.id().clone())),
        (Some(_), Some(_)) => Err(Refusal::ChoosePackage.into()),
    }
}

/// Makes a `TerminologyPackage` named `name` in the file's first
/// `AssuranceCasePackage`, or a root when it has none (L1, W110).
fn make_package(tx: &mut edit::Batch<'_>, name: LangString) -> Result<ElementId, BatchError> {
    let case = tx
        .document()
        .roots()
        .find(|root| root.kind() == SacmKind::AssuranceCasePackage)
        .map(|case| case.id().clone());
    let created = tx.apply(match case {
        Some(case) => CreateTerminologyPackage::new(case, name),
        None => CreateTerminologyPackage::root(name),
    })?;
    Ok(created.created_ids()[0].clone())
}

/// Whether a term other than `except`, of its scope (the case's own, or one
/// pattern package's; TP5), is written `text`.
fn written_by_another(document: &Document, except: Option<&str>, text: &str) -> bool {
    // Within one scope (TP5): the case's own, or one pattern package's. A
    // new term is the case's.
    let scope = except.and_then(|id| crate::scope::pattern_package_id(document, id));
    document.elements().any(|element| {
        matches!(element.kind(), SacmKind::Term | SacmKind::Expression)
            && Some(element.id().as_str()) != except
            && element.value() == Some(text)
            && crate::scope::pattern_package_of(document, element)
                .map(|package| package.id().as_str().to_owned())
                == scope
    })
}

/// Whether a category of `package` other than `except`, in it and not in a
/// package of its own, is named `name`.
fn category_named(document: &Document, package: &str, except: Option<&str>, name: &str) -> bool {
    document.elements().any(|element| {
        element.kind() == SacmKind::Category
            && Some(element.id().as_str()) != except
            && package_of(element).is_some_and(|of| of.id().as_str() == package)
            && element.name().and_then(LangString::content).map(str::trim) == Some(name)
    })
}

/// Whether a glossary other than `except`, of its scope (the case's own, or
/// one pattern package's; TP5), is named `name`. A new one is the case's.
fn glossary_named(document: &Document, except: Option<&str>, name: &str) -> bool {
    let scope = except.and_then(|id| crate::scope::pattern_package_id(document, id));
    document.elements().any(|element| {
        element.kind() == SacmKind::TerminologyPackage
            && Some(element.id().as_str()) != except
            && element.name().and_then(LangString::content).map(str::trim) == Some(name)
            && crate::scope::pattern_package_id(document, element.id().as_str()) == scope
    })
}

/// The nearest terminology package that holds `element`.
pub(crate) fn package_of(element: SacmElement<'_>) -> Option<SacmElement<'_>> {
    let mut at = element.parent();
    while let Some(parent) = at {
        if crate::is_package(parent.kind()) {
            return Some(parent);
        }
        at = parent.parent();
    }
    None
}

/// W16 as LG6 changes it: the name's content is set; with a `language`
/// chosen the name takes it, with none it keeps its own
/// ([`text::renamed`]).
fn name_operation(
    element: SacmElement<'_>,
    text: &str,
    language: Option<&str>,
) -> Result<Option<Operation>, TermError> {
    let name = element.name().cloned().unwrap_or_default();
    if name.is_expression_lang_string() {
        return Err(Refusal::TextIsExpression.into());
    }
    Ok(text::renamed(&name, text, language)
        .map(|name| SetName::new(element.id().clone(), name).into()))
}

/// W17 for a definition, as LG1 changes it: the value in `language` is
/// set, in the first description, or added beside the others; with no
/// description, one is made, its value tagged `language`.
fn definition_operation(
    document: &Document,
    element: SacmElement<'_>,
    text: &str,
    language: &str,
) -> Result<Option<Operation>, TermError> {
    let Some(description) = element.descriptions().next() else {
        if text.is_empty() {
            return Ok(None);
        }
        return Ok(Some(
            CreateDescription::new(
                element.id().clone(),
                LangString::new(text).with_lang(language),
            )
            .into(),
        ));
    };
    let values = description
        .content()
        .map(|content| content.values().to_vec())
        .unwrap_or_default();
    match text::written(document, &values, text, language) {
        // The last value cleared leaves no description, not an empty one (#1307).
        Written::Values(values) if values.is_empty() => {
            Ok(Some(DeleteElement::new(description.id().clone()).into()))
        }
        Written::Values(values) => Ok(Some(
            SetContent::new(
                description.id().clone(),
                values.into_iter().collect::<MultiLangString>(),
            )
            .into(),
        )),
        Written::Unchanged => Ok(None),
        Written::Expression => Err(Refusal::TextIsExpression.into()),
    }
}

/// Applies `operation`, if any, as one batch: `None` when there is none or
/// it changed nothing.
fn apply(
    document: &mut Document,
    operation: Option<Operation>,
) -> Result<Option<BatchMutation>, TermError> {
    let Some(operation) = operation else {
        return Ok(None);
    };
    let mutation = edit::batch(document, |tx| -> Result<(), BatchError> {
        tx.apply(operation)?;
        Ok(())
    })
    .map_err(TermError::Edit)?;
    if mutation.created_ids().is_empty()
        && mutation.changed_ids().is_empty()
        && mutation.deleted_ids().is_empty()
    {
        return Ok(None);
    }
    Ok(Some(mutation))
}

/// `element` and everything it holds, in document order.
fn subtree(element: SacmElement<'_>) -> Vec<SacmElement<'_>> {
    let mut all = Vec::new();
    let mut stack = vec![element];
    while let Some(at) = stack.pop() {
        all.push(at);
        let mut children: Vec<SacmElement<'_>> = at.children().collect();
        children.reverse();
        stack.extend(children);
    }
    all
}

/// The nearest of `holder` and its ancestors that is not a utility element
/// (a description, a note, a constraint, a tagged value): what a use is
/// shown as.
fn owner(holder: SacmElement<'_>) -> SacmElement<'_> {
    let mut at = holder;
    while at.kind().is_a(AbstractClass::UtilityElement) {
        match at.parent() {
            Some(parent) => at = parent,
            None => break,
        }
    }
    at
}
