//! Step 2 of the plan (`docs/roadmap/rebuild-testing.md`, "The same edits
//! as gestures"): what the browser harness, `ui/e2e/rebuild.spec.ts`, is
//! given to make a sample in the interface, and how what it saved is judged.
//!
//! The interface runs the same core on the same commands, so each command
//! is given by the ids the core's own rebuild made: a gesture that makes
//! an element of another id has issued something else than the command.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use af_gsn::ElementKind;
use af_session::Command;
use sacm::model::Document;
use sacm::xmi::{self, WriteOptions};
use serde::Serialize;

use crate::plan::{Made, Plan, Step};
use crate::{Outcome, command_kind, first_module, meaning, plan, replayed, started, texts, view};

/// What the harness makes a sample from.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Script {
    /// Whether it starts from File ▸ New Pattern… (R24), not New Case.
    pub pattern: bool,
    /// The sample's second language, chosen in File ▸ Add a second
    /// language… before the first text is written in it (LG4).
    pub second: Option<String>,
    /// The one argument package and the one Goal it starts with.
    pub module: String,
    pub goal: String,
    pub steps: Vec<ScriptStep>,
    /// What the plan has no command for, reported by step 1.
    pub unplanned: Vec<String>,
    /// How many edits undo takes back at most.
    pub history: usize,
    /// The case the steps start from, and the one they make, each as Save
    /// writes it.
    pub started: String,
    pub rebuilt: String,
}

/// One command of the plan, by the rebuilt case's ids.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScriptStep {
    /// What it makes or sets, by the sample's ids, as step 1 names it.
    pub construct: String,
    /// The command, its kind as `command`.
    pub command: serde_json::Value,
    pub outcome: ScriptOutcome,
    /// The id of what it made.
    pub made: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "is", rename_all = "camelCase")]
pub enum ScriptOutcome {
    /// Run: one undo step, or none where the case already was so.
    Ran { changed: bool },
    /// Refused by the core with `code`: a construct `gaps.toml` lists.
    Refused { code: String },
    /// Not run, as what it names was not made.
    Blocked { by: String },
}

/// `plan` as the interface lets a user make it, the same case by meaning:
/// the empty canvas offers no Goal where the module has its top goal
/// (#1453, MB2), so another is added under that one and moved to the top
/// level; and the pattern editor declares a parameter once a text uses its
/// token (W79), so each is declared after the pattern's texts.
pub fn by_hand(mut plan: Plan) -> Plan {
    // A pattern's canvas offers a Goal always.
    if plan.pattern {
        let mut declared = BTreeSet::new();
        let (parameters, others): (Vec<Step>, Vec<Step>) =
            plan.steps
                .into_iter()
                .partition(|step| match (&step.command, &step.makes) {
                    (Command::DeclareParameter { .. }, Made::Term(id)) => {
                        declared.insert(id.clone());
                        true
                    }
                    (
                        Command::SetTermText { element, .. }
                        | Command::SetTermCategories { element, .. },
                        _,
                    ) => declared.contains(element),
                    _ => false,
                });
        plan.steps = others;
        plan.steps.extend(parameters);
        return plan;
    }
    let mut tops: HashMap<String, String> = HashMap::new();
    if let (Some(module), Some(goal)) = (&plan.first_module, &plan.adopted) {
        tops.insert(module.clone(), goal.clone());
    }
    let mut steps = Vec::with_capacity(plan.steps.len());
    for mut step in plan.steps {
        let mut moved = None;
        if let Command::Add {
            parent: parent @ None,
            kind: ElementKind::Goal,
            package,
        } = &mut step.command
            && let Some(module) = package.clone()
            && let Made::Node(id) = &step.makes
        {
            if let Some(top) = tops.get(&module) {
                *parent = Some(top.clone());
                *package = None;
                moved = Some(Step {
                    construct: format!("{} at the top level", step.construct),
                    command: Command::Move {
                        element: id.clone(),
                        to: None,
                    },
                    makes: Made::Nothing,
                    draws: None,
                    line: None,
                });
            } else {
                tops.insert(module, id.clone());
            }
        }
        steps.push(step);
        steps.extend(moved);
    }
    plan.steps = steps;
    plan
}

