//! RB3: the commands that make a sample, derived from the file in the order
//! a user works: the modules, the glossary, then each module's top goals and
//! down each argument, then the public marks, the contract modules, the away elements,
//! the marks on nodes and lines, the ACPs, the evidence's locations and
//! versions and what each report covers, and the case's name; for a pattern
//! file, its description. Each command names the sample's own ids;
//! the replay gives each the id the rebuilt case made for it.

use std::collections::{HashMap, HashSet, VecDeque};

use af_gsn::commands::{AcpKind, TextField};
use af_gsn::pattern::PatternTopic;
use af_gsn::view::{self, Edge, EdgeKind, Node, NodeKind, View};
use af_registers::edit::ArtifactField;
use af_session::Command;
use sacm::model::{
    AssertionDeclaration, Document, ElementId, ElementKind as SacmKind, SacmElement,
};

use crate::texts::{self, ENGLISH};

mod glossary;
mod pattern;

pub use glossary::GLOSSARY_PACKAGE;

/// The ids the replay starts with, for what the new case holds: its root,
/// its one argument package and its one Goal. A `:` is in no SACM id
/// (NCName), so none of them is a sample's.
pub const NEW_CASE: &str = "rebuild:case";
pub const NEW_MODULE: &str = "rebuild:module";
pub const NEW_GOAL: &str = "rebuild:goal";

/// The package name a new resource or artifact's package takes, as the
/// interface words it.
pub const EVIDENCE_PACKAGE: &str = "Evidence";

/// What a step makes that later steps name: the sample's id, given the
/// rebuilt case's once the step has run.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Made {
    Nothing,
    /// A node of the view.
    Node(String),
    /// An argument package or a contract module.
    Module(String),
    /// The interface of a module, made by its first public mark.
    Interface(String),
    /// An ACP's description (R17).
    Description(String),
    Resource(String),
    Artifact(String),
    /// A glossary: a terminology package.
    Glossary(String),
    /// A term of the glossary, or a pattern's parameter.
    Term(String),
    Category(String),
}

/// One command of the plan.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Step {
    /// What it makes or sets, by the sample's ids: stable from one run to
    /// the next, and what `gaps.toml` names (RB6).
    pub construct: String,
    pub command: Command,
    pub makes: Made,
    /// The line the step draws, by its relationship's id and ends in the
    /// sample: when the step is refused, what names that line is not run.
    pub draws: Option<(String, String, String)>,
    /// For a command that names a relationship: its id in the sample and the
    /// ends of the line it names, by which the rebuilt case's relationship is
    /// found.
    pub line: Option<(String, String, String)>,
}

/// Why a construct of the sample has no command in the plan.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Why {
    /// No command the interface issues makes it.
    NoCommand,
    /// The harness does not plan it yet: a limit of the harness, not of the
    /// editor.
    NotPlanned,
}

impl Why {
    pub fn code(self) -> &'static str {
        match self {
            Why::NoCommand => "REBUILD-NO-COMMAND",
            Why::NotPlanned => "REBUILD-NOT-PLANNED",
        }
    }
}

/// A construct of the sample the plan has no command for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unplanned {
    pub construct: String,
    pub why: Why,
    pub detail: String,
}

/// The commands that make a sample, and what they cannot.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Plan {
    /// The sample's root, its first argument package, and the top goal of it
    /// that takes the new case's Goal; `None` when it has none, and the
    /// Goal is removed first.
    pub root: Option<String>,
    pub first_module: Option<String>,
    pub adopted: Option<String>,
    pub steps: Vec<Step>,
    pub unplanned: Vec<Unplanned>,
    /// The nodes below an element not planned, each with that element's
    /// construct: not planned for want of it, and reported there.
    pub consequences: Vec<(String, String)>,
    /// The sample's languages: English and its second, then any others,
    /// which no edit writes (LG2).
    pub second: Option<String>,
    /// Whether the sample is a pattern file (R24): it is then made from File
    /// ▸ New Pattern, not New case.
    pub pattern: bool,
}

/// The argument packages of `document` the plan makes, in document order:
/// not a pattern's copy (TP14), not an interface or a contract module.
pub fn argument_packages(document: &Document) -> Vec<SacmElement<'_>> {
    let patterns: HashSet<String> = af_terms::scope::pattern_packages(document)
        .iter()
        .map(|package| package.id().as_str().to_owned())
        .collect();
    document
        .elements()
        .filter(|element| element.kind() == SacmKind::ArgumentPackage)
        .filter(|element| !view::is_contract_module(*element))
        .filter(|element| {
            let mut at = Some(*element);
            while let Some(here) = at {
                if patterns.contains(here.id().as_str()) {
                    return false;
                }
                at = here.parent();
            }
            true
        })
        .collect()
}

/// The contract modules of `document`, in document order (R30).
pub fn contract_modules(document: &Document) -> Vec<SacmElement<'_>> {
    document
        .elements()
        .filter(|element| view::is_contract_module(*element))
        .collect()
}

/// The argument package a contract module's participant stands for: an
/// interface's, or the package itself.
pub fn participant_package(document: &Document, id: &str) -> String {
    match document.get(id) {
        Some(element) if element.kind() == SacmKind::ArgumentPackageInterface => element
            .implements()
            .map_or_else(|| id.to_owned(), |package| package.as_str().to_owned()),
        _ => id.to_owned(),
    }
}

/// The element a citation stands for, read through citations (R20).
pub fn cited_through(document: &Document, id: &str) -> String {
    let mut at = id.to_owned();
    for _ in 0..16 {
        match document.get(at.as_str()) {
            Some(element) if element.is_citation() => match element.cited_element() {
                Some(cited) => at = cited.as_str().to_owned(),
                None => break,
            },
            _ => break,
        }
    }
    at
}

struct Planner<'a> {
    document: &'a Document,
    /// Whether it is a pattern file (R24), made in the pattern editor.
    pattern: bool,
    view: View,
    plan: Plan,
    planned: HashSet<String>,
    drawn: HashSet<(String, String, String)>,
    aways: VecDeque<(String, Edge)>,
    late: Vec<Edge>,
    /// The module each node added is made in: its parent's (W1).
    placed: HashMap<String, Option<String>>,
    /// Where a direct inference now lives after moving its source (W105).
    moved_lines: HashMap<String, String>,
    /// The nodes made public so far, and the interfaces their marks made.
    made_public: HashSet<String>,
    interfaces_made: HashSet<String>,
    /// The contract modules waiting for a participant's interface.
    deferred: Vec<String>,
}

/// The plan that makes `document` (RB3).
pub fn plan(document: &Document) -> Plan {
    let mut planner = Planner {
        document,
        pattern: af_gsn::pattern::is_pattern(document),
        view: view::view(document, ENGLISH),
        plan: Plan::default(),
        planned: HashSet::new(),
        drawn: HashSet::new(),
        aways: VecDeque::new(),
        late: Vec::new(),
        placed: HashMap::new(),
        moved_lines: HashMap::new(),
        made_public: HashSet::new(),
        interfaces_made: HashSet::new(),
        deferred: Vec::new(),
    };
    planner.plan.pattern = planner.pattern;
    planner.languages();
    planner.modules();
    planner.glossary();
    planner.arguments();
    planner.public();
    planner.contracts();
    planner.away_and_challenges();
    // What the away elements and the challenges made: public once made.
    planner.public_marks();
    // A contract module relating a module whose interface only those made
    // public, and what its away elements cite.
    planner.deferred_contracts();
    planner.away_and_challenges();
    planner.public_marks();
    planner.unreached();
    planner.late_lines();
    planner.line_texts();
    planner.marks();
    planner.acps();
    planner.evidence();
    planner.case();
    planner.pattern_topics();
    planner.pattern_copies();
    planner.plan
}

/// Which piece of evidence makes each Resource, by the piece's index in
/// `wanted`, which holds each piece's Resources, the one it would sooner
/// make first: a piece makes one at most (W45), and as many Resources are
/// made as can be (a maximum matching, by augmenting paths).
fn makers(wanted: &[Vec<String>]) -> HashMap<String, usize> {
    fn give(
        piece: usize,
        wanted: &[Vec<String>],
        makers: &mut HashMap<String, usize>,
        tried: &mut HashSet<String>,
    ) -> bool {
        for resource in &wanted[piece] {
            if !tried.insert(resource.clone()) {
                continue;
            }
            let free = match makers.get(resource).copied() {
                None => true,
                Some(other) => give(other, wanted, makers, tried),
            };
            if free {
                makers.insert(resource.clone(), piece);
                return true;
            }
        }
        false
    }
    let mut makers = HashMap::new();
    for piece in 0..wanted.len() {
        give(piece, wanted, &mut makers, &mut HashSet::new());
    }
    makers
}

