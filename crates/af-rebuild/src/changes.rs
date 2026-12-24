//! Step 3 of the plan (`docs/roadmap/rebuild-testing.md`, "Changing, not
//! only building"): every element of a case changed by one edit, and then
//! changed back by the opposite edit, as a user would by hand, never by
//! Undo, which returns to a copy of the case and shows nothing of the edit.
//!
//! What is held of each, by meaning ([`crate::meaning`]):
//!
//! - **Alone:** the edit changed what it names, and what the mapping record
//!   says changes with it, and nothing else.
//! - **Back:** the opposite edit gives the case there was, but for what the
//!   record says the first one took.
//! - **Told:** what a removal lists beforehand is what goes, and a place a
//!   move or a connection offers is one it can be made to, each refusal the
//!   one said beforehand.
//!
//! Each rule for what else may change names its row of
//! `docs/standards/sacm-gsn-mapping.md`.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use af_gsn::ElementKind;
use af_gsn::commands::{self, AcpKind, Refusal, TextField};
use af_gsn::view::{self, Edge, EdgeKind, MultiplicityKind, Node, NodeKind, View};
use af_registers::edit::ArtifactField;
use af_registers::evidence;
use af_session::{ChangeRecord, Command, RunError, Session};
use sacm::model::Document;

use crate::meaning::{self, Difference};
use crate::texts::{self, ENGLISH};

/// What is held of an edit.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Held {
    Alone,
    Back,
    Told,
}

/// An edit that broke one of them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Broken {
    /// The kind of edit, as [`Changed::made`] counts it.
    pub edit: &'static str,
    /// What it was made on, by the case's ids.
    pub on: String,
    pub held: Held,
    /// What differs, each construct with its code, or a refusal's code.
    pub what: Vec<String>,
}

