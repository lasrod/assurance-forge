//! Giving a piece of evidence a location (EV7, EV9 of
//! `docs/roadmap/milestone-3-evidence.md`; W45 and W46 of
//! `docs/standards/sacm-gsn-mapping.md`), as one `sacm::edit::batch`, so all
//! of it is applied or none is.
//!
//! A location is a `Resource`'s (§12.10), and the evidence reads it from the
//! `Resource`s its reference cites directly (V4). A location is changed or
//! cleared in the `Resource` named, which every piece of evidence citing it
//! shares (EV8); a first one is given to a new `Resource` the reference
//! cites (EV7). Clearing removes a value, never the `Resource` (EV9).
//!
//! A `Resource` nothing refers to (AF-REG-003) is removed, with what it
//! holds, as its own edit (W52); so is an `Artifact` (AF-REG-005, W103).
//!
//! A name, a version and a date are an `Artifact`'s (§8.6, §12.7): set,
//! changed or cleared in the one the evidence cites, or given to a new one
//! it cites, and never removed with it (W53, the name W53 as #1362 extends
//! it). An owner and a status have no feature of their own in SACM: each is a
//! `TaggedValue` of the same `Artifact` (W112, #1416).
//!
//! An `Artifact` or a `Resource` the file holds already is cited by a
//! further piece of evidence as it is, nothing about it changed (W101,
//! #1380); and a piece of evidence stops citing one, which stays in the
//! file, nothing about it changed either (W104, #1380).

use std::fmt;

use af_gsn::commands::Named;
use af_gsn::evidence::{OWNER_KEY, STATUS_KEY, first_text, keyed, tag_text};
use af_gsn::view::{NodeKind, View};
use af_terms::text::{self, Written};
use sacm::edit::{
    self, AddReference, BatchError, BatchMutation, CreateArtifact, CreateArtifactPackage,
    CreateResource, DeleteElement, EditError, Operation, PackageDeletePolicy, RemoveReference,
    SetDate, SetLocation, SetName, SetTaggedValue, SetVersion,
};
use sacm::model::{
    Document, ElementId, ElementKind as SacmKind, LangString, MultiLangString, ReferenceEnd,
    SacmElement,
};

use crate::covers;

/// Why a location is not given. The document is unchanged.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// The id is of no node the view draws as a Solution (EV1).
    NotEvidence,
    /// The `Resource` named is not one the evidence cites directly (V4).
    NotCited,
    /// The value it would change is an `ExpressionLangString`, whose text is
    /// its term's (L8).
    IsExpression,
    /// No `Resource` was named, and the evidence cites several: which one
    /// is changed is the caller's to say.
    ChooseResource,
    /// Something in the file refers to the location, or to a value of it,
    /// that a clear would remove (libSACM's `PartReference`,
    /// `MetadataReference`).
    Referred,
    /// The id is of no `Resource` (W52).
    NotResource,
    /// Something in the file refers to the `Resource`, or to something it
    /// holds, so removing it would change what that says; or XMI metadata
    /// names one of them, which would then name nothing (W52).
    ResourceCited,
    /// The `Artifact` named is not one the evidence cites directly (W53).
    ArtifactNotCited,
    /// No `Artifact` was named, and the evidence cites several: which one
    /// is changed is the caller's to say (W53).
    ChooseArtifact,
    /// It is inside a pattern package of the case, a copy of a pattern
    /// that a use made, which no edit changes (pattern templates plan,
    /// TP14).
    InPatternPackage,
    /// A name written where there was none, or into one cleared, with no
    /// language named or an empty one: it would be tagged English, or the
    /// cleared one's language, or none, whatever it is written in (#1362),
    /// so the language is the caller's to say. A name that has text keeps
    /// its own language without one.
    NameLanguage,
    /// The element to cite is no `Artifact` or `Resource` of the open file,
    /// or is one a pattern's copy holds (W101, #1380).
    NotCitable,
    /// The evidence cites the element already (W101, #1380).
    AlreadyCited,
    /// The id is of no `Artifact` (W103, #1380).
    NotArtifact,
    /// Something in the file refers to the `Artifact`, or to something it
    /// holds, so removing it would change what that says; or XMI metadata
    /// names one of them, which would then name nothing (W103, #1380).
    ArtifactCited,
    /// The `Artifact` may take part in how modules link, or something this
    /// file cannot read may cite it (modular-files plan SF5), so removing it
    /// could change what this file cannot show: it is not one
    /// [`plain`] allows, or the file names something by an
    /// `href`, which libSACM never resolves ([`names_by_href`]) (W103, #1380).
    ArtifactShared,
    /// The same of a `Resource` (W52, #1407, #1409).
    ResourceShared,
    /// The element named is not one the evidence cites directly, so there
    /// is no citation of it to stop (W104, #1380).
    NotCitedBy,
    /// The element the evidence cites is no `Artifact` or `Resource` of
    /// the file, such as an `Activity`, `Event`, `Participant` or
    /// `Technique`, or names nothing: only a citation of an `Artifact` or a
    /// `Resource` is stopped (W104, #1380).
    NotEvidenceCited,
    /// What is to cover something is no `Artifact` held by a plain
    /// `ArtifactPackage` of the case (W106, #1489), or it is itself the
    /// input named.
    NotReport,
    /// No key was given for the input covered (W106, #1489).
    InputKey,
    /// The file has no input with the key, and no name was given for the
    /// new one (W106, #1489).
    InputName,
    /// The name given is not the one the input with the key has, which it
    /// keeps (W106, #1489).
    InputNamed,
    /// The dependency to change is recorded for several reports on several
    /// inputs at once, or something in the file refers to it, so changing it
    /// for one report would change what the file says of others (W106,
    /// #1489).
    CoverShared,
    /// The version is of an `Artifact` that a report is said to cover, at
    /// that version (W106): changed, it would change what that report is
    /// said to have examined (#1772).
    VersionCovered,
}

