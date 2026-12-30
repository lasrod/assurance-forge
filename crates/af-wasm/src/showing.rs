//! What is shown: the diagram and the panels beside it.

use crate::{WasmCore, json};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
impl WasmCore {
    /// `DiagramAt` as JSON, or `None` when nothing is open.
    ///
    /// # Errors
    ///
    /// `faces-wanted` when a text of it needs the Japanese faces, not
    /// handed in yet (#1124): the page fetches them, hands them in
    /// (`addJapanese`) and asks again.
    pub fn diagram(&mut self) -> Result<Option<String>, JsError> {
        match self.core.laid_out() {
            Ok(at) => at.map(|at| json(&at)).transpose(),
            Err(af_api::FacesWanted) => Err(JsError::new(af_api::contract::FACES_WANTED)),
        }
    }

    /// `ElementDetails` as JSON, or `None` when no node has the id.
    pub fn element(&self, id: &str) -> Result<Option<String>, JsError> {
        self.core
            .element(id)
            .map(|details| json(&details))
            .transpose()
    }

    /// `RelationshipDetails` as JSON, or `None` when no edge is drawn for the id.
    pub fn relationship(&self, id: &str) -> Result<Option<String>, JsError> {
        self.core
            .relationship(id)
            .map(|details| json(&details))
            .transpose()
    }

    /// `ModuleLine` as JSON, or `None` when the architecture view shown has no line of the id.
    #[wasm_bindgen(js_name = moduleLine)]
    pub fn module_line(&self, id: &str) -> Result<Option<String>, JsError> {
        self.core
            .module_line(id)
            .map(|line| json(&line))
            .transpose()
    }

    /// `CseRegister` as JSON: the case's claim and evidence pairings; `None`
    /// when nothing is open.
    pub fn cse(&self) -> Result<Option<String>, JsError> {
        self.core.cse().map(|register| json(&register)).transpose()
    }

    /// `EvidenceRegister` as JSON: the case's evidence; `None` when nothing
    /// is open.
    pub fn evidence(&self) -> Result<Option<String>, JsError> {
        self.core
            .evidence()
            .map(|register| json(&register))
            .transpose()
    }

    /// `Guidelines` as JSON: the SCCG catalogue built in.
    pub fn guidelines(&self) -> Result<Option<String>, JsError> {
        self.core
            .guidelines()
            .map(|guidelines| json(&guidelines))
            .transpose()
    }

    /// `Glossary` as JSON: the case's terms; `None` when nothing is open.
    pub fn glossary(&self) -> Result<Option<String>, JsError> {
        self.core
            .glossary()
            .map(|glossary| json(&glossary))
            .transpose()
    }

    /// `GlossaryUses` as JSON: what refers to the term or category `id`;
    /// `None` when nothing is open.
    #[wasm_bindgen(js_name = glossaryUses)]
    pub fn glossary_uses(&self, id: &str) -> Result<Option<String>, JsError> {
        self.core
            .glossary_uses(id)
            .map(|uses| json(&uses))
            .transpose()
    }

    /// `TermUses` as JSON: where the statements use the terms; `None` when
    /// nothing is open.
    #[wasm_bindgen(js_name = termUses)]
    pub fn term_uses(&self) -> Result<Option<String>, JsError> {
        self.core.term_uses().map(|uses| json(&uses)).transpose()
    }

    /// Shows the argument package `package` as the diagram, or the whole
    /// case without one. Whether it is shown.
    #[wasm_bindgen(js_name = showPackage)]
    pub fn show_package(&mut self, package: Option<String>) -> bool {
        self.core.show_package(package.as_deref())
    }

    /// Shows the architecture view of the module of modules `of`, or of the
    /// whole case without one (contracts plan CA9). Whether it is shown.
    #[wasm_bindgen(js_name = showArchitecture)]
    pub fn show_architecture(&mut self, of: Option<String>) -> bool {
        self.core.show_architecture(of.as_deref())
    }

