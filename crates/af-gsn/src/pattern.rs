//! A pattern file (TP2, TP3 of `docs/roadmap/pattern-templates.md`; W64 and
//! R24 of `docs/standards/sacm-gsn-mapping.md`).
//!
//! A file is a pattern when every element at its top is an abstract
//! `AssuranceCasePackage`: SACM 2.3 §8.2 gives `isAbstract` "to indicate
//! whether an element is part of a pattern or template", on any element, and
//! §9.2 makes the `AssuranceCasePackage` the unit a file exchanges. Its
//! identifier and version are tagged values of that package (TP3): SACM has
//! no attribute for either.
//!
//! What a file is decides the editor (TP19): a pattern file is edited in the
//! pattern editor, where the uninstantiated mark, the balls and their labels
//! are set; a case only removes them (TP20, AF-EDIT-069).
//!
//! Its description (GSN v3 §1:3.4; TP4, R33): the name is the root
//! package's `name`, the intent its `description` (SACM 2.3 §8.9), and every
//! other topic a tagged value `assuranceForge.pattern.<topic>` of that
//! package; an element's own participant text is a tagged value
//! `assuranceForge.pattern.participant` of the element. Each topic but the
//! name, the identifier and the version is a `MultiLangString`, read in the
//! language shown as a statement is (T3). The commands that set them are
//! `commands::set_pattern_text` and `commands::set_text` with
//! `TextField::Participant` (W77, W78).

use sacm::model::{Document, SacmElement};

use af_terms::text::in_language;

/// The tagged value of a pattern's root package that holds its identifier
/// (TP3): what a catalogue knows it by (GSN v3 §1:3.4.1).
pub const PATTERN_IDENTIFIER_KEY: &str = "assuranceForge.pattern.identifier";

/// The tagged value of a pattern's root package that holds its version
/// (TP3): the author's text, compared as written.
pub const PATTERN_VERSION_KEY: &str = "assuranceForge.pattern.version";

/// Whether `document` is a pattern file (TP2, R24): it has an element at its
/// top, and every element there is an abstract `AssuranceCasePackage`. A
/// file with a case package beside a pattern package is a case.
pub fn is_pattern(document: &Document) -> bool {
    af_terms::scope::is_pattern_file(document)
}

/// The tagged value of an element of a pattern that holds its participant
/// text (TP4): what GSN v3 §1:3.4.6 asks of "each element", the element's
/// own. A `MultiLangString`, read in the language shown (T3).
pub const PATTERN_PARTICIPANT_KEY: &str = "assuranceForge.pattern.participant";

/// A topic of a pattern's description (GSN v3 §1:3.4; TP3, TP4). The
/// structure (§1:3.4.5) is the diagram itself, and each element's own
/// participant text is the element's (`TextField::Participant`), so neither
/// is one.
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
pub enum PatternTopic {
    /// The name (§1:3.4.2): the root package's `name`, one text (W16).
    Name,
    /// The identifier a catalogue knows it by (§1:3.4.1; TP3):
    /// `assuranceForge.pattern.identifier`, one text.
    Identifier,
    /// Its version, the author's text (TP3): `assuranceForge.pattern.version`,
    /// one text.
    Version,
    /// Its aliases (§1:3.4.2): `assuranceForge.pattern.alias`. A translated
    /// name is one, since the name is one text (TP4).
    Alias,
    /// What it aims to achieve (§1:3.4.3): the root package's `description`.
    Intent,
    /// Why it was created (§1:3.4.4).
    Motivation,
    /// A description of each element (§1:3.4.6), as a whole.
    Participants,
    /// How the elements work together (§1:3.4.7).
    Collaboration,
    /// When it applies, and what context it needs (§1:3.4.8).
    Applicability,
    /// What work remains once it is applied (§1:3.4.9).
    Consequences,
    /// How it is applied: hints and pitfalls (§1:3.4.10).
    Implementation,
    /// Examples (§1:3.4.11).
    Examples,
    /// Known uses (§1:3.4.12).
    KnownUses,
    /// Related patterns (§1:3.4.13).
    RelatedPatterns,
}

