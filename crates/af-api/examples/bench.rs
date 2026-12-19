//! The native bench (P1 of `docs/roadmap/responsiveness.md`, RS2): times the
//! public calls of `Core` that the plan's Step one lists (the reads, the
//! menus' answers, an edit, undo, redo and the writes; not the moves,
//! connections and removals the menus lead to) on the samples and on
//! generated cases of
//! 2,000 and 5,000 nodes (10,000 for major releases) with their stress
//! variants, and measures
//! what the undo history holds after 100 edits. It checks no budget: it
//! tells where the time goes.
//!
//! ```text
//! cargo run --release -p af-api --example bench -- <out-dir> [--fonts <dir>] [--runs <n>]
//!     [--runs-large <n>] [--sizes <n,n,..>] [--variants <key,key,..>] [--release-sizes] [--reuse]
//! ```
//!
//! It writes each generated case to `<out-dir>` (`<size>-<variant>.sacm.xmi`,
//! with `.review.json` beside it when the variant has a review, and
//! `.made.json`, what was made), the probe of routing when it times
//! (`probe.sacm.xmi`), and `bench.json` and `bench.md`, the same as tables.
//! `--fonts` names a folder with DATUM's measured faces, as the layout
//! gallery takes it, so the layout is the application's; without it
//! the test faces in `testdata/fonts` are used, whose Japanese is only a
//! subset. `--runs` is how many times each operation is timed (5; the
//! median is reported; 0 makes the cases and measures nothing),
//! `--runs-large` the runs at 5,000 nodes and more (1), and `--sizes` the
//! generated sizes (2000,5000), `--variants` the variants made at each
//! (all six: plain, glossary, second-parents, proposals,
//! findings-duplicates, japanese). `--release-sizes` adds 10,000 nodes, run
//! for major releases only (the user's decision of 4 December 2026): its
//! cases take most of an hour to make (and its undo history held over 3 GB
//! before libSACM 0.5.1).
//!
//! Making the cases is most of the time: every node is two commands, each
//! made on the whole case as the editor makes it, so a case of 10,000
//! nodes takes many minutes. `--reuse` takes the cases an earlier run wrote
//! to `<out-dir>`, where it finds them. `pnpm --dir ui verify` makes its
//! cases so (P2): `--runs 0 --variants plain --reuse`, into a folder it
//! keeps between runs, and opens them in the browser.
//!
//! It runs on one thread. Memory is counted by a global allocator that
//! keeps the bytes live (`cap`); the timings run under it too, each
//! allocation and free one atomic add more than the application makes.

use std::alloc::System;
use std::fmt::Write as _;
use std::hint::black_box;
use std::process::ExitCode;
use std::time::Instant;

use af_api::Core;
use af_api::contract::{ElementKind, NodeKind, TextField};
use af_layout::{Fonts, Style};
use cap::Cap;
use sacm::xmi::{self, Mode, ReadOptions};

#[path = "common/cases.rs"]
mod cases;

use cases::{Made, Stress, Variant};

#[global_allocator]
static ALLOCATOR: Cap<System> = Cap::new(System, usize::MAX);

/// The operations timed, in the order each run makes them, with the public
/// call each times.
const OPERATIONS: [(&str, &str); 28] = [
    (
        "open",
        "`open` (strict read, view; the problem list is made after the diagram, RS7), then `open_review` where the case has a report",
    ),
    (
        "first diagram",
        "the first `diagram_ref`: layout, term marks, render model",
    ),
    (
        "diagram as JSON",
        "`serde_json` of `diagram_ref`, as the shells send it",
    ),
    ("outline", "`outline`"),
    ("evidence register", "`evidence`"),
    ("CSE register", "`cse`"),
    ("glossary", "`glossary`"),
    ("term uses", "`term_uses`"),
    ("review", "`review`"),
    ("add menu", "`add_choices` of a Goal with a subtree"),
    ("Move… targets", "`move_targets` of that Goal"),
    ("Connect… targets", "`connect_targets` of a Solution"),
    ("removal preview", "`removal` of that Goal"),
    (
        "removal preview of the top Goal",
        "`removal` of the outline's first Goal: everything under it",
    ),
    (
        "line menu",
        "`challenge_choices`, `acp_choices` and `multiplicity_choices` of the line from that \
         Goal to the first node under it, as a line's menu asks them",
    ),
    (
        "add",
        "`add` of a Solution under that Goal: the command and the view; the open proposals \
         are made again after it (RS6), below",
    ),
    ("text set", "`set_text` of that Goal's statement"),
    ("undo", "`undo` of the text set"),
    ("redo", "`redo` of it"),
    (
        "the rebase, one proposal a slice",
        "after the redo, `rebase_next` until no proposal waits: every open proposal made \
         again on the case, as the page asks for each in the background (RS6), timed whole",
    ),
    (
        "the longest slice",
        "the longest of those `rebase_next` calls: how long an edit can wait behind one",
    ),
    (
        "diagram after an edit",
        "`diagram_ref` after the redo: a whole layout, text sizes cached",
    ),
    ("problem list", "`problems` after the redo: derived again"),
    (
        "checked write",
        "`write`: XMI written, read back strictly, compared",
    ),
    (
        "recovery copy",
        "`recovery_copy`: the checked write and the review as JSON",
    ),
    (
        "an edit and the page's reads",
        "another `set_text`, then on its revision what the page reads after it (`useRead` in \
         `ui/src/useDocument.ts`): `diagram_ref`, it as JSON, `outline`, `packages`, \
         `history`, `problems`, `evidence`, `glossary`, `term_uses` and `review`, timed whole",
    ),
    (
        "the page's reads again",
        "the same reads but the diagram, again on that revision, as the page reads them after \
         another layout of it (another package shown, another text size)",
    ),
    (
        "a finding filed and the problem list",
        "`file_finding` on that Goal, then `problems`: the review changed, the case did not",
    ),
];