impl Refusal {
    /// The `AF-EVID-*` code, which the interface words.
    pub fn code(self) -> &'static str {
        match self {
            Refusal::NotEvidence => "AF-EVID-001",
            Refusal::NotCited => "AF-EVID-002",
            Refusal::IsExpression => "AF-EVID-003",
            Refusal::ChooseResource => "AF-EVID-004",
            Refusal::Referred => "AF-EVID-005",
            Refusal::NotResource => "AF-EVID-006",
            Refusal::ResourceCited => "AF-EVID-007",
            Refusal::ArtifactNotCited => "AF-EVID-008",
            Refusal::ChooseArtifact => "AF-EVID-009",
            Refusal::NameLanguage => "AF-EVID-010",
            Refusal::NotCitable => "AF-EVID-011",
            Refusal::AlreadyCited => "AF-EVID-012",
            Refusal::NotArtifact => "AF-EVID-013",
            Refusal::ArtifactCited => "AF-EVID-014",
            Refusal::ArtifactShared => "AF-EVID-015",
            Refusal::ResourceShared => "AF-EVID-016",
            Refusal::NotCitedBy => "AF-EVID-017",
            Refusal::NotEvidenceCited => "AF-EVID-018",
            Refusal::NotReport => "AF-EVID-019",
            Refusal::InputKey => "AF-EVID-020",
            Refusal::InputName => "AF-EVID-021",
            Refusal::InputNamed => "AF-EVID-022",
            Refusal::CoverShared => "AF-EVID-023",
            Refusal::VersionCovered => "AF-EVID-024",
            // One rule for every edit, whichever command made it.
            Refusal::InPatternPackage => "AF-EDIT-103",
        }
    }
}

/// Why a location was not given, or a `Resource` not removed. The
/// document is unchanged.
#[derive(Debug)]
pub enum LocationError {
    Refused(Refusal),
    /// libSACM refused an operation: a text holding a character a file
    /// cannot hold (`EditError::UnrepresentableCharacter`), which the user
    /// typed; any other refusal is a bug in these rules.
    Edit(BatchError),
}

impl fmt::Display for LocationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LocationError::Refused(refusal) => write!(f, "{}", refusal.code()),
            LocationError::Edit(error) => write!(f, "{error}"),
        }
    }
}

impl std::error::Error for LocationError {}

impl From<Refusal> for LocationError {
    fn from(refusal: Refusal) -> Self {
        LocationError::Refused(refusal)
    }
}

impl From<BatchError> for LocationError {
    /// A value or a location something refers to, which a clear would
    /// remove, is AF-EVID-005; any other refusal is libSACM's.
    fn from(error: BatchError) -> Self {
        match error.error() {
            EditError::PartReference { .. } | EditError::MetadataReference { .. } => {
                LocationError::Refused(Refusal::Referred)
            }
            _ => LocationError::Edit(error),
        }
    }
}

/// Which location is set, and where a first one goes.
#[derive(Clone, Copy, Debug)]
pub struct Place<'a> {
    /// The `Resource`, cited by the evidence, whose location is set; `None`
    /// for a first one, in a new `Resource`.
    pub resource: Option<&'a str>,
    /// The name of the `ArtifactPackage` made when the case has none, in the
    /// interface language: the frontend's word for evidence (EV7).
    pub new_package_name: &'a str,
    /// The language of `new_package_name`, the interface's (#1772): English
    /// for none.
    pub new_package_language: Option<&'a str>,
}

/// What a location set changed.
#[derive(Clone, Debug)]
pub struct Located {
    /// The SACM id of the `Resource` whose location it is: the one named,
    /// or the one made.
    pub resource: String,
    pub mutation: BatchMutation,
}

/// W45 and W46: sets the location of the evidence `evidence` to `text`,
/// without the space around it, in `language` (W17 as LG1 changes it).
///
/// - **A `Resource` named** (`place.resource`), or none named and the
///   evidence cites exactly one: the value in `language` is replaced, or
///   one added, the others kept (W45). An empty text clears the value in
///   `language`, never one in another (W46): the whole
///   `location` goes when no other value reads as a text; else the value is
///   removed when no id would move to another value (libSACM keeps a
///   location's ids by position), and emptied where it is when one would.
///   The `Resource` stays cited (EV9).
/// - **None named**, and the evidence cites none: a new `Resource`, its
///   location the text tagged `language` (LG1), with no
///   name (W12), in the `ArtifactPackage` of the first `Artifact` the
///   reference cites, else the case's own first `ArtifactPackage`, else a new one
///   named `place.new_package_name` in the file's first
///   `AssuranceCasePackage` (a root when it has none); the reference cites
///   it after what it cites already (W45, EV7).
///
/// `None` when the location was that already, or an empty text clears
/// nothing.
///
/// # Errors
///
/// AF-EVID-001 when `evidence` is no Solution of `view`, or an away one
/// (V1: its evidence is the cited one's); AF-EVID-002 for a
/// `Resource` it does not cite; AF-EVID-003 for a value that is an
/// `ExpressionLangString`; AF-EVID-004 for none named when it cites
/// several; AF-EVID-005 when something refers to what a clear removes.
pub fn set_location(
    document: &mut Document,
    view: &View,
    evidence: &str,
    place: Place<'_>,
    text: &str,
    language: &str,
) -> Result<Option<Located>, LocationError> {
    let text = text.trim();
    let package_name = text::new_name(place.new_package_name, place.new_package_language);
    let is_solution = view
        .nodes
        .iter()
        .any(|node| node.id == evidence && node.kind == NodeKind::Solution && node.away.is_none());
    let reference = document
        .get(evidence)
        .filter(|element| is_solution && element.kind() == SacmKind::ArtifactReference)
        .ok_or(Refusal::NotEvidence)?;
    let cited = cited_of_kind(document, reference, SacmKind::Resource);
    let resource = match (place.resource, cited.as_slice()) {
        (Some(resource), _) if cited.iter().any(|id| id.as_str() == resource) => resource,
        (Some(_), _) => return Err(Refusal::NotCited.into()),
        (None, [only]) => only.as_str(),
        (None, []) if text.is_empty() => return Ok(None),
        (None, []) => {
            return first_location(document, evidence, text, language, &package_name).map(Some);
        }
        (None, _) => return Err(Refusal::ChooseResource.into()),
    };
    let Some(element) = document.get(resource) else {
        return Err(Refusal::NotCited.into());
    };
    let values: Vec<LangString> = element
        .location()
        .map(|location| location.values().to_vec())
        .unwrap_or_default();
    let operation = if text.is_empty() {
        // LG1: the value in the language edited, never another shown in
        // its place.
        let Some(index) = text::emptied_index(document, &values, language) else {
            return Ok(None);
        };
        if values[index].is_expression_lang_string() {
            return Err(Refusal::IsExpression.into());
        }
        cleared(document, element, &values, index)
    } else {
        match text::written(document, &values, text, language) {
            Written::Values(values) => SetLocation::new(
                element.id().clone(),
                values.into_iter().collect::<MultiLangString>(),
            ),
            Written::Unchanged => return Ok(None),
            Written::Expression => return Err(Refusal::IsExpression.into()),
        }
    };
    let resource = element.id().as_str().to_owned();
    let mutation = edit::batch(document, |tx| -> Result<(), BatchError> {
        tx.apply(operation)?;
        Ok(())
    })?;
    Ok(Some(Located { resource, mutation }))
}