/// What came of changing the elements of a case.
#[derive(Clone, Debug, Default)]
pub struct Changed {
    /// How many edits of each kind were made.
    pub made: BTreeMap<&'static str, usize>,
    /// How many of each kind were refused, by code: what may be made is
    /// step 1's to judge.
    pub refused: BTreeMap<(&'static str, String), usize>,
    /// How many of each kind were made and have no opposite, by the code
    /// refusing it.
    pub one_way: BTreeMap<(&'static str, String), usize>,
    pub broken: Vec<Broken>,
}

impl Changed {
    /// What came of every part of a case.
    pub fn together(parts: impl IntoIterator<Item = Changed>) -> Self {
        let mut all = Self::default();
        for part in parts {
            for (kind, count) in part.made {
                *all.made.entry(kind).or_default() += count;
            }
            for (kind, count) in part.refused {
                *all.refused.entry(kind).or_default() += count;
            }
            for (kind, count) in part.one_way {
                *all.one_way.entry(kind).or_default() += count;
            }
            all.broken.extend(part.broken);
        }
        all.broken
            .sort_by(|a, b| (a.edit, &a.on, a.held).cmp(&(b.edit, &b.on, b.held)));
        all
    }
}

/// Why the opposite of an edit is refused where the editor made the edit:
/// the kind, the code and the reason. Any other is broken. A node at the top
/// level comes back by a line (`line`).
pub const ONE_WAY: &[(&str, &str, &str)] = &[
    (
        "line",
        "AF-EDIT-002",
        "the line joined an element whose GSN type is not known: a fault of the file",
    ),
    (
        "line",
        "AF-EDIT-003",
        "the line ran from a Strategy to a Solution: a fault of the file",
    ),
    (
        "line",
        "AF-EDIT-018",
        "the line closed a circle: a fault of the file",
    ),
    (
        "line",
        "AF-EDIT-019",
        "the parent has another away element citing the same element (W48)",
    ),
    (
        "line",
        "AF-EDIT-020",
        "the line joined two modules, which only a move makes (W48, W105)",
    ),
    (
        "line",
        "AF-EDIT-055",
        "a ball on the element's one other line (W47, W55)",
    ),
    (
        "line",
        "AF-EDIT-079",
        "a contract module: the away element is removed and added again (W74, #1629)",
    ),
    (
        "line",
        "AF-EDIT-114",
        "an alternative of a choice, which takes only new Goals (W84)",
    ),
    (
        "parent",
        "AF-EDIT-003",
        "it was a Solution under a Strategy: a fault of the file",
    ),
    (
        "parent",
        "AF-EDIT-018",
        "it stood in a circle: a fault of the file",
    ),
    (
        "parent",
        "AF-EDIT-020",
        "its parent is in another module (W22, W105)",
    ),
    (
        "parent",
        "AF-EDIT-114",
        "an alternative of a choice, which takes only new Goals (W84)",
    ),
    (
        "mark",
        "AF-EDIT-022",
        "an undeveloped mark on a supported Goal: a fault of the file, cleared (W26)",
    ),
    (
        "mark",
        "AF-EDIT-070",
        "a public mark on an away element: a fault of the file, cleared (W67)",
    ),
    (
        "mark",
        "AF-EDIT-118",
        "a defeat with no challenge: a fault of the file, cleared (W88)",
    ),
];

const TEXT: &str = "Changed by the test.";
/// How many places of each node are tried, of those a large case has.
const PLACES: usize = 8;

struct Changer<'a> {
    case: &'a Document,
    drawn: View,
    same: HashMap<String, String>,
    found: Changed,
}

/// Changes elements of `case`, one at a time and each on the case as it
/// was, and changes each back: those of `part` of `parts`, so that a large
/// case is shared out between threads.
pub fn change_each(case: &Document, part: usize, parts: usize) -> Changed {
    let mut changer = Changer {
        case,
        drawn: view::view(case, ENGLISH),
        same: crate::gestures::itself(case),
        found: Changed::default(),
    };
    let mine = |index: usize| index % parts.max(1) == part;
    let nodes = changer.drawn.nodes.clone();
    let edges = changer.drawn.edges.clone();
    for (index, node) in nodes.iter().enumerate().filter(|(index, _)| mine(*index)) {
        changer.texts(node);
        changer.marks(node);
        changer.add(node, index);
        changer.challenge(node);
        changer.parent(node);
        changer.top(node);
        changer.module(node, index);
        changer.remove(node);
        changer.told_places(node, index);
    }
    for (_, edge) in edges.iter().enumerate().filter(|(index, _)| mine(*index)) {
        changer.line(edge);
        changer.ball(edge);
        changer.acp(edge);
    }
    let pieces = evidence::evidence(case, &changer.drawn, ENGLISH);
    for (_, piece) in pieces.iter().enumerate().filter(|(index, _)| mine(*index)) {
        changer.evidence(piece);
    }
    changer.found
}

fn code(error: RunError) -> String {
    match error {
        RunError::Refused(code) => code.to_owned(),
        RunError::Edit(error) => format!("libSACM: {error}"),
        RunError::NotRunnable => "not runnable".to_owned(),
    }
}

/// Whether `construct` names one of `ids`.
fn names(construct: &str, ids: &BTreeSet<String>) -> bool {
    construct
        .split([' ', '>'])
        .skip(1)
        .any(|word| ids.contains(word))
}

type Accepts<'f> = &'f dyn Fn(&Difference) -> bool;
/// The edits back, by the case as the edit left it and its change record.
type Back<'f> = &'f dyn Fn(&Document, &ChangeRecord) -> Vec<Command>;

impl Changer<'_> {
    fn differences(&self, now: &Document) -> Vec<Difference> {
        meaning::compare(self.case, now, &self.same)
    }

