//! What a report examined, each at a version (WC1 to WC3 of
//! `docs/roadmap/change-impact.md`, #1489): "FIT-07 covers the brake control
//! unit, 4.2". Read as V37 and recorded as W106 of
//! `docs/standards/sacm-gsn-mapping.md`.
//!
//! A thing examined is an **input**: a component, a requirement, a set of
//! conditions. It is an `Artifact` with a `version` (SACM 2.3 §12.7) and a
//! key ([`INPUT_KEY`]). That a report covers it is an
//! `ArtifactAssetRelationship` (§12.14) from the report's `Artifact` to the
//! input's. §12.14 leaves the meaning to the relationship's name and
//! description, which are free text, so one that says this is tagged
//! ([`DEPENDS_ON_KEY`]), and no other is ever read as saying it.

use std::collections::HashSet;

use af_gsn::commands::Named;
use af_terms::text;
use sacm::edit::{
    self, AddReference, Batch, BatchError, BatchMutation, CreateArtifact,
    CreateArtifactAssetRelationship, DeleteElement, RemoveReference, SetTaggedValue,
};
use sacm::model::{
    Document, ElementId, ElementKind as SacmKind, LangString, MultiLangString, ReferenceEnd,
    SacmElement,
};

use crate::edit::{LocationError, Refusal, artifact_removal, cites, held_ids, in_pattern_copy};
use crate::evidence::{name, name_language};

/// The key of the `TaggedValue` that makes an `ArtifactAssetRelationship`
/// say its sources depend on its targets; its content is `true` (WC3).
pub const DEPENDS_ON_KEY: &str = "assuranceForge.dependsOn";
/// The key of the `TaggedValue` that makes an `Artifact` an input, holding
/// the key a change file names it by (WC3, WC5).
pub const INPUT_KEY: &str = "assuranceForge.input";
/// The name a dependency made here has, as §12.14 says a name describes
/// what the relationship means.
const RELATIONSHIP_NAME: &str = "Covers";

/// Something a report covers (V37).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Covered {
    /// The SACM id of the input's `Artifact`.
    pub input: String,
    /// The key a change file names it by; `None` for an `Artifact` with
    /// none, which no change file can name.
    pub key: Option<String>,
    /// Its name as T2 reads it, and the `lang` of it.
    pub name: Option<String>,
    pub name_language: Option<String>,
    /// The version the report examined, as written (§12.7).
    pub version: Option<String>,
}

/// An input the file has: every `Artifact` with one key (V37).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Input {
    pub key: String,
    /// The name of the first with the key, which a new version takes (W106).
    pub name: Option<String>,
    pub name_language: Option<String>,
    /// Each version the file has of it, once, in document order.
    pub versions: Vec<String>,
}

/// What a change of what a report covers changed (W106).
#[derive(Clone, Debug)]
pub struct Cover {
    /// The SACM id of the input's `Artifact` now covered; `None` when the
    /// report stops covering it.
    pub input: Option<String>,
    pub mutation: BatchMutation,
}

/// What a report is said to cover (W106).
#[derive(Clone, Copy, Debug)]
pub struct Covering<'a> {
    /// The `Artifact` of the report.
    pub artifact: &'a str,
    /// The key of the input.
    pub key: &'a str,
    /// The name of an input the file has not yet, and the language it is
    /// written in. For one it has, none, or the name it has.
    pub name: Option<&'a str>,
    pub language: Option<&'a str>,
    /// The version the report examined; `None`, or empty, to stop covering
    /// the input at any version.
    pub version: Option<&'a str>,
}

/// The key of an input, when `element` is one: an `Artifact` with a
/// [`INPUT_KEY`] that reads as something.
pub fn input_key(element: SacmElement<'_>) -> Option<&str> {
    if element.kind() != SacmKind::Artifact {
        return None;
    }
    tag(element, INPUT_KEY).filter(|key| !key.is_empty())
}

/// The first content of the tagged value `key` of `element`, without the
/// space around it.
fn tag<'a>(element: SacmElement<'a>, key: &str) -> Option<&'a str> {
    let content = element.tagged_value(key)?.content()?;
    Some(content.values().first()?.content()?.trim())
}

