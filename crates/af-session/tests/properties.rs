//! What holds after any sequence of commands (#1495), tried on made-up
//! sequences: each a seed, which chooses a sample case and the commands, half
//! of them on elements and lines the case has and half on ones they do not
//! fit. A sequence that breaks a property is cut down to the commands that
//! still break it, and printed with its seed; `AF_PROPERTY_SEEDS=17` or
//! `=0..5000` runs those seeds instead of the ones run always.
//!
//! The properties (`docs/testing/properties.md`):
//!
//! - **S1** A command refused, or one that changes nothing, changes nothing:
//!   the document, the revision, the change record, undo and redo.
//! - **S2** A command applied makes the next revision, and its change record
//!   names exactly what it created, changed and deleted.
//! - **S3** A command applied leaves a case that is written, and read
//!   strictly is the same case.
//! - **S4** Undo gives exactly the case before, redo exactly the case after,
//!   each as a new revision; all undone, the case as it was opened.
//! - **S5** The commands made again on the case as it was opened give the
//!   same case and ids: how a proposal is accepted.
//! - **S6** Nothing inside a pattern's copy is changed, but by the use that
//!   made it, its removal, or Instantiate.

use af_gsn::ElementKind;
use af_gsn::commands::{AcpKind, TextField};
use af_gsn::view::{MultiplicityKind, view};
use af_registers::edit::ArtifactField;
use af_session::{ChangeRecord, Command, PatternBall, PatternValue, Session, Step};
use af_terms::edit::TermField;
use af_terms::scope::pattern_package_id;
use af_terms::text::{EditLanguages, WhenHeld};
use sacm::model::{Document, ElementKind as Sacm};
use sacm::xmi::{self, Mode, ReadOptions, WriteOptions};

/// The cases started from: plain, with evidence and terms, modular, with
/// shared support, challenged, with confidence points, in two languages, and
/// with patterns.
const SAMPLES: [&str; 13] = [
    "sacm_example_core_argument.sacm.xmi",
    "evidence.sacm.xmi",
    "modular.sacm.xmi",
    "nested-modules.sacm.xmi",
    "gallery-shared-support.sacm.xmi",
    "challenges.sacm.xmi",
    "acps.sacm.xmi",
    "languages.sacm.xmi",
    "contract.sacm.xmi",
    "multiplicity.sacm.xmi",
    "pattern.sacm.xmi",
    "pattern-choice.sacm.xmi",
    "modular-references.sacm.xmi",
];

/// The seeds run always, and the commands tried in each.
const SEEDS: std::ops::Range<u64> = 0..200;
const COMMANDS: usize = 14;
/// The revision each case is opened at.
const OPENED: u32 = 7;

/// SplitMix64: the same numbers for the same seed on every system.
struct Choices(u64);

impl Choices {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut mixed = self.0;
        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        mixed ^ (mixed >> 31)
    }

    fn below(&mut self, count: usize) -> usize {
        usize::try_from(self.next() % count.max(1) as u64).unwrap_or_default()
    }

    fn chance(&mut self, one_in: usize) -> bool {
        self.below(one_in) == 0
    }

    fn of<T: Clone>(&mut self, list: &[T]) -> Option<T> {
        (!list.is_empty()).then(|| list[self.below(list.len())].clone())
    }
}

fn read(bytes: &[u8]) -> Result<Document, String> {
    xmi::read(bytes, &ReadOptions::default().with_mode(Mode::Strict))
        .map(xmi::ReadOutput::into_document)
        .map_err(|error| format!("{error:?}"))
}

fn sample(name: &str) -> Document {
    let path = format!("{}/../../testdata/sacm/{name}", env!("CARGO_MANIFEST_DIR"));
    let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"));
    read(&bytes).unwrap_or_else(|error| panic!("setup: {path}: {error}"))
}

/// What a command may name in the case as it is.
struct Names {
    nodes: Vec<String>,
    /// Relationship, from and to of each line drawn.
    lines: Vec<(String, String, String)>,
    /// Every element, drawn or not, with its kind: a command on most of them
    /// is refused.
    all: Vec<(Sacm, String)>,
    /// The nodes that share an identifier with another.
    same: Vec<String>,
}