    /// Makes `there`, holds that only what `allowed` accepts changed, then
    /// makes the edits `back` gives, and holds that the case is as it was
    /// but for what `taken` accepts.
    fn there_and_back(
        &mut self,
        edit: &'static str,
        on: &str,
        there: &Command,
        allowed: &dyn Fn(&Difference, &ChangeRecord) -> bool,
        back: Back<'_>,
        taken: Accepts<'_>,
    ) {
        let mut session = Session::unbounded(self.case.clone(), 1);
        let record = match session.run(there, ENGLISH) {
            Err(error) => {
                *self.found.refused.entry((edit, code(error))).or_default() += 1;
                return;
            }
            Ok(None) => return,
            Ok(Some(record)) => record,
        };
        *self.found.made.entry(edit).or_default() += 1;
        let other = self.differences(session.document());
        self.judge(edit, on, Held::Alone, other, &|d| allowed(d, &record));
        for command in back(session.document(), &record) {
            if let Err(error) = session.run(&command, ENGLISH) {
                let code = code(error);
                // Back from the top level by Connect, as a line is drawn.
                let kind = if edit == "top" { "line" } else { edit };
                if ONE_WAY
                    .iter()
                    .any(|(listed, known, _)| (*listed, *known) == (kind, &code))
                {
                    *self.found.one_way.entry((kind, code)).or_default() += 1;
                } else {
                    self.broken(edit, on, Held::Back, vec![format!("refused {code}")]);
                }
                return;
            }
        }
        let left = self.differences(session.document());
        self.judge(edit, on, Held::Back, left, taken);
    }

    fn broken(&mut self, edit: &'static str, on: &str, held: Held, what: Vec<String>) {
        self.found.broken.push(Broken {
            edit,
            on: on.to_owned(),
            held,
            what,
        });
    }

    fn judge(
        &mut self,
        edit: &'static str,
        on: &str,
        held: Held,
        differences: Vec<Difference>,
        accepted: Accepts<'_>,
    ) {
        let what: BTreeSet<String> = differences
            .into_iter()
            .filter(|difference| !accepted(difference))
            .map(|difference| {
                format!(
                    "{} {}: {}",
                    difference.construct, difference.code, difference.detail
                )
            })
            .collect();
        if !what.is_empty() {
            self.broken(edit, on, held, what.into_iter().collect());
        }
    }

    /// `id`, and the away elements citing it, which show its texts (R20).
    fn shown_by(&self, id: &str) -> BTreeSet<String> {
        self.drawn
            .nodes
            .iter()
            .filter(|node| node.id == id || node.away.as_ref().is_some_and(|away| away.cites == id))
            .map(|node| node.id.clone())
            .collect()
    }

    fn texts(&mut self, node: &Node) {
        let id = node.id.clone();
        let Some(element) = self.case.get(&id) else {
            return;
        };
        let (name, statement) = (texts::name(element), texts::statement(element));
        let set = |field, text: &str, language: &str| Command::SetText {
            element: id.clone(),
            field,
            text: text.to_owned(),
            language: language.to_owned(),
        };
        let shown = self.shown_by(&id);
        let mut edits = vec![(
            TextField::Identifier,
            "identifier".to_owned(),
            node.identifier.clone(),
            ENGLISH.to_owned(),
        )];
        if let Some((language, text)) = name {
            edits.push((TextField::Name, "name".to_owned(), text, language));
        }
        for (language, held) in statement {
            // Two texts of one language: no one edit writes both.
            let [text] = held.as_slice() else {
                continue;
            };
            edits.push((
                TextField::Statement,
                format!("statement@{}", texts::language_key(&language)),
                text.clone(),
                language,
            ));
        }
        for (field, word, was, language) in edits {
            self.there_and_back(
                "text",
                &format!("{word} {id}"),
                &set(field, TEXT, &language),
                &|d, _| {
                    let what = d.construct.split(' ').next().unwrap_or_default();
                    (what == word && names(&d.construct, &shown))
                        // A choice's bounds are read from its label (W84).
                        || (what == "choice" && names(&d.construct, &shown))
                        // Evidence that shares a location names the others by
                        // their identifiers (EV8).
                        || (what == "citers" && field == TextField::Identifier)
                },
                &|_, _| vec![set(field, &was, &language)],
                &|_| false,
            );
        }
    }

