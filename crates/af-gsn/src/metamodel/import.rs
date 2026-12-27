//! Importing a GSN Metamodel file into a SACM 2.3 case (GSN Metamodel files
//! plan, GF-2; GM5, GM6): the document read by `af_api::gsn_metamodel`, its
//! ends turned round, made into one a strict write accepts, by SACM
//! operations only, on a copy. The document read is never changed.
//!
//! - **The three classes with no SACM 2.3 class** (GM5, as the maintainer
//!   decided on 13 December 2026): each Context as the editor writes one
//!   (W5, an `ArtifactReference`), each choice as pattern plan PT10 (b),
//!   each away context as MX7; the user is shown the choices and away
//!   contexts ([`super::kept`]) and decides nothing. Each keeps its `xmi:id`, its name and its descriptions, and
//!   each line in context of a Context or an away context, and the line
//!   into a choice, its id and name. A choice's lines out become the one
//!   inference into it, as W39 makes the lines below a Strategy the one
//!   above it: their ids and names, which GSN does not draw, are not kept.
//! - **The GSN attributes** are carried by the mapping record's attribute
//!   table: a Goal's `undeveloped` as `needsSupport`, a Strategy's as its
//!   tag (R39), `toBeSupportedByContract` as
//!   `needsSupport` and its tag (R29), `uninstantiated` as `isAbstract`,
//!   `isPublic` as a citation in an interface (W67), a line's `isMany` or
//!   `isOptional` as the multiplicity tag of the element at its lower end
//!   (R18). A `SupportedBy` whose premise is a Solution is an
//!   `AssertedEvidence`, as the editor writes one (E3; decided 13 December
//!   2026). An Assumption is declared `assumed`, a Justification
//!   `axiomatic` (mapping table, "Pure-SACM export"), and each Strategy at
//!   the ends of `SupportedBy` folded into the inference above it (W39; the
//!   mapping record, "A Strategy at the ends of SupportedBy").
//! - **What it refuses** ([`refusals`], then [`import`]): a GSN
//!   attribute the attribute table does not map, and any other content a
//!   read kept that the import does not carry; a Strategy W39 does not
//!   fold; and anything the
//!   imported case would draw otherwise than the file is drawn, which is
//!   the check that nothing was lost (GM5: "read-back succeeding is not
//!   taken as proof that nothing was lost"). Refused, no document is made.

use std::collections::{HashMap, HashSet};

use sacm::edit::{
    self, CreateArgumentReasoning, CreateArtifactReference, CreateAssertedContext,
    CreateAssertedEvidence, CreateAssertedInference, CreateDescription, CreateTaggedValue,
    DiscardPreservedContent, Operation, ReferenceDeletePolicy, SetAssertionDeclaration, SetFlag,
    SetReferences,
};
use sacm::model::{
    AssertionDeclaration, Document, ElementId, ElementKind as SacmKind, Flag, LangString,
    MultiLangString, PreservedAttribute, PreservedChild, PreservedElement, ReferenceEnd,
    SacmElement,
};

use super::{Foreign, NAMESPACES, attributes, gsn_class, in_gsn_direction, is_gsn_line};
use crate::commands;
use crate::view::{
    self, CHOICE_ROLE, MULTIPLICITY_KEY, MultiplicityKind, NodeKind, ROLE_KEY,
    SUPPORTED_BY_CONTRACT_KEY, UNDEVELOPED_KEY, UNDEVELOPED_VALUE, UPPER_BOUND_KEY, View,
};

/// AF-IMPORT-002: an element holds a GSN attribute the attribute table does
/// not map: not one v2.2 Figure 2 gives its class, not an XML Schema
/// boolean, or a line both many and optional (GM5).
pub const ATTRIBUTE_NOT_MAPPED: &str = "AF-IMPORT-002";
/// AF-IMPORT-003: the file holds content the read kept that the import does
/// not carry: a class of another namespace, an element or text inside one
/// that SACM does not read, or a child of a Context, choice or away context
/// other than its name and descriptions.
pub const CONTENT_NOT_MAPPED: &str = "AF-IMPORT-003";
/// AF-IMPORT-004: the element, or the line, cannot be carried, or
/// the imported case would draw it otherwise than the file: a line to a
/// Context, choice or away context in a form its carrier does not take, an
/// away context with nothing it can cite, or a kind, mark, text or line that
/// would change.
pub const NOT_CARRIED: &str = "AF-IMPORT-004";
/// AF-IMPORT-005: a Strategy at the ends of `SupportedBy` that W39 does not
/// fold into the inference above it; `detail` is W39's code.
pub const STRATEGY_NOT_FOLDED: &str = "AF-IMPORT-005";
/// AF-IMPORT-006: libSACM refused an operation of the import; `detail` is
/// its code. A fault in these rules, or a file libSACM reads but will not
/// change so.
pub const EDIT_REFUSED: &str = "AF-IMPORT-006";

/// One reason the file is not imported: a code, the element or line it is
/// about, and, for some codes, what of it (an attribute, a child, a code).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refused {
    pub code: &'static str,
    /// The `xmi:id`; empty for content of the document itself.
    pub element: String,
    pub detail: Option<String>,
}

fn refused(code: &'static str, element: &str, detail: Option<&str>) -> Refused {
    Refused {
        code,
        element: element.to_owned(),
        detail: detail.map(str::to_owned),
    }
}