/// The edits the memory of the undo history is measured after: as many as
/// it keeps (`af_session::HISTORY`).
const EDITS: usize = af_session::HISTORY;

/// The smallest size the plan's stresses fit: 200 Solutions given a second
/// parent each, 101 Goals for the duplicates.
const MIN_SIZE: usize = 1_000;

/// The size from which a case is timed `--runs-large` times.
const LARGE: usize = 5_000;

/// The size from which only the plain case's undo history is counted: it
/// held gigabytes there with libSACM 0.5.0, a whole clone an edit. Since
/// 0.5.1 a snapshot shares what did not change (LIB-EDIT-027); the rule
/// stays until 10,000 nodes are run again, for a major release.
const HISTORY_ALL: usize = 10_000;

/// The probe of routing (H6): a case of 500 nodes with 10 second parents
/// half the diagram away.
const PROBE: (usize, usize) = (500, 10);

/// The large case with 50 open proposals, made as the proposals variant is.
const LARGE_PROPOSALS: &str = "the large case, 50 proposals";

struct Case {
    /// The size asked for, or `None` for a sample.
    size: Option<usize>,
    /// The variant's key, or the sample's name.
    key: String,
    made: Made,
    /// How long making it took, in seconds.
    generated: Option<f64>,
}

#[derive(Default)]
struct Measured {
    nodes: u32,
    edges: u32,
    elements: usize,
    file_bytes: usize,
    /// Each operation's times, in milliseconds.
    times: Vec<(&'static str, Vec<f64>)>,
    /// Bytes live: the document alone, as read; the open core with its
    /// diagram and problem list; the review held; and what 100 edits added.
    document: usize,
    snapshot: usize,
    core: usize,
    review: usize,
    history: Option<usize>,
}

impl Measured {
    fn median(&self, operation: &str) -> Option<f64> {
        let (_, times) = self.times.iter().find(|(name, _)| *name == operation)?;
        median(times)
    }
}

fn median(times: &[f64]) -> Option<f64> {
    let mut sorted = times.to_vec();
    sorted.sort_by(f64::total_cmp);
    match sorted.len() {
        0 => None,
        n if n % 2 == 1 => Some(sorted[n / 2]),
        n => Some((sorted[n / 2 - 1] + sorted[n / 2]) / 2.0),
    }
}

/// Runs `f` and gives its result with how long it took, in milliseconds.
fn timed<T>(f: impl FnOnce() -> T) -> (T, f64) {
    let start = Instant::now();
    let result = black_box(f());
    (result, start.elapsed().as_secs_f64() * 1000.0)
}

fn read(path: &str) -> Result<Vec<u8>, String> {
    std::fs::read(path).map_err(|error| format!("{path}: {error}"))
}

fn write(path: &str, contents: &str) -> Result<(), String> {
    std::fs::write(path, contents).map_err(|error| format!("{path}: {error}"))
}

/// The ids each run works on, chosen by one rule for every case from the
/// outline: the first Goal at or past a third of it that has a node under
/// it, the first Solution at or past half of it, and its first Goal.
struct Picks {
    goal: String,
    solution: String,
    /// The outline's first Goal, with everything under it.
    top: String,
}

fn picks(core: &Core) -> Result<Picks, String> {
    let rows = core.outline().ok_or("no outline")?.rows;
    let goal = (rows.len() / 3..rows.len().saturating_sub(1))
        .find(|&at| {
            rows[at].kind == NodeKind::Goal
                && !rows[at].reference
                && rows[at + 1].level > rows[at].level
        })
        .map(|at| rows[at].id.clone())
        .ok_or("no Goal with a node under it")?;
    let solution = (rows.len() / 2..rows.len())
        .chain(0..rows.len() / 2)
        .find(|&at| rows[at].kind == NodeKind::Solution && !rows[at].reference)
        .map(|at| rows[at].id.clone())
        .ok_or("no Solution")?;
    let top = rows
        .iter()
        .find(|row| row.kind == NodeKind::Goal && !row.reference)
        .map(|row| row.id.clone())
        .ok_or("no Goal")?;
    Ok(Picks {
        goal,
        solution,
        top,
    })
}

/// One run of every operation on a fresh core, in [`OPERATIONS`]' order.
fn run(fonts: &Fonts, case: &Case, run: usize, measured: &mut Measured) -> Result<(), String> {
    let mut core = Core::new(fonts.clone(), Style::default(), case.made.language);
    // As the shells make it: the open proposals made again after each
    // change, one a call (RS6).
    core.rebase_in_slices(true);
    let mut times: Vec<(&'static str, f64)> = Vec::new();
    let (opened, ms) = timed(|| cases::open(&mut core, &case.made));
    opened?;
    times.push(("open", ms));
    let picks = picks(&core)?;
    let (_, ms) = timed(|| core.diagram_ref().map(|at| at.diagram.nodes.len()));
    times.push(("first diagram", ms));
    let (json, ms) = timed(|| serde_json::to_string(&core.diagram_ref()));
    json.map_err(|error| error.to_string())?;
    times.push(("diagram as JSON", ms));
    times.push(("outline", timed(|| core.outline()).1));
    times.push(("evidence register", timed(|| core.evidence()).1));
    times.push(("CSE register", timed(|| core.cse()).1));
    times.push(("glossary", timed(|| core.glossary()).1));
    times.push(("term uses", timed(|| core.term_uses()).1));
    times.push(("review", timed(|| core.review()).1));
    times.push(("add menu", timed(|| core.add_choices(Some(&picks.goal))).1));
    times.push(("Move… targets", timed(|| core.move_targets(&picks.goal)).1));
    times.push((
        "Connect… targets",
        timed(|| core.connect_targets(&picks.solution)).1,
    ));
    times.push(("removal preview", timed(|| core.removal(&picks.goal)).1));
    times.push((
        "removal preview of the top Goal",
        timed(|| core.removal(&picks.top)).1,
    ));
    // The line's menu (`openLineMenu` in `ui/src/App.tsx`): a support line,
    // so its balls are asked too.
    let line = core
        .diagram_ref()
        .and_then(|at| {
            at.diagram
                .edges
                .iter()
                .find(|edge| edge.from == picks.goal && !edge.to_relationship)
                .map(|edge| {
                    (
                        edge.relationship.clone(),
                        edge.from.clone(),
                        edge.to.clone(),
                    )
                })
        })
        .ok_or("no line under the Goal")?;
    let (relationship, from, to) = (&line.0, &line.1, &line.2);
    times.push((
        "line menu",
        timed(|| {
            (
                core.challenge_choices(relationship, Some((from, to))),
                core.acp_choices(relationship, from, to),
                core.multiplicity_choices(relationship, from, to),
            )
        })
        .1,
    ));
    let revision = core.revision();
    let (added, ms) = timed(|| core.add(Some(&picks.goal), ElementKind::Solution, revision));
    applied("add", &added)?;
    times.push(("add", ms));
    let text = format!("Edited statement, run {run}.");
    let (set, ms) = timed(|| core.set_text(&picks.goal, TextField::Statement, &text));
    applied("text set", &set)?;
    times.push(("text set", ms));
    let (undone, ms) = timed(|| core.undo());
    applied("undo", &undone)?;
    times.push(("undo", ms));
    let (redone, ms) = timed(|| core.redo());
    applied("redo", &redone)?;
    times.push(("redo", ms));
    let mut longest: Option<f64> = None;
    let (_, ms) = timed(|| {
        loop {
            let (left, ms) = timed(|| core.rebase_next().map_or(0, |rebasing| rebasing.waiting));
            longest = Some(longest.map_or(ms, |was: f64| was.max(ms)));
            if left == 0 {
                break;
            }
        }
    });
    times.push(("the rebase, one proposal a slice", ms));
    if let Some(longest) = longest {
        times.push(("the longest slice", longest));
    }
    times.push((
        "diagram after an edit",
        timed(|| core.diagram_ref().map(|at| at.diagram.nodes.len())).1,
    ));
    times.push(("problem list", timed(|| core.problems()).1));
    let (written, ms) = timed(|| core.write());
    if !matches!(written, af_api::contract::WriteResult::Written { .. }) {
        return Err(format!("not written: {written:?}"));
    }
    times.push(("checked write", ms));
    let (copy, ms) = timed(|| core.recovery_copy("case.sacm.xmi", cases::AT));
    if !matches!(copy, af_api::RecoveryCopy::Keep { .. }) {
        return Err(format!("no recovery copy: {copy:?}"));
    }
    times.push(("recovery copy", ms));
    let text = format!("Edited again, run {run}.");
    let (read, ms) = timed(|| {
        let set = core.set_text(&picks.goal, TextField::Statement, &text);
        let json = serde_json::to_string(&core.diagram_ref()).map(|json| json.len());
        (
            set,
            json,
            core.outline().map(|outline| outline.rows.len()),
            core.packages().len(),
            core.history().revision,
            core.problems().map(|problems| problems.problems.len()),
            core.evidence().map(|evidence| evidence.rows.len()),
            core.glossary().map(|glossary| glossary.packages.len()),
            core.term_uses().map(|uses| uses.nodes.len()),
            core.review().map(|review| review.findings.len()),
        )
    });
    applied("the edit before the reads", &read.0)?;
    times.push(("an edit and the page's reads", ms));
    let (_, ms) = timed(|| {
        (
            core.outline().map(|outline| outline.rows.len()),
            core.packages().len(),
            core.history().revision,
            core.problems().map(|problems| problems.problems.len()),
            core.evidence().map(|evidence| evidence.rows.len()),
            core.glossary().map(|glossary| glossary.packages.len()),
            core.term_uses().map(|uses| uses.nodes.len()),
            core.review().map(|review| review.findings.len()),
        )
    });
    times.push(("the page's reads again", ms));
    let guideline = cases::claim_guideline()?;
    let (filed, ms) = timed(|| {
        let filed = core.file_finding(
            &picks.goal,
            std::slice::from_ref(&guideline),
            &format!("A finding filed by the bench, run {run}."),
            None,
            None,
            cases::AT,
        );
        (
            filed,
            core.problems().map(|problems| problems.problems.len()),
        )
    });
    if !matches!(filed.0, af_api::contract::ReviewResult::Done { .. }) {
        return Err(format!("finding not filed: {:?}", filed.0));
    }
    times.push(("a finding filed and the problem list", ms));
    for (name, ms) in times {
        match measured.times.iter_mut().find(|(known, _)| *known == name) {
            Some((_, list)) => list.push(ms),
            None => measured.times.push((name, vec![ms])),
        }
    }
    Ok(())
}

fn applied(what: &str, result: &af_api::contract::EditResult) -> Result<(), String> {
    match result {
        af_api::contract::EditResult::Applied { .. } => Ok(()),
        other => Err(format!("{what}: {other:?}")),
    }
}

/// The bytes live now.
fn live() -> usize {
    ALLOCATOR.allocated()
}

/// What the case holds in memory: the document as read, the open core, the
/// review, and the undo history after [`EDITS`] text sets, each the bytes
/// live after less those before. No diagram is laid out; the problem list
/// the open made is made again after the edits, so both counts hold one.
fn memory(
    fonts: &Fonts,
    case: &Case,
    measured: &mut Measured,
    history: bool,
) -> Result<(), String> {
    let strict = ReadOptions::default().with_mode(Mode::Strict);
    let before = live();
    let document = xmi::read(case.made.xmi.as_bytes(), &strict)
        .map_err(|error| format!("{error:?}"))?
        .into_document();
    measured.document = live().saturating_sub(before);
    measured.elements = document.elements().count();
    // A snapshot of the history is a clone of the document: since libSACM
    // 0.5.1 it shares everything with the original until an edit copies
    // what it changes.
    let before = live();
    let snapshot = document.clone();
    measured.snapshot = live().saturating_sub(before);
    drop(snapshot);
    drop(document);

    let mut core = Core::new(fonts.clone(), Style::default(), case.made.language);
    let before = live();
    match core.open(case.made.xmi.as_bytes()) {
        af_api::contract::OpenResult::Opened { nodes, edges, .. } => {
            measured.nodes = nodes;
            measured.edges = edges;
        }
        af_api::contract::OpenResult::Refused(refusal) => {
            return Err(format!("refused: {}", refusal.code));
        }
    }
    // The problem list the page reads after the open (RS7), counted with
    // the open core as before.
    core.problems();
    let opened = live();
    if let Some(review) = &case.made.review {
        match core.open_review(review.as_bytes(), cases::AT) {
            af_api::contract::ReviewOpened::Opened { .. } => {}
            other => return Err(format!("review refused: {other:?}")),
        }
        // Opening the report dropped the problem list read after the open:
        // made again, so both sides of each count hold one.
        core.problems();
    }
    measured.review = live().saturating_sub(opened);
    measured.core = live()
        .saturating_sub(before)
        .saturating_sub(measured.review);
    if !history {
        return Ok(());
    }
    let rows: Vec<String> = core
        .outline()
        .ok_or("no outline")?
        .rows
        .into_iter()
        .filter(|row| !row.reference)
        .map(|row| row.id)
        .collect();
    let before = live();
    for edit in 0..EDITS {
        let id = &rows[edit * rows.len() / EDITS];
        let text = format!("Statement edited for the memory count, edit {edit}.");
        applied("edit", &core.set_text(id, TextField::Statement, &text))?;
    }
    // The edits dropped the problem list read after the open: made again,
    // so both counts hold one.
    core.problems();
    measured.history = Some(live().saturating_sub(before));
    Ok(())
}

/// Milliseconds, to a precision that reads.
fn ms(value: Option<f64>) -> String {
    match value {
        None => "–".to_owned(),
        Some(v) if v < 1.0 => format!("{v:.2}"),
        Some(v) if v < 10.0 => format!("{v:.1}"),
        Some(v) => thousands(v.round() as u64),
    }
}

fn thousands(value: u64) -> String {
    let digits = value.to_string();
    let mut out = String::new();
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            out.push(',');
        }
        out.push(digit);
    }
    out
}