/// V37: what the report `artifact` covers, each once, in the order the file
/// says so: the `Artifact`s that an `ArtifactAssetRelationship` tagged
/// [`DEPENDS_ON_KEY`] = `true` names as targets, of those that name the
/// report as a source. No other relationship is read as this (WC3).
pub fn covers(document: &Document, artifact: &str) -> Vec<Covered> {
    let mut seen = HashSet::new();
    dependencies(document, artifact)
        .iter()
        .flat_map(|relationship| relationship.references(ReferenceEnd::ArtifactTarget))
        .filter(|target| seen.insert(target.as_str()))
        .filter_map(|target| document.get(target.as_str()))
        .filter(|target| target.kind() == SacmKind::Artifact)
        .map(|input| Covered {
            input: input.id().as_str().to_owned(),
            key: input_key(input).map(str::to_owned),
            name: name(document, input),
            name_language: name_language(document, input),
            version: input.version().map(str::to_owned),
        })
        .collect()
}

/// Whether the report `artifact` covers something [`covers`] cannot give: a
/// target in another file, one that names nothing, or one that is no
/// `Artifact`. What is compared with the versions it covers is then not all
/// of it.
pub fn covers_unread(document: &Document, artifact: &str) -> bool {
    dependencies(document, artifact).iter().any(|relationship| {
        !relationship.hrefs(ReferenceEnd::ArtifactTarget).is_empty()
            || relationship
                .references(ReferenceEnd::ArtifactTarget)
                .iter()
                .any(|target| {
                    document
                        .get(target.as_str())
                        .is_none_or(|element| element.kind() != SacmKind::Artifact)
                })
    })
}

/// Whether a report is said to cover `artifact` (V37): its version is then
/// the one that report examined. libSACM's index leaves out an `href`, so a
/// dependency's targets held as one are read here: an `XPointer` into this
/// file that names `artifact`, or that is of another form than an id and may
/// name it. One into another file names nothing here.
pub(crate) fn is_covered(document: &Document, artifact: &str) -> bool {
    let named = document.referrers(artifact).iter().any(|referrer| {
        referrer.end() == ReferenceEnd::ArtifactTarget && is_dependency(referrer.holder())
    });
    named
        || document
            .elements()
            .filter(|element| !element.hrefs(ReferenceEnd::ArtifactTarget).is_empty())
            .filter(|element| is_dependency(*element))
            .flat_map(|element| element.hrefs(ReferenceEnd::ArtifactTarget))
            .filter(|href| href.document().is_empty())
            .any(|href| pointed_id(href.fragment()).is_none_or(|id| id == artifact))
}

/// The id an `XPointer` of the form `xpointer(id('A1'))` names; `None` for
/// one of another form, which is not evaluated.
fn pointed_id(fragment: &str) -> Option<&str> {
    let quoted = fragment.strip_prefix("xpointer(id(")?.strip_suffix("))")?;
    ['\'', '"']
        .into_iter()
        .find_map(|quote| quoted.strip_prefix(quote)?.strip_suffix(quote))
        .filter(|id| !id.contains(['\'', '"', '(', ')', ' ']))
}

/// Whether `element` says its sources depend on its targets (V37): an
/// `ArtifactAssetRelationship` tagged [`DEPENDS_ON_KEY`] = `true`.
pub fn is_dependency(element: SacmElement<'_>) -> bool {
    element.kind() == SacmKind::ArtifactAssetRelationship
        && tag(element, DEPENDS_ON_KEY) == Some("true")
}

/// The dependencies that are of the report `artifact` alone, and that
/// nothing refers to: they say something of it and of nothing else, so they
/// go with it when it is removed (W103).
pub(crate) fn own(document: &Document, artifact: &str) -> Vec<ElementId> {
    let report = document.get(artifact);
    if report.is_none_or(|report| report.kind() != SacmKind::Artifact) {
        return Vec::new();
    }
    dependencies(document, artifact)
        .into_iter()
        .filter(|relationship| {
            alone(*relationship, artifact)
                && !relationship.is_citation()
                && std::iter::once(*relationship)
                    .chain(relationship.descendants().map(|(below, _)| below))
                    .all(|held| document.referrers(held.id().as_str()).is_empty())
                && af_gsn::commands::named(document, relationship.id()) == Named::Not
        })
        .map(|relationship| relationship.id().clone())
        .collect()
}

/// Whether `relationship` has no source but `report`, in this file or
/// another: an `href` is a source too, which libSACM holds unread.
fn alone(relationship: SacmElement<'_>, report: &str) -> bool {
    relationship.hrefs(ReferenceEnd::ArtifactSource).is_empty()
        && relationship
            .references(ReferenceEnd::ArtifactSource)
            .iter()
            .all(|source| source.as_str() == report)
}

