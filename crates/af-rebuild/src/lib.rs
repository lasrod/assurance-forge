//! The core rebuild (step 1 of `docs/roadmap/rebuild-testing.md`, RB1 to
//! RB8): a sample is rebuilt from an empty case by `Session` commands, only
//! those the interface issues (RB2), in the order derived from the file
//! (RB3, [`plan()`]); the case made is saved and read again, then compared
//! with the sample by meaning (RB4, [`meaning`]). Each construct the editor
//! cannot make, or makes otherwise, is answered with its code: a refusal's
//! (`AF-EDIT-…`), or the harness's for a construct no command makes or a
//! difference (`REBUILD-…`). Which is deliberate and which is a gap is the
//! user's ruling, kept in `testdata/rebuild/gaps.toml` ([`gaps`], RB6).
//!
//! No I/O: the caller reads the sample and writes the report.

use std::collections::{BTreeSet, HashMap};

use af_gsn::commands::PatternNamed;
use af_gsn::view::{self, View};
use af_session::{Command, RunError, Session};
use sacm::model::{Document, ElementKind as SacmKind};
use sacm::xmi::{self, Mode, ReadOptions, WriteOptions};

pub mod changes;
pub mod editor_made;
pub mod gaps;
pub mod gestures;
mod markdown;
pub mod meaning;
pub mod plan;
pub mod texts;

pub use markdown::markdown;
pub use plan::{Made, Plan, Step, Unplanned, Why, plan};

/// RB2: the commands the rebuild issues, each by its kind as a command
/// serializes it, the call of `ui/src/core/Core.ts` that issues it, and the
/// desktop's Tauri command for it. A test fails when one is not called from
/// `ui/src/core/`, so none is a command only an agent's `propose` reaches.
pub const INTERFACE_COMMANDS: &[(&str, &str, &str)] = &[
    ("add", "add", "add"),
    ("setText", "setText", "set_text"),
    ("addDescription", "addDescription", "add_description"),
    (
        "setDescriptionText",
        "setDescriptionText",
        "set_description_text",
    ),
    ("connect", "connectNode", "connect_node"),
    ("move", "moveNode", "move_node"),
    ("moveToModule", "moveToModule", "move_to_module"),
    ("remove", "remove", "remove"),
    ("addModule", "addModule", "add_module"),
    ("addModuleInside", "addModuleInside", "add_module_inside"),
    ("renameModule", "renameModule", "rename_module"),
    ("setCaseName", "setCaseName", "set_case_name"),
    (
        "setPackageDescription",
        "setPackageDescription",
        "set_package_description",
    ),
    ("setPublic", "setPublic", "set_public"),
    (
        "addContractModule",
        "addContractModule",
        "add_contract_module",
    ),
    ("addAway", "addAway", "add_away"),
    (
        "addModuleReference",
        "addModuleReference",
        "add_module_reference",
    ),
    ("setUndeveloped", "setUndeveloped", "set_undeveloped"),
    (
        "setSupportedByContract",
        "setSupportedByContract",
        "set_supported_by_contract",
    ),
    (
        "setUninstantiated",
        "setUninstantiated",
        "set_uninstantiated",
    ),
    ("challenge", "challenge", "challenge"),
    ("setDefeated", "setDefeated", "set_defeated"),
    ("setMultiplicity", "setMultiplicity", "set_multiplicity"),
    ("addAcp", "addAcp", "add_acp"),
    ("linkAcp", "linkAcp", "link_acp"),
    (
        "setEvidenceLocation",
        "setEvidenceLocation",
        "set_evidence_location",
    ),
    (
        "setEvidenceArtifact",
        "setEvidenceArtifact",
        "set_evidence_artifact",
    ),
    ("citeEvidence", "citeEvidence", "cite_evidence"),
    ("setCovers", "setCovers", "set_covers"),
    ("addTerm", "addTerm", "add_term"),
    ("setTermText", "setTermText", "set_term_text"),
    (
        "setTermCategories",
        "setTermCategories",
        "set_term_categories",
    ),
    ("addGlossary", "addGlossary", "add_glossary"),
    ("setGlossaryName", "setGlossaryName", "set_glossary_name"),
    ("addCategory", "addCategory", "add_category"),
    ("setCategoryName", "setCategoryName", "set_category_name"),
    ("addTermContext", "addTermContext", "add_term_context"),
    ("addChoice", "addChoice", "add_choice"),
    ("setPatternText", "setPatternText", "set_pattern_text"),
    ("declareParameter", "declareParameter", "declare_parameter"),
];

