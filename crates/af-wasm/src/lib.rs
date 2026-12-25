//! The web application's core: [`af_api::Core`] for the browser.
//!
//! Each method answers with the contract's JSON (`crates/af-api/bindings/api.ts`
//! declares its shapes), which the interface parses. The page reads files and
//! fonts and hands in bytes; nothing here touches the network or storage.
//! The page keeps the recovery copies the core makes, in IndexedDB.

mod agents;
mod editing;
mod modules;
mod opening;
mod patterns;
mod registers;
mod reviewing;
mod saving;
mod showing;
mod texts;

use af_api::Core;
use af_api::agents::AgentSide;
use af_layout::{Coverage, FaceName, Fonts, Style};
pub use saving::ExportDrawn;
use serde::Serialize;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    /// What the page is told an open's phases by (RS9): called with each
    /// phase's code (`OpenPhase`) as it starts.
    #[wasm_bindgen(typescript_type = "(phase: string) => void")]
    pub type PhaseListener;

    #[wasm_bindgen(method, catch, js_name = call)]
    fn tell(this: &PhaseListener, context: &JsValue, phase: &str) -> Result<(), JsValue>;
}

/// An open as the browser watches it: each phase told to the page. The
/// browser cancels an open by stopping the worker (RS8), so the core is
/// never told to.
struct Told<'a>(&'a PhaseListener);

impl af_api::OpenWatch for Told<'_> {
    fn phase(&mut self, phase: af_api::contract::OpenPhase) {
        // A listener that throws tells the page nothing; the open goes on.
        let _ = self.0.tell(&JsValue::UNDEFINED, phase.code());
    }

    fn cancelled(&mut self) -> bool {
        false
    }
}

/// The characters the two Japanese faces have, as the shaper finds them
/// ([`Coverage::of`]), as ranges' first and last code points in turn: the
/// web application's build makes it from the faces' files (#1124), and the
/// page hands it to [`WasmCore::new`] for a core started without them.
///
/// # Errors
///
/// When a face is not one the shaper reads: `font-unreadable:<face>`.
#[wasm_bindgen(js_name = japaneseCoverage)]
pub fn japanese_coverage(regular: Vec<u8>, semibold: Vec<u8>) -> Result<Vec<u32>, JsError> {
    Coverage::of(&[
        (FaceName::JapaneseRegular, regular),
        (FaceName::JapaneseSemiBold, semibold),
    ])
    .map(|coverage| coverage.to_flat())
    .map_err(|error| JsError::new(&format!("font-unreadable:{:?}", error.face)))
}

/// The core, as the page holds it.
#[wasm_bindgen]
pub struct WasmCore {
    core: Core,
    /// The page's side of the web link (milestone 5, step 3): what the user
    /// let agents do, as the desktop's (`af_api::agents`).
    agents: AgentSide,
    /// The open case's name as the page shows it, which agents' answers
    /// give it (MF13): the page tells it with the review request.
    case: Option<String>,
    /// Agents (MCP) is on in the page: only then are agents' calls answered.
    agents_on: bool,
}

/// The contract's JSON. A failure is the core's, not the file's: the page
/// hears it as an error named `core-serialize`.
fn json<T: Serialize>(value: &T) -> Result<String, JsError> {
    serde_json::to_string(value).map_err(|_| JsError::new("core-serialize"))
}