/// W46: the location of `resource` without the value at `index`.
///
/// - No other value reads as a text: the location is removed, so none is
///   left that names nothing.
/// - Removing the value moves no id to another value (libSACM keeps a
///   location's value ids by position: it is the last, or it and those after
///   it have none): it is removed.
/// - Else it is emptied where it is, as W17 clears a text, so every value
///   keeps its id.
fn cleared(
    document: &Document,
    resource: SacmElement<'_>,
    values: &[LangString],
    index: usize,
) -> SetLocation {
    let others_read = values
        .iter()
        .enumerate()
        .any(|(at, value)| at != index && text::value_text(document, value).is_some());
    if !others_read {
        return SetLocation::remove(resource.id().clone());
    }
    let ids = resource.location_value_ids();
    let moves = index + 1 < values.len() && ids.iter().skip(index).any(Option::is_some);
    let kept: Vec<LangString> = if moves {
        let mut kept = values.to_vec();
        kept[index].set_content(Some(String::new()));
        kept
    } else {
        values
            .iter()
            .enumerate()
            .filter(|(at, _)| *at != index)
            .map(|(_, value)| value.clone())
            .collect()
    };
    SetLocation::new(
        resource.id().clone(),
        kept.into_iter().collect::<MultiLangString>(),
    )
}

/// W45 with no `Resource`: a new one, cited by the reference `evidence`.
fn first_location(
    document: &mut Document,
    evidence: &str,
    text: &str,
    language: &str,
    package_name: &LangString,
) -> Result<Located, LocationError> {
    let package = package_beside(document, evidence, SacmKind::Artifact);
    let mut made = None;
    let mutation = edit::batch(document, |tx| -> Result<(), BatchError> {
        let package = match &package {
            Some(package) => package.clone(),
            None => make_package(tx, package_name.clone())?,
        };
        let location = LangString::new(text).with_lang(language);
        let created =
            tx.apply(CreateResource::new(package, LangString::default()).with_location(location))?;
        let resource = created.created_ids()[0].clone();
        tx.apply(AddReference::new(
            evidence,
            ReferenceEnd::ReferencedArtifactElement,
            resource.clone(),
        ))?;
        made = Some(resource.as_str().to_owned());
        Ok(())
    })?;
    let Some(resource) = made else {
        unreachable!("a batch that succeeded made the Resource");
    };
    Ok(Located { resource, mutation })
}

/// Where a new element cited by the reference `evidence` goes: the
/// `ArtifactPackage` holding the first element of `kind` it cites (an
/// `Artifact` for a new `Resource`, W45; a `Resource` for a new
/// `Artifact`, W53), else the case's own first `ArtifactPackage`; `None`
/// when it has none. An interface or a binding is never one (§12.2), and
/// what a pattern's copy holds is the pattern's (TP14).
fn package_beside(document: &Document, evidence: &str, kind: SacmKind) -> Option<ElementId> {
    let own = |package: &SacmElement<'_>| {
        package.kind() == SacmKind::ArtifactPackage
            && af_terms::scope::pattern_package_of(document, *package).is_none()
    };
    let held = document.get(evidence).and_then(|reference| {
        reference
            .references(ReferenceEnd::ReferencedArtifactElement)
            .iter()
            .filter_map(|id| document.get(id.as_str()))
            .find(|element| element.kind() == kind)
            .and_then(|artifact| artifact.parent())
            .filter(own)
            .map(|parent| parent.id().clone())
    });
    held.or_else(|| {
        document
            .elements()
            .find(own)
            .map(|package| package.id().clone())
    })
}

/// Makes the case's own first `ArtifactPackage`, named `name`, in its first `AssuranceCasePackage`, or a root when it has none,
/// as W40 makes a glossary.
fn make_package(tx: &mut edit::Batch<'_>, name: LangString) -> Result<ElementId, BatchError> {
    let case = tx
        .document()
        .roots()
        .find(|root| root.kind() == SacmKind::AssuranceCasePackage)
        .map(|case| case.id().clone());
    let created = tx.apply(match case {
        Some(case) => CreateArtifactPackage::new(case, name),
        None => CreateArtifactPackage::root(name),
    })?;
    Ok(created.created_ids()[0].clone())
}