/// The samples rebuilt, in `testdata/sacm/`: the seven of the plan's step 1,
/// which between them hold most of what the samples use, then every other
/// but those of [`LEFT_OUT`].
pub const SAMPLES: &[&str] = &[
    "architecture.sacm.xmi",
    "modular-large.sacm.xmi",
    "contract-table.sacm.xmi",
    "multiplicity.sacm.xmi",
    "defeat.sacm.xmi",
    "oasc-ja.sacm.xmi",
    "safety-case-sanitized-strict.sacm.xmi",
    // The examples, and cases with a core argument.
    "assurance-forge-braking-example.sacm.xmi",
    "assurance-forge-example.sacm.xmi",
    "open-autonomy-safety-case.updated.v2.sacm.xmi",
    "sacm_example_core_argument.sacm.xmi",
    "sample.sacm.xmi",
    "acps.sacm.xmi",
    "challenges.sacm.xmi",
    "cse.sacm.xmi",
    "description-kept.sacm.xmi",
    "evidence.sacm.xmi",
    "gallery-attachments.sacm.xmi",
    "gallery-japanese.sacm.xmi",
    "gallery-long-text.sacm.xmi",
    "gallery-roots-and-cycle.sacm.xmi",
    "gallery-shared-support.sacm.xmi",
    "languages-en.sacm.xmi",
    "languages.sacm.xmi",
    "links.sacm.xmi",
    "marks-in-a-wide-fan.sacm.xmi",
    "marks-on-shared-lines.sacm.xmi",
    "no-problems.sacm.xmi",
    "prechecks.sacm.xmi",
    "removal-described.sacm.xmi",
    "review-packets.sacm.xmi",
    "shared-leaves.sacm.xmi",
    "untagged.sacm.xmi",
    // Modules.
    "contract.sacm.xmi",
    "modular.sacm.xmi",
    "modular-contract.sacm.xmi",
    "modular-public.sacm.xmi",
    "modular-references.sacm.xmi",
    "modules-numbered-per-module.sacm.xmi",
    "nested-modules.sacm.xmi",
    // The glossary.
    "terms.sacm.xmi",
    // Pattern notation in a case, then the pattern files.
    "pattern.sacm.xmi",
    "pattern-acps.sacm.xmi",
    "pattern-choice.sacm.xmi",
    "pattern-choice-ball.sacm.xmi",
    "pattern-choice-nested.sacm.xmi",
    "pattern-file.sacm.xmi",
    "pattern-hazards.sacm.xmi",
    "pattern-use.sacm.xmi",
];

/// The SACM samples of `testdata/sacm/` not rebuilt, each with why. A test
/// fails on a sample in neither list.
pub const LEFT_OUT: &[(&str, &str)] = &[
    ("contract-checks.sacm.xmi", FAULTS),
    ("cross-module-checks.sacm.xmi", FAULTS),
    ("defeated-problems.sacm.xmi", FAULTS),
    ("export-reading.sacm.xmi", FAULTS),
    ("modular-checks.sacm.xmi", FAULTS),
    ("modular-contract-checks.sacm.xmi", FAULTS),
    ("nested-modules-mixed.sacm.xmi", FAULTS),
    ("problems-registers.sacm.xmi", FAULTS),
    ("public-problems.sacm.xmi", FAULTS),
    ("linked-case.sacm.xmi", LINKED),
    ("linked-steering.sacm.xmi", LINKED),
];

const FAULTS: &str = "holds faults on purpose, which the editor refuses or a check reports";
const LINKED: &str = "linked files are not rebuilt yet";

/// The names the new case is made with, the interface's English words
/// (NC1): the plan renames both.
pub const NEW_CASE_NAME: &str = "New assurance case";
pub const NEW_MODULE_NAME: &str = "Main argument";
/// What the New Pattern dialog is filled with, in English (TP3).
pub const NEW_PATTERN_NAME: &str = "New pattern";
pub const NEW_PATTERN: PatternNamed<'_> = PatternNamed {
    identifier: "new-pattern",
    version: "0.1",
};

/// The kind of `command`, as it serializes (`addAway`).
pub fn command_kind(command: &Command) -> String {
    serde_json::to_value(command)
        .ok()
        .and_then(|value| value.get("command")?.as_str().map(str::to_owned))
        .unwrap_or_default()
}

