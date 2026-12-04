//! Times the layout of case files and prints a digest of what it drew: the
//! focused timing of routing (H6 in `docs/roadmap/responsiveness.md`), and
//! the proof that a change to the layout's speed left its answer alone.
//!
//! ```text
//! cargo run --release -p af-layout --example routing -- <file>... [--fonts <dir>] [--runs <n>] [--dump <dir>]
//! ```
//!
//! For each file it lays out the view once on a new engine (cold: every
//! text measured) and `--runs` times more on the same engine (warm: the
//! texts cached, as the diagram after an edit is laid out; 3 by default),
//! and prints both times, the median of the warm ones, and a digest of the
//! diagram: FNV-1a over its `Debug` text, which writes every coordinate as
//! the shortest decimal that reads back as the same `f32`, so two digests are
//! equal only when every point is the same to the bit. `--dump` writes that
//! text to `<dir>/<file name>.txt`, to diff where two digests differ. A file
//! whose name has `-ja` or `japanese` in it is laid out in Japanese, the rest
//! in English. `--fonts` names a folder with DATUM's measured faces, as the
//! gallery takes it; without it the test faces in `testdata/fonts` are used.

use std::process::ExitCode;
use std::time::Instant;

use af_layout::{Engine, Fonts, Style};
use sacm::xmi::{self, Mode, ReadOptions};

/// DATUM's measured faces, as `common/svg.rs` names them for the gallery.
const FACE_FILES: [&str; 5] = [
    "IBMPlexSans-Regular.ttf",
    "IBMPlexSans-SemiBold.ttf",
    "IBMPlexSansJP-Regular.ttf",
    "IBMPlexSansJP-SemiBold.ttf",
    "IBMPlexMono-Regular.ttf",
];

fn read(path: &str) -> Result<Vec<u8>, String> {
    std::fs::read(path).map_err(|error| format!("{path}: {error}"))
}

/// FNV-1a, 64 bits.
fn digest(text: &str) -> u64 {
    text.bytes().fold(0xcbf2_9ce4_8422_2325, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3)
    })
}

fn run() -> Result<(), String> {
    let mut args = std::env::args().skip(1);
    let mut files = Vec::new();
    let mut faces = None;
    let mut dump = None;
    let mut runs = 3usize;
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--fonts" => faces = Some(args.next().ok_or("--fonts needs a folder")?),
            "--dump" => dump = Some(args.next().ok_or("--dump needs a folder")?),
            "--runs" => {
                runs = args
                    .next()
                    .and_then(|n| n.parse().ok())
                    .filter(|&n| n > 0)
                    .ok_or("--runs needs a number above 0")?;
            }
            _ => files.push(arg),
        }
    }
    if files.is_empty() {
        return Err(
            "usage: routing <file>... [--fonts <dir>] [--runs <n>] [--dump <dir>]".to_owned(),
        );
    }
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
    if let Some(dir) = &dump {
        std::fs::create_dir_all(dir).map_err(|e| format!("{dir}: {e}"))?;
    }
    for file in &files {
        let name = file.rsplit(['/', '\\']).next().unwrap_or(file);
        let language = if name.contains("-ja") || name.contains("japanese") {
            "ja"
        } else {
            "en"
        };
        let document = xmi::read(
            &read(file)?,
            &ReadOptions::default().with_mode(Mode::Strict),
        )
        .map_err(|error| format!("{file}: refused: {}", error.code().as_str()))?;
        let view = af_gsn::view::view(document.document(), language);
        let fonts = Fonts::new(
            bytes[0].clone(),
            bytes[1].clone(),
            bytes[2].clone(),
            bytes[3].clone(),
            bytes[4].clone(),
        )
        .map_err(|error| format!("{error:?}"))?;
        let mut engine = Engine::new(fonts, Style::default());
        let start = Instant::now();
        let diagram = engine.layout(&view);
        let cold = start.elapsed().as_secs_f64() * 1000.0;
        let text = format!("{diagram:?}");
        let mut warm = Vec::with_capacity(runs);
        for _ in 0..runs {
            let start = Instant::now();
            let again = engine.layout(&view);
            warm.push(start.elapsed().as_secs_f64() * 1000.0);
            if format!("{again:?}") != text {
                return Err(format!("{file}: laid out again, drawn otherwise"));
            }
        }
        // The median as the bench takes it: the mean of the two middle runs
        // for an even count (`--runs 0` is refused above).
        warm.sort_by(f64::total_cmp);
        let n = warm.len();
        let median = if n % 2 == 1 {
            warm[n / 2]
        } else {
            (warm[n / 2 - 1] + warm[n / 2]) / 2.0
        };
        if let Some(dir) = &dump {
            std::fs::write(format!("{dir}/{name}.txt"), &text)
                .map_err(|e| format!("{dir}: {e}"))?;
        }
        println!(
            "{name}: {} nodes, {} edges, cold {cold:.1} ms, warm {median:.1} ms (median of {runs}), digest {:016x}",
            diagram.nodes.len(),
            diagram.edges.len(),
            digest(&text)
        );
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
