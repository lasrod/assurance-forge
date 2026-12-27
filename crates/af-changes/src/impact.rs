//! What a change file affects in a case (WC6, WC7): each report the evidence
//! cites, once, with the Solutions that cite it and what rests on them.

use std::collections::{HashMap, HashSet};

use af_gsn::view::{Edge, EdgeKind, Node, NodeKind, View, referenced_goals};
use af_registers::covers::{Covered, covers, covers_unread, input_key};
use af_registers::evidence::{ArtifactDates, artifacts_of};
use sacm::model::{Document, ElementKind as SacmKind, ReferenceEnd};

use crate::file::ChangeFile;

/// What a change file says of a case.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Impact {
    /// Every report the evidence cites, in the order first cited.
    pub reports: Vec<ReportImpact>,
    /// The evidence that cites no report, by SACM id: nothing can say what it
    /// examined, so of it nothing is known either.
    pub no_report: Vec<String>,
    /// The nodes that rest on something this file does not hold, by SACM id:
    /// evidence that cites a report in another file, or one that is not
    /// there, and an away element of another file. Whatever is said of the
    /// rest, of that nothing is known.
    pub elsewhere: Vec<String>,
    /// The away Solutions that repeat those two in another module: no more
    /// is known of them.
    pub unknown_repeats: Vec<String>,
    /// What rests on those, by SACM id, in document order: as a report's
    /// `rests`.
    pub above_unknown: Vec<String>,
    /// The keys of the file that no report cited as evidence covers: their
    /// change marks nothing, and is to be said, as a misspelt key looks so too.
    pub unused: Vec<String>,
}

/// One report, an `Artifact` cited as evidence.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReportImpact {
    /// Its SACM id.
    pub artifact: String,
    pub name: Option<String>,
    pub name_language: Option<String>,
    pub version: Option<String>,
    pub state: State,
    /// What it covers, one for each key, in the order the case says it; and
    /// first the report itself, when the file names it by a key of its own.
    pub inputs: Vec<InputImpact>,
    /// It covers something this file does not hold too, so what `inputs`
    /// says is not all.
    pub unread: bool,
    /// The Solutions that cite it, by SACM id, in the register's order.
    pub evidence: Vec<String>,
    /// The away Solutions that repeat that evidence in another module.
    pub repeats: Vec<String>,
    /// What rests on those Solutions, by SACM id, in document order: the
    /// goals and strategies above them, and what an answered challenge
    /// leaves standing.
    pub rests: Vec<String>,
    /// The lines between them, in document order.
    pub lines: Vec<Line>,
}

/// One line of the diagram: a relationship through a Strategy draws one to
/// each thing it joins, so its id alone does not say which.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    pub relationship: String,
    pub from: String,
    pub to: String,
}

/// What is to be done with a report.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    /// Something it covers is at another version: a person looks at it again.
    LookAgain,
    /// All it covers is at the version it examined.
    NotAffected,
    /// The case or the file does not say enough to tell.
    NotKnown,
}

/// Something a report covers, compared with the file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InputImpact {
    /// It is the report itself, not something it covers.
    pub itself: bool,
    /// `None` for one without a key, which no file can name.
    pub key: Option<String>,
    pub name: Option<String>,
    pub name_language: Option<String>,
    /// The versions the report examined, as the case has them; for the
    /// report itself, its own.
    pub examined: Vec<String>,
    /// It is covered at a version the case does not say, too or only.
    pub unversioned: bool,
    /// The version the file gives; `None` when it does not name it.
    pub now: Option<String>,
    pub note: Option<String>,
    pub compared: Compared,
}

/// How a version examined compares with the file's, as text (WC6): no rule
/// reads one version as newer than another.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Compared {
    Changed,
    Same,
    NotKnown,
}