/// The attributes of v2.2 Figure 2 for each GSN class: those the attribute
/// table maps.
fn mapped(class: &str) -> &'static [&'static str] {
    match class {
        "Goal" => &[
            "undeveloped",
            "uninstantiated",
            "toBeSupportedByContract",
            "isPublic",
        ],
        "Strategy" => &["undeveloped", "uninstantiated"],
        "Solution" => &["uninstantiated", "isPublic"],
        "SupportedBy" | "InContextOf" => &["isMany", "isOptional"],
        "Context" => &["isPublic", "uninstantiated"],
        "AwayContext" => &["isCitation", "citedElement"],
        _ => &[],
    }
}

/// XMI's namespaces, 2.5.1's and EMF's, whose `id` and `type` every kept
/// element carries.
const XMI: [&str; 2] = [
    "http://www.omg.org/spec/XMI/20131001",
    "http://www.omg.org/XMI",
];
const XSI: &str = "http://www.w3.org/2001/XMLSchema-instance";

/// An attribute of a kept element that only says what it is: its `xmi:id`,
/// its type.
fn identifying(attribute: &PreservedAttribute<'_>) -> bool {
    match attribute.namespace() {
        Some(namespace) if XMI.contains(&namespace) => {
            matches!(attribute.name(), "id" | "type" | "version")
        }
        Some(XSI) => attribute.name() == "type",
        _ => false,
    }
}

fn boolean(value: &str) -> Option<bool> {
    match value.trim() {
        "true" | "1" => Some(true),
        "false" | "0" => Some(false),
        _ => None,
    }
}

/// What refuses the file before the case is made (GM5): a GSN attribute the attribute table does not map, and
/// content kept that the import does not carry. Empty, the import may still
/// refuse for what it finds making the case.
pub fn refusals(document: &Document) -> Vec<Refused> {
    let mut found = Vec::new();
    for element in document.preserved_elements() {
        if element.holder().is_none() {
            found.push(refused(CONTENT_NOT_MAPPED, "", Some(element.local_name())));
        }
    }
    for element in document.elements() {
        let id = element.id().as_str();
        let class = gsn_class(element);
        if element.subclass().is_some() && class.is_none() {
            let name = element.subclass().map(|class| class.name());
            found.push(refused(CONTENT_NOT_MAPPED, id, name));
        }
        let allowed = class.map_or(&[][..], mapped);
        let mut many = false;
        let mut optional = false;
        for attribute in element.preserved_attributes() {
            let name = attribute.name();
            if attribute.namespace().is_some() || !allowed.contains(&name) {
                found.push(refused(ATTRIBUTE_NOT_MAPPED, id, Some(name)));
                continue;
            }
            match boolean(attribute.value()) {
                None => found.push(refused(ATTRIBUTE_NOT_MAPPED, id, Some(name))),
                Some(set) => {
                    many |= set && name == "isMany";
                    optional |= set && name == "isOptional";
                }
            }
        }
        if many && optional {
            found.push(refused(ATTRIBUTE_NOT_MAPPED, id, Some("isMany isOptional")));
        }
        for child in element.preserved_children() {
            match child {
                PreservedChild::Element(child) => {
                    match child
                        .class()
                        .filter(|class| NAMESPACES.contains(&class.namespace()))
                    {
                        Some(class) if Foreign::of(class.name()).is_some() => {
                            // With no id, nothing names it and it is not
                            // listed to decide: it would go unseen.
                            if child.id().is_none() {
                                found.push(refused(
                                    CONTENT_NOT_MAPPED,
                                    id,
                                    Some(child.local_name()),
                                ));
                            }
                            kept_refusals(&child, class.name(), &mut found);
                        }
                        _ => found.push(refused(
                            CONTENT_NOT_MAPPED,
                            child.id().unwrap_or(id),
                            Some(child.local_name()),
                        )),
                    }
                }
                PreservedChild::Text(text) if !text.trim().is_empty() => {
                    found.push(refused(CONTENT_NOT_MAPPED, id, None));
                }
                PreservedChild::Text(_) => {}
                _ => found.push(refused(CONTENT_NOT_MAPPED, id, None)),
            }
        }
    }
    found
}

/// What a Context, choice or away context holds that the import does not
/// carry: an attribute not its class's, one not a boolean, or a child other
/// than its one `name` and its `description`s.
fn kept_refusals(element: &PreservedElement<'_>, class: &str, found: &mut Vec<Refused>) {
    let id = element.id().unwrap_or_default();
    for attribute in element.attributes() {
        if identifying(&attribute) {
            continue;
        }
        let name = attribute.name();
        let unmapped = attribute.namespace().is_some() || !mapped(class).contains(&name);
        if unmapped || (name != "citedElement" && boolean(attribute.value()).is_none()) {
            found.push(refused(ATTRIBUTE_NOT_MAPPED, id, Some(name)));
        }
    }
    let mut named = false;
    for child in element.children() {
        match child {
            // One name (SACM 2.3 §8.6, `name [1]`): a second would go unseen.
            PreservedChild::Element(child)
                if child.local_name() == "name" && !named && name_of(&child).is_some() =>
            {
                named = true;
            }
            PreservedChild::Element(child)
                if child.local_name() == "description" && values_of(&child).is_some() => {}
            PreservedChild::Element(child) => {
                found.push(refused(CONTENT_NOT_MAPPED, id, Some(child.local_name())));
            }
            PreservedChild::Text(text) if !text.trim().is_empty() => {
                found.push(refused(CONTENT_NOT_MAPPED, id, None));
            }
            PreservedChild::Text(_) => {}
            _ => found.push(refused(CONTENT_NOT_MAPPED, id, None)),
        }
    }
}

