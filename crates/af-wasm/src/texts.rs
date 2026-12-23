//! The texts of a node, and the case's languages.

use crate::{WasmCore, json};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
impl WasmCore {
    /// `UntaggedTexts` as JSON: how many texts of the case have no
    /// language, and, with `language`, how many tagging them with it would
    /// tag and leave (#1195); `None` when nothing is open.
    #[wasm_bindgen(js_name = untaggedTexts)]
    pub fn untagged_texts(&self, language: Option<String>) -> Result<String, JsError> {
        json(&self.core.untagged_texts(language.as_deref()))
    }

    /// Tags each text of the case that has no language with `language`
    /// (#1195, W92), as asked at `revision`. `EditResult` as JSON.
    #[wasm_bindgen(js_name = tagUntagged)]
    pub fn tag_untagged(&mut self, language: &str, revision: u32) -> Result<String, JsError> {
        json(&self.core.tag_untagged(language, revision))
    }

    /// Clears the away element `id`'s own identifier, name and statement
    /// (W95, AF-GSN-015's repair; #742), as asked at `revision`.
    /// `EditResult` as JSON.
    #[wasm_bindgen(js_name = clearAwayText)]
    pub fn clear_away_text(&mut self, id: &str, revision: u32) -> Result<String, JsError> {
        json(&self.core.clear_away_text(id, revision))
    }

    /// Sets the text `field` (a `TextField`, such as `name`) of the node
    /// `id` to `text`, in `language`, one of `editLanguages` (LG1, LG6,
    /// LG7); without it, in the interface language, as the page writes
    /// until it offers the two (LG2). `EditResult` as JSON.
    #[wasm_bindgen(js_name = setText)]
    pub fn set_text(
        &mut self,
        id: &str,
        field: &str,
        text: &str,
        language: Option<String>,
    ) -> Result<String, JsError> {
        let field: af_api::contract::TextField =
            serde_json::from_value(serde_json::Value::String(field.to_owned()))
                .map_err(|_| JsError::new("core-field"))?;
        json(&match language {
            Some(language) => self.core.set_text_in(id, field, text, &language),
            None => self.core.set_text(id, field, text),
        })
    }

    /// Says the text of the node `id`'s statement in `from` (a language
    /// tag; empty for none) is in `to`, one of `editLanguages` (#1307);
    /// `whenHeld` (a `WhenHeld`: `refuse`, `swap` or `replace`) says what
    /// happens to a text `to` holds. `EditResult` as JSON.
    #[wasm_bindgen(js_name = setStatementLanguage)]
    pub fn set_statement_language(
        &mut self,
        id: &str,
        from: &str,
        to: &str,
        when_held: &str,
    ) -> Result<String, JsError> {
        let when_held: af_api::contract::WhenHeld =
            serde_json::from_value(serde_json::Value::String(when_held.to_owned()))
                .map_err(|_| JsError::new("core-when-held"))?;
        json(&self.core.set_statement_language(id, from, to, when_held))
    }

    /// Removes the text of the node `id`'s statement in `language` (a
    /// language tag; empty for none), the others kept (#1307).
    /// `EditResult` as JSON.
    #[wasm_bindgen(js_name = removeStatementText)]
    pub fn remove_statement_text(&mut self, id: &str, language: &str) -> Result<String, JsError> {
        json(&self.core.remove_statement_text(id, language))
    }

    /// Adds a description to the node `id` after its others, holding `text`
    /// in `language`, one of `editLanguages` (W97, #1364). `EditResult` as
    /// JSON.
    #[wasm_bindgen(js_name = addDescription)]
    pub fn add_description(
        &mut self,
        id: &str,
        text: &str,
        language: &str,
    ) -> Result<String, JsError> {
        json(&self.core.add_description(id, text, language))
    }

    /// Sets the text in `language` of the node `id`'s further description
    /// `key`, its SACM id as the details give it, to `text` (W98, #1364).
    /// `EditResult` as JSON.
    #[wasm_bindgen(js_name = setDescriptionText)]
    pub fn set_description_text(
        &mut self,
        id: &str,
        key: &str,
        text: &str,
        language: &str,
    ) -> Result<String, JsError> {
        json(&self.core.set_description_text(id, key, text, language))
    }

    /// Removes the node `id`'s further description `key`, its SACM id,
    /// with every language it holds (W99, #1364). `EditResult` as JSON.
    #[wasm_bindgen(js_name = removeDescription)]
    pub fn remove_description(&mut self, id: &str, key: &str) -> Result<String, JsError> {
        json(&self.core.remove_description(id, key))
    }

    /// The two languages the open case's texts are written in, and the
    /// others it holds (LG2, LG4): `EditLanguages` as JSON, or null with
    /// nothing open. Read again after each revision: a text written in the
    /// second language can make it one the file holds.
    #[wasm_bindgen(js_name = editLanguages)]
    pub fn edit_languages(&self) -> Result<String, JsError> {
        json(&self.core.edit_languages())
    }

    /// Chooses the open case's second language for the session (#1322):
    /// `language`, or with none English alone. Nothing is written to the
    /// file; its revision stays. `SecondLanguage` as JSON.
    #[wasm_bindgen(js_name = chooseSecondLanguage)]
    pub fn choose_second_language(&mut self, language: Option<String>) -> Result<String, JsError> {
        json(&self.core.choose_second_language(language.as_deref()))
    }

    /// Takes back the choice of the open case's second language (#1322):
    /// LG4 then reads it from the file, else from the interface language.
    /// `SecondLanguage` as JSON.
    #[wasm_bindgen(js_name = clearSecondLanguage)]
    pub fn clear_second_language(&mut self) -> Result<String, JsError> {
        json(&self.core.clear_second_language())
    }
}