fn edge_key(edge: &Edge) -> (String, String, String) {
    (
        edge.relationship.clone(),
        edge.from.clone(),
        edge.to.clone(),
    )
}

impl Planner<'_> {
    fn node(&self, id: &str) -> Option<&Node> {
        self.view.nodes.iter().find(|node| node.id == id)
    }

    fn step(&mut self, construct: String, command: Command, makes: Made) {
        self.plan.steps.push(Step {
            construct,
            command,
            makes,
            draws: None,
            line: None,
        });
    }

    fn unplanned(&mut self, construct: String, why: Why, detail: impl Into<String>) {
        self.plan.unplanned.push(Unplanned {
            construct,
            why,
            detail: detail.into(),
        });
    }

    fn languages(&mut self) {
        let two = af_terms::text::EditLanguages::of(self.document, ENGLISH);
        // The name of a package gives a case no second language (LG4), but is
        // written only in one of the two: the user who named it so chose that
        // language for the session.
        let named = || {
            let packages = self.document.elements().filter(|element| {
                element.kind().is_package()
                    && af_terms::scope::pattern_package_of(self.document, *element).is_none()
            });
            packages
                .filter_map(texts::name)
                .map(|(language, _)| language)
                .find(|language| texts::language_key(language) != ENGLISH)
        };
        self.plan.second = two.second.clone().or_else(named);
        for other in &two.others {
            self.plan.unplanned.push(Unplanned {
                construct: format!("language {other}"),
                why: Why::NoCommand,
                detail: format!(
                    "texts in {other}, a third language: an edit writes English and one other (LG2)"
                ),
            });
        }
    }

    fn modules(&mut self) {
        let packages = argument_packages(self.document);
        self.plan.root = self
            .document
            .roots()
            .next()
            .map(|root| root.id().as_str().to_owned());
        let first = packages
            .iter()
            .find(|package| {
                package
                    .parent()
                    .is_none_or(|parent| parent.kind() != SacmKind::ArgumentPackage)
            })
            .map(|package| package.id().as_str().to_owned());
        self.plan.first_module.clone_from(&first);
        // The first package's first top goal takes the new case's Goal; with
        // none, the Goal goes, so that the package may hold modules (W57).
        self.plan.adopted = first.as_deref().and_then(|first| {
            self.roots(first).into_iter().find(|id| {
                self.node(id)
                    .is_some_and(|node| node.kind == NodeKind::Goal)
            })
        });
        if self.plan.adopted.is_none() {
            self.step(
                "the new case's goal removed".to_owned(),
                Command::Remove {
                    element: NEW_GOAL.to_owned(),
                },
                Made::Nothing,
            );
        }
        for package in packages {
            let id = package.id().as_str().to_owned();
            let name = package
                .name()
                .and_then(|name| name.content())
                .unwrap_or_default()
                .to_owned();
            let parent = package
                .parent()
                .filter(|parent| parent.kind() == SacmKind::ArgumentPackage)
                .map(|parent| parent.id().as_str().to_owned());
            if Some(&id) == first.as_ref() {
                self.step(
                    format!("module name {id}"),
                    Command::RenameModule {
                        element: id.clone(),
                        name,
                    },
                    Made::Nothing,
                );
            } else {
                let command = match parent {
                    Some(inside) => Command::AddModuleInside { inside, name },
                    None => Command::AddModule { beside: None, name },
                };
                self.step(format!("module {id}"), command, Made::Module(id.clone()));
            }
            self.package_description(package, &id);
            self.further_descriptions(package, &id);
        }
    }

    /// The nodes of the package `package` no line of it reaches: where its
    /// arguments start.
    fn roots(&self, package: &str) -> Vec<String> {
        self.view
            .nodes
            .iter()
            .filter(|node| node.module.as_deref() == Some(package))
            .filter(|node| self.starts(node))
            .map(|node| node.id.clone())
            .collect()
    }

    /// A Goal reached only from another module must start under its
    /// parent too. Adding it as a top Goal in its own module first
    /// would leave Connect to join two modules (AF-EDIT-020). Move to
    /// Module instead keeps the line that Add drew (W105).
    fn starts(&self, node: &Node) -> bool {
        node.away.is_none()
            && node.reference.is_none()
            && !self.view.edges.iter().any(|edge| {
                (edge.kind == EdgeKind::Challenge && edge.from == node.id)
                    || (edge.to == node.id
                        && matches!(edge.kind, EdgeKind::SupportedBy | EdgeKind::InContextOf)
                        && self.node(&edge.from).is_some())
            })
    }

    /// Whether a support or context line from a node of `node`'s own module
    /// reaches it.
    fn reached_in_own_module(&self, node: &Node) -> bool {
        self.view.edges.iter().any(|edge| {
            edge.to == node.id
                && matches!(edge.kind, EdgeKind::SupportedBy | EdgeKind::InContextOf)
                && self
                    .node(&edge.from)
                    .is_some_and(|parent| parent.module == node.module)
        })
    }

    fn arguments(&mut self) {
        let packages: Vec<String> = argument_packages(self.document)
            .iter()
            .map(|package| package.id().as_str().to_owned())
            .collect();
        for package in &packages {
            for root in self.roots(package) {
                self.root(&root, package);
            }
        }
        // A cycle has no root: its first node in document order starts it.
        // Not a node planned later, from an away element or a challenge
        // above it (`waiting`): that would add it alone, as no user would.
        let waiting = self.waiting();
        loop {
            let next =
                self.view
                    .nodes
                    .iter()
                    .find(|node| {
                        !self.planned.contains(&node.id)
                            && !waiting.contains(&node.id)
                            && node.away.is_none()
                            && node.reference.is_none()
                            && node.contract.is_none()
                            && !self.view.edges.iter().any(|edge| {
                                edge.kind == EdgeKind::Challenge && edge.from == node.id
                            })
                    })
                    .map(|node| (node.id.clone(), node.module.clone()));
            let Some((id, module)) = next else { break };
            match module {
                Some(module) => self.root(&id, &module),
                None => {
                    self.planned.insert(id.clone());
                    self.unplanned(format!("node {id}"), Why::NoCommand, "a node in no module");
                }
            }
        }
    }

    /// The nodes planned once the away elements and the challenges are:
    /// each away element and each node that challenges, and what is below
    /// them, down the support and context lines and through what
    /// challenges a node so reached.
    fn waiting(&self) -> HashSet<String> {
        let sources: Vec<String> = self
            .view
            .nodes
            .iter()
            .filter(|node| {
                node.away.is_some()
                    || self
                        .view
                        .edges
                        .iter()
                        .any(|edge| edge.kind == EdgeKind::Challenge && edge.from == node.id)
            })
            .map(|node| node.id.clone())
            .collect();
        self.below(sources)
    }

    /// `starts`, and what is below them: down the support and context lines
    /// and through what challenges a node so reached.
    fn below(&self, starts: Vec<String>) -> HashSet<String> {
        let mut waiting: HashSet<String> = HashSet::new();
        let mut next: VecDeque<String> = starts.into();
        while let Some(id) = next.pop_front() {
            if !waiting.insert(id.clone()) {
                continue;
            }
            for edge in &self.view.edges {
                let below = match edge.kind {
                    EdgeKind::SupportedBy | EdgeKind::InContextOf if edge.from == id => &edge.to,
                    EdgeKind::Challenge if !edge.to_relationship && edge.to == id => &edge.from,
                    _ => continue,
                };
                if !waiting.contains(below) {
                    next.push_back(below.clone());
                }
            }
        }
        waiting
    }

    /// What is below `id`, an element not planned, which would have been
    /// planned from it: planned as its consequence, reported at it.
    fn skip_below(&mut self, id: &str) {
        let construct = format!("node {id}");
        let mut below: Vec<String> = self
            .below(vec![id.to_owned()])
            .into_iter()
            .filter(|below| below != id && !self.planned.contains(below))
            .collect();
        below.sort();
        for node in below {
            self.planned.insert(node.clone());
            self.plan.consequences.push((node, construct.clone()));
        }
    }

    fn root(&mut self, id: &str, package: &str) {
        if self.planned.contains(id) {
            return;
        }
        let Some(node) = self.node(id).cloned() else {
            return;
        };
        self.planned.insert(id.to_owned());
        self.placed.insert(id.to_owned(), node.module.clone());
        if self.plan.adopted.as_deref() == Some(id) {
            self.texts(&node);
            self.visit(&node);
            return;
        }
        let Some(kind) = node.kind.element_kind() else {
            self.kindless(&node);
            return;
        };
        self.step(
            format!("node {id}"),
            Command::Add {
                parent: None,
                kind,
                package: Some(package.to_owned()),
            },
            Made::Node(id.to_owned()),
        );
        self.texts(&node);
        self.visit(&node);
    }

    /// A module's, a contract module's or the case's descriptions after the
    /// first, which no command makes, as a node's (#1364).
    /// The description of a module, a contract module or the case (W102,
    /// #1358), as a user writes it in Element Properties with nothing
    /// selected: the first value of each language of its first
    /// description, English first, then the second language, then any
    /// other, which an edit refuses (LG2). One naming a term is not
    /// planned, as a node's is not.
    fn package_description(&mut self, element: SacmElement<'_>, id: &str) {
        // A term in the first description, the one the view reads and an
        // edit writes, is reported; its plain texts are still planned, as
        // a node's statement's are. A later description is the further
        // descriptions' report.
        if texts::description_names_a_term(element) {
            self.unplanned(
                format!("description {id}"),
                Why::NoCommand,
                "a description that is a term (an ExpressionLangString, L8): every edit writes a plain text",
            );
        }
        let mut described: Vec<(String, Vec<String>)> =
            texts::statement(element).into_iter().collect();
        let second = self.plan.second.clone();
        described.sort_by_key(|(language, _)| {
            let key = texts::language_key(language);
            (
                key != ENGLISH,
                Some(key) != second.as_deref().map(texts::language_key),
            )
        });
        for (language, mut values) in described {
            let text = values.remove(0);
            // A pattern's intent, set in Pattern Properties (W77).
            let intent = self.pattern && self.plan.root.as_deref() == Some(id);
            let command = if intent {
                Command::SetPatternText {
                    topic: PatternTopic::Intent,
                    text,
                    language: language.clone(),
                }
            } else {
                Command::SetPackageDescription {
                    element: id.to_owned(),
                    text,
                    language: language.clone(),
                }
            };
            self.step(
                format!("description@{} {id}", texts::language_key(&language)),
                command,
                Made::Nothing,
            );
        }
    }

    fn further_descriptions(&mut self, element: SacmElement<'_>, id: &str) {
        if texts::descriptions(element) > 1 {
            self.unplanned(
                format!("descriptions {id}"),
                Why::NoCommand,
                "more than one description: the view reads the first (T3), and an edit writes one",
            );
        }
    }

    /// The node's own texts, set as a user types them: its identifier, its
    /// name and its statement in each language.
    fn texts(&mut self, node: &Node) {
        let id = node.id.clone();
        // A choice's one text is its label, its statement (W84).
        let choice = node.kind == NodeKind::Choice;
        if node.reference.is_none() && !choice {
            self.step(
                format!("identifier {id}"),
                Command::SetText {
                    element: id.clone(),
                    field: TextField::Identifier,
                    text: node.identifier.clone(),
                    language: ENGLISH.to_owned(),
                },
                Made::Nothing,
            );
        }
        if self
            .document
            .get(id.as_str())
            .is_some_and(texts::names_a_term)
        {
            self.unplanned(
                format!("term text {id}"),
                Why::NoCommand,
                "a name or statement that is a term (an ExpressionLangString, L8): every edit writes a plain text",
            );
        }
        let (name, statement) = texts::of(self.document, &id);
        if let Some((language, text)) = name.filter(|_| !choice) {
            self.step(
                format!("name {id}"),
                Command::SetText {
                    element: id.clone(),
                    field: TextField::Name,
                    text,
                    language,
                },
                Made::Nothing,
            );
        }
        // Its further descriptions are made after it, only where it is: in
        // English or the second language, as an edit writes it (LG2).
        let stated = statement.keys().any(|language| self.writes(language));
        // The first value of each language: a second is what the
        // comparison then reports, as no edit writes two.
        for (language, mut values) in statement {
            let text = values.remove(0);
            self.step(
                format!("statement@{} {id}", texts::language_key(&language)),
                Command::SetText {
                    element: id.clone(),
                    field: TextField::Statement,
                    text,
                    language,
                },
                Made::Nothing,
            );
        }
        self.further(&id, stated);
        self.participant(&id);
    }

    /// Whether an edit writes a text in `language`: English or the case's
    /// second language (LG2); any other is refused (AF-EDIT-127).
    fn writes(&self, language: &str) -> bool {
        let key = texts::language_key(language);
        key == ENGLISH || Some(key) == self.plan.second.as_deref().map(texts::language_key)
    }

    /// A node's descriptions after the first (#1364), as a user makes them
    /// in Element Properties: each added in its first language
    /// (`addDescription`, W97), then its other languages set
    /// (`setDescriptionText`, W98), in the file's order. The first value
    /// of each language, as for the statement; only those in English or
    /// the second language, as an edit writes them (LG2). With no
    /// statement `stated`, none is made: the first would be the statement
    /// (AF-EDIT-137). A description that cannot be made, so, is reported,
    /// and takes no place among the rebuilt node's.
    fn further(&mut self, id: &str, stated: bool) {
        let Some(element) = self.document.get(id) else {
            return;
        };
        let further: Vec<texts::Texts> = texts::every_description(element)
            .into_iter()
            .skip(1)
            .collect();
        // Its place among the rebuilt node's descriptions: one with no
        // text is not made, as no edit makes an empty one, which the
        // comparison then reports.
        let mut index = 0;
        for described in further {
            if described.is_empty() {
                continue;
            }
            if !stated {
                self.unplanned(
                    format!("descriptions {id}"),
                    Why::NoCommand,
                    "a further description of a node whose statement is not made: the first description added would be its statement (AF-EDIT-137)",
                );
                continue;
            }
            // Only the languages an edit writes; the others are reported
            // with the case's languages (`language <tag>`).
            let mut described: Vec<(String, Vec<String>)> = described
                .into_iter()
                .filter(|(language, _)| self.writes(language))
                .collect();
            if described.is_empty() {
                self.unplanned(
                    format!("descriptions {id}"),
                    Why::NoCommand,
                    "a further description in no language an edit writes, English or the second (LG2)",
                );
                continue;
            }
            index += 1;
            // English first, then the second language: it is added in the
            // first.
            let second = self.plan.second.clone();
            described.sort_by_key(|(language, _)| {
                let key = texts::language_key(language);
                (
                    key != ENGLISH,
                    Some(key) != second.as_deref().map(texts::language_key),
                )
            });
            for (at, (language, mut values)) in described.into_iter().enumerate() {
                let text = values.remove(0);
                let construct = format!("descriptions {id}");
                let command = if at == 0 {
                    Command::AddDescription {
                        element: id.to_owned(),
                        text,
                        language,
                    }
                } else {
                    Command::SetDescriptionText {
                        element: id.to_owned(),
                        index,
                        text,
                        language,
                    }
                };
                self.step(construct, command, Made::Nothing);
            }
        }
    }

    fn move_to(&mut self, element: &str, module: &str) {
        self.step(
            format!("module {element}"),
            Command::MoveToModule {
                element: element.to_owned(),
                module: module.to_owned(),
            },
            Made::Nothing,
        );
    }

    fn connect(&mut self, edge: &Edge) {
        let key = edge_key(edge);
        if !self.drawn.insert(key) {
            return;
        }
        // W105 preserves the existing line into a shared justification.
        // Join it to its other parent while both are in the same module,
        // then put it back. Only move a leaf, never an argument under it.
        let temporary = self.node(&edge.to).and_then(|child| {
            let from = child.module.as_ref()?;
            let to = self.node(&edge.from)?.module.as_ref()?;
            (from != to
                && child.kind == NodeKind::Justification
                && child.away.is_none()
                && !self.view.edges.iter().any(|line| {
                    line.from == child.id
                        || (line.kind == EdgeKind::Challenge && line.to == child.id)
                }))
            .then(|| (from.clone(), to.clone()))
        });
        if let Some((_, to)) = &temporary {
            self.move_to(&edge.to, to);
        }
        self.plan.steps.push(Step {
            construct: format!("line {} {}>{}", edge.relationship, edge.from, edge.to),
            command: Command::Connect {
                element: edge.to.clone(),
                to: edge.from.clone(),
                // The line drawn: read only where the node takes either
                // (an away goal or a module reference joined to nothing, W47).
                as_context: Some(edge.kind == EdgeKind::InContextOf),
            },
            makes: Made::Nothing,
            draws: Some(edge_key(edge)),
            line: None,
        });
        if let Some((from, _)) = temporary {
            self.move_to(&edge.to, &from);
        }
    }

    /// The support and context lines from `id`.
    fn lines_from(&self, id: &str) -> Vec<Edge> {
        self.view
            .edges
            .iter()
            .filter(|edge| {
                edge.from == id
                    && matches!(edge.kind, EdgeKind::SupportedBy | EdgeKind::InContextOf)
            })
            .cloned()
            .collect()
    }

    /// Down the argument from `node`: each node it supports or gives context
    /// to added under it, or joined to it when made already; an away element
    /// left for later; and what challenges it. A choice first: it is added
    /// over the support lines its Goal has (W83), which are then its
    /// alternatives alone.
    fn visit(&mut self, node: &Node) {
        let (choices, others): (Vec<Edge>, Vec<Edge>) =
            self.lines_from(&node.id).into_iter().partition(|edge| {
                self.node(&edge.to)
                    .is_some_and(|child| child.kind == NodeKind::Choice)
            });
        for edge in choices {
            self.choice(node, &edge);
        }
        for edge in others {
            self.below_node(node, &edge);
        }
        self.challenges_of(node);
    }

    /// The choice at the end of `edge`, from `node` (R37): its alternatives
    /// added under `node`, then Add Choice, which takes their lines (W83),
    /// then its label (W84).
    fn choice(&mut self, node: &Node, edge: &Edge) {
        let Some(choice) = self.node(&edge.to).cloned() else {
            return;
        };
        if !self.planned.insert(choice.id.clone()) {
            self.connect(edge);
            return;
        }
        self.drawn.insert(edge_key(edge));
        let alternatives = self.lines_from(&choice.id);
        // Add Choice takes the lines its Goal has when it is made; an away
        // element, or a node made in its own module, is joined later.
        let later = |edge: &Edge| {
            self.node(&edge.to)
                .is_some_and(|child| child.away.is_some() || child.module != node.module)
        };
        if alternatives.iter().any(later) {
            self.unplanned(
                format!("node {}", choice.id),
                Why::NotPlanned,
                "a choice with an alternative of another module, which would have to be made before it",
            );
            self.skip_below(&choice.id);
            return;
        }
        for alternative in alternatives {
            self.below_node(node, &alternative);
        }
        self.plan.steps.push(Step {
            construct: format!("node {}", choice.id),
            command: Command::AddChoice {
                element: node.id.clone(),
            },
            makes: Made::Node(choice.id.clone()),
            draws: Some(edge_key(edge)),
            line: None,
        });
        self.texts(&choice);
        self.challenges_of(&choice);
    }

    /// What `edge` reaches, added under `node` or joined to it. `edge` is
    /// from `node`, or from a choice below it not made yet, whose
    /// alternatives are added under the Goal.
    fn below_node(&mut self, node: &Node, edge: &Edge) {
        let Some(child) = self.node(&edge.to).cloned() else {
            return;
        };
        if self.planned.contains(&child.id) {
            if edge.from == node.id {
                self.connect(edge);
            } else {
                // An alternative made already: joined to the Goal, whose
                // lines the choice then takes.
                self.connect(&Edge {
                    from: node.id.clone(),
                    ..edge.clone()
                });
                self.drawn.insert(edge_key(edge));
            }
        } else if child.away.is_some() {
            self.aways.push_back((node.id.clone(), edge.clone()));
        } else if child.module != node.module && self.reached_in_own_module(&child) {
            // Made by a parent in its own module. Join this line later.
            self.late.push(edge.clone());
        } else if let Some(reference) = &child.reference {
            self.planned.insert(child.id.clone());
            if child.kind == NodeKind::ModuleReference {
                self.drawn.insert(edge_key(edge));
                self.plan.steps.push(Step {
                    construct: format!("node {}", child.id),
                    command: Command::AddModuleReference {
                        parent: node.id.clone(),
                        module: reference.names.clone(),
                        as_context: edge.kind == EdgeKind::InContextOf,
                    },
                    makes: Made::Node(child.id.clone()),
                    draws: Some(edge_key(edge)),
                    line: None,
                });
                self.texts(&child);
            } else {
                self.unplanned(
                    format!("node {}", child.id),
                    Why::NoCommand,
                    "a contract reference: Add Module Reference names an argument package only (R28)",
                );
            }
        } else if let Some(term) = child.term.as_ref().map(|context| context.term.clone()) {
            // A term as context (T4, W44): the term is the glossary's,
            // made before the arguments.
            self.planned.insert(child.id.clone());
            self.placed.insert(child.id.clone(), node.module.clone());
            self.drawn.insert(edge_key(edge));
            self.plan.steps.push(Step {
                construct: format!("node {}", child.id),
                command: Command::AddTermContext {
                    node: node.id.clone(),
                    term,
                },
                makes: Made::Node(child.id.clone()),
                draws: Some(edge_key(edge)),
                line: None,
            });
            self.texts(&child);
            self.visit(&child);
        } else if let Some(kind) = child.kind.element_kind() {
            self.planned.insert(child.id.clone());
            let placed = self
                .placed
                .get(&node.id)
                .cloned()
                .unwrap_or(node.module.clone());
            self.drawn.insert(edge_key(edge));
            self.plan.steps.push(Step {
                construct: format!("node {}", child.id),
                command: Command::Add {
                    parent: Some(node.id.clone()),
                    kind,
                    package: None,
                },
                makes: Made::Node(child.id.clone()),
                draws: Some(edge_key(edge)),
                line: None,
            });
            // A node reached only from another module (MX12): made in
            // its parent's module (W1), then moved into its own by Move
            // to Module… before anything is added under it, which then
            // goes into its module (W105, #1359).
            let placed = match &child.module {
                Some(module) if placed.as_ref() != Some(module) => {
                    self.move_to(&child.id, module);
                    // A direct inference moves with its source. With a
                    // Strategy it instead stays with the reasoning.
                    if node.kind == NodeKind::Goal
                        && child.kind == NodeKind::Goal
                        && edge.kind == EdgeKind::SupportedBy
                        && edge.from == node.id
                    {
                        self.moved_lines
                            .insert(edge.relationship.clone(), module.clone());
                    }
                    child.module.clone()
                }
                _ => placed,
            };
            self.placed.insert(child.id.clone(), placed);
            self.texts(&child);
            self.visit(&child);
        } else {
            self.planned.insert(child.id.clone());
            self.kindless(&child);
        }
    }

    /// A node that is none of GSN's six core kinds: a neutral shape, which
    /// no add makes, or a choice under no Goal (one under a Goal is made by
    /// Add Choice).
    fn kindless(&mut self, node: &Node) {
        let (why, detail) = match node.kind {
            NodeKind::Neutral => (
                Why::NoCommand,
                "a neutral shape: the file does not say which GSN element it is, and every add makes one of GSN's kinds",
            ),
            NodeKind::Choice => (
                Why::NoCommand,
                "a choice that no Goal is supported through: Add Choice adds one over a Goal's support lines (W83)",
            ),
            _ => (Why::NotPlanned, "a node of no core kind"),
        };
        self.unplanned(format!("node {}", node.id), why, detail);
    }

    /// What challenges `node` (E5): each a new element made by Challenge.
    fn challenges_of(&mut self, node: &Node) {
        let edges: Vec<Edge> = self
            .view
            .edges
            .iter()
            .filter(|edge| {
                edge.kind == EdgeKind::Challenge && !edge.to_relationship && edge.to == node.id
            })
            .cloned()
            .collect();
        for edge in edges {
            self.challenge(&edge, None);
        }
    }

    fn challenge(&mut self, edge: &Edge, line: Option<(String, String)>) {
        let Some(challenger) = self.node(&edge.from).cloned() else {
            // Planned, so that what looks for the next challenge moves on.
            if self.planned.insert(edge.from.clone()) {
                self.unplanned(
                    format!("node {}", edge.from),
                    Why::NotPlanned,
                    "a challenge from what the view draws as no node",
                );
                self.skip_below(&edge.from);
            }
            return;
        };
        if self.planned.contains(&challenger.id) {
            self.unplanned(
                format!("line {} {}>{}", edge.relationship, edge.from, edge.to),
                Why::NotPlanned,
                "a second challenge by one node",
            );
            return;
        }
        self.planned.insert(challenger.id.clone());
        self.drawn.insert(edge_key(edge));
        let Some(kind) = challenger.kind.element_kind() else {
            self.unplanned(
                format!("node {}", challenger.id),
                Why::NotPlanned,
                format!("a {:?} that challenges", challenger.kind),
            );
            self.skip_below(&challenger.id);
            return;
        };
        self.plan.steps.push(Step {
            construct: format!("node {}", challenger.id),
            command: Command::Challenge {
                at: edge.to.clone(),
                line: line.clone(),
                kind,
            },
            makes: Made::Node(challenger.id.clone()),
            draws: Some(edge_key(edge)),
            line: line.map(|(from, to)| (edge.to.clone(), from, to)),
        });
        // A challenge of a line starts in the line's module (W31).
        // Put it in its own before adding anything under it.
        if edge.to_relationship
            && let Some(module) = &challenger.module
            && self
                .moved_lines
                .get(&edge.to)
                .is_some_and(|at| at != module)
        {
            self.move_to(&challenger.id, module);
        }
        self.texts(&challenger);
        self.visit(&challenger);
    }

    /// What the plan does not rebuild yet: each pattern package of a case
    /// (TP14), the copy a use of a pattern made.
    fn pattern_copies(&mut self) {
        for package in af_terms::scope::pattern_packages(self.document) {
            self.unplanned(
                format!("pattern {}", package.id().as_str()),
                Why::NotPlanned,
                "a pattern package (TP14): the use of a pattern is not rebuilt yet",
            );
        }
    }

    fn public(&mut self) {
        self.public_marks();
        self.promotions();
    }

    /// The public mark of each node planned so far and not yet marked: the
    /// arguments' before the away elements that cite what an interface
    /// publishes (W60, W66), and what those and the challenges made after.
    fn public_marks(&mut self) {
        // Planned and not made: below an element not made, or not made
        // itself.
        let not_made: HashSet<&str> = self
            .plan
            .consequences
            .iter()
            .map(|(id, _)| id.as_str())
            .chain(
                self.plan
                    .unplanned
                    .iter()
                    .filter_map(|unplanned| unplanned.construct.strip_prefix("node ")),
            )
            .collect();
        let nodes: Vec<Node> = self
            .view
            .nodes
            .iter()
            .filter(|node| node.public && node.away.is_none())
            .filter(|node| self.planned.contains(&node.id) && !self.made_public.contains(&node.id))
            .filter(|node| !not_made.contains(node.id.as_str()))
            // Made in another module (W1): public there, it would be what
            // that module publishes; the comparison reports its module.
            .filter(|node| {
                self.placed
                    .get(&node.id)
                    .is_none_or(|placed| *placed == node.module)
            })
            .cloned()
            .collect();
        for node in nodes {
            let package = node.module.clone().unwrap_or_default();
            self.made_public.insert(node.id.clone());
            self.publish(format!("public {}", node.id), &node.id, &package, None);
        }
    }

    /// The node `id` made public in the module `package`, `module` naming it
    /// when it is not the node's own (W107).
    fn publish(&mut self, construct: String, id: &str, package: &str, module: Option<String>) {
        let interface = self
            .document
            .elements()
            .filter(|element| element.kind() == SacmKind::ArgumentPackageInterface)
            .find(|element| {
                element
                    .implements()
                    .is_some_and(|implemented| implemented.as_str() == package)
            })
            .map(|element| {
                let name = element.name().and_then(|name| name.content());
                (
                    element.id().as_str().to_owned(),
                    name.unwrap_or_default().to_owned(),
                )
            });
        let made = interface.filter(|(id, _)| self.interfaces_made.insert(id.clone()));
        self.step(
            construct,
            Command::SetPublic {
                element: id.to_owned(),
                public: true,
                module,
            },
            made.clone()
                .map_or(Made::Nothing, |(id, _)| Made::Interface(id)),
        );
        // An interface's name, given as a module's is (W58), once its
        // first public mark has made it.
        if let Some((id, name)) = made.filter(|(_, name)| !name.is_empty()) {
            self.step(
                format!("interface name {id}"),
                Command::RenameModule { element: id, name },
                Made::Nothing,
            );
        }
    }

    fn promotions(&mut self) {
        // A citation in an interface of what is not its own package's
        // element: a promotion through a module of modules (GSN v3 1:4.6.5),
        // made by publishing the node in that module (W107). It cites the
        // citation of the next module in: any other form no command makes.
        let mut promoted: Vec<(usize, String, String, String)> = Vec::new();
        for element in self.document.elements() {
            if element.kind() != SacmKind::ArgumentPackageInterface {
                continue;
            }
            let Some(package) = element.implements() else {
                continue;
            };
            for citation in element.children().filter(|child| child.is_citation()) {
                let Some(cited) = citation.cited_element() else {
                    continue;
                };
                let direct = self.document.get(cited.as_str()).is_some_and(|cited| {
                    !cited.is_citation()
                        && view::argument_package_of(self.document, cited.id().as_str()).as_deref()
                            == Some(package.as_str())
                });
                if !direct {
                    let node = cited_through(self.document, cited.as_str());
                    let construct = format!("interface {} publishes {node}", package.as_str());
                    let modules = af_gsn::commands::public_modules(self.document, &node);
                    let place = modules.iter().position(|module| module == package);
                    let next_in = place
                        .and_then(|place| modules.get(place.checked_sub(1)?))
                        .map(ElementId::as_str);
                    let cites_in = self
                        .document
                        .get(cited.as_str())
                        .filter(|cited| af_gsn::interfaces::is_interface_citation(*cited))
                        .and_then(|cited| cited.parent()?.implements().map(ElementId::as_str));
                    if let Some(place) = place
                        && next_in.is_some()
                        && next_in == cites_in
                        && self.made_public.contains(&node)
                    {
                        promoted.push((place, construct, node, package.as_str().to_owned()));
                        continue;
                    }
                    self.plan.unplanned.push(Unplanned {
                        construct,
                        why: Why::NoCommand,
                        detail: format!(
                            "interface {} cites {}, which is not an element of its own module",
                            element.id().as_str(),
                            cited.as_str()
                        ),
                    });
                }
            }
        }
        // From the innermost module out, so that each makes one interface.
        promoted.sort_by_key(|(place, ..)| *place);
        for (_, construct, node, package) in promoted {
            self.publish(construct, &node, &package, Some(package.clone()));
        }
    }

    fn contracts(&mut self) {
        for binding in contract_modules(self.document) {
            // A participant's interface made only as a node made later is
            // marked public (AF-EDIT-083): the contract module waits.
            if !self.interfaces_ready(binding) {
                self.deferred.push(binding.id().as_str().to_owned());
                continue;
            }
            self.contract(binding);
        }
    }

    fn deferred_contracts(&mut self) {
        for id in std::mem::take(&mut self.deferred) {
            if let Some(binding) = self.document.get(id.as_str()) {
                self.contract(binding);
            }
        }
    }

    /// Whether the interface of each module `binding` relates, where the
    /// file has one, is made so far.
    fn interfaces_ready(&self, binding: SacmElement<'_>) -> bool {
        binding.participant_packages().iter().all(|participant| {
            let package = participant_package(self.document, participant.as_str());
            self.document
                .elements()
                .filter(|element| element.kind() == SacmKind::ArgumentPackageInterface)
                .filter(|element| {
                    element.implements().map(|p| p.as_str()) == Some(package.as_str())
                })
                .all(|interface| self.interfaces_made.contains(interface.id().as_str()))
        })
    }

    fn contract(&mut self, binding: SacmElement<'_>) {
        let id = binding.id().as_str().to_owned();
        let name = binding
            .name()
            .and_then(|name| name.content())
            .unwrap_or_default()
            .to_owned();
        let participants = binding
            .participant_packages()
            .iter()
            .map(|participant| participant_package(self.document, participant.as_str()))
            .collect();
        self.step(
            format!("contract module {id}"),
            Command::AddContractModule { name, participants },
            Made::Module(id.clone()),
        );
        self.package_description(binding, &id);
        self.further_descriptions(binding, &id);
        // Its top away goals, on its canvas (W72).
        let tops: Vec<Node> = self
            .view
            .nodes
            .iter()
            .filter(|node| node.contract.as_deref() == Some(id.as_str()))
            .filter(|node| {
                !self.view.edges.iter().any(|edge| {
                    edge.to == node.id
                        && matches!(edge.kind, EdgeKind::SupportedBy | EdgeKind::InContextOf)
                        && self
                            .node(&edge.from)
                            .is_some_and(|parent| parent.module == node.module)
                })
            })
            .cloned()
            .collect();
        for top in tops {
            self.away(&id, &top, false, None);
        }
    }

    fn away(&mut self, parent: &str, node: &Node, as_context: bool, edge: Option<&Edge>) {
        self.planned.insert(node.id.clone());
        let Some(away) = &node.away else {
            self.unplanned(
                format!("node {}", node.id),
                Why::NoCommand,
                "an element of a contract module's own, not an away element (R31)",
            );
            self.skip_below(&node.id);
            return;
        };
        if away.file.is_some() {
            self.unplanned(
                format!("node {}", node.id),
                Why::NotPlanned,
                "an away element citing another file (SF3): linked files are not opened",
            );
            self.skip_below(&node.id);
            return;
        }
        let Some(kind) = node.kind.element_kind() else {
            self.unplanned(
                format!("node {}", node.id),
                Why::NotPlanned,
                format!("an away {:?}", node.kind),
            );
            self.skip_below(&node.id);
            return;
        };
        // What it cites is public before it is (AF-EDIT-073): a node
        // planned since the last public marks, as a challenge's, too.
        self.public_marks();
        if let Some(edge) = edge {
            self.drawn.insert(edge_key(edge));
        }
        self.plan.steps.push(Step {
            construct: format!("node {}", node.id),
            command: Command::AddAway {
                parent: parent.to_owned(),
                kind,
                cites: away.cites.clone(),
                as_context,
                // W72: through the interface it cites there, whichever other
                // participant publishes the same element.
                module: node
                    .contract
                    .as_ref()
                    .map(|_| participant_package(self.document, &away.module)),
            },
            makes: Made::Node(node.id.clone()),
            draws: edge.map(edge_key),
            line: None,
        });
        // Its participant text is its own (W78).
        self.participant(&node.id);
        let node = node.clone();
        self.visit(&node);
    }

    fn away_and_challenges(&mut self) {
        loop {
            while let Some((parent, edge)) = self.aways.pop_front() {
                let Some(child) = self.node(&edge.to).cloned() else {
                    continue;
                };
                if self.planned.contains(&child.id) {
                    self.connect(&edge);
                } else {
                    let as_context =
                        edge.kind == EdgeKind::InContextOf && child.kind == NodeKind::Goal;
                    self.away(&parent, &child, as_context, Some(&edge));
                }
            }
            // A challenge of a line (E5), once the line is drawn.
            let next = self
                .view
                .edges
                .iter()
                .find(|edge| {
                    edge.kind == EdgeKind::Challenge
                        && edge.to_relationship
                        && !self.planned.contains(&edge.from)
                })
                .cloned();
            let Some(edge) = next else { break };
            let first = self
                .view
                .edges
                .iter()
                .find(|line| line.relationship == edge.to)
                .map(|line| (line.from.clone(), line.to.clone()));
            // The line challenged is drawn first: one between modules is
            // otherwise connected only with the late lines.
            if let Some(challenged) = self
                .view
                .edges
                .iter()
                .find(|line| {
                    line.relationship == edge.to
                        && matches!(line.kind, EdgeKind::SupportedBy | EdgeKind::InContextOf)
                })
                .cloned()
                && self.planned.contains(&challenged.from)
                && self.planned.contains(&challenged.to)
            {
                self.connect(&challenged);
            }
            match first {
                Some(line) => self.challenge(&edge, Some(line)),
                None => {
                    self.planned.insert(edge.from.clone());
                    self.unplanned(
                        format!("node {}", edge.from),
                        Why::NotPlanned,
                        "a challenge of a line the view does not draw",
                    );
                }
            }
        }
    }

    /// An away element no line reaches, outside a contract module.
    fn unreached(&mut self) {
        let left: Vec<String> = self
            .view
            .nodes
            .iter()
            .filter(|node| !self.planned.contains(&node.id))
            .map(|node| node.id.clone())
            .collect();
        for id in left {
            self.planned.insert(id.clone());
            self.unplanned(
                format!("node {id}"),
                Why::NoCommand,
                "an away element or reference that no line reaches",
            );
        }
    }

    fn late_lines(&mut self) {
        let mut lines = std::mem::take(&mut self.late);
        // Each line no step has drawn: a second parent, a line between
        // modules.
        lines.extend(
            self.view
                .edges
                .iter()
                .filter(|edge| matches!(edge.kind, EdgeKind::SupportedBy | EdgeKind::InContextOf))
                .cloned(),
        );
        for edge in lines {
            self.connect(&edge);
        }
        let neutral: Vec<Edge> = self
            .view
            .edges
            .iter()
            .filter(|edge| edge.kind == EdgeKind::Neutral)
            .cloned()
            .collect();
        for edge in neutral {
            self.unplanned(
                format!("line {} {}>{}", edge.relationship, edge.from, edge.to),
                Why::NoCommand,
                "a neutral line (E9)",
            );
        }
    }

    /// What a line's relationship says beside its ends: its description, set
    /// in the line's Element Properties (W109) on each of its lines, which
    /// are each a relationship of their own in the case rebuilt (W24). No
    /// command writes one naming a term, or a further one, counted once for
    /// the sample, or a declaration other than asserted and
    /// defeated, which Mark as defeated sets.
    fn line_texts(&mut self) {
        let mut seen = HashSet::new();
        let mut described = 0;
        let mut declared = Vec::new();
        let edges = self.view.edges.clone();
        for edge in &edges {
            let Some(relationship) = self.document.get(&edge.relationship) else {
                continue;
            };
            for (language, mut values) in texts::statement(relationship) {
                self.plan.steps.push(Step {
                    construct: format!(
                        "line description@{} {} {}>{}",
                        texts::language_key(&language),
                        edge.relationship,
                        edge.from,
                        edge.to
                    ),
                    command: Command::SetText {
                        element: edge.relationship.clone(),
                        field: TextField::Statement,
                        text: values.remove(0),
                        language,
                    },
                    makes: Made::Nothing,
                    draws: None,
                    line: Some((
                        edge.relationship.clone(),
                        edge.from.clone(),
                        edge.to.clone(),
                    )),
                });
            }
            if !seen.insert(edge.relationship.as_str()) {
                continue;
            }
            if texts::any_description_names_a_term(relationship)
                || texts::every_description(relationship)
                    .iter()
                    .skip(1)
                    .any(|texts| !texts.is_empty())
            {
                described += 1;
            }
            match relationship.assertion_declaration() {
                None | Some(AssertionDeclaration::Asserted | AssertionDeclaration::Defeated) => {}
                Some(other) => declared.push((edge.relationship.clone(), other)),
            }
        }
        if described > 0 {
            self.unplanned(
                "descriptions of lines".to_owned(),
                Why::NoCommand,
                format!(
                    "lines whose relationship has a further description, or one naming a term, which no command writes: {described}"
                ),
            );
        }
        for (relationship, declaration) in declared {
            self.unplanned(
                format!("declaration {relationship}"),
                Why::NoCommand,
                format!("a line declared {declaration:?}: a command declares a line defeated or clears it, and no other"),
            );
        }
    }

    fn marks(&mut self) {
        let nodes: Vec<Node> = self
            .view
            .nodes
            .iter()
            .filter(|node| node.away.is_none())
            .cloned()
            .collect();
        for node in &nodes {
            let id = node.id.clone();
            if node.undeveloped {
                self.step(
                    format!("undeveloped {id}"),
                    Command::SetUndeveloped {
                        element: id.clone(),
                        undeveloped: true,
                    },
                    Made::Nothing,
                );
            }
            if node.supported_by_contract {
                self.step(
                    format!("supported by contract {id}"),
                    Command::SetSupportedByContract {
                        element: id.clone(),
                        supported_by_contract: true,
                    },
                    Made::Nothing,
                );
            }
            // A choice's mark is its ball's (W91), which sets it.
            let balls = node.kind == NodeKind::Choice
                && self
                    .view
                    .edges
                    .iter()
                    .any(|edge| edge.to == id && edge.multiplicity.is_some());
            if node.uninstantiated && !balls {
                self.step(
                    format!("uninstantiated {id}"),
                    Command::SetUninstantiated {
                        element: id.clone(),
                        uninstantiated: true,
                    },
                    Made::Nothing,
                );
            }
            if node.defeated {
                self.step(
                    format!("defeated {id}"),
                    Command::SetDefeated {
                        at: id.clone(),
                        line: None,
                        defeated: true,
                    },
                    Made::Nothing,
                );
            }
        }
        // An away element shows the marks of what it cites (MX3, MX4, DF7),
        // set there, but its uninstantiated mark is its own (R13, R19).
        let away: Vec<String> = self
            .view
            .nodes
            .iter()
            .filter(|node| node.away.is_some() && node.uninstantiated)
            .map(|node| node.id.clone())
            .collect();
        for id in away {
            self.step(
                format!("uninstantiated {id}"),
                Command::SetUninstantiated {
                    element: id.clone(),
                    uninstantiated: true,
                },
                Made::Nothing,
            );
        }
        let mut defeated: HashSet<String> = HashSet::new();
        let edges = self.view.edges.clone();
        for edge in &edges {
            let ends = (edge.from.clone(), edge.to.clone());
            let line = Some((
                edge.relationship.clone(),
                edge.from.clone(),
                edge.to.clone(),
            ));
            if edge.defeated && defeated.insert(edge.relationship.clone()) {
                self.plan.steps.push(Step {
                    construct: format!("defeated {}", edge.relationship),
                    command: Command::SetDefeated {
                        at: edge.relationship.clone(),
                        line: Some(ends.clone()),
                        defeated: true,
                    },
                    makes: Made::Nothing,
                    draws: None,
                    line: line.clone(),
                });
            }
            if let Some(multiplicity) = &edge.multiplicity {
                self.plan.steps.push(Step {
                    construct: format!(
                        "multiplicity {} {}>{}",
                        edge.relationship, edge.from, edge.to
                    ),
                    command: Command::SetMultiplicity {
                        relationship: edge.relationship.clone(),
                        from: edge.from.clone(),
                        to: edge.to.clone(),
                        multiplicity: Some(multiplicity.kind),
                    },
                    makes: Made::Nothing,
                    draws: None,
                    line: line.clone(),
                });
                // A label the view does not draw (AF-VIEW-018) is no ball's.
                if multiplicity.label.is_some()
                    && texts::multiplicity_label_names_a_term(self.document, &edge.to)
                {
                    self.a_term(format!("term multiplicity label {}", edge.to));
                }
                let labels = multiplicity
                    .label
                    .as_ref()
                    .map(|_| texts::multiplicity_label(self.document, &edge.to))
                    .unwrap_or_default();
                for (language, mut values) in labels {
                    self.step(
                        format!("multiplicity label {}", edge.to),
                        Command::SetText {
                            element: edge.to.clone(),
                            field: TextField::MultiplicityLabel,
                            text: values.remove(0),
                            language,
                        },
                        Made::Nothing,
                    );
                }
            }
        }
    }

    fn acps(&mut self) {
        let descriptions: HashSet<String> = self
            .view
            .descriptions
            .iter()
            .map(|node| node.id.clone())
            .collect();
        for acp in self.view.acps.clone() {
            let line = Some((acp.relationship.clone(), acp.from.clone(), acp.to.clone()));
            let construct = format!("acp {} {}", acp.relationship, acp.claim);
            if descriptions.contains(&acp.claim) {
                self.plan.steps.push(Step {
                    construct,
                    command: Command::AddAcp {
                        relationship: acp.relationship.clone(),
                        from: acp.from.clone(),
                        to: acp.to.clone(),
                        kind: AcpKind::Description,
                        package_name: String::new(),
                    },
                    makes: Made::Description(acp.claim.clone()),
                    draws: None,
                    line,
                });
                if let Some(node) = self
                    .view
                    .descriptions
                    .iter()
                    .find(|node| node.id == acp.claim)
                    .cloned()
                {
                    self.texts(&node);
                }
            } else {
                self.plan.steps.push(Step {
                    construct,
                    command: Command::LinkAcp {
                        relationship: acp.relationship.clone(),
                        from: acp.from.clone(),
                        to: acp.to.clone(),
                        claim: acp.claim.clone(),
                    },
                    makes: Made::Nothing,
                    draws: None,
                    line,
                });
            }
        }
    }

    fn evidence(&mut self) {
        let evidence = af_registers::evidence::evidence(self.document, &self.view, ENGLISH);
        // A Resource or an Artifact another piece of evidence cites is made
        // by its first: a location, or an Artifact's name, version or date
        // set makes one for the evidence it is set on (W45, W53). Each
        // later one cites it as it is (W101, #1380), after the piece's own
        // are made: a location or an Artifact set with none named sets the
        // one the evidence cites, so a citation made first would be set.
        let mut made: HashSet<String> = HashSet::new();
        // A Resource its first citer's location set did not make: a term
        // (L8), or no text. A later citer has nothing to cite.
        let mut unmade: HashSet<String> = HashSet::new();
        // A location makes a Resource only for evidence that cites none
        // (W45): of several, a piece makes one, shared out so that as many
        // as can be are made (`makers`), and cites those the others made,
        // once every piece's own is.
        let mut later: Vec<(String, String)> = Vec::new();
        let mut covering: HashSet<String> = HashSet::new();
        let mut inputs: HashSet<String> = HashSet::new();
        let evidence: Vec<_> = evidence
            .into_iter()
            .filter(|piece| {
                self.node(&piece.id)
                    .is_some_and(|node| node.away.is_none() && node.reference.is_none())
            })
            .collect();
        let makers = makers(
            &evidence
                .iter()
                .map(|piece| {
                    let mut own: Vec<_> = piece
                        .locations
                        .iter()
                        .filter(|at| !texts::location(self.document, &at.resource).is_empty())
                        .collect();
                    own.sort_by_key(|at| at.shared_with.len());
                    own.into_iter().map(|at| at.resource.clone()).collect()
                })
                .collect::<Vec<Vec<String>>>(),
        );
        for (index, piece) in evidence.into_iter().enumerate() {
            let mut cites: Vec<String> = Vec::new();
            for location in &piece.locations {
                if made.contains(&location.resource) {
                    cites.push(location.resource.clone());
                    continue;
                }
                if unmade.contains(&location.resource) {
                    self.unplanned(
                        format!("location {} {}", piece.id, location.resource),
                        Why::NoCommand,
                        format!(
                            "the Resource {} another piece of evidence cites, which no step made: a location set makes one of the evidence's own (W45)",
                            location.resource
                        ),
                    );
                    continue;
                }
                if texts::location_names_a_term(self.document, &location.resource) {
                    self.unplanned(
                        format!("term location {} {}", piece.id, location.resource),
                        Why::NoCommand,
                        "a location that is a term (an ExpressionLangString, L8): every edit writes a plain text",
                    );
                }
                let texts = texts::location(self.document, &location.resource);
                if !texts.is_empty() && makers.get(&location.resource) != Some(&index) {
                    later.push((piece.id.clone(), location.resource.clone()));
                    continue;
                }
                // Made only by a step: a later citer cites it then, not before.
                if texts.is_empty() {
                    unmade.insert(location.resource.clone());
                } else {
                    made.insert(location.resource.clone());
                }
                let mut first = true;
                for (language, mut values) in texts {
                    let text = values.remove(0);
                    self.step(
                        format!(
                            "location@{} {} {}",
                            texts::language_key(&language),
                            piece.id,
                            location.resource
                        ),
                        Command::SetEvidenceLocation {
                            evidence: piece.id.clone(),
                            resource: (!first).then(|| location.resource.clone()),
                            new_package_name: EVIDENCE_PACKAGE.to_owned(),
                            new_package_language: None,
                            text,
                            language,
                        },
                        if first {
                            Made::Resource(location.resource.clone())
                        } else {
                            Made::Nothing
                        },
                    );
                    first = false;
                }
            }
            // An Artifact is made only for evidence that cites none (W53):
            // a second one the evidence cites is not, and setting it with
            // none named would set the first.
            let mut cites_one = false;
            for artifact in &piece.artifacts {
                if made.contains(&artifact.artifact) {
                    cites.push(artifact.artifact.clone());
                    continue;
                }
                if cites_one {
                    self.unplanned(
                        format!("artifact {} {}", piece.id, artifact.artifact),
                        Why::NoCommand,
                        format!(
                            "a second Artifact the evidence cites, {}: an Artifact is made only for evidence that cites none (W53)",
                            artifact.artifact
                        ),
                    );
                    continue;
                }
                let element = self.document.get(&artifact.artifact);
                let named_by_a_term = element
                    .and_then(|element| element.name())
                    .is_some_and(|name| name.is_expression_lang_string());
                if named_by_a_term {
                    self.unplanned(
                        format!("term name {} {}", piece.id, artifact.artifact),
                        Why::NoCommand,
                        "an Artifact's name that is a term (an ExpressionLangString, L8): every edit writes a plain text",
                    );
                }
                for (key, word) in [
                    (af_gsn::evidence::OWNER_KEY, "owner"),
                    (af_gsn::evidence::STATUS_KEY, "status"),
                ] {
                    if element.is_some_and(|element| texts::tag_names_a_term(element, key)) {
                        self.unplanned(
                            format!("term {word} {} {}", piece.id, artifact.artifact),
                            Why::NoCommand,
                            "an Artifact's owner or status that is a term (an ExpressionLangString, L8): every edit writes a plain text",
                        );
                    }
                }
                // Its name in the language it is read as, as a node's
                // (#1362); then the others, in no language.
                // Each as the edit holds it, without the space around it: a
                // field of spaces alone is none, as typed it sets nothing.
                let name = element.and_then(texts::name);
                let trimmed = |text: String| text.trim().to_owned();
                let fields = [
                    (
                        ArtifactField::Name,
                        name.map(|(language, text)| (trimmed(text), Some(language))),
                        "name",
                    ),
                    (
                        ArtifactField::Version,
                        artifact.version.clone().map(|text| (trimmed(text), None)),
                        "version",
                    ),
                    (
                        ArtifactField::Date,
                        artifact.date.clone().map(|text| (trimmed(text), None)),
                        "date",
                    ),
                    (
                        ArtifactField::Owner,
                        artifact.owner.clone().map(|text| (trimmed(text), None)),
                        "owner",
                    ),
                    (
                        ArtifactField::Status,
                        artifact.status.clone().map(|text| (trimmed(text), None)),
                        "status",
                    ),
                ];
                if fields
                    .iter()
                    .all(|(_, text, _)| text.as_ref().is_none_or(|(text, _)| text.is_empty()))
                {
                    // One named by a term alone is reported by its name.
                    if !named_by_a_term {
                        self.unplanned(
                            format!("artifact {} {}", piece.id, artifact.artifact),
                            Why::NoCommand,
                            "a citation of an Artifact with no name, version, date, owner or status: one is made only as one of them is set (W53, W112)",
                        );
                    }
                    continue;
                }
                cites_one = true;
                made.insert(artifact.artifact.clone());
                let mut first = true;
                for (field, text, word) in fields {
                    let Some((text, language)) = text.filter(|(text, _)| !text.is_empty()) else {
                        continue;
                    };
                    self.step(
                        format!("artifact {word} {} {}", piece.id, artifact.artifact),
                        Command::SetEvidenceArtifact {
                            evidence: piece.id.clone(),
                            artifact: (!first).then(|| artifact.artifact.clone()),
                            new_package_name: EVIDENCE_PACKAGE.to_owned(),
                            new_package_language: None,
                            field,
                            text,
                            language,
                        },
                        if first {
                            Made::Artifact(artifact.artifact.clone())
                        } else {
                            Made::Nothing
                        },
                    );
                    first = false;
                }
            }
            for element in cites {
                self.cite(&piece.id, &element);
            }
            for artifact in &piece.artifacts {
                if made.contains(&artifact.artifact) && covering.insert(artifact.artifact.clone()) {
                    if af_registers::covers::covers_unread(self.document, &artifact.artifact) {
                        self.unplanned(
                            format!("covers {} unread", artifact.artifact),
                            Why::NoCommand,
                            "a report covering something in another file, or no Artifact: what a report covers is set as an input of this file (W106)",
                        );
                    }
                    self.covers(&artifact.artifact, &artifact.covers, &mut inputs);
                }
            }
        }
        for (piece, resource) in later {
            if made.contains(&resource) {
                self.cite(&piece, &resource);
            } else {
                self.unplanned(
                    format!("location {piece} {resource}"),
                    Why::NoCommand,
                    "a further Resource the evidence cites: a location makes one only for evidence that cites none (W45)",
                );
            }
        }
    }

    /// W106: what the report `artifact` examined, each input by its key at a
    /// version, named the first time (`inputs` holds those named).
    fn covers(
        &mut self,
        artifact: &str,
        covers: &[af_registers::covers::Covered],
        inputs: &mut HashSet<String>,
    ) {
        for covered in covers {
            let (Some(key), Some(version)) = (&covered.key, &covered.version) else {
                self.unplanned(
                    format!("covers {artifact} {}", covered.input),
                    Why::NoCommand,
                    "an input with no key or no version: what a report covers is set with both (W106)",
                );
                continue;
            };
            let first = inputs.insert(key.clone());
            self.step(
                format!("covers {artifact} {key}"),
                Command::SetCovers {
                    artifact: artifact.to_owned(),
                    key: key.clone(),
                    name: covered.name.clone().filter(|_| first),
                    language: first.then(|| {
                        covered
                            .name_language
                            .clone()
                            .unwrap_or_else(|| ENGLISH.to_owned())
                    }),
                    version: Some(version.clone()),
                },
                Made::Nothing,
            );
        }
    }

    /// W101: the evidence `evidence` cites `element`, which an earlier
    /// step made for another piece of evidence.
    fn cite(&mut self, evidence: &str, element: &str) {
        self.step(
            format!("cite {evidence} {element}"),
            Command::CiteEvidence {
                evidence: evidence.to_owned(),
                element: element.to_owned(),
            },
            Made::Nothing,
        );
    }

    fn case(&mut self) {
        let Some(root) = self.document.roots().next() else {
            return;
        };
        let id = root.id().as_str().to_owned();
        if let Some(name) = root.name() {
            let text = name.content().unwrap_or_default().to_owned();
            let language = name
                .lang()
                .filter(|lang| !lang.is_empty())
                .map(str::to_owned);
            // A pattern's name is a topic of its description (W77).
            let command = if self.pattern {
                Command::SetPatternText {
                    topic: PatternTopic::Name,
                    text,
                    language: language.unwrap_or_else(|| ENGLISH.to_owned()),
                }
            } else {
                Command::SetCaseName {
                    element: id.clone(),
                    name: text,
                    language,
                }
            };
            self.step(format!("case name {id}"), command, Made::Nothing);
        }
        self.package_description(root, &id);
        self.further_descriptions(root, &id);
    }
}

