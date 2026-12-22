//! The web application's core: [`af_api::Core`] for the browser.
//!
//! Each method answers with the contract's JSON (`crates/af-api/bindings/api.ts`
//! declares its shapes), which the interface parses. The page reads files and
//! fonts and hands in bytes; nothing here touches the network or storage.
//! The page keeps the recovery copies the core makes, in IndexedDB.

use af_api::Core;
use af_api::agents::{AgentEvent, AgentSide};
use af_api::contract::{AgentFiled, ElementKind, ReviewAsk};
use af_layout::{Coverage, FaceName, Fonts, Style};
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

/// An agent's call answered (WL9): the reply for af-mcp, and what the page
/// is to be told: that the agents changed, and what an agent filed.
#[derive(Serialize)]
struct Replied {
    reply: af_api::agents::Reply,
    changed: bool,
    filed: Vec<AgentFiled>,
}

/// An export drawn, its faces not yet embedded: `af_export::Export` as
/// JSON, which the page's export module (af-export-wasm), loaded on the
/// first export, packs (DX3). `refused` is the code of why there is none.
#[wasm_bindgen(getter_with_clone)]
pub struct ExportDrawn {
    pub refused: Option<String>,
    pub unpacked: String,
}

/// AF-MCP-011: a call or an answer that does not read.
fn af_agent_malformed() -> &'static str {
    af_api::agents::MALFORMED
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

    /// `OpenResult` as JSON.
    pub fn open(&mut self, bytes: &[u8]) -> Result<String, JsError> {
        self.case_changed();
        json(&self.core.open(bytes))
    }

    /// The case open changed: what agents were granted on it goes (DL6),
    /// with the review request and the selection (DL16). Its name stays
    /// until the page tells another (`tellAgents`): the page tells only a
    /// name that changed, and the same file opened again keeps its name.
    fn case_changed(&mut self) {
        self.agents.case_changed();
    }

    /// af-mcp's call `call` (`af_agent::link::Call` as JSON), over the web
    /// link, the page being the instance `instance` (MF13): answered as
    /// the desktop answers it (`af_api::agents`). `Replied` as JSON. A call
    /// that does not read is refused as af-link refuses one.
    #[wasm_bindgen(js_name = agentReply)]
    pub fn agent_reply(&mut self, instance: &str, call: &str) -> Result<String, JsError> {
        // Off, nothing is answered: the page ends the connection (DL5).
        if !self.agents_on {
            return Err(JsError::new("agents-off"));
        }
        let reply = match serde_json::from_str::<af_api::agents::Call>(call) {
            Ok(call) => self
                .agents
                .reply(&mut self.core, self.case.as_deref(), instance, call),
            Err(_) => af_api::agents::Reply::Refused {
                code: af_agent_malformed().to_owned(),
                arguments: Vec::new(),
            },
        };
        let mut replied = Replied {
            reply,
            changed: false,
            filed: Vec::new(),
        };
        for event in self.agents.take_events() {
            match event {
                AgentEvent::Changed => replied.changed = true,
                AgentEvent::Filed(filed) => replied.filed.push(filed),
                // The browser saves nothing for an agent (AF-MCP-035).
                AgentEvent::Saved(_) => {}
            }
        }
        json(&replied)
    }

    /// The agents as the page shows them (DL10), with the page's own `on`,
    /// `listening` and `failed`: `Agents` as JSON.
    #[wasm_bindgen(js_name = agentsState)]
    pub fn agents_state(
        &mut self,
        on: bool,
        listening: bool,
        failed: Option<String>,
    ) -> Result<String, JsError> {
        self.agents.take_events();
        json(&self.agents.agents(on, listening, failed))
    }

    /// Agents (MCP) set on or off, with the clients always allowed to file
    /// (a JSON list), as the page keeps them (DL5, DL7). Off, what was
    /// granted goes.
    #[wasm_bindgen(js_name = setAgents)]
    pub fn set_agents(&mut self, on: bool, always: &str) -> Result<(), JsError> {
        let always: Vec<String> =
            serde_json::from_str(always).map_err(|_| JsError::new("core-serialize"))?;
        self.agents.set_always(always);
        self.agents_on = on;
        if !on {
            self.agents.turned_off();
        }
        Ok(())
    }

    /// The user's answer to the question `id` (DL6, DL7): `once`,
    /// `whileOpen`, `always` or `notNow`, with `library` whether they
    /// included their pattern library (TP15, #900).
    ///
    /// # Errors
    ///
    /// The refusal's code: AF-MCP-011 for a question there is not.
    #[wasm_bindgen(js_name = answerAgent)]
    pub fn answer_agent(&mut self, id: &str, answer: &str, library: bool) -> Result<(), JsError> {
        let answer = serde_json::from_value(serde_json::Value::String(answer.to_owned()))
            .map_err(|_| JsError::new(af_agent_malformed()))?;
        self.agents
            .answer_ask(id, answer, library)
            .map_err(|refusal| JsError::new(&refusal.code))
    }

    /// When an agent may challenge (CR11 of the challenge round):
    /// `whenAsked`, `whileBuilding` or `never`, as the page keeps it per user
    /// beside the Agents (MCP) setting (DL14), held by the core.
    ///
    /// # Errors
    ///
    /// `core-serialize` for another word; nothing changes.
    #[wasm_bindgen(js_name = setAgentChallenges)]
    pub fn set_agent_challenges(&mut self, setting: &str) -> Result<(), JsError> {
        let setting = af_api::ChallengeSetting::from_word(setting)
            .ok_or_else(|| JsError::new("core-serialize"))?;
        self.core.set_agent_challenges(setting);
        Ok(())
    }

    /// How many findings an agent files on the case before the
    /// user is asked whether it may file more (ASVS V2.4.1, #1151), as the
    /// page keeps it beside the Agents (MCP) setting: kept within 1 to 500.
    /// A question waiting below a raised cap is answered by it; the page
    /// reads the agents again (`agentsState`).
    #[wasm_bindgen(js_name = setAgentFindingsCap)]
    pub fn set_agent_findings_cap(&mut self, cap: u32) {
        self.agents.set_findings_cap(cap);
    }

    /// The user stopped sharing their pattern library with `client` (TP15,
    /// #900): reading the case stays.
    #[wasm_bindgen(js_name = withdrawAgentLibrary)]
    pub fn withdraw_agent_library(&mut self, client: &str) {
        self.agents.withdraw_library(client);
    }

    /// The user withdrew **Always for this client** from `client` (#1280):
    /// it is asked at its next filing; the page reads the agents again
    /// (`agentsState`) and keeps their `always`.
    #[wasm_bindgen(js_name = withdrawAgentAlways)]
    pub fn withdraw_agent_always(&mut self, client: &str) {
        self.agents.withdraw_always(client);
    }

    /// The user's active review request (`ReviewAsk` as JSON, or none), the
    /// node selected and the case's name as the page shows it (DL16): what
    /// an agent's `review_request` reads, and its answers name.
    #[wasm_bindgen(js_name = tellAgents)]
    pub fn tell_agents(
        &mut self,
        asked: Option<String>,
        selected: Option<String>,
        case: Option<String>,
    ) -> Result<(), JsError> {
        let asked: Option<ReviewAsk> = asked
            .map(|asked| serde_json::from_str(&asked))
            .transpose()
            .map_err(|_| JsError::new("core-serialize"))?;
        self.agents.tell(asked.as_ref(), selected);
        self.case = case;
        Ok(())
    }

    /// The patterns of the library the page shows (`LibraryPattern`s as a
    /// JSON list), with their texts as it read them (TP15, #900): what an
    /// agent's `patterns` and `pattern` read over the web link. Each
    /// replaces what was told before.
    #[wasm_bindgen(js_name = tellAgentsPatterns)]
    pub fn tell_agents_patterns(&mut self, patterns: &str) -> Result<(), JsError> {
        let patterns: Vec<af_api::contract::LibraryPattern> =
            serde_json::from_str(patterns).map_err(|_| JsError::new("core-serialize"))?;
        self.core.set_pattern_library(patterns);
        Ok(())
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

    /// `Review` as JSON: the open case's findings with their states; `None`
    /// when nothing is open.
    pub fn review(&self) -> Result<Option<String>, JsError> {
        self.core.review().map(|review| json(&review)).transpose()
    }

    /// `Rebasing` as JSON: the next open proposal waiting made again on the
    /// case as it is, one a call (RS6); `None` when nothing is open.
    #[wasm_bindgen(js_name = rebaseNext)]
    pub fn rebase_next(&mut self) -> Result<Option<String>, JsError> {
        self.core
            .rebase_next()
            .map(|rebasing| json(&rebasing))
            .transpose()
    }

    /// Files a finding on `node`, citing `guidelines`; `at` is milliseconds
    /// since 1970. `ReviewResult` as JSON.
    #[wasm_bindgen(js_name = fileFinding)]
    pub fn file_finding(
        &mut self,
        node: &str,
        guidelines: Vec<String>,
        problem: &str,
        repair: Option<String>,
        reviewer: Option<String>,
        at: f64,
    ) -> Result<String, JsError> {
        json(&self.core.file_finding(
            node,
            &guidelines,
            problem,
            repair.as_deref(),
            reviewer.as_deref(),
            at,
        ))
    }

    /// Changes what the finding `id` says. `ReviewResult` as JSON.
    #[wasm_bindgen(js_name = editFinding)]
    pub fn edit_finding(
        &mut self,
        id: &str,
        guidelines: Vec<String>,
        problem: &str,
        repair: Option<String>,
        at: f64,
    ) -> Result<String, JsError> {
        json(
            &self
                .core
                .edit_finding(id, &guidelines, problem, repair.as_deref(), at),
        )
    }

    /// Resolves the finding `id`. `ReviewResult` as JSON.
    #[wasm_bindgen(js_name = resolveFinding)]
    pub fn resolve_finding(
        &mut self,
        id: &str,
        by: Option<String>,
        note: Option<String>,
        at: f64,
    ) -> Result<String, JsError> {
        json(
            &self
                .core
                .resolve_finding(id, by.as_deref(), note.as_deref(), at),
        )
    }

    /// Opens the finding `id` again. `ReviewResult` as JSON.
    #[wasm_bindgen(js_name = reopenFinding)]
    pub fn reopen_finding(&mut self, id: &str) -> Result<String, JsError> {
        json(&self.core.reopen_finding(id))
    }

    /// The finding `id` still applies to its node as it is. `ReviewResult`
    /// as JSON.
    #[wasm_bindgen(js_name = confirmFinding)]
    pub fn confirm_finding(&mut self, id: &str) -> Result<String, JsError> {
        json(&self.core.confirm_finding(id))
    }

    /// Removes the finding `id`. `ReviewResult` as JSON.
    #[wasm_bindgen(js_name = removeFinding)]
    pub fn remove_finding(&mut self, id: &str) -> Result<String, JsError> {
        json(&self.core.remove_finding(id))
    }

    /// The review packet of `node`, with the user's `intent` (PK1).
    /// `PacketResult` as JSON.
    pub fn packet(&self, node: &str, intent: Option<String>) -> Result<String, JsError> {
        json(&self.core.packet(node, intent.as_deref()))
    }

    /// Marks `pass` of `node` as having found nothing (PK7). `ReviewResult`
    /// as JSON.
    #[wasm_bindgen(js_name = markNothingFound)]
    pub fn mark_nothing_found(
        &mut self,
        node: &str,
        pass: Option<String>,
        by: Option<String>,
        at: f64,
    ) -> Result<String, JsError> {
        json(
            &self
                .core
                .mark_nothing_found(node, pass.as_deref(), by.as_deref(), at),
        )
    }

    /// Removes the mark of `pass` of `node` (PK7). `ReviewResult` as JSON.
    #[wasm_bindgen(js_name = removeMark)]
    pub fn remove_mark(&mut self, node: &str, pass: Option<String>) -> Result<String, JsError> {
        json(&self.core.remove_mark(node, pass.as_deref()))
    }

    /// Asks the user's own agent to review `nodes` (DL16): a review
    /// request of `scope`, `element`, `branch` or `case`. `ReviewResult`
    /// as JSON.
    #[wasm_bindgen(js_name = askReview)]
    pub fn ask_review(
        &mut self,
        scope: &str,
        nodes: Vec<String>,
        by: Option<String>,
        at: f64,
    ) -> Result<String, JsError> {
        let scope = serde_json::from_value(serde_json::Value::String(scope.to_owned()))
            .map_err(|error| JsError::new(&error.to_string()))?;
        json(&self.core.ask_review(scope, nodes, by.as_deref(), at))
    }

    /// Asks the user's own agent to challenge `nodes` (CR3 of the challenge
    /// round), as `askReview` asks for a review. `ReviewResult` as JSON.
    #[wasm_bindgen(js_name = askChallenge)]
    pub fn ask_challenge(
        &mut self,
        scope: &str,
        nodes: Vec<String>,
        by: Option<String>,
        at: f64,
    ) -> Result<String, JsError> {
        let scope = word(scope)?;
        json(&self.core.ask_challenge(scope, nodes, by.as_deref(), at))
    }

    /// Files a challenge on `node`: a finding with its kind of doubt,
    /// `rebutting`, `undercutting` or `undermining` (CR4). `ReviewResult`
    /// as JSON.
    #[wasm_bindgen(js_name = fileChallenge)]
    #[allow(clippy::too_many_arguments)]
    pub fn file_challenge(
        &mut self,
        node: &str,
        guidelines: Vec<String>,
        problem: &str,
        repair: Option<String>,
        doubt: &str,
        reviewer: Option<String>,
        at: f64,
    ) -> Result<String, JsError> {
        let doubt = word(doubt)?;
        json(&self.core.file_challenge(
            node,
            &guidelines,
            problem,
            repair.as_deref(),
            doubt,
            reviewer.as_deref(),
            at,
        ))
    }

    /// Resolves the challenge `id` as `fixed` or `refuted` (CR7).
    /// `ReviewResult` as JSON.
    #[wasm_bindgen(js_name = resolveChallenge)]
    pub fn resolve_challenge(
        &mut self,
        id: &str,
        ending: &str,
        by: Option<String>,
        note: Option<String>,
        at: f64,
    ) -> Result<String, JsError> {
        let ending = word(ending)?;
        json(
            &self
                .core
                .resolve_challenge(id, ending, by.as_deref(), note.as_deref(), at),
        )
    }

    /// Records the challenge `id` in the case as a counter goal, one undo
    /// step (CR7), from the case of `revision`. `RecordResult` as JSON.
    #[wasm_bindgen(js_name = recordChallenge)]
    pub fn record_challenge(
        &mut self,
        id: &str,
        by: Option<String>,
        note: Option<String>,
        at: f64,
        revision: u32,
    ) -> Result<String, JsError> {
        json(
            &self
                .core
                .record_challenge(id, by.as_deref(), note.as_deref(), at, revision),
        )
    }

    /// Refutes the challenge `id` with `note` and records it in the case,
    /// one undo step (CR8): its counter goal, a counter goal stating the
    /// note that challenges its line, and that line marked defeated, from
    /// the case of `revision`. `RecordResult` as JSON.
    #[wasm_bindgen(js_name = recordRefutation)]
    pub fn record_refutation(
        &mut self,
        id: &str,
        by: Option<String>,
        note: Option<String>,
        at: f64,
        revision: u32,
    ) -> Result<String, JsError> {
        json(
            &self
                .core
                .record_refutation(id, by.as_deref(), note.as_deref(), at, revision),
        )
    }

    /// Withdraws the active review request `id` (DL16). `ReviewResult` as
    /// JSON.
    #[wasm_bindgen(js_name = withdrawReviewRequest)]
    pub fn withdraw_review_request(&mut self, id: &str, at: f64) -> Result<String, JsError> {
        json(&self.core.withdraw_review_request(id, at))
    }

    /// Dismisses the active review request `id`, every node checked
    /// (DL16). `ReviewResult` as JSON.
    #[wasm_bindgen(js_name = dismissReviewRequest)]
    pub fn dismiss_review_request(&mut self, id: &str, at: f64) -> Result<String, JsError> {
        json(&self.core.dismiss_review_request(id, at))
    }

    /// Starts a proposal and shows it (PP3). `EditResult` as JSON.
    #[wasm_bindgen(js_name = startProposal)]
    pub fn start_proposal(
        &mut self,
        answers: Option<String>,
        by: Option<String>,
        at: f64,
    ) -> Result<String, JsError> {
        json(
            &self
                .core
                .start_proposal(answers.as_deref(), by.as_deref(), at),
        )
    }

    /// Opens the proposal `id` and shows it. `EditResult` as JSON.
    #[wasm_bindgen(js_name = openProposal)]
    pub fn open_proposal(&mut self, id: &str) -> Result<String, JsError> {
        json(&self.core.open_proposal(id))
    }

    /// Closes the proposal open and shows the case. `EditResult` as JSON.
    #[wasm_bindgen(js_name = closeProposal)]
    pub fn close_proposal(&mut self, at: f64) -> Result<String, JsError> {
        json(&self.core.close_proposal(at))
    }

    /// Accepts the proposal `id` as one undo step (PP5). `EditResult` as
    /// JSON.
    #[wasm_bindgen(js_name = acceptProposal)]
    pub fn accept_proposal(
        &mut self,
        id: &str,
        resolve: Option<String>,
        by: Option<String>,
        at: f64,
    ) -> Result<String, JsError> {
        json(
            &self
                .core
                .accept_proposal(id, resolve.as_deref(), by.as_deref(), at),
        )
    }

    /// Accepts the chain `ids` as one undo step (AU4), each finding answered
    /// resolved with its note in `resolve` (a JSON array of strings or
    /// nulls, in the same order). `EditResult` as JSON.
    #[wasm_bindgen(js_name = acceptChain)]
    pub fn accept_chain(
        &mut self,
        ids: Vec<String>,
        resolve: &str,
        by: Option<String>,
        at: f64,
    ) -> Result<String, JsError> {
        let resolve: Vec<Option<String>> = serde_json::from_str(resolve)?;
        json(&self.core.accept_chain(&ids, &resolve, by.as_deref(), at))
    }

    /// Accepts a new pattern proposed (TP18 b; T8): `ReviewResult` as JSON.
    #[wasm_bindgen(js_name = acceptPatternProposal)]
    pub fn accept_pattern_proposal(
        &mut self,
        id: &str,
        resolve: Option<String>,
        by: Option<String>,
        at: f64,
    ) -> Result<String, JsError> {
        json(
            &self
                .core
                .accept_pattern_proposal(id, resolve.as_deref(), by.as_deref(), at),
        )
    }

    /// Opens the new pattern an accepted proposal holds, in place of the
    /// case (TP18 b; T8): `OpenResult` as JSON.
    #[wasm_bindgen(js_name = openProposedPattern)]
    pub fn open_proposed_pattern(&mut self, id: &str) -> Result<String, JsError> {
        // Refused with the case left open, which has not changed.
        if self.core.accepted_pattern(id).is_some() {
            self.case_changed();
        }
        json(&self.core.open_proposed_pattern(id))
    }

    /// Rejects the proposal `id`. `ReviewResult` as JSON.
    #[wasm_bindgen(js_name = rejectProposal)]
    pub fn reject_proposal(
        &mut self,
        id: &str,
        by: Option<String>,
        note: Option<String>,
        at: f64,
    ) -> Result<String, JsError> {
        json(
            &self
                .core
                .reject_proposal(id, by.as_deref(), note.as_deref(), at),
        )
    }

    /// Sets why the proposal `id` is proposed (AU8); empty clears it.
    /// `ReviewResult` as JSON.
    #[wasm_bindgen(js_name = setProposalWhy)]
    pub fn set_proposal_why(&mut self, id: &str, why: Option<String>) -> Result<String, JsError> {
        json(&self.core.set_proposal_why(id, why.as_deref()))
    }

    /// Makes the proposal `id` again on the case as it is (PP7).
    /// `ReviewResult` as JSON.
    #[wasm_bindgen(js_name = remakeProposal)]
    pub fn remake_proposal(&mut self, id: &str, at: f64) -> Result<String, JsError> {
        json(&self.core.remake_proposal(id, at))
    }

    /// Removes the proposal `id`. `EditResult` as JSON.
    #[wasm_bindgen(js_name = removeProposal)]
    pub fn remove_proposal(&mut self, id: &str, at: f64) -> Result<String, JsError> {
        json(&self.core.remove_proposal(id, at))
    }

    /// `Proposing` as JSON: the proposal open and what it changes; `None`
    /// when none is open.
    pub fn proposing(&self) -> Result<Option<String>, JsError> {
        self.core.proposing().as_ref().map(json).transpose()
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

    /// Adds a term written `text`, named `name`, to the package `package`
    /// or the file's one; a package made for it is named `new_package_name`.
    /// `EditResult` as JSON.
    #[wasm_bindgen(js_name = addTerm)]
    pub fn add_term(
        &mut self,
        package: Option<String>,
        new_package_name: &str,
        name: &str,
        text: &str,
    ) -> Result<String, JsError> {
        json(
            &self
                .core
                .add_term(package.as_deref(), new_package_name, name, text),
        )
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

    /// Adds a category named `name`, placed as a term is. `EditResult` as
    /// JSON.
    #[wasm_bindgen(js_name = addCategory)]
    pub fn add_category(
        &mut self,
        package: Option<String>,
        new_package_name: &str,
        name: &str,
    ) -> Result<String, JsError> {
        json(
            &self
                .core
                .add_category(package.as_deref(), new_package_name, name),
        )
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
    /// under `parent`, citing `cites` (W60 to W62), from the add menu of
    /// `revision`.
    /// `EditResult` as JSON; its element is the away element.
    #[wasm_bindgen(js_name = addAway)]
    pub fn add_away(
        &mut self,
        parent: &str,
        kind: &str,
        cites: &str,
        as_context: bool,
        revision: u32,
    ) -> Result<String, JsError> {
        let kind: ElementKind = serde_json::from_value(serde_json::Value::String(kind.to_owned()))
            .map_err(|_| JsError::new("core-kind"))?;
        json(
            &self
                .core
                .add_away(parent, kind, cites, as_context, revision),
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

    /// Removes the pattern package `id`, the copy of a pattern a use made,
    /// whole (W82), as asked at `revision`. `EditResult` as JSON.
    #[wasm_bindgen(js_name = removePattern)]
    pub fn remove_pattern(&mut self, id: &str, revision: u32) -> Result<String, JsError> {
        json(&self.core.remove_pattern(id, revision))
    }

    /// `TermUses` as JSON: where the statements use the terms; `None` when
    /// nothing is open.
    #[wasm_bindgen(js_name = termUses)]
    pub fn term_uses(&self) -> Result<Option<String>, JsError> {
        self.core.term_uses().map(|uses| json(&uses)).transpose()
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

    /// Makes the node `id` public, or clears the mark (W67), as asked at
    /// `revision`. `EditResult` as JSON.
    #[wasm_bindgen(js_name = setPublic)]
    pub fn set_public(&mut self, id: &str, public: bool, revision: u32) -> Result<String, JsError> {
        json(&self.core.set_public(id, public, revision))
    }

    /// Clears the away element `id`'s own identifier, name and statement
    /// (W95, AF-GSN-015's repair; #742), as asked at `revision`.
    /// `EditResult` as JSON.
    #[wasm_bindgen(js_name = clearAwayText)]
    pub fn clear_away_text(&mut self, id: &str, revision: u32) -> Result<String, JsError> {
        json(&self.core.clear_away_text(id, revision))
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

    /// Takes back the last command. `EditResult` as JSON.
    pub fn undo(&mut self) -> Result<String, JsError> {
        json(&self.core.undo())
    }

    /// Makes again the last command undo took back. `EditResult` as JSON.
    pub fn redo(&mut self) -> Result<String, JsError> {
        json(&self.core.redo())
    }

    /// `History` as JSON: whether Undo and Redo can be chosen.
    pub fn history(&self) -> Result<String, JsError> {
        json(&self.core.history())
    }

    /// `WriteResult` as JSON: the open document as SACM 2.3 XMI, checked to
    /// read back as the document. Nothing is marked saved.
    pub fn write(&mut self) -> Result<String, JsError> {
        json(&self.core.write())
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

    /// `Problems` as JSON: the problem list at the revision, or `None` when
    /// nothing is open.
    pub fn problems(&mut self) -> Result<Option<String>, JsError> {
        self.core
            .problems()
            .map(|problems| json(&problems))
            .transpose()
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

    /// `Outline` as JSON, or `None` when nothing is open.
    pub fn outline(&self) -> Result<Option<String>, JsError> {
        self.core
            .outline()
            .map(|outline| json(&outline))
            .transpose()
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

    /// The open file's packages, `Package[]` as JSON.
    pub fn packages(&self) -> Result<String, JsError> {
        json(&self.core.packages())
    }

    /// Closes what is open.
    pub fn close(&mut self) {
        self.case_changed();
        self.core.close();
    }

    #[wasm_bindgen(js_name = setLanguage)]
    pub fn set_language(&mut self, language: &str) {
        self.core.set_language(language);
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