/// Why the `Resource` `resource` cannot be removed (W52), or `None` when it
/// can: AF-EVID-006 when it is no `Resource`; AF-EVID-007 when anything
/// outside it refers to it or to what it holds, by its id or by the id of a
/// name, content, key or location or of one of their values, or when XMI
/// metadata outside it names one of those ids (#802), as the removal
/// itself refuses ([`remove_resource`]).
///
/// It reads libSACM's index of references (`Document::referrers`, as W43
/// asks of a term), for the `Resource` and what it holds, and then asks
/// libSACM whether XMI metadata names any of them, as af-gsn asks of what
/// a command deletes ([`af_gsn::commands::named`]): libSACM reads only the
/// metadata of the elements that hold some, so it costs what the
/// `Resource` holds and the file's metadata, not what the file holds. The
/// problems list asks it of every `Resource` nothing cites, each time it
/// is rebuilt.
///
/// AF-EVID-016 when it is not [`plain`], or the file names something by an
/// `href` ([`names_by_href`]): it may take part in how modules link, or
/// something this file cannot read may cite it (#1407, #1409).
pub fn resource_removal(document: &Document, resource: &str) -> Option<Refusal> {
    resource_removal_with(document, resource, || names_by_href(document))
}

/// [`resource_removal`], told whether the file names something by an
/// `href`, as [`artifact_removal_with`] is.
pub fn resource_removal_with(
    document: &Document,
    resource: &str,
    hrefs: impl FnOnce() -> bool,
) -> Option<Refusal> {
    removal(
        document,
        resource,
        SacmKind::Resource,
        Refusal::NotResource,
        Refusal::ResourceCited,
    )
    .or_else(|| (!plain(document, resource) || hrefs()).then_some(Refusal::ResourceShared))
}

/// Why the `Artifact` `artifact` cannot be removed (W103, #1380), or `None`
/// when it can: AF-EVID-013 when it is no `Artifact`; AF-EVID-014 when
/// anything outside it refers to it or to what it holds, or XMI metadata
/// names one of those ids, as [`resource_removal`] asks of a `Resource`;
/// AF-EVID-015 when it is not [`plain`], or the file names
/// something by an `href` ([`names_by_href`]): it may take part in how modules
/// link, or something this file cannot read may cite it.
pub fn artifact_removal(document: &Document, artifact: &str) -> Option<Refusal> {
    artifact_removal_with(document, artifact, || names_by_href(document))
}

/// [`artifact_removal`], told whether the file names something by an
/// `href` by `hrefs`, asked only when nothing here refers to the `Artifact`
/// and it is [`plain`]: the problems list works it out once for
/// the whole list ([`names_by_href`] reads every element), and asks the same two
/// questions, so the problem and its removal never disagree.
pub fn artifact_removal_with(
    document: &Document,
    artifact: &str,
    hrefs: impl FnOnce() -> bool,
) -> Option<Refusal> {
    removal(
        document,
        artifact,
        SacmKind::Artifact,
        Refusal::NotArtifact,
        Refusal::ArtifactCited,
    )
    .or_else(|| (!plain(document, artifact) || hrefs()).then_some(Refusal::ArtifactShared))
}

/// How many times [`names_by_href`] has read the file, for a test
/// that the problems list asks it at most once (#1407).
#[cfg(feature = "scan-count")]
pub static SCANS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// Whether `id` is an `Artifact` or a `Resource` that takes no part in how
/// modules link, the only kind AF-REG-005 and AF-REG-003 report and W103 and
/// W52 remove; every other is neither (AF-EVID-015, AF-EVID-016). It is one
/// that:
///
/// - is no citation (`isCitation` false), which stands for an element of
///   another module;
/// - is held by a plain `ArtifactPackage`, in no package interface or
///   binding at any depth, which publish or join modules;
/// - is in no package that an interface or binding, or anything in one,
///   names: `implements`, a participant, or any other reference, which
///   would publish or join what the package holds.
///
/// Said positively, so that a modular shape not listed here is never
/// reported (W103; modular-files plan SF5).
pub fn plain(document: &Document, id: &str) -> bool {
    let Some(element) = document.get(id) else {
        return false;
    };
    if !matches!(element.kind(), SacmKind::Artifact | SacmKind::Resource) || element.is_citation() {
        return false;
    }
    if element.parent().map(SacmElement::kind) != Some(SacmKind::ArtifactPackage) {
        return false;
    }
    let modular = |above: SacmElement<'_>| {
        std::iter::once(above)
            .chain(above.ancestors())
            .any(|holder| is_interface_or_binding(holder.kind()))
    };
    if element
        .ancestors()
        .any(|above| is_interface_or_binding(above.kind()))
    {
        return false;
    }
    !element
        .ancestors()
        .filter(|above| above.kind().is_package())
        .any(|package| {
            document
                .referrers(package.id().as_str())
                .iter()
                .any(|referrer| modular(referrer.holder()))
        })
}

/// Whether a pattern's copy holds the element `id`, which no edit of the
/// case changes (pattern templates plan, TP14; AF-EDIT-103): W52 and W103
/// refuse to remove what one holds, as the edit would be refused, and its
/// problem, the pattern's, offers no repair (af-api, TP14).
pub fn in_pattern_copy(document: &Document, id: &str) -> bool {
    af_terms::scope::pattern_package_id(document, id).is_some()
}

/// A package interface or binding, of any kind of package.
fn is_interface_or_binding(kind: SacmKind) -> bool {
    matches!(
        kind,
        SacmKind::AssuranceCasePackageInterface
            | SacmKind::AssuranceCasePackageBinding
            | SacmKind::TerminologyPackageInterface
            | SacmKind::TerminologyPackageBinding
            | SacmKind::ArgumentPackageInterface
            | SacmKind::ArgumentPackageBinding
            | SacmKind::ArtifactPackageInterface
            | SacmKind::ArtifactPackageBinding
    )
}