    /// `Problems` as JSON: the problem list at the revision, or `None` when
    /// nothing is open.
    pub fn problems(&mut self) -> Result<Option<String>, JsError> {
        self.core
            .problems()
            .map(|problems| json(&problems))
            .transpose()
    }

    /// `Found` as JSON: what a search of the case for `typed` finds, at most
    /// `limit` results a group (#1918), among what `filters` (`FindFilters` as
    /// JSON) allow, or `None` when nothing is open.
    pub fn find(
        &self,
        typed: &str,
        limit: u32,
        filters: &str,
        near: Option<String>,
    ) -> Result<Option<String>, JsError> {
        let filters: af_api::contract::FindFilters =
            serde_json::from_str(filters).map_err(|_| JsError::new("core-serialize"))?;
        self.core
            .find(typed, limit, &filters, near.as_deref())
            .map(|found| json(&found))
            .transpose()
    }

    /// `FindConnections[]` as JSON: what the element `id` is connected to, one
    /// step away, or `None` when nothing is open.
    pub fn connections(&self, id: &str) -> Result<Option<String>, JsError> {
        let connections = self.core.connections(id);
        connections.map(|each| json(&each)).transpose()
    }

    /// Takes the problem list in words (`FindProblems` as JSON), for `find` to
    /// look through.
    #[wasm_bindgen(js_name = findInProblems)]
    pub fn find_in_problems(&mut self, problems: &str) -> Result<(), JsError> {
        let problems: af_api::contract::FindProblems =
            serde_json::from_str(problems).map_err(|_| JsError::new("core-serialize"))?;
        self.core.find_in_problems(problems);
        Ok(())
    }

    /// `Legend` as JSON (#1320): every symbol's diagram and the symbols the
    /// diagram shown draws; `None` before the fonts are handed in.
    pub fn legend(&mut self) -> Result<Option<String>, JsError> {
        self.core.legend().map(|legend| json(&legend)).transpose()
    }

    /// `Overview` as JSON: the Assurance Overview's figures (#1488), or
    /// `None` when nothing is open.
    pub fn overview(&mut self) -> Result<Option<String>, JsError> {
        self.core
            .assurance_overview()
            .map(|overview| json(&overview))
            .transpose()
    }

    /// The overview's pictures of `ids`, modules' or nodes' SACM ids:
    /// `OverviewPicture[]` as JSON, or `None` when nothing is open or before
    /// the fonts are handed in.
    #[wasm_bindgen(js_name = overviewPictures)]
    pub fn overview_pictures(&self, ids: Vec<String>) -> Result<Option<String>, JsError> {
        self.core
            .overview_pictures(&ids)
            .map(|pictures| json(&pictures))
            .transpose()
    }

    /// `ChangesOpened` as JSON: the change file `bytes` held beside the open
    /// case, in place of any before (#1489).
    #[wasm_bindgen(js_name = openChanges)]
    pub fn open_changes(&mut self, bytes: &[u8]) -> Result<String, JsError> {
        json(&self.core.open_changes(bytes))
    }

    /// Lets the change file go; whether there was one.
    #[wasm_bindgen(js_name = closeChanges)]
    pub fn close_changes(&mut self) -> bool {
        self.core.close_changes()
    }

    /// `ChangeImpact` as JSON: what the change file held affects in the case
    /// as it is now, or `None` with no case or no file.
    #[wasm_bindgen(js_name = changeImpact)]
    pub fn change_impact(&self) -> Result<Option<String>, JsError> {
        self.core
            .change_impact()
            .map(|impact| json(&impact))
            .transpose()
    }

    /// `Outline` as JSON, or `None` when nothing is open.
    pub fn outline(&self) -> Result<Option<String>, JsError> {
        self.core
            .outline()
            .map(|outline| json(&outline))
            .transpose()
    }

    /// The open file's packages, `Package[]` as JSON.
    pub fn packages(&self) -> Result<String, JsError> {
        json(&self.core.packages())
    }

    /// `History` as JSON: whether Undo and Redo can be chosen.
    pub fn history(&self) -> Result<String, JsError> {
        json(&self.core.history())
    }
}
