//! The changes of the glossary and of the evidence.

use crate::{WasmCore, json};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
impl WasmCore {
    /// Sets the location of the evidence `evidence` in the `Resource`
    /// `resource` it cites, or in a new one; an artifact package made for it
    /// is named `new_package_name`. Written in `language`, one of
    /// `editLanguages` (LG1, LG7); without it, in the interface language,
    /// as the page writes until it chooses (LG2). `EditResult` as JSON.
    #[wasm_bindgen(js_name = setEvidenceLocation)]
    pub fn set_evidence_location(
        &mut self,
        evidence: &str,
        resource: Option<String>,
        new_package_name: &str,
        text: &str,
        language: Option<String>,
    ) -> Result<String, JsError> {
        json(&match language {
            Some(language) => self.core.set_evidence_location_in(
                evidence,
                resource.as_deref(),
                new_package_name,
                text,
                &language,
            ),
            None => self.core.set_evidence_location(
                evidence,
                resource.as_deref(),
                new_package_name,
                text,
            ),
        })
    }

    /// Sets the name, the version or the date (`field`) of the `Artifact`
    /// `artifact` the evidence `evidence` cites, or of the only one, or of a
    /// new one; an artifact package made for it is named `new_package_name`
    /// (W53). A name is written in `language`, checked as a node's name is
    /// (LG6), or without it keeps its own (#1362). `EditResult` as JSON.
    #[wasm_bindgen(js_name = setEvidenceArtifact)]
    pub fn set_evidence_artifact(
        &mut self,
        evidence: &str,
        artifact: Option<String>,
        new_package_name: &str,
        field: &str,
        text: &str,
        language: Option<String>,
    ) -> Result<String, JsError> {
        let field: af_api::contract::ArtifactField =
            serde_json::from_value(serde_json::Value::String(field.to_owned()))
                .map_err(|_| JsError::new("core-field"))?;
        json(&self.core.set_evidence_artifact(
            evidence,
            artifact.as_deref(),
            new_package_name,
            field,
            text,
            language.as_deref(),
        ))
    }

    /// `CitableEvidence` as JSON: every `Artifact` and `Resource` a piece
    /// of evidence may cite (W101); `None` when nothing is open.
    #[wasm_bindgen(js_name = citableEvidence)]
    pub fn citable_evidence(&self) -> Result<Option<String>, JsError> {
        self.core
            .citable_evidence()
            .map(|citable| json(&citable))
            .transpose()
    }

    /// The evidence `evidence` cites the `Artifact` or `Resource` `element`
    /// the file holds already (W101). `EditResult` as JSON.
    #[wasm_bindgen(js_name = citeEvidence)]
    pub fn cite_evidence(&mut self, evidence: &str, element: &str) -> Result<String, JsError> {
        json(&self.core.cite_evidence(evidence, element))
    }

    /// The evidence `evidence` stops citing the `Artifact` or `Resource`
    /// `element`, which stays in the file (W104). `EditResult` as JSON.
    #[wasm_bindgen(js_name = stopCiting)]
    pub fn stop_citing(&mut self, evidence: &str, element: &str) -> Result<String, JsError> {
        json(&self.core.stop_citing(evidence, element))
    }

    /// `CaseInputs` as JSON: what a report may be said to cover without
    /// naming it anew (V37); `None` when nothing is open.
    #[wasm_bindgen(js_name = caseInputs)]
    pub fn case_inputs(&self) -> Result<Option<String>, JsError> {
        self.core
            .case_inputs()
            .map(|inputs| json(&inputs))
            .transpose()
    }

    /// The report `artifact` covers the input `key` at `version`, or with
    /// none stops covering it (W106). `EditResult` as JSON.
    #[wasm_bindgen(js_name = setCovers)]
    pub fn set_covers(
        &mut self,
        artifact: &str,
        key: &str,
        name: Option<String>,
        language: Option<String>,
        version: Option<String>,
    ) -> Result<String, JsError> {
        json(&self.core.set_covers(
            artifact,
            key,
            name.as_deref(),
            language.as_deref(),
            version.as_deref(),
        ))
    }

    /// Removes the `Resource` `resource`, which nothing cites, as asked at
    /// `revision` (W52). `EditResult` as JSON.
    #[wasm_bindgen(js_name = removeResource)]
    pub fn remove_resource(&mut self, resource: &str, revision: u32) -> Result<String, JsError> {
        json(&self.core.remove_resource(resource, revision))
    }

    /// Removes the `Artifact` `artifact`, which nothing cites, as asked at
    /// `revision` (W103, #1380). `EditResult` as JSON.
    #[wasm_bindgen(js_name = removeArtifact)]
    pub fn remove_artifact(&mut self, artifact: &str, revision: u32) -> Result<String, JsError> {
        json(&self.core.remove_artifact(artifact, revision))
    }