impl Names {
    fn of(document: &Document) -> Self {
        let drawn = view(document, "en");
        let mut identifiers = std::collections::BTreeMap::<_, Vec<String>>::new();
        for node in &drawn.nodes {
            let shared = identifiers.entry(node.identifier.clone()).or_default();
            shared.push(node.id.clone());
        }
        Self {
            same: identifiers
                .into_values()
                .find(|nodes| nodes.len() > 1)
                .unwrap_or_default(),
            nodes: drawn.nodes.into_iter().map(|node| node.id).collect(),
            lines: drawn
                .edges
                .into_iter()
                .map(|edge| (edge.relationship, edge.from, edge.to))
                .collect(),
            all: document
                .elements()
                .map(|element| (element.kind(), element.id().as_str().to_owned()))
                .collect(),
        }
    }

    /// Mostly an element of one of `kinds`.
    fn kept(&self, kinds: &[Sacm], choices: &mut Choices) -> String {
        let of_kind: Vec<&String> = self
            .all
            .iter()
            .filter(|(kind, _)| kinds.contains(kind))
            .map(|(_, id)| id)
            .collect();
        match choices.of(&of_kind) {
            Some(id) if !choices.chance(8) => id.clone(),
            _ => self.element(choices),
        }
    }

    /// Mostly a node drawn; now and then any element, or one not there.
    fn element(&self, choices: &mut Choices) -> String {
        match choices.below(10) {
            0 => None,
            1 | 2 => choices.of(&self.all).map(|(_, id)| id),
            _ => choices.of(&self.nodes),
        }
        .unwrap_or_else(|| "not-there".to_owned())
    }
}

/// The pattern the sequences use: Argument over each command.
fn pattern_text() -> String {
    let path = format!(
        "{}/../../testdata/sacm/pattern-use.sacm.xmi",
        env!("CARGO_MANIFEST_DIR")
    );
    std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"))
}

fn value(token: &str) -> PatternValue {
    PatternValue {
        token: token.to_owned(),
        value: "stop".to_owned(),
    }
}

