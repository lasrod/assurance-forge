//! The searches with known answers (`testdata/find/searches.toml`, #1918).

use std::collections::{BTreeSet, HashMap, HashSet};
use std::path::PathBuf;

use af_find::{Filters, Found, GroupKind, Hit, Kind, Search as Looked, Texts, find};
use sacm::xmi::{self, Mode, ReadOptions};

#[derive(serde::Deserialize)]
struct Searches {
    search: Vec<Search>,
}

#[derive(serde::Deserialize)]
struct Search {
    case: String,
    task: Task,
    typed: String,
    #[serde(default)]
    right: BTreeSet<String>,
    /// Of `cites`, what only mentions the document.
    #[serde(default)]
    mentions: BTreeSet<String>,
    #[serde(default)]
    nowhere: Vec<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
enum Task {
    Identifier,
    Every,
    Subject,
    Absent,
    Cites,
}

/// Of the subjects, how many in a hundred must have a right answer in the
/// first five.
const SUBJECTS: usize = 90;

fn testdata(name: &str) -> PathBuf {
    PathBuf::from(format!(
        "{}/../../testdata/{name}",
        env!("CARGO_MANIFEST_DIR")
    ))
}

/// The texts of `case`, and the identifier of each element drawn.
fn texts(case: &str) -> (Texts, Vec<String>) {
    let bytes = std::fs::read(testdata(case)).unwrap_or_else(|error| panic!("{case}: {error}"));
    let document = match xmi::read(&bytes, &ReadOptions::default().with_mode(Mode::Strict)) {
        Ok(output) => output.into_document(),
        Err(error) => panic!("setup: {case}: {error:?}"),
    };
    let view = af_gsn::view::view(&document, "en");
    let identifiers = view.nodes.iter().map(af_gsn::view::Node::shown_identifier);
    (
        Texts::new(&document, &view, "en", &[]),
        identifiers.collect(),
    )
}

/// The elements of the case's own argument, which the answers are of.
fn is_element(hit: &&Hit) -> bool {
    matches!(hit.kind, Kind::Element(_)) && hit.pattern.is_none()
}

fn of(found: &Found, kind: GroupKind) -> Vec<&str> {
    let groups = found.groups.iter().filter(|group| group.kind == kind);
    groups
        .flat_map(|group| &group.hits)
        .filter(is_element)
        .map(|hit| hit.identifier.as_str())
        .collect()
}

/// The first results of all the groups, as the panel lists them.
fn first(found: &Found, count: usize) -> Vec<&str> {
    let hits = found.groups.iter().flat_map(|group| &group.hits);
    hits.map(|hit| hit.identifier.as_str())
        .take(count)
        .collect()
}

#[test]
fn each_search_finds_what_a_reader_of_the_case_would() {
    let everything = Looked {
        reads: "en",
        limit: usize::MAX,
        filters: &Filters::default(),
        near: None,
    };
    let file = std::fs::read_to_string(testdata("find/searches.toml"))
        .unwrap_or_else(|error| panic!("setup: {error}"));
    let searches: Searches = toml::from_str(&file).unwrap_or_else(|error| panic!("setup: {error}"));
    let mut cases = HashMap::new();
    let (mut wrong, mut missed, mut subjects) = (Vec::new(), Vec::new(), 0);
    for search in &searches.search {
        let texts = cases
            .entry(&search.case)
            .or_insert_with(|| texts(&search.case));
        let found = find(&texts.0, &search.typed, everything)
            .unwrap_or_else(|_| panic!("too long: {}", search.typed));
        let mut ids = HashSet::new();
        let hits = found.groups.iter().flat_map(|group| &group.hits);
        assert!(
            hits.into_iter()
                .all(|hit| ids.insert((hit.kind, &hit.id, &hit.identifier))),
            "{} twice",
            search.typed
        );
        let is_all = |group: &af_find::Group| group.count == group.hits.len();
        assert!(found.groups.iter().all(is_all), "{}", search.typed);
        let every: BTreeSet<_> = of(&found, GroupKind::AllWords)
            .into_iter()
            .map(str::to_owned)
            .collect();
        let is_right = match search.task {
            Task::Identifier => {
                let named = of(&found, GroupKind::Identifier);
                first(&found, 1) == named[..1.min(named.len())]
                    && named.len() == search.right.len()
                    && named.iter().all(|&one| search.right.contains(one))
            }
            // Away elements share the identifier of the one they cite.
            Task::Every => {
                let drawn = |one: &&String| search.right.contains(*one);
                every == search.right
                    && of(&found, GroupKind::Identifier).is_empty()
                    && of(&found, GroupKind::AllWords).len() == texts.1.iter().filter(drawn).count()
            }
            Task::Subject => {
                subjects += 1;
                first(&found, 5)
                    .iter()
                    .any(|&one| search.right.contains(one))
            }
            Task::Cites => {
                let cites = of(&found, GroupKind::Cites);
                let leads = found.groups.first().map(|group| group.kind);
                leads == Some(GroupKind::Cites)
                    && cites.len() == search.right.len()
                    && cites.iter().all(|&one| search.right.contains(one))
                    && every == search.mentions
            }
            Task::Absent => {
                let words = search.typed.split_whitespace().count();
                every.is_empty()
                    && of(&found, GroupKind::Identifier).is_empty()
                    && found.nowhere == search.nowhere
                    && (found.nowhere.len() < words || found.groups.is_empty())
            }
        };
        if is_right {
            continue;
        }
        let said = format!(
            "{:?} {:?}: wanted {:?} {:?}, found {:?}, nowhere {:?}",
            search.task,
            search.typed,
            search.right,
            search.nowhere,
            first(&found, 8),
            found.nowhere
        );
        if search.task == Task::Subject {
            missed.push(said)
        } else {
            wrong.push(said)
        }
    }
    for task in [Task::Identifier, Task::Every, Task::Subject, Task::Absent] {
        let tried = searches.search.iter().any(|search| search.task == task);
        assert!(tried, "setup: {task:?} is tried");
    }
    println!(
        "{} of {subjects} subjects missed: {missed:#?}",
        missed.len()
    );
    assert!(wrong.is_empty(), "{wrong:#?}");
    let right = (subjects - missed.len()) * 100;
    assert!(right >= SUBJECTS * subjects, "subjects missed: {missed:#?}");
}