/// The attributes of `element` other than those that identify it, by name.
fn plain_attributes<'a>(element: &PreservedElement<'a>) -> Vec<PreservedAttribute<'a>> {
    element
        .attributes()
        .filter(|attribute| !identifying(attribute))
        .collect()
}

/// A `<name content=".." lang=".."/>` as a LangString; `None` for any other
/// form, and for an element of a namespace: SACM's XMI qualifies no
/// property, so it is another tool's.
fn name_of(name: &PreservedElement<'_>) -> Option<LangString> {
    if name.namespace().is_some() {
        return None;
    }
    let mut content = None;
    let mut lang = None;
    for attribute in name.attributes() {
        match (attribute.namespace(), attribute.name()) {
            (None, "content") => content = Some(attribute.value()),
            (None, "lang") => lang = Some(attribute.value()),
            _ => return None,
        }
    }
    if name.children().any(|child| !blank(&child)) {
        return None;
    }
    let text = LangString::new(content?);
    Some(match lang {
        Some(lang) => text.with_lang(lang),
        None => text,
    })
}

fn blank(child: &PreservedChild<'_>) -> bool {
    matches!(child, PreservedChild::Text(text) if text.trim().is_empty())
}

/// A `<description><content><value lang=".." content=".."/>…</content></description>`
/// as its values; `None` for any other form, as [`name_of`].
fn values_of(description: &PreservedElement<'_>) -> Option<Vec<LangString>> {
    if description.namespace().is_some() {
        return None;
    }
    if description
        .attributes()
        .any(|attribute| !identifying(&attribute))
    {
        return None;
    }
    let mut values = Vec::new();
    for child in description.children() {
        let PreservedChild::Element(content) = child else {
            if blank(&child) {
                continue;
            }
            return None;
        };
        if content.namespace().is_some()
            || content.local_name() != "content"
            || content.attributes().next().is_some()
        {
            return None;
        }
        for value in content.children() {
            let PreservedChild::Element(value) = value else {
                if blank(&value) {
                    continue;
                }
                return None;
            };
            if value.local_name() != "value" {
                return None;
            }
            values.push(name_of(&value)?);
        }
    }
    Some(values)
}

/// A Context, choice or away context as captured before its holder's
/// preserved content is discarded.
struct Captured {
    id: String,
    class: Foreign,
    holder: ElementId,
    name: LangString,
    /// Each with its `xmi:id`, when it has one.
    descriptions: Vec<(Option<String>, Vec<LangString>)>,
    public: bool,
    uninstantiated: bool,
    cited: Option<String>,
    citation: bool,
}

/// A `SupportedBy` or `InContextOf` that names one of those, left as read:
/// in GSN's direction, its conclusions its sources.
struct Line {
    id: String,
    holder: ElementId,
    name: Option<LangString>,
    support: bool,
    conclusions: Vec<String>,
    premises: Vec<String>,
    ball: Option<MultiplicityKind>,
}

fn ball_of(element: SacmElement<'_>) -> Option<MultiplicityKind> {
    let attributes = attributes(element);
    if attributes.many {
        Some(MultiplicityKind::Many)
    } else if attributes.optional {
        Some(MultiplicityKind::Optional)
    } else {
        None
    }
}

/// `document`, a GSN Metamodel file as read, made into a SACM 2.3 case, as
/// the module says. `language` is the one the views compared are read in.
///
/// # Errors
///
/// Every reason the file is not imported, as [`Refused`]: what
/// [`refusals`] finds, else the first step
/// that cannot be made, else every element or line the imported case
/// would draw otherwise.
pub fn import(document: &Document, language: &str) -> Result<Document, Vec<Refused>> {
    let found = refusals(document);
    if !found.is_empty() {
        return Err(found);
    }
    let captured = capture(document);
    let kept_ids: HashSet<&str> = captured.iter().map(|kept| kept.id.as_str()).collect();
    let lines = lines_to(document, &kept_ids).map_err(|one| vec![one])?;
    // Nothing else may name them: a typed reference the discard would scrub.
    for kept in &captured {
        for referrer in document.referrers(&kept.id) {
            let holder = referrer.holder();
            let line = lines.iter().any(|line| line.id == holder.id().as_str());
            if !line {
                return Err(vec![refused(NOT_CARRIED, holder.id().as_str(), None)]);
            }
        }
    }
    let marked: Vec<(ElementId, String, super::Attributes)> = document
        .elements()
        .filter_map(|element| {
            let class = gsn_class(element)?;
            Some((element.id().clone(), class.to_owned(), attributes(element)))
        })
        .collect();

    let mut imported = document.clone();
    discard(&mut imported, &captured)?;
    declare(&mut imported, &marked)?;
    evidence(document, &mut imported, &marked)?;
    for kept in captured
        .iter()
        .filter(|kept| kept.class != Foreign::AwayContext)
        .chain(
            captured
                .iter()
                .filter(|kept| kept.class == Foreign::AwayContext),
        )
    {
        carry(&mut imported, kept, &lines, &captured)?;
    }
    // The balls of the lines that stay, on the element at the lower end.
    for (id, class, _) in &marked {
        if class != "SupportedBy" && class != "InContextOf" {
            continue;
        }
        let Some(line) = document.get(id.as_str()) else {
            continue;
        };
        if lines.iter().any(|captured| captured.id == id.as_str()) {
            continue;
        }
        // Turned round as read, its source is its premise; a line left in
        // GSN's direction that is none of those is not carried: the case
        // would say it the other way round, and no diagram draws it.
        if in_gsn_direction(document, line) {
            return Err(vec![refused(NOT_CARRIED, id.as_str(), None)]);
        }
        let Some(ball) = ball_of(line) else {
            continue;
        };
        let [lower] = line.sources() else {
            return Err(vec![refused(NOT_CARRIED, id.as_str(), None)]);
        };
        ball_on(&mut imported, lower, ball)?;
    }
    // Public: a citation in an interface of its module (W67).
    let public: Vec<String> = marked
        .iter()
        .filter(|(_, _, attributes)| attributes.public)
        .map(|(id, _, _)| id.as_str().to_owned())
        .chain(
            captured
                .iter()
                .filter(|kept| kept.public)
                .map(|kept| kept.id.clone()),
        )
        .collect();
    let shown = view::view(&imported, language);
    commands::set_all_public(&mut imported, &shown, &public)
        .map_err(|(at, error)| vec![refused(NOT_CARRIED, &public[at], Some(&add_code(error)))])?;
    // Each Strategy folded into the inference above it (W39). One view
    // serves every fold: W39 reads only what kind each node is and where it
    // is held, which no fold changes, the rest from the document.
    let shown = view::view(&imported, language);
    for (id, class, _) in &marked {
        if class != "Strategy" {
            continue;
        }
        if let Err(error) = commands::fold_strategy(&mut imported, &shown, id.as_str()) {
            return Err(vec![refused(
                STRATEGY_NOT_FOLDED,
                id.as_str(),
                Some(&add_code(error)),
            )]);
        }
    }
    if let Some(left) = imported
        .elements()
        .find(|element| element.has_preserved_content())
    {
        return Err(vec![refused(CONTENT_NOT_MAPPED, left.id().as_str(), None)]);
    }
    // A choice whose line in carries a ball is abstract by it (G5-Q1),
    // which the file's Choice, drawn neutral, does not show.
    let abstract_choices: HashSet<&str> = captured
        .iter()
        .filter(|kept| kept.class == Foreign::Choice)
        .filter(|kept| {
            lines
                .iter()
                .any(|line| line.ball.is_some() && line.premises.contains(&kept.id))
        })
        .map(|kept| kept.id.as_str())
        .collect();
    let changed = compare(
        &view::view(document, language),
        &view::view(&imported, language),
        &captured,
        &abstract_choices,
    );
    if !changed.is_empty() {
        return Err(changed
            .into_iter()
            .map(|id| refused(NOT_CARRIED, &id, None))
            .collect());
    }
    Ok(imported)
}