/// Where a topic is held in SACM (TP4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Carrier {
    /// The root package's `name`: one `LangString` (§8.6).
    Name,
    /// The root package's first `description` (§8.9), read in the language
    /// shown (T3) and set as a statement is (W17).
    Description,
    /// A tagged value of the root package with this key: one text, its first
    /// value, as an identifier is read (T1).
    Text(&'static str),
    /// A tagged value of the root package with this key, each of its values
    /// a language's, read in the language shown (T3).
    Translated(&'static str),
}

impl PatternTopic {
    /// Every topic, in the order GSN v3 §1:3.4 lists them, with the
    /// identifier and version after the name.
    pub const ALL: [PatternTopic; 14] = [
        PatternTopic::Name,
        PatternTopic::Identifier,
        PatternTopic::Version,
        PatternTopic::Alias,
        PatternTopic::Intent,
        PatternTopic::Motivation,
        PatternTopic::Participants,
        PatternTopic::Collaboration,
        PatternTopic::Applicability,
        PatternTopic::Consequences,
        PatternTopic::Implementation,
        PatternTopic::Examples,
        PatternTopic::KnownUses,
        PatternTopic::RelatedPatterns,
    ];

    /// Where the topic is held (TP3, TP4; R33).
    pub const fn carrier(self) -> Carrier {
        match self {
            PatternTopic::Name => Carrier::Name,
            PatternTopic::Intent => Carrier::Description,
            PatternTopic::Identifier => Carrier::Text(PATTERN_IDENTIFIER_KEY),
            PatternTopic::Version => Carrier::Text(PATTERN_VERSION_KEY),
            PatternTopic::Alias => Carrier::Translated("assuranceForge.pattern.alias"),
            PatternTopic::Motivation => Carrier::Translated("assuranceForge.pattern.motivation"),
            PatternTopic::Participants => {
                Carrier::Translated("assuranceForge.pattern.participants")
            }
            PatternTopic::Collaboration => {
                Carrier::Translated("assuranceForge.pattern.collaboration")
            }
            PatternTopic::Applicability => {
                Carrier::Translated("assuranceForge.pattern.applicability")
            }
            PatternTopic::Consequences => {
                Carrier::Translated("assuranceForge.pattern.consequences")
            }
            PatternTopic::Implementation => {
                Carrier::Translated("assuranceForge.pattern.implementation")
            }
            PatternTopic::Examples => Carrier::Translated("assuranceForge.pattern.examples"),
            PatternTopic::KnownUses => Carrier::Translated("assuranceForge.pattern.knownUses"),
            PatternTopic::RelatedPatterns => {
                Carrier::Translated("assuranceForge.pattern.relatedPatterns")
            }
        }
    }
}

/// What a pattern file says of itself (TP3, TP4): read from its first root
/// package that carries each.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PatternFile {
    /// The name of its first root package (TP4: the pattern's name).
    pub name: Option<String>,
    /// Its identifier, `assuranceForge.pattern.identifier`, or `None`.
    pub identifier: Option<String>,
    /// Its version, `assuranceForge.pattern.version`, or `None`.
    pub version: Option<String>,
    /// The other topics of its description (TP4), each in the language it
    /// was read for, in [`PatternTopic::ALL`]'s order: only those it has.
    pub description: Vec<(PatternTopic, String)>,
}

impl PatternFile {
    /// The text of `topic`, or `None` where the file has none.
    pub fn text(&self, topic: PatternTopic) -> Option<&str> {
        match topic {
            PatternTopic::Name => self.name.as_deref(),
            PatternTopic::Identifier => self.identifier.as_deref(),
            PatternTopic::Version => self.version.as_deref(),
            _ => self
                .description
                .iter()
                .find(|(each, _)| *each == topic)
                .map(|(_, text)| text.as_str()),
        }
    }
}

/// What the pattern file `document` says of itself, its description read in
/// `language` (T3), or `None` when it is a case (TP2). A tag's text is its
/// first value's, as every tag here is read (T1); an empty one is none.
pub fn pattern(document: &Document, language: &str) -> Option<PatternFile> {
    if !is_pattern(document) {
        return None;
    }
    let text = |topic| pattern_text(document, topic, language);
    Some(PatternFile {
        name: text(PatternTopic::Name),
        identifier: text(PatternTopic::Identifier),
        version: text(PatternTopic::Version),
        description: PatternTopic::ALL
            .into_iter()
            .filter(|topic| {
                !matches!(
                    topic,
                    PatternTopic::Name | PatternTopic::Identifier | PatternTopic::Version
                )
            })
            .filter_map(|topic| Some((topic, text(topic)?)))
            .collect(),
    })
}

