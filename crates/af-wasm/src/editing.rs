//! The changes of an argument, and the choices asked before one.

use crate::{WasmCore, json};
use af_api::contract::ElementKind;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
impl WasmCore {
    /// `AddChoices` as JSON for the node `parent`, or for the empty canvas
    /// when `None`; `None` when nothing is open.
    #[wasm_bindgen(js_name = addChoices)]
    pub fn add_choices(&self, parent: Option<String>) -> Result<Option<String>, JsError> {
        self.core
            .add_choices(parent.as_deref())
            .map(|choices| json(&choices))
            .transpose()
    }

    /// Adds an element of `kind` (an `ElementKind`, such as `goal`) under the
    /// node `parent`, or at the top level when `None`, from the add menu of
    /// `revision`. `EditResult` as JSON.
    pub fn add(
        &mut self,
        parent: Option<String>,
        kind: &str,
        revision: u32,
    ) -> Result<String, JsError> {
        let kind: ElementKind = serde_json::from_value(serde_json::Value::String(kind.to_owned()))
            .map_err(|_| JsError::new("core-kind"))?;
        json(&self.core.add(parent.as_deref(), kind, revision))
    }

    /// `DefeatChoice` as JSON: Mark Defeated or Clear Defeat for the node
    /// `at`, or, with `from` and `to`, the line between those nodes of the
    /// relationship `at` (W87, W88); `None` when nothing is open.
    #[wasm_bindgen(js_name = defeatChoice)]
    pub fn defeat_choice(
        &self,
        at: &str,
        from: Option<String>,
        to: Option<String>,
    ) -> Result<Option<String>, JsError> {
        self.core
            .defeat_choice(at, from.as_deref().zip(to.as_deref()))
            .map(|choice| json(&choice))
            .transpose()
    }

    /// Marks the node `at`, or, with `from` and `to`, the line between
    /// those nodes of the relationship `at`, defeated, or clears its defeat
    /// (W87, W88), as asked at `revision`. `EditResult` as JSON.
    #[wasm_bindgen(js_name = setDefeated)]
    pub fn set_defeated(
        &mut self,
        at: &str,
        from: Option<String>,
        to: Option<String>,
        defeated: bool,
        revision: u32,
    ) -> Result<String, JsError> {
        json(
            &self
                .core
                .set_defeated(at, from.as_deref().zip(to.as_deref()), defeated, revision),
        )
    }

    /// Sets the declaration of the relationship `relationship` back to
    /// `asserted` (W89), as asked at `revision`. `EditResult` as JSON.
    #[wasm_bindgen(js_name = clearDeclaration)]
    pub fn clear_declaration(
        &mut self,
        relationship: &str,
        revision: u32,
    ) -> Result<String, JsError> {
        json(&self.core.clear_declaration(relationship, revision))
    }

    /// `AddChoices` as JSON: which challengers may challenge the node `at`,
    /// or, with `from` and `to`, the line between those nodes of the
    /// relationship `at`; `None` when nothing is open.
    #[wasm_bindgen(js_name = challengeChoices)]
    pub fn challenge_choices(
        &self,
        at: &str,
        from: Option<String>,
        to: Option<String>,
    ) -> Result<Option<String>, JsError> {
        self.core
            .challenge_choices(at, from.as_deref().zip(to.as_deref()))
            .map(|choices| json(&choices))
            .transpose()
    }

    /// Challenges the node `at`, or, with `from` and `to`, the line between
    /// those nodes of the relationship `at`, with a new element of `kind`
    /// (`goal` or `solution`), from the menu of `revision`. `EditResult` as
    /// JSON.
    pub fn challenge(
        &mut self,
        at: &str,
        from: Option<String>,
        to: Option<String>,
        kind: &str,
        revision: u32,
    ) -> Result<String, JsError> {
        let kind: ElementKind = serde_json::from_value(serde_json::Value::String(kind.to_owned()))
            .map_err(|_| JsError::new("core-kind"))?;
        let line = from.as_deref().zip(to.as_deref());
        json(&self.core.challenge(at, line, kind, revision))
    }

    /// `Removal` as JSON for the node `id`: what removing it would delete;
    /// `None` when nothing is open.
    pub fn removal(&self, id: &str) -> Result<Option<String>, JsError> {
        self.core
            .removal(id)
            .map(|removal| json(&removal))
            .transpose()
    }