#[cfg(test)]
mod tests {
    use std::collections::{HashMap, HashSet, VecDeque};
    use std::sync::mpsc;
    use std::time::Duration;

    use af_gsn::view::{Edge, EdgeKind, View};

    use super::{Plan, Planner, makers};

    fn edge(from: &str, to: &str, kind: EdgeKind, relationship: &str) -> Edge {
        Edge {
            from: from.to_owned(),
            to: to.to_owned(),
            to_relationship: kind == EdgeKind::Challenge,
            kind,
            relationship: relationship.to_owned(),
            multiplicity: None,
            defeated: false,
        }
    }

    #[test]
    fn as_many_resources_as_can_be_have_a_piece_that_makes_them() {
        // W45: the first piece makes R2, for the second can make R1 alone;
        // the fourth makes nothing, for R3 has its maker.
        let wanted: Vec<Vec<String>> = [vec!["R1", "R2"], vec!["R1"], vec!["R2", "R3"], vec!["R3"]]
            .into_iter()
            .map(|of| of.into_iter().map(str::to_owned).collect())
            .collect();
        let makers = makers(&wanted);
        let of = |resource: &str| makers.get(resource).copied();
        assert_eq!((of("R1"), of("R2"), of("R3")), (Some(1), Some(0), Some(2)));
    }