/// The text of `topic` in `language` (R33): of the first root that has one
/// that reads as something, the name of the first root; `None` where none
/// does. One text (the name, the identifier, the version) is read without
/// the space around it; prose as it is written.
pub fn pattern_text(document: &Document, topic: PatternTopic, language: &str) -> Option<String> {
    match topic.carrier() {
        Carrier::Name => document
            .roots()
            .next()
            .and_then(|root| root.name())
            .and_then(|name| name.content())
            .map(str::trim)
            .filter(|name| !name.is_empty())
            .map(str::to_owned),
        _ => document
            .roots()
            .find_map(|root| root_text(document, root, topic, language)),
    }
}

/// The `lang` of the text [`pattern_text`] reads for `topic` in `language`,
/// which what shows the text gives it (WCAG 3.1.2, #1190): the name's, or
/// the value's read (LG5), as `af_terms::text::marked_language` says; `None`
/// for a text in no language (the identifier, the version and a topic held
/// as a plain tagged value), one with no `lang`, read as English (#1307),
/// or none.
pub fn topic_language(document: &Document, topic: PatternTopic, language: &str) -> Option<String> {
    pattern_text(document, topic, language)?;
    match topic.carrier() {
        Carrier::Name => {
            af_terms::text::marked_language(document.roots().next()?.name()?).map(str::to_owned)
        }
        Carrier::Text(_) => None,
        Carrier::Description | Carrier::Translated(_) => {
            let values = topic_values(document, topic, language);
            af_terms::text::in_language_tag(document, &values, language).map(str::to_owned)
        }
    }
}

/// The text the root package `root` holds for `topic` in `language`, read
/// as [`pattern_text`] reads it, when it reads as something. The name is
/// the first root's alone, and is read there.
pub fn root_text(
    document: &Document,
    root: SacmElement<'_>,
    topic: PatternTopic,
    language: &str,
) -> Option<String> {
    let some = |text: &str| (!text.trim().is_empty()).then(|| text.to_owned());
    match topic.carrier() {
        Carrier::Name => root
            .name()
            .and_then(|name| name.content())
            .map(str::trim)
            .and_then(some),
        Carrier::Text(key) => crate::view::tagged_value(root, key)
            .map(str::trim)
            .and_then(some),
        Carrier::Description => root
            .descriptions()
            .next()
            .and_then(|description| description.content())
            .and_then(|content| in_language(document, content.values(), language))
            .and_then(some),
        Carrier::Translated(key) => translated(document, root, key, language),
    }
}

/// The values `topic` is held in, in the order the file holds them, each
/// with its `lang` (LG2): on the root R33 reads it from in `language`,
/// else the first that holds it. The name is the first root's one value;
/// the identifier and the version are in no language: none.
pub fn topic_values(
    document: &Document,
    topic: PatternTopic,
    language: &str,
) -> Vec<sacm::model::LangString> {
    let carrier = topic.carrier();
    let held = |root: &SacmElement<'_>| -> Option<Vec<sacm::model::LangString>> {
        let values = match carrier {
            Carrier::Name | Carrier::Text(_) => return None,
            Carrier::Description => root.descriptions().next()?.content()?.values().to_vec(),
            Carrier::Translated(key) => crate::view::tagged(*root, key)?
                .content()?
                .values()
                .to_vec(),
        };
        Some(values)
    };
    match carrier {
        Carrier::Name => document
            .roots()
            .next()
            .and_then(|root| root.name().cloned())
            .into_iter()
            .collect(),
        Carrier::Text(_) => Vec::new(),
        Carrier::Description | Carrier::Translated(_) => document
            .roots()
            .find(|root| root_text(document, *root, topic, language).is_some())
            .and_then(|root| held(&root))
            .or_else(|| document.roots().find_map(|root| held(&root)))
            .unwrap_or_default(),
    }
}

/// The participant text of the element `id` in `language` (TP4, R33): its
/// tagged value `assuranceForge.pattern.participant`, read as a statement
/// is (T3); `None` where it has none that reads as something.
pub fn participant(document: &Document, id: &str, language: &str) -> Option<String> {
    translated(
        document,
        document.get(id)?,
        PATTERN_PARTICIPANT_KEY,
        language,
    )
}

