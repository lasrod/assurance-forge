//! What a GSN Metamodel file holds that the view reads beside SACM (GSN
//! Metamodel files plan, GF-1, GM3): the GSN attributes held with an element
//! read as a GSN class, and the elements of the three GSN classes with no
//! SACM 2.3 class (Context, Choice, AwayContext), which libSACM keeps whole
//! as preserved content. Each is read by value, as libSACM gives it
//! (`SacmElement::preserved_attributes`, `Document::preserved_elements`);
//! nothing here changes the document.
//!
//! The attributes are those v2.2 Figure 2 gives each class, read by the
//! mapping record's attribute table (`docs/standards/sacm-gsn-mapping.md`,
//! "Attribute mappings for pure-SACM export"): `undeveloped` is the
//! undeveloped decorator (R3), `uninstantiated` the uninstantiated one (R13),
//! `toBeSupportedByContract` the to-be-supported-by-contract one (R29),
//! `isPublic` the public one (R26), and a line's `isMany` and `isOptional`
//! its ball (R18, E13).

use sacm::model::{Document, PreservedAttribute, PreservedChild, PreservedElement, SacmElement};

pub mod import;

/// The three GSN namespaces (mapping record, "Namespaces").
pub const NAMESPACES: [&str; 3] = [
    "http://scsc.acwg.gsn/2.0",
    "http://acwg.org/3.0/gsn",
    "http://org.eclipse.acme/1.0/gsn",
];

/// The GSN class `element` was read as, its local name, when a GSN
/// Metamodel file's reader declared it a subclass of its SACM class (R1
/// extended); `None` for any other element.
pub fn gsn_class(element: SacmElement<'_>) -> Option<&str> {
    element
        .subclass()
        .filter(|class| NAMESPACES.contains(&class.namespace()))
        .map(|class| class.name())
}

/// Whether `element` is a GSN Metamodel `SupportedBy` or `InContextOf`,
/// whose ends GSN gives from the conclusion to the premise.
pub fn is_gsn_line(element: SacmElement<'_>) -> bool {
    matches!(gsn_class(element), Some("SupportedBy" | "InContextOf"))
}

/// Whether a GSN Metamodel `SupportedBy` or `InContextOf` is left as read,
/// in GSN's direction, from the conclusion to the premise: an id of its
/// source or its target names no element of `document`, such as a Context
/// kept as preserved content. The reader turns round only a line whose ids
/// all name elements (`af_api::gsn_metamodel`), and the view draws one left
/// as read in GSN's direction; both ask this.
pub fn in_gsn_direction(document: &Document, element: SacmElement<'_>) -> bool {
    is_gsn_line(element)
        && element
            .sources()
            .iter()
            .chain(element.targets())
            .any(|id| document.get(id.as_str()).is_none())
}

/// A GSN class with no SACM 2.3 class (mapping table: Context `[N]`,
/// Choice and AwayContext `[G]`), whose elements the view draws neutral
/// with their text and a code (GM3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Foreign {
    Context,
    Choice,
    AwayContext,
}

impl Foreign {
    fn of(name: &str) -> Option<Self> {
        match name {
            "Context" => Some(Foreign::Context),
            "Choice" => Some(Foreign::Choice),
            "AwayContext" => Some(Foreign::AwayContext),
            _ => None,
        }
    }
}

/// Which GSN class with no SACM class `element` is of, or `None`.
pub fn foreign(element: &PreservedElement<'_>) -> Option<Foreign> {
    let class = element.class()?;
    NAMESPACES
        .contains(&class.namespace())
        .then(|| Foreign::of(class.name()))
        .flatten()
}

