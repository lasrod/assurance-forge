//! The case and its review written, and what is exported.

use crate::{WasmCore, json};
use wasm_bindgen::prelude::*;

/// An export drawn, its faces not yet embedded: `af_export::Export` as
/// JSON, which the page's export module (af-export-wasm), loaded on the
/// first export, packs (DX3). `refused` is the code of why there is none.
#[wasm_bindgen(getter_with_clone)]
pub struct ExportDrawn {
    pub refused: Option<String>,
    pub unpacked: String,
}

#[wasm_bindgen]
impl WasmCore {
    /// `WriteResult` as JSON: the open document as SACM 2.3 XMI, checked to
    /// read back as the document. Nothing is marked saved.
    pub fn write(&mut self) -> Result<String, JsError> {
        json(&self.core.write())
    }

    /// The page has saved (downloaded) what `write` gave at `revision`, at
    /// `at` (milliseconds since 1970, by the page's clock). `false` when the
    /// document has changed since.
    #[wasm_bindgen(js_name = markSaved)]
    pub fn mark_saved(&mut self, revision: u32, at: f64) -> bool {
        self.core.mark_saved(revision, at)
    }

    /// File ▸ Export ▸ Diagram as SVG…: the file `request` (an `SvgExport`
    /// as JSON) asks for, its faces not yet embedded, or why there is none.
    /// The export module packs it, and the page downloads that.
    ///
    /// # Errors
    ///
    /// When `request` is not an `SvgExport`: `core-request`.
    #[wasm_bindgen(js_name = exportSvg)]
    pub fn export_svg(&mut self, request: &str) -> Result<ExportDrawn, JsError> {
        let request: af_api::contract::SvgExport =
            serde_json::from_str(request).map_err(|_| JsError::new("core-request"))?;
        Ok(match self.core.export_svg(&request) {
            Ok(export) => ExportDrawn {
                refused: None,
                unpacked: json(&export)?,
            },
            Err(code) => ExportDrawn {
                refused: Some(code.to_owned()),
                unpacked: String::new(),
            },
        })
    }

    /// File ▸ Export ▸ Interactive Diagram… (X3): the page `request` (a
    /// `PageExport` as JSON) asks for, its faces not yet embedded, or why
    /// there is none. The export module packs it, as an SVG.
    ///
    /// # Errors
    ///
    /// When `request` is not a `PageExport`: `core-request`.
    #[wasm_bindgen(js_name = exportPage)]
    pub fn export_page(&mut self, request: &str) -> Result<ExportDrawn, JsError> {
        let request: af_api::contract::PageExport =
            serde_json::from_str(request).map_err(|_| JsError::new("core-request"))?;
        Ok(match self.core.export_page(&request) {
            Ok(export) => ExportDrawn {
                refused: None,
                unpacked: json(&export)?,
            },
            Err(code) => ExportDrawn {
                refused: Some(code.to_owned()),
                unpacked: String::new(),
            },
        })
    }

    /// The bytes of the face at `index` of `FaceName::ALL`, as handed in:
    /// what the export module subsets. Empty for no such face.
    #[wasm_bindgen(js_name = fontBytes)]
    pub fn font_bytes(&self, index: usize) -> Vec<u8> {
        af_layout::FaceName::ALL
            .get(index)
            .and_then(|face| self.core.font_bytes(*face))
            .map(<[u8]>::to_vec)
            .unwrap_or_default()
    }

    /// `ReviewWrite` as JSON: the review as a report, saved with the case
    /// file `file` at `saved_at` (RR1). Nothing is marked saved.
    #[wasm_bindgen(js_name = writeReview)]
    pub fn write_review(&mut self, file: &str, saved_at: f64) -> Result<String, JsError> {
        // Its proposals made again on the case first (RS6).
        self.core.settle_proposals();
        json(&self.core.write_review(file, saved_at))
    }

    /// The review's revision, if a case is open: what a report is written
    /// at is checked against it before its proposals are made again (RS6).
    #[wasm_bindgen(js_name = reviewRevision)]
    pub fn review_revision(&self) -> Option<u32> {
        self.core.review_revision()
    }

    /// `ReviewOpened` as JSON: the report `bytes` the browser kept from
    /// File ▸ Save (SG5) in place of the review, at `at`, brought back with
    /// changes not saved: no file may hold it.
    #[wasm_bindgen(js_name = openReviewUnsaved)]
    pub fn open_review_unsaved(&mut self, bytes: &[u8], at: f64) -> Result<String, JsError> {
        json(&self.core.open_review_unsaved(bytes, at))
    }

    /// The page has saved (downloaded) what `writeReview` gave at
    /// `review_revision`, at `at` (milliseconds since 1970, by the page's
    /// clock). `false` when the review has changed since.
    #[wasm_bindgen(js_name = markReviewSaved)]
    pub fn mark_review_saved(&mut self, review_revision: u32, at: f64) -> bool {
        self.core.mark_review_saved(review_revision, at)
    }

    /// `ReviewOpened` as JSON: the report `bytes` in place of the review
    /// (RR6), at `at`.
    #[wasm_bindgen(js_name = openReview)]
    pub fn open_review(&mut self, bytes: &[u8], at: f64) -> Result<String, JsError> {
        json(&self.core.open_review(bytes, at))
    }

    /// What the export dialog offers to split the diagram shown at,
    /// `ExportSplitOffer` as JSON, for the case's file `file`, or `None`
    /// when nothing is open (X2).
    #[wasm_bindgen(js_name = exportSplitOffer)]
    pub fn export_split_offer(&self, file: &str) -> Result<Option<String>, JsError> {
        self.core
            .export_split_offer(file)
            .map(|offer| json(&offer))
            .transpose()
    }
}
