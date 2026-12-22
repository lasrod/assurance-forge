//! Cases opened, made and closed, the files they cite, and what a crash left.

use crate::PhaseListener;
use crate::{Told, WasmCore, json};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
impl WasmCore {
    /// `OpenResult` as JSON.
    pub fn open(&mut self, bytes: &[u8]) -> Result<String, JsError> {
        self.case_changed();
        json(&self.core.open(bytes))
    }

    /// `OpenResult` as JSON, the open in its phases (RS9): `on_phase` is
    /// called with each phase's code as it starts, and the diagram is laid
    /// out as the last, so `diagram` then gives it at once.
    #[wasm_bindgen(js_name = openWatched)]
    pub fn open_watched(
        &mut self,
        bytes: &[u8],
        on_phase: &PhaseListener,
    ) -> Result<String, JsError> {
        self.case_changed();
        json(&self.core.open_watched(bytes, &mut Told(on_phase)))
    }

    /// A new case (W51), named in the interface's words: `OpenResult` as
    /// JSON.
    #[wasm_bindgen(js_name = newCase)]
    pub fn new_case(&mut self, case_name: &str, package_name: &str) -> Result<String, JsError> {
        self.case_changed();
        json(&self.core.new_case(case_name, package_name))
    }

    /// A new pattern (W64), named in the interface's words, with the
    /// identifier and version the user gave: `OpenResult` as JSON.
    #[wasm_bindgen(js_name = newPattern)]
    pub fn new_pattern(
        &mut self,
        pattern_name: &str,
        package_name: &str,
        identifier: &str,
        version: &str,
    ) -> Result<String, JsError> {
        self.case_changed();
        json(
            &self
                .core
                .new_pattern(pattern_name, package_name, identifier, version),
        )
    }

    /// The files the open case cites by `href` (modular-files plan SF2), as
    /// JSON: an array of `LinkedFile`. The browser knows no folder, so none
    /// has a path: the user picks each.
    #[wasm_bindgen(js_name = linkedFiles)]
    pub fn linked_files(&self) -> Result<String, JsError> {
        json(&self.core.linked_files())
    }

    /// Records that the page has no bytes for the file the open case cites
    /// as `document`, by `code` (AF-LINKED-003: too large or unreadable).
    #[wasm_bindgen(js_name = linkFailed)]
    pub fn link_failed(&mut self, document: &str, code: &str) -> bool {
        self.core.link_failed(document, code)
    }

    /// The bytes of a file the user picked or dropped as the one the open
    /// case cites as `document` (SF2). `LinkResult` as JSON.
    #[wasm_bindgen(js_name = linkFile)]
    pub fn link_file(&mut self, document: &str, bytes: &[u8]) -> Result<String, JsError> {
        json(&self.core.link_file(document, bytes))
    }

    /// `ImportQuestions` as JSON: what File ▸ Import GSN Metamodel File…
    /// shows first of the file open read-only (GF-2).
    #[wasm_bindgen(js_name = importQuestions)]
    pub fn import_questions(&self) -> Result<String, JsError> {
        json(&self.core.import_questions())
    }

    /// `ImportResult` as JSON: the file open read-only imported as a SACM
    /// 2.3 case (GF-2), as XMI for the page to download and open; the file
    /// open is not changed.
    #[wasm_bindgen(js_name = importGsnMetamodel)]
    pub fn import_gsn_metamodel(&self) -> Result<String, JsError> {
        json(&self.core.import_gsn_metamodel())
    }

    /// `RecoveryCopy` as JSON: the bytes to keep for the file `name` while
    /// the document has changes that are not saved, written at `written_at`
    /// (milliseconds since 1970), or that none is needed.
    #[wasm_bindgen(js_name = recoveryCopy)]
    pub fn recovery_copy(&self, name: &str, written_at: f64) -> Result<String, JsError> {
        json(&self.core.recovery_copy(name, written_at))
    }

    /// `FoundRecovery` as JSON: what the recovery copy `copy`, found for the
    /// file just opened, is.
    #[wasm_bindgen(js_name = readRecovery)]
    pub fn read_recovery(&self, copy: &[u8]) -> Result<String, JsError> {
        json(&self.core.read_recovery(copy))
    }

    /// Replaces the document by the one the recovery copy `copy` kept, as
    /// one command undo takes back. `EditResult` as JSON.
    pub fn restore(&mut self, copy: &[u8]) -> Result<String, JsError> {
        json(&self.core.restore(copy))
    }

    /// Closes what is open.
    pub fn close(&mut self) {
        self.case_changed();
        self.core.close();
    }
}