/// The code of why a command refused: its refusal's, or libSACM's.
fn add_code(error: commands::AddError) -> String {
    match error {
        commands::AddError::Refused(refusal) => refusal.code().to_owned(),
        commands::AddError::Edit(error) => error.code().as_str().to_owned(),
    }
}

/// Each Context, choice and away context, with what the import carries of it.
fn capture(document: &Document) -> Vec<Captured> {
    document
        .preserved_elements()
        .filter_map(|element| {
            let class = element.class()?;
            if !NAMESPACES.contains(&class.namespace()) {
                return None;
            }
            let class = Foreign::of(class.name())?;
            let id = element.id()?.to_owned();
            let holder = element.holder()?.id().clone();
            let attributes = plain_attributes(&element);
            let flag = |name: &str| {
                attributes
                    .iter()
                    .find(|attribute| attribute.name() == name)
                    .and_then(|attribute| boolean(attribute.value()))
                    == Some(true)
            };
            let mut name = None;
            let mut descriptions = Vec::new();
            for child in element.children() {
                let PreservedChild::Element(child) = child else {
                    continue;
                };
                match child.local_name() {
                    "name" => name = name_of(&child),
                    "description" => descriptions.extend(
                        values_of(&child).map(|values| (child.id().map(str::to_owned), values)),
                    ),
                    _ => {}
                }
            }
            Some(Captured {
                class,
                holder,
                name: name.unwrap_or_default(),
                descriptions,
                public: flag("isPublic"),
                uninstantiated: flag("uninstantiated"),
                citation: flag("isCitation"),
                cited: attributes
                    .iter()
                    .find(|attribute| attribute.name() == "citedElement")
                    .map(|attribute| attribute.value().trim().to_owned()),
                id,
            })
        })
        .collect()
}

/// Whether the relationship `line` holds nothing but its ends, its name and
/// v2.2's `asserted`, so that one made in its place says all it says: no
/// description or tag, no other declaration, no reasoning or flag, no
/// `metaClaim`, which is its assurance claim point (E11), no `gid`, and no
/// end or child in another file.
fn holds_its_name_alone(line: SacmElement<'_>) -> bool {
    line.children().next().is_none()
        && line.proxies().is_empty()
        && line
            .assertion_declaration()
            .is_none_or(|declaration| declaration == AssertionDeclaration::Asserted)
        && !line.is_counter()
        && !line.is_abstract()
        && !line.is_citation()
        && line.gid().is_none()
        && line.uuid().is_none()
        && line.label().is_none()
        && line.name_id().is_none()
        && [
            ReferenceEnd::Reasoning,
            ReferenceEnd::MetaClaim,
            ReferenceEnd::CitedElement,
            ReferenceEnd::AbstractForm,
        ]
        .into_iter()
        .all(|end| line.references(end).is_empty())
        && [
            ReferenceEnd::Source,
            ReferenceEnd::Target,
            ReferenceEnd::Reasoning,
            ReferenceEnd::MetaClaim,
            ReferenceEnd::CitedElement,
            ReferenceEnd::AbstractForm,
        ]
        .into_iter()
        .all(|end| line.hrefs(end).is_empty())
}