fn mb(bytes: usize) -> String {
    format!("{:.1}", bytes as f64 / (1024.0 * 1024.0))
}

fn kb(bytes: usize) -> String {
    format!("{:.1}", bytes as f64 / 1024.0)
}

fn case_name(case: &Case) -> String {
    match case.size {
        Some(size) => format!("{} {}", thousands(size as u64), case.key),
        None => case.key.clone(),
    }
}

/// The commit and the machine, as well as can be told.
fn provenance() -> (String, String) {
    let git = |args: &[&str]| {
        std::process::Command::new("git")
            .args(args)
            .output()
            .ok()
            .filter(|output| output.status.success())
            .map(|output| String::from_utf8_lossy(&output.stdout).trim().to_owned())
    };
    let commit = git(&["rev-parse", "--short", "HEAD"]).unwrap_or_else(|| "unknown".to_owned());
    let dirty = git(&["status", "--porcelain", "--untracked-files=no"])
        .is_some_and(|status| !status.is_empty());
    let commit = if dirty {
        format!("{commit}-dirty")
    } else {
        commit
    };
    let cpu = std::env::var("PROCESSOR_IDENTIFIER").unwrap_or_else(|_| "unknown CPU".to_owned());
    let threads = std::thread::available_parallelism().map_or(0, std::num::NonZero::get);
    let machine = format!(
        "{} ({} hardware threads), {}",
        cpu,
        threads,
        std::env::consts::OS
    );
    (commit, machine)
}