/// What kind of finding an [`Issue`] is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// The command was refused, with the refusal's code.
    Refused,
    /// No command the interface issues makes it (`REBUILD-NO-COMMAND`).
    NoCommand,
    /// The harness does not plan it yet (`REBUILD-NOT-PLANNED`).
    NotPlanned,
    /// The case rebuilt differs from the sample here.
    Different,
}

impl Kind {
    pub fn word(self) -> &'static str {
        match self {
            Kind::Refused => "refused",
            Kind::NoCommand => "no command",
            Kind::NotPlanned => "not planned",
            Kind::Different => "different",
        }
    }
}

/// One construct of the sample the rebuild did not make as the sample has
/// it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Issue {
    /// What it is, by the sample's ids, as `gaps.toml` names it.
    pub construct: String,
    pub code: String,
    pub kind: Kind,
    pub detail: String,
}

/// A step not run because what it names was not made.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Blocked {
    pub construct: String,
    /// The issue's construct that left it without what it names.
    pub by: String,
}

/// What the rebuild of one sample found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Report {
    /// The steps of the plan, and how many ran.
    pub steps: usize,
    pub ran: usize,
    /// The nodes the sample's view draws, and how many were made.
    pub nodes: usize,
    pub made: usize,
    /// Each construct not made as the sample has it, in plan order, then the
    /// differences.
    pub issues: Vec<Issue>,
    pub blocked: Vec<Blocked>,
    /// The commands run, by kind, with how many of each.
    pub commands: Vec<(String, usize)>,
}

impl Report {
    /// The issues as `gaps.toml` keys them: construct and code.
    pub fn keys(&self) -> BTreeSet<(String, String)> {
        self.issues
            .iter()
            .map(|issue| (issue.construct.clone(), issue.code.clone()))
            .collect()
    }
}

/// The ids of what the view draws: nodes and ACP descriptions.
fn drawn(view: &View) -> Vec<(String, af_gsn::view::NodeKind)> {
    view.nodes
        .iter()
        .chain(&view.descriptions)
        .map(|node| (node.id.clone(), node.kind))
        .collect()
}

/// The key of the sample's line from `from` to `to` of `relationship` in
/// `failed`: the lines of one inference with several sources share its id,
/// and each is made, or not, by a step of its own (W3, W24).
fn line_key(relationship: &str, from: &str, to: &str) -> String {
    format!("{relationship} {from}>{to}")
}

/// Whether the difference `construct` follows from a construct not made,
/// which `failed` holds by the sample's ids and lines ([`line_key`]): a node
/// it names, or the line it names. An extra one names the rebuilt case's
/// own identifiers and names, which are not the sample's.
fn consequence(construct: &str, failed: &HashMap<String, String>) -> bool {
    if construct.starts_with("extra ") {
        return false;
    }
    // `citers P R`: what else cites the Resource R, which differs when
    // another piece's citation of R was not made.
    if let Some(resource) = construct
        .strip_prefix("citers ")
        .and_then(|rest| rest.split_whitespace().nth(1))
    {
        let other = format!(" {resource}");
        if failed
            .keys()
            .any(|key| key.starts_with("location ") && key.ends_with(&other))
        {
            return true;
        }
    }
    let mut words = construct.split_whitespace().skip(1).peekable();
    // `line R a>b`, `multiplicity R a>b`: the line itself.
    let rest: Vec<&str> = construct.split_whitespace().skip(1).collect();
    if rest.len() >= 2 && failed.contains_key(&rest.join(" ")) {
        return true;
    }
    let mut nodes = Vec::new();
    while let Some(word) = words.next() {
        if word.contains('>') {
            nodes.extend(word.split('>'));
        } else if words.peek().is_some_and(|next| next.contains('>')) {
            // A relationship's id, before the ends of one of its lines:
            // another line of it may well have been made.
        } else {
            nodes.push(word);
        }
    }
    nodes.into_iter().any(|id| failed.contains_key(id))
}

/// The node a command made, of `new`, what the view draws that it did not
/// before, in the view's order: one the command created, else the first
/// (a node an edit made drawn, as a held place is, W2).
fn node_made(new: &[(String, af_gsn::view::NodeKind)], created: &[String]) -> Option<String> {
    new.iter()
        .find(|(id, _)| created.contains(id))
        .or_else(|| new.first())
        .map(|(id, _)| id.clone())
}

/// A step as it was run: what the interface is to do for it
/// ([`gestures`]).
struct Logged {
    construct: String,
    /// The command as run, by the rebuilt case's ids; as the plan has it
    /// where it was not run.
    command: Command,
    outcome: Outcome,
    /// The rebuilt case's id of what the step made.
    made: Option<String>,
}