/// A command on `names`: which, and on what, by `choices`.
#[allow(clippy::too_many_lines, reason = "one arm for each command")]
fn command(names: &Names, choices: &mut Choices) -> Command {
    let kinds = [
        ElementKind::Goal,
        ElementKind::Strategy,
        ElementKind::Solution,
        ElementKind::Context,
        ElementKind::Assumption,
        ElementKind::Justification,
    ];
    let texts = [
        "",
        "The brake holds.",
        "ブレーキは保持する。",
        " a \"b\" <c> & 'd'\n",
        "G1",
    ];
    let element = names.element(choices);
    let other = names.element(choices);
    let kind = kinds[choices.below(kinds.len())];
    let text = texts[choices.below(texts.len())].to_owned();
    let language = ["en", "ja"][choices.below(2)].to_owned();
    let flag = choices.chance(2);
    let (relationship, from, to) = if choices.chance(5) {
        (other.clone(), element.clone(), other.clone())
    } else {
        choices
            .of(&names.lines)
            .unwrap_or_else(|| (other.clone(), element.clone(), other.clone()))
    };
    let modules = [Sacm::ArgumentPackage, Sacm::AssuranceCasePackage];
    match choices.below(69) {
        0..=3 => Command::Add {
            parent: (!choices.chance(8)).then_some(element),
            kind,
            package: choices
                .chance(8)
                .then(|| names.kept(&[Sacm::ArgumentPackage], choices)),
        },
        4..=6 => Command::SetText {
            element,
            field: [
                TextField::Identifier,
                TextField::Name,
                TextField::Statement,
                TextField::Statement,
            ][choices.below(4)],
            text,
            language,
        },
        7 => Command::SetStatementLanguage {
            element,
            from: language,
            to: ["en", "ja", "de"][choices.below(3)].to_owned(),
            when_held: [WhenHeld::Refuse, WhenHeld::Swap, WhenHeld::Replace][choices.below(3)],
        },
        8 => Command::RemoveStatementText { element, language },
        9 => Command::AddDescription {
            element,
            text,
            language,
        },
        10 | 11 => Command::Remove { element },
        12 | 13 => Command::Move {
            element,
            to: (!choices.chance(6)).then_some(other),
        },
        14 | 15 => Command::Connect {
            element,
            to: other,
            as_context: [None, Some(true), Some(false)][choices.below(3)],
        },
        16 => Command::ConnectChild {
            parent: element,
            child: other,
            as_context: None,
        },
        17 => Command::SetUndeveloped {
            element,
            undeveloped: flag,
        },
        18 => Command::SetPublic {
            element,
            public: flag,
            module: None,
        },
        19 => Command::SetSupportedByContract {
            element,
            supported_by_contract: flag,
        },
        20 => Command::SetMultiplicity {
            relationship,
            from,
            to,
            multiplicity: [
                None,
                Some(MultiplicityKind::Many),
                Some(MultiplicityKind::Optional),
            ][choices.below(3)],
        },
        21 | 22 => Command::RemoveLine {
            relationship,
            from,
            to,
        },
        23 => Command::MoveToLine {
            element,
            relationship,
            from,
            to,
        },
        24 => Command::AddAcp {
            relationship,
            from,
            to,
            kind: [AcpKind::Description, AcpKind::LocalGoal, AcpKind::Argument][choices.below(3)],
            package_name: "Confidence".to_owned(),
        },
        25 => Command::Challenge {
            at: if flag { element } else { from.clone() },
            line: (!flag).then_some((relationship, to)),
            kind,
        },
        26 => Command::SetDefeated {
            at: element,
            line: None,
            defeated: flag,
        },
        27 => Command::FoldStrategy { element },
        28 => Command::Renumber {
            elements: names.same.clone(),
        },
        29 => Command::AddTerm {
            package: flag.then(|| names.kept(&[Sacm::TerminologyPackage], choices)),
            new_package_name: "Glossary".to_owned(),
            new_package_language: None,
            name: ["Brake", "Fade", ""][choices.below(3)].to_owned(),
            text: "brake".to_owned(),
            definition: ["Slows the car.", ""][choices.below(2)].to_owned(),
            language: flag.then(|| "ja".to_owned()),
            categories: if flag {
                vec![names.kept(&[Sacm::Category], choices)]
            } else {
                Vec::new()
            },
        },
        30 => Command::SetTermText {
            element: names.kept(&[Sacm::Term, Sacm::Expression], choices),
            field: [TermField::Name, TermField::Text, TermField::Definition][choices.below(3)],
            text,
            language,
        },
        31 => Command::SetEvidenceLocation {
            evidence: element,
            resource: None,
            new_package_name: "Evidence".to_owned(),
            new_package_language: None,
            text,
            language,
        },
        32 => Command::SetEvidenceArtifact {
            evidence: element,
            artifact: None,
            new_package_name: "Evidence".to_owned(),
            new_package_language: None,
            field: ArtifactField::Version,
            text,
            language: None,
        },
        33 => Command::AddModule {
            beside: flag.then_some(element),
            name: "Steering".to_owned(),
        },
        34 => Command::MoveToModule {
            element,
            module: names.kept(&modules, choices),
        },
        35 => Command::RemoveModule {
            element: names.kept(&modules, choices),
        },
        36 => Command::RenameModule {
            element: names.kept(&modules, choices),
            name: text,
        },
        37 => Command::SetUninstantiated {
            element,
            uninstantiated: flag,
        },
        38 => Command::AddChoice { element },
        39 => Command::RemoveChoice { element },
        40 | 41 => Command::AddCategory {
            package: None,
            new_package_name: "Glossary".to_owned(),
            new_package_language: None,
            name: ["Parts", "Roads"][choices.below(2)].to_owned(),
            language: None,
        },
        42 => Command::SetTermCategories {
            element: names.kept(&[Sacm::Term, Sacm::Expression], choices),
            categories: vec![names.kept(&[Sacm::Category], choices)],
        },
        43 => Command::SetCategoryName {
            element: names.kept(&[Sacm::Category], choices),
            name: text,
            language: None,
        },
        44 => Command::RemoveTerm {
            element: names.kept(&[Sacm::Term, Sacm::Expression], choices),
        },
        45 => Command::RemoveCategory {
            element: names.kept(&[Sacm::Category], choices),
        },
        46 | 47 => Command::AddTermContext {
            node: element,
            term: names.kept(&[Sacm::Term, Sacm::Expression], choices),
        },
        48 => Command::CiteEvidence {
            evidence: names.kept(&[Sacm::ArtifactReference], choices),
            element: names.kept(&[Sacm::Artifact], choices),
        },
        49 => Command::StopCiting {
            evidence: names.kept(&[Sacm::ArtifactReference], choices),
            element: names.kept(&[Sacm::Artifact, Sacm::Resource], choices),
        },
        50 => Command::RemoveArtifact {
            artifact: names.kept(&[Sacm::Artifact], choices),
        },
        51 => Command::RemoveResource {
            resource: names.kept(&[Sacm::Resource], choices),
        },
        52 => Command::SetCovers {
            artifact: names.kept(&[Sacm::Artifact], choices),
            key: ["brake", "steering"][choices.below(2)].to_owned(),
            name: Some("Brake control unit".to_owned()),
            language: None,
            version: flag.then(|| "4.2".to_owned()),
        },
        53 => Command::AddAway {
            parent: element,
            kind,
            cites: other,
            as_context: flag,
            module: None,
        },
        54 => Command::AddModuleReference {
            parent: element,
            module: names.kept(&modules, choices),
            as_context: flag,
        },
        55 => Command::AddContractModule {
            name: "Contract".to_owned(),
            participants: vec![names.kept(&modules, choices), names.kept(&modules, choices)],
        },
        56 => Command::SetCaseName {
            element: names.kept(&[Sacm::AssuranceCasePackage], choices),
            name: text,
            language: None,
        },
        57 => Command::SetPackageDescription {
            element: names.kept(&modules, choices),
            text,
            language,
        },
        58 => Command::LinkAcp {
            relationship,
            from,
            to,
            claim: element,
        },
        59 => Command::RemoveAcp {
            relationship,
            claim: names.kept(&[Sacm::Claim], choices),
            with_argument: flag,
        },
        60 => Command::ClearAwayText { element },
        61 => Command::AddModuleInside {
            inside: names.kept(&modules, choices),
            name: "Pads".to_owned(),
        },
        62..=64 => Command::UsePattern {
            pattern: pattern_text(),
            copy: None,
            goal: (!choices.chance(4)).then_some(element),
            package: None,
            values: vec![value("{list}")],
            balls: vec![
                PatternBall::Optional {
                    element: "A1".to_owned(),
                    within: Vec::new(),
                    included: flag,
                },
                PatternBall::Many {
                    element: "G2".to_owned(),
                    within: Vec::new(),
                    instances: vec![vec![value("{command}")]],
                },
            ],
            choices: Vec::new(),
            take_statement: true,
            language: "en".to_owned(),
        },
        65 => Command::RemovePattern {
            element: names.kept(&modules, choices),
        },
        66 => Command::AddGlossary {
            name: ["Glossary", "Standards"][choices.below(2)].to_owned(),
            language: flag.then_some(language),
        },
        67 => Command::SetGlossaryName {
            element: names.kept(&[Sacm::TerminologyPackage], choices),
            name: text,
            language: None,
        },
        _ => Command::TagUntagged { language },
    }
}