    fn marks(&mut self, node: &Node) {
        let id = node.id.clone();
        let marks = [
            ("undeveloped", node.undeveloped),
            ("public", node.public),
            ("defeated", node.defeated),
        ];
        // An interface publishes what an away element cites (R26).
        let publishes = format!(
            " publishes {}",
            node.away.as_ref().map_or(&id, |away| &away.cites)
        );
        let contract = format!("supported by contract {id}");
        for (word, is) in marks {
            let set = |to: bool| match word {
                "undeveloped" => Command::SetUndeveloped {
                    element: id.clone(),
                    undeveloped: to,
                },
                "public" => Command::SetPublic {
                    element: id.clone(),
                    public: to,
                    module: None,
                },
                _ => Command::SetDefeated {
                    at: id.clone(),
                    line: None,
                    defeated: to,
                },
            };
            let construct = format!("{word} {id}");
            // Undeveloped and supported by contract exclude each other (W26).
            let excluded = |d: &Difference| word == "undeveloped" && d.construct == contract;
            self.there_and_back(
                "mark",
                &construct,
                &set(!is),
                &|d, _| {
                    d.construct == construct
                        || excluded(d)
                        // The first public mark makes the interface (W67).
                        || (word == "public"
                            && (d.construct.ends_with(&publishes)
                                || d.construct.starts_with("interface name ")))
                },
                &|_, _| vec![set(is)],
                &excluded,
            );
        }
    }

    /// An element added under the node, and removed: each node takes two of
    /// the six kinds, so that each kind goes under every kind of parent.
    fn add(&mut self, node: &Node, index: usize) {
        const KINDS: [ElementKind; 6] = [
            ElementKind::Goal,
            ElementKind::Strategy,
            ElementKind::Solution,
            ElementKind::Context,
            ElementKind::Assumption,
            ElementKind::Justification,
        ];
        // Support develops an undeveloped Goal, and its removal leaves it so
        // (W11, W18).
        let develops = format!("undeveloped {}", node.id);
        for kind in [KINDS[index % 3], KINDS[3 + index % 3]] {
            self.there_and_back(
                "add",
                &format!("{kind:?} under {}", node.id),
                &Command::Add {
                    parent: Some(node.id.clone()),
                    kind,
                    package: None,
                },
                &|d, record| extra(d, record) || d.construct == develops,
                &|now, record| removal_of(now, record),
                &|d| d.construct == develops,
            );
        }
    }

    /// A counter goal, and its removal.
    fn challenge(&mut self, node: &Node) {
        self.there_and_back(
            "challenge",
            &format!("node {}", node.id),
            &Command::Challenge {
                at: node.id.clone(),
                line: None,
                kind: ElementKind::Goal,
            },
            &|d, record| extra(d, record),
            &|now, record| removal_of(now, record),
            &|_| false,
        );
    }

    /// The nodes drawn under `id`, itself first, the ACP descriptions on
    /// their lines among them.
    fn under(&self, id: &str) -> BTreeSet<String> {
        let mut found = BTreeSet::from([id.to_owned()]);
        let mut next = vec![id.to_owned()];
        while let Some(at) = next.pop() {
            let lines: Vec<&Edge> = self
                .drawn
                .edges
                .iter()
                .filter(|edge| edge.from == at || (edge.to == at && !edge.to_relationship))
                .collect();
            let acps = self
                .drawn
                .acps
                .iter()
                .filter(|acp| {
                    lines
                        .iter()
                        .any(|line| line.relationship == acp.relationship)
                })
                .map(|acp| acp.claim.clone());
            let below = lines.iter().filter_map(|edge| match edge.kind {
                EdgeKind::Challenge if edge.to == at => Some(edge.from.clone()),
                EdgeKind::SupportedBy | EdgeKind::InContextOf if edge.from == at => {
                    Some(edge.to.clone())
                }
                _ => None,
            });
            let challenges = self
                .drawn
                .edges
                .iter()
                .filter(|edge| {
                    edge.to_relationship && lines.iter().any(|line| line.relationship == edge.to)
                })
                .map(|edge| edge.from.clone());
            for id in below.chain(acps).chain(challenges).collect::<Vec<_>>() {
                if found.insert(id.clone()) {
                    next.push(id);
                }
            }
        }
        found
    }

