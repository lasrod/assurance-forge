//! Step 3 of `docs/roadmap/rebuild-testing.md`: every element of every
//! sample changed and changed back by hand. Nothing else changes, the
//! opposite edit gives the case there was, and what the editor says
//! beforehand is what comes of it.
//!
//! `cargo run --release -p af-rebuild --example changes -- <sample>…` prints
//! the same for a person to read.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};

use af_gsn::view::{NodeKind, view};
use af_rebuild::changes::{Changed, ONE_WAY, change_each};
use af_session::{Command, Session};
use sacm::model::Document;

/// A large case is shared out in this many parts, so that no thread is left
/// with all of it.
const PARTS: usize = 24;

/// The one sample a debug build leaves out: 246 nodes, more than half of the
/// time. The nightly takes it too, in a release build.
const LARGE: &str = "safety-case-sanitized-strict.sacm.xmi";

/// Each edit whose opposite is refused, by sample, kind and code, with how
/// many: `ONE_WAY` says why. Another number is an edit that lost its way
/// back, or was given one.
const NO_WAY_BACK: &[(&str, &str, &str, usize)] = &[
    ("architecture.sacm.xmi", "parent", "AF-EDIT-020", 1),
    ("contract-table.sacm.xmi", "line", "AF-EDIT-066", 1),
    ("cse.sacm.xmi", "line", "AF-EDIT-003", 1),
    ("cse.sacm.xmi", "parent", "AF-EDIT-003", 1),
    ("defeat.sacm.xmi", "line", "AF-EDIT-002", 1),
    // X1 and CH4, both deliberate in testdata/rebuild/gaps.toml (DF6).
    ("defeat.sacm.xmi", "line defeat", "AF-EDIT-118", 2),
    ("defeat.sacm.xmi", "mark", "AF-EDIT-118", 3),
    ("gallery-roots-and-cycle.sacm.xmi", "line", "AF-EDIT-018", 4),
    (
        "gallery-roots-and-cycle.sacm.xmi",
        "parent",
        "AF-EDIT-018",
        2,
    ),
    ("gallery-roots-and-cycle.sacm.xmi", "top", "AF-EDIT-018", 2),
    ("modular-large.sacm.xmi", "mark", "AF-EDIT-022", 1),
    ("modular-public.sacm.xmi", "mark", "AF-EDIT-070", 1),
    ("modular.sacm.xmi", "line", "AF-EDIT-002", 5),
    ("modular.sacm.xmi", "line", "AF-EDIT-019", 8),
    ("modular.sacm.xmi", "top", "AF-EDIT-019", 2),
    ("multiplicity.sacm.xmi", "line", "AF-EDIT-055", 2),
    ("pattern-choice-ball.sacm.xmi", "line", "AF-EDIT-114", 2),
    ("pattern-choice-ball.sacm.xmi", "parent", "AF-EDIT-114", 2),
    ("pattern-choice-ball.sacm.xmi", "top", "AF-EDIT-114", 2),
    ("pattern-choice-nested.sacm.xmi", "line", "AF-EDIT-114", 5),
    ("pattern-choice-nested.sacm.xmi", "parent", "AF-EDIT-114", 5),
    ("pattern-choice-nested.sacm.xmi", "top", "AF-EDIT-114", 5),
    ("pattern-choice.sacm.xmi", "line", "AF-EDIT-114", 3),
    ("pattern-choice.sacm.xmi", "parent", "AF-EDIT-114", 3),
    ("pattern-choice.sacm.xmi", "top", "AF-EDIT-114", 3),
    (
        "sacm_example_core_argument.sacm.xmi",
        "mark",
        "AF-EDIT-022",
        1,
    ),
    (
        "safety-case-sanitized-strict.sacm.xmi",
        "line",
        "AF-EDIT-020",
        3,
    ),
    (
        "safety-case-sanitized-strict.sacm.xmi",
        "parent",
        "AF-EDIT-020",
        7,
    ),
    (
        "safety-case-sanitized-strict.sacm.xmi",
        "top",
        "AF-EDIT-020",
        7,
    ),
];

fn sample(name: &str) -> Document {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../testdata/sacm")
        .join(name);
    let bytes =
        std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {}: {error}", path.display()));
    af_rebuild::read(&bytes).unwrap_or_else(|error| panic!("setup: {name}: {error}"))
}