/// An element of a GSN class with no SACM class, kept whole by libSACM as
/// preserved content of the package that holds it.
#[derive(Debug)]
pub struct Kept<'d> {
    /// Its `xmi:id`, which the lines to it name.
    pub id: &'d str,
    pub class: Foreign,
    /// The SACM element that holds it: its module.
    pub holder: SacmElement<'d>,
    /// Its `name`'s content (T2).
    pub name: Option<String>,
    /// Its description's text in `language`, else its first (T3).
    pub statement: Option<String>,
    /// The `lang` of its name, and of the value `statement` is (WCAG
    /// 3.1.2); `None` for none.
    pub name_language: Option<String>,
    pub statement_language: Option<String>,
    /// v2.2 gives a Context `isPublic` and `uninstantiated` (Figure 2).
    pub public: bool,
    pub uninstantiated: bool,
    /// What an AwayContext cites: its `citedElement`, trimmed; `None` for
    /// any other class, or one that names none.
    pub cites: Option<String>,
}

/// Every element of `document` kept as preserved content whose class is a
/// GSN class with no SACM class, with an id and held by a SACM element, in
/// holder order; texts in `language`.
pub fn kept<'d>(document: &'d Document, language: &str) -> Vec<Kept<'d>> {
    document
        .preserved_elements()
        .filter_map(|element| {
            let class = foreign(&element)?;
            let id = element.id()?;
            let holder = element.holder()?;
            let attributes: Vec<PreservedAttribute<'d>> = element
                .attributes()
                .filter(|attribute| attribute.namespace().is_none())
                .collect();
            let context = class == Foreign::Context;
            let (statement_language, statement) = statement_of(&element, language).unzip();
            Some(Kept {
                id,
                class,
                holder,
                name: name_of(&element),
                name_language: name_language_of(&element),
                statement,
                statement_language: statement_language.flatten(),
                public: context && flag(&attributes, "isPublic") == Some(true),
                uninstantiated: context && flag(&attributes, "uninstantiated") == Some(true),
                cites: (class == Foreign::AwayContext)
                    .then(|| {
                        attributes
                            .iter()
                            .find(|attribute| attribute.name() == "citedElement")
                            .map(|attribute| attribute.value().trim().to_owned())
                    })
                    .flatten()
                    .filter(|cited| !cited.is_empty()),
            })
        })
        .collect()
}

/// The GSN attributes held with an element read as a GSN class, as v2.2
/// Figure 2 gives them to its class; each `false` when absent, not a
/// boolean, or not its class's.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Attributes {
    /// A Goal's or a Strategy's `undeveloped`.
    pub undeveloped: bool,
    /// A Goal's, a Strategy's or a Solution's `uninstantiated`.
    pub uninstantiated: bool,
    /// A Goal's `toBeSupportedByContract`.
    pub supported_by_contract: bool,
    /// A Goal's or a Solution's `isPublic`.
    pub public: bool,
    /// A `SupportedBy`'s or an `InContextOf`'s `isMany` and `isOptional`.
    pub many: bool,
    pub optional: bool,
}

/// The GSN attributes of `element`; all `false` for an element not read as
/// a GSN class.
pub fn attributes(element: SacmElement<'_>) -> Attributes {
    let Some(class) = gsn_class(element) else {
        return Attributes::default();
    };
    let held: Vec<PreservedAttribute<'_>> = element
        .preserved_attributes()
        .filter(|attribute| attribute.namespace().is_none())
        .collect();
    let set = |name: &str| flag(&held, name) == Some(true);
    match class {
        "Goal" => Attributes {
            undeveloped: set("undeveloped"),
            uninstantiated: set("uninstantiated"),
            supported_by_contract: set("toBeSupportedByContract"),
            public: set("isPublic"),
            ..Attributes::default()
        },
        "Strategy" => Attributes {
            undeveloped: set("undeveloped"),
            uninstantiated: set("uninstantiated"),
            ..Attributes::default()
        },
        "Solution" => Attributes {
            uninstantiated: set("uninstantiated"),
            public: set("isPublic"),
            ..Attributes::default()
        },
        "SupportedBy" | "InContextOf" => Attributes {
            many: set("isMany"),
            optional: set("isOptional"),
            ..Attributes::default()
        },
        _ => Attributes::default(),
    }
}