enum Outcome {
    /// Run, with whether it changed the case: a text set to what it was
    /// already is no undo step.
    Ran {
        changed: bool,
    },
    Refused(String),
    /// Not run: what it names was not made.
    Blocked(String),
}

struct Replay {
    session: Session,
    map: HashMap<String, String>,
    /// For each sample id not made, the construct of the issue or step that
    /// should have made it.
    failed: HashMap<String, String>,
    issues: Vec<Issue>,
    blocked: Vec<Blocked>,
    ran: usize,
    commands: std::collections::BTreeMap<String, usize>,
    /// The first line of each relationship of the sample, by its ends: the
    /// line a challenge of the relationship points at (E5).
    first_lines: HashMap<String, (String, String)>,
    /// The rebuilt relationship of each line of the sample found again, by
    /// [`line_key`]: the lines of one inference are each their own in the
    /// case rebuilt (W24), so the relationship's id alone does not say which.
    lines: HashMap<String, String>,
    log: Vec<Logged>,
}

/// The first line of each relationship `view` draws, by its ends.
fn first_lines(view: &View) -> HashMap<String, (String, String)> {
    let mut first = HashMap::new();
    for edge in &view.edges {
        first
            .entry(edge.relationship.clone())
            .or_insert_with(|| (edge.from.clone(), edge.to.clone()));
    }
    first
}

/// Rebuilds `sample` from an empty case by the interface's commands and
/// compares the result with it (RB2 to RB5).
pub fn rebuild(sample: &Document) -> Report {
    rebuild_by(sample, &plan(sample))
}

/// Reads a sample's bytes as the interface opens a file.
///
/// # Errors
///
/// libSACM's refusal, as text.
pub fn read(bytes: &[u8]) -> Result<Document, String> {
    xmi::read(bytes, &ReadOptions::default().with_mode(Mode::Strict))
        .map(|output| output.into_document())
        .map_err(|error| format!("{error:?}"))
}

/// [`rebuild`] by the steps of `plan` alone: a test leaves one out, to see
/// that the comparison misses it.
pub fn rebuild_by(sample: &Document, plan: &Plan) -> Report {
    let sample_view = view::view(sample, texts::ENGLISH);
    let (mut replay, rebuilt) = replayed(&sample_view, plan);
    let known: BTreeSet<String> = replay
        .issues
        .iter()
        .map(|issue| issue.construct.clone())
        .chain(
            replay
                .blocked
                .iter()
                .map(|blocked| blocked.construct.clone()),
        )
        .collect();
    let failed = replay.failed.clone();
    let map = replay.map.clone();
    for difference in meaning::compare(sample, &rebuilt, &map) {
        if known.contains(&difference.construct) {
            continue;
        }
        // A consequence of a construct not made: reported there.
        if consequence(&difference.construct, &failed) {
            continue;
        }
        replay.issues.push(Issue {
            construct: difference.construct,
            code: difference.code.to_owned(),
            kind: Kind::Different,
            detail: difference.detail,
        });
    }
    let made = sample_view
        .nodes
        .iter()
        .filter(|node| map.contains_key(&node.id))
        .count();
    Report {
        steps: plan.steps.len(),
        ran: replay.ran,
        nodes: sample_view.nodes.len(),
        made,
        issues: replay.issues,
        blocked: replay.blocked,
        commands: replay.commands.into_iter().collect(),
    }
}

/// The new case, or the new pattern, the steps of `plan` start from.
fn started(plan: &Plan) -> af_gsn::commands::NewCase {
    // A pattern file is made from File ▸ New Pattern, a case from New case.
    let new = if plan.pattern {
        af_gsn::commands::new_pattern(NEW_PATTERN_NAME, NEW_MODULE_NAME, NEW_PATTERN)
    } else {
        af_gsn::commands::new_case(NEW_CASE_NAME, NEW_MODULE_NAME)
    };
    let mut new = match new {
        Ok(new) => new,
        Err(error) => panic!("a new case is always made: {error}"),
    };
    // Written and read again, as the interface opens one: the ids given to
    // what is made after are then those it gives.
    new.document = match gestures::written(&new.document).and_then(|text| read(text.as_bytes())) {
        Ok(document) => document,
        Err(error) => panic!("a new case is always written: {error}"),
    };
    new
}

/// The one argument package of the new case `document`.
fn first_module(document: &Document) -> String {
    document
        .elements()
        .find(|element| element.kind() == SacmKind::ArgumentPackage)
        .map(|element| element.id().as_str().to_owned())
        .unwrap_or_default()
}