/// What `file` affects in `document`, drawn as `view`.
#[must_use]
pub fn impact(document: &Document, view: &View, file: &ChangeFile) -> Impact {
    let argued = argued(view);
    let mut reports: Vec<ReportImpact> = Vec::new();
    let mut at: HashMap<String, usize> = HashMap::new();
    let mut no_report = Vec::new();
    let mut elsewhere = Vec::new();
    for node in &view.nodes {
        if beyond(document, node) {
            elsewhere.push(node.id.clone());
            continue;
        }
        if !is_evidence(document, node, &argued) {
            continue;
        }
        let artifacts = artifacts_of(document, &node.id);
        if cites_unread(document, &node.id) {
            elsewhere.push(node.id.clone());
        } else if artifacts.is_empty() {
            no_report.push(node.id.clone());
        }
        for artifact in artifacts {
            let index = *at.entry(artifact.artifact.clone()).or_insert_with(|| {
                let id = artifact.artifact.as_str();
                let mut inputs = compared(&covers(document, id), file);
                let unread = covers_unread(document, id);
                let state = state(&inputs, unread);
                let own = own(document, &artifact, file);
                let state = match &own {
                    Some(own) if own.compared == Compared::Changed => State::LookAgain,
                    Some(own)
                        if own.compared == Compared::NotKnown && state == State::NotAffected =>
                    {
                        State::NotKnown
                    }
                    _ => state,
                };
                inputs.splice(0..0, own);
                reports.push(ReportImpact {
                    artifact: artifact.artifact.clone(),
                    name: artifact.name.clone(),
                    name_language: artifact.name_language.clone(),
                    version: artifact.version.clone(),
                    state,
                    inputs,
                    unread,
                    evidence: Vec::new(),
                    repeats: Vec::new(),
                    rests: Vec::new(),
                    lines: Vec::new(),
                });
                reports.len() - 1
            });
            reports[index].evidence.push(node.id.clone());
        }
    }
    let above = Above::of(document, view);
    for report in &mut reports {
        (report.rests, report.repeats, report.lines) = above.resting_on(&report.evidence);
    }
    let unknown: Vec<String> = no_report.iter().chain(&elsewhere).cloned().collect();
    let (above_unknown, unknown_repeats, _) = above.resting_on(&unknown);
    let covered: HashSet<&str> = reports
        .iter()
        .flat_map(|report| &report.inputs)
        .filter_map(|input| input.key.as_deref())
        .collect();
    let unused = file
        .inputs
        .iter()
        .filter(|input| !covered.contains(input.key.as_str()))
        .map(|input| input.key.clone())
        .collect();
    Impact {
        reports,
        no_report,
        elsewhere,
        unknown_repeats,
        above_unknown,
        unused,
    }
}

/// The nodes a line of support, or one drawn neutral, reaches, and those
/// that challenge something: what is used as evidence, however it is drawn.
fn argued(view: &View) -> HashSet<&str> {
    view.edges
        .iter()
        .filter_map(|edge| match edge.kind {
            EdgeKind::SupportedBy | EdgeKind::Neutral => Some(edge.to.as_str()),
            EdgeKind::Challenge => Some(edge.from.as_str()),
            EdgeKind::InContextOf => None,
        })
        .collect()
}

/// Whether `node` is evidence: a Solution (V1), or an `ArtifactReference`
/// drawn neutral, as one that is context elsewhere too (R11), that the
/// argument uses as evidence, by a line drawn or not: one whose only
/// challenge is not drawn is neutral with no line (R9, #1755). An away Solution is the one it cites.
fn is_evidence(document: &Document, node: &Node, argued: &HashSet<&str>) -> bool {
    node.away.is_none()
        && node.reference.is_none()
        && (node.kind == NodeKind::Solution
            || node.kind == NodeKind::Neutral
                && (argued.contains(node.id.as_str()) || is_evidence_source(document, &node.id))
                && document
                    .get(&node.id)
                    .is_some_and(|element| element.kind() == SacmKind::ArtifactReference))
}