/// Whether `view`, the view of the document that holds `element`, draws
/// `element` as the GSN class it was read as, so that its class being kept
/// as its subclass is a note about the file's format the view fully
/// accounts for (#1023). Read from what the view drew: a Goal, Strategy,
/// Solution, Assumption or Justification is a node of that kind, an away
/// one an away element of it (R19, R25), a module or contract module
/// reference a node of that kind (R27, R28), a SupportedBy or InContextOf a
/// line of that kind, and a Module or ContractModule the module of a node
/// drawn. One drawn neutral, such as an away element whose citation does
/// not resolve, or not drawn at all, is not.
pub fn draws_class(element: SacmElement<'_>, view: &crate::view::View) -> bool {
    use crate::view::{EdgeKind, NodeKind};
    let Some(class) = gsn_class(element) else {
        return false;
    };
    let id = element.id().as_str();
    let node = || view.nodes.iter().find(|node| node.id == id);
    let core = |kind: NodeKind| node().is_some_and(|node| node.kind == kind && node.away.is_none());
    let away = |kind: NodeKind| node().is_some_and(|node| node.kind == kind && node.away.is_some());
    let line = |kind: EdgeKind| {
        view.edges
            .iter()
            .any(|edge| edge.relationship == id && !edge.to_relationship && edge.kind == kind)
    };
    match class {
        "Goal" => core(NodeKind::Goal),
        "Strategy" => core(NodeKind::Strategy),
        "Solution" => core(NodeKind::Solution),
        "Assumption" => core(NodeKind::Assumption),
        "Justification" => core(NodeKind::Justification),
        "AwayGoal" => away(NodeKind::Goal),
        "AwaySolution" => away(NodeKind::Solution),
        "AwayAssumption" => away(NodeKind::Assumption),
        "AwayJustification" => away(NodeKind::Justification),
        "ModuleReference" => node().is_some_and(|node| node.kind == NodeKind::ModuleReference),
        "ContractModuleReference" => {
            node().is_some_and(|node| node.kind == NodeKind::ContractReference)
        }
        "SupportedBy" => line(EdgeKind::SupportedBy),
        "InContextOf" => line(EdgeKind::InContextOf),
        "Module" | "ContractModule" => view
            .nodes
            .iter()
            .any(|node| node.module.as_deref() == Some(id) || node.contract.as_deref() == Some(id)),
        _ => false,
    }
}

/// Whether `view`, the view of the document that holds `element`, draws
/// the GSN attribute `name` held with it, so that its being kept is a note
/// about the file's format the view fully accounts for (#1023). Read from
/// what the view drew, not from its rules: `name` is one of the attributes
/// [`attributes`] reads for `element`'s GSN class, as a boolean, on no
/// citation (which shows what it cites instead, R19), and
///
/// - for a node's attribute (`undeveloped`, `uninstantiated`,
///   `toBeSupportedByContract`, `isPublic`), `element` is drawn as a node
///   whose decoration is what the attribute says: one that the view
///   clears, such as an `undeveloped` R29 excludes, is not drawn;
/// - for a line's (`isMany`, `isOptional`), `element` is drawn as a line
///   whose ball is what the attribute says: one set beside the other
///   (AF-VIEW-016), with no line drawn, or whose ball another tag gave
///   (R18), is not drawn.
pub fn draws_attribute(element: SacmElement<'_>, name: &str, view: &crate::view::View) -> bool {
    let Some(class) = gsn_class(element) else {
        return false;
    };
    let read: &[&str] = match class {
        "Goal" => &[
            "undeveloped",
            "uninstantiated",
            "toBeSupportedByContract",
            "isPublic",
        ],
        "Strategy" => &["undeveloped", "uninstantiated"],
        "Solution" => &["uninstantiated", "isPublic"],
        "SupportedBy" | "InContextOf" => &["isMany", "isOptional"],
        _ => &[],
    };
    if !read.contains(&name) || element.is_citation() {
        return false;
    }
    let held: Vec<PreservedAttribute<'_>> = element
        .preserved_attributes()
        .filter(|attribute| attribute.namespace().is_none())
        .collect();
    let Some(value) = flag(&held, name) else {
        return false;
    };
    let id = element.id().as_str();
    match name {
        "isMany" | "isOptional" => {
            let set = attributes(element);
            if set.many && set.optional {
                return false;
            }
            let kind = if name == "isMany" {
                crate::view::MultiplicityKind::Many
            } else {
                crate::view::MultiplicityKind::Optional
            };
            let lines: Vec<&crate::view::Edge> = view
                .edges
                .iter()
                .filter(|edge| {
                    edge.relationship == id
                        && !edge.to_relationship
                        && matches!(
                            edge.kind,
                            crate::view::EdgeKind::SupportedBy | crate::view::EdgeKind::InContextOf
                        )
                })
                .collect();
            !lines.is_empty()
                && lines.iter().all(|edge| {
                    edge.multiplicity
                        .as_ref()
                        .is_some_and(|ball| ball.kind == kind)
                        == value
                })
        }
        _ => view
            .nodes
            .iter()
            .find(|node| node.id == id)
            .is_some_and(|node| {
                let drawn = match name {
                    "undeveloped" => node.undeveloped,
                    "uninstantiated" => node.uninstantiated,
                    "toBeSupportedByContract" => node.supported_by_contract,
                    _ => node.public,
                };
                drawn == value
            }),
    }
}

