//! The security assurance case (SR14, SD21 of `docs/roadmap/security-1-0.md`)
//! at `docs/assurance/security-1-0.sacm`: it is what its generator
//! (`examples/common/security_case.rs`) makes; it opens with no problem but
//! those it reports on purpose, SCCG's pre-checks among the checks; and
//! every Solution's location names an artifact that is in the repository.

#[path = "../examples/common/security_case.rs"]
mod security_case;

use std::path::{Path, PathBuf};

use af_api::Core;
use af_api::contract::{OpenResult, ProblemSource, WriteResult};
use af_layout::Style;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn committed() -> String {
    let path = root().join(security_case::PATH);
    std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

fn opened(xmi: &str) -> Core {
    let mut core = Core::without_fonts(Style::default(), "en");
    match core.open(xmi.as_bytes()) {
        OpenResult::Opened { .. } => core,
        OpenResult::Refused(refusal) => panic!("the security case is refused: {refusal:?}"),
    }
}

#[test]
fn the_security_case_is_what_its_generator_makes() {
    let made = security_case::make(None).unwrap_or_else(|error| panic!("{error}"));
    assert!(
        committed() == made,
        "{} is not what its generator makes: run `cargo run -p af-api --example security_case`",
        security_case::PATH
    );
    // Opened by the strict read and written again, it is the same file.
    let mut core = opened(&made);
    match core.write() {
        WriteResult::Written { xmi, .. } => assert!(xmi == made, "written again, it changed"),
        WriteResult::Refused { code } => panic!("not written again: {code}"),
    }
}

/// SCCG's pre-check that a piece of evidence names a source that changes
/// (EV.8), with nothing that fixes its state. Until the release checkpoint
/// pins every Solution to the release commit (G1.8.4, SR15), the evidence
/// is not fixed, and EV.8 says so wherever its words find a source that
/// changes: the case reports it on purpose. Pinned, it is gone.
const STATE_FIXED: &str = "check-evidence-state-fixed";

/// Each problem as its source, its code and the node it is about.
fn listed(core: &mut Core) -> Vec<(ProblemSource, String, String)> {
    core.problems()
        .expect("open")
        .problems
        .into_iter()
        .map(|problem| {
            let node = problem
                .elements
                .first()
                .and_then(|element| element.identifier.clone())
                .unwrap_or_default();
            (problem.source, problem.code, node)
        })
        .collect()
}

#[test]
fn the_security_case_opens_with_no_problem_but_those_it_reports_on_purpose() {
    // Undeveloped claims and challenges are no problem in the list: they
    // are what GSN v3 has them for. SCCG's pre-checks are among the
    // checks: only EV.8, until the case is pinned.
    let mut core = opened(&committed());
    let others: Vec<_> = listed(&mut core)
        .into_iter()
        .filter(|(source, code, _)| !(*source == ProblemSource::Guidelines && code == STATE_FIXED))
        .collect();
    assert!(others.is_empty(), "{others:#?}");
    // Pinned as at the release, every pre-check finds nothing.
    let problems = listed(&mut opened(&pinned()));
    assert!(problems.is_empty(), "{problems:#?}");
}

/// The case pinned to the baseline's release, as the release checkpoint pins
/// it to one.
fn pinned() -> String {
    let baseline = security_case::baseline().unwrap_or_else(|error| panic!("{error}"));
    let pin = security_case::Pin {
        commit: &baseline.commit,
        date: &baseline.date,
    };
    security_case::make(Some(pin)).unwrap_or_else(|error| panic!("{error}"))
}

#[test]
fn a_pin_to_a_release_the_baseline_is_not_of_is_refused() {
    // The evidence it names is looked at again, by a person, first (#1503).
    let made = security_case::make(Some(security_case::Pin {
        commit: "0123456789abcdef0123456789abcdef01234567",
        date: "2027-02-09",
    }));
    assert!(made.is_err_and(|error| error.contains("baseline.json")));
}

#[test]
fn every_evidence_location_in_the_security_case_names_what_is_in_the_repository() {
    let core = opened(&committed());
    let evidence = core.evidence().expect("open");
    let counts = security_case::counts();
    assert_eq!(evidence.rows.len(), counts.solutions);
    let mut wrong = Vec::new();
    for row in &evidence.rows {
        let identifier = &row.identifier;
        let [location] = row.locations.as_slice() else {
            wrong.push(format!("{identifier}: {} locations", row.locations.len()));
            continue;
        };
        if let Err(why) = names_what_is_there(&location.text) {
            wrong.push(format!("{identifier}: {}: {why}", location.text));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// Whether `location`, `path#name`, names what is in the repository: the
/// file, from the repository's root, and the name in it: a test's function
/// in a Rust file, a function in a Python script, a job's id in a
/// workflow, a table in a TOML file, a heading's anchor in a Markdown
/// page, or in a script of the interface, a test's title or a rule's name
/// as its anchor, or a function's name.
fn names_what_is_there(location: &str) -> Result<(), String> {
    let Some((path, name)) = location.split_once('#') else {
        return Err("names no part of the file (SCCG EV.4)".to_owned());
    };
    if path.is_empty() || path.starts_with('/') || path.contains('\\') || path.contains("..") {
        return Err("not a path from the repository's root".to_owned());
    }
    let file = root().join(path);
    let text = std::fs::read_to_string(&file).map_err(|error| format!("{path}: {error}"))?;
    let found = match Path::new(path)
        .extension()
        .and_then(|extension| extension.to_str())
    {
        Some("rs") => is_test(&text, name),
        Some("py") => text.contains(&format!("def {name}(")),
        Some("yml" | "yaml") => job_ids(&text).any(|id| id == name),
        Some("toml") => text.lines().any(|line| line.trim() == format!("[{name}]")),
        Some("md") => headings(&text).any(|heading| anchor(heading) == name),
        Some("ts" | "js" | "mjs") => {
            text.contains(&format!("function {name}("))
                || literals(&text)
                    .any(|(line, literal)| anchor(literal) == name && in_force(path, line))
        }
        _ => return Err("a name in a file of this kind cannot be checked".to_owned()),
    };
    if found {
        Ok(())
    } else {
        Err(format!("no {name} in {path}"))
    }
}

/// Whether the line of a script holding a name keeps what it names in
/// force: in a browser test, a test's title given to `test(`, not skipped
/// or marked to fix; in a lint configuration, a rule not turned off.
fn in_force(path: &str, line: &str) -> bool {
    let off = ["'off'", "\"off\"", ": 0", ".skip(", ".fixme(", ".fail("];
    let test = !path.contains(".spec.") || line.trim_start().starts_with("test(");
    test && !off.iter().any(|marker| line.contains(marker))
}

/// Whether `text`, Rust, has a function `name` marked as a test, and not
/// ignored: the attributes just above it hold `#[test]` and no `#[ignore]`.
fn is_test(text: &str, name: &str) -> bool {
    let lines: Vec<&str> = text.lines().collect();
    let signature = format!("fn {name}(");
    lines.iter().enumerate().any(|(at, line)| {
        let attributes = || {
            lines[..at]
                .iter()
                .rev()
                .map(|line| line.trim())
                .take_while(|line| line.starts_with("#[") || line.starts_with("///"))
        };
        line.trim_start().starts_with(&signature)
            && attributes().any(|line| line == "#[test]")
            && !attributes().any(|line| line.starts_with("#[ignore"))
    })
}

/// The string literals of a script, each on one line, with its line: what
/// is between a quote and the next of the same kind not escaped.
fn literals(text: &str) -> impl Iterator<Item = (&str, &str)> {
    text.lines().flat_map(|line| {
        let mut found = Vec::new();
        let mut open: Option<(char, usize)> = None;
        let mut escaped = false;
        for (at, c) in line.char_indices() {
            match open {
                Some((quote, from)) => {
                    if escaped {
                        escaped = false;
                    } else if c == '\\' {
                        escaped = true;
                    } else if c == quote {
                        found.push((line, &line[from..at]));
                        open = None;
                    }
                }
                None if matches!(c, '\'' | '"' | '`') => open = Some((c, at + c.len_utf8())),
                None => {}
            }
        }
        found
    })
}

/// The ids of the jobs of a GitHub workflow: the keys indented two spaces
/// under `jobs:`.
fn job_ids(text: &str) -> impl Iterator<Item = &str> {
    text.lines()
        .skip_while(|line| line.trim_end() != "jobs:")
        .skip(1)
        .take_while(|line| line.is_empty() || line.starts_with(' ') || line.starts_with('#'))
        .filter_map(|line| {
            let key = line.strip_prefix("  ")?.strip_suffix(':')?;
            (!key.starts_with([' ', '#'])).then_some(key)
        })
}

/// The headings of a Markdown page, outside its fenced code.
fn headings(text: &str) -> impl Iterator<Item = &str> {
    let mut fenced = false;
    text.lines().filter_map(move |line| {
        let start = line.trim_start();
        if start.starts_with("```") || start.starts_with("~~~") {
            fenced = !fenced;
            return None;
        }
        if fenced {
            return None;
        }
        let heading = line.trim_start_matches('#');
        (heading.len() < line.len() && heading.starts_with(' ')).then(|| heading.trim())
    })
}

/// The anchor MkDocs gives a heading of ASCII text (Python-Markdown's
/// `slugify`): word characters, spaces and hyphens kept, lower case, each
/// run of spaces and hyphens one hyphen. GitHub gives a heading of words
/// and spaces the same (SECURITY.md). Python-Markdown folds other letters
/// to ASCII, which this does not, so a name with any other is refused; and
/// MkDocs numbers a repeated heading's anchor, so only its first is
/// matched. A heading with a link or an attribute list is not cited.
fn anchor(heading: &str) -> String {
    if !heading.is_ascii() {
        return String::new();
    }
    let kept: String = heading
        .chars()
        .filter(|c| c.is_alphanumeric() || *c == '_' || *c == '-' || c.is_whitespace())
        .collect::<String>()
        .trim()
        .to_lowercase();
    let mut anchor = String::new();
    for c in kept.chars() {
        if c == '-' || c.is_whitespace() {
            if !anchor.ends_with('-') {
                anchor.push('-');
            }
        } else {
            anchor.push(c);
        }
    }
    anchor
}

#[test]
fn the_anchor_is_mkdocs() {
    assert_eq!(anchor("#712's ten threats"), "712s-ten-threats");
    assert_eq!(
        anchor("NIST SSDF (SP 800-218), by practice"),
        "nist-ssdf-sp-800-218-by-practice"
    );
    assert_eq!(anchor("After 1.0"), "after-10");
}

#[test]
fn pinned_each_solution_cites_the_release() {
    let baseline = security_case::baseline().unwrap_or_else(|error| panic!("{error}"));
    let core = opened(&pinned());
    let evidence = core.evidence().expect("open");
    assert_eq!(evidence.rows.len(), security_case::counts().solutions);
    let mut followed = 0;
    for row in &evidence.rows {
        let [artifact] = row.artifacts.as_slice() else {
            panic!("{:?}: {} artifacts", row.identifier, row.artifacts.len());
        };
        assert_eq!(artifact.version.as_ref(), Some(&baseline.commit));
        assert_eq!(artifact.date.as_ref(), Some(&baseline.date));
        // What it covers is said of the evidence the baseline names alone.
        let named = baseline
            .evidence
            .iter()
            .find(|evidence| evidence.location == row.locations[0].text);
        followed += usize::from(named.is_some());
        assert_eq!(
            artifact.covers.len(),
            named.map_or(0, |evidence| evidence.covers.len()),
            "{}",
            row.identifier
        );
    }
    assert_eq!(followed, baseline.evidence.len());
}

#[test]
fn the_asvs_challenge_states_the_assessments_counts() {
    // The counts the ASVS page's own table totals, which the case's challenge
    // repeats: a change to a row's verdict changes both (#920).
    let path = root().join("docs/security/asvs-5-l2.md");
    let page = std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("{}: {error}", path.display()));
    let all = page
        .lines()
        .find(|line| line.starts_with("| **All** |"))
        .expect("the page's count has an All row");
    let cells: Vec<&str> = all
        .split('|')
        .map(|cell| cell.trim().trim_matches('*'))
        .filter(|cell| !cell.is_empty())
        .collect();
    // All, rows, met, partly, not yet, accepted, not applicable.
    let (partly, not_yet, accepted) = (cells[3], cells[4], cells[5]);
    let said = format!(
        "{not_yet} requirements are not yet met and {partly} partly, {accepted} are accepted in writing"
    );
    assert!(
        committed().contains(&said),
        "the security case's ASVS challenge should say \"{said}\", as docs/security/asvs-5-l2.md counts"
    );
}