    /// Removes the node `id` and what goes with it, as the removal of
    /// `revision` said. `EditResult` as JSON.
    pub fn remove(&mut self, id: &str, revision: u32) -> Result<String, JsError> {
        json(&self.core.remove(id, revision))
    }

    /// Names the goal `claim` as an ACP of the line from `from` to `to` of
    /// `relationship`, as the menu of `revision` offered. `EditResult` as
    /// JSON.
    #[wasm_bindgen(js_name = linkAcp)]
    pub fn link_acp(
        &mut self,
        relationship: &str,
        from: &str,
        to: &str,
        claim: &str,
        revision: u32,
    ) -> Result<String, JsError> {
        json(&self.core.link_acp(relationship, from, to, claim, revision))
    }

    /// `AcpRemoval` as JSON for the ACP `relationship` carries for the Claim
    /// `claim`: what removing it would delete; `None` when nothing is open.
    #[wasm_bindgen(js_name = acpRemoval)]
    pub fn acp_removal(&self, relationship: &str, claim: &str) -> Result<Option<String>, JsError> {
        self.core
            .acp_removal(relationship, claim)
            .map(|removal| json(&removal))
            .transpose()
    }

    /// Removes the ACP `relationship` carries for the Claim `claim`, with its
    /// confidence argument when `with_argument`, as the removal of `revision`
    /// said. `EditResult` as JSON.
    #[wasm_bindgen(js_name = removeAcp)]
    pub fn remove_acp(
        &mut self,
        relationship: &str,
        claim: &str,
        with_argument: bool,
        revision: u32,
    ) -> Result<String, JsError> {
        json(
            &self
                .core
                .remove_acp(relationship, claim, with_argument, revision),
        )
    }

    /// `LineRemoval` as JSON for the line from `from` to `to` of
    /// `relationship`: what removing it would take, or why not; `None` when
    /// nothing is open.
    #[wasm_bindgen(js_name = lineRemoval)]
    pub fn line_removal(
        &self,
        relationship: &str,
        from: &str,
        to: &str,
    ) -> Result<Option<String>, JsError> {
        self.core
            .line_removal(relationship, from, to)
            .map(|removal| json(&removal))
            .transpose()
    }

    /// Removes the line from `from` to `to` of `relationship`, as the
    /// removal of `revision` said. `EditResult` as JSON.
    #[wasm_bindgen(js_name = removeLine)]
    pub fn remove_line(
        &mut self,
        relationship: &str,
        from: &str,
        to: &str,
        revision: u32,
    ) -> Result<String, JsError> {
        json(&self.core.remove_line(relationship, from, to, revision))
    }

    /// Renumbers the nodes `elements`, which share one identifier, the first
    /// keeping it, as their problem at `revision` offered. `EditResult` as
    /// JSON.
    pub fn renumber(&mut self, elements: Vec<String>, revision: u32) -> Result<String, JsError> {
        json(&self.core.renumber(&elements, revision))
    }

    /// Makes the Strategy `id` the reasoning of the one relationship above
    /// it, as its problem at `revision` offered. `EditResult` as JSON.
    #[wasm_bindgen(js_name = foldStrategy)]
    pub fn fold_strategy(&mut self, id: &str, revision: u32) -> Result<String, JsError> {
        json(&self.core.fold_strategy(id, revision))
    }

    /// Adds a choice below the Goal `id` over its support lines (W83), as
    /// asked at `revision`. `EditResult` as JSON.
    #[wasm_bindgen(js_name = addChoice)]
    pub fn add_choice(&mut self, id: &str, revision: u32) -> Result<String, JsError> {
        json(&self.core.add_choice(id, revision))
    }

    /// Removes the choice `id` (W85), as asked at `revision`. `EditResult`
    /// as JSON.
    #[wasm_bindgen(js_name = removeChoice)]
    pub fn remove_choice(&mut self, id: &str, revision: u32) -> Result<String, JsError> {
        json(&self.core.remove_choice(id, revision))
    }

    /// `MoveTargets` as JSON for the node `id`: where it may be moved;
    /// `None` when nothing is open.
    #[wasm_bindgen(js_name = moveTargets)]
    pub fn move_targets(&self, id: &str) -> Result<Option<String>, JsError> {
        self.core
            .move_targets(id)
            .map(|targets| json(&targets))
            .transpose()
    }

