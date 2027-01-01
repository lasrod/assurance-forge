//! RB4: the rebuilt case compared with the sample by meaning. Element kinds,
//! texts by language, the marks, the lines the view draws, what each away
//! element and reference stands for, ACPs, the modules, their interfaces and
//! names, the contract modules, the evidence's locations and its Artifacts' names,
//! versions, dates and what each covers, the glossary, and a pattern's
//! description. Not the SACM ids, the order, or the form of a relationship: nodes are paired
//! by the step that made each, so the ids never meet.

use std::collections::{BTreeSet, HashMap};

use af_gsn::view::{self, Edge, EdgeKind, LOWER_BOUND_KEY, Node, NodeKind, UPPER_BOUND_KEY, View};
use sacm::model::{Document, ElementKind as SacmKind, SacmElement};

use crate::plan::{self, argument_packages, cited_through, contract_modules, participant_package};
use crate::texts::{self, ENGLISH};

mod glossary;

/// One difference: the construct, as a plan step names it, and what differs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Difference {
    pub construct: String,
    pub code: &'static str,
    pub detail: String,
}

/// The codes of the differences: each says what differs.
pub const NOT_MADE: &str = "REBUILD-NOT-MADE";
pub const KIND: &str = "REBUILD-KIND";
pub const TEXT: &str = "REBUILD-TEXT";
pub const MARK: &str = "REBUILD-MARK";
pub const LINE: &str = "REBUILD-LINE";
pub const AWAY: &str = "REBUILD-AWAY";
pub const REFERENCE: &str = "REBUILD-REFERENCE";
pub const ACP: &str = "REBUILD-ACP";
pub const MODULE: &str = "REBUILD-MODULE";
pub const INTERFACE: &str = "REBUILD-INTERFACE";
pub const EXTRA: &str = "REBUILD-EXTRA";
pub const EVIDENCE: &str = "REBUILD-EVIDENCE";
pub const CASE: &str = "REBUILD-CASE";
pub const GLOSSARY: &str = "REBUILD-GLOSSARY";
pub const PATTERN: &str = "REBUILD-PATTERN";

struct Compare<'a> {
    sample: &'a Document,
    rebuilt: &'a Document,
    sv: View,
    rv: View,
    map: &'a HashMap<String, String>,
    back: HashMap<String, String>,
    /// The sample's nodes the rebuilt case holds in another module.
    misplaced: BTreeSet<String>,
    found: Vec<Difference>,
}

/// What differs between `sample` and `rebuilt`, by `map`, which gives each
/// sample id made the rebuilt case's id for it.
pub fn compare(
    sample: &Document,
    rebuilt: &Document,
    map: &HashMap<String, String>,
) -> Vec<Difference> {
    let back = reverse(map);
    let mut compare = Compare {
        sample,
        rebuilt,
        sv: view::view(sample, ENGLISH),
        rv: view::view(rebuilt, ENGLISH),
        map,
        back,
        misplaced: BTreeSet::new(),
        found: Vec::new(),
    };
    compare.nodes();
    compare.lines();
    compare.acps();
    compare.modules();
    compare.evidence();
    compare.case();
    compare.glossary();
    compare.pattern_topics();
    // Two Solutions citing one report cover the same: said once.
    let mut covers = BTreeSet::new();
    compare.found.retain(|difference| {
        !difference.construct.starts_with("covers ") || covers.insert(difference.construct.clone())
    });
    compare.found
}

/// Whether `id` is one of the new case's own (`rebuild:case`, `rebuild:module`,
/// `rebuild:goal`), which the sample's root, first module and first goal
/// share when the plan adopts them.
fn new_cases_own(id: &str) -> bool {
    id.starts_with("rebuild:")
}

/// Each rebuilt id to the sample id it was made for, the same from one run
/// to the next: the new case's own are left out, so an element the sample
/// adopted is named by the sample's id, and one it did not by its own; of
/// several sample ids made one (lines a Strategy's one inference holds,
/// W3), the first in order.
fn reverse(map: &HashMap<String, String>) -> HashMap<String, String> {
    let sorted: std::collections::BTreeMap<&String, &String> =
        map.iter().filter(|(was, _)| !new_cases_own(was)).collect();
    let mut back = HashMap::new();
    for (was, is) in sorted {
        back.entry(is.clone()).or_insert_with(|| was.clone());
    }
    back
}

/// The rebuilt ids made for the sample's: not the new case's own, which
/// are made for it only when the sample adopts them (and are then in the
/// map by the sample's id too).
fn made_for_the_sample(map: &HashMap<String, String>) -> BTreeSet<&str> {
    map.iter()
        .filter(|(was, _)| !new_cases_own(was))
        .map(|(_, is)| is.as_str())
        .collect()
}