/// The relationships that say `artifact` depends on something, each once,
/// in the order libSACM indexes them.
fn dependencies<'d>(document: &'d Document, artifact: &str) -> Vec<SacmElement<'d>> {
    let mut seen = HashSet::new();
    document
        .referrers(artifact)
        .iter()
        .filter(|referrer| referrer.end() == ReferenceEnd::ArtifactSource)
        .map(|referrer| referrer.holder())
        .filter(|holder| is_dependency(*holder) && seen.insert(holder.id().as_str()))
        .collect()
}

/// The `Artifact`s with the key `key`, or with any for `None`, in document
/// order; none that a pattern's copy holds, which no edit of the case
/// reaches (TP14).
fn artifacts<'d>(document: &'d Document, key: Option<&str>) -> Vec<(&'d str, SacmElement<'d>)> {
    document
        .elements()
        .filter_map(|element| Some((input_key(element)?, element)))
        .filter(|(held, _)| key.is_none_or(|key| *held == key))
        .filter(|(_, element)| !in_pattern_copy(document, element.id().as_str()))
        .collect()
}

/// The inputs the file has, by key, in document order: what a report may be
/// said to cover without naming it anew (W106).
pub fn inputs(document: &Document) -> Vec<Input> {
    let mut found: Vec<Input> = Vec::new();
    for (key, element) in artifacts(document, None) {
        let version = element.version().map(str::to_owned);
        if let Some(input) = found.iter_mut().find(|input| input.key == key) {
            input
                .versions
                .extend(version.filter(|version| !input.versions.contains(version)));
        } else {
            found.push(Input {
                key: key.to_owned(),
                name: name(document, element),
                name_language: name_language(document, element),
                versions: version.into_iter().collect(),
            });
        }
    }
    found
}