    /// The one line `id` is drawn under, as the arrow leaves its parent.
    fn one_line(&self, id: &str) -> Option<Edge> {
        let mut lines = self.drawn.edges.iter().filter(|edge| {
            edge.to == id
                && !edge.to_relationship
                && matches!(edge.kind, EdgeKind::SupportedBy | EdgeKind::InContextOf)
        });
        let line = lines.next()?;
        lines.next().is_none().then(|| line.clone())
    }

    /// The node under another parent, and under its own again.
    fn parent(&mut self, node: &Node) {
        let id = node.id.clone();
        let Some(line) = self.one_line(&id) else {
            return;
        };
        let under = self.under(&id);
        let Some(other) = self
            .drawn
            .nodes
            .iter()
            .find(|other| {
                matches!(other.kind, NodeKind::Goal | NodeKind::Strategy)
                    && other.id != line.from
                    && !under.contains(&other.id)
                    && other.module == node.module
                    && other.away.is_none()
            })
            .map(|other| other.id.clone())
        else {
            return;
        };
        let was = format!("line {} {}>{id}", line.relationship, line.from);
        let now = format!("extra line {other}>{id}");
        let to = |to: &str| Command::Move {
            element: id.clone(),
            to: Some(to.to_owned()),
        };
        // Support develops an undeveloped Goal and never undoes it (W24,
        // W18); the parent it left may have been marked undeveloped and
        // supported both, a fault of the file.
        let developed = [
            format!("undeveloped {other}"),
            format!("undeveloped {}", line.from),
        ];
        let drawn = self.drawn.clone();
        let on_line = OnLine::of(&drawn, &line);
        self.there_and_back(
            "parent",
            &format!("{was} to {other}"),
            &to(&other),
            &|d, _| {
                d.construct == was
                    || d.construct == now
                    || d.construct == developed[0]
                    || on_line.takes(d)
            },
            &|_, _| vec![to(&line.from)],
            &|d| developed.contains(&d.construct) || (d.construct != was && on_line.takes(d)),
        );
    }

    /// The node at the top level, and under its parent again.
    fn top(&mut self, node: &Node) {
        let id = node.id.clone();
        let Some(line) = self.one_line(&id) else {
            return;
        };
        let was = format!("line {} {}>{id}", line.relationship, line.from);
        let developed = format!("undeveloped {}", line.from);
        let drawn = self.drawn.clone();
        let on_line = OnLine::of(&drawn, &line);
        self.there_and_back(
            "top",
            &was,
            &Command::Move {
                element: id.clone(),
                to: None,
            },
            &|d, _| on_line.takes(d),
            &|_, _| {
                vec![Command::Connect {
                    element: id.clone(),
                    to: line.from.clone(),
                    as_context: Some(line.kind == EdgeKind::InContextOf),
                }]
            },
            &|d| d.construct == developed || (d.construct != was && on_line.takes(d)),
        );
    }

    /// The node in two other modules, and in its own again.
    fn module(&mut self, node: &Node, index: usize) {
        let Some(own) = node.module.clone() else {
            return;
        };
        let modules: BTreeSet<String> = self
            .drawn
            .nodes
            .iter()
            .filter_map(|other| other.module.clone())
            .filter(|module| *module != own)
            .collect();
        let modules: Vec<String> = modules.into_iter().collect();
        let under = self.under(&node.id);
        for at in 0..modules.len().min(2) {
            let module = modules[(index + at) % modules.len()].clone();
            // What stood in the other module already, under the node, comes
            // back with it: a move takes what is under it (W105).
            let there: BTreeSet<String> = self
                .drawn
                .nodes
                .iter()
                .chain(&self.drawn.descriptions)
                .filter(|other| {
                    under.contains(&other.id) && other.module.as_deref() == Some(module.as_str())
                })
                .map(|other| other.id.clone())
                .collect();
            let to = |module: &str| Command::MoveToModule {
                element: node.id.clone(),
                module: module.to_owned(),
            };
            self.there_and_back(
                "module",
                &format!("node {} from {own} to {module}", node.id),
                &to(&module),
                &|d, _| d.construct.starts_with("module ") && names(&d.construct, &under),
                &|_, _| vec![to(&own)],
                &|d| d.construct.starts_with("module ") && names(&d.construct, &there),
            );
        }
    }

