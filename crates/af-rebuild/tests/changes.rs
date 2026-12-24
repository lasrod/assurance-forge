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

use af_rebuild::changes::{Changed, ONE_WAY, change_each};
use sacm::model::Document;

/// A large case is shared out in this many parts, so that no thread is left
/// with all of it.
const PARTS: usize = 24;

/// The one sample a debug build leaves out: 246 nodes, more than half of the
/// time. The nightly takes it too, in a release build.
const LARGE: &str = "safety-case-sanitized-strict.sacm.xmi";

fn sample(name: &str) -> Document {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../testdata/sacm")
        .join(name);
    let bytes =
        std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {}: {error}", path.display()));
    af_rebuild::read(&bytes).unwrap_or_else(|error| panic!("setup: {name}: {error}"))
}

/// What came of changing each element of every sample, by sample.
fn every_sample() -> BTreeMap<&'static str, Changed> {
    let cases: Vec<(&str, Document)> = af_rebuild::SAMPLES
        .iter()
        .filter(|name| !cfg!(debug_assertions) || **name != LARGE)
        .map(|name| (*name, sample(name)))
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
    let all = Changed::together(samples.into_values());
    // Each kind of edit is still made, so that a pass means something.
    let made: BTreeSet<&str> = all.made.keys().copied().collect();
    assert_eq!(
        made.into_iter().collect::<Vec<_>>(),
        [
            "acp",
            "add",
            "ball",
            "challenge",
            "evidence",
            "line",
            "mark",
            "module",
            "parent",
            "remove",
            "text",
            "told",
            "top"
        ]
    );
    // And each way back listed as refused still is, one of them in the large
    // sample alone.
    let unused: Vec<String> = ONE_WAY
        .iter()
        .filter(|(kind, code, _)| !all.one_way.contains_key(&(*kind, (*code).to_owned())))
        .map(|(kind, code, why)| format!("{kind} {code}: {why}"))
        .collect();
    assert!(
        cfg!(debug_assertions) || unused.is_empty(),
        "listed, not refused: {unused:?}"
    );
    println!("made {:?}\none way {:?}", all.made, all.one_way);
}