fn mapped<'m>(map: &'m HashMap<String, String>, id: &str) -> Option<&'m str> {
    map.get(id).map(String::as_str)
}

impl Compare<'_> {
    fn differ(&mut self, construct: String, code: &'static str, detail: String) {
        self.found.push(Difference {
            construct,
            code,
            detail,
        });
    }

    fn node<'v>(view: &'v View, id: &str) -> Option<&'v Node> {
        view.nodes
            .iter()
            .chain(&view.descriptions)
            .find(|node| node.id == id)
    }

    /// `id` of the sample, as the rebuilt case's id, or `id` unchanged when
    /// it was not made: then it matches nothing.
    fn to_rebuilt(&self, id: &str) -> String {
        mapped(self.map, id).map_or_else(|| format!("unmade:{id}"), str::to_owned)
    }

    fn texts(&mut self, s: &Node, r: &Node) {
        let id = &s.id;
        // A choice draws neither identifier nor name (Table 1:3-1): its one
        // text is its label, its statement (W84).
        let choice = s.kind == NodeKind::Choice;
        if s.identifier != r.identifier && !choice {
            self.differ(
                format!("identifier {id}"),
                TEXT,
                format!(
                    "identifier {:?} rebuilt as {:?}",
                    s.identifier, r.identifier
                ),
            );
        }
        let term = |node: &Node| node.term.as_ref().map(|context| context.term.clone());
        if term(s).map(|term| self.to_rebuilt(&term)) != term(r) {
            self.differ(
                format!("term context {id}"),
                TEXT,
                format!("names {:?}, rebuilt naming {:?}", term(s), term(r)),
            );
        }
        let participant = (
            texts::alike(texts::participant(self.sample, &s.id)),
            texts::alike(texts::participant(self.rebuilt, &r.id)),
        );
        if participant.0 != participant.1 {
            self.differ(
                format!("participant {id}"),
                TEXT,
                format!(
                    "participant {:?} rebuilt as {:?}",
                    participant.0, participant.1
                ),
            );
        }
        // Its other texts are those of what it cites.
        if s.away.is_some() {
            return;
        }
        if choice {
            for key in [LOWER_BOUND_KEY, UPPER_BOUND_KEY] {
                let bound = |document: &Document, id: &str| {
                    document
                        .get(id)
                        .map(|element| view::choice_bound_tags(element, key))
                };
                let (a, b) = (bound(self.sample, &s.id), bound(self.rebuilt, &r.id));
                if a != b {
                    self.differ(
                        format!("choice bound {id}"),
                        MARK,
                        format!("{key} {a:?} rebuilt as {b:?}"),
                    );
                }
            }
        }
        let s_name = texts::name_alike(self.sample.get(id).and_then(texts::name));
        let r_name = texts::name_alike(self.rebuilt.get(&r.id).and_then(texts::name));
        let (s_statement, r_statement) = self.descriptions(id, &r.id);
        if s_name != r_name && !choice {
            self.differ(
                format!("name {id}"),
                TEXT,
                format!("name {s_name:?} rebuilt as {r_name:?}"),
            );
        }
        let languages: BTreeSet<&String> = s_statement.keys().chain(r_statement.keys()).collect();
        for language in languages {
            let (a, b) = (s_statement.get(language), r_statement.get(language));
            if a != b {
                self.differ(
                    format!("statement@{language} {id}"),
                    TEXT,
                    format!("statement in {language} {a:?} rebuilt as {b:?}"),
                );
            }
        }
    }

    fn nodes(&mut self) {
        let sample_nodes: Vec<Node> = self
            .sv
            .nodes
            .iter()
            .chain(&self.sv.descriptions)
            .cloned()
            .collect();
        let mut misplaced: HashMap<String, (Option<String>, Option<String>)> = HashMap::new();
        for s in &sample_nodes {
            let Some(r) = mapped(self.map, &s.id).and_then(|r| Self::node(&self.rv, r)) else {
                continue;
            };
            let module = s.module.as_deref().map(|module| self.to_rebuilt(module));
            if module.as_deref() != r.module.as_deref() {
                misplaced.insert(s.id.clone(), (s.module.clone(), r.module.clone()));
            }
        }
        self.misplaced = misplaced.keys().cloned().collect();
        for s in &sample_nodes {
            let id = &s.id;
            let Some(r) = mapped(self.map, id)
                .and_then(|r| Self::node(&self.rv, r))
                .cloned()
            else {
                self.differ(
                    format!("node {id}"),
                    NOT_MADE,
                    format!("{:?} {} is not in the rebuilt case", s.kind, s.identifier),
                );
                continue;
            };
            if s.kind != r.kind {
                self.differ(
                    format!("kind {id}"),
                    KIND,
                    format!("{:?} rebuilt as {:?}", s.kind, r.kind),
                );
            }
            self.texts(s, &r);
            for (word, a, b) in [
                ("undeveloped", s.undeveloped, r.undeveloped),
                (
                    "supported by contract",
                    s.supported_by_contract,
                    r.supported_by_contract,
                ),
                ("uninstantiated", s.uninstantiated, r.uninstantiated),
                ("defeated", s.defeated, r.defeated),
                ("public", s.public, r.public),
            ] {
                // Public in the module it was made in: what the module's
                // difference says. An away element is public when its own
                // module's interface publishes it (R26), which `modules`
                // compares.
                let said = word == "public" && (self.misplaced.contains(id) || s.away.is_some());
                if a != b && !said {
                    // An away element shows the marks of what it cites (MX3,
                    // MX4, DF7): named by that; its uninstantiated mark is
                    // its own (R13, R19).
                    let at = match &s.away {
                        Some(away) if word != "uninstantiated" => &away.cites,
                        _ => id,
                    };
                    self.differ(
                        format!("{word} {at}"),
                        MARK,
                        format!("{word}: {a} rebuilt as {b}"),
                    );
                }
            }

            match (&s.away, &r.away) {
                (None, None) => {}
                (Some(a), Some(b)) => {
                    if self.to_rebuilt(&a.cites) != b.cites {
                        self.differ(
                            format!("away {id}"),
                            AWAY,
                            format!(
                                "cites {}, rebuilt citing {:?}",
                                a.cites,
                                self.back.get(&b.cites)
                            ),
                        );
                    }
                    // Through an interface's citation or citing the element
                    // itself: one meaning with two forms (R20 of the mapping
                    // record, decided on 17 December 2026), so the form is
                    // not compared.
                }
                _ => self.differ(
                    format!("away {id}"),
                    AWAY,
                    format!("away: {} rebuilt as {}", s.away.is_some(), r.away.is_some()),
                ),
            }
            let s_ref = s
                .reference
                .as_ref()
                .map(|reference| self.to_rebuilt(&reference.names));
            let r_ref = r
                .reference
                .as_ref()
                .map(|reference| reference.names.clone());
            if s_ref != r_ref {
                self.differ(
                    format!("reference {id}"),
                    REFERENCE,
                    "names another module".to_owned(),
                );
            }
        }
        // A node in another module than the sample's, where the argument
        // crosses into it: not each node below, which follows it there.
        let mut boundary: Vec<(String, String)> = Vec::new();
        for (id, places) in &misplaced {
            let followed = self.sv.edges.iter().any(|edge| {
                edge.to == *id
                    && matches!(edge.kind, EdgeKind::SupportedBy | EdgeKind::InContextOf)
                    && misplaced.get(&edge.from) == Some(places)
            });
            if !followed {
                let rebuilt = places.1.as_deref().and_then(|m| self.back.get(m)).cloned();
                boundary.push((
                    id.clone(),
                    format!("in module {:?}, rebuilt in {rebuilt:?}", places.0),
                ));
            }
        }
        boundary.sort();
        for (id, detail) in boundary {
            self.differ(format!("module {id}"), MODULE, detail);
        }
        let made = made_for_the_sample(self.map);
        let extra: Vec<(String, String)> = self
            .rv
            .nodes
            .iter()
            .chain(&self.rv.descriptions)
            .filter(|node| !made.contains(node.id.as_str()))
            .map(|node| (format!("{:?}", node.kind), node.identifier.clone()))
            .collect();
        for (kind, identifier) in extra {
            self.differ(
                format!("extra {kind} {identifier}"),
                EXTRA,
                format!("the rebuilt case holds a {kind} {identifier} the sample does not"),
            );
        }
    }

    /// A line as a key: its kind and ends, the end of a challenged line being
    /// that line's ends.
    fn key(view: &View, edge: &Edge, at: &dyn Fn(&str) -> String) -> (String, String, String) {
        let to = if edge.to_relationship {
            view.edges
                .iter()
                .find(|line| line.relationship == edge.to)
                .map_or_else(
                    || format!("line:{}", edge.to),
                    |line| format!("line:{}>{}", at(&line.from), at(&line.to)),
                )
        } else {
            at(&edge.to)
        };
        (format!("{:?}", edge.kind), at(&edge.from), to)
    }

    fn lines(&mut self) {
        let map = self.map;
        let to_rebuilt =
            |id: &str| mapped(map, id).map_or_else(|| format!("unmade:{id}"), str::to_owned);
        let same = |id: &str| id.to_owned();
        // Each rebuilt line pairs with one of the sample's: a second line
        // with the same ends is left over, and reported.
        let mut rebuilt: HashMap<(String, String, String), Vec<&Edge>> = HashMap::new();
        for edge in &self.rv.edges {
            rebuilt
                .entry(Self::key(&self.rv, edge, &same))
                .or_default()
                .push(edge);
        }
        let mut found = Vec::new();
        let mut pairs = Vec::new();
        let mut unpaired = Vec::new();
        for edge in &self.sv.edges {
            let key = Self::key(&self.sv, edge, &to_rebuilt);
            match rebuilt
                .get_mut(&key)
                .and_then(|edges| (!edges.is_empty()).then(|| edges.remove(0)))
            {
                Some(r) => pairs.push((edge, r)),
                None => unpaired.push((edge, key)),
            }
        }
        // Of what is left, the same ends joined by a line of another kind:
        // one difference, not a line lost and another extra.
        for (edge, key) in unpaired {
            let other = rebuilt
                .iter()
                .filter(|(other, edges)| other.1 == key.1 && other.2 == key.2 && !edges.is_empty())
                .map(|(other, _)| other.clone())
                .min();
            let drawn = other
                .and_then(|other| rebuilt.get_mut(&other))
                .map(|edges| edges.remove(0));
            found.push(Difference {
                construct: format!("line {} {}>{}", edge.relationship, edge.from, edge.to),
                code: LINE,
                detail: format!(
                    "{:?} line from {} to {} {}",
                    edge.kind,
                    edge.from,
                    edge.to,
                    drawn.map_or_else(
                        || "is not drawn".to_owned(),
                        |other| format!("drawn as {:?}", other.kind)
                    )
                ),
            });
        }
        for (edge, r) in pairs {
            if edge.defeated != r.defeated {
                found.push(Difference {
                    construct: format!("defeated {}", edge.relationship),
                    code: MARK,
                    detail: format!("defeated: {} rebuilt as {}", edge.defeated, r.defeated),
                });
            }
            let described = |document: &Document, edge: &Edge| {
                document
                    .get(&edge.relationship)
                    .map(|line| texts::alike(texts::statement(line)))
                    .unwrap_or_default()
            };
            let descriptions = (described(self.sample, edge), described(self.rebuilt, r));
            if descriptions.0 != descriptions.1 {
                found.push(Difference {
                    construct: format!("line description {}", edge.relationship),
                    code: TEXT,
                    detail: format!(
                        "description {:?} rebuilt as {:?}",
                        descriptions.0, descriptions.1
                    ),
                });
            }
            let label = |document: &Document, edge: &Edge| {
                let shown = edge.multiplicity.as_ref().and_then(|m| m.label.as_ref());
                shown.map(|_| texts::alike(texts::multiplicity_label(document, &edge.to)))
            };
            let labels = (label(self.sample, edge), label(self.rebuilt, r));
            if labels.0 != labels.1 {
                found.push(Difference {
                    construct: format!("multiplicity label {}", edge.to),
                    code: MARK,
                    detail: format!("label {:?} rebuilt as {:?}", labels.0, labels.1),
                });
            }
            let ball = |edge: &Edge| edge.multiplicity.as_ref().map(|ball| ball.kind);
            if ball(edge) != ball(r) {
                found.push(Difference {
                    construct: format!(
                        "multiplicity {} {}>{}",
                        edge.relationship, edge.from, edge.to
                    ),
                    code: MARK,
                    detail: format!("{:?} rebuilt as {:?}", edge.multiplicity, r.multiplicity),
                });
            }
        }
        for edge in rebuilt.values().flatten() {
            let from = self
                .back
                .get(&edge.from)
                .cloned()
                .unwrap_or_else(|| edge.from.clone());
            let to = self
                .back
                .get(&edge.to)
                .cloned()
                .unwrap_or_else(|| edge.to.clone());
            found.push(Difference {
                construct: format!("extra line {from}>{to}"),
                code: EXTRA,
                detail: format!(
                    "the rebuilt case draws a {:?} line the sample does not",
                    edge.kind
                ),
            });
        }
        found.sort_by(|a, b| a.construct.cmp(&b.construct));
        self.found.extend(found);
    }

    fn acps(&mut self) {
        let rebuilt: BTreeSet<(String, String, String)> = self
            .rv
            .acps
            .iter()
            .map(|acp| (acp.from.clone(), acp.to.clone(), acp.claim.clone()))
            .collect();
        let mut sample = BTreeSet::new();
        let mut found = Vec::new();
        for acp in &self.sv.acps {
            let key = (
                self.to_rebuilt(&acp.from),
                self.to_rebuilt(&acp.to),
                self.to_rebuilt(&acp.claim),
            );
            if !rebuilt.contains(&key) {
                found.push(Difference {
                    construct: format!("acp {} {}", acp.relationship, acp.claim),
                    code: ACP,
                    detail: format!(
                        "the ACP {} on {}>{} is not there",
                        acp.label, acp.from, acp.to
                    ),
                });
            }
            sample.insert(key);
        }
        for acp in &self.rv.acps {
            let key = (acp.from.clone(), acp.to.clone(), acp.claim.clone());
            if !sample.contains(&key) {
                let back = |id: &str| self.back.get(id).cloned().unwrap_or_else(|| id.to_owned());
                found.push(Difference {
                    construct: format!(
                        "extra acp {}>{} {}",
                        back(&acp.from),
                        back(&acp.to),
                        back(&acp.claim)
                    ),
                    code: EXTRA,
                    detail: format!(
                        "the rebuilt case holds an ACP {} the sample does not",
                        acp.label
                    ),
                });
            }
        }
        self.found.extend(found);
    }

    /// The name of `id`, with the language it is read as (RB4: texts by
    /// language).
    fn name_of(document: &Document, id: &str) -> Option<(String, String)> {
        texts::name_alike(document.get(id).and_then(texts::name))
    }

    /// What the interfaces of `package` publish, each read through to the
    /// element (R20), and their names.
    fn published(document: &Document, package: &str) -> (BTreeSet<String>, BTreeSet<String>) {
        let mut cited = BTreeSet::new();
        let mut names = BTreeSet::new();
        for interface in document.elements().filter(|element| {
            element.kind() == SacmKind::ArgumentPackageInterface
                && element.implements().map(|id| id.as_str()) == Some(package)
        }) {
            names.insert(
                interface
                    .name()
                    .and_then(|name| name.content())
                    .unwrap_or_default()
                    .to_owned(),
            );
            for citation in interface.children().filter(|child| child.is_citation()) {
                cited.insert(cited_through(document, citation.id().as_str()));
            }
        }
        (cited, names)
    }

    fn modules(&mut self) {
        let packages: Vec<(String, Option<String>)> = argument_packages(self.sample)
            .iter()
            .map(|package| {
                (
                    package.id().as_str().to_owned(),
                    package
                        .parent()
                        .filter(|parent| parent.kind() == SacmKind::ArgumentPackage)
                        .map(|parent| parent.id().as_str().to_owned()),
                )
            })
            .collect();
        for (id, parent) in &packages {
            let Some(r) = mapped(self.map, id).map(str::to_owned) else {
                self.differ(
                    format!("module {id}"),
                    NOT_MADE,
                    "the module is not in the rebuilt case".to_owned(),
                );
                continue;
            };
            let (a, b) = (
                Self::name_of(self.sample, id),
                Self::name_of(self.rebuilt, &r),
            );
            if a != b {
                let construct = if self.plan_first(id) {
                    format!("module name {id}")
                } else {
                    format!("module {id}")
                };
                self.differ(construct, TEXT, format!("name {a:?} rebuilt as {b:?}"));
            }
            let r_parent = self
                .rebuilt
                .get(r.as_str())
                .and_then(|package| package.parent())
                .filter(|parent| parent.kind() == SacmKind::ArgumentPackage)
                .map(|parent| parent.id().as_str().to_owned());
            if parent.as_deref().map(|parent| self.to_rebuilt(parent)) != r_parent {
                self.differ(
                    format!("module place {id}"),
                    MODULE,
                    format!("inside {parent:?}, rebuilt elsewhere"),
                );
            }
            self.description(id, &r);
            // What is published from the module it was made in, not its
            // own, is what the node's module difference says.
            let (mut s_cited, s_names) = Self::published(self.sample, id);
            let (mut r_cited, r_names) = Self::published(self.rebuilt, &r);
            s_cited.retain(|cited| !self.misplaced.contains(cited));
            r_cited.retain(|cited| {
                self.back
                    .get(cited)
                    .is_none_or(|sample| !self.misplaced.contains(sample))
            });
            for cited in &s_cited {
                if !r_cited.contains(&self.to_rebuilt(cited)) {
                    self.differ(
                        format!("interface {id} publishes {cited}"),
                        INTERFACE,
                        format!("the interface of {id} does not publish {cited}"),
                    );
                }
            }
            for cited in &r_cited {
                if !s_cited.iter().any(|s| self.to_rebuilt(s) == *cited) {
                    let named = self
                        .back
                        .get(cited)
                        .cloned()
                        .unwrap_or_else(|| cited.clone());
                    self.differ(
                        format!("interface {id} publishes {named}"),
                        INTERFACE,
                        format!(
                            "the rebuilt interface of {id} publishes {named}, the sample's does not"
                        ),
                    );
                }
            }
            // With no interface made, only what it would publish differs.
            if s_names != r_names && !r_names.is_empty() {
                let sample_interface = self
                    .sample
                    .elements()
                    .find(|element| {
                        element.kind() == SacmKind::ArgumentPackageInterface
                            && element.implements().map(|i| i.as_str()) == Some(id.as_str())
                    })
                    .map(|element| element.id().as_str().to_owned())
                    .unwrap_or_default();
                self.differ(
                    format!("interface name {sample_interface}"),
                    INTERFACE,
                    format!("interface named {s_names:?}, rebuilt {r_names:?}"),
                );
            }
        }
        for binding in contract_modules(self.sample) {
            let id = binding.id().as_str().to_owned();
            let Some(r) = mapped(self.map, &id).map(str::to_owned) else {
                continue;
            };
            let (a, b) = (
                Self::name_of(self.sample, &id),
                Self::name_of(self.rebuilt, &r),
            );
            if a != b {
                self.differ(
                    format!("contract module {id}"),
                    TEXT,
                    format!("name {a:?} rebuilt as {b:?}"),
                );
            }
            let s: BTreeSet<String> = binding
                .participant_packages()
                .iter()
                .map(|p| self.to_rebuilt(&participant_package(self.sample, p.as_str())))
                .collect();
            let rb: BTreeSet<String> = self
                .rebuilt
                .get(r.as_str())
                .map(|element| {
                    element
                        .participant_packages()
                        .iter()
                        .map(|p| participant_package(self.rebuilt, p.as_str()))
                        .collect()
                })
                .unwrap_or_default();
            if s != rb {
                self.differ(
                    format!("contract module {id}"),
                    MODULE,
                    "relates other modules".to_owned(),
                );
            }
            self.description(&id, &r);
        }
        let made = made_for_the_sample(self.map);
        let extra: Vec<String> = argument_packages(self.rebuilt)
            .iter()
            .chain(contract_modules(self.rebuilt).iter())
            .filter(|package| !made.contains(package.id().as_str()))
            .map(|package| {
                Self::name_of(self.rebuilt, package.id().as_str())
                    .map(|(_, text)| text)
                    .unwrap_or_default()
            })
            .collect();
        for name in extra {
            self.differ(
                format!("extra module {name}"),
                EXTRA,
                format!("the rebuilt case holds a module {name:?} the sample does not"),
            );
        }
    }

    fn plan_first(&self, id: &str) -> bool {
        self.map
            .get(plan::NEW_MODULE)
            .is_some_and(|new| self.map.get(id) == Some(new))
    }

    fn description(&mut self, id: &str, rebuilt: &str) {
        let (first_a, first_b) = self.descriptions(id, rebuilt);
        if first_a != first_b {
            self.differ(
                format!("description {id}"),
                TEXT,
                format!("description {first_a:?} rebuilt as {first_b:?}"),
            );
        }
    }

    /// Compare further descriptions in file order. The first is a statement
    /// on a node, checked language by language, and a description on a package.
    fn descriptions(&mut self, id: &str, rebuilt: &str) -> (texts::Texts, texts::Texts) {
        let every = |element: Option<SacmElement<'_>>| -> Vec<texts::Texts> {
            element
                .map(texts::every_description)
                .unwrap_or_default()
                .into_iter()
                .map(texts::alike)
                .collect()
        };
        let mut a = every(self.sample.get(id)).into_iter();
        let mut b = every(self.rebuilt.get(rebuilt)).into_iter();
        let (first_a, first_b) = (a.next().unwrap_or_default(), b.next().unwrap_or_default());
        // Every description after the first, as the plan names them.
        let (further_a, further_b): (Vec<_>, Vec<_>) = (a.collect(), b.collect());
        if further_a != further_b {
            self.differ(
                format!("descriptions {id}"),
                TEXT,
                format!("further descriptions {further_a:?} rebuilt as {further_b:?}"),
            );
        }
        (first_a, first_b)
    }

    /// Each location and each Artifact a piece of evidence cites, by the
    /// Resource or the Artifact: `location <piece> <resource>`, `artifact
    /// <piece> <artifact>`, as the plan names what it does not make.
    fn evidence(&mut self) {
        let s = af_registers::evidence::evidence(self.sample, &self.sv, ENGLISH);
        let r = af_registers::evidence::evidence(self.rebuilt, &self.rv, ENGLISH);
        let rebuilt: HashMap<&str, &af_registers::evidence::Evidence> =
            r.iter().map(|piece| (piece.id.as_str(), piece)).collect();
        let mut found = Vec::new();
        for piece in &s {
            let Some(other) = mapped(self.map, &piece.id).and_then(|id| rebuilt.get(id)) else {
                continue;
            };
            // Its texts; what other evidence cites it too (EV8) is compared
            // apart, as `citers`, for a citation another piece's step did
            // not make changes that alone.
            let location = |document: &Document, location: &af_registers::evidence::Location| {
                texts::alike(texts::location(document, &location.resource))
            };
            let mut paired = BTreeSet::new();
            for at in &piece.locations {
                let a = location(self.sample, at);
                let b = mapped(self.map, &at.resource).and_then(|resource| {
                    other
                        .locations
                        .iter()
                        .find(|location| location.resource == resource)
                });
                if let Some(b) = b {
                    paired.insert(b.resource.clone());
                    let mut citers = (at.shared_with.clone(), b.shared_with.clone());
                    citers.0.sort_unstable();
                    citers.1.sort_unstable();
                    if citers.0 != citers.1 {
                        found.push(Difference {
                            construct: format!("citers {} {}", piece.id, at.resource),
                            code: EVIDENCE,
                            detail: format!(
                                "the other evidence citing it {:?} rebuilt as {:?}",
                                citers.0, citers.1
                            ),
                        });
                    }
                }
                let b = b.map(|b| location(self.rebuilt, b));
                // One that is a term alone makes no Resource: the plan
                // reports the term (L8).
                let a_term =
                    a.is_empty() && texts::location_names_a_term(self.sample, &at.resource);
                if Some(&a) != b.as_ref() && !a_term {
                    found.push(Difference {
                        construct: format!("location {} {}", piece.id, at.resource),
                        code: EVIDENCE,
                        detail: format!("location {a:?} rebuilt as {b:?}"),
                    });
                }
            }
            for extra in other
                .locations
                .iter()
                .filter(|location| !paired.contains(&location.resource))
            {
                found.push(Difference {
                    construct: format!("extra location {} {}", piece.id, extra.resource),
                    code: EXTRA,
                    detail: format!(
                        "the rebuilt case's evidence cites a location {:?} the sample's does not",
                        extra.text
                    ),
                });
            }
            let mut paired = BTreeSet::new();
            // Its name by the language it is read as (#1362), its version,
            // its date, its owner and its status.
            for at in &piece.artifacts {
                let a = (
                    Self::name_of(self.sample, &at.artifact),
                    at.version.clone(),
                    at.date.clone(),
                    at.owner.clone(),
                    at.status.clone(),
                );
                let b = mapped(self.map, &at.artifact).and_then(|artifact| {
                    other
                        .artifacts
                        .iter()
                        .find(|cited| cited.artifact == artifact)
                });
                if let Some(b) = b {
                    paired.insert(b.artifact.clone());
                }
                let b = b.map(|b| {
                    (
                        Self::name_of(self.rebuilt, &b.artifact),
                        b.version.clone(),
                        b.date.clone(),
                        b.owner.clone(),
                        b.status.clone(),
                    )
                });
                // One named by a term alone is not made: the plan reports
                // the term (L8), and a version or a date is compared.
                let a_term = a.1.is_none()
                    && a.2.is_none()
                    && a.3.is_none()
                    && a.4.is_none()
                    && self
                        .sample
                        .get(&at.artifact)
                        .and_then(|element| element.name())
                        .is_some_and(|name| name.expression().is_some());
                if Some(&a) != b.as_ref() && !(a_term && b.is_none()) {
                    found.push(Difference {
                        construct: format!("artifact {} {}", piece.id, at.artifact),
                        code: EVIDENCE,
                        detail: format!(
                            "name, version, date, owner and status {a:?} rebuilt as {b:?}"
                        ),
                    });
                }
            }
            for at in &piece.artifacts {
                let covers = |of: &[af_registers::covers::Covered]| -> BTreeSet<_> {
                    of.iter()
                        .map(|covered| {
                            let language = covered.name_language.clone().unwrap_or_default();
                            (
                                covered.key.clone(),
                                texts::name_alike(
                                    covered.name.clone().map(|name| (language, name)),
                                ),
                                covered.version.clone(),
                            )
                        })
                        .collect()
                };
                let Some(b) = mapped(self.map, &at.artifact).and_then(|artifact| {
                    other
                        .artifacts
                        .iter()
                        .find(|cited| cited.artifact == artifact)
                }) else {
                    continue;
                };
                // Evidence that is also covered is one Artifact, not two
                // alike.
                for covered in &at.covers {
                    let input = &covered.input;
                    let Some(made) = mapped(self.map, input) else {
                        continue;
                    };
                    if b.covers.iter().any(|other| {
                        (&other.key, &other.version) == (&covered.key, &covered.version)
                            && other.input != made
                    }) {
                        found.push(Difference {
                            construct: format!("covers {} evidence {input}", at.artifact),
                            code: EVIDENCE,
                            detail:
                                "covers an Artifact that is evidence too, rebuilt covering another"
                                    .to_owned(),
                        });
                    }
                }
                let (a, b) = (covers(&at.covers), covers(&b.covers));
                if a != b {
                    found.push(Difference {
                        construct: format!("covers {}", at.artifact),
                        code: EVIDENCE,
                        detail: format!("covers {a:?} rebuilt as {b:?}"),
                    });
                }
            }
            for extra in other
                .artifacts
                .iter()
                .filter(|cited| !paired.contains(&cited.artifact))
            {
                found.push(Difference {
                    construct: format!("extra artifact {} {}", piece.id, extra.artifact),
                    code: EXTRA,
                    detail: format!(
                        "the rebuilt case's evidence cites an Artifact ({:?}, {:?}, {:?}, {:?}, {:?}) the sample's does not",
                        extra.name, extra.version, extra.date, extra.owner, extra.status
                    ),
                });
            }
        }
        self.found.extend(found);
    }

    fn case(&mut self) {
        let (Some(a), Some(b)) = (self.sample.roots().next(), self.rebuilt.roots().next()) else {
            return;
        };
        let id = a.id().as_str().to_owned();
        let (an, bn) = (
            texts::name_alike(texts::name(a)),
            texts::name_alike(texts::name(b)),
        );
        if an != bn {
            self.differ(
                format!("case name {id}"),
                CASE,
                format!("name {an:?} rebuilt as {bn:?}"),
            );
        }
        let b_id = b.id().as_str().to_owned();
        self.description(&id, &b_id);
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::{EXTRA, compare, reverse};

    fn map(pairs: &[(&str, &str)]) -> HashMap<String, String> {
        pairs
            .iter()
            .map(|(was, is)| ((*was).to_owned(), (*is).to_owned()))
            .collect()
    }

    #[test]
    fn a_rebuilt_id_is_named_by_the_same_sample_id_in_every_run() {
        // Each HashMap iterates in its own order: a fresh one each time.
        for _ in 0..32 {
            let back = reverse(&map(&[
                ("rebuild:goal", "claim_1"),
                ("G1", "claim_1"),
                ("rebuild:module", "package_1"),
                ("rebuild:case", "case_1"),
                ("pkg", "package_1"),
                ("R2", "inference_1"),
                ("R1", "inference_1"),
            ]));
            assert_eq!(back.get("claim_1").map(String::as_str), Some("G1"));
            assert_eq!(back.get("package_1").map(String::as_str), Some("pkg"));
            assert_eq!(back.get("inference_1").map(String::as_str), Some("R1"));
            assert_eq!(back.get("case_1"), None);
        }
    }

    /// Each element of `document` mapped to itself, as a rebuild that made
    /// all of it would map it.
    fn identity(document: &sacm::model::Document) -> HashMap<String, String> {
        document
            .elements()
            .map(|element| {
                let id = element.id().as_str().to_owned();
                (id.clone(), id)
            })
            .collect()
    }

    #[test]
    fn the_new_cases_goal_and_module_not_adopted_are_extra() {
        let document = crate::editor_made::contract_module();
        let view = af_gsn::view::view(&document, "en");
        let goal = view
            .nodes
            .iter()
            .find(|node| node.identifier == "BG1")
            .map(|node| node.id.clone())
            .unwrap_or_else(|| panic!("setup: no BG1"));
        let module = view
            .nodes
            .iter()
            .find(|node| node.id == goal)
            .and_then(|node| node.module.clone())
            .unwrap_or_else(|| panic!("setup: BG1 in no module"));
        let mut map = identity(&document);
        map.remove(&goal);
        map.remove(&module);
        map.insert("rebuild:goal".to_owned(), goal.clone());
        map.insert("rebuild:module".to_owned(), module);
        let found = compare(&document, &document, &map);
        let extra: Vec<&str> = found
            .iter()
            .filter(|difference| difference.code == EXTRA)
            .map(|difference| difference.construct.as_str())
            .collect();
        assert!(extra.contains(&"extra Goal BG1"), "{found:?}");
        assert!(extra.contains(&"extra module Braking"), "{found:?}");
    }
}