/// Whether an `AssertedEvidence` of the file names `id` as its source.
fn is_evidence_source(document: &Document, id: &str) -> bool {
    document.elements().any(|element| {
        element.kind() == SacmKind::AssertedEvidence
            && element
                .references(ReferenceEnd::Source)
                .iter()
                .any(|source| source.as_str() == id)
    })
}

/// Whether `node` stands for an element of another file, read or not, whose
/// evidence is there. Of a context or an assumption there is none.
fn beyond(document: &Document, node: &Node) -> bool {
    let argues = matches!(
        node.kind,
        NodeKind::Goal | NodeKind::Strategy | NodeKind::Solution | NodeKind::Neutral
    );
    argues
        && match &node.away {
            Some(away) => away.file.is_some(),
            None => document
                .get(&node.id)
                .is_some_and(|element| !element.hrefs(ReferenceEnd::CitedElement).is_empty()),
        }
}

/// Whether the evidence `id` cites something in another file, or something
/// that is not there. A `Resource` says where a report is, and is none.
fn cites_unread(document: &Document, id: &str) -> bool {
    document.get(id).is_some_and(|element| {
        !element
            .hrefs(ReferenceEnd::ReferencedArtifactElement)
            .is_empty()
            || element
                .references(ReferenceEnd::ReferencedArtifactElement)
                .iter()
                .any(|cited| document.get(cited.as_str()).is_none())
    })
}

/// The report itself as `file` names it, when it has a key of its own there:
/// a document another report covers may be evidence too.
fn own(document: &Document, report: &ArtifactDates, file: &ChangeFile) -> Option<InputImpact> {
    let key = input_key(document.get(&report.artifact)?)?;
    file.inputs.iter().find(|input| input.key == key)?;
    let itself = Covered {
        input: report.artifact.clone(),
        key: Some(key.to_owned()),
        name: report.name.clone(),
        name_language: report.name_language.clone(),
        version: report.version.clone(),
    };
    let mut own = compared(&[itself], file).pop()?;
    own.itself = true;
    Some(own)
}

/// What a report covers, each key once, compared with `file`. A report that
/// examined several versions of one thing, the file's among them, has
/// examined what is proposed.
fn compared(covered: &[Covered], file: &ChangeFile) -> Vec<InputImpact> {
    let mut inputs: Vec<InputImpact> = Vec::new();
    for each in covered {
        let version = each
            .version
            .as_deref()
            .map(str::trim)
            .filter(|version| !version.is_empty());
        let held = inputs
            .iter_mut()
            .find(|input| each.key.is_some() && input.key == each.key);
        if let Some(held) = held {
            held.unversioned |= version.is_none();
            held.examined.extend(version.map(str::to_owned));
            continue;
        }
        let now = file
            .inputs
            .iter()
            .find(|input| each.key.as_deref() == Some(input.key.as_str()));
        inputs.push(InputImpact {
            itself: false,
            key: each.key.clone(),
            name: each.name.clone(),
            name_language: each.name_language.clone(),
            examined: version.map(str::to_owned).into_iter().collect(),
            unversioned: version.is_none(),
            now: now.map(|now| now.version.clone()),
            note: now.and_then(|now| now.note.clone()),
            compared: Compared::NotKnown,
        });
    }
    for input in &mut inputs {
        input.compared = match &input.now {
            Some(now) if input.examined.contains(now) && !input.unversioned => Compared::Same,
            Some(now) if !input.examined.is_empty() && !input.examined.contains(now) => {
                Compared::Changed
            }
            _ => Compared::NotKnown,
        };
    }
    inputs
}

/// One thing changed is enough to look again; not affected only when all of
/// it is known to be the same.
fn state(inputs: &[InputImpact], unread: bool) -> State {
    let any = |compared| inputs.iter().any(|input| input.compared == compared);
    if any(Compared::Changed) {
        State::LookAgain
    } else if inputs.is_empty() || unread || any(Compared::NotKnown) {
        State::NotKnown
    } else {
        State::NotAffected
    }
}