/// Each line that names a Context, choice or away context: one left as
/// read, which goes with its holder's preserved content and is made again.
/// Refused when it holds anything that would go with it unseen
/// ([`holds_its_name_alone`]).
fn lines_to(document: &Document, kept: &HashSet<&str>) -> Result<Vec<Line>, Refused> {
    let mut lines = Vec::new();
    for element in document.elements() {
        if !is_gsn_line(element) {
            continue;
        }
        let names = element
            .sources()
            .iter()
            .chain(element.targets())
            .any(|id| kept.contains(id.as_str()));
        if !names {
            continue;
        }
        let id = element.id().as_str();
        let plain = holds_its_name_alone(element);
        let Some(holder) = commands::argument_package(element) else {
            return Err(refused(NOT_CARRIED, id, None));
        };
        if !plain {
            return Err(refused(NOT_CARRIED, id, None));
        }
        let ids = |ids: &[ElementId]| ids.iter().map(|id| id.as_str().to_owned()).collect();
        lines.push(Line {
            id: id.to_owned(),
            holder,
            name: element.name().cloned(),
            support: gsn_class(element) == Some("SupportedBy"),
            conclusions: ids(element.sources()),
            premises: ids(element.targets()),
            ball: ball_of(element),
        });
    }
    Ok(lines)
}

fn edit_refused(element: &str, error: &edit::EditError) -> Vec<Refused> {
    vec![refused(EDIT_REFUSED, element, Some(error.code().as_str()))]
}

fn apply(
    document: &mut Document,
    element: &str,
    operation: impl Into<Operation>,
) -> Result<(), Vec<Refused>> {
    edit::apply(document, operation)
        .map(|_| ())
        .map_err(|error| edit_refused(element, &error))
}

/// Discards every element's preserved content (LIB-EDIT-016): first each
/// that holds a Context, choice or away context, deleting the lines that
/// name them (made again by [`carry`]), then every other.
fn discard(document: &mut Document, captured: &[Captured]) -> Result<(), Vec<Refused>> {
    let mut holders: Vec<ElementId> = Vec::new();
    for kept in captured {
        if !holders.contains(&kept.holder) {
            holders.push(kept.holder.clone());
        }
    }
    for holder in holders {
        apply(
            document,
            holder.as_str(),
            DiscardPreservedContent::new(holder.clone())
                .with_reference_policy(ReferenceDeletePolicy::DeleteReferencingRelationships),
        )?;
    }
    let rest: Vec<ElementId> = document
        .elements()
        .filter(|element| element.has_preserved_content())
        .map(|element| element.id().clone())
        .collect();
    for id in rest {
        apply(
            document,
            id.as_str(),
            DiscardPreservedContent::new(id.clone()),
        )?;
    }
    Ok(())
}

/// The declarations and flags of the attribute table, and those of an
/// Assumption and a Justification, whose declaration v2.2 pins to
/// `asserted`.
fn declare(
    document: &mut Document,
    marked: &[(ElementId, String, super::Attributes)],
) -> Result<(), Vec<Refused>> {
    for (id, class, attributes) in marked {
        let declaration = match class.as_str() {
            "Assumption" => Some(AssertionDeclaration::Assumed),
            "Justification" => Some(AssertionDeclaration::Axiomatic),
            "Goal" if attributes.undeveloped || attributes.supported_by_contract => {
                Some(AssertionDeclaration::NeedsSupport)
            }
            _ => None,
        };
        if let Some(declaration) = declaration {
            apply(
                document,
                id.as_str(),
                SetAssertionDeclaration::new(id.clone(), declaration),
            )?;
        }
        // R29: the tag says which of the two `needsSupport` is; both set,
        // the contract's alone, as the view reads them.
        if class == "Goal" && attributes.supported_by_contract {
            apply(
                document,
                id.as_str(),
                CreateTaggedValue::new(
                    id.clone(),
                    LangString::new(SUPPORTED_BY_CONTRACT_KEY),
                    LangString::new("true"),
                ),
            )?;
        }
        // R39: a Strategy has no declaration, so a tag of its own.
        if class == "Strategy" && attributes.undeveloped {
            apply(
                document,
                id.as_str(),
                CreateTaggedValue::new(
                    id.clone(),
                    LangString::new(UNDEVELOPED_KEY),
                    LangString::new(UNDEVELOPED_VALUE),
                ),
            )?;
        }
        if attributes.uninstantiated {
            apply(
                document,
                id.as_str(),
                SetFlag::new(id.clone(), Flag::IsAbstract, true),
            )?;
        }
    }
    Ok(())
}

/// Each `SupportedBy` whose premise is a Solution, an `ArtifactReference`,
/// made the `AssertedEvidence` the editor writes for one (E3; decided by the
/// maintainer on 13 December 2026): kept as the `AssertedInference` it is
/// declared, R11 would draw the Solution neutral. The same id, name and
/// ends; refused when it holds anything else, or its premises are not all
/// such, as GSN never mixes them in one line.
fn evidence(
    document: &Document,
    imported: &mut Document,
    marked: &[(ElementId, String, super::Attributes)],
) -> Result<(), Vec<Refused>> {
    for (id, class, _) in marked {
        if class != "SupportedBy" {
            continue;
        }
        let Some(line) = document.get(id.as_str()) else {
            continue;
        };
        if in_gsn_direction(document, line) {
            continue;
        }
        let artifact = |premise: &ElementId| {
            document
                .get(premise.as_str())
                .is_some_and(|premise| premise.kind() == SacmKind::ArtifactReference)
        };
        let sources = line.sources();
        if !sources.iter().any(artifact) {
            continue;
        }
        let not_carried = || vec![refused(NOT_CARRIED, id.as_str(), None)];
        let plain = sources.iter().all(artifact) && holds_its_name_alone(line);
        let (true, Some(target), Some(holder)) =
            (plain, line.target(), commands::argument_package(line))
        else {
            return Err(not_carried());
        };
        apply(imported, id.as_str(), edit::DeleteElement::new(id.clone()))?;
        apply(
            imported,
            id.as_str(),
            CreateAssertedEvidence::new(
                holder,
                line.name().cloned().unwrap_or_default(),
                sources.iter().cloned(),
                target.clone(),
            )
            .with_id(id.clone()),
        )?;
    }
    Ok(())
}

