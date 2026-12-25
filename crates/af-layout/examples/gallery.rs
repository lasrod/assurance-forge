//! The layout gallery: lays out each fixture, checks its geometry, and writes
//! an SVG of each and a table of what the checks found. It is how a layout
//! change is judged: run it before and after, and compare.
//!
//! ```text
//! cargo run --release -p af-layout --example gallery -- <out-dir> [--fonts <dir>] [--shared-leaves-once]
//! ```
//!
//! `--fonts` names a folder with DATUM's measured faces (`FACE_FILES`),
//! such as `ui/node_modules/@assurance-forge/datum-fonts/dist/measured`, so
//! the layout is the one the application makes. Without it, the test faces in
//! `testdata/fonts` are used, whose Japanese is only a subset.
//! `--shared-leaves-once` draws a shared leaf once, with a line from each
//! parent, as View ▸ Draw shared elements once does (#996), where the
//! default draws it under each parent.
//!
//! Each `<name>.svg` is the SVG export's (`af-export`, X1 of the diagram
//! export plan), with the faces subset and embedded, and with the lines the
//! checks found passing through a node, across an assurance claim point's
//! label or square or across a ball's label drawn red, and the nodes they
//! pass through, overlap or let text out of outlined red. It writes
//! `gallery.json` with each fixture's measurements, and `gallery.md`, the
//! same as a table. It fails when a fixture's geometry is invalid
//! (`af_layout::Report::is_valid`), or when a face's subset would draw a
//! fixture's text otherwise than it was measured.

use std::fmt::Write as _;
use std::process::ExitCode;
use std::time::Instant;

use std::collections::HashSet;

use af_layout::svg::{Theme, Words};
use af_layout::{Diagram, Engine, FaceName, Fonts, Report, SharedLeaves, Style};
use sacm::xmi::{self, Mode, ReadOptions};

/// DATUM's measured faces, in the order `Fonts::new` takes them.
const FACE_FILES: [&str; 5] = [
    "IBMPlexSans-Regular.ttf",
    "IBMPlexSans-SemiBold.ttf",
    "IBMPlexSansJP-Regular.ttf",
    "IBMPlexSansJP-SemiBold.ttf",
    "IBMPlexMono-Regular.ttf",
];