    /// The node removed: what goes is what the editor lists beforehand
    /// (W18, W19), and what else differs names something that went.
    fn remove(&mut self, node: &Node) {
        let id = node.id.clone();
        let listed = match commands::removal(self.case, &self.drawn, &id) {
            Ok(listed) => listed,
            Err(refusal) => {
                self.told(
                    "remove",
                    &id,
                    Some(refusal),
                    &Command::Remove {
                        element: id.clone(),
                    },
                );
                return;
            }
        };
        let mut gone: BTreeSet<String> = listed.nodes.iter().cloned().collect();
        gone.extend(listed.interfaces.iter().cloned());
        gone.extend(listed.acps.iter().map(|(_, claim)| claim.clone()));
        let mut session = Session::unbounded(self.case.clone(), 1);
        if let Err(error) = session.run(
            &Command::Remove {
                element: id.clone(),
            },
            ENGLISH,
        ) {
            let what = vec![format!("offered, refused {}", code(error))];
            self.broken("remove", &id, Held::Told, what);
            return;
        }
        *self.found.made.entry("remove").or_default() += 1;
        let now = view::view(session.document(), ENGLISH);
        let still: BTreeSet<&str> = now
            .nodes
            .iter()
            .chain(&now.descriptions)
            .map(|node| node.id.as_str())
            .collect();
        let untold: Vec<String> = self
            .drawn
            .nodes
            .iter()
            .chain(&self.drawn.descriptions)
            .filter(|node| still.contains(node.id.as_str()) == listed.nodes.contains(&node.id))
            .map(|node| {
                if listed.nodes.contains(&node.id) {
                    format!("{} listed, and stays", node.id)
                } else {
                    format!("{} goes, and is not listed", node.id)
                }
            })
            .collect();
        if !untold.is_empty() {
            self.broken("remove", &id, Held::Told, untold);
        }
        let differences = self.differences(session.document());
        // An interface publishes what an away element that went cites (R26).
        gone.extend(
            self.drawn
                .nodes
                .iter()
                .filter(|node| listed.nodes.contains(&node.id))
                .filter_map(|node| node.away.as_ref().map(|away| away.cites.clone())),
        );
        // The one line left to an element draws its ball (R18).
        let left: Vec<String> = self
            .drawn
            .edges
            .iter()
            .filter(|edge| gone.contains(&edge.from))
            .map(|edge| format!(">{}", edge.to))
            .collect();
        self.judge("remove", &id, Held::Alone, differences, &|d| {
            names(&d.construct, &gone)
                // Evidence that shared a location with it (EV8).
                || d.construct.starts_with("citers ")
                || (d.construct.starts_with("multiplicity ")
                    && left.iter().any(|end| d.construct.ends_with(end)))
        });
    }

    /// The places a move and a connection offer, and refuse: each made, and
    /// refused with the code said beforehand.
    fn told_places(&mut self, node: &Node, index: usize) {
        let id = &node.id;
        let nodes = self.drawn.nodes.len();
        // Spread over the case, another set for each node.
        let step = nodes.div_ceil(PLACES).max(1);
        let tried = |at: usize| at % step == index % step;
        let to = |to: Option<&str>| Command::Move {
            element: id.clone(),
            to: to.map(str::to_owned),
        };
        match commands::move_targets(self.case, &self.drawn, id) {
            Err(refusal) => self.told("move", id, Some(refusal), &to(None)),
            Ok(targets) => {
                self.told(
                    "move",
                    &format!("{id} to the top"),
                    targets.canvas,
                    &to(None),
                );
                for (_, target) in targets
                    .nodes
                    .into_iter()
                    .enumerate()
                    .filter(|(at, _)| tried(*at))
                {
                    let command = to(Some(&target.node));
                    let on = format!("{id} to {}", target.node);
                    self.told("move", &on, target.refusal, &command);
                }
            }
        }
        if let Ok(targets) = commands::connect_targets(self.case, &self.drawn, id) {
            for (_, target) in targets
                .nodes
                .into_iter()
                .enumerate()
                .filter(|(at, _)| tried(*at))
            {
                let command = Command::Connect {
                    element: id.clone(),
                    to: target.node.clone(),
                    as_context: Some(target.context && !target.support),
                };
                let on = format!("{id} to {}", target.node);
                self.told("connect", &on, target.refusal, &command);
            }
        }
    }