/// The multiplicity tag of `ball` on `lower` (R18), as W55 writes it.
fn ball_on(
    document: &mut Document,
    lower: &ElementId,
    ball: MultiplicityKind,
) -> Result<(), Vec<Refused>> {
    let value = match ball {
        MultiplicityKind::Many => "many",
        MultiplicityKind::Optional => "optional",
    };
    apply(
        document,
        lower.as_str(),
        CreateTaggedValue::new(
            lower.clone(),
            LangString::new(MULTIPLICITY_KEY),
            LangString::new(value),
        ),
    )
}

/// Whether `id` names a Goal of `document`: a Claim, no citation, declared
/// as a Goal is.
fn goal(document: &Document, id: &str) -> bool {
    document.get(id).is_some_and(|element| {
        element.kind() == SacmKind::Claim
            && !element.is_citation()
            && element.assertion_declaration().is_none_or(|declaration| {
                matches!(
                    declaration,
                    AssertionDeclaration::Asserted | AssertionDeclaration::NeedsSupport
                )
            })
    })
}

/// Makes `kept` the one way its class is carried (a Context as W5, a choice
/// as PT10, an away context as MX7), with its id, name and descriptions,
/// and the lines to it again, with theirs.
fn carry(
    document: &mut Document,
    kept: &Captured,
    lines: &[Line],
    captured: &[Captured],
) -> Result<(), Vec<Refused>> {
    let id = kept.id.as_str();
    let not_carried = || vec![refused(NOT_CARRIED, id, None)];
    let into: Vec<&Line> = lines
        .iter()
        .filter(|line| line.premises.iter().any(|premise| premise == id))
        .collect();
    let out: Vec<&Line> = lines
        .iter()
        .filter(|line| line.conclusions.iter().any(|conclusion| conclusion == id))
        .collect();
    match kept.class {
        Foreign::Context | Foreign::AwayContext => {
            // Context of each node an InContextOf runs from, and nothing else.
            if !out.is_empty() || into.iter().any(|line| line.support) {
                return Err(not_carried());
            }
            if kept.class == Foreign::AwayContext {
                let cites = kept.citation
                    && kept.cited.as_deref().is_some_and(|cited| {
                        captured.iter().any(|other| {
                            other.id == cited
                                && other.class == Foreign::Context
                                && other.holder != kept.holder
                        })
                    });
                if !cites {
                    return Err(not_carried());
                }
            }
            apply(
                document,
                id,
                CreateArtifactReference::new(kept.holder.clone(), kept.name.clone()).with_id(id),
            )?;
            if kept.class == Foreign::AwayContext {
                apply(document, id, SetFlag::new(id, Flag::IsCitation, true))?;
                let cited = kept.cited.clone().unwrap_or_default();
                apply(
                    document,
                    id,
                    SetReferences::new(id, ReferenceEnd::CitedElement, [cited]),
                )?;
            }
            describe(document, kept)?;
            for line in into {
                let ([conclusion], [_]) = (line.conclusions.as_slice(), line.premises.as_slice())
                else {
                    return Err(vec![refused(NOT_CARRIED, &line.id, None)]);
                };
                // In context of a node of the file: not of another
                // Context, choice or away context.
                if captured.iter().any(|other| other.id == *conclusion) {
                    return Err(vec![refused(NOT_CARRIED, &line.id, None)]);
                }
                apply(
                    document,
                    &line.id,
                    CreateAssertedContext::new(
                        line.holder.clone(),
                        line.name.clone().unwrap_or_default(),
                        [id],
                        conclusion.as_str(),
                    )
                    .with_id(line.id.as_str()),
                )?;
                if let Some(ball) = line.ball {
                    ball_on(document, &ElementId::from(id), ball)?;
                }
            }
        }
        Foreign::Choice => {
            // One line in from a Goal, lines out to Goals only (PT10; a
            // Strategy above or below a choice is refused, AF-EDIT-112).
            let [line_in] = into.as_slice() else {
                return Err(not_carried());
            };
            let ([above], [_]) = (line_in.conclusions.as_slice(), line_in.premises.as_slice())
            else {
                return Err(not_carried());
            };
            if !line_in.support || out.is_empty() || !goal(document, above) {
                return Err(not_carried());
            }
            let mut alternatives: Vec<String> = Vec::new();
            for line in &out {
                if !line.support || line.conclusions.len() != 1 {
                    return Err(not_carried());
                }
                for premise in &line.premises {
                    if !goal(document, premise) || premise == above {
                        return Err(not_carried());
                    }
                    if !alternatives.contains(premise) {
                        alternatives.push(premise.clone());
                    }
                }
            }
            apply(
                document,
                id,
                CreateArgumentReasoning::new(kept.holder.clone(), kept.name.clone()).with_id(id),
            )?;
            apply(
                document,
                id,
                CreateTaggedValue::new(id, LangString::new(ROLE_KEY), LangString::new(CHOICE_ROLE)),
            )?;
            describe(document, kept)?;
            let label = kept
                .descriptions
                .first()
                .into_iter()
                .flat_map(|(_, values)| values);
            if let Some(bound) = view::choice_label_bound(label.filter_map(|value| value.content()))
            {
                apply(
                    document,
                    id,
                    CreateTaggedValue::new(
                        id,
                        LangString::new(UPPER_BOUND_KEY),
                        LangString::new(bound.to_string()),
                    ),
                )?;
            }
            apply(
                document,
                &line_in.id,
                CreateAssertedInference::new(
                    line_in.holder.clone(),
                    line_in.name.clone().unwrap_or_default(),
                    alternatives.iter().map(String::as_str),
                    above.as_str(),
                )
                .with_id(line_in.id.as_str())
                .with_reasoning(id),
            )?;
            // A ball on the line into a choice is the choice's (G5-Q1); on a
            // line out, its alternative's.
            if let Some(ball) = line_in.ball {
                ball_on(document, &ElementId::from(id), ball)?;
                apply(document, id, SetFlag::new(id, Flag::IsAbstract, true))?;
            }
            for line in &out {
                if let Some(ball) = line.ball {
                    for premise in &line.premises {
                        ball_on(document, &ElementId::from(premise.as_str()), ball)?;
                    }
                }
            }
        }
    }
    if kept.uninstantiated {
        apply(document, id, SetFlag::new(id, Flag::IsAbstract, true))?;
    }
    Ok(())
}

