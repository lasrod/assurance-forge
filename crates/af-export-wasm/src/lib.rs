//! The browser's export module (DX3 of `docs/roadmap/diagram-export.md`):
//! [`af_export::pack`] for the page, built apart from af-wasm. The faces'
//! subsets, WOFF2's Brotli and the `.zip` are most of an export's code and
//! nothing else needs them, so the page loads this module only the first
//! time someone exports, and the application starts without it.
//!
//! af-wasm draws the export, its faces not yet embedded, as JSON; this packs
//! it with the faces af-wasm was handed. Nothing here touches the network
//! or storage.

use af_layout::FaceName;
use wasm_bindgen::prelude::*;

/// A file packed for the page to download, as bytes: `refused` is the code
/// of why there is none.
#[wasm_bindgen(getter_with_clone)]
pub struct Packed {
    pub refused: Option<String>,
    pub name: String,
    pub bytes: Vec<u8>,
}

/// The faces an export is drawn with, as the page holds them in the module.
#[wasm_bindgen]
pub struct Packer {
    /// In the order of [`FaceName::ALL`].
    fonts: [Vec<u8>; 5],
}

#[wasm_bindgen]
impl Packer {
    /// A packer of the five measured faces, whole TrueType files, as af-wasm
    /// was handed them.
    #[wasm_bindgen(constructor)]
    pub fn new(
        sans_regular: Vec<u8>,
        sans_semibold: Vec<u8>,
        japanese_regular: Vec<u8>,
        japanese_semibold: Vec<u8>,
        mono_regular: Vec<u8>,
    ) -> Packer {
        Packer {
            fonts: [
                sans_regular,
                sans_semibold,
                japanese_regular,
                japanese_semibold,
                mono_regular,
            ],
        }
    }

    /// The file `unpacked` (af-wasm's `exportSvg`, `af_export::Export` as
    /// JSON) makes, its faces subset and embedded, or why there is none.
    ///
    /// # Errors
    ///
    /// When `unpacked` is not an export af-wasm drew: `export-unpacked`.
    pub fn pack(&self, unpacked: &str) -> Result<Packed, JsError> {
        let export: af_export::Export =
            serde_json::from_str(unpacked).map_err(|_| JsError::new("export-unpacked"))?;
        let font = |face: FaceName| {
            FaceName::ALL
                .iter()
                .position(|each| *each == face)
                .map_or(&[][..], |index| &self.fonts[index][..])
        };
        Ok(match af_export::pack(&export, font) {
            Ok(bytes) => Packed {
                refused: None,
                name: export.name().to_owned(),
                bytes,
            },
            Err(refusal) => Packed {
                refused: Some(refusal.code().to_owned()),
                name: String::new(),
                bytes: Vec::new(),
            },
        })
    }
}