    /// Holds that `command` is refused as `said` beforehand, or made.
    fn told(&mut self, edit: &'static str, on: &str, said: Option<Refusal>, command: &Command) {
        let mut session = Session::unbounded(self.case.clone(), 1);
        let got = session.run(command, ENGLISH).err().map(code);
        let said = said.map(|refusal| refusal.code().to_owned());
        *self.found.made.entry("told").or_default() += 1;
        if got != said {
            let word = |code: Option<String>| code.unwrap_or_else(|| "made".to_owned());
            let what = vec![format!("said {}, is {}", word(said), word(got))];
            self.broken(edit, on, Held::Told, what);
        }
    }

    /// The line taken away, and drawn again by Connect.
    fn line(&mut self, edge: &Edge) {
        if !matches!(edge.kind, EdgeKind::SupportedBy | EdgeKind::InContextOf) {
            return;
        }
        let was = format!("line {} {}>{}", edge.relationship, edge.from, edge.to);
        // A Context, an Assumption or a Justification joined by support, a
        // fault of the file, comes back as context (W47).
        let repaired = edge.kind == EdgeKind::SupportedBy
            && self.drawn.nodes.iter().any(|node| {
                node.id == edge.to
                    && matches!(
                        node.kind,
                        NodeKind::Context | NodeKind::Assumption | NodeKind::Justification
                    )
            });
        let drawn = self.drawn.clone();
        let on_line = OnLine::of(&drawn, edge);
        self.there_and_back(
            "line",
            &was,
            &Command::RemoveLine {
                relationship: edge.relationship.clone(),
                from: edge.from.clone(),
                to: edge.to.clone(),
            },
            &|d, _| on_line.takes(d),
            &|_, _| {
                vec![Command::Connect {
                    element: edge.to.clone(),
                    to: edge.from.clone(),
                    as_context: Some(edge.kind == EdgeKind::InContextOf),
                }]
            },
            &|d| (repaired || d.construct != was) && on_line.takes(d),
        );
    }

    fn ball(&mut self, edge: &Edge) {
        let was = edge.multiplicity.as_ref().map(|ball| ball.kind);
        let set = |multiplicity| Command::SetMultiplicity {
            relationship: edge.relationship.clone(),
            from: edge.from.clone(),
            to: edge.to.clone(),
            multiplicity,
        };
        let now = match was {
            Some(MultiplicityKind::Many) => MultiplicityKind::Optional,
            _ => MultiplicityKind::Many,
        };
        let construct = format!(
            "multiplicity {} {}>{}",
            edge.relationship, edge.from, edge.to
        );
        // A ball marks its element uninstantiated, and taken away leaves the
        // mark; a hollow ball has no label (W55).
        let with_it = [
            format!("uninstantiated {}", edge.to),
            format!("multiplicity label {}", edge.to),
        ];
        self.there_and_back(
            "ball",
            &construct,
            &set(Some(now)),
            &|d, _| d.construct == construct || with_it.contains(&d.construct),
            &|_, _| vec![set(was)],
            &|d| with_it.contains(&d.construct),
        );
    }

    /// An ACP described on the line, and removed.
    fn acp(&mut self, edge: &Edge) {
        if edge.to_relationship {
            return;
        }
        let relationship = edge.relationship.clone();
        self.there_and_back(
            "acp",
            &format!("line {relationship} {}>{}", edge.from, edge.to),
            &Command::AddAcp {
                relationship: relationship.clone(),
                from: edge.from.clone(),
                to: edge.to.clone(),
                kind: AcpKind::Description,
                package_name: "Confidence".to_owned(),
            },
            &|d, record| extra(d, record),
            &|now, record| {
                let drawn = view::view(now, ENGLISH);
                drawn
                    .acps
                    .iter()
                    .filter(|acp| record.created.contains(&acp.claim))
                    .map(|acp| Command::RemoveAcp {
                        relationship: acp.relationship.clone(),
                        claim: acp.claim.clone(),
                        with_argument: true,
                    })
                    .collect()
            },
            &|_| false,
        );
    }

