//! The catalogue (SG1, SG2): its contract's types, the parts the
//! application reads, and the checks a catalogue must pass before it is used.
//! Keys the contract has and this does not name are kept out, as the
//! contract allows a minor version to add them.

use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// The catalogue built in: SCCG 0.18.0, the submodule at its release (SG1).
const BUILT_IN: &str =
    include_str!("../../../external/safety-case-core-guidelines/dist/sccg.full.json");

/// The major version of the contract this reads (`schema_version` 6.x.y).
pub const CONTRACT_MAJOR: u32 = 6;

/// The states of a data package the contract defines, which a review
/// packet uses by these ids.
pub const AVAILABILITY_STATES: [&str; 5] = [
    "available",
    "not_implemented",
    "empty",
    "withheld",
    "partial",
];

/// The types a field can have besides an item type (`value_types`); each
/// may also be a list, as `list of string`.
pub const VALUE_TYPES: [&str; 3] = ["string", "boolean", "positive integer"];

/// The names a packet gives an element that has no review role (contract
/// 6.0.0): GSN's choice and references, and an element whose type the
/// source does not give, or gives and SCCG has no name for.
pub const CHOICE: &str = "GSN Choice";
pub const MODULE_REFERENCE: &str = "GSN Module Reference";
pub const CONTRACT_REFERENCE: &str = "GSN Contract Reference";
pub const UNKNOWN: &str = "Unknown";
pub const OTHER: &str = "Other";

/// The assessment codes `review_result` must define.
pub const ASSESSMENT_CODES: [&str; 4] = ["finding", "no_finding", "not_applicable", "cannot_judge"];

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
    /// Every type a packet can name; one with a role can be reviewed.
    pub element_types: Vec<ElementType>,
    pub data_packages: Vec<DataPackage>,
    /// What each state of a data package means (`available`, `empty`,
    /// `not_implemented`, `withheld`, `partial`).
    pub availability_states: Vec<AvailabilityState>,
    pub prechecks: Vec<Precheck>,
    pub reference_sources: Vec<ReferenceSource>,
    /// Sent with each pass of a review; `{question}` is its one placeholder.
    pub review_pass_instruction: Option<String>,
    pub review_pass_merge: String,
    pub when_unavailable: String,
    /// How a review treats a package cut at its `max_items`, sent verbatim.
    pub when_partial: String,
    /// What the types of `field_types` are, as a sentence.
    pub value_types: String,
    /// The types of the items a list field holds, by id.
    pub item_types: Vec<ItemType>,
    /// What one review of one element returns: the instruction sent with
    /// every request, and the codes and states it uses.
    pub review_result: ReviewResult,
}

/// The type of an item of a list field, such as `parent_element`.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct ItemType {
    pub id: String,
    pub description: String,
    /// The item type whose fields this one also has.
    #[serde(default)]
    pub extends: Option<String>,
    pub fields: BTreeMap<String, ItemField>,
}

/// A field of an item type.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct ItemField {
    pub meaning: String,
    pub required: bool,
    #[serde(rename = "type")]
    pub field_type: String,
    /// The most items a list field is sent with, for each item (contract
    /// 5.1.0); the item says how many were left out.
    #[serde(default)]
    pub max_items: Option<u32>,
}

/// `review_result`: the instruction, and the ids a result uses.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct ReviewResult {
    /// Sent verbatim with every review request, with the codes.
    pub instruction: String,
    pub assessment_codes: Vec<Code>,
    pub pass_states: Vec<Code>,
    pub review_states: Vec<Code>,
}

