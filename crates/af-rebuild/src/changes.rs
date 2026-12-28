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
use af_gsn::pattern::{Carrier, PatternTopic};
use af_gsn::view::{self, Edge, EdgeKind, MultiplicityKind, Node, NodeKind, View};
use af_registers::edit::ArtifactField;
use af_registers::evidence;
use af_session::{ChangeRecord, Command, RunError, Session};
use af_terms::edit::TermField;
use sacm::model::{Document, ElementKind as Sacm, ReferenceEnd, SacmElement};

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
        "AF-EDIT-066",
        "an away solution of a contract module, which W72 adds under no away goal",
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
    (
        "line defeat",
        "AF-EDIT-118",
        "a line defeated with no challenge against it: cleared but not marked again (W87, W88)",
    ),
];

const TEXT: &str = "Changed by the test.";
/// How many places of each node are tried, of those a large case has.
const PLACES: usize = 8;

struct Changer<'a> {
    case: &'a Document,
    drawn: View,
    same: HashMap<String, String>,
    /// How many elements of each kind the case holds.
    held: BTreeMap<String, usize>,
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
        held: counted(case),
        found: Changed::default(),
    };
    let mine = |index: usize| index % parts.max(1) == part;
    let pattern = af_gsn::pattern::is_pattern(case);
    if pattern
        && mine(0)
        && let Some(root) = case.roots().next()
    {
        changer.pattern_topics(root);
    }
    let nodes = changer.drawn.nodes.clone();
    let edges = changer.drawn.edges.clone();
    for (index, node) in nodes.iter().enumerate().filter(|(index, _)| mine(*index)) {
        changer.texts(node);
        if pattern {
            changer.participant(&node.id);
        }
        changer.marks(node);
        changer.add(node, index);
        changer.challenge(node);
        changer.parent(node);
        changer.top(node);
        changer.module(node, index);
        changer.remove(node);
        changer.told_places(node, index);
    }
    // R17: an ACP description has editable text like a Goal but is
    // absent from the drawn nodes. One Claim can describe several lines.
    for (index, description) in changer.drawn.descriptions.clone().iter().enumerate() {
        if mine(index) {
            changer.texts(description);
        }
    }
    // W87 places the cross on the first line of a relationship. Find
    // it before sharing the work, or each part can pick a different line.
    let mut seen = BTreeSet::new();
    for (index, edge) in edges.iter().enumerate() {
        let first = seen.insert(&edge.relationship);
        if !mine(index) {
            continue;
        }
        if first {
            changer.line_defeat(edge);
        }
        changer.line(edge);
        changer.ball(edge);
        changer.acp(edge);
    }
    for (_, package) in case
        .elements()
        .enumerate()
        .filter(|(index, _)| mine(*index))
    {
        if matches!(
            package.kind(),
            Sacm::AssuranceCasePackage | Sacm::ArgumentPackage | Sacm::ArgumentPackageBinding
        ) && commands::describable(case, package)
        {
            changer.package_texts(package);
        } else if matches!(package.kind(), Sacm::TerminologyPackage | Sacm::Category)
            || texts::is_term(&package)
        {
            changer.glossary_entry(package);
        } else if package.descriptions().next().is_some()
            && commands::draws_line(&changer.drawn, package.id().as_str())
            && !texts::description_names_a_term(package)
        {
            changer.line_description(package);
        }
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

/// How many elements of each kind `document` holds: what the comparison has
/// no words for, an element nothing draws, is seen here.
fn counted(document: &Document) -> BTreeMap<String, usize> {
    let mut counts = BTreeMap::new();
    for element in document.elements() {
        *counts.entry(format!("{:?}", element.kind())).or_default() += 1;
    }
    counts
}

type Accepts<'f> = &'f dyn Fn(&Difference) -> bool;

/// An edit, the edits back, and what each is held to.
struct Edit<'f> {
    kind: &'static str,
    on: &'f str,
    there: &'f Command,
    /// What has to differ once it is made: each accepts one difference.
    does: &'f [Accepts<'f>],
    /// What else may differ, by the mapping record.
    with_it: Accepts<'f>,
    /// The edits back, by the case as the edit left it and its record.
    back: &'f dyn Fn(&Document, &ChangeRecord) -> Vec<Command>,
    /// What the edits back do not give again, by the mapping record.
    taken: Accepts<'f>,
    /// The kinds of element the case may then hold another number of.
    uneven: &'f [&'f str],
}