#[wasm_bindgen]
impl WasmCore {
    /// A core with nothing open, laying text out with the five measured faces
    /// (whole TrueType files, or WOFF2 files of them) and naming the
    /// interface language. The two Japanese faces may both be empty: the
    /// page fetches them only once a text needs them (#1124, `addJapanese`),
    /// and `japanese_coverage` says the characters they have
    /// (`japaneseCoverage`), so a character they lack does not want them;
    /// empty, or not ranges in order, any character the Latin faces lack
    /// wants them.
    ///
    /// # Errors
    ///
    /// When a font is not a face the shaper reads: the error names the face.
    #[wasm_bindgen(constructor)]
    pub fn new(
        sans_regular: Vec<u8>,
        sans_semibold: Vec<u8>,
        japanese_regular: Vec<u8>,
        japanese_semibold: Vec<u8>,
        mono_regular: Vec<u8>,
        language: &str,
        japanese_coverage: Vec<u32>,
    ) -> Result<WasmCore, JsError> {
        let fonts = if japanese_regular.is_empty() && japanese_semibold.is_empty() {
            let coverage = Some(japanese_coverage)
                .filter(|flat| !flat.is_empty())
                .and_then(|flat| Coverage::from_flat(&flat));
            Fonts::japanese_later(sans_regular, sans_semibold, mono_regular, coverage)
        } else {
            Fonts::new(
                sans_regular,
                sans_semibold,
                japanese_regular,
                japanese_semibold,
                mono_regular,
            )
        }
        .map_err(|error| JsError::new(&format!("font-unreadable:{:?}", error.face)))?;
        let mut core = Core::new(fonts, Style::default(), language);
        // The page asks for the open proposals made again after each change
        // of the case, one a call (RS6).
        core.rebase_in_slices(true);
        // The browser saves by downloads (S7, RR7): agents are told so.
        core.saves_by_download(true);
        Ok(Self {
            core,
            agents: AgentSide::default(),
            case: None,
            agents_on: false,
        })
    }

    /// The case open changed: what agents were granted on it goes (DL6),
    /// with the review request and the selection (DL16). Its name stays
    /// until the page tells another (`tellAgents`): the page tells only a
    /// name that changed, and the same file opened again keeps its name.
    fn case_changed(&mut self) {
        self.agents.case_changed();
    }

    /// Adds the two Japanese faces, WOFF2 or TrueType files, which the page
    /// fetches only once a text needs them (#1124).
    ///
    /// # Errors
    ///
    /// When a face is not one the shaper reads: `font-unreadable:<face>`,
    /// as the constructor names it; the faces are then as they were.
    #[wasm_bindgen(js_name = addJapanese)]
    pub fn add_japanese(&mut self, regular: Vec<u8>, semibold: Vec<u8>) -> Result<(), JsError> {
        self.core
            .add_japanese(regular, semibold)
            .map_err(|error| JsError::new(&format!("font-unreadable:{:?}", error.face)))
    }

    /// Whether the face at `index` of `FaceName::ALL` has been handed in:
    /// the export module's faces are copied again once the Japanese ones are.
    #[wasm_bindgen(js_name = hasFace)]
    pub fn has_face(&self, index: usize) -> bool {
        af_layout::FaceName::ALL
            .get(index)
            .is_some_and(|face| self.core.has_face(*face))
    }

    #[wasm_bindgen(js_name = setLanguage)]
    pub fn set_language(&mut self, language: &str) {
        self.core.set_language(language);
    }

    /// Reads the open case in `language`, one of its two (#1690). Answers
    /// whether the diagram may have changed.
    #[wasm_bindgen(js_name = readIn)]
    pub fn read_in(&mut self, language: &str) -> bool {
        self.core.read_in(language)
    }

    /// View ▸ Draw shared elements once (#996): a shared leaf drawn once,
    /// or under each node that uses it. Answers whether the diagram changes.
    #[wasm_bindgen(js_name = setSharedLeaves)]
    pub fn set_shared_leaves(&mut self, once: bool) -> bool {
        self.core.set_shared_leaves(once)
    }

    /// The text sizes in CSS pixels, from DATUM's type tokens as the page
    /// resolved them.
    #[wasm_bindgen(js_name = setStyle)]
    pub fn set_style(
        &mut self,
        text_size: f32,
        text_line_height: f32,
        identifier_size: f32,
        identifier_line_height: f32,
    ) {
        self.core.set_style(Style {
            text_size,
            text_line_height,
            identifier_size,
            identifier_line_height,
        });
    }
}

/// One of the contract's words, such as a scope or a kind of doubt, read as
/// its type.
fn word<T: serde::de::DeserializeOwned>(word: &str) -> Result<T, JsError> {
    serde_json::from_value(serde_json::Value::String(word.to_owned()))
        .map_err(|error| JsError::new(&error.to_string()))
}