/// An id of `review_result` and what it means.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct Code {
    pub id: String,
    pub meaning: String,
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
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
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
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub distinguish_from: Vec<Distinguish>,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct Examples {
    pub bad: String,
    pub good: String,
    pub problem: String,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct Reference {
    pub source_id: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub clauses: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct Distinguish {
    pub id: String,
    pub note: String,
}

/// What a tool is given with the guideline.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct Tool {
    pub applicable_elements: Vec<String>,
    pub detection_hints: Vec<String>,
    pub suggested_checks: Vec<SuggestedCheck>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub markers: Vec<Marker>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub thresholds: Vec<Threshold>,
    /// The shape of a repair, offered, never applied without review.
    pub repair: Vec<Repair>,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct SuggestedCheck {
    pub id: String,
    pub description: String,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct Marker {
    pub kind: String,
    pub effect: String,
    pub terms: Vec<String>,
    /// Its terms in other languages than English (contract 6.1.0).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub localized_terms: Vec<LocalizedTerms>,
}

/// Terms of a marker in one language that match by one rule of the
/// catalogue's `marker_matching`.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct LocalizedTerms {
    pub language: String,
    #[serde(rename = "match")]
    pub matching: String,
    pub terms: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct Threshold {
    pub id: String,
    pub value: i64,
    pub unit: String,
    pub note: String,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct Repair {
    pub action: String,
    pub statement: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub element_role: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attach_to: Option<String>,
}

/// A review profile: the guidelines one element role is reviewed against.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct Profile {
    pub id: String,
    pub display_name: String,
    pub description: String,
    /// The element types it applies to, by name.
    pub applies_to: Vec<String>,
    pub guideline_ids: Vec<String>,
    pub required_data: Vec<String>,
    pub optional_data: Vec<String>,
    /// Why each package is required or optional.
    pub data_rationale: DataRationale,
    #[serde(default)]
    pub review_passes: Vec<Pass>,
    /// Exceptions to `when_unavailable`: a required package whose absence
    /// leaves some guidelines with nothing to judge.
    #[serde(default)]
    pub when_absent: Vec<WhenAbsent>,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct DataRationale {
    #[serde(default)]
    pub required: Vec<Rationale>,
    #[serde(default)]
    pub optional: Vec<Rationale>,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct Rationale {
    pub id: String,
    pub rationale: String,
}

/// A required package whose absence leaves guidelines unassessable.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct WhenAbsent {
    pub id: String,
    pub unassessable_guideline_ids: Vec<String>,
    pub statement: String,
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

/// A type a packet can give an element: of a notation, but for `Unknown`
/// and `Other`, and with a role when the element can be reviewed.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct ElementType {
    pub element: String,
    #[serde(default)]
    pub notation: Option<String>,
    #[serde(default)]
    pub element_role: Option<String>,
    pub basis: String,
}

impl ElementType {
    /// Whether it is a GSN element of `role`.
    pub fn is_gsn(&self, role: crate::roles::Role) -> bool {
        self.notation.as_deref() == Some("GSN")
            && self.element_role.as_deref() == Some(role.as_str())
    }
}

/// A data package: what a reviewer is given, under these field names.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct DataPackage {
    pub id: String,
    /// `selected_element` or `supporting`.
    pub role: String,
    pub element_role: Option<String>,
    pub display_name: String,
    pub description: String,
    pub required_fields: Vec<String>,
    pub optional_fields: Vec<String>,
    /// What each field holds, by its name.
    pub field_meanings: BTreeMap<String, String>,
    /// Each field's type: a value type, an item type's id, or a list of
    /// either, as `list of parent_element`.
    pub field_types: BTreeMap<String, String>,
    /// The most items a list field is sent with; the rest are left out and
    /// the package is `partial`.
    #[serde(default)]
    pub max_items: BTreeMap<String, u32>,
}

impl DataPackage {
    /// Whether `name` is one of its fields.
    pub fn has_field(&self, name: &str) -> bool {
        self.required_fields
            .iter()
            .chain(&self.optional_fields)
            .any(|field| field == name)
    }

    /// Whether the field can hold a list of items.
    pub fn has_list_field(&self, name: &str) -> bool {
        self.has_field(name)
            && self
                .field_types
                .get(name)
                .is_some_and(|kind| kind.starts_with("list of "))
    }
}

/// A state a data package can be in, and what it means.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct AvailabilityState {
    pub id: String,
    pub display_name: String,
    pub meaning: String,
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
    /// Two guidelines, profiles, data packages, element types or passes of
    /// one profile with the same id.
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
    /// A data package naming a field twice, or with no meaning for one.
    PackageField { package: String, field: String },
    /// A profile's `when_absent` for a package it does not require, or
    /// naming a guideline not in the profile.
    WhenAbsent { profile: String, package: String },
    /// A type a packet names an element with no role by, missing from the
    /// element types, or given a role; or a role no GSN type has.
    ElementType(String),
    /// An availability state the contract defines missing from the registry.
    AvailabilityState(String),
    /// A guideline both retired and published.
    RetiredPublished(String),
    /// A retirement replaced by a guideline not published.
    Replacement { retired: String, by: String },
    /// A `distinguish_from` naming a guideline not published.
    Distinguish { guideline: String, from: String },
    /// A `max_items` for a field of the package that is not a list.
    MaxItems { package: String, field: String },
    /// A `field_types` entry, or an item type's field, whose type is neither
    /// a value type nor an item type; or an item type extending none.
    FieldType { owner: String, field: String },
    /// A `review_result` without one of the four assessment codes.
    AssessmentCode(String),
}

impl Profile {
    /// Only supporting data actually requested by this profile can prevent a judgment.
    pub fn supports(&self, catalogue: &Catalogue, id: &str) -> bool {
        self.required_data
            .iter()
            .chain(&self.optional_data)
            .any(|name| name == id)
            && catalogue
                .data_package(id)
                .is_some_and(|package| package.role == "supporting")
    }
}

impl Catalogue {
    /// The item type with this id.
    pub fn item_type(&self, id: &str) -> Option<&ItemType> {
        self.item_types.iter().find(|item| item.id == id)
    }

    /// The data package with this id.
    pub fn data_package(&self, id: &str) -> Option<&DataPackage> {
        self.data_packages.iter().find(|package| package.id == id)
    }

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

/// The built-in catalogue's JSON, as SCCG publishes it: what an agent
/// reads as a resource (MF11).
pub fn built_in_source() -> &'static str {
    BUILT_IN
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
    unique(
        "element type",
        catalogue
            .element_types
            .iter()
            .map(|known| known.element.as_str()),
    )?;
    for name in [CHOICE, MODULE_REFERENCE, CONTRACT_REFERENCE, UNKNOWN, OTHER] {
        if !catalogue
            .element_types
            .iter()
            .any(|known| known.element == name && known.element_role.is_none())
        {
            return Err(CatalogueError::ElementType(name.to_owned()));
        }
    }
    for role in crate::roles::Role::ALL {
        if !catalogue
            .element_types
            .iter()
            .any(|known| known.is_gsn(role))
        {
            return Err(CatalogueError::ElementType(role.as_str().to_owned()));
        }
    }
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
    for package in &catalogue.data_packages {
        let mut seen: HashSet<&str> = HashSet::new();
        for field in package
            .required_fields
            .iter()
            .chain(&package.optional_fields)
        {
            if !seen.insert(field.as_str()) || !package.field_meanings.contains_key(field) {
                return Err(CatalogueError::PackageField {
                    package: package.id.clone(),
                    field: field.clone(),
                });
            }
        }
    }
    for profile in &catalogue.review_profiles {
        for absent in &profile.when_absent {
            if !profile.required_data.contains(&absent.id)
                || absent
                    .unassessable_guideline_ids
                    .iter()
                    .any(|id| !profile.guideline_ids.contains(id))
            {
                return Err(CatalogueError::WhenAbsent {
                    profile: profile.id.clone(),
                    package: absent.id.clone(),
                });
            }
        }
    }
    for state in AVAILABILITY_STATES {
        if !catalogue
            .availability_states
            .iter()
            .any(|known| known.id == state)
        {
            return Err(CatalogueError::AvailabilityState(state.to_owned()));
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
    types(catalogue)?;
    for code in ASSESSMENT_CODES {
        if !catalogue
            .review_result
            .assessment_codes
            .iter()
            .any(|known| known.id == code)
        {
            return Err(CatalogueError::AssessmentCode(code.to_owned()));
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

/// Every type a package's `field_types` or an item type's field names is
/// known, an item type extends one that is, and each `max_items` is for a
/// list field of its package.
fn types(catalogue: &Catalogue) -> Result<(), CatalogueError> {
    let items: HashSet<&str> = catalogue
        .item_types
        .iter()
        .map(|item| item.id.as_str())
        .collect();
    let known = |name: &str| {
        let name = name.strip_prefix("list of ").unwrap_or(name);
        VALUE_TYPES.contains(&name) || items.contains(name)
    };
    for package in &catalogue.data_packages {
        for (field, name) in &package.field_types {
            if !known(name) {
                return Err(CatalogueError::FieldType {
                    owner: package.id.clone(),
                    field: field.clone(),
                });
            }
        }
        for field in package.max_items.keys() {
            if !package.has_list_field(field) {
                return Err(CatalogueError::MaxItems {
                    package: package.id.clone(),
                    field: field.clone(),
                });
            }
        }
    }
    for item in &catalogue.item_types {
        if item
            .extends
            .as_deref()
            .is_some_and(|base| !items.contains(base))
        {
            return Err(CatalogueError::FieldType {
                owner: item.id.clone(),
                field: "extends".to_owned(),
            });
        }
        for (field, definition) in &item.fields {
            if !known(&definition.field_type) {
                return Err(CatalogueError::FieldType {
                    owner: item.id.clone(),
                    field: field.clone(),
                });
            }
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