/// All a refusal must leave as it was.
#[derive(PartialEq, Debug)]
struct Counts {
    revision: u32,
    state: u32,
    records: usize,
    undo: Option<u32>,
    redo: Option<u32>,
    modified: bool,
}

fn counts(session: &Session) -> Counts {
    Counts {
        revision: session.revision(),
        state: session.state(),
        records: session.records().len(),
        undo: session.can_undo(),
        redo: session.can_redo(),
        modified: session.is_modified(),
    }
}

fn sorted(ids: impl IntoIterator<Item = String>) -> Vec<String> {
    let mut ids: Vec<String> = ids.into_iter().collect();
    ids.sort();
    ids
}

/// S4's other half: what Undo and Redo are told of, and the states a review
/// and a save count from, after the command `made` records, from `state`.
fn history(session: &mut Session, made: &ChangeRecord, state: u32) -> Result<(), String> {
    let (command, revision) = (&made.command, made.revision);
    let told = |what: &str, right: bool| match right {
        true => Ok(()),
        false => Err(format!("S4: {what}")),
    };
    told(
        "undo names another command",
        session.undo_command() == Some(command),
    )?;
    told(
        "the state before",
        session.state_before_last() == Some(state),
    )?;
    told("the state it was opened in", session.base() == OPENED)?;
    // An id a command undone made may be made again: the last made it.
    for id in &made.created {
        let by = session.made_by(id).map(|record| record.revision);
        told("who made an element", by == Some(revision))?;
    }
    told(
        "nobody made what is not there",
        session.made_by("not-there").is_none(),
    )?;
    session.mark_saved();
    told("saved, not modified", !session.is_modified())?;
    session.undo();
    told("undone since saved, modified", session.is_modified())?;
    told(
        "redo names another command",
        session.redo_command() == Some(command),
    )?;
    told(
        "the state undone",
        session.state_before_last() == Some(revision),
    )?;
    session.redo();
    told("the state saved again", !session.is_modified())?;
    session.mark_unsaved();
    told("marked not saved", session.is_modified())
}