/// The replay of `plan`, for the sample `sample_view` is of, and the case
/// rebuilt, saved and read again.
fn replayed(sample_view: &View, plan: &Plan) -> (Replay, Document) {
    let new = started(plan);
    let package = first_module(&new.document);
    let root = new
        .document
        .roots()
        .next()
        .map(|root| root.id().as_str().to_owned())
        .unwrap_or_default();
    let mut map = HashMap::new();
    map.insert(plan::NEW_CASE.to_owned(), root.clone());
    map.insert(plan::NEW_MODULE.to_owned(), package.clone());
    map.insert(plan::NEW_GOAL.to_owned(), new.goal.clone());
    if let Some(id) = &plan.root {
        map.insert(id.clone(), root);
    }
    if let Some(id) = &plan.first_module {
        map.insert(id.clone(), package);
    }
    if let Some(id) = &plan.adopted {
        map.insert(id.clone(), new.goal.clone());
    }
    let mut replay = Replay {
        session: Session::unbounded(new.document, 1),
        map,
        failed: HashMap::new(),
        issues: Vec::new(),
        blocked: Vec::new(),
        ran: 0,
        commands: std::collections::BTreeMap::new(),
        first_lines: first_lines(sample_view),
        lines: HashMap::new(),
        log: Vec::new(),
    };
    for unplanned in &plan.unplanned {
        replay.issues.push(Issue {
            construct: unplanned.construct.clone(),
            code: unplanned.why.code().to_owned(),
            kind: match unplanned.why {
                Why::NoCommand => Kind::NoCommand,
                Why::NotPlanned => Kind::NotPlanned,
            },
            detail: unplanned.detail.clone(),
        });
        if let Some(id) = unplanned.construct.strip_prefix("node ") {
            replay
                .failed
                .insert(id.to_owned(), unplanned.construct.clone());
        } else if unplanned.construct.starts_with("location ") {
            // A citation of a Resource not made: what else cites it
            // differs for it (`citers`).
            replay
                .failed
                .insert(unplanned.construct.clone(), unplanned.construct.clone());
        }
    }
    // What is below an element not planned: not made for want of it.
    for (id, construct) in &plan.consequences {
        replay.failed.insert(id.clone(), construct.clone());
    }
    // The interface writes in English and the case's second language,
    // shown in it (LG4): the one the sample holds.
    let interface = plan
        .second
        .clone()
        .unwrap_or_else(|| texts::ENGLISH.to_owned());
    for step in &plan.steps {
        replay.step(step, &interface);
    }
    // Saved, and opened again, as the user would before comparing (RB8).
    let saved = xmi::write(replay.session.document(), &WriteOptions::default())
        .map_err(|error| error.to_string())
        .and_then(|text| {
            xmi::read(
                text.as_bytes(),
                &ReadOptions::default().with_mode(Mode::Strict),
            )
            .map(|output| output.into_document())
            .map_err(|error| format!("{error:?}"))
        });
    let rebuilt = match saved {
        Ok(document) => document,
        Err(error) => {
            replay.issues.push(Issue {
                construct: "save".to_owned(),
                code: "REBUILD-SAVE".to_owned(),
                kind: Kind::Different,
                detail: error,
            });
            replay.session.document().clone()
        }
    };
    (replay, rebuilt)
}

impl Replay {
    /// The issue that left `id` unmade, followed back to the first.
    fn blocker(&self, id: &str) -> String {
        self.failed
            .get(id)
            .cloned()
            .unwrap_or_else(|| format!("{id} not made"))
    }