/// W106: the report `covering.artifact` covers the input with the key
/// `covering.key` at `covering.version`, and at no other version; with no
/// version, it stops covering it. For this report alone: another that
/// covers the same input covers the version it did.
///
/// - **The input** is the first `Artifact` with that key and version. With
///   none, one is made in the `ArtifactPackage` holding the report: named as
///   the first with that key, or, for a key the file has not, as
///   `covering.name` says.
/// - **The dependency** is an `ArtifactAssetRelationship` in the same
///   package, named "Covers", from the report to the input, tagged
///   [`DEPENDS_ON_KEY`].
/// - **An input it leaves** that nothing in the file refers to any more, and
///   that says nothing but its name, key and version, goes with it: it was
///   there only to be covered. One that says more, or that another file may
///   cite (W103), stays.
///
/// `None` when the report covers just that already.
///
/// # Errors
///
/// AF-EVID-019 when `covering.artifact` is no `Artifact` held by a plain
/// `ArtifactPackage`, or is itself the input; AF-EDIT-103 inside a pattern's
/// copy; AF-EVID-020 for no key; AF-EVID-021 for a key the file has not and
/// no name, AF-EVID-010 for a name and no language; AF-EVID-022 for a name
/// other than the one the input has; AF-EVID-023 when the dependency to change is
/// of several reports on several inputs, or something refers to it; and
/// libSACM's refusal of a character a file cannot hold.
pub fn set_covers(
    document: &mut Document,
    covering: Covering<'_>,
) -> Result<Option<Cover>, LocationError> {
    let trimmed = |text: Option<&'_ str>| text.map(|text| text.trim().to_owned());
    let key = covering.key.trim().to_owned();
    let version = trimmed(covering.version).filter(|text| !text.is_empty());
    let new_name = trimmed(covering.name).filter(|text| !text.is_empty());
    if in_pattern_copy(document, covering.artifact) {
        return Err(Refusal::InPatternPackage.into());
    }
    let report = document
        .get(covering.artifact)
        .filter(|element| element.kind() == SacmKind::Artifact && !element.is_citation())
        .ok_or(Refusal::NotReport)?;
    let package = report
        .parent()
        .filter(|parent| parent.kind() == SacmKind::ArtifactPackage)
        .map(|parent| parent.id().clone())
        .ok_or(Refusal::NotReport)?;
    if key.is_empty() {
        return Err(Refusal::InputKey.into());
    }
    if input_key(report) == Some(key.as_str()) {
        return Err(Refusal::NotReport.into());
    }
    let report = report.id().clone();
    let known = artifacts(document, Some(&key));
    // A name says which input is meant: another than it has is refused
    // whatever is asked, as what the caller says is then not what is done.
    if let (Some((_, first)), Some(given)) = (known.first(), &new_name)
        && name(document, *first).as_deref().map(str::trim) != Some(given.as_str())
    {
        return Err(Refusal::InputNamed.into());
    }
    let covered = covers(document, report.as_str());
    let wanted = match &version {
        None => None,
        Some(version) => Some(Wanted {
            // The one of that version covered already, before another that
            // says the same.
            held: {
                let same: Vec<SacmElement<'_>> = known
                    .iter()
                    .map(|(_, element)| *element)
                    .filter(|element| element.version().map(str::trim) == Some(version))
                    .collect();
                same.iter()
                    .find(|element| covered.iter().any(|it| it.input == element.id().as_str()))
                    .or(same.first())
                    .map(|element| element.id().clone())
            },
            name: match (known.first(), &new_name) {
                (Some((_, first)), _) => first.name().cloned().unwrap_or_default(),
                (None, None) => return Err(Refusal::InputName.into()),
                (None, Some(name)) => {
                    let language = covering
                        .language
                        .filter(|language| !language.is_empty())
                        .ok_or(Refusal::NameLanguage)?;
                    text::renamed(&LangString::default(), name, Some(language)).unwrap_or_default()
                }
            },
            version: version.clone(),
        }),
    };
    let held = wanted.as_ref().and_then(|wanted| wanted.held.as_ref());
    let linked = held.is_some_and(|held| covered.iter().any(|it| it.input == held.as_str()));
    let drops = drops(document, report.as_str(), &key, held)?;
    if drops.is_empty() && (wanted.is_none() || linked) {
        return Ok(None);
    }
    let mut input = None;
    let mutation = edit::batch(document, |tx| -> Result<(), BatchError> {
        if let Some(wanted) = &wanted {
            let id = match &wanted.held {
                Some(held) => held.clone(),
                None => make_input(tx, &package, &key, wanted)?,
            };
            // A dependency of this report alone names the new version in
            // place of the old, and keeps what else it says.
            let kept = drops.iter().find(|drop| drop.alone);
            if linked {
                // Named already: only the other versions go.
            } else if let Some(kept) = kept {
                tx.apply(AddReference::new(
                    kept.relationship.clone(),
                    ReferenceEnd::ArtifactTarget,
                    id.clone(),
                ))?;
            } else {
                let link = CreateArtifactAssetRelationship::new(
                    package.clone(),
                    LangString::new(RELATIONSHIP_NAME).with_lang(text::DEFAULT_LANGUAGE),
                    [report.clone()],
                    [id.clone()],
                );
                let link = tx.apply(link)?.created_ids()[0].clone();
                tx.apply(SetTaggedValue::new(link, DEPENDS_ON_KEY, "true"))?;
            }
            input = Some(id.as_str().to_owned());
        }
        for drop in &drops {
            drop.make(tx, &report)?;
        }
        let mut left = HashSet::new();
        for gone in drops.iter().flat_map(|drop| &drop.inputs) {
            if left.insert(gone) && only_covered(tx.document(), gone.as_str()) {
                tx.apply(DeleteElement::new(gone.clone()))?;
            }
        }
        Ok(())
    })
    .map_err(|error| {
        if cites(error.error()) {
            LocationError::Refused(Refusal::CoverShared)
        } else {
            LocationError::from(error)
        }
    })?;
    Ok(Some(Cover { input, mutation }))
}

/// The input a report is to cover: the `Artifact` the file has of it, or
/// the name and version of a new one.
struct Wanted {
    held: Option<ElementId>,
    name: LangString,
    version: String,
}

/// A dependency that no longer names the input at the versions `inputs`.
struct Dropped {
    relationship: ElementId,
    inputs: Vec<ElementId>,
    /// It is of the report alone, so its targets are the report's to change;
    /// else the report leaves its sources, and the others keep it.
    alone: bool,
}