/// A case with one public goal, a Strategy's: its removal empties the
/// interface the editor made for it, which goes too (MX16).
fn a_public_goal() -> Document {
    let mut session = Session::new(af_rebuild::editor_made::new_case(), 1);
    let drawn = view(session.document(), "en");
    let goal = drawn
        .nodes
        .iter()
        .find(|node| {
            node.kind == NodeKind::Goal && drawn.edges.iter().any(|edge| edge.to == node.id)
        })
        .map(|node| node.id.clone())
        .unwrap_or_else(|| panic!("setup: no goal under another"));
    let public = Command::SetPublic {
        element: goal,
        public: true,
        module: None,
    };
    let made = session.run(&public, "en");
    assert!(matches!(made, Ok(Some(_))), "setup: {made:?}");
    session.document().clone()
}

/// What came of changing each element of every sample, and of the cases the
/// editor made itself, by name.
fn every_sample() -> BTreeMap<&'static str, Changed> {
    let cases: Vec<(&str, Document)> = af_rebuild::SAMPLES
        .iter()
        .filter(|name| !cfg!(debug_assertions) || **name != LARGE)
        .map(|name| (*name, sample(name)))
        .chain(af_rebuild::editor_made::cases())
        .chain([("a public goal", a_public_goal())])
        .collect();
    let jobs: Vec<(usize, usize)> = (0..cases.len())
        .flat_map(|case| (0..PARTS).map(move |part| (case, part)))
        .collect();
    let next = AtomicUsize::new(0);
    let threads = std::thread::available_parallelism().map_or(2, usize::from);
    let mut parts: BTreeMap<&str, Vec<Changed>> = BTreeMap::new();
    std::thread::scope(|scope| {
        let workers: Vec<_> = (0..threads)
            .map(|_| {
                scope.spawn(|| {
                    let mut done = Vec::new();
                    while let Some((case, part)) = jobs.get(next.fetch_add(1, Ordering::Relaxed)) {
                        let (name, document) = &cases[*case];
                        done.push((*name, change_each(document, *part, PARTS)));
                    }
                    done
                })
            })
            .collect();
        for worker in workers {
            let done = worker
                .join()
                .unwrap_or_else(|panic| std::panic::resume_unwind(panic));
            for (name, changed) in done {
                parts.entry(name).or_default().push(changed);
            }
        }
    });
    parts
        .into_iter()
        .map(|(name, parts)| (name, Changed::together(parts)))
        .collect()
}

#[test]
fn step_3_each_element_changes_alone_and_back_and_as_said_beforehand() {
    let samples = every_sample();
    let mut problems = Vec::new();
    for (name, changed) in &samples {
        for broken in &changed.broken {
            problems.push(format!(
                "{name}: {} on {}: {:?}: {}",
                broken.edit,
                broken.on,
                broken.held,
                broken.what.join("; ")
            ));
        }
    }
    assert!(
        problems.is_empty(),
        "{} broken:\n{}",
        problems.len(),
        problems.join("\n")
    );
    let refused: BTreeSet<(&str, &str, String, usize)> = samples
        .iter()
        .flat_map(|(name, changed)| {
            changed
                .one_way
                .iter()
                .map(|((kind, code), count)| (*name, *kind, code.clone(), *count))
        })
        .collect();
    let listed: BTreeSet<(&str, &str, String, usize)> = NO_WAY_BACK
        .iter()
        .filter(|(name, ..)| samples.contains_key(name))
        .map(|(name, kind, code, count)| (*name, *kind, (*code).to_owned(), *count))
        .collect();
    let unlisted: Vec<_> = refused.difference(&listed).collect();
    let unmet: Vec<_> = listed.difference(&refused).collect();
    assert!(
        unlisted.is_empty() && unmet.is_empty(),
        "refused back, and not in NO_WAY_BACK so: {unlisted:?}\nin NO_WAY_BACK, and not met so: {unmet:?}"
    );
    // Each kind of edit is still made, so that a pass means something.
    let all = Changed::together(samples.into_values());
    assert_eq!(
        all.made.keys().copied().collect::<Vec<_>>(),
        [
            "acp",
            "add",
            "ball",
            "case name",
            "category name",
            "challenge",
            "evidence",
            "further description",
            "glossary name",
            "line",
            "line defeat",
            "line description",
            "mark",
            "module",
            "module name",
            "package description",
            "parent",
            "participant",
            "pattern topic",
            "remove",
            "term categories",
            "term definition",
            "term name",
            "term source",
            "term text",
            "text",
            "told",
            "top"
        ]
    );
    println!("made {:?}", all.made);
}