/// One way up from a node.
struct Step<'v> {
    /// The line it goes by, by its place among the view's edges; none from
    /// an element to the one that stands for it.
    by: Option<usize>,
    to: &'v str,
}

/// The ways up from each node of a view, by which what is above rests on it.
struct Above<'v> {
    view: &'v View,
    steps: HashMap<&'v str, Vec<Step<'v>>>,
    defeated: HashSet<&'v str>,
    /// Each node with the relationships whose lines leave it: a Strategy may
    /// be the reasoning of several.
    leaving: HashSet<(&'v str, &'v str)>,
    /// Each node with the relationships whose lines enter it. One that also
    /// leaves a Strategy is an inference it is the reasoning of, and no
    /// context of it, nor a challenge.
    entering: HashSet<(&'v str, &'v str)>,
    strategies: HashSet<&'v str>,
}

impl<'v> Above<'v> {
    fn of(document: &Document, view: &'v View) -> Self {
        let mut steps: HashMap<&str, Vec<Step<'v>>> = HashMap::new();
        let mut step = |from: &'v str, by: Option<usize>, to: &'v str| {
            steps.entry(from).or_default().push(Step { by, to });
        };
        let away: HashSet<&str> = view
            .nodes
            .iter()
            .filter(|node| node.away.is_some() && node.kind == NodeKind::Goal)
            .map(|node| node.id.as_str())
            .collect();
        for (at, edge) in view.edges.iter().enumerate() {
            let carries = match edge.kind {
                // What a neutral line says is not clear: followed, as a goal
                // marked for nothing costs less than one missed.
                EdgeKind::SupportedBy | EdgeKind::Neutral => true,
                // An away goal in context stands in place of a justification
                // (GSN v3 §1:4.3.2), whose argument is in its own module.
                EdgeKind::InContextOf => away.contains(edge.to.as_str()),
                EdgeKind::Challenge => false,
            };
            if carries && !edge.defeated {
                step(&edge.to, Some(at), &edge.from);
            }
        }
        // What a module or contract reference stands for, once for each (V16).
        let mut named: HashMap<&str, Vec<&'v str>> = HashMap::new();
        for node in &view.nodes {
            // An away element is the one it cites, either way: cited in
            // another module, or supported there through a contract.
            if let Some(away) = &node.away {
                step(&away.cites, None, &node.id);
                step(&node.id, None, &away.cites);
            }
            if let Some(reference) = &node.reference {
                let goals = named
                    .entry(&reference.names)
                    .or_insert_with(|| referenced_goals(document, view, &reference.names));
                for goal in goals {
                    step(goal, None, &node.id);
                }
            }
        }
        // The confidence argument of a line: what the line is under rests on
        // it, while it rests on the line.
        let defeated_lines: HashSet<&str> = view
            .edges
            .iter()
            .filter(|edge| edge.defeated)
            .map(|edge| edge.relationship.as_str())
            .collect();
        for acp in &view.acps {
            if !defeated_lines.contains(acp.relationship.as_str()) {
                step(&acp.claim, None, &acp.from);
            }
        }
        let defeated: HashSet<&str> = view
            .nodes
            .iter()
            .filter(|node| node.defeated)
            .map(|node| node.id.as_str())
            .collect();
        // The answer to a challenge: `answer` defeats `doubt`, so what the
        // doubt was about stands only while the answer does. A challenge of
        // a line is about the element above the line.
        let challenges = || {
            view.edges
                .iter()
                .enumerate()
                .filter(|(_, edge)| edge.kind == EdgeKind::Challenge)
        };
        for (_, doubt) in challenges() {
            let answered = |answer: &Edge| {
                !answer.defeated
                    && ((answer.to == doubt.from && defeated.contains(doubt.from.as_str()))
                        || (answer.to == doubt.relationship && doubt.defeated))
            };
            let about: Vec<&str> = if doubt.to_relationship {
                view.edges
                    .iter()
                    .filter(|edge| edge.relationship == doubt.to)
                    .map(|edge| edge.from.as_str())
                    .collect()
            } else {
                vec![doubt.to.as_str()]
            };
            for (at, answer) in challenges().filter(|(_, edge)| answered(edge)) {
                for to in &about {
                    step(&answer.from, Some(at), to);
                }
            }
        }
        Self {
            view,
            steps,
            defeated,
            leaving: view
                .edges
                .iter()
                .map(|edge| (edge.from.as_str(), edge.relationship.as_str()))
                .collect(),
            entering: view
                .edges
                .iter()
                .map(|edge| (edge.to.as_str(), edge.relationship.as_str()))
                .collect(),
            strategies: view
                .nodes
                .iter()
                .filter(|node| node.kind == NodeKind::Strategy)
                .map(|node| node.id.as_str())
                .collect(),
        }
    }