struct Options {
    out: String,
    faces: Option<String>,
    runs: usize,
    sizes: Vec<usize>,
    /// Reuse the cases an earlier run wrote to the out-dir.
    reuse: bool,
    /// The runs at 5,000 nodes and more.
    runs_large: usize,
    /// The variants made at each size.
    variants: Vec<Variant>,
}

fn options() -> Result<Options, String> {
    let usage =
        "usage: bench <out-dir> [--fonts <dir>] [--runs <n>] [--sizes <n,n,..>] [--variants <key,key,..>] [--release-sizes] [--runs-large <n>] [--reuse]".to_owned();
    let mut args = std::env::args().skip(1);
    let mut options = Options {
        out: String::new(),
        faces: None,
        runs: 5,
        sizes: vec![2_000, 5_000],
        reuse: false,
        runs_large: 1,
        variants: Variant::ALL.to_vec(),
    };
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--reuse" => options.reuse = true,
            "--runs-large" => {
                options.runs_large = args
                    .next()
                    .and_then(|runs| runs.parse().ok())
                    .filter(|&runs| runs > 0)
                    .ok_or("--runs-large needs a number above 0")?;
            }
            "--release-sizes" => {
                if !options.sizes.contains(&10_000) {
                    options.sizes.push(10_000);
                }
            }
            "--fonts" => options.faces = Some(args.next().ok_or("--fonts needs a folder")?),
            "--runs" => {
                options.runs = args
                    .next()
                    .and_then(|runs| runs.parse().ok())
                    .ok_or("--runs needs a number")?;
            }
            "--variants" => {
                options.variants = args
                    .next()
                    .ok_or("--variants needs variants")?
                    .split(',')
                    .map(|key| {
                        Variant::ALL
                            .into_iter()
                            .find(|variant| variant.key() == key.trim())
                            .ok_or_else(|| format!("no variant {key}"))
                    })
                    .collect::<Result<_, _>>()?;
            }
            "--sizes" => {
                options.sizes = args
                    .next()
                    .ok_or("--sizes needs sizes")?
                    .split(',')
                    .map(|size| size.trim().parse().map_err(|_| usage.clone()))
                    .collect::<Result<_, _>>()?;
            }
            _ if options.out.is_empty() && !arg.starts_with("--") => options.out = arg,
            _ => return Err(usage),
        }
    }
    if options.out.is_empty() {
        return Err(usage);
    }
    if let Some(size) = options.sizes.iter().find(|&&size| size < MIN_SIZE) {
        return Err(format!(
            "{size} nodes: the plan's stresses (200 second parents, 50 duplicate \
             identifiers) need at least {MIN_SIZE}"
        ));
    }
    Ok(options)
}