/// The text the tagged value `key` of `element` reads as in `language`
/// (T3), when it reads as something.
fn translated(
    document: &Document,
    element: SacmElement<'_>,
    key: &str,
    language: &str,
) -> Option<String> {
    let tag = crate::view::tagged(element, key)?;
    let text = in_language(document, tag.content()?.values(), language)?;
    (!text.trim().is_empty()).then(|| text.to_owned())
}

/// What an element of a case instantiates (pattern templates plan, T5;
/// R36 of `docs/standards/sacm-gsn-mapping.md`): the pattern package whose
/// element its `abstractForm` names (SACM 2.3 §8.2, W81).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Instance {
    /// The SACM id of the pattern package (R35).
    pub package: String,
    /// The pattern's name, its package's `name` (TP4), or `None`.
    pub name: Option<String>,
    /// The pattern's identifier (TP3), or `None`.
    pub identifier: Option<String>,
    /// The pattern's version (TP3), or `None`.
    pub version: Option<String>,
    /// The SACM id of the element of the pattern package it instantiates.
    pub element: String,
    /// That element's GSN identifier as the pattern's diagram draws it:
    /// its identifier tag (T1), else its id.
    pub element_identifier: String,
}

/// What the element `id` of a case instantiates (T5, R36): `None` unless it
/// is concrete and its `abstractForm` names an element of a pattern package
/// (R35). An `abstractForm` naming an element of the case's own, or of
/// another file (an `href`, which libSACM keeps unresolved), is drawn by the
/// other rules and kept (the plan's "What another tool reads").
pub fn instance_of(document: &Document, id: &str, language: &str) -> Option<Instance> {
    let (package, form) = instantiated(document, id)?;
    let text = |topic| root_text(document, package, topic, language);
    Some(Instance {
        package: package.id().as_str().to_owned(),
        name: text(PatternTopic::Name),
        identifier: text(PatternTopic::Identifier),
        version: text(PatternTopic::Version),
        element: form.id().as_str().to_owned(),
        element_identifier: crate::view::tagged_value(form, crate::view::GSN_IDENTIFIER_KEY)
            .filter(|identifier| !identifier.is_empty())
            .unwrap_or(form.id().as_str())
            .to_owned(),
    })
}

/// The pattern package, and its element, that the element `id` of a case
/// instantiates ([`instance_of`]).
pub(crate) fn instantiated<'d>(
    document: &'d Document,
    id: &str,
) -> Option<(SacmElement<'d>, SacmElement<'d>)> {
    let element = document.get(id)?;
    if element.is_abstract() {
        return None;
    }
    let form = document.get(element.abstract_form()?.as_str())?;
    let package = af_terms::scope::pattern_package_of(document, form)?;
    // An element of a pattern package is the pattern's, not an instance.
    if af_terms::scope::pattern_package_of(document, element).is_some() {
        return None;
    }
    Some((package, form))
}

/// The pattern package `copy` of the case `document` (TP14) as a pattern
/// file holds it: a document whose one root is the copy, with its ids,
/// texts and references as the case holds them (pattern templates plan,
/// T8; TP15). What a use of the copy reads, so an answer names the copy's
/// own elements, and the copy is found again as itself (TP14). `None` when
/// `copy` is no pattern package of the case, or the copy cannot be taken
/// out whole (a reference from it to the case's own elements).
pub fn copy_as_pattern(document: &Document, copy: &str) -> Option<Document> {
    use sacm::edit::{self, DeleteElement, MoveElement};
    let package = document.get(copy)?;
    let is_copy = af_terms::scope::pattern_packages(document)
        .iter()
        .any(|each| each.id() == package.id());
    if !is_copy {
        return None;
    }
    let id = package.id().clone();
    let mut taken = document.clone();
    edit::apply(&mut taken, MoveElement::root(id.clone())).ok()?;
    let others: Vec<_> = taken
        .roots()
        .filter(|root| *root.id() != id)
        .map(|root| root.id().clone())
        .collect();
    // Each other root goes with all it holds; a reference into it from the
    // copy keeps it, and the copy is not taken out.
    for root in others {
        let delete = DeleteElement::new(root)
            .with_package_policy(edit::PackageDeletePolicy::DeleteRecursively);
        edit::apply(&mut taken, delete).ok()?;
    }
    is_pattern(&taken).then_some(taken)
}
