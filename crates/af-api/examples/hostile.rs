//! How long a case file just under the read limits, of a shape made to be
//! slow, holds the core (#1681; FL2 of `docs/security/threat-model.md`).
//!
//! ```text
//! cargo run --release -p af-api --example hostile -- <shape> <size> [<file to write>]
//! ```
//!
//! It makes one case, opens it and makes each read the page makes on opening,
//! printing each time as it is known: a run stopped from outside shows which
//! read it was in.

use std::fmt::Write as _;
use std::process::ExitCode;
use std::time::Instant;

use af_api::Core;
use af_layout::{Fonts, Style};

const SHAPES: [(&str, &str); 7] = [
    ("wide", "one goal, one line to n goals"),
    ("lines", "one goal, n lines, each to a goal of its own"),
    ("chain", "n goals, each under the one before"),
    ("dense", "n goals, each under every one before it"),
    ("cycle", "n goals, each under every other"),
    ("texts", "100 goals, n bytes of words in each"),
    ("word", "one goal, one word of n bytes"),
];

const FACES: [&str; 5] = [
    "IBMPlexSans-Regular.ttf",
    "IBMPlexSans-SemiBold.ttf",
    "AFTestSansJP-Regular.ttf",
    "AFTestSansJP-SemiBold.ttf",
    "IBMPlexMono-Regular.ttf",
];

fn goal(xml: &mut String, at: usize, text: &str) {
    let _ = write!(
        xml,
        "<argumentElement xmi:type=\"sacm:Claim\" xmi:id=\"c{at}\"><name lang=\"en\" content=\"G{at}\"/><description xmi:id=\"d{at}\"><content><value lang=\"en\" content=\"{text}\"/></content></description></argumentElement>"
    );
}

fn line(xml: &mut String, at: usize, sources: impl Iterator<Item = usize>, target: usize) {
    let sources: Vec<String> = sources.map(|source| format!("c{source}")).collect();
    let _ = write!(
        xml,
        "<argumentElement xmi:type=\"sacm:AssertedInference\" xmi:id=\"i{at}\" source=\"{}\" target=\"c{target}\"><name content=\"I{at}\"/></argumentElement>",
        sources.join(" ")
    );
}

fn case(shape: &str, n: usize) -> Option<String> {
    let mut xml = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?><sacm:AssuranceCasePackage xmlns:sacm=\"http://www.omg.org/spec/SACM/20220301\" xmlns:xmi=\"http://www.omg.org/spec/XMI/20131001\" xmi:id=\"case\"><name content=\"Case\"/><argumentPackage xmi:id=\"pkg\"><name content=\"Argument\"/>",
    );
    let short = "The part is acceptably safe.";
    let (goals, text) = match shape {
        "texts" => (100, "brake ".repeat(n / 6)),
        "word" => (1, "b".repeat(n)),
        _ => (n, short.to_owned()),
    };
    for at in 0..goals {
        goal(&mut xml, at, &text);
    }
    match shape {
        "wide" | "texts" => line(&mut xml, 0, 1..goals, 0),
        "lines" => (1..n).for_each(|at| line(&mut xml, at, at..at + 1, 0)),
        "chain" => (1..n).for_each(|at| line(&mut xml, at, at..at + 1, at - 1)),
        "dense" => (0..n - 1).for_each(|at| line(&mut xml, at, at + 1..n, at)),
        "cycle" => (0..n).for_each(|at| line(&mut xml, at, (0..n).filter(|each| *each != at), at)),
        "word" => {}
        _ => return None,
    }
    xml.push_str("</argumentPackage></sacm:AssuranceCasePackage>");
    Some(xml)
}

fn timed<T>(name: &str, call: impl FnOnce() -> T) -> T {
    let start = Instant::now();
    let answer = call();
    print!(" {name}={}ms", start.elapsed().as_millis());
    let _ = std::io::Write::flush(&mut std::io::stdout());
    answer
}

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let made = args.next().zip(args.next().and_then(|n| n.parse().ok()));
    let Some((shape, xml)) =
        made.and_then(|(shape, n)| case(&shape, n).map(|xml| (format!("{shape} {n}"), xml)))
    else {
        eprintln!("hostile <shape> <size> [<file>]");
        for (name, what) in SHAPES {
            eprintln!("  {name}: {what}");
        }
        return ExitCode::FAILURE;
    };
    if let Some(file) = args.next() {
        std::fs::write(file, &xml).expect("the case is written");
        return ExitCode::SUCCESS;
    }
    let face = |name: &str| std::fs::read(format!("testdata/fonts/{name}")).expect("a face");
    let fonts = Fonts::new(
        face(FACES[0]),
        face(FACES[1]),
        face(FACES[2]),
        face(FACES[3]),
        face(FACES[4]),
    )
    .expect("the faces");
    let mut core = Core::new(fonts, Style::default(), "en");
    print!("{shape} {}KB:", xml.len() / 1024);
    timed("open", || drop(core.open(xml.as_bytes())));
    if !core.is_open() {
        println!(" refused");
        return ExitCode::SUCCESS;
    }
    timed("diagram", || core.diagram_ref().is_some());
    timed("json", || {
        serde_json::to_string(&core.diagram_ref())
            .map(|json| json.len())
            .ok()
    });
    timed("outline", || core.outline().is_some());
    timed("problems", || core.problems().is_some());
    timed("evidence", || core.evidence().is_some());
    timed("glossary", || core.glossary().is_some());
    timed("term_uses", || core.term_uses().is_some());
    timed("review", || core.review().is_some());
    println!();
    ExitCode::SUCCESS
}
