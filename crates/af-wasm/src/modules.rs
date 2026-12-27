//! The changes of the case's modules, their contracts and away elements.

use crate::{WasmCore, json};
use af_api::contract::ElementKind;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
impl WasmCore {
    /// Adds an empty argument package named `name` beside the argument
    /// package `beside`, or where W57 puts one when it is null.
    /// `EditResult` as JSON; its element is the package.
    #[wasm_bindgen(js_name = addModule)]
    pub fn add_module(&mut self, beside: Option<String>, name: &str) -> Result<String, JsError> {
        json(&self.core.add_module(beside.as_deref(), name))
    }

    /// Adds an empty argument package named `name` inside the argument
    /// package `inside` (W57, MX21 a). `EditResult` as JSON; its element is
    /// the package.
    #[wasm_bindgen(js_name = addModuleInside)]
    pub fn add_module_inside(&mut self, inside: &str, name: &str) -> Result<String, JsError> {
        json(&self.core.add_module_inside(inside, name))
    }

    /// `AwayChoices` as JSON: the away elements the add menu offers under
    /// the node `parent` (W60, W61); `None` when nothing is open.
    #[wasm_bindgen(js_name = awayChoices)]
    pub fn away_choices(&self, parent: &str) -> Result<Option<String>, JsError> {
        self.core
            .away_choices(parent)
            .map(|choices| json(&choices))
            .transpose()
    }

    /// Adds an away element of `kind` (an `ElementKind`, such as `goal`)
    /// under `parent`, citing `cites` (W60 to W62), in a contract module
    /// through the interface of `module` (W72), from the add menu of
    /// `revision`.
    /// `EditResult` as JSON; its element is the away element.
    #[wasm_bindgen(js_name = addAway)]
    pub fn add_away(
        &mut self,
        parent: &str,
        kind: &str,
        cites: &str,
        as_context: bool,
        module: Option<String>,
        revision: u32,
    ) -> Result<String, JsError> {
        let kind: ElementKind = serde_json::from_value(serde_json::Value::String(kind.to_owned()))
            .map_err(|_| JsError::new("core-kind"))?;
        json(
            &self
                .core
                .add_away(parent, kind, cites, as_context, module.as_deref(), revision),
        )
    }

    /// Adds a module reference under `parent` naming the argument package
    /// `module` (W68), in support or as context, from the add menu of
    /// `revision`. `EditResult` as JSON; its element is the reference.
    #[wasm_bindgen(js_name = addModuleReference)]
    pub fn add_module_reference(
        &mut self,
        parent: &str,
        module: &str,
        as_context: bool,
        revision: u32,
    ) -> Result<String, JsError> {
        json(
            &self
                .core
                .add_module_reference(parent, module, as_context, revision),
        )
    }

    /// `ContractParticipants` as JSON: the modules a new contract module
    /// may relate (W71); `None` when nothing is open.
    #[wasm_bindgen(js_name = contractParticipants)]
    pub fn contract_participants(&self) -> Result<Option<String>, JsError> {
        self.core
            .contract_participants()
            .map(|participants| json(&participants))
            .transpose()
    }

    /// `ContractTable` as JSON: the contract table of the contract module
    /// `id` (CA14); `None` when nothing is open or `id` is no contract
    /// module.
    #[wasm_bindgen(js_name = contractTable)]
    pub fn contract_table(&self, id: &str) -> Result<Option<String>, JsError> {
        self.core
            .contract_table(id)
            .map(|table| json(&table))
            .transpose()
    }

    /// Makes a contract module named `name` relating the argument packages
    /// `participants` (W71). `EditResult` as JSON; its element is the
    /// contract module.
    #[wasm_bindgen(js_name = addContractModule)]
    pub fn add_contract_module(
        &mut self,
        name: &str,
        participants: Vec<String>,
    ) -> Result<String, JsError> {
        json(&self.core.add_contract_module(name, &participants))
    }

    /// Renames the argument package or contract module `id` (W58, W73).
    /// `EditResult` as JSON.
    #[wasm_bindgen(js_name = renameModule)]
    pub fn rename_module(&mut self, id: &str, name: &str) -> Result<String, JsError> {
        json(&self.core.rename_module(id, name))
    }

    /// Sets the name of the case's package `id` (W93), as asked at
    /// `revision`, in `language` when given (LG6): English, the second
    /// language, or the one the name has (empty for none); without it, its
    /// language kept. `EditResult` as JSON.
    #[wasm_bindgen(js_name = setCaseName)]
    pub fn set_case_name(
        &mut self,
        id: &str,
        name: &str,
        language: Option<String>,
        revision: u32,
    ) -> Result<String, JsError> {
        json(
            &self
                .core
                .set_case_name(id, name, language.as_deref(), revision),
        )
    }

    /// Sets the description of the module, contract module or case `id` to
    /// `text` in `language`, one of `editLanguages` (W102, #1358).
    /// `EditResult` as JSON.
    #[wasm_bindgen(js_name = setPackageDescription)]
    pub fn set_package_description(
        &mut self,
        id: &str,
        text: &str,
        language: &str,
    ) -> Result<String, JsError> {
        json(&self.core.set_package_description(id, text, language))
    }

    /// Removes the argument package or contract module `id` (W59, W73), as
    /// asked at `revision`.
    /// `EditResult` as JSON.
    #[wasm_bindgen(js_name = removeModule)]
    pub fn remove_module(&mut self, id: &str, revision: u32) -> Result<String, JsError> {
        json(&self.core.remove_module(id, revision))
    }
}
