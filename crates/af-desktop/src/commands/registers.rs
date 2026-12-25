//! The changes of the glossary and of the evidence.

use crate::{Shared, lock};

#[tauri::command]
pub(crate) fn add_term_context(
    node: String,
    term: String,
    revision: u32,
    state: Shared<'_>,
) -> Result<af_api::contract::EditResult, String> {
    Ok(lock(&state)?.core.add_term_context(&node, &term, revision))
}

#[tauri::command]
pub(crate) fn add_term(
    package: Option<String>,
    new_package_name: String,
    text: String,
    definition: String,
    language: String,
    categories: Vec<String>,
    state: Shared<'_>,
) -> Result<af_api::contract::EditResult, String> {
    Ok(lock(&state)?.core.add_term(
        package.as_deref(),
        &new_package_name,
        &text,
        &definition,
        &language,
        &categories,
    ))
}

/// Sets a text of a term, a name or a definition in `language`, one of
/// `edit_languages`; without it, in the interface language (LG2).
#[tauri::command]
pub(crate) fn set_term_text(
    id: String,
    field: af_api::contract::TermField,
    text: String,
    language: Option<String>,
    state: Shared<'_>,
) -> Result<af_api::contract::EditResult, String> {
    let mut desktop = lock(&state)?;
    Ok(match language {
        Some(language) => desktop.core.set_term_text_in(&id, field, &text, &language),
        None => desktop.core.set_term_text(&id, field, &text),
    })
}

#[tauri::command]
pub(crate) fn set_term_categories(
    id: String,
    categories: Vec<String>,
    state: Shared<'_>,
) -> Result<af_api::contract::EditResult, String> {
    Ok(lock(&state)?.core.set_term_categories(&id, &categories))
}

#[tauri::command]
pub(crate) fn remove_term(
    id: String,
    state: Shared<'_>,
) -> Result<af_api::contract::EditResult, String> {
    Ok(lock(&state)?.core.remove_term(&id))
}

/// Adds a glossary, in `language` when given (LG6); without it, in English.
#[tauri::command]
pub(crate) fn add_glossary(
    name: String,
    language: Option<String>,
    state: Shared<'_>,
) -> Result<af_api::contract::EditResult, String> {
    Ok(lock(&state)?.core.add_glossary(&name, language.as_deref()))
}

/// Renames a glossary, in `language` when given (LG6); without it, its
/// language kept.
#[tauri::command]
pub(crate) fn set_glossary_name(
    id: String,
    name: String,
    language: Option<String>,
    state: Shared<'_>,
) -> Result<af_api::contract::EditResult, String> {
    Ok(lock(&state)?
        .core
        .set_glossary_name(&id, &name, language.as_deref()))
}

/// Adds a category, its name in `language` when given (LG6); without it, in
/// English.
#[tauri::command]
pub(crate) fn add_category(
    package: Option<String>,
    new_package_name: String,
    name: String,
    language: Option<String>,
    state: Shared<'_>,
) -> Result<af_api::contract::EditResult, String> {
    Ok(lock(&state)?.core.add_category(
        package.as_deref(),
        &new_package_name,
        &name,
        language.as_deref(),
    ))
}

/// Renames a category, in `language` when given (LG6); without it, its
/// language kept.
#[tauri::command]
pub(crate) fn set_category_name(
    id: String,
    name: String,
    language: Option<String>,
    state: Shared<'_>,
) -> Result<af_api::contract::EditResult, String> {
    Ok(lock(&state)?
        .core
        .set_category_name_in(&id, &name, language.as_deref()))
}

#[tauri::command]
pub(crate) fn remove_category(
    id: String,
    state: Shared<'_>,
) -> Result<af_api::contract::EditResult, String> {
    Ok(lock(&state)?.core.remove_category(&id))
}

/// Sets an evidence's location in `language`, one of `edit_languages`;
/// without it, in the interface language, as the page writes until it
/// chooses (LG2).
#[tauri::command]
pub(crate) fn set_evidence_location(
    evidence: String,
    resource: Option<String>,
    new_package_name: String,
    text: String,
    language: Option<String>,
    state: Shared<'_>,
) -> Result<af_api::contract::EditResult, String> {
    let mut desktop = lock(&state)?;
    Ok(match language {
        Some(language) => desktop.core.set_evidence_location_in(
            &evidence,
            resource.as_deref(),
            &new_package_name,
            &text,
            &language,
        ),
        None => desktop.core.set_evidence_location(
            &evidence,
            resource.as_deref(),
            &new_package_name,
            &text,
        ),
    })
}

/// Sets an evidence's Artifact's name, version, date, owner or status; a name in
/// `language`, checked as a node's name is (LG6), or without it keeping its
/// own (#1362).
#[tauri::command]
pub(crate) fn set_evidence_artifact(
    evidence: String,
    artifact: Option<String>,
    new_package_name: String,
    field: af_api::contract::ArtifactField,
    text: String,
    language: Option<String>,
    state: Shared<'_>,
) -> Result<af_api::contract::EditResult, String> {
    Ok(lock(&state)?.core.set_evidence_artifact(
        &evidence,
        artifact.as_deref(),
        &new_package_name,
        field,
        &text,
        language.as_deref(),
    ))
}

#[tauri::command]
pub(crate) fn citable_evidence(
    state: Shared<'_>,
) -> Result<Option<af_api::contract::CitableEvidence>, String> {
    Ok(lock(&state)?.core.citable_evidence())
}

#[tauri::command]
pub(crate) fn cite_evidence(
    evidence: String,
    element: String,
    state: Shared<'_>,
) -> Result<af_api::contract::EditResult, String> {
    Ok(lock(&state)?.core.cite_evidence(&evidence, &element))
}

#[tauri::command]
pub(crate) fn stop_citing(
    evidence: String,
    element: String,
    state: Shared<'_>,
) -> Result<af_api::contract::EditResult, String> {
    Ok(lock(&state)?.core.stop_citing(&evidence, &element))
}

#[tauri::command]
pub(crate) fn case_inputs(
    state: Shared<'_>,
) -> Result<Option<af_api::contract::CaseInputs>, String> {
    Ok(lock(&state)?.core.case_inputs())
}

#[tauri::command]
pub(crate) fn set_covers(
    artifact: String,
    key: String,
    name: Option<String>,
    language: Option<String>,
    version: Option<String>,
    state: Shared<'_>,
) -> Result<af_api::contract::EditResult, String> {
    Ok(lock(&state)?.core.set_covers(
        &artifact,
        &key,
        name.as_deref(),
        language.as_deref(),
        version.as_deref(),
    ))
}

#[tauri::command]
pub(crate) fn remove_resource(
    resource: String,
    revision: u32,
    state: Shared<'_>,
) -> Result<af_api::contract::EditResult, String> {
    Ok(lock(&state)?.core.remove_resource(&resource, revision))
}

#[tauri::command]
pub(crate) fn remove_artifact(
    artifact: String,
    revision: u32,
    state: Shared<'_>,
) -> Result<af_api::contract::EditResult, String> {
    Ok(lock(&state)?.core.remove_artifact(&artifact, revision))
}