/// The value of the attribute `name` among `attributes` as an XML Schema
/// boolean (`true`, `false`, `1`, `0`, with white space about it); `None`
/// when it is not there or not one.
fn flag(attributes: &[PreservedAttribute<'_>], name: &str) -> Option<bool> {
    let value = attributes
        .iter()
        .find(|attribute| attribute.name() == name)?
        .value()
        .trim();
    match value {
        "true" | "1" => Some(true),
        "false" | "0" => Some(false),
        _ => None,
    }
}

/// The child elements of `element` named `local`, in order.
fn children<'a>(
    element: &PreservedElement<'a>,
    local: &'a str,
) -> impl Iterator<Item = PreservedElement<'a>> + use<'a> {
    element.children().filter_map(move |child| match child {
        PreservedChild::Element(child) if child.local_name() == local => Some(child),
        _ => None,
    })
}

/// The `content` attribute of `element`.
fn content<'a>(element: &PreservedElement<'a>) -> Option<&'a str> {
    element
        .attributes()
        .find(|attribute| attribute.namespace().is_none() && attribute.name() == "content")
        .map(|attribute| attribute.value())
}

/// SACM's name, `<name content="..."/>` (SACM 2.3 §8.2, a LangString).
fn name_of(element: &PreservedElement<'_>) -> Option<String> {
    let name = children(element, "name").next()?;
    content(&name).map(str::to_owned)
}

/// The `lang` of its `name`, if it has one and the name reads as something.
fn name_language_of(element: &PreservedElement<'_>) -> Option<String> {
    let name = children(element, "name").next()?;
    content(&name).filter(|text| !text.trim().is_empty())?;
    name.attributes()
        .find(|attribute| attribute.name() == "lang")
        .map(|attribute| attribute.value().to_owned())
}

/// The first description's text in `language` (its `lang`, or its primary
/// language subtag), else its first value: SACM's
/// `<description><content><value lang="en" content="..."/></content></description>`.
/// With the value's `lang`.
fn statement_of(
    element: &PreservedElement<'_>,
    language: &str,
) -> Option<(Option<String>, String)> {
    let description = children(element, "description").next()?;
    let values: Vec<(Option<&str>, &str)> = children(&description, "content")
        .flat_map(|content_of| children(&content_of, "value").collect::<Vec<_>>())
        .filter_map(|value| {
            let lang = value
                .attributes()
                .find(|attribute| attribute.name() == "lang")
                .map(|attribute| attribute.value());
            content(&value).map(|text| (lang, text))
        })
        .collect();
    let primary = |tag: &str| tag.split('-').next().unwrap_or(tag).to_ascii_lowercase();
    let wanted = primary(language);
    values
        .iter()
        .find(|(lang, _)| lang.is_some_and(|lang| lang.eq_ignore_ascii_case(language)))
        .or_else(|| {
            values
                .iter()
                .find(|(lang, _)| lang.is_some_and(|lang| primary(lang) == wanted))
        })
        .or_else(|| values.first())
        .map(|(lang, text)| (lang.map(str::to_owned), (*text).to_owned()))
}