/// Whether the file names something by an `href`, on any reference end or as
/// a proxy child. libSACM holds an `href` and never resolves it, so
/// `Document::referrers` does not see what it names (SACM23-XMI-029): an
/// element of another file, which makes this one of several files of a case
/// (modular-files plan SF1 b) that may cite back, read nowhere here (SF5); or
/// an `XPointer` into this same file, such as `#xpointer(id('A1'))`, which may
/// cite an element here unseen.
///
/// A package interface or binding with no `href` names nothing unread: Make
/// Public writes one in the same file (W67), where `Document::referrers` sees
/// every citation. It reads every element, so a caller asks it once and only
/// when an answer depends on it.
pub fn names_by_href(document: &Document) -> bool {
    #[cfg(feature = "scan-count")]
    SCANS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    document.elements().any(|element| {
        !element.proxies().is_empty()
            || ReferenceEnd::ALL
                .iter()
                .any(|&end| !element.hrefs(end).is_empty())
    })
}

/// Why the element `id`, which must be a `kind`, cannot be removed with
/// what it holds: `not` when it is no `kind`; AF-EDIT-103 when a pattern's
/// copy holds it ([`in_pattern_copy`]); `cited` when anything outside it
/// refers to it or to what it holds, or XMI metadata names one of them.
fn removal(
    document: &Document,
    id: &str,
    kind: SacmKind,
    not: Refusal,
    cited: Refusal,
) -> Option<Refusal> {
    let Some(element) = document.get(id).filter(|element| element.kind() == kind) else {
        return Some(not);
    };
    if in_pattern_copy(document, id) {
        return Some(Refusal::InPatternPackage);
    }
    // What a report is said to cover is said of it alone, and goes with it
    // (W106).
    let own = covers::own(document, id);
    let inside = |holder: SacmElement<'_>| {
        holder.id().as_str() == id
            || own.contains(holder.id())
            || holder.ancestors().any(|above| above.id().as_str() == id)
    };
    let referred = std::iter::once(element)
        .chain(element.descendants().map(|(below, _)| below))
        .flat_map(held_ids)
        .any(|held| {
            document
                .referrers(held.as_str())
                .iter()
                .any(|referrer| !inside(referrer.holder()))
        });
    // #802: what nothing refers to may still be named by XMI metadata,
    // which refuses the delete too. Asked only of what the index leaves.
    let named = || af_gsn::commands::named(document, element.id()) != Named::Not;
    (referred || named()).then_some(cited)
}

/// The ids an element holds that a reference can name: its own, and its
/// name's, content's, key's and location's, with their values'.
pub(crate) fn held_ids(element: SacmElement<'_>) -> impl Iterator<Item = &ElementId> {
    [
        Some(element.id()),
        element.name_id(),
        element.content_id(),
        element.key_id(),
        element.location_id(),
    ]
    .into_iter()
    .flatten()
    .chain(
        [
            element.content_value_ids(),
            element.key_value_ids(),
            element.location_value_ids(),
        ]
        .into_iter()
        .flatten()
        .flatten(),
    )
}

/// W52: removes the `Resource` `resource`, which nothing cites, with what
/// it holds: its name, location, descriptions, notes, constraints, tagged
/// values and properties. The package it is in stays, empty or not, and
/// nothing else changes.
///
/// # Errors
///
/// As [`resource_removal`] says, XMI metadata naming an id it holds
/// included (AF-EVID-007).
pub fn remove_resource(
    document: &mut Document,
    resource: &str,
) -> Result<BatchMutation, LocationError> {
    if let Some(refusal) = resource_removal(document, resource) {
        return Err(refusal.into());
    }
    removed(document, resource, Refusal::ResourceCited)
}

/// W103 (#1380): removes the `Artifact` `artifact`, which nothing cites,
/// with what it holds: its name, version, date, descriptions, notes,
/// constraints, tagged values and properties. What it alone is said to
/// cover goes too, with an input there only for that (W106). The package it
/// is in stays, empty or not, and nothing else changes.
///
/// # Errors
///
/// As [`artifact_removal`] says, XMI metadata naming an id it holds
/// included (AF-EVID-014).
pub fn remove_artifact(
    document: &mut Document,
    artifact: &str,
) -> Result<BatchMutation, LocationError> {
    if let Some(refusal) = artifact_removal(document, artifact) {
        return Err(refusal.into());
    }
    let own = covers::own(document, artifact);
    let left: Vec<String> = covers::covers(document, artifact)
        .into_iter()
        .map(|covered| covered.input)
        .collect();
    edit::batch(document, |tx| -> Result<(), BatchError> {
        for relationship in own {
            tx.apply(DeleteElement::new(relationship))?;
        }
        tx.apply(deletion(artifact))?;
        for input in &left {
            if covers::only_covered(tx.document(), input) {
                tx.apply(deletion(input))?;
            }
        }
        Ok(())
    })
    .map_err(|error| {
        if cites(error.error()) {
            LocationError::Refused(Refusal::ArtifactCited)
        } else {
            LocationError::Edit(error)
        }
    })
}

/// The element `id` deleted with all it holds, as one batch; a delete
/// libSACM refuses because something refers to what it removes is `cited`.
fn removed(
    document: &mut Document,
    id: &str,
    cited: Refusal,
) -> Result<BatchMutation, LocationError> {
    edit::batch(document, |tx| -> Result<(), BatchError> {
        tx.apply(deletion(id))?;
        Ok(())
    })
    .map_err(|error| {
        if cites(error.error()) {
            LocationError::Refused(cited)
        } else {
            LocationError::Edit(error)
        }
    })
}

/// The delete of W52 and W103: the element with all it holds, refused
/// while anything outside refers to it (libSACM's default reference
/// policy).
fn deletion(id: &str) -> DeleteElement {
    DeleteElement::new(id).with_package_policy(PackageDeletePolicy::DeleteRecursively)
}

/// Whether libSACM refused a delete because something outside refers to
/// what it removes: in the same package or another, by an element's id, a
/// name's or a location's, or in XMI metadata.
pub(crate) fn cites(error: &EditError) -> bool {
    matches!(
        error,
        EditError::Referenced { .. }
            | EditError::CrossPackageReference { .. }
            | EditError::PartReference { .. }
            | EditError::MetadataReference { .. }
    )
}

