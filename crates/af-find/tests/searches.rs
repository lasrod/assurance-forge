//! The searches with known answers (`testdata/find/searches.toml`, #1918).

use std::collections::{BTreeSet, HashMap, HashSet};
use std::path::PathBuf;

use af_find::{Found, GroupKind, Texts, find};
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

fn texts(case: &str) -> Texts {
    let bytes = std::fs::read(testdata(case)).unwrap_or_else(|error| panic!("{case}: {error}"));
    let document = match xmi::read(&bytes, &ReadOptions::default().with_mode(Mode::Strict)) {
        Ok(output) => output.into_document(),
        Err(error) => panic!("setup: {case}: {error:?}"),
    };
    Texts::new(&document, &af_gsn::view::view(&document, "en"))
}

fn of(found: &Found, kind: GroupKind) -> Vec<&str> {
    let groups = found.groups.iter().filter(|group| group.kind == kind);
    groups
        .flat_map(|group| &group.hits)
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
    let file = std::fs::read_to_string(testdata("find/searches.toml"))
        .unwrap_or_else(|error| panic!("setup: {error}"));
    let searches: Searches = toml::from_str(&file).unwrap_or_else(|error| panic!("setup: {error}"));
    let mut cases = HashMap::new();
    let (mut wrong, mut missed, mut subjects) = (Vec::new(), Vec::new(), 0);
    for search in &searches.search {
        let texts = cases
            .entry(&search.case)
            .or_insert_with(|| texts(&search.case));
        let found = find(texts, &search.typed, "en", usize::MAX)
            .unwrap_or_else(|_| panic!("too long: {}", search.typed));
        let mut ids = HashSet::new();
        let hits = found.groups.iter().flat_map(|group| &group.hits);
        assert!(
            hits.into_iter().all(|hit| ids.insert(&hit.id)),
            "{} twice",
            search.typed
        );
        let every: BTreeSet<_> = of(&found, GroupKind::AllWords)
            .into_iter()
            .map(str::to_owned)
            .collect();
        let is_right = match search.task {
            Task::Identifier => {
                let named = of(&found, GroupKind::Identifier);
                found.groups.first().map(|group| group.kind) == Some(GroupKind::Identifier)
                    && named.len() == search.right.len()
                    && named.iter().all(|&one| search.right.contains(one))
            }
            Task::Every => every == search.right,
            Task::Subject => {
                subjects += 1;
                first(&found, 5)
                    .iter()
                    .any(|&one| search.right.contains(one))
            }
            Task::Absent => every.is_empty() && found.nowhere == search.nowhere,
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