    /// The rebuilt case's relationship for the sample's line `line`, given
    /// to the sample's relationship until the next line is found.
    fn resolve(&mut self, line: &(String, String, String)) -> Result<(), String> {
        // Found again for each line: one relationship of the sample may
        // draw several (an inference with several sources), each its own in
        // the case rebuilt (W24).
        let (relationship, from, to) = line;
        // A line pointing at a line (E5) points at that relationship's first
        // line: its rebuilt relationship is the one found for that line, not
        // whichever line of the relationship was found last. Given to `to`
        // for the step, whose command names it too.
        if let Some(target) = self.target(to) {
            self.map.insert(to.clone(), target);
        }
        let (Some(from), Some(to)) = (self.map.get(from), self.map.get(to)) else {
            return Err(self.blocker(if self.map.contains_key(from) {
                to
            } else {
                from
            }));
        };
        let now = view::view(self.session.document(), texts::ENGLISH);
        // A challenge's line may point at another line (E5): then `to` is
        // that line's relationship, mapped when its own step ran.
        let to_relationship = now.edges.iter().any(|edge| edge.relationship == *to);
        let found = now
            .edges
            .iter()
            .find(|edge| {
                edge.from == *from && edge.to == *to && edge.to_relationship == to_relationship
            })
            .map(|edge| edge.relationship.clone());
        match found {
            Some(rebuilt) => {
                self.lines
                    .insert(line_key(relationship, &line.1, &line.2), rebuilt.clone());
                self.map.insert(relationship.clone(), rebuilt);
                Ok(())
            }
            None => Err(self
                .failed
                .get(&line_key(relationship, &line.1, &line.2))
                .cloned()
                .unwrap_or_else(|| format!("line {relationship} {}>{}", line.1, line.2))),
        }
    }

    /// For `to`, a relationship of the sample, the rebuilt relationship of
    /// its first line, once found again; `None` for a node.
    fn target(&self, to: &str) -> Option<String> {
        let (from, first_to) = self.first_lines.get(to)?;
        self.lines.get(&line_key(to, from, first_to)).cloned()
    }

    fn fail(&mut self, step: &Step, construct: &str) {
        let made = match &step.makes {
            Made::Nothing => None,
            Made::Node(id)
            | Made::Module(id)
            | Made::Interface(id)
            | Made::Description(id)
            | Made::Resource(id)
            | Made::Artifact(id)
            | Made::Glossary(id)
            | Made::Term(id)
            | Made::Category(id) => Some(id.clone()),
        };
        let line = step
            .draws
            .as_ref()
            .map(|(relationship, from, to)| line_key(relationship, from, to));
        for id in made.into_iter().chain(line) {
            self.failed
                .entry(id)
                .or_insert_with(|| construct.to_owned());
        }
    }

    fn step(&mut self, step: &Step, interface: &str) {
        let kind = command_kind(&step.command);
        assert!(
            INTERFACE_COMMANDS
                .iter()
                .any(|(listed, _, _)| *listed == kind),
            "the plan issued {kind}, which is not a command the interface issues (RB2)"
        );
        if let Some(line) = &step.line
            && let Err(by) = self.resolve(line)
        {
            self.blocked(step, &by);
            return;
        }
        if let Some(missing) = step
            .command
            .ids()
            .into_iter()
            .find(|id| !self.map.contains_key(id))
        {
            let by = self.blocker(&missing);
            self.blocked(step, &by);
            return;
        }
        let mut command = step.command.with_ids(&self.map);
        // LG7, as the interface checks it (`Core::written_in`): a text is
        // written in the one of the case's two languages asked, English or
        // the second, which the user chose (`interface`), and in the tag
        // the case holds it in; any other is refused.
        let document = self.session.document();
        match command.edit_language(
            document,
            &af_terms::text::EditLanguages::of(document, interface),
        ) {
            Ok(Some(written)) => {
                if let Some(language) = command.written_language_mut() {
                    *language = written;
                }
            }
            Ok(None) => {}
            Err(asked) => {
                self.refused(step, command, af_terms::text::LANGUAGE_NOT_EDITED, &asked);
                return;
            }
        }
        let document = self.session.document();
        let before: BTreeSet<String> = drawn(&view::view(document, texts::ENGLISH))
            .into_iter()
            .map(|(id, _)| id)
            .collect();
        match self.session.run(&command, texts::ENGLISH) {
            Ok(record) => {
                self.ran += 1;
                *self.commands.entry(kind).or_default() += 1;
                let changed = record.is_some();
                let created = record.map(|record| record.created).unwrap_or_default();
                let made = self.made(step, &before, &created);
                self.log.push(Logged {
                    construct: step.construct.clone(),
                    command,
                    outcome: Outcome::Ran { changed },
                    made,
                });
            }
            Err(RunError::Refused(code)) => self.refused(step, command, code, ""),
            Err(RunError::Edit(error)) => {
                self.refused(step, command, "REBUILD-LIBSACM", &error);
            }
            Err(RunError::NotRunnable) => {
                self.refused(step, command, "REBUILD-NOT-RUNNABLE", "");
            }
        }
    }

    fn blocked(&mut self, step: &Step, by: &str) {
        self.blocked.push(Blocked {
            construct: step.construct.clone(),
            by: by.to_owned(),
        });
        self.log.push(Logged {
            construct: step.construct.clone(),
            command: step.command.clone(),
            outcome: Outcome::Blocked(by.to_owned()),
            made: None,
        });
        self.fail(step, by);
    }

