//! The catalogue (SG1, SG2): its contract's types, the parts the
//! application reads, and the checks a catalogue must pass before it is used.
//! Keys the contract has and this does not name are kept out, as the
//! contract allows a minor version to add them.

use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;

use serde::Deserialize;

/// The catalogue built in: SCCG 0.11.0, the submodule at its release (SG1).
const BUILT_IN: &str =
    include_str!("../../../external/safety-case-core-guidelines/dist/sccg.full.json");

/// The major version of the contract this reads (`schema_version` 3.x.y).
pub const CONTRACT_MAJOR: u32 = 3;

/// The SCCG catalogue, as `dist/sccg.full.json` gives it.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct Catalogue {
    pub sccg_version: String,
    pub schema_version: String,
    pub document: Document,
    pub categories: Vec<Category>,
    pub guidelines: Vec<Guideline>,
    pub review_profiles: Vec<Profile>,
    pub retired_guidelines: Vec<Retired>,
    pub selectable_elements: Vec<Selectable>,
    pub data_packages: Vec<DataPackage>,
    pub prechecks: Vec<Precheck>,
    pub reference_sources: Vec<ReferenceSource>,
    /// Sent with each pass of a review; `{question}` is its one placeholder.
    pub review_pass_instruction: Option<String>,
    pub review_pass_merge: String,
    pub when_unavailable: String,
}

/// Its title, copyright and licence: the attribution (SG9).
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct Document {
    pub title: String,
    pub copyright: String,
    pub license: License,
    pub purpose: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct License {
    pub id: String,
    pub name: String,
    pub url: String,
}

/// One of the guideline families: CL, AR, EV, SU, LF, RD.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct Category {
    pub id: String,
    pub title: String,
    pub index_title: String,
    pub description: Option<String>,
}