    /// Whether `line`, up from the Strategy `node`, is of another inference
    /// than `below`, the one it was reached by: that one has premises of its
    /// own under the Strategy, and does not rest on this one's.
    fn beside(&self, node: &str, below: Option<&str>, line: &Edge) -> bool {
        below.is_some_and(|below| {
            line.relationship != below && self.leaving.contains(&(node, line.relationship.as_str()))
        })
    }

    /// What rests on `evidence`, the away Solutions that repeat it, and the
    /// lines between, each in document order. What is defeated carries nothing up: the argument
    /// does not rest on it.
    fn resting_on(&self, evidence: &[String]) -> (Vec<String>, Vec<String>, Vec<Line>) {
        let start: HashSet<&str> = evidence.iter().map(String::as_str).collect();
        let mut reached = start.clone();
        let mut lines: HashSet<usize> = HashSet::new();
        // Each node with the inference it was reached by a premise of: a
        // Strategy that is the reasoning of two is gone through once for
        // each. What is in its context, or answers a doubt of it, is of both.
        let mut seen: HashSet<(&str, Option<&str>)> = HashSet::new();
        let mut left: Vec<(&str, Option<&str>)> = start
            .iter()
            .filter(|id| !self.defeated.contains(*id))
            .map(|id| (*id, None))
            .collect();
        while let Some((node, below)) = left.pop() {
            for Step { by, to } in self.steps.get(node).into_iter().flatten() {
                let line = by.map(|at| &self.view.edges[at]);
                if self.defeated.contains(to)
                    || line.is_some_and(|line| self.beside(node, below, line))
                {
                    continue;
                }
                lines.extend(by);
                reached.insert(to);
                let by = line
                    .filter(|line| line.from == *to && self.strategies.contains(to))
                    .map(|line| line.relationship.as_str())
                    .filter(|relationship| self.entering.contains(&(*to, *relationship)));
                if seen.insert((to, by)) {
                    left.push((to, by));
                }
            }
        }
        // An away Solution of the evidence repeats it, and rests on nothing
        // more. Another Solution, or its away one, stands on what answers a
        // doubt of it.
        let repeats = |node: &&Node| {
            node.kind == NodeKind::Solution
                && node
                    .away
                    .as_ref()
                    .is_some_and(|away| start.contains(away.cites.as_str()))
        };
        let found = |node: &&Node| {
            let id = node.id.as_str();
            reached.contains(id) && !start.contains(id)
        };
        let nodes = |which: &dyn Fn(&&Node) -> bool| {
            let nodes = self.view.nodes.iter().filter(found).filter(which);
            nodes.map(|node| node.id.clone()).collect()
        };
        let lines = self
            .view
            .edges
            .iter()
            .enumerate()
            .filter(|(at, _)| lines.contains(at))
            .map(|(_, edge)| Line {
                relationship: edge.relationship.clone(),
                from: edge.from.clone(),
                to: edge.to.clone(),
            })
            .collect();
        (nodes(&|node| !repeats(node)), nodes(&repeats), lines)
    }
}