    fn refused(&mut self, step: &Step, command: Command, code: &str, detail: &str) {
        self.log.push(Logged {
            construct: step.construct.clone(),
            command,
            outcome: Outcome::Refused(code.to_owned()),
            made: None,
        });
        self.issues.push(Issue {
            construct: step.construct.clone(),
            code: code.to_owned(),
            kind: Kind::Refused,
            detail: format!(
                "{} refused{}",
                command_kind(&step.command),
                if detail.is_empty() {
                    String::new()
                } else {
                    format!(": {detail}")
                }
            ),
        });
        let construct = step.construct.clone();
        self.fail(step, &construct);
    }

    /// Gives the sample's id the step made the rebuilt case's, and answers it.
    fn made(
        &mut self,
        step: &Step,
        before: &BTreeSet<String>,
        created: &[String],
    ) -> Option<String> {
        let document = self.session.document();
        let of_kind = |kinds: &[SacmKind]| {
            created
                .iter()
                .find(|id| {
                    document
                        .get(id.as_str())
                        .is_some_and(|element| kinds.contains(&element.kind()))
                })
                .cloned()
        };
        let (sample, rebuilt) = match &step.makes {
            Made::Nothing => return None,
            Made::Node(id) | Made::Description(id) => {
                let now = drawn(&view::view(document, texts::ENGLISH));
                let new: Vec<(String, af_gsn::view::NodeKind)> = now
                    .into_iter()
                    .filter(|(id, _)| !before.contains(id))
                    .collect();
                (id, node_made(&new, created))
            }
            Made::Module(id) => (
                id,
                of_kind(&[SacmKind::ArgumentPackage, SacmKind::ArgumentPackageBinding]),
            ),
            Made::Interface(id) => (id, of_kind(&[SacmKind::ArgumentPackageInterface])),
            Made::Resource(id) => (id, of_kind(&[SacmKind::Resource])),
            Made::Artifact(id) => (id, of_kind(&[SacmKind::Artifact])),
            Made::Glossary(id) => (id, of_kind(&[SacmKind::TerminologyPackage])),
            Made::Term(id) => (id, of_kind(&[SacmKind::Term])),
            Made::Category(id) => (id, of_kind(&[SacmKind::Category])),
        };
        match rebuilt {
            Some(rebuilt) => {
                self.map.insert(sample.clone(), rebuilt.clone());
                Some(rebuilt)
            }
            None => {
                self.issues.push(Issue {
                    construct: step.construct.clone(),
                    code: meaning::NOT_MADE.to_owned(),
                    kind: Kind::Different,
                    detail: format!(
                        "{} ran, and made nothing the view draws as it",
                        command_kind(&step.command)
                    ),
                });
                let construct = step.construct.clone();
                self.fail(step, &construct);
                None
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use af_gsn::ElementKind;
    use af_gsn::view::NodeKind;
    use af_session::{Command, Session};

    use super::{Made, Replay, Step, consequence, node_made, view};

    /// The node of the view drawn last that `session` did not draw before
    /// `command` ran.
    fn run(session: &mut Session, command: &Command) -> String {
        let before: Vec<String> = view::view(session.document(), "en")
            .nodes
            .into_iter()
            .map(|node| node.id)
            .collect();
        if let Err(error) = session.run(command, "en") {
            panic!("setup: {command:?}: {error:?}");
        }
        view::view(session.document(), "en")
            .nodes
            .into_iter()
            .map(|node| node.id)
            .find(|id| !before.contains(id))
            .unwrap_or_default()
    }

    fn line(session: &Session, from: &str, to: &str) -> String {
        view::view(session.document(), "en")
            .edges
            .into_iter()
            .find(|edge| edge.from == from && edge.to == to)
            .map(|edge| edge.relationship)
            .unwrap_or_else(|| panic!("setup: no line {from}>{to}"))
    }

    #[test]
    fn a_line_pointing_at_a_line_finds_the_line_its_challenge_points_at() {
        // The sample's I1 joins G2 and G3 under G1, CG1 challenging I1 (its
        // first line, G1>G2). Rebuilt, each line is its own relationship
        // (W24); after the line G1>G3 is found, the challenge's line CG1>I1
        // is still the one pointing at G1>G2's relationship.
        let new = match af_gsn::commands::new_case("Case", "Module") {
            Ok(new) => new,
            Err(error) => panic!("setup: {error}"),
        };
        let g1 = new.goal.clone();
        let mut session = Session::unbounded(new.document, 1);
        let add = |parent: &str, kind| Command::Add {
            parent: Some(parent.to_owned()),
            kind,
            package: None,
        };
        let g2 = run(&mut session, &add(&g1, ElementKind::Goal));
        let g3 = run(&mut session, &add(&g1, ElementKind::Goal));
        let r2 = line(&session, &g1, &g2);
        let cg1 = run(
            &mut session,
            &Command::Challenge {
                at: r2,
                line: Some((g1.clone(), g2.clone())),
                kind: ElementKind::Goal,
            },
        );
        let mut replay = Replay {
            session,
            map: HashMap::from([
                ("G1".to_owned(), g1),
                ("G2".to_owned(), g2),
                ("G3".to_owned(), g3),
                ("CG1".to_owned(), cg1),
            ]),
            failed: HashMap::new(),
            issues: Vec::new(),
            blocked: Vec::new(),
            ran: 0,
            commands: std::collections::BTreeMap::new(),
            first_lines: HashMap::from([
                ("I1".to_owned(), ("G1".to_owned(), "G2".to_owned())),
                ("K1".to_owned(), ("CG1".to_owned(), "I1".to_owned())),
            ]),
            lines: HashMap::new(),
            log: Vec::new(),
        };
        let line = |relationship: &str, from: &str, to: &str| {
            (relationship.to_owned(), from.to_owned(), to.to_owned())
        };
        assert_eq!(replay.resolve(&line("I1", "G1", "G2")), Ok(()));
        assert_eq!(replay.resolve(&line("I1", "G1", "G3")), Ok(()));
        assert_eq!(replay.resolve(&line("K1", "CG1", "I1")), Ok(()));
    }

    #[test]
    fn one_line_of_an_inference_not_made_hides_none_of_its_others() {
        // S1's one inference i1 joins G2 and Sn3 under it (W3); the step
        // adding Sn3 under S1 is refused.
        let new = match af_gsn::commands::new_case("Case", "Module") {
            Ok(new) => new,
            Err(error) => panic!("setup: {error}"),
        };
        let mut replay = Replay {
            session: Session::unbounded(new.document, 1),
            map: HashMap::new(),
            failed: HashMap::new(),
            issues: Vec::new(),
            blocked: Vec::new(),
            ran: 0,
            commands: std::collections::BTreeMap::new(),
            first_lines: HashMap::new(),
            lines: HashMap::new(),
            log: Vec::new(),
        };
        let step = Step {
            construct: "node Sn3".to_owned(),
            command: Command::Add {
                parent: Some("S1".to_owned()),
                kind: ElementKind::Solution,
                package: None,
            },
            makes: Made::Node("Sn3".to_owned()),
            draws: Some(("i1".to_owned(), "S1".to_owned(), "Sn3".to_owned())),
            line: None,
        };
        replay.fail(&step, "node Sn3");
        // What follows from it is folded into it.
        assert!(consequence("line i1 S1>Sn3", &replay.failed));
        assert!(consequence("node Sn3", &replay.failed));
        assert!(consequence("statement@en Sn3", &replay.failed));
        // Its sibling line, and a mark on it, are differences of their own.
        assert!(!consequence("line i1 S1>G2", &replay.failed));
        assert!(!consequence("multiplicity i1 S1>G2", &replay.failed));
        assert!(!consequence("defeated i1", &replay.failed));
        // A later step naming the sibling line, not found, is blamed on that
        // line, not on Sn3's.
        replay.map.insert("S1".to_owned(), new.goal.clone());
        replay.map.insert("G2".to_owned(), new.goal);
        assert_eq!(
            replay.resolve(&("i1".to_owned(), "S1".to_owned(), "G2".to_owned())),
            Err("line i1 S1>G2".to_owned())
        );
        assert!(!consequence("extra line S1>Sn3", &replay.failed));
    }

    #[test]
    fn the_node_a_command_made_is_the_one_it_created() {
        let new = vec![
            ("claim_3".to_owned(), NodeKind::Goal),
            ("claim_4".to_owned(), NodeKind::Goal),
        ];
        assert_eq!(
            node_made(&new, &["inference_2".to_owned(), "claim_4".to_owned()]).as_deref(),
            Some("claim_4")
        );
        assert_eq!(node_made(&new, &[]).as_deref(), Some("claim_3"));
        assert_eq!(node_made(&[], &["claim_4".to_owned()]), None);
    }
}