/// The descriptions of `kept`, each with its id and all its values, on the
/// element made for it.
fn describe(document: &mut Document, kept: &Captured) -> Result<(), Vec<Refused>> {
    for (id, values) in &kept.descriptions {
        let content: MultiLangString = values.iter().cloned().collect();
        let mut made = CreateDescription::new(kept.id.as_str(), content);
        if let Some(id) = id {
            made = made.with_id(id.as_str());
        }
        apply(document, &kept.id, made)?;
    }
    Ok(())
}

/// What a node is drawn as, as the check compares it.
#[derive(Debug, PartialEq, Eq)]
struct Drawn<'v> {
    kind: Option<NodeKind>,
    undeveloped: bool,
    supported_by_contract: bool,
    uninstantiated: bool,
    defeated: bool,
    public: bool,
    identifier: &'v str,
    name: Option<&'v str>,
    statement: Option<&'v str>,
    name_language: Option<&'v str>,
    statement_language: Option<&'v str>,
    away: Option<&'v str>,
    reference: Option<&'v view::Reference>,
    module: Option<&'v str>,
}

fn drawn(node: &view::Node, kind: Option<NodeKind>) -> Drawn<'_> {
    Drawn {
        kind,
        undeveloped: node.undeveloped,
        supported_by_contract: node.supported_by_contract,
        uninstantiated: node.uninstantiated,
        defeated: node.defeated,
        public: node.public,
        identifier: &node.identifier,
        name: node.name.as_deref(),
        statement: node.statement.as_deref(),
        name_language: node.name_language.as_deref(),
        statement_language: node.statement_language.as_deref(),
        away: node.away.as_ref().map(|away| away.cites.as_str()),
        reference: node.reference.as_ref(),
        module: node.module.as_deref(),
    }
}