/// An attribute of an `Artifact` that a piece of evidence gives it (W53,
/// SACM 2.3 §8.6, §12.7).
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
pub enum ArtifactField {
    /// `name: LangString[1]` (§8.6), in a language as a node's name is
    /// (W16, LG6; #1362).
    Name,
    /// `version: String[0..1]`, "the version of the artifact".
    Version,
    /// `date: date[0..1]`, "the date on which the artifact was created".
    Date,
    /// The person or team responsible for the artifact: a `TaggedValue`
    /// (§8.12), as SACM has no feature for it (W112, #1416).
    Owner,
    /// Its approval status, in any words ("Approved"): a `TaggedValue`, as
    /// its owner (W112, #1416).
    Status,
}

impl ArtifactField {
    /// The key of the `TaggedValue` that holds it; `None` for a feature of
    /// the `Artifact` itself.
    fn key(self) -> Option<&'static str> {
        match self {
            ArtifactField::Name | ArtifactField::Version | ArtifactField::Date => None,
            ArtifactField::Owner => Some(OWNER_KEY),
            ArtifactField::Status => Some(STATUS_KEY),
        }
    }
}

/// Which `Artifact` is set, and where a new one goes.
#[derive(Clone, Copy, Debug)]
pub struct ArtifactPlace<'a> {
    /// The `Artifact`, cited by the evidence, that is set; `None` for the
    /// only one it cites, or a new one when it cites none.
    pub artifact: Option<&'a str>,
    /// The name of the `ArtifactPackage` made when the case has none, in the
    /// interface language, as a location's (EV7).
    pub new_package_name: &'a str,
    /// The language of `new_package_name`, the interface's (#1772): English
    /// for none.
    pub new_package_language: Option<&'a str>,
}

/// What an attribute set changed.
#[derive(Clone, Debug)]
pub struct Dated {
    /// The SACM id of the `Artifact` set: the one named or cited, or the one
    /// made.
    pub artifact: String,
    pub mutation: BatchMutation,
}

/// W53: sets `field` of the `Artifact` the evidence `evidence` cites to
/// `text`, without the space around it and otherwise as typed: SACM 2.3
/// gives `date` no lexical form, and libSACM holds any string (D-DATE).
/// A name is written in `language` as W16 writes a node's (LG6,
/// [`af_terms::text::renamed`]): with one given the name takes it (empty
/// for none), with none it keeps its own, and a name written where there
/// was none is refused with none (AF-EVID-010). `language` is not used for
/// the others, which are in no language (§12.7: `String`; W112).
///
/// - **An `Artifact` named** (`place.artifact`), or none named and the
///   evidence cites exactly one: `SetName`, `SetVersion` or `SetDate`; an
///   empty text removes the version or the date, and leaves the name with
///   no text. The `Artifact` stays, cited, whatever is cleared (EV9), and
///   one several pieces of evidence cite is changed for all of them (EV8).
/// - **An owner or a status** (W112): the content of its `TaggedValue`,
///   made when there is none; an empty text removes the `TaggedValue`.
/// - **None named**, and the evidence cites none: a new `Artifact` holding
///   that one attribute, its name empty (W12) unless the name is what is
///   set, in the `ArtifactPackage` holding the first `Resource` the
///   reference cites, else the case's own first `ArtifactPackage`, else a new
///   one named `place.new_package_name`, as W45 makes one; the reference
///   cites it after what it cites already.
///
/// `None` when the attribute was that already, or an empty text clears
/// nothing.
///
/// # Errors
///
/// AF-EVID-001 when `evidence` is no Solution of `view`, or an away one
/// (V1); AF-EVID-008 for
/// an `Artifact` it does not cite; AF-EVID-009 for none named when it cites
/// several; AF-EVID-003 for a name, an owner or a status held as an
/// `ExpressionLangString`, whose text is its term's (L8); AF-EVID-005 for an
/// owner or a status cleared that something in the file refers to;
/// AF-EVID-024 for the version of an `Artifact` that a report is said to
/// cover (W106); AF-EVID-010 for a name written where there was
/// none, on a new `Artifact` or one whose name has no text, with no
/// `language` named or an empty one; and libSACM's refusal of a character a file
/// cannot hold.
pub fn set_artifact(
    document: &mut Document,
    view: &View,
    evidence: &str,
    place: ArtifactPlace<'_>,
    field: ArtifactField,
    text: &str,
    language: Option<&str>,
) -> Result<Option<Dated>, LocationError> {
    let text = text.trim();
    let package_name = text::new_name(place.new_package_name, place.new_package_language);
    let reference = solution(document, view, evidence)?;
    let cited = cited_of_kind(document, reference, SacmKind::Artifact);
    let artifact = match (place.artifact, cited.as_slice()) {
        (Some(artifact), _) if cited.iter().any(|id| id.as_str() == artifact) => artifact,
        (Some(_), _) => return Err(Refusal::ArtifactNotCited.into()),
        (None, [only]) => only.as_str(),
        (None, []) if text.is_empty() => return Ok(None),
        (None, []) => {
            if field == ArtifactField::Name && language.is_none_or(str::is_empty) {
                return Err(Refusal::NameLanguage.into());
            }
            let first = First {
                field,
                text,
                language,
            };
            return first_artifact(document, evidence, first, &package_name).map(Some);
        }
        (None, _) => return Err(Refusal::ChooseArtifact.into()),
    };
    let Some(element) = document.get(artifact) else {
        return Err(Refusal::ArtifactNotCited.into());
    };
    let id = element.id().clone();
    let wanted = (!text.is_empty()).then_some(text);
    if let Some(key) = field.key() {
        let Some(operations) = tag_set(document, element, key, wanted)? else {
            return Ok(None);
        };
        return applied(document, &id, operations).map(Some);
    }
    let operation: Operation = match field {
        ArtifactField::Name => {
            let name = element.name().cloned().unwrap_or_default();
            if name.is_expression_lang_string() {
                return Err(Refusal::IsExpression.into());
            }
            // A name written where there was none, or where one was
            // cleared, needs its language: with none named it would be
            // tagged English, or the language the cleared one had, and with
            // an empty one it would have none, whatever it is written in
            // (#1362).
            if language.is_none_or(str::is_empty)
                && !text.is_empty()
                && name.content().unwrap_or_default().trim().is_empty()
            {
                return Err(Refusal::NameLanguage.into());
            }
            let Some(name) = text::renamed(&name, text, language) else {
                return Ok(None);
            };
            SetName::new(id.clone(), name).into()
        }
        _ => {
            let now = match field {
                ArtifactField::Date => element.date(),
                _ => element.version(),
            };
            if now == wanted {
                return Ok(None);
            }
            // One that has none too: the report is said to have examined it
            // at a version the case does not say, and a first one would say
            // it (W106: never edited in place).
            if field == ArtifactField::Version && covers::is_covered(document, artifact) {
                return Err(Refusal::VersionCovered.into());
            }
            match (field, wanted) {
                (ArtifactField::Date, Some(text)) => SetDate::new(id.clone(), text).into(),
                (ArtifactField::Date, None) => SetDate::remove(id.clone()).into(),
                (_, Some(text)) => SetVersion::new(id.clone(), text).into(),
                (_, None) => SetVersion::remove(id.clone()).into(),
            }
        }
    };
    applied(document, &id, vec![operation]).map(Some)
}

