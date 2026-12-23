//! The case's texts, and the language each is written in.

use crate::{Shared, lock};

/// Sets a node's text in `language`, one of `edit_languages` (LG1, LG6,
/// LG7); without it, in the interface language, as the page writes until
/// it offers the two (LG2).
#[tauri::command]
pub(crate) fn set_text(
    id: String,
    field: af_api::contract::TextField,
    text: String,
    language: Option<String>,
    state: Shared<'_>,
) -> Result<af_api::contract::EditResult, String> {
    let mut desktop = lock(&state)?;
    Ok(match language {
        Some(language) => desktop.core.set_text_in(&id, field, &text, &language),
        None => desktop.core.set_text(&id, field, &text),
    })
}

/// Says the text of a node's statement in `from` (empty for none) is in
/// `to`, one of `edit_languages`; `when_held` says what happens to a text
/// `to` holds (#1307).
#[tauri::command]
pub(crate) fn set_statement_language(
    id: String,
    from: String,
    to: String,
    when_held: af_api::contract::WhenHeld,
    state: Shared<'_>,
) -> Result<af_api::contract::EditResult, String> {
    Ok(lock(&state)?
        .core
        .set_statement_language(&id, &from, &to, when_held))
}

/// Removes the text of a node's statement in `language` (empty for none),
/// the others kept (#1307).
#[tauri::command]
pub(crate) fn remove_statement_text(
    id: String,
    language: String,
    state: Shared<'_>,
) -> Result<af_api::contract::EditResult, String> {
    Ok(lock(&state)?.core.remove_statement_text(&id, &language))
}

/// Adds a description to a node after its others, holding `text` in
/// `language`, one of `edit_languages` (W97, #1364).
#[tauri::command]
pub(crate) fn add_description(
    id: String,
    text: String,
    language: String,
    state: Shared<'_>,
) -> Result<af_api::contract::EditResult, String> {
    Ok(lock(&state)?.core.add_description(&id, &text, &language))
}

/// Sets the text in `language` of a node's further description `key`, its
/// SACM id (W98, #1364).
#[tauri::command]
pub(crate) fn set_description_text(
    id: String,
    key: String,
    text: String,
    language: String,
    state: Shared<'_>,
) -> Result<af_api::contract::EditResult, String> {
    Ok(lock(&state)?
        .core
        .set_description_text(&id, &key, &text, &language))
}

/// Removes a node's further description `key`, its SACM id, with every
/// language it holds (W99, #1364).
#[tauri::command]
pub(crate) fn remove_description(
    id: String,
    key: String,
    state: Shared<'_>,
) -> Result<af_api::contract::EditResult, String> {
    Ok(lock(&state)?.core.remove_description(&id, &key))
}

/// Clears an away element's own identifier, name and statement (W95,
/// AF-GSN-015's repair; #742).
#[tauri::command]
pub(crate) fn clear_away_text(
    id: String,
    revision: u32,
    state: Shared<'_>,
) -> Result<af_api::contract::EditResult, String> {
    Ok(lock(&state)?.core.clear_away_text(&id, revision))
}

/// How many texts of the case have no language, and, with `language`, how
/// many tagging them with it would tag and leave (#1195); null with
/// nothing open.
#[tauri::command]
pub(crate) fn untagged_texts(
    language: Option<String>,
    state: Shared<'_>,
) -> Result<Option<af_api::contract::UntaggedTexts>, String> {
    Ok(lock(&state)?.core.untagged_texts(language.as_deref()))
}

/// Tags each text of the case that has no language with `language`
/// (#1195, W92), as asked at `revision`.
#[tauri::command]
pub(crate) fn tag_untagged(
    language: String,
    revision: u32,
    state: Shared<'_>,
) -> Result<af_api::contract::EditResult, String> {
    Ok(lock(&state)?.core.tag_untagged(&language, revision))
}

/// The two languages the open case's texts are written in, and the others
/// it holds (LG2, LG4); null with nothing open.
#[tauri::command]
pub(crate) fn edit_languages(
    state: Shared<'_>,
) -> Result<Option<af_api::contract::EditLanguages>, String> {
    Ok(lock(&state)?.core.edit_languages())
}

/// Chooses the open case's second language for the session (#1322):
/// `language`, or with null English alone. Nothing is written to the file.
#[tauri::command]
pub(crate) fn choose_second_language(
    language: Option<String>,
    state: Shared<'_>,
) -> Result<af_api::contract::SecondLanguage, String> {
    Ok(lock(&state)?
        .core
        .choose_second_language(language.as_deref()))
}

/// Takes back the choice of the open case's second language (#1322): LG4
/// then reads it from the file, else from the interface language.
#[tauri::command]
pub(crate) fn clear_second_language(
    state: Shared<'_>,
) -> Result<af_api::contract::SecondLanguage, String> {
    Ok(lock(&state)?.core.clear_second_language())
}