/// The ids of what `after` draws otherwise than `before`: each node whose
/// kind (the one decided, for a Context, choice or away context), marks or
/// texts differ, or that one of them lacks; each end of a line one of them
/// draws and the other does not, compared by its ends, kind, ball and
/// defeat, whatever relationship draws it; and each relationship with an
/// assurance claim point one of them draws and the other does not, compared
/// by the relationship, its line's ends and its claim.
fn compare(
    before: &View,
    after: &View,
    captured: &[Captured],
    abstract_choices: &HashSet<&str>,
) -> Vec<String> {
    let classes: HashMap<&str, Foreign> = captured
        .iter()
        .map(|kept| (kept.id.as_str(), kept.class))
        .collect();
    let cited: HashMap<&str, &str> = captured
        .iter()
        .filter(|kept| kept.class == Foreign::AwayContext)
        .filter_map(|kept| Some((kept.id.as_str(), kept.cited.as_deref()?)))
        .collect();
    let mut changed: Vec<String> = Vec::new();
    let mut noted: HashSet<String> = HashSet::new();
    let mut note = |id: &str| {
        if noted.insert(id.to_owned()) {
            changed.push(id.to_owned());
        }
    };
    let expected = |node: &view::Node| match classes.get(node.id.as_str()) {
        Some(Foreign::Context | Foreign::AwayContext) => Some(NodeKind::Context),
        Some(Foreign::Choice) => Some(NodeKind::Choice),
        None => Some(node.kind),
    };
    let made_by_id: HashMap<&str, &view::Node> = after
        .nodes
        .iter()
        .map(|made| (made.id.as_str(), made))
        .collect();
    let before_ids: HashSet<&str> = before.nodes.iter().map(|node| node.id.as_str()).collect();
    for node in &before.nodes {
        let made = made_by_id.get(node.id.as_str()).copied();
        let same = made.is_some_and(|made| {
            let mut was = drawn(node, expected(node));
            let now = drawn(made, Some(made.kind));
            // An away context shows what it cites, its identifier and
            // texts the cited Context's (R25, MX3), its own kept and not
            // drawn (R12): the citation is what the import adds, the
            // file's AwayContext drawing none.
            if abstract_choices.contains(node.id.as_str()) {
                was.uninstantiated = true;
            }
            if classes.get(node.id.as_str()) == Some(&Foreign::AwayContext) {
                was.away = cited.get(node.id.as_str()).copied();
                was.identifier = now.identifier;
                was.name = now.name;
                was.statement = now.statement;
                was.name_language = now.name_language;
                was.statement_language = now.statement_language;
            }
            was == now
        });
        if !same {
            note(&node.id);
        }
    }
    for made in &after.nodes {
        if !before_ids.contains(made.id.as_str()) {
            note(&made.id);
        }
    }
    let key = |edge: &view::Edge| {
        (
            edge.from.clone(),
            edge.to.clone(),
            edge.kind,
            edge.multiplicity
                .as_ref()
                .map(|ball| (ball.kind, ball.label.clone())),
            edge.defeated,
        )
    };
    let mut left: HashMap<_, usize> = HashMap::new();
    for edge in &after.edges {
        *left.entry(key(edge)).or_default() += 1;
    }
    for edge in &before.edges {
        match left.get_mut(&key(edge)) {
            Some(count) if *count > 0 => *count -= 1,
            _ => note(&edge.relationship),
        }
    }
    let mut extra: Vec<_> = left
        .into_iter()
        .filter(|(_, count)| *count > 0)
        .map(|(key, _)| key)
        .collect();
    extra.sort_by(|a, b| (&a.0, &a.1).cmp(&(&b.0, &b.1)));
    for (from, to, ..) in extra {
        note(&from);
        note(&to);
    }
    // Exactly: a line made again, or folded, holds no metaClaim, so a
    // relationship with one keeps its id, and a claim on another is moved.
    let point = |acp: &view::Acp| {
        [&acp.relationship, &acp.from, &acp.to, &acp.claim].map(|part| part.clone())
    };
    let mut points: Vec<_> = after.acps.iter().map(point).collect();
    for acp in &before.acps {
        match points.iter().position(|made| *made == point(acp)) {
            Some(at) => {
                points.swap_remove(at);
            }
            None => note(&acp.relationship),
        }
    }
    points.sort_unstable();
    for [relationship, ..] in &points {
        note(relationship);
    }
    changed
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A view of `top`, supported by `sub` and that by `low`, each line's
    /// confidence claimed by `conf`.
    fn view_of_lines() -> View {
        let text = r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="a"><name content="A"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="top"><name content="top"/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="sub"><name content="sub"/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="low"><name content="low"/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="conf"><name content="conf"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="i1" source="sub" target="top" metaClaim="conf"><name content="i1"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="i2" source="low" target="sub"><name content="i2"/></argumentElement>
  </argumentPackage>
</sacm:AssuranceCasePackage>"#;
        let document = sacm::xmi::read(text.as_bytes(), &sacm::xmi::ReadOptions::default())
            .unwrap_or_else(|error| panic!("setup: {error:?}"))
            .into_document();
        view::view(&document, "en")
    }

    fn changed(before: &View, after: &View) -> Vec<String> {
        compare(before, after, &[], &HashSet::new())
    }

    #[test]
    fn a_line_that_is_defeated_in_one_view_alone_is_a_change() {
        let after = view_of_lines();
        assert!(changed(&after, &after).is_empty(), "setup");
        let mut before = view_of_lines();
        before.edges[0].defeated = true;
        assert!(!changed(&before, &after).is_empty());
    }

    #[test]
    fn an_assurance_claim_point_that_goes_is_a_change() {
        let before = view_of_lines();
        assert_eq!(before.acps.len(), 1, "setup");
        let mut after = view_of_lines();
        after.acps.clear();
        assert_eq!(changed(&before, &after), ["i1"]);
    }

    #[test]
    fn an_assurance_claim_point_that_comes_is_a_change() {
        let after = view_of_lines();
        let mut before = view_of_lines();
        before.acps.clear();
        assert_eq!(changed(&before, &after), ["i1"]);
        // And one there twice where it was once.
        let mut after = view_of_lines();
        after.acps.push(after.acps[0].clone());
        assert_eq!(changed(&view_of_lines(), &after), ["i1"]);
    }

    #[test]
    fn an_assurance_claim_point_on_another_relationship_is_a_change() {
        // Two relationships draw the same line: the claim is of the first.
        let two = || {
            let mut view = view_of_lines();
            let mut second = view.edges[0].clone();
            second.relationship = "i9".to_owned();
            view.edges.push(second);
            view
        };
        let before = two();
        let mut after = two();
        after.acps[0].relationship = "i9".to_owned();
        assert_eq!(changed(&before, &after), ["i1", "i9"]);
        // Nor is it the claim of the first when the first is gone: made
        // again, a relationship holds no claim.
        after.edges.remove(0);
        after.edges.push(after.edges[1].clone());
        assert_eq!(changed(&before, &after), ["i1", "i9"]);
    }

    #[test]
    fn each_assurance_claim_point_is_its_own_relationships_in_any_order() {
        // `i1` and `i9` at the same ends with the same claim, then `i1`'s
        // gone and one of `i2`'s come.
        let mut before = view_of_lines();
        let mut second = before.acps[0].clone();
        second.relationship = "i9".to_owned();
        before.acps.push(second);
        let mut second = before.edges[0].clone();
        second.relationship = "i9".to_owned();
        before.edges.push(second);
        let mut after = before.clone();
        after.edges[0].relationship = "i2".to_owned();
        after.acps[0].relationship = "i2".to_owned();
        assert_eq!(changed(&before, &after), ["i1", "i2"]);
        after.acps.reverse();
        assert_eq!(changed(&before, &after), ["i1", "i2"]);
        after.acps[1].relationship = "i1".to_owned();
        assert!(changed(&before, &after).is_empty());
    }
}