/// The script that makes `sample`, from step 1's own replay of it.
///
/// # Errors
///
/// A case libSACM does not write.
pub fn script(sample: &Document) -> Result<Script, String> {
    let plan = by_hand(plan(sample));
    let (replay, rebuilt) = replayed(&view::view(sample, texts::ENGLISH), &plan);
    let steps = replay
        .log
        .into_iter()
        .map(|logged| {
            Ok(ScriptStep {
                construct: logged.construct,
                command: serde_json::to_value(&logged.command)
                    .map_err(|error| error.to_string())?,
                outcome: match logged.outcome {
                    Outcome::Ran { changed } => ScriptOutcome::Ran { changed },
                    Outcome::Refused(code) => ScriptOutcome::Refused { code },
                    Outcome::Blocked(by) => ScriptOutcome::Blocked { by },
                },
                made: logged.made,
            })
        })
        .collect::<Result<_, String>>()?;
    let new = started(&plan);
    Ok(Script {
        module: first_module(&new.document),
        goal: new.goal,
        pattern: plan.pattern,
        second: plan.second.clone(),
        steps,
        unplanned: plan
            .unplanned
            .iter()
            .map(|unplanned| unplanned.construct.clone())
            .collect(),
        history: af_session::HISTORY,
        started: written(&new.document)?,
        rebuilt: written(&rebuilt)?,
    })
}

pub(crate) fn written(document: &Document) -> Result<String, String> {
    xmi::write(document, &WriteOptions::default()).map_err(|error| error.to_string())
}

/// What making a sample takes.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Takes {
    /// Whether it is a pattern file, made in the pattern editor.
    pub pattern: bool,
    /// The kinds of the commands planned to make it, each once.
    pub commands: BTreeSet<String>,
}

pub fn takes(sample: &Document) -> Takes {
    let plan = by_hand(plan(sample));
    Takes {
        pattern: plan.pattern,
        commands: plan
            .steps
            .iter()
            .map(|step| command_kind(&step.command))
            .collect(),
    }
}

/// Each element of `document` mapped to itself: a comparison of a case with
/// itself after edits that keep every id.
pub(crate) fn itself(document: &Document) -> HashMap<String, String> {
    document
        .elements()
        .map(|element| {
            let id = element.id().as_str().to_owned();
            (id.clone(), id)
        })
        .collect()
}

/// What differs by meaning (RB4) between `expected`, a case of a
/// [`Script`], and `saved`, what the interface saved after the same edits,
/// each element paired with the one of its id: one line for each.
pub fn differences(expected: &Document, saved: &Document) -> Vec<String> {
    let same = itself(expected);
    let mut found: Vec<String> = meaning::compare(expected, saved, &same)
        .into_iter()
        .map(|difference| {
            format!(
                "{} {}: {}",
                difference.construct, difference.code, difference.detail
            )
        })
        .collect();
    // What the comparison has no words for: an element of one case alone.
    let counted = |document: &Document| {
        let mut counts: BTreeMap<String, usize> = BTreeMap::new();
        for element in document.elements() {
            *counts.entry(format!("{:?}", element.kind())).or_default() += 1;
        }
        counts
    };
    let (expected, saved) = (counted(expected), counted(saved));
    for kind in expected.keys().chain(saved.keys()).collect::<BTreeSet<_>>() {
        let (a, b) = (
            expected.get(kind).copied().unwrap_or_default(),
            saved.get(kind).copied().unwrap_or_default(),
        );
        if a != b {
            found.push(format!(
                "elements of kind {kind}: {a} made by the commands, {b} by the gestures"
            ));
        }
    }
    found
}