    /// Moves the node `id`, with what is under it, under the node `to`, or
    /// to the top level when `to` is `None`, as the targets of `revision`
    /// said. `EditResult` as JSON.
    #[wasm_bindgen(js_name = moveNode)]
    pub fn move_node(
        &mut self,
        id: &str,
        to: Option<String>,
        revision: u32,
    ) -> Result<String, JsError> {
        json(&self.core.move_node(id, to.as_deref(), revision))
    }

    /// `ModuleTargets` as JSON for the node `id`: which modules it may be
    /// moved into (W105, #1359); `None` when nothing is open.
    #[wasm_bindgen(js_name = moduleTargets)]
    pub fn module_targets(&self, id: &str) -> Result<Option<String>, JsError> {
        self.core
            .module_targets(id)
            .map(|targets| json(&targets))
            .transpose()
    }

    /// Moves the node `id`, with what is under it only through it, into
    /// the module `module` (W105, #1359), as the targets of `revision`
    /// said. `EditResult` as JSON.
    #[wasm_bindgen(js_name = moveToModule)]
    pub fn move_to_module(
        &mut self,
        id: &str,
        module: &str,
        revision: u32,
    ) -> Result<String, JsError> {
        json(&self.core.move_to_module(id, module, revision))
    }

    /// `ConnectTargets` as JSON for the node `id`: where it may be given
    /// another parent; `None` when nothing is open.
    #[wasm_bindgen(js_name = connectTargets)]
    pub fn connect_targets(&self, id: &str) -> Result<Option<String>, JsError> {
        self.core
            .connect_targets(id)
            .map(|targets| json(&targets))
            .transpose()
    }

    /// Gives the node `id` another parent, or its first, the node `to`, as
    /// the targets of `revision` said: as context when `as_context` is
    /// true, by support when false, where the node takes either line.
    /// `EditResult` as JSON.
    #[wasm_bindgen(js_name = connectNode)]
    pub fn connect_node(
        &mut self,
        id: &str,
        to: &str,
        as_context: Option<bool>,
        revision: u32,
    ) -> Result<String, JsError> {
        json(&self.core.connect_node(id, to, as_context, revision))
    }

    /// `ConnectTargets` as JSON for the parent `parent`: what may be
    /// connected under it (W96); `None` when nothing is open.
    #[wasm_bindgen(js_name = connectChildren)]
    pub fn connect_children(&self, parent: &str) -> Result<Option<String>, JsError> {
        self.core
            .connect_children(parent)
            .map(|targets| json(&targets))
            .transpose()
    }

    /// Connects the node `child` under the node `parent`, from the parent
    /// (W96), as the answer of `revision` said; `as_context` as
    /// `connectNode`'s. `EditResult` as JSON.
    #[wasm_bindgen(js_name = connectChild)]
    pub fn connect_child(
        &mut self,
        parent: &str,
        child: &str,
        as_context: Option<bool>,
        revision: u32,
    ) -> Result<String, JsError> {
        json(&self.core.connect_child(parent, child, as_context, revision))
    }

    /// `MultiplicityChoices` as JSON for the line from `from` to `to` of
    /// `relationship` (W55); `None` when nothing is open.
    #[wasm_bindgen(js_name = multiplicityChoices)]
    pub fn multiplicity_choices(
        &self,
        relationship: &str,
        from: &str,
        to: &str,
    ) -> Result<Option<String>, JsError> {
        self.core
            .multiplicity_choices(relationship, from, to)
            .map(|choices| json(&choices))
            .transpose()
    }

    /// Sets the ball of the line from `from` to `to` of `relationship` to
    /// `kind`, `many` or `optional`, or removes it when `kind` is null
    /// (W55), as asked at `revision`. `EditResult` as JSON.
    #[wasm_bindgen(js_name = setMultiplicity)]
    pub fn set_multiplicity(
        &mut self,
        relationship: &str,
        from: &str,
        to: &str,
        kind: Option<String>,
        revision: u32,
    ) -> Result<String, JsError> {
        let kind = match kind.as_deref() {
            None => None,
            Some("many") => Some(af_api::contract::MultiplicityKind::Many),
            Some("optional") => Some(af_api::contract::MultiplicityKind::Optional),
            Some(other) => return Err(JsError::new(&format!("no such ball: {other}"))),
        };
        json(
            &self
                .core
                .set_multiplicity(relationship, from, to, kind, revision),
        )
    }

    /// `AcpChoices` as JSON for the line from `from` to `to` of
    /// `relationship`; `None` when nothing is open.
    #[wasm_bindgen(js_name = acpChoices)]
    pub fn acp_choices(
        &self,
        relationship: &str,
        from: &str,
        to: &str,
    ) -> Result<Option<String>, JsError> {
        self.core
            .acp_choices(relationship, from, to)
            .map(|choices| json(&choices))
            .transpose()
    }