/// `operations`, on the `Artifact` `id`, as one change. One that would
/// remove something the file refers to is AF-EVID-005.
fn applied(
    document: &mut Document,
    id: &ElementId,
    operations: Vec<Operation>,
) -> Result<Dated, LocationError> {
    let mutation = edit::batch(document, |tx| -> Result<(), BatchError> {
        for operation in operations {
            tx.apply(operation)?;
        }
        Ok(())
    })
    .map_err(|error| {
        if cites(error.error()) {
            LocationError::Refused(Refusal::Referred)
        } else {
            LocationError::from(error)
        }
    })?;
    Ok(Dated {
        artifact: id.as_str().to_owned(),
        mutation,
    })
}

/// W112: what makes the `TaggedValue` `key` of `element` read as `wanted`,
/// or be gone for `None`; `None` when it does already. Of one written in
/// several languages, the value read is changed, and the others stay as
/// they are; removing it removes every `TaggedValue` with the key, so that
/// none is then read in its place.
fn tag_set(
    document: &Document,
    element: SacmElement<'_>,
    key: &'static str,
    wanted: Option<&str>,
) -> Result<Option<Vec<Operation>>, Refusal> {
    if tag_text(document, element, key).as_deref() == wanted {
        return Ok(None);
    }
    let Some(text) = wanted else {
        // A clear takes every value with the key, so none may be a term's.
        let a_term = keyed(element, key)
            .filter_map(|tag| tag.content())
            .flat_map(|content| content.values())
            .any(|value| value.is_expression_lang_string());
        if a_term {
            return Err(Refusal::IsExpression);
        }
        return Ok(Some(
            keyed(element, key)
                .map(|tag| DeleteElement::new(tag.id().clone()).into())
                .collect(),
        ));
    };
    let mut content = element
        .tagged_value(key)
        .and_then(|tag| tag.content())
        .cloned()
        .unwrap_or_default();
    let at = first_text(document, &content).unwrap_or(0);
    match content.values_mut().get_mut(at) {
        Some(value) if value.is_expression_lang_string() => return Err(Refusal::IsExpression),
        Some(value) => value.set_content(Some(text.to_owned())),
        None => content = MultiLangString::from(text),
    }
    Ok(Some(vec![
        SetTaggedValue::new(element.id().clone(), key, content).into(),
    ]))
}

/// The reference `evidence`, when the view draws it as a Solution (EV1).
fn solution<'d>(
    document: &'d Document,
    view: &View,
    evidence: &str,
) -> Result<SacmElement<'d>, Refusal> {
    let is_solution = view
        .nodes
        .iter()
        .any(|node| node.id == evidence && node.kind == NodeKind::Solution && node.away.is_none());
    document
        .get(evidence)
        .filter(|element| is_solution && element.kind() == SacmKind::ArtifactReference)
        .ok_or(Refusal::NotEvidence)
}

/// The elements of `kind` the reference cites directly, each once, in the
/// order first cited.
fn cited_of_kind(
    document: &Document,
    reference: SacmElement<'_>,
    kind: SacmKind,
) -> Vec<ElementId> {
    let mut found: Vec<ElementId> = Vec::new();
    for id in reference.references(ReferenceEnd::ReferencedArtifactElement) {
        let of_kind = document
            .get(id.as_str())
            .is_some_and(|element| element.kind() == kind);
        if of_kind && !found.contains(id) {
            found.push(id.clone());
        }
    }
    found
}

/// What a new `Artifact` is made holding: the one attribute set.
struct First<'a> {
    field: ArtifactField,
    text: &'a str,
    language: Option<&'a str>,
}

/// The `Artifact` the evidence `evidence` would set with `artifact` named:
/// that one, when the evidence cites it directly, or with none named the
/// only one it cites; `None` for a new one, or when it is refused. For the
/// language a name is now in (LG6), which may be written again in it.
pub fn artifact_set<'d>(
    document: &'d Document,
    evidence: &str,
    artifact: Option<&str>,
) -> Option<SacmElement<'d>> {
    let reference = document
        .get(evidence)
        .filter(|element| element.kind() == SacmKind::ArtifactReference)?;
    let cited = cited_of_kind(document, reference, SacmKind::Artifact);
    let id = match (artifact, cited.as_slice()) {
        (Some(artifact), _) => cited.iter().find(|id| id.as_str() == artifact)?,
        (None, [only]) => only,
        (None, _) => return None,
    };
    document.get(id.as_str())
}