fn fonts(faces: Option<&str>) -> Result<Fonts, String> {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
    let files = match faces {
        Some(dir) => [
            format!("{dir}/IBMPlexSans-Regular.ttf"),
            format!("{dir}/IBMPlexSans-SemiBold.ttf"),
            format!("{dir}/IBMPlexSansJP-Regular.ttf"),
            format!("{dir}/IBMPlexSansJP-SemiBold.ttf"),
            format!("{dir}/IBMPlexMono-Regular.ttf"),
        ],
        None => [
            format!("{root}/testdata/fonts/IBMPlexSans-Regular.ttf"),
            format!("{root}/testdata/fonts/IBMPlexSans-SemiBold.ttf"),
            format!("{root}/testdata/fonts/AFTestSansJP-Regular.ttf"),
            format!("{root}/testdata/fonts/AFTestSansJP-SemiBold.ttf"),
            format!("{root}/testdata/fonts/IBMPlexMono-Regular.ttf"),
        ],
    };
    let [a, b, c, d, e] = files;
    Fonts::new(read(&a)?, read(&b)?, read(&c)?, read(&d)?, read(&e)?)
        .map_err(|error| format!("{error:?}"))
}

/// The case an earlier run wrote at `stem`, if it wrote one.
fn reused(stem: &str, size: usize, variant: Variant) -> Result<Option<Case>, String> {
    let (Ok(xmi), Ok(about)) = (
        std::fs::read_to_string(format!("{stem}.sacm.xmi")),
        std::fs::read_to_string(format!("{stem}.made.json")),
    ) else {
        return Ok(None);
    };
    let about: serde_json::Value = serde_json::from_str(&about).map_err(|e| e.to_string())?;
    let review = std::fs::read_to_string(format!("{stem}.review.json")).ok();
    // Made by this generator with these stresses, its report beside it
    // where it has one: else made again.
    let reviewed = matches!(variant, Variant::Proposals | Variant::FindingsAndDuplicates);
    if about["generator"].as_u64() != Some(u64::from(cases::VERSION))
        || about["stress"] != stress_json()
        || reviewed != review.is_some()
    {
        eprintln!("{stem}: made by another generator or with other stresses: made again");
        return Ok(None);
    }
    let text = |key: &str| about[key].as_str().map(str::to_owned);
    Ok(Some(Case {
        size: Some(size),
        key: variant.key().to_owned(),
        made: Made {
            xmi,
            review,
            language: variant.language(),
            made: text("made").unwrap_or_default(),
            note: text("note"),
        },
        generated: about["generatedSeconds"].as_f64(),
    }))
}