    /// Why the node `id` cannot take an ACP: a code, or `None` when nothing
    /// is open.
    #[wasm_bindgen(js_name = acpNodeRefusal)]
    pub fn acp_node_refusal(&self, id: &str) -> Option<String> {
        self.core.acp_node_refusal(id)
    }

    /// Adds an ACP of `kind` (`description` or `argument`) to the line from
    /// `from` to `to` of `relationship`, from the menu of `revision`; a
    /// confidence argument's package is named `package_name`. `EditResult`
    /// as JSON.
    #[wasm_bindgen(js_name = addAcp)]
    pub fn add_acp(
        &mut self,
        relationship: &str,
        from: &str,
        to: &str,
        kind: &str,
        package_name: &str,
        revision: u32,
    ) -> Result<String, JsError> {
        let kind: af_api::contract::AcpKind =
            serde_json::from_value(serde_json::Value::String(kind.to_owned()))
                .map_err(|_| JsError::new("core-kind"))?;
        json(
            &self
                .core
                .add_acp(relationship, from, to, kind, package_name, revision),
        )
    }

    /// Moves the challenge the node `id` makes onto the line from `from` to
    /// `to` of `relationship`, as the targets of `revision` said.
    /// `EditResult` as JSON.
    #[wasm_bindgen(js_name = moveToLine)]
    pub fn move_to_line(
        &mut self,
        id: &str,
        relationship: &str,
        from: &str,
        to: &str,
        revision: u32,
    ) -> Result<String, JsError> {
        json(&self.core.move_to_line(id, relationship, from, to, revision))
    }

    /// Marks the Goal `id` undeveloped, or clears the mark, as asked at
    /// `revision`. `EditResult` as JSON.
    #[wasm_bindgen(js_name = setUndeveloped)]
    pub fn set_undeveloped(
        &mut self,
        id: &str,
        undeveloped: bool,
        revision: u32,
    ) -> Result<String, JsError> {
        json(&self.core.set_undeveloped(id, undeveloped, revision))
    }

    /// Marks the node `id` uninstantiated, or clears the mark (W54), as
    /// asked at `revision`. `EditResult` as JSON.
    #[wasm_bindgen(js_name = setUninstantiated)]
    pub fn set_uninstantiated(
        &mut self,
        id: &str,
        uninstantiated: bool,
        revision: u32,
    ) -> Result<String, JsError> {
        json(&self.core.set_uninstantiated(id, uninstantiated, revision))
    }

    /// Makes the node `id` public, or clears the mark, in `module` or its
    /// own module (W67, W107), as asked at `revision`. `EditResult` as JSON.
    #[wasm_bindgen(js_name = setPublic)]
    pub fn set_public(
        &mut self,
        id: &str,
        public: bool,
        module: Option<String>,
        revision: u32,
    ) -> Result<String, JsError> {
        json(
            &self
                .core
                .set_public(id, public, module.as_deref(), revision),
        )
    }

    /// Marks the Goal `id` to be supported by contract, or clears the mark
    /// (W70), as asked at `revision`. `EditResult` as JSON.
    #[wasm_bindgen(js_name = setSupportedByContract)]
    pub fn set_supported_by_contract(
        &mut self,
        id: &str,
        supported_by_contract: bool,
        revision: u32,
    ) -> Result<String, JsError> {
        json(
            &self
                .core
                .set_supported_by_contract(id, supported_by_contract, revision),
        )
    }

    /// Joins the node `id` by context in place of the support line that
    /// `relationship` draws, as the problem list of `revision` offered.
    /// `EditResult` as JSON.
    #[wasm_bindgen(js_name = repairJoin)]
    pub fn repair_join(
        &mut self,
        id: &str,
        relationship: &str,
        revision: u32,
    ) -> Result<String, JsError> {
        json(&self.core.repair_join(id, relationship, revision))
    }

    /// Takes back the last command, where the case is at `revision`, if one
    /// is given. `EditResult` as JSON.
    pub fn undo(&mut self, revision: Option<u32>) -> Result<String, JsError> {
        json(&self.core.undo_asked(revision))
    }

    /// Makes again the last command undo took back. `EditResult` as JSON.
    pub fn redo(&mut self) -> Result<String, JsError> {
        json(&self.core.redo())
    }
}