/// A published guideline.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct Guideline {
    pub id: String,
    pub category: String,
    pub title: String,
    pub statement: String,
    pub short_rule: String,
    pub rationale: String,
    pub review_prompts: Vec<String>,
    pub examples: Examples,
    pub references: Vec<Reference>,
    pub tool: Tool,
    /// The guidelines it is told apart from, and how.
    #[serde(default)]
    pub distinguish_from: Vec<Distinguish>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct Examples {
    pub bad: String,
    pub good: String,
    pub problem: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct Reference {
    pub source_id: String,
    #[serde(default)]
    pub clauses: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct Distinguish {
    pub id: String,
    pub note: String,
}

/// What a tool is given with the guideline.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct Tool {
    pub applicable_elements: Vec<String>,
    pub detection_hints: Vec<String>,
    pub suggested_checks: Vec<SuggestedCheck>,
    #[serde(default)]
    pub markers: Vec<Marker>,
    #[serde(default)]
    pub thresholds: Vec<Threshold>,
    /// The shape of a repair, offered, never applied without review.
    pub repair: Vec<Repair>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct SuggestedCheck {
    pub id: String,
    pub description: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct Marker {
    pub kind: String,
    pub effect: String,
    pub terms: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct Threshold {
    pub id: String,
    pub value: i64,
    pub unit: String,
    pub note: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct Repair {
    pub action: String,
    pub statement: String,
    pub element_role: Option<String>,
    pub attach_to: Option<String>,
}

/// A review profile: the guidelines one element role is reviewed against.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct Profile {
    pub id: String,
    pub display_name: String,
    pub description: String,
    /// The selectable elements it applies to, by name.
    pub applies_to: Vec<String>,
    pub guideline_ids: Vec<String>,
    pub required_data: Vec<String>,
    pub optional_data: Vec<String>,
    #[serde(default)]
    pub review_passes: Vec<Pass>,
}

/// A pass of a profile's review: one question, and its guidelines.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct Pass {
    pub id: String,
    pub display_name: String,
    pub question: String,
    pub guideline_ids: Vec<String>,
}

/// A guideline no longer published, and what replaced it.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct Retired {
    pub id: String,
    pub title: String,
    pub replaced_by: Vec<String>,
    pub retired_in: String,
    pub note: String,
}

/// An element of a notation, and its role.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct Selectable {
    pub element: String,
    pub notation: String,
    pub element_role: String,
    pub basis: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct DataPackage {
    pub id: String,
    /// `selected_element` or `supporting`.
    pub role: String,
    pub element_role: Option<String>,
}

/// A deterministic pre-check: its definition is `fires_when`.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct Precheck {
    pub id: String,
    pub display_name: String,
    pub description: String,
    pub related_guideline_ids: Vec<String>,
    pub expected_data: Vec<String>,
    pub result_type: String,
    pub fires_when: String,
    pub interpretation: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct ReferenceSource {
    pub id: String,
    pub display_name: String,
}

/// Why a catalogue is not used (SG2).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CatalogueError {
    /// Not JSON of the contract's shape.
    Unreadable(String),
    /// A contract of another major version, or one not given as x.y.z.
    Contract(String),
    /// Two guidelines, profiles, data packages or passes of one profile
    /// with the same id.
    Duplicate { kind: &'static str, id: String },
    /// A profile without exactly one required `selected_element` package,
    /// or with one that names no element role.
    SelectedElement { profile: String },
    /// A profile naming a data package the catalogue does not define.
    DataPackage { profile: String, package: String },
    /// A profile whose passes do not divide its guidelines, each once, or
    /// with a pass that has no id or no guideline.
    Passes { profile: String },
    /// A pre-check naming a guideline not published.
    PrecheckGuideline { precheck: String, guideline: String },
    /// A profile naming a guideline not published.
    ProfileGuideline { profile: String, guideline: String },
    /// No `review_pass_instruction`, or one without `{question}` once and
    /// no other brace.
    PassInstruction,
    /// A guideline both retired and published.
    RetiredPublished(String),
    /// A retirement replaced by a guideline not published.
    Replacement { retired: String, by: String },
    /// A `distinguish_from` naming a guideline not published.
    Distinguish { guideline: String, from: String },
}

impl Catalogue {
    /// The published guideline with this id.
    pub fn guideline(&self, id: &str) -> Option<&Guideline> {
        self.guidelines.iter().find(|guideline| guideline.id == id)
    }

    /// The retired guideline with this id.
    pub fn retired(&self, id: &str) -> Option<&Retired> {
        self.retired_guidelines
            .iter()
            .find(|retired| retired.id == id)
    }
}

/// `json` as a catalogue, checked as SG2 says; the C++ loader's refusals.
///
/// # Errors
///
/// The first [`CatalogueError`] found.
pub fn read(json: &str) -> Result<Catalogue, CatalogueError> {
    let catalogue: Catalogue = serde_json::from_str(json)
        .map_err(|error| CatalogueError::Unreadable(error.to_string()))?;
    check(&catalogue)?;
    Ok(catalogue)
}

/// The catalogue built in, read once. Its tests make sure it is read; an
/// error here is a build that should not have passed them.
///
/// # Errors
///
/// The built-in catalogue's [`CatalogueError`], if it has one.
pub fn built_in() -> Result<&'static Catalogue, &'static CatalogueError> {
    static ONCE: OnceLock<Result<Catalogue, CatalogueError>> = OnceLock::new();
    ONCE.get_or_init(|| read(BUILT_IN)).as_ref()
}

fn check(catalogue: &Catalogue) -> Result<(), CatalogueError> {
    // x.y.z, each a number, of this major.
    let parts: Vec<Option<u32>> = catalogue
        .schema_version
        .split('.')
        .map(|part| part.parse::<u32>().ok())
        .collect();
    if parts.len() != 3 || parts.iter().any(Option::is_none) || parts[0] != Some(CONTRACT_MAJOR) {
        return Err(CatalogueError::Contract(catalogue.schema_version.clone()));
    }
    unique(
        "guideline",
        catalogue
            .guidelines
            .iter()
            .map(|guideline| guideline.id.as_str()),
    )?;
    unique(
        "profile",
        catalogue
            .review_profiles
            .iter()
            .map(|profile| profile.id.as_str()),
    )?;
    unique(
        "data package",
        catalogue
            .data_packages
            .iter()
            .map(|package| package.id.as_str()),
    )?;
    let published: HashSet<&str> = catalogue
        .guidelines
        .iter()
        .map(|guideline| guideline.id.as_str())
        .collect();
    let packages: HashMap<&str, &DataPackage> = catalogue
        .data_packages
        .iter()
        .map(|package| (package.id.as_str(), package))
        .collect();
    for profile in &catalogue.review_profiles {
        if let Some(unknown) = profile
            .required_data
            .iter()
            .chain(&profile.optional_data)
            .find(|id| !packages.contains_key(id.as_str()))
        {
            return Err(CatalogueError::DataPackage {
                profile: profile.id.clone(),
                package: unknown.clone(),
            });
        }
        let selected: Vec<&DataPackage> = profile
            .required_data
            .iter()
            .filter_map(|id| packages.get(id.as_str()).copied())
            .filter(|package| package.role == "selected_element")
            .collect();
        if selected.len() != 1
            || selected
                .iter()
                .any(|package| package.element_role.as_deref().is_none_or(str::is_empty))
        {
            return Err(CatalogueError::SelectedElement {
                profile: profile.id.clone(),
            });
        }
        if let Some(unknown) = profile
            .guideline_ids
            .iter()
            .find(|id| !published.contains(id.as_str()))
        {
            return Err(CatalogueError::ProfileGuideline {
                profile: profile.id.clone(),
                guideline: unknown.clone(),
            });
        }
        unique(
            "pass",
            profile.review_passes.iter().map(|pass| pass.id.as_str()),
        )?;
        if !profile.review_passes.is_empty() && !partitions(profile) {
            return Err(CatalogueError::Passes {
                profile: profile.id.clone(),
            });
        }
    }
    // `{question}` once, and no other placeholder.
    if catalogue
        .review_pass_instruction
        .as_deref()
        .is_none_or(|instruction| {
            instruction.matches("{question}").count() != 1
                || instruction.matches(['{', '}']).count() != 2
        })
    {
        return Err(CatalogueError::PassInstruction);
    }
    for precheck in &catalogue.prechecks {
        if let Some(unknown) = precheck
            .related_guideline_ids
            .iter()
            .find(|id| !published.contains(id.as_str()))
        {
            return Err(CatalogueError::PrecheckGuideline {
                precheck: precheck.id.clone(),
                guideline: unknown.clone(),
            });
        }
    }
    for retired in &catalogue.retired_guidelines {
        if published.contains(retired.id.as_str()) {
            return Err(CatalogueError::RetiredPublished(retired.id.clone()));
        }
        if let Some(by) = retired
            .replaced_by
            .iter()
            .find(|id| !published.contains(id.as_str()))
        {
            return Err(CatalogueError::Replacement {
                retired: retired.id.clone(),
                by: by.clone(),
            });
        }
    }
    for guideline in &catalogue.guidelines {
        if let Some(from) = guideline
            .distinguish_from
            .iter()
            .find(|other| !published.contains(other.id.as_str()))
        {
            return Err(CatalogueError::Distinguish {
                guideline: guideline.id.clone(),
                from: from.id.clone(),
            });
        }
    }
    Ok(())
}

/// The first id of `ids` given twice, as a refusal.
fn unique<'a>(
    kind: &'static str,
    ids: impl Iterator<Item = &'a str>,
) -> Result<(), CatalogueError> {
    let mut seen: HashSet<&str> = HashSet::new();
    for id in ids {
        if !seen.insert(id) {
            return Err(CatalogueError::Duplicate {
                kind,
                id: id.to_owned(),
            });
        }
    }
    Ok(())
}

/// Whether the profile's passes, each with an id and a guideline, hold its
/// guidelines, each in exactly one.
fn partitions(profile: &Profile) -> bool {
    let mut seen: HashSet<&str> = HashSet::new();
    for pass in &profile.review_passes {
        if pass.id.is_empty() || pass.guideline_ids.is_empty() {
            return false;
        }
        for id in &pass.guideline_ids {
            if !seen.insert(id.as_str()) {
                return false;
            }
        }
    }
    let all: HashSet<&str> = profile.guideline_ids.iter().map(String::as_str).collect();
    seen == all
}