/// The stresses the cases are made with, as `.made.json` keeps them.
fn stress_json() -> serde_json::Value {
    let stress = Stress::PLAN;
    serde_json::json!([
        stress.terms,
        stress.second_parents,
        stress.proposals,
        stress.findings,
        stress.duplicates,
    ])
}

fn run_all() -> Result<(), String> {
    let options = options()?;
    let out = &options.out;
    std::fs::create_dir_all(out).map_err(|error| format!("{out}: {error}"))?;
    let fonts = fonts(options.faces.as_deref())?;
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
    let started = Instant::now();

    let mut cases = Vec::new();
    for (file, name, language) in [
        (
            "safety-case-sanitized-strict.sacm.xmi",
            "the large case",
            "en",
        ),
        ("oasc-ja.sacm.xmi", "oasc-ja", "ja"),
    ] {
        let bytes = read(&format!("{root}/testdata/sacm/{file}"))?;
        cases.push(Case {
            size: None,
            key: name.to_owned(),
            made: Made {
                xmi: String::from_utf8(bytes).map_err(|error| error.to_string())?,
                review: None,
                language,
                made: String::new(),
                note: None,
            },
            generated: None,
        });
    }
    // The large case with the proposals' stress (P8): every change of the
    // case makes its 50 proposals again, where an edit's budget is set.
    if options.variants.contains(&Variant::Proposals) {
        let made = cases::variant(&cases[0].made.xmi, 0, Variant::Proposals, Stress::PLAN)?;
        cases.push(Case {
            size: None,
            key: LARGE_PROPOSALS.to_owned(),
            made,
            generated: None,
        });
    }
    // The probe of H6: lines to a second parent half the diagram away, on a
    // small case, where such a line is still routed (on a large one its
    // search gives up past `MAX_GRID` points). The variants' second parents
    // are each beside their first. Made only to be timed, and written to
    // `<out-dir>/probe.sacm.xmi`, for the layout's own timing
    // (`af-layout`'s `routing` example).
    if options.runs > 0 {
        eprintln!(
            "[{:>6.1}s] generating the probe",
            started.elapsed().as_secs_f64()
        );
        let (made, ms) = timed(|| {
            cases::plain(PROBE.0, "en")
                .and_then(|plain| cases::second_parents(&plain, PROBE.1, true))
        });
        let made = made?;
        write(&format!("{out}/probe.sacm.xmi"), &made)?;
        cases.push(Case {
            size: None,
            key: format!("{} nodes, {} far second parents", PROBE.0, PROBE.1),
            made: Made {
                xmi: made,
                review: None,
                language: "en",
                made: format!("{} second parents, each half the outline away", PROBE.1),
                note: None,
            },
            generated: Some(ms / 1000.0),
        });
    }
    for &size in &options.sizes {
        let mut plain: Option<(String, f64)> = None;
        for &variant in &options.variants {
            let stem = format!("{out}/{size}-{}", variant.key());
            if options.reuse
                && let Some(case) = reused(&stem, size, variant)?
            {
                eprintln!("[{:>6.1}s] reused {stem}", started.elapsed().as_secs_f64());
                // The other variants are made from it, if made again.
                if variant == Variant::Plain {
                    plain = Some((case.made.xmi.clone(), case.generated.unwrap_or_default()));
                }
                cases.push(case);
                continue;
            }
            eprintln!(
                "[{:>6.1}s] generating {size}: {}",
                started.elapsed().as_secs_f64(),
                variant.key()
            );
            // The Japanese case is made anew, not from the plain one.
            let (xmi, seconds) = match &plain {
                _ if variant == Variant::Japanese => (String::new(), 0.0),
                Some(made) => made.clone(),
                None => {
                    let (xmi, ms) = timed(|| cases::plain(size, "en"));
                    let made = (xmi?, ms / 1000.0);
                    plain = Some(made.clone());
                    made
                }
            };
            let (made, ms) = timed(|| cases::variant(&xmi, size, variant, Stress::PLAN));
            let made = made?;
            // The plain case's time is in each variant made from it, but the
            // Japanese, which is made anew.
            let generated = match variant {
                Variant::Plain => seconds,
                Variant::Japanese => ms / 1000.0,
                _ => seconds + ms / 1000.0,
            };
            write(&format!("{stem}.sacm.xmi"), &made.xmi)?;
            if let Some(review) = &made.review {
                write(&format!("{stem}.review.json"), review)?;
            }
            let about = serde_json::json!({
                "language": made.language,
                "made": made.made,
                "note": made.note,
                "generatedSeconds": generated,
                "generator": cases::VERSION,
                "stress": stress_json(),
            });
            write(&format!("{stem}.made.json"), &about.to_string())?;
            cases.push(Case {
                size: Some(size),
                key: variant.key().to_owned(),
                made,
                generated: Some(generated),
            });
        }
    }

    if options.runs == 0 {
        eprintln!(
            "[{:>6.1}s] cases made; nothing measured (--runs 0)",
            started.elapsed().as_secs_f64()
        );
        return Ok(());
    }
    let started = Instant::now();
    let mut results = Vec::new();
    for case in &cases {
        let mut measured = Measured {
            file_bytes: case.made.xmi.len(),
            ..Measured::default()
        };
        // The proposals' rebase in each of the 100 edits would take as long
        // as the rest of the bench. At 10,000 nodes only the plain case's
        // history is counted (`HISTORY_ALL`).
        let history = case.key != Variant::Proposals.key()
            && case.key != LARGE_PROPOSALS
            && (case.size.is_none_or(|size| size < HISTORY_ALL)
                || case.key == Variant::Plain.key());
        eprintln!(
            "[{:>6.1}s] measuring {}",
            started.elapsed().as_secs_f64(),
            case_name(case)
        );
        memory(&fonts, case, &mut measured, history)?;
        let runs = if case.size.is_some_and(|size| size >= LARGE) {
            options.runs_large
        } else {
            options.runs
        };
        for index in 0..runs {
            run(&fonts, case, index, &mut measured)?;
        }
        results.push(measured);
    }
    let elapsed = started.elapsed().as_secs_f64();
    let (commit, machine) = provenance();
    let fonts_used = if options.faces.is_some() {
        "DATUM's measured faces (`--fonts`)"
    } else {
        "the test faces in `testdata/fonts` (Japanese a subset)"
    };

    // The JSON.
    let json = serde_json::json!({
        "commit": commit,
        "machine": machine,
        "fonts": fonts_used,
        "runs": options.runs,
        "runsLarge": options.runs_large,
        "seconds": elapsed,
        "operations": OPERATIONS.iter().map(|(name, call)| serde_json::json!({"name": name, "call": call})).collect::<Vec<_>>(),
        "cases": cases.iter().zip(&results).map(|(case, measured)| serde_json::json!({
            "case": case_name(case),
            "size": case.size,
            "variant": case.key,
            "language": case.made.language,
            "nodes": measured.nodes,
            "edges": measured.edges,
            "elements": measured.elements,
            "fileBytes": measured.file_bytes,
            "made": case.made.made,
            "note": case.made.note,
            "generatedSeconds": case.generated,
            "medianMs": measured.times.iter().map(|(name, times)| (name.to_string(), serde_json::json!(median(times)))).collect::<serde_json::Map<_, _>>(),
            "timesMs": measured.times.iter().map(|(name, times)| (name.to_string(), serde_json::json!(times))).collect::<serde_json::Map<_, _>>(),
            "memoryBytes": {
                "document": measured.document,
                "snapshot": measured.snapshot,
                "openCore": measured.core,
                "review": measured.review,
                "historyAfter100Edits": measured.history,
            },
        })).collect::<Vec<_>>(),
    });
    write(
        &format!("{out}/bench.json"),
        &serde_json::to_string_pretty(&json).map_err(|error| error.to_string())?,
    )?;

    // The tables.
    let mut md = String::new();
    let _ = writeln!(md, "# The native bench\n");
    let _ = writeln!(
        md,
        "Commit `{commit}`, release build, one thread; {machine}; {fonts_used}. \
         Each time is the median of {} runs{}, in milliseconds, each run on a fresh core. \
         The machine may have been in use, and the timings run under the counting \
         allocator. Measuring took {:.0} s, after the cases were made.\n",
        options.runs,
        if options.sizes.iter().any(|&size| size >= LARGE) {
            format!(" ({} at 5,000 nodes and more)", options.runs_large)
        } else {
            String::new()
        },
        elapsed
    );
    let _ = writeln!(md, "## The cases\n");
    let _ = writeln!(
        md,
        "| Case | Nodes | Edges | SACM elements | File | Made | Generated in |\n|---|--:|--:|--:|--:|---|--:|"
    );
    for (case, measured) in cases.iter().zip(&results) {
        let _ = writeln!(
            md,
            "| {} | {} | {} | {} | {} KB | {} | {} |",
            case_name(case),
            thousands(u64::from(measured.nodes)),
            thousands(u64::from(measured.edges)),
            thousands(measured.elements as u64),
            thousands((measured.file_bytes / 1024) as u64),
            if case.made.made.is_empty() {
                "–".to_owned()
            } else {
                case.made.made.clone()
            },
            case.generated
                .map_or_else(|| "–".to_owned(), |seconds| format!("{seconds:.1} s")),
        );
    }
    for (case, _) in cases.iter().zip(&results) {
        if let Some(note) = &case.made.note {
            let _ = writeln!(md, "\n{}: {note}.", case_name(case));
        }
    }
    let mut groups: Vec<(String, Vec<usize>)> = vec![(
        "The samples".to_owned(),
        (0..cases.len())
            .filter(|&i| cases[i].size.is_none())
            .collect(),
    )];
    for &size in &options.sizes {
        groups.push((
            format!("{} nodes", thousands(size as u64)),
            (0..cases.len())
                .filter(|&i| cases[i].size == Some(size))
                .collect(),
        ));
    }
    for (title, members) in &groups {
        let _ = writeln!(md, "\n## {title}, median ms\n");
        let header: Vec<String> = members.iter().map(|&i| cases[i].key.clone()).collect();
        let _ = writeln!(md, "| Operation | {} |", header.join(" | "));
        let _ = writeln!(md, "|---|{}", "--:|".repeat(members.len()));
        for (name, _) in OPERATIONS {
            let cells: Vec<String> = members
                .iter()
                .map(|&i| ms(results[i].median(name)))
                .collect();
            let _ = writeln!(md, "| {name} | {} |", cells.join(" | "));
        }
    }
    let _ = writeln!(md, "\n## Memory, MB\n");
    let _ = writeln!(
        md,
        "| Case | Document as read | A clone of it, KB | Open core | Review | Undo history after {EDITS} edits | Per edit, KB |\n|---|--:|--:|--:|--:|--:|--:|"
    );
    for (case, measured) in cases.iter().zip(&results) {
        let per_edit = measured.history.map(|history| history / EDITS);
        let _ = writeln!(
            md,
            "| {} | {} | {} | {} | {} | {} | {} |",
            case_name(case),
            mb(measured.document),
            kb(measured.snapshot),
            mb(measured.core),
            mb(measured.review),
            measured
                .history
                .map_or_else(|| "not measured".to_owned(), mb),
            per_edit.map_or_else(|| "–".to_owned(), kb),
        );
    }
    let _ = writeln!(md, "\n## What each operation times\n");
    let _ = writeln!(md, "| Operation | The public call of `Core` |\n|---|---|");
    for (name, call) in OPERATIONS {
        let _ = writeln!(md, "| {name} | {call} |");
    }
    let _ = writeln!(
        md,
        "\nMemory is the bytes live, counted by a global allocator (`cap`): the document as \
         libSACM reads it; the core after open, with its view and problem list and no \
         diagram (the review apart); the review the report opened; and what {EDITS} \
         statement sets add, each keeping a snapshot of the document, the problem list held \
         before and after; beside them, what a clone of the document allocates, which is \
         what a snapshot is. Since libSACM 0.5.1 a clone shares everything with the \
         original and an edit copies only what it changes, so a snapshot holds about what \
         its edit changed (LIB-EDIT-027). The proposals variant's history is not measured: \
         each of the {EDITS} edits would make the 50 proposals again. At 10,000 nodes only \
         the plain case's is."
    );
    write(&format!("{out}/bench.md"), &md)?;
    eprintln!("[{elapsed:>6.1}s] done: {out}/bench.md");
    Ok(())
}

fn main() -> ExitCode {
    match run_all() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
