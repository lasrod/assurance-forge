//! What `ui/e2e/rebuild.spec.ts` asks of the core rebuild (step 2 of
//! `docs/roadmap/rebuild-testing.md`), each answered on standard output:
//!
//! - `gestures samples`: the samples rebuilt, each with whether it is a
//!   pattern file and the kinds of the commands that make it, as JSON;
//! - `gestures script <sample>`: the script that makes it
//!   (`af_rebuild::gestures`), as JSON;
//! - `gestures same <expected> <saved>`: what differs by meaning, a line
//!   each; none when they mean the same.
//!
//! It exits with 1 when it cannot answer, never for a difference.

use std::collections::BTreeMap;
use std::path::Path;
use std::process::ExitCode;

use af_rebuild::gestures;
use sacm::model::Document;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let answer = match args.as_slice() {
        ["samples"] => samples(),
        ["script", sample] => read(&in_testdata(sample))
            .and_then(|document| gestures::script(&document))
            .and_then(|script| serde_json::to_string(&script).map_err(|error| error.to_string())),
        ["same", expected, saved] => read(expected).and_then(|expected| {
            read(saved).map(|saved| gestures::differences(&expected, &saved).join("\n"))
        }),
        _ => Err("gestures samples | script <sample> | same <expected> <saved>".to_owned()),
    };
    match answer {
        Ok(answer) => {
            println!("{answer}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

fn in_testdata(sample: &str) -> String {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../testdata/sacm")
        .join(sample)
        .to_string_lossy()
        .into_owned()
}

fn read(path: &str) -> Result<Document, String> {
    std::fs::read(path)
        .map_err(|error| error.to_string())
        .and_then(|bytes| af_rebuild::read(&bytes))
        .map_err(|error| format!("{path}: {error}"))
}

fn samples() -> Result<String, String> {
    let mut takes = BTreeMap::new();
    for sample in af_rebuild::SAMPLES {
        takes.insert(*sample, gestures::takes(&read(&in_testdata(sample))?));
    }
    serde_json::to_string(&takes).map_err(|error| error.to_string())
}