    #[test]
    fn a_challenge_from_what_is_no_node_ends_the_search_for_challenges() {
        // No file is known to draw one: the view draws a challenge only from
        // a node it places. Were one drawn, the search must still end.
        let (done, finished) = mpsc::channel();
        std::thread::spawn(move || {
            let document = match af_gsn::commands::new_case("Case", "Module") {
                Ok(new) => new.document,
                Err(error) => panic!("setup: {error}"),
            };
            let view = View {
                edges: vec![
                    edge("G1", "Sn1", EdgeKind::SupportedBy, "R1"),
                    edge("ghost", "R1", EdgeKind::Challenge, "K1"),
                ],
                ..View::default()
            };
            let mut planner = Planner {
                document: &document,
                pattern: false,
                view,
                plan: Plan::default(),
                planned: HashSet::new(),
                drawn: HashSet::new(),
                aways: VecDeque::new(),
                late: Vec::new(),
                placed: HashMap::new(),
                moved_lines: HashMap::new(),
                made_public: HashSet::new(),
                interfaces_made: HashSet::new(),
                deferred: Vec::new(),
            };
            planner.away_and_challenges();
            let unplanned: Vec<String> = planner
                .plan
                .unplanned
                .iter()
                .map(|unplanned| unplanned.construct.clone())
                .collect();
            let _ = done.send(unplanned);
        });
        let unplanned = finished
            .recv_timeout(Duration::from_secs(20))
            .unwrap_or_else(|_| panic!("the search for challenges did not end"));
        assert!(
            unplanned.contains(&"node ghost".to_owned()),
            "{unplanned:?}"
        );
    }
}