impl Changer<'_> {
    fn differences(&self, now: &Document) -> Vec<Difference> {
        meaning::compare(self.case, now, &self.same)
    }

    /// Makes the edit and holds that it did what it is for and nothing else,
    /// then makes the edits back and holds that the case is as it was.
    fn there_and_back(&mut self, edit: &Edit<'_>) {
        let (kind, on) = (edit.kind, edit.on);
        let mut session = Session::unbounded(self.case.clone(), 1);
        let record = match session.run(edit.there, ENGLISH) {
            Err(error) => {
                *self.found.refused.entry((kind, code(error))).or_default() += 1;
                return;
            }
            Ok(None) => {
                self.broken(kind, on, Held::Alone, vec!["changes nothing".to_owned()]);
                return;
            }
            Ok(Some(record)) => record,
        };
        *self.found.made.entry(kind).or_default() += 1;
        let differences = self.differences(session.document());
        for (at, does) in edit.does.iter().enumerate() {
            if !differences.iter().any(does) {
                let what = vec![format!("does not do what it is for ({at})")];
                self.broken(kind, on, Held::Alone, what);
            }
        }
        self.judge(kind, on, Held::Alone, differences, &|d| {
            edit.does.iter().any(|does| does(d)) || (edit.with_it)(d)
        });
        for command in (edit.back)(session.document(), &record) {
            if let Err(error) = session.run(&command, ENGLISH) {
                let code = code(error);
                // Back from the top level by Connect, as a line is drawn.
                let listed = if kind == "top" { "line" } else { kind };
                if ONE_WAY
                    .iter()
                    .any(|(kind, known, _)| (*kind, *known) == (listed, &code))
                {
                    *self.found.one_way.entry((kind, code)).or_default() += 1;
                } else {
                    self.broken(kind, on, Held::Back, vec![format!("refused {code}")]);
                }
                return;
            }
        }
        let left = self.differences(session.document());
        self.judge(kind, on, Held::Back, left, edit.taken);
        let now = counted(session.document());
        let uneven: Vec<String> = self
            .held
            .keys()
            .chain(now.keys())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .filter(|of| self.held.get(*of) != now.get(*of) && !edit.uneven.contains(&of.as_str()))
            .map(|of| {
                format!(
                    "elements of kind {of}: {:?}, then {:?}",
                    self.held.get(of),
                    now.get(of)
                )
            })
            .collect();
        if !uneven.is_empty() {
            self.broken(kind, on, Held::Back, uneven);
        }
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

    /// Change one text. Only its own construct may differ, and restoring
    /// the previous value must bring back the original meaning.
    fn replace_text(
        &mut self,
        kind: &'static str,
        on: &str,
        code: &str,
        construct: &str,
        set: impl Fn(&str) -> Command,
        was: &str,
    ) {
        self.there_and_back(&Edit {
            kind,
            on,
            there: &set(TEXT),
            does: &[&|d| d.code == code && d.construct == construct],
            with_it: &|_| false,
            back: &|_, _| vec![set(was)],
            taken: &|_| false,
            uneven: &[],
        });
    }

    /// W109. A relationship may draw several lines, all of which show
    /// the same description. Edit it once per language on the relationship.
    fn line_description(&mut self, line: SacmElement<'_>) {
        let id = line.id().as_str();
        for (language, values) in texts::statement(line) {
            let [was] = values.as_slice() else { continue };
            let set = |text: &str| Command::SetText {
                element: id.to_owned(),
                field: TextField::Statement,
                language: language.clone(),
                text: text.to_owned(),
            };
            self.replace_text(
                "line description",
                &format!("{id} ({language})"),
                meaning::TEXT,
                &format!("line description {id}"),
                set,
                was,
            );
        }
    }

    /// W77. The case name and first description already cover name and intent.
    fn pattern_topics(&mut self, root: SacmElement<'_>) {
        for topic in PatternTopic::ALL {
            let (Carrier::Text(key) | Carrier::Translated(key)) = topic.carrier() else {
                continue;
            };
            if texts::tag_names_a_term(root, key) {
                continue;
            }
            for (language, values) in texts::tag(root, key) {
                let [was] = values.as_slice() else {
                    continue;
                };
                let construct = format!("pattern {topic:?}@{}", texts::language_key(&language));
                let set = |text: &str| Command::SetPatternText {
                    topic,
                    text: text.to_owned(),
                    language: if matches!(topic.carrier(), Carrier::Text(_)) {
                        ENGLISH.to_owned()
                    } else {
                        language.clone()
                    },
                };
                self.replace_text(
                    "pattern topic",
                    &construct,
                    meaning::PATTERN,
                    &construct,
                    set,
                    was,
                );
            }
        }
    }

    /// W78. Set one language of the participant, leaving any others intact.
    fn participant(&mut self, id: &str) {
        if texts::participant_names_a_term(self.case, id) {
            return;
        }
        for (language, values) in texts::participant(self.case, id) {
            let [was] = values.as_slice() else {
                continue;
            };
            let set = |text: &str| Command::SetText {
                element: id.to_owned(),
                field: TextField::Participant,
                language: language.clone(),
                text: text.to_owned(),
            };
            let construct = format!("participant {id}");
            self.replace_text(
                "participant",
                &format!("{id} ({language})"),
                meaning::TEXT,
                &construct,
                set,
                was,
            );
        }
    }

    /// W40 to W42, W110 and W111. Edit only existing names and sources,
    /// and the first definition where a language has a single value.
    fn glossary_entry(&mut self, entry: SacmElement<'_>) {
        if af_terms::scope::pattern_package_of(self.case, entry).is_some() {
            return;
        }
        let id = entry.id().as_str();
        let mut change =
            |kind: &'static str, was: &str, language: &str, field: Option<TermField>| {
                let set = |text: &str| match field {
                    Some(field) => Command::SetTermText {
                        element: id.to_owned(),
                        field,
                        text: text.to_owned(),
                        language: language.to_owned(),
                    },
                    None if entry.kind() == Sacm::Category => Command::SetCategoryName {
                        element: id.to_owned(),
                        name: text.to_owned(),
                        language: Some(language.to_owned()),
                    },
                    None => Command::SetGlossaryName {
                        element: id.to_owned(),
                        name: text.to_owned(),
                        language: Some(language.to_owned()),
                    },
                };
                let what = if field == Some(TermField::Definition) {
                    "definition"
                } else {
                    kind
                };
                let construct = format!("{what} {id}");
                self.replace_text(
                    kind,
                    &format!("{id} ({language})"),
                    meaning::GLOSSARY,
                    &construct,
                    set,
                    was,
                );
            };
        if let Some((language, name)) = texts::name(entry) {
            let (kind, field) = match entry.kind() {
                Sacm::TerminologyPackage => ("glossary name", None),
                Sacm::Category => ("category name", None),
                _ => ("term name", Some(TermField::Name)),
            };
            change(kind, &name, &language, field);
        }
        if texts::is_term(&entry) {
            if let Some(value) = entry.value() {
                change("term text", value, ENGLISH, Some(TermField::Text));
            }
            for (language, values) in texts::statement(entry) {
                if let [was] = values.as_slice() {
                    change(
                        "term definition",
                        was,
                        &language,
                        Some(TermField::Definition),
                    );
                }
            }
            if let Some(source) = entry.external_reference() {
                change("term source", source, ENGLISH, Some(TermField::Source));
            }
            let categories = entry.references(ReferenceEnd::Category);
            if !categories.is_empty() {
                let set = |categories| Command::SetTermCategories {
                    element: id.to_owned(),
                    categories,
                };
                let construct = format!("term categories {id}");
                self.there_and_back(&Edit {
                    kind: "term categories",
                    on: id,
                    there: &set(Vec::new()),
                    does: &[&|d| d.code == meaning::GLOSSARY && d.construct == construct],
                    with_it: &|_| false,
                    back: &|_, _| {
                        vec![set(categories
                            .iter()
                            .map(|c| c.as_str().to_owned())
                            .collect())]
                    },
                    taken: &|_| false,
                    uneven: &[],
                });
            }
        }
    }

    /// W58, W93 and W102. A missing description can be added and cleared.
    /// A module without a name cannot be renamed back to an empty name.
    fn package_texts(&mut self, package: SacmElement<'_>) {
        let id = package.id().as_str();
        let case = commands::is_the_case(package);
        if let Some((_, name)) = texts::name(package) {
            let rename = |text: &str| {
                if case {
                    Command::SetCaseName {
                        element: id.to_owned(),
                        name: text.to_owned(),
                        language: None,
                    }
                } else {
                    Command::RenameModule {
                        element: id.to_owned(),
                        name: text.to_owned(),
                    }
                }
            };
            let kind = if case { "case name" } else { "module name" };
            // A reference displays the identifier of just the module or
            // contract it names (R27, R28, MX5).
            let labels: BTreeSet<_> = self
                .drawn
                .nodes
                .iter()
                .filter(|node| node.reference.as_ref().is_some_and(|r| r.names == id))
                .map(|node| format!("identifier {}", node.id))
                .collect();
            self.there_and_back(&Edit {
                kind,
                on: id,
                there: &rename(TEXT),
                does: &[&|d| {
                    if case {
                        d.code == meaning::CASE && d.construct == format!("case name {id}")
                    } else {
                        d.code == meaning::TEXT
                            && ["module name", "module", "contract module"]
                                .iter()
                                .any(|label| d.construct == format!("{label} {id}"))
                    }
                }],
                with_it: &|d| d.code == meaning::TEXT && labels.contains(&d.construct),
                back: &|_, _| vec![rename(&name)],
                taken: &|_| false,
                uneven: &[],
            });
        }
        let mut descriptions = texts::statement(package);
        if package.descriptions().next().is_none() {
            descriptions.insert(ENGLISH.to_owned(), vec![String::new()]);
        }
        for (language, values) in descriptions {
            let [was] = values.as_slice() else { continue };
            let set = |text: &str| Command::SetPackageDescription {
                element: id.to_owned(),
                text: text.to_owned(),
                language: language.clone(),
            };
            self.replace_text(
                "package description",
                &format!("{id} ({language})"),
                meaning::TEXT,
                &format!("description {id}"),
                set,
                was,
            );
        }
    }

    fn texts(&mut self, node: &Node) {
        let id = node.id.clone();
        let Some(element) = self.case.get(&id) else {
            return;
        };
        let name = texts::name(element);
        let mut descriptions = texts::every_description(element).into_iter().enumerate();
        let statement = descriptions
            .next()
            .map(|(_, texts)| texts)
            .unwrap_or_default();
        // W98 numbers further descriptions from one, in file order.
        for (index, description) in descriptions {
            for (language, values) in description {
                let [was] = values.as_slice() else { continue };
                self.replace_text(
                    "further description",
                    &format!("description {index}@{language} {id}"),
                    meaning::TEXT,
                    &format!("descriptions {id}"),
                    |text| Command::SetDescriptionText {
                        element: id.clone(),
                        index,
                        text: text.to_owned(),
                        language: language.clone(),
                    },
                    was,
                );
            }
        }
        let set = |field, text: &str, language: &str| Command::SetText {
            element: id.clone(),
            field,
            text: text.to_owned(),
            language: language.to_owned(),
        };
        let shown = self.shown_by(&id);
        let tagged = texts::tag(element, "assuranceForge.gsn.identifier")
            .values()
            .any(|held| !held.is_empty());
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
            let what = |d: &Difference| d.construct.split(' ').next().map(str::to_owned);
            self.there_and_back(&Edit {
                kind: "text",
                on: &format!("{word} {id}"),
                there: &set(field, TEXT, &language),
                does: &[&|d| d.construct == format!("{word} {id}")],
                with_it: &|d| {
                    let what = what(d).unwrap_or_default();
                    // The away elements citing it show its texts (R20).
                    (what == word && names(&d.construct, &shown))
                        // A choice's bounds are read from its label (W84).
                        || d.construct == format!("choice bound {id}")
                        // Evidence that shares a location names the others by
                        // their identifiers (EV8).
                        || (what == "citers" && field == TextField::Identifier)
                },
                back: &|_, _| vec![set(field, &was, &language)],
                taken: &|_| false,
                uneven: if field == TextField::Identifier && !tagged {
                    // Read from elsewhere until it is written (T1, W15).
                    &["TaggedValue"]
                } else {
                    &[]
                },
            });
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
            self.there_and_back(&Edit {
                kind: "mark",
                on: &construct,
                there: &set(!is),
                does: &[&|d| {
                    d.construct == construct
                        || (word == "public" && d.construct.ends_with(&publishes))
                }],
                with_it: &|d| {
                    excluded(d)
                        // The first public mark makes the interface (W67).
                        || (word == "public" && d.construct.starts_with("interface name "))
                },
                back: &|_, _| vec![set(is)],
                taken: &excluded,
                // The tag of the mark excluded.
                uneven: if node.supported_by_contract {
                    &["TaggedValue"]
                } else {
                    &[]
                },
            });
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
            let word = format!("extra {kind:?} ");
            self.there_and_back(&Edit {
                kind: "add",
                on: &format!("{kind:?} under {}", node.id),
                there: &Command::Add {
                    parent: Some(node.id.clone()),
                    kind,
                    package: None,
                },
                does: &[&|d| d.construct.starts_with(&word), &|d| {
                    d.construct.starts_with(&format!("extra line {}>", node.id))
                }],
                with_it: &|d| d.construct == develops,
                back: &removal_of,
                taken: &|d| d.construct == develops,
                uneven: &[],
            });
        }
    }

    /// A counter goal, and its removal.
    fn challenge(&mut self, node: &Node) {
        // A challenge of a Strategy is of its inference (W29).
        let at = self
            .drawn
            .edges
            .iter()
            .find(|edge| node.kind == NodeKind::Strategy && edge.to == node.id)
            .map_or(&node.id, |edge| &edge.relationship);
        let end = format!(">{at}");
        self.there_and_back(&Edit {
            kind: "challenge",
            on: &format!("node {}", node.id),
            there: &Command::Challenge {
                at: node.id.clone(),
                line: None,
                kind: ElementKind::Goal,
            },
            does: &[&|d| d.construct.starts_with("extra Goal "), &|d| {
                d.construct.starts_with("extra line ") && d.construct.ends_with(&end)
            }],
            with_it: &|_| false,
            back: &removal_of,
            taken: &|_| false,
            uneven: &[],
        });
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
        self.there_and_back(&Edit {
            kind: "parent",
            on: &format!("{was} to {other}"),
            there: &to(&other),
            does: &[&|d| d.construct == was, &|d| d.construct == now],
            with_it: &|d| d.construct == developed[0] || on_line.takes(d),
            back: &|_, _| vec![to(&line.from)],
            taken: &|d| developed.contains(&d.construct) || on_line.takes(d) || on_line.lost(d),
            uneven: &on_line.uneven,
        });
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
        self.there_and_back(&Edit {
            kind: "top",
            on: &was,
            there: &Command::Move {
                element: id.clone(),
                to: None,
            },
            does: &[&|d| d.construct == was],
            with_it: &|d| on_line.takes(d),
            back: &|_, _| {
                vec![Command::Connect {
                    element: id.clone(),
                    to: line.from.clone(),
                    as_context: Some(line.kind == EdgeKind::InContextOf),
                }]
            },
            taken: &|d| d.construct == developed || on_line.takes(d) || on_line.lost(d),
            uneven: &on_line.uneven,
        });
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
            self.there_and_back(&Edit {
                kind: "module",
                on: &format!("node {} from {own} to {module}", node.id),
                there: &to(&module),
                does: &[&|d| d.construct == format!("module {}", node.id)],
                with_it: &|d| d.construct.starts_with("module ") && names(&d.construct, &under),
                back: &|_, _| vec![to(&own)],
                taken: &|d| d.construct.starts_with("module ") && names(&d.construct, &there),
                uneven: &[],
            });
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
        let mut untold = Vec::new();
        let mut told = |what: &str, was: BTreeSet<String>, listed: BTreeSet<String>| {
            untold.extend(
                was.difference(&listed)
                    .map(|id| format!("{what} {id} goes, not listed")),
            );
            untold.extend(
                listed
                    .difference(&was)
                    .map(|id| format!("{what} {id} listed, stays")),
            );
        };
        told(
            "node",
            self.drawn
                .nodes
                .iter()
                .chain(&self.drawn.descriptions)
                .filter(|node| !still.contains(node.id.as_str()))
                .map(|node| node.id.clone())
                .collect(),
            listed.nodes.iter().cloned().collect(),
        );
        // An ACP whose line and Claim both go is said by the nodes.
        let acp = |relationship: &str, claim: &str| format!("{relationship} {claim}");
        let left: BTreeSet<String> = now
            .acps
            .iter()
            .map(|of| acp(&of.relationship, &of.claim))
            .collect();
        told(
            "acp",
            self.drawn
                .acps
                .iter()
                .filter(|of| {
                    !left.contains(&acp(&of.relationship, &of.claim))
                        && !(of.description && listed.nodes.contains(&of.claim))
                        && (session.document().get(&of.relationship).is_some()
                            || session.document().get(&of.claim).is_some())
                })
                .map(|of| acp(&of.relationship, &of.claim))
                .collect(),
            listed
                .acps
                .iter()
                .map(|(relationship, claim)| acp(relationship, claim))
                .collect(),
        );
        let went = |of: &dyn Fn(SacmElement<'_>) -> bool| -> BTreeSet<String> {
            self.case
                .elements()
                .filter(|element| of(*element))
                .map(|element| element.id().as_str().to_owned())
                .filter(|id| session.document().get(id).is_none())
                .collect()
        };
        let interface = |element: SacmElement<'_>| element.kind() == Sacm::ArgumentPackageInterface;
        told(
            "interface",
            went(&interface),
            listed.interfaces.iter().cloned().collect(),
        );
        told(
            "publication",
            went(&|element| element.is_citation() && element.parent().is_some_and(interface)),
            listed
                .publications
                .iter()
                .map(|(_, citation)| citation.clone())
                .collect(),
        );
        if !untold.is_empty() {
            self.broken("remove", &id, Held::Told, untold);
        }
        let differences = self.differences(session.document());
        // An interface publishes what an away element that went cites (R26).
        let cited: BTreeSet<String> = self
            .drawn
            .nodes
            .iter()
            .filter(|node| listed.nodes.contains(&node.id))
            .filter_map(|node| node.away.as_ref().map(|away| away.cites.clone()))
            .collect();
        let acps: BTreeSet<String> = listed.acps.iter().map(|(_, claim)| claim.clone()).collect();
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
                || (d.construct.starts_with("interface ") && names(&d.construct, &cited))
                || (d.construct.starts_with("acp ") && names(&d.construct, &acps))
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
        let targets = match commands::connect_targets(self.case, &self.drawn, id) {
            Ok(targets) => targets,
            Err(refusal) => {
                let Some(other) = self.drawn.nodes.iter().find(|other| other.id != *id) else {
                    return;
                };
                let command = Command::Connect {
                    element: id.clone(),
                    to: other.id.clone(),
                    as_context: None,
                };
                self.told("connect", id, Some(refusal), &command);
                return;
            }
        };
        {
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

    /// Mark a relationship defeated, or clear its defeat (W87, W88).
    fn line_defeat(&mut self, edge: &Edge) {
        let construct = format!("defeated {}", edge.relationship);
        let set = |defeated| Command::SetDefeated {
            at: edge.relationship.clone(),
            line: Some((edge.from.clone(), edge.to.clone())),
            defeated,
        };
        self.there_and_back(&Edit {
            kind: "line defeat",
            on: &construct,
            there: &set(!edge.defeated),
            does: &[&|d| d.construct == construct],
            with_it: &|_| false,
            back: &|_, _| vec![set(edge.defeated)],
            taken: &|_| false,
            uneven: &[],
        });
    }

    /// The line taken away, and drawn again by Connect.
    fn line(&mut self, edge: &Edge) {
        let was = format!("line {} {}>{}", edge.relationship, edge.from, edge.to);
        let remove = Command::RemoveLine {
            relationship: edge.relationship.clone(),
            from: edge.from.clone(),
            to: edge.to.clone(),
        };
        if matches!(edge.kind, EdgeKind::Challenge | EdgeKind::Neutral) {
            // Neither goes alone, even when the challenge targets another line (W37).
            self.told("line", &was, Some(Refusal::NotARemovableLine), &remove);
            return;
        }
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
        self.there_and_back(&Edit {
            kind: "line",
            on: &was,
            there: &remove,
            does: &[&|d| d.construct == was],
            with_it: &|d| on_line.takes(d),
            back: &|_, _| {
                vec![Command::Connect {
                    element: edge.to.clone(),
                    to: edge.from.clone(),
                    as_context: Some(edge.kind == EdgeKind::InContextOf),
                }]
            },
            taken: &|d| (repaired && d.construct == was) || on_line.takes(d) || on_line.lost(d),
            uneven: &on_line.uneven,
        });
    }

    fn ball(&mut self, edge: &Edge) {
        // An element under several lines draws none, whatever it holds (R18).
        if self.one_line(&edge.to).is_none() {
            return;
        }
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
        self.there_and_back(&Edit {
            kind: "ball",
            on: &construct,
            there: &set(Some(now)),
            does: &[&|d| d.construct == construct],
            with_it: &|d| with_it.contains(&d.construct),
            back: &|_, _| vec![set(was)],
            taken: &|d| with_it.contains(&d.construct),
            // Its label is a constraint (W55).
            uneven: &["TaggedValue", "ImplementationConstraint"],
        });
    }

    /// An ACP described on the line, and removed.
    fn acp(&mut self, edge: &Edge) {
        if edge.to_relationship {
            return;
        }
        let relationship = edge.relationship.clone();
        let on_it = format!("extra acp {}>{} ", edge.from, edge.to);
        self.there_and_back(&Edit {
            kind: "acp",
            on: &format!("line {relationship} {}>{}", edge.from, edge.to),
            there: &Command::AddAcp {
                relationship: relationship.clone(),
                from: edge.from.clone(),
                to: edge.to.clone(),
                kind: AcpKind::Description,
                package_name: "Confidence".to_owned(),
            },
            does: &[
                &|d| d.construct.starts_with(&on_it),
                // Its description, a Claim of its own (R17).
                &|d| d.construct.starts_with("extra Goal "),
            ],
            with_it: &|_| false,
            back: &|now, record| {
                view::view(now, ENGLISH)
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
            taken: &|_| false,
            uneven: &[],
        });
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
                new_package_language: None,
                text: text.to_owned(),
                language: language.clone(),
            };
            let end = format!(" {}", location.resource);
            self.there_and_back(&Edit {
                kind: "evidence",
                on: &format!("location {} {}", piece.id, location.resource),
                there: &set("https://example.org/changed"),
                does: &[&|d| d.construct == format!("location {} {}", piece.id, location.resource)],
                with_it: &|d| d.construct.starts_with("location ") && d.construct.ends_with(&end),
                back: &|_, _| vec![set(was)],
                taken: &|_| false,
                uneven: &[],
            });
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
                    new_package_language: None,
                    field,
                    text: text.to_owned(),
                    language: None,
                };
                self.there_and_back(&Edit {
                    kind: "evidence",
                    on: &format!("{field:?} {} {}", piece.id, artifact.artifact),
                    there: &set(now),
                    does: &[&|d| {
                        d.construct == format!("artifact {} {}", piece.id, artifact.artifact)
                    }],
                    with_it: &|d| {
                        // Evidence citing it too, and what covers it, which
                        // reads its version (W106).
                        (d.construct.starts_with("artifact ") && d.construct.ends_with(&end))
                            || (d.construct.starts_with("covers ")
                                && field == ArtifactField::Version)
                    },
                    back: &|_, _| vec![set(was.as_deref().unwrap_or_default())],
                    taken: &|_| false,
                    uneven: &[],
                });
            }
        }
    }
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
/// its ball with its label, its own description and its defeat (W23, W37);
/// and the ball the element it reached draws on the one line left (R18).
/// Never another line of the same relationship.
struct OnLine {
    relationship: String,
    acps: BTreeSet<String>,
    ends: [String; 2],
    /// The kinds of element there may then be another number of: a line
    /// drawn again is a relationship of its own, or a source of the one
    /// there is (W24), without what the old one held.
    uneven: Vec<&'static str>,
}