/// The export of `diagram`, with what `report` found drawn red.
fn picture(
    engine: &Engine,
    view: &af_gsn::view::View,
    diagram: &Diagram,
    report: &Report,
    words: &Words<'_>,
) -> Result<Vec<u8>, String> {
    let titles = |node: &af_layout::DiagramNode| {
        view.nodes
            .iter()
            .find(|each| each.id == node.id)
            .and_then(af_export::node_title)
    };
    let mut picture = af_export::picture(
        engine,
        diagram,
        Theme::Light,
        words,
        af_export::NOTICE,
        titles,
    )
    .map_err(|refusal| format!("{refusal:?}"))?;
    // The lines through a node; an assurance claim point's line, and what
    // its label is drawn over.
    let carrying = |claim: &str| {
        diagram
            .edges
            .iter()
            .find(|edge| edge.acps.iter().any(|acp| acp.claim == claim))
            .map(|edge| edge.relationship.as_str())
    };
    let bad_edges: HashSet<usize> = report
        .edge_node_intersections
        .iter()
        .map(|i| i.relationship.as_str())
        .chain(report.acp_label_overlaps.iter().flat_map(|o| {
            [Some(o.other.as_str()), carrying(&o.claim)]
                .into_iter()
                .flatten()
        }))
        .chain(report.acp_square_overlaps.iter().flat_map(|o| {
            [Some(o.relationship.as_str()), carrying(&o.claim)]
                .into_iter()
                .flatten()
        }))
        .chain(
            report
                .ball_label_crossings
                .iter()
                .flat_map(|o| [o.relationship.as_str(), o.other.as_str()]),
        )
        .flat_map(|relationship| {
            diagram
                .edges
                .iter()
                .enumerate()
                .filter(move |(_, edge)| edge.relationship == relationship)
                .map(|(index, _)| index)
        })
        .collect();
    let bad_nodes: HashSet<String> = report
        .edge_node_intersections
        .iter()
        .map(|i| i.node.as_str())
        .chain(report.text_escapes.iter().map(|e| e.node.as_str()))
        .chain(
            report
                .acp_label_overlaps
                .iter()
                .map(|o| o.other.as_str())
                .filter(|other| diagram.nodes.iter().any(|node| node.id == *other)),
        )
        .chain(
            report
                .node_overlaps
                .iter()
                .flat_map(|(a, b)| [a.as_str(), b.as_str()]),
        )
        .map(af_layout::svg::node_id)
        .collect();
    for group in picture.tree.elements_mut() {
        match group.attribute("class") {
            Some("af-edges") => {
                for (index, edge) in group.elements_mut().enumerate() {
                    if bad_edges.contains(&index) {
                        edge.set("class", "af-edge af-bad");
                    }
                }
            }
            Some("af-nodes") => {
                for node in group.elements_mut() {
                    if node
                        .attribute("id")
                        .is_some_and(|id| bad_nodes.contains(id))
                    {
                        let class = format!("{} af-bad", node.attribute("class").unwrap_or(""));
                        node.set("class", class);
                    }
                }
            }
            _ => {}
        }
    }
    if let Some(style) = picture
        .tree
        .elements_mut()
        .find(|element| element.name == "style")
    {
        style.children.push(af_layout::svg::Content::Text(
            ".af-bad .af-shape,.af-bad .af-line{stroke:#d00}.af-bad .af-head-filled{fill:#d00;stroke:#d00}"
                .to_owned(),
        ));
    }
    af_export::embed(&picture.unpacked(), &|face| engine.fonts().bytes(face))
        .map_err(|refusal| format!("{refusal:?}"))
}

/// The gallery: file in `testdata/sacm`, the language its text is shown in,
/// and what it is there to show.
const FIXTURES: [(&str, &str, &str); 22] = [
    (
        "sacm_example_core_argument.sacm.xmi",
        "en",
        "an ordinary, readable argument",
    ),
    (
        "assurance-forge-example.sacm.xmi",
        "en",
        "the welcome page's example: every element and mark the editor supports",
    ),
    (
        "gallery-shared-support.sacm.xmi",
        "en",
        "support and evidence shared at different depths",
    ),
    (
        "shared-leaves.sacm.xmi",
        "en",
        "a Solution, a Context and an Assumption shared by several Goals, drawn under each (#996)",
    ),
    (
        "gallery-attachments.sacm.xmi",
        "en",
        "several context, assumption and justification attachments",
    ),
    (
        "gallery-long-text.sacm.xmi",
        "en",
        "long names and statements, unbroken identifiers",
    ),
    (
        "gallery-japanese.sacm.xmi",
        "ja",
        "Japanese and mixed-language text",
    ),
    (
        "challenges.sacm.xmi",
        "en",
        "challenges of nodes and of relationships",
    ),
    (
        "acps.sacm.xmi",
        "en",
        "assurance claim points: a description, a confidence argument elsewhere, a local confidence goal",
    ),
    (
        "marks-on-shared-lines.sacm.xmi",
        "en",
        "marks where lines run together: an assurance claim point on a line that shares a long stem, a ball's label beside a sibling line",
    ),
    (
        "marks-in-a-wide-fan.sacm.xmi",
        "en",
        "marks in a wide fan: an assurance claim point on each of twelve lines, with room made for their labels",
    ),
    (
        "pattern.sacm.xmi",
        "en",
        "a pattern: the 99-command example, with multiplicity, optionality and the uninstantiated mark",
    ),
    (
        "pattern-choice.sacm.xmi",
        "en",
        "a pattern with a choice: the solid diamond labelled 1 of 3 (GSN Figure 1:3-1)",
    ),
    (
        "pattern-choice-ball.sacm.xmi",
        "en",
        "a ball before a choice: for each hazard, choose 1 of 2 (GSN v3 2:8.1.6), the ball's label and the choice's starting at one x",
    ),
    (
        "modular.sacm.xmi",
        "en",
        "modules: away goals, assumptions, justifications, solutions and contexts, through an interface too, the public decorator on what the interface publishes, and citations drawn neutral",
    ),
    (
        "modular-references.sacm.xmi",
        "en",
        "module and contract references: in support of a goal, as context of a goal and of a strategy",
    ),
    (
        "modular-contract.sacm.xmi",
        "en",
        "goals to be supported by contract: the contract decorator below a goal, beside an undeveloped goal, and with the uninstantiated triangle",
    ),
    (
        "defeat.sacm.xmi",
        "en",
        "defeat: GSN's cross over a defeated goal, assumption, justification, goal of unknown kind and away goal, the undeveloped mark with it, and on a defeated line of support, of context and of challenge, clear of an assurance claim point and a ball",
    ),
    (
        "contract.sacm.xmi",
        "en",
        "a contract module: away goals, an away assumption and an away context through two interfaces, an away goal supported by another, and the contract reference that opens it",
    ),
    (
        "gallery-roots-and-cycle.sacm.xmi",
        "en",
        "several roots and a cycle",
    ),
    ("oasc-ja.sacm.xmi", "ja", "a realistic case in Japanese"),
    (
        "safety-case-sanitized-strict.sacm.xmi",
        "en",
        "the large realistic case",
    ),
];

