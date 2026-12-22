//! Patterns: used, instantiated and edited.

use crate::{WasmCore, json};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
impl WasmCore {
    /// Removes the pattern package `id`, the copy of a pattern a use made,
    /// whole (W82), as asked at `revision`. `EditResult` as JSON.
    #[wasm_bindgen(js_name = removePattern)]
    pub fn remove_pattern(&mut self, id: &str, revision: u32) -> Result<String, JsError> {
        json(&self.core.remove_pattern(id, revision))
    }

    /// Sets the topic `topic` (a `PatternTopic`, such as `intent`) of the
    /// open pattern's description to `text` (W77), in `language`, one of
    /// `editLanguages`; without it, in the interface language (LG2).
    /// `EditResult` as JSON.
    #[wasm_bindgen(js_name = setPatternText)]
    pub fn set_pattern_text(
        &mut self,
        topic: &str,
        text: &str,
        language: Option<String>,
    ) -> Result<String, JsError> {
        let topic: af_api::contract::PatternTopic =
            serde_json::from_value(serde_json::Value::String(topic.to_owned()))
                .map_err(|_| JsError::new("core-topic"))?;
        json(&match language {
            Some(language) => self.core.set_pattern_text_in(topic, text, &language),
            None => self.core.set_pattern_text(topic, text),
        })
    }

    /// Declares `token` a parameter of the open pattern, with `definition`,
    /// in a glossary named `new_package_name` when the file has none (W79).
    /// `EditResult` as JSON.
    #[wasm_bindgen(js_name = declareParameter)]
    pub fn declare_parameter(
        &mut self,
        token: &str,
        definition: &str,
        new_package_name: &str,
    ) -> Result<String, JsError> {
        json(
            &self
                .core
                .declare_parameter(token, definition, new_package_name),
        )
    }

    /// What Use pattern… asks of the pattern file whose text is `text`
    /// (W80, W81; TP11). `PatternFormResult` as JSON.
    #[wasm_bindgen(js_name = patternForm)]
    pub fn pattern_form(&self, text: &str) -> Result<String, JsError> {
        json(&self.core.pattern_form(text))
    }

    /// What Instantiate… on the node `id` asks (pattern templates plan,
    /// T10): `InstantiateFormResult` as JSON. Nothing changes.
    #[wasm_bindgen(js_name = instantiateForm)]
    pub fn instantiate_form(&self, id: &str) -> Result<String, JsError> {
        json(&self.core.instantiate_form(id))
    }

    /// What the Patterns panel shows of the pattern file whose text is
    /// `text` (TP9): `PatternSummaryResult` as JSON. Nothing open changes.
    #[wasm_bindgen(js_name = patternSummary)]
    pub fn pattern_summary(&self, text: &str) -> Result<String, JsError> {
        json(&self.core.pattern_summary(text))
    }

    /// What the use of the pattern whose file text is `text` that `ask`
    /// (`PatternUseAsk` as JSON) says would leave (W80): `PatternPreview`
    /// as JSON. Nothing of the case changes.
    #[wasm_bindgen(js_name = patternPreview)]
    pub fn pattern_preview(&mut self, text: &str, ask: &str) -> Result<String, JsError> {
        let ask: af_api::contract::PatternUseAsk =
            serde_json::from_str(ask).map_err(|_| JsError::new("core-serialize"))?;
        json(&self.core.pattern_preview(text, &ask))
    }

    /// Uses the pattern whose file text is `text` in the open case as `ask`
    /// (`PatternUseAsk` as JSON) says, as asked at `revision` (W80, W81).
    /// `EditResult` as JSON.
    #[wasm_bindgen(js_name = usePattern)]
    pub fn use_pattern(&mut self, text: &str, ask: &str, revision: u32) -> Result<String, JsError> {
        let ask: af_api::contract::PatternUseAsk =
            serde_json::from_str(ask).map_err(|_| JsError::new("core-serialize"))?;
        json(&self.core.use_pattern(text, &ask, revision))
    }
}