impl OnLine {
    fn of(drawn: &View, line: &Edge) -> Self {
        let acps: BTreeSet<String> = drawn
            .acps
            .iter()
            .filter(|acp| acp.relationship == line.relationship)
            .map(|acp| acp.claim.clone())
            .collect();
        let mut uneven = vec![
            "AssertedInference",
            "AssertedEvidence",
            "AssertedContext",
            "Description",
            "TaggedValue",
        ];
        if !acps.is_empty() {
            uneven.push("Claim");
        }
        if line.multiplicity.is_some() {
            uneven.push("ImplementationConstraint");
        }
        Self {
            relationship: line.relationship.clone(),
            acps,
            ends: [format!(" {}", line.to), format!(">{}", line.to)],
            uneven,
        }
    }

    /// Whether the difference is of what goes with the line.
    fn takes(&self, difference: &Difference) -> bool {
        let construct = &difference.construct;
        ((construct.starts_with("acp ") || construct.starts_with("node "))
            && names(construct, &self.acps))
            || (construct.starts_with("multiplicity ")
                && self.ends.iter().any(|end| construct.ends_with(end)))
    }

    /// Whether the difference is of what the line drawn again is without.
    fn lost(&self, difference: &Difference) -> bool {
        difference.construct == format!("line description {}", self.relationship)
            || difference.construct == format!("defeated {}", self.relationship)
    }
}