/// The architecture views in the gallery (the contracts plan's K3): file in
/// `testdata/sacm`, the module of modules it is the view of (`None` for the
/// whole case), the language, and what it is there to show.
const ARCHITECTURES: [(&str, Option<&str>, &str, &str); 3] = [
    (
        "architecture.sacm.xmi",
        None,
        "en",
        "the architecture view of a case: support, context, composite and two-way links, a contract, a module of modules, and interface connectors",
    ),
    (
        "architecture.sacm.xmi",
        Some("pkg_platform"),
        "ja",
        "the architecture view of a module of modules, in Japanese",
    ),
    (
        "nested-modules.sacm.xmi",
        None,
        "en",
        "the architecture view of a case whose module holds modules",
    ),
];

/// Layouts timed for each fixture; the median is reported.
const RUNS: usize = 5;

fn read(path: &str) -> Result<Vec<u8>, String> {
    std::fs::read(path).map_err(|error| format!("{path}: {error}"))
}

fn run() -> Result<(), String> {
    let mut args = std::env::args().skip(1);
    let mut out = None;
    let mut faces = None;
    let mut shared = SharedLeaves::Copied;
    while let Some(arg) = args.next() {
        if arg == "--fonts" {
            faces = Some(args.next().ok_or("--fonts needs a folder")?);
        } else if arg == "--shared-leaves-once" {
            shared = SharedLeaves::Once;
        } else {
            out = Some(arg);
        }
    }
    let out = out.ok_or("usage: gallery <out-dir> [--fonts <dir>] [--shared-leaves-once]")?;
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
    let test_faces = [
        "IBMPlexSans-Regular.ttf",
        "IBMPlexSans-SemiBold.ttf",
        "AFTestSansJP-Regular.ttf",
        "AFTestSansJP-SemiBold.ttf",
        "IBMPlexMono-Regular.ttf",
    ];
    let paths: Vec<String> = match &faces {
        Some(dir) => FACE_FILES
            .iter()
            .map(|file| format!("{dir}/{file}"))
            .collect(),
        None => test_faces
            .iter()
            .map(|file| format!("{root}/testdata/fonts/{file}"))
            .collect(),
    };
    let bytes: Vec<Vec<u8>> = paths.iter().map(|p| read(p)).collect::<Result<_, _>>()?;
    std::fs::create_dir_all(&out).map_err(|e| format!("{out}: {e}"))?;
    let fonts = || {
        Fonts::new(
            bytes[0].clone(),
            bytes[1].clone(),
            bytes[2].clone(),
            bytes[3].clone(),
            bytes[4].clone(),
        )
        .map_err(|error| format!("{error:?}"))
    };

    let mut json = String::from("[\n");
    let mut table = String::new();
    let _ = writeln!(
        table,
        "Fonts: {}\n\n| Fixture | Shows | Nodes | Edges | Overlaps | Lines through nodes | Text outside | Balls over nodes | Ball labels over lines | ACP labels over lines or nodes | ACP squares over other lines | Edge crossings | Unplaced edges | Size (px) | Layout, cold (ms) | Layout, warm (ms) | SVG (KB) |\n|---|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|",
        if faces.is_some() {
            "DATUM's measured faces"
        } else {
            "test faces (Japanese subset)"
        }
    );
    let mut invalid = 0;
    let mut unlike = Vec::new();
    // Each argument view, then each architecture view (`Some` of its scope).
    let all: Vec<(&str, Option<Option<&str>>, &str, &str)> = FIXTURES
        .iter()
        .map(|&(file, language, shows)| (file, None, language, shows))
        .chain(
            ARCHITECTURES
                .iter()
                .map(|&(file, of, language, shows)| (file, Some(of), language, shows)),
        )
        .collect();
    for (i, &(file, architecture, language, shows)) in all.iter().enumerate() {
        let bytes = read(&format!("{root}/testdata/sacm/{file}"))?;
        let document = xmi::read(&bytes, &ReadOptions::default().with_mode(Mode::Strict))
            .map_err(|error| format!("{file}: refused: {}", error.code().as_str()))?;
        let whole = af_gsn::view::view(document.document(), language);
        let architecture = match architecture {
            Some(of) => Some(
                af_gsn::architecture::architecture(document.document(), &whole, of, language)
                    .ok_or_else(|| format!("{file}: no architecture view of {of:?}"))?,
            ),
            None => None,
        };
        let view = architecture
            .as_ref()
            .map_or(whole, af_gsn::architecture::Architecture::as_view);
        let lay = |engine: &mut Engine| match &architecture {
            Some(architecture) => engine.layout_architecture(architecture),
            None => engine.layout(&view),
        };

        // Cold: a new engine, nothing measured yet. Warm: the same engine
        // again, as when the view is laid out a second time.
        let mut cold = Vec::with_capacity(RUNS);
        let mut warm = Vec::with_capacity(RUNS);
        let mut diagram = None;
        for _ in 0..RUNS {
            let mut engine = Engine::new(fonts()?, Style::default());
            engine.set_shared_leaves(shared);
            let start = Instant::now();
            let first = lay(&mut engine);
            cold.push(start.elapsed().as_secs_f64() * 1000.0);
            let start = Instant::now();
            let _ = lay(&mut engine);
            warm.push(start.elapsed().as_secs_f64() * 1000.0);
            diagram = Some(first);
        }
        let Some(diagram) = diagram else {
            return Err("no layout".to_owned());
        };
        let median = |times: &mut Vec<f64>| {
            times.sort_by(f64::total_cmp);
            times[times.len() / 2]
        };
        let (cold, warm) = (median(&mut cold), median(&mut warm));
        let report = af_layout::check(&diagram);
        if !report.is_valid() {
            invalid += 1;
        }
        let stem = file.trim_end_matches(".sacm.xmi");
        let name = match &architecture {
            Some(architecture) => match &architecture.of {
                Some(of) => format!("{stem}-architecture-{of}"),
                None => format!("{stem}-architecture"),
            },
            None => stem.to_owned(),
        };
        let name = name.as_str();
        let engine = Engine::new(fonts()?, Style::default());
        let words = Words {
            title: name,
            description: shows,
            language,
            texts: None,
        };
        // A fixture the export refuses is reported with the rest, not the end of the run.
        let kilobytes = match picture(&engine, &view, &diagram, &report, &words) {
            Ok(written) => {
                std::fs::write(format!("{out}/{name}.svg"), &written)
                    .map_err(|e| format!("{out}: {e}"))?;
                written.len() as f64 / 1024.0
            }
            Err(refusal) => {
                unlike.push(format!("{name}: not exported, {refusal}"));
                0.0
            }
        };
        // What the subsets cannot draw as the layout measured it.
        let used = engine.text_use(&diagram);
        for face in FaceName::ALL {
            let face_use = used.face(face);
            if face_use.complex {
                unlike.push(format!("{name}: {face:?} shaped beyond what a subset says"));
            }
            if !face_use.missing.is_empty() && faces.is_some() {
                unlike.push(format!(
                    "{name}: {face:?} has no glyph for {:?}",
                    face_use.missing
                ));
            }
        }

        let through: Vec<String> = report
            .edge_node_intersections
            .iter()
            .map(|i| {
                format!(
                    "{{\"relationship\":{:?},\"node\":{:?}}}",
                    i.relationship, i.node
                )
            })
            .collect();
        let _ = writeln!(
            json,
            "  {{\"fixture\":{file:?},\"language\":{language:?},\"nodes\":{},\"edges\":{},\"nodeOverlaps\":{},\"edgeNodeIntersections\":[{}],\"textEscapes\":{},\"ballOverlaps\":{},\"ballLabelCrossings\":{},\"acpLabelOverlaps\":{},\"acpSquareOverlaps\":{},\"edgeCrossings\":{},\"unplacedEdges\":{},\"edgeLength\":{:.0},\"width\":{:.0},\"height\":{:.0},\"layoutColdMs\":{cold:.2},\"layoutWarmMs\":{warm:.2}}}{}\n",
            report.nodes,
            report.edges,
            report.node_overlaps.len(),
            through.join(","),
            report.text_escapes.len(),
            report.ball_overlaps.len(),
            report.ball_label_crossings.len(),
            report.acp_label_overlaps.len(),
            report.acp_square_overlaps.len(),
            report.edge_crossings,
            report.unplaced_edges,
            report.edge_length,
            report.width,
            report.height,
            if i + 1 < all.len() { "," } else { "" }
        );
        let _ = writeln!(
            table,
            "| [{name}]({name}.svg) | {shows} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {:.0} × {:.0} | {cold:.1} | {warm:.1} | {kilobytes:.0} |",
            report.nodes,
            report.edges,
            report.node_overlaps.len(),
            report.edge_node_intersections.len(),
            report.text_escapes.len(),
            report.ball_overlaps.len(),
            report.ball_label_crossings.len(),
            report.acp_label_overlaps.len(),
            report.acp_square_overlaps.len(),
            report.edge_crossings,
            report.unplaced_edges,
            report.width,
            report.height
        );
        println!(
            "{name}: {} nodes, {} edges, {} through nodes, {} crossings, {cold:.1} ms",
            report.nodes,
            report.edges,
            report.edge_node_intersections.len(),
            report.edge_crossings
        );
    }
    json.push_str("]\n");
    std::fs::write(format!("{out}/gallery.json"), json).map_err(|e| format!("{out}: {e}"))?;
    std::fs::write(format!("{out}/gallery.md"), table).map_err(|e| format!("{out}: {e}"))?;
    if invalid > 0 {
        return Err(format!(
            "{invalid} fixture(s) have invalid geometry: see {out}/gallery.md"
        ));
    }
    if !unlike.is_empty() {
        return Err(unlike.join("\n"));
    }
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