    /// Adds a term written `text`, defined as `definition` (empty for none)
    /// in `language`, one of `editLanguages`, to the package `package` or the
    /// file's one; a package made for it is named `new_package_name`.
    /// `EditResult` as JSON.
    #[wasm_bindgen(js_name = addTerm)]
    pub fn add_term(
        &mut self,
        package: Option<String>,
        new_package_name: &str,
        text: &str,
        definition: &str,
        language: &str,
        categories: Vec<String>,
    ) -> Result<String, JsError> {
        json(&self.core.add_term(
            package.as_deref(),
            new_package_name,
            text,
            definition,
            language,
            &categories,
        ))
    }

    /// Sets the text `field` (a `TermField`, such as `definition`) of the
    /// term `id` to `text`, a name or a definition in `language`, one of
    /// `editLanguages` (LG1, LG6, LG7); without it, in the interface
    /// language (LG2). `EditResult` as JSON.
    #[wasm_bindgen(js_name = setTermText)]
    pub fn set_term_text(
        &mut self,
        id: &str,
        field: &str,
        text: &str,
        language: Option<String>,
    ) -> Result<String, JsError> {
        let field: af_api::contract::TermField =
            serde_json::from_value(serde_json::Value::String(field.to_owned()))
                .map_err(|_| JsError::new("core-field"))?;
        json(&match language {
            Some(language) => self.core.set_term_text_in(id, field, text, &language),
            None => self.core.set_term_text(id, field, text),
        })
    }

    /// Sets the categories of the term `id`. `EditResult` as JSON.
    #[wasm_bindgen(js_name = setTermCategories)]
    pub fn set_term_categories(
        &mut self,
        id: &str,
        categories: Vec<String>,
    ) -> Result<String, JsError> {
        json(&self.core.set_term_categories(id, &categories))
    }

    /// Removes the term `id`. `EditResult` as JSON.
    #[wasm_bindgen(js_name = removeTerm)]
    pub fn remove_term(&mut self, id: &str) -> Result<String, JsError> {
        json(&self.core.remove_term(id))
    }

    /// Adds a glossary named `name`, in `language` when one is given (LG6).
    /// `EditResult` as JSON.
    #[wasm_bindgen(js_name = addGlossary)]
    pub fn add_glossary(
        &mut self,
        name: &str,
        language: Option<String>,
    ) -> Result<String, JsError> {
        json(&self.core.add_glossary(name, language.as_deref()))
    }

    /// Renames the glossary `id`, in `language` when one is given (LG6);
    /// without it, its language kept. `EditResult` as JSON.
    #[wasm_bindgen(js_name = setGlossaryName)]
    pub fn set_glossary_name(
        &mut self,
        id: &str,
        name: &str,
        language: Option<String>,
    ) -> Result<String, JsError> {
        json(&self.core.set_glossary_name(id, name, language.as_deref()))
    }

    /// Adds a category named `name`, in `language` when one is given (LG6),
    /// placed as a term is. `EditResult` as JSON.
    #[wasm_bindgen(js_name = addCategory)]
    pub fn add_category(
        &mut self,
        package: Option<String>,
        new_package_name: &str,
        name: &str,
        language: Option<String>,
    ) -> Result<String, JsError> {
        json(&self.core.add_category(
            package.as_deref(),
            new_package_name,
            name,
            language.as_deref(),
        ))
    }

    /// Renames the category `id`, in `language` when given (LG6): English,
    /// the second language, or the one the name has (empty for none);
    /// without it, its language kept. `EditResult` as JSON.
    #[wasm_bindgen(js_name = setCategoryName)]
    pub fn set_category_name(
        &mut self,
        id: &str,
        name: &str,
        language: Option<String>,
    ) -> Result<String, JsError> {
        json(
            &self
                .core
                .set_category_name_in(id, name, language.as_deref()),
        )
    }

    /// Removes the category `id`. `EditResult` as JSON.
    #[wasm_bindgen(js_name = removeCategory)]
    pub fn remove_category(&mut self, id: &str) -> Result<String, JsError> {
        json(&self.core.remove_category(id))
    }

    /// Adds the term `term` as context of the node `node` (W44), as asked
    /// at `revision`. `EditResult` as JSON.
    #[wasm_bindgen(js_name = addTermContext)]
    pub fn add_term_context(
        &mut self,
        node: &str,
        term: &str,
        revision: u32,
    ) -> Result<String, JsError> {
        json(&self.core.add_term_context(node, term, revision))
    }
}