/// Runs `command` on `session`: whether it was applied, or the property it
/// broke.
fn step(session: &mut Session, command: &Command) -> Result<bool, String> {
    // LG7: the core refuses a text in a third language before the session is
    // asked, and a list made again refuses it itself.
    let languages = EditLanguages::of(session.document(), "en");
    if command
        .edit_language(session.document(), &languages)
        .is_err()
    {
        return Ok(false);
    }
    let before = session.document().clone();
    let was = counts(session);
    let record = match session.run(command, "en") {
        Ok(Some(record)) => record,
        unchanged => {
            if *session.document() != before {
                return Err(format!("S1: {unchanged:?}, and the case changed"));
            }
            let now = counts(session);
            return if now == was {
                Ok(false)
            } else {
                Err(format!("S1: {unchanged:?}, and {was:?} became {now:?}"))
            };
        }
    };
    let now = counts(session);
    if now.revision != was.revision + 1 || record.revision != now.revision {
        return Err(format!("S2: revision {} after {was:?}", record.revision));
    }
    if (now.undo, now.redo, now.records) != (Some(now.revision), None, was.records + 1) {
        return Err(format!("S2: {now:?} after {was:?}"));
    }
    let changes = sacm::compare::changes(&before, session.document());
    let ids = |ids: &[sacm::model::ElementId]| sorted(ids.iter().map(|id| id.as_str().to_owned()));
    for (what, said, found) in [
        ("created", &record.created, ids(changes.created_ids())),
        ("changed", &record.changed, ids(changes.changed_ids())),
        ("deleted", &record.deleted, ids(changes.deleted_ids())),
    ] {
        let said = sorted(said.iter().cloned());
        if said != found {
            return Err(format!("S2: {what} says {said:?}, and it is {found:?}"));
        }
    }
    let inside = |document: &Document, ids: &[sacm::model::ElementId]| {
        ids.iter()
            .find(|id| pattern_package_id(document, id.as_str()).is_some())
            .map(|id| id.as_str().to_owned())
    };
    let uses = matches!(
        command,
        Command::UsePattern { .. } | Command::RemovePattern { .. } | Command::Instantiate { .. }
    );
    let touched = inside(session.document(), changes.created_ids())
        .or_else(|| inside(session.document(), changes.changed_ids()))
        .or_else(|| inside(&before, changes.changed_ids()))
        .or_else(|| inside(&before, changes.deleted_ids()));
    if let (false, Some(id)) = (uses, touched) {
        return Err(format!("S6: {id}, inside a pattern's copy, was changed"));
    }
    let written = xmi::write(session.document(), &WriteOptions::default())
        .map_err(|error| format!("S3: not written: {error:?}"))?;
    let back = read(written.as_bytes()).map_err(|error| format!("S3: not read: {error}"))?;
    if back != *session.document() {
        return Err(format!(
            "S3: another case is read: {:?}",
            sacm::compare::semantic_compare(session.document(), &back)
        ));
    }
    let after = session.document().clone();
    let undone = session.undo().map(|record| record.revision);
    if undone != Some(now.revision + 1) || *session.document() != before {
        return Err("S4: undo gives another case".to_owned());
    }
    let redone = session.redo().map(|record| record.revision);
    if redone != Some(now.revision + 2) || *session.document() != after {
        return Err("S4: redo gives another case".to_owned());
    }
    history(session, &record, was.state)?;
    Ok(true)
}