/// W53 with no `Artifact`: a new one, cited by the reference `evidence`.
fn first_artifact(
    document: &mut Document,
    evidence: &str,
    first: First<'_>,
    package_name: &LangString,
) -> Result<Dated, LocationError> {
    let First {
        field,
        text,
        language,
    } = first;
    // A name is written as W16 writes one where there was none (W12).
    let name = match field {
        ArtifactField::Name => text::renamed(&LangString::default(), text, language),
        _ => None,
    };
    let package = package_beside(document, evidence, SacmKind::Resource);
    let mut made = None;
    let mutation = edit::batch(document, |tx| -> Result<(), BatchError> {
        let package = match &package {
            Some(package) => package.clone(),
            None => make_package(tx, package_name.clone())?,
        };
        let create = CreateArtifact::new(package, name.clone().unwrap_or_default());
        let create = match field {
            ArtifactField::Name | ArtifactField::Owner | ArtifactField::Status => create,
            ArtifactField::Version => create.with_version(text),
            ArtifactField::Date => create.with_date(text),
        };
        let created = tx.apply(create)?;
        let artifact = created.created_ids()[0].clone();
        if let Some(key) = field.key() {
            tx.apply(SetTaggedValue::new(artifact.clone(), key, text))?;
        }
        tx.apply(AddReference::new(
            evidence,
            ReferenceEnd::ReferencedArtifactElement,
            artifact.clone(),
        ))?;
        made = Some(artifact.as_str().to_owned());
        Ok(())
    })?;
    let Some(artifact) = made else {
        unreachable!("a batch that succeeded made the Artifact");
    };
    Ok(Dated { artifact, mutation })
}

/// What a citation changed (W101).
#[derive(Clone, Debug)]
pub struct Citation {
    /// The SACM id of the `Artifact` or `Resource` now cited.
    pub element: String,
    pub mutation: BatchMutation,
}

/// Whether `element` is an `Artifact` or a `Resource` a piece of evidence
/// may cite (W101): one of the open file, held by no pattern's copy, which
/// no edit of the case reaches (TP14).
pub fn citable(document: &Document, element: &str) -> bool {
    document.get(element).is_some_and(|found| {
        matches!(found.kind(), SacmKind::Artifact | SacmKind::Resource)
            && af_terms::scope::pattern_package_id(document, element).is_none()
    })
}

/// W101: the evidence `evidence` cites the `Artifact` or `Resource`
/// `element`, which the file holds already: `AddReference` of it to the
/// reference's `referencedArtifactElement`, after what it cites already.
/// Nothing else changes: the element, and every other piece of evidence
/// citing it, stay as they are, and an edit of it later changes it for each
/// (EV8).
///
/// # Errors
///
/// AF-EVID-001 when `evidence` is no Solution of `view`, or an away one
/// (V1: its evidence is the cited one's); AF-EVID-011 when `element` is no
/// `Artifact` or `Resource` of the file, or is one a pattern's copy holds;
/// AF-EVID-012 when the evidence cites it already.
pub fn cite(
    document: &mut Document,
    view: &View,
    evidence: &str,
    element: &str,
) -> Result<Citation, LocationError> {
    let reference = solution(document, view, evidence)?;
    if !citable(document, element) {
        return Err(Refusal::NotCitable.into());
    }
    if reference
        .references(ReferenceEnd::ReferencedArtifactElement)
        .iter()
        .any(|cited| cited.as_str() == element)
    {
        return Err(Refusal::AlreadyCited.into());
    }
    let mutation = edit::batch(document, |tx| -> Result<(), BatchError> {
        tx.apply(AddReference::new(
            evidence,
            ReferenceEnd::ReferencedArtifactElement,
            element,
        ))?;
        Ok(())
    })?;
    Ok(Citation {
        element: element.to_owned(),
        mutation,
    })
}

/// What a stopped citation changed (W104).
#[derive(Clone, Debug)]
pub struct Uncited {
    /// The SACM id of the `Artifact` or `Resource` no longer cited.
    pub element: String,
    pub mutation: BatchMutation,
}

/// W104: the evidence `evidence` stops citing the `Artifact` or `Resource`
/// `element`: `RemoveReference` of it from the reference's
/// `referencedArtifactElement`, every occurrence of it there. Nothing else
/// changes: the element stays in the file, as it is, and every other piece
/// of evidence citing it still does. One that nothing cites any more is a
/// problem, AF-REG-003 or AF-REG-005, whose repair removes it (W52, W103).
///
/// # Errors
///
/// AF-EDIT-103 when a pattern's copy holds `evidence` (TP14), which no
/// edit of the case changes; AF-EVID-001 when it is no Solution of `view`,
/// or an away one (V1: its evidence is the cited one's); AF-EVID-017 when
/// it does not cite `element` directly; AF-EVID-018 when `element` is no
/// `Artifact` or `Resource` of the file, such as a `Technique` it cites.
pub fn stop_citing(
    document: &mut Document,
    view: &View,
    evidence: &str,
    element: &str,
) -> Result<Uncited, LocationError> {
    // A pattern's copy is drawn on its own canvas, never in the case's
    // view, so its Solution is named for what it is before it is looked
    // for there.
    if in_pattern_copy(document, evidence) {
        return Err(Refusal::InPatternPackage.into());
    }
    let reference = solution(document, view, evidence)?;
    if !reference
        .references(ReferenceEnd::ReferencedArtifactElement)
        .iter()
        .any(|cited| cited.as_str() == element)
    {
        return Err(Refusal::NotCitedBy.into());
    }
    // `referencedArtifactElement` may name any `ArtifactElement`: an
    // `Activity`, `Event`, `Participant` or `Technique` too (§11.9).
    if !document
        .get(element)
        .is_some_and(|found| matches!(found.kind(), SacmKind::Artifact | SacmKind::Resource))
    {
        return Err(Refusal::NotEvidenceCited.into());
    }
    let mutation = edit::batch(document, |tx| -> Result<(), BatchError> {
        tx.apply(RemoveReference::new(
            evidence,
            ReferenceEnd::ReferencedArtifactElement,
            element,
        ))?;
        Ok(())
    })?;
    Ok(Uncited {
        element: element.to_owned(),
        mutation,
    })
}