impl Dropped {
    fn make(&self, tx: &mut Batch<'_>, report: &ElementId) -> Result<(), BatchError> {
        let relationship = &self.relationship;
        if !self.alone {
            tx.apply(RemoveReference::new(
                relationship.clone(),
                ReferenceEnd::ArtifactSource,
                report.clone(),
            ))?;
            return Ok(());
        }
        let names_more = tx.document().get(relationship).is_some_and(|element| {
            // An input in another file is one the report still covers.
            !element.hrefs(ReferenceEnd::ArtifactTarget).is_empty()
                || element
                    .references(ReferenceEnd::ArtifactTarget)
                    .iter()
                    .any(|target| !self.inputs.contains(target))
        });
        if !names_more {
            tx.apply(DeleteElement::new(relationship.clone()))?;
            return Ok(());
        }
        for input in &self.inputs {
            tx.apply(RemoveReference::new(
                relationship.clone(),
                ReferenceEnd::ArtifactTarget,
                input.clone(),
            ))?;
        }
        Ok(())
    }
}

/// The dependencies of `report` on an input with the key `key`, but on
/// `kept`, each with the inputs it no longer names. AF-EVID-023 for one of
/// several reports that names other inputs too: the report cannot leave it
/// without leaving those.
fn drops(
    document: &Document,
    report: &str,
    key: &str,
    kept: Option<&ElementId>,
) -> Result<Vec<Dropped>, Refusal> {
    let mut found = Vec::new();
    for relationship in dependencies(document, report) {
        let targets = relationship.references(ReferenceEnd::ArtifactTarget);
        let mut inputs: Vec<ElementId> = Vec::new();
        for target in targets {
            let of_key = document
                .get(target.as_str())
                .is_some_and(|element| input_key(element) == Some(key));
            if of_key && Some(target) != kept && !inputs.contains(target) {
                inputs.push(target.clone());
            }
        }
        if inputs.is_empty() {
            continue;
        }
        let alone = alone(relationship, report);
        let names_more = targets.iter().any(|target| !inputs.contains(target))
            || !relationship.hrefs(ReferenceEnd::ArtifactTarget).is_empty();
        if !alone && names_more {
            return Err(Refusal::CoverShared);
        }
        found.push(Dropped {
            relationship: relationship.id().clone(),
            inputs,
            alone,
        });
    }
    Ok(found)
}

/// A new input: an `Artifact` with the name and version wanted, tagged with
/// its key.
fn make_input(
    tx: &mut Batch<'_>,
    package: &ElementId,
    key: &str,
    wanted: &Wanted,
) -> Result<ElementId, BatchError> {
    let create = CreateArtifact::new(package.clone(), wanted.name.clone())
        .with_version(wanted.version.as_str());
    let input = tx.apply(create)?.created_ids()[0].clone();
    tx.apply(SetTaggedValue::new(input.clone(), INPUT_KEY, key))?;
    Ok(input)
}

/// Whether the input `id`, which a report has just left, was there only to
/// be covered: W103 would let it be removed, and it says nothing else.
pub(crate) fn only_covered(document: &Document, id: &str) -> bool {
    document.get(id).is_some_and(|input| {
        only_an_input(document, input) && artifact_removal(document, id).is_none()
    })
}

/// Whether `element` is an input that says nothing but its name, version
/// and key, and covers nothing itself, exactly as W106 makes one. One that
/// says more may be a document evidence cites too, such as an FMEA a review
/// covers, or hold what another tool knows it by.
pub(crate) fn only_an_input(document: &Document, element: SacmElement<'_>) -> bool {
    let bare = |element: SacmElement<'_>| {
        element.gid().is_none()
            && element.uuid().is_none()
            && element.label().is_none()
            && !element.is_citation()
            && !element.is_abstract()
            && !element.has_preserved_content()
            // No `xmi:id` but its own: none on its name, or on a text or value
            // it holds, which another tool may know it by.
            && held_ids(element).count() == 1
            && element.proxies().is_empty()
            && ReferenceEnd::ALL
                .iter()
                .all(|&end| element.references(end).is_empty() && element.hrefs(end).is_empty())
    };
    // The key alone, once and in no language.
    let written = |text: Option<&MultiLangString>| {
        text.is_some_and(|text| matches!(text.values(), [only] if only.lang().is_none() && !only.is_expression_lang_string()))
    };
    input_key(element).is_some()
        && element.date().is_none()
        && bare(element)
        && element.children().count() == 1
        && element.children().all(|tag| {
            bare(tag) && tag.children().count() == 0 && written(tag.key()) && written(tag.content())
        })
        && dependencies(document, element.id().as_str()).is_empty()
}