    /// Each location and attribute of a piece of evidence.
    fn evidence(&mut self, piece: &evidence::Evidence) {
        for location in &piece.locations {
            let held = texts::location(self.case, &location.resource);
            let Some((language, values)) = held.into_iter().next() else {
                continue;
            };
            let [was] = values.as_slice() else {
                continue;
            };
            let set = |text: &str| Command::SetEvidenceLocation {
                evidence: piece.id.clone(),
                resource: Some(location.resource.clone()),
                new_package_name: "Evidence".to_owned(),
                text: text.to_owned(),
                language: language.clone(),
            };
            let end = format!(" {}", location.resource);
            self.there_and_back(
                "evidence",
                &format!("location {} {}", piece.id, location.resource),
                &set("https://example.org/changed"),
                &|d, _| d.construct.starts_with("location ") && d.construct.ends_with(&end),
                &|_, _| vec![set(was)],
                &|_| false,
            );
        }
        for artifact in &piece.artifacts {
            let end = format!(" {}", artifact.artifact);
            for (field, was, now) in [
                (ArtifactField::Version, &artifact.version, "99"),
                (ArtifactField::Date, &artifact.date, "2026-12-24"),
                (ArtifactField::Owner, &artifact.owner, "Another team"),
                (ArtifactField::Status, &artifact.status, "Withdrawn"),
            ] {
                let set = |text: &str| Command::SetEvidenceArtifact {
                    evidence: piece.id.clone(),
                    artifact: Some(artifact.artifact.clone()),
                    new_package_name: "Evidence".to_owned(),
                    field,
                    text: text.to_owned(),
                    language: None,
                };
                self.there_and_back(
                    "evidence",
                    &format!("{field:?} {} {}", piece.id, artifact.artifact),
                    &set(now),
                    &|d, _| {
                        // What covers it reads its version too (W106).
                        (d.construct.starts_with("artifact ") && d.construct.ends_with(&end))
                            || d.construct.starts_with("covers ")
                    },
                    &|_, _| vec![set(was.as_deref().unwrap_or_default())],
                    &|_| false,
                );
            }
        }
    }
}

/// Whether a difference is of what the edit of `record` made: an element or
/// a line the case did not have.
fn extra(difference: &Difference, record: &ChangeRecord) -> bool {
    difference.construct.starts_with("extra ")
        && (!difference.construct.starts_with("extra line ")
            || record
                .created
                .iter()
                .any(|id| difference.construct.contains(id.as_str())))
}

/// The removal of the node the edit of `record` made.
fn removal_of(now: &Document, record: &ChangeRecord) -> Vec<Command> {
    view::view(now, ENGLISH)
        .nodes
        .iter()
        .find(|node| record.created.contains(&node.id))
        .map(|node| Command::Remove {
            element: node.id.clone(),
        })
        .into_iter()
        .collect()
}

/// What a line that goes takes with it: its ACPs with their descriptions,
/// its ball with its label, its own description and its challenges' ends
/// (W23, W37); and the ball the element it reached draws on the one line
/// left (R18).
struct OnLine {
    own: BTreeSet<String>,
    ends: [String; 2],
}

impl OnLine {
    fn of(drawn: &View, line: &Edge) -> Self {
        Self {
            own: drawn
                .acps
                .iter()
                .filter(|acp| acp.relationship == line.relationship)
                .map(|acp| acp.claim.clone())
                .chain([line.relationship.clone()])
                .collect(),
            ends: [format!(" {}", line.to), format!(">{}", line.to)],
        }
    }

    fn takes(&self, difference: &Difference) -> bool {
        let construct = &difference.construct;
        names(construct, &self.own)
            || (construct.starts_with("multiplicity ")
                && self.ends.iter().any(|end| construct.ends_with(end)))
    }
}