/// Runs `commands` from `start`: the property broken, if any.
fn run(start: &Document, commands: &[Command]) -> Result<(), String> {
    let mut session = Session::unbounded(start.clone(), OPENED);
    for command in commands {
        step(&mut session, command)?;
    }
    whole(start, session)
}

/// The command's name, as a list writes it.
fn kind(command: &Command) -> String {
    serde_json::to_value(command)
        .ok()
        .and_then(|value| value["command"].as_str().map(str::to_owned))
        .unwrap_or_default()
}

/// S5, and S4 of the whole sequence.
fn whole(start: &Document, mut session: Session) -> Result<(), String> {
    let steps: Vec<Step> = session.steps();
    match Session::replayed(start.clone(), 0, &steps, "en") {
        Ok(again) if again.document() == session.document() && again.steps() == steps => {}
        Ok(_) => return Err("S5: made again, another case".to_owned()),
        Err(refused) => return Err(format!("S5: not made again: {refused:?}")),
    }
    while session.undo().is_some() {}
    if session.document() != start {
        return Err("S4: all undone, not the case as opened".to_owned());
    }
    Ok(())
}

/// The commands of `seed`, each made for the case the ones before it left;
/// those applied; and what they broke.
fn sequence(seed: u64) -> (&'static str, Vec<Command>, Vec<Command>, Result<(), String>) {
    let mut choices = Choices(seed);
    let name = SAMPLES[choices.below(SAMPLES.len())];
    let start = sample(name);
    let mut session = Session::unbounded(start.clone(), OPENED);
    let (mut commands, mut applied) = (Vec::new(), Vec::new());
    while commands.len() < COMMANDS {
        let command = command(&Names::of(session.document()), &mut choices);
        commands.push(command.clone());
        match step(&mut session, &command) {
            Ok(true) => applied.push(command),
            Ok(false) => {}
            Err(broken) => return (name, commands, applied, Err(broken)),
        }
    }
    let result = whole(&start, session);
    (name, commands, applied, result)
}

/// `commands` without each that is not needed to break what `broken` names.
fn cut_down(start: &Document, mut commands: Vec<Command>, broken: &str) -> Vec<Command> {
    let property = broken.split(':').next().unwrap_or_default();
    let mut at = commands.len();
    while at > 0 {
        at -= 1;
        let mut fewer = commands.clone();
        fewer.remove(at);
        if run(start, &fewer).is_err_and(|broken| broken.starts_with(property)) {
            commands = fewer;
        }
    }
    commands
}

fn seeds() -> std::ops::Range<u64> {
    let Ok(asked) = std::env::var("AF_PROPERTY_SEEDS") else {
        return SEEDS;
    };
    let number = |text: &str| {
        text.parse::<u64>()
            .unwrap_or_else(|_| panic!("AF_PROPERTY_SEEDS: {asked}: a number, or two as 0..500"))
    };
    match asked.split_once("..") {
        Some((from, to)) => number(from)..number(to),
        None => number(&asked)..number(&asked) + 1,
    }
}

#[test]
fn every_sequence_of_commands_keeps_what_must_hold() {
    let mut broken = Vec::new();
    let mut applied = 0;
    let mut tried = 0;
    let mut kinds = std::collections::BTreeMap::<String, usize>::new();
    for seed in seeds() {
        let (name, commands, made, result) = sequence(seed);
        tried += commands.len();
        for command in &made {
            *kinds.entry(kind(command)).or_insert(0) += 1;
        }
        match result {
            Ok(()) => applied += made.len(),
            Err(what) => {
                let commands = cut_down(&sample(name), commands, &what);
                let listed = serde_json::to_string_pretty(&commands).unwrap_or_default();
                broken.push(format!("seed {seed}, {name}: {what}\n{listed}"));
            }
        }
    }
    println!("{applied} of {tried} commands applied, by kind: {kinds:?}");
    assert!(broken.is_empty(), "{}", broken.join("\n\n"));
    // Both ways are tried: a generator whose every command is refused, or
    // none, would hold S1 or S2 of nothing.
    assert!(applied * 5 > tried, "{applied} of {tried} applied");
    assert!(applied < tried, "none refused");
}