#[test]
fn step_3_each_refusal_of_a_way_back_has_its_reason_and_is_met() {
    let met: BTreeSet<(&str, &str)> = NO_WAY_BACK
        .iter()
        .map(|(_, kind, code, _)| (if *kind == "top" { "line" } else { *kind }, *code))
        .collect();
    let reasons: BTreeSet<(&str, &str)> = ONE_WAY
        .iter()
        .map(|(kind, code, _)| (*kind, *code))
        .collect();
    assert_eq!(met, reasons);
}

#[test]
fn the_case_and_modules_are_renamed_and_each_description_language_is_changed_once() {
    let case = sample("modular.sacm.xmi");
    let changed = Changed::together((0..PARTS).map(|part| change_each(&case, part, PARTS)));
    assert!(changed.broken.is_empty(), "{:?}", changed.broken);
    assert_eq!(changed.made.get("case name"), Some(&1));
    // Two missing descriptions to add and clear, and both English and
    // Japanese already present on the case.
    let modules = 2;
    assert_eq!(changed.made.get("module name"), Some(&modules));
    assert_eq!(
        changed.made.get("package description"),
        Some(&(modules + 2))
    );
}

#[test]
fn the_two_glossaries_and_each_named_entry_and_definition_language_change_once() {
    let case = sample("terms.sacm.xmi");
    let changed = Changed::together((0..PARTS).map(|part| change_each(&case, part, PARTS)));
    assert!(changed.broken.is_empty(), "{:?}", changed.broken);
    assert_eq!(changed.made.get("glossary name"), Some(&2));
    assert_eq!(changed.made.get("category name"), Some(&2));
    assert_eq!(changed.made.get("term name"), Some(&5));
    assert_eq!(changed.made.get("term definition"), Some(&8));
    assert_eq!(changed.made.get("term source"), Some(&1));
    assert_eq!(changed.made.get("term text"), Some(&6));
    assert_eq!(changed.made.get("term categories"), Some(&3));
}

#[test]
fn the_patterns_identifier_version_and_translated_topics_and_participant_change_once() {
    let case = sample("pattern-file.sacm.xmi");
    let changed = Changed::together((0..PARTS).map(|part| change_each(&case, part, PARTS)));
    assert!(changed.broken.is_empty(), "{:?}", changed.broken);
    // Identifier and version, plus applicability and consequences in
    // both English and Japanese. G2's participant also has both languages.
    assert_eq!(changed.made.get("pattern topic"), Some(&6));
    assert_eq!(changed.made.get("participant"), Some(&2));
}

#[test]
fn shared_lines_change_their_relationship_description_once_per_language() {
    let case = sample("description-kept.sacm.xmi");
    let changed = Changed::together((0..PARTS).map(|part| change_each(&case, part, PARTS)));
    assert!(changed.broken.is_empty(), "{:?}", changed.broken);
    // I1 is drawn through a Strategy, I2 has two sources. Each has one
    // description with English and Japanese values, shared by its lines.
    assert_eq!(changed.made.get("line description"), Some(&4));
}

#[test]
fn further_descriptions_change_separately_from_the_statement() {
    let case = sample("sample.sacm.xmi");
    let changed = change_each(&case, 0, 1);
    assert!(changed.broken.is_empty(), "{:?}", changed.broken);
    assert_eq!(changed.made.get("further description"), Some(&1));
}

#[test]
fn an_acp_description_changes_like_a_goal_even_when_not_drawn_as_one() {
    let case = sample("acps.sacm.xmi");
    let drawn = view(&case, "en");
    assert_eq!(drawn.descriptions.len(), 1);
    assert_eq!(drawn.descriptions[0].id, "ACP1");
    let changed = Changed::together((0..PARTS).map(|part| change_each(&case, part, PARTS)));
    assert!(changed.broken.is_empty(), "{:?}", changed.broken);
    // Each has an identifier, a name and a statement. ACP1 belongs to
    // the shared inference, so its text is changed only once per field.
    assert_eq!(
        changed.made.get("text"),
        Some(&(3 * (drawn.nodes.len() + drawn.descriptions.len())))
    );
}

#[test]
fn a_challenge_and_the_line_it_challenges_can_each_change_defeat_and_back() {
    let case = af_rebuild::editor_made::challenges();
    let changed = Changed::together((0..PARTS).map(|part| change_each(&case, part, PARTS)));
    assert!(changed.broken.is_empty(), "{:?}", changed.broken);
    // Mark the support, clear the defeated challenge of it. The outer
    // counter evidence has no challenge against it (W87).
    assert_eq!(changed.made.get("line defeat"), Some(&2));
    assert_eq!(
        changed
            .refused
            .get(&("line defeat", "AF-EDIT-118".to_owned())),
        Some(&1)
    );
}
