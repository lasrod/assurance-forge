//! The security assurance case (SR14, SD21 of `docs/roadmap/security-1-0.md`)
//! at `docs/assurance/security-1-0.sacm`: it is what its generator
//! (`examples/common/security_case.rs`) makes; it opens with no problem,
//! SCCG's pre-checks among the checks; and
//! every Solution's location is the address of an artifact that is in the
//! repository, at a fixed commit.

#[path = "../examples/common/cited.rs"]
mod cited;
#[path = "../examples/common/security_case.rs"]
mod security_case;

use std::path::{Path, PathBuf};

use af_api::Core;
use af_api::contract::{OpenResult, ProblemSource, WriteResult};
use af_layout::Style;

use cited::{anchor, file_at, links, part};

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
fn the_security_case_opens_with_no_problem() {
    // Undeveloped claims and challenges are no problem in the list: they
    // are what GSN v3 has them for. SCCG's pre-checks, and the glossary's,
    // are among the checks: every abbreviation and code has its term.
    for case in [committed(), pinned()] {
        let problems = listed(&mut opened(&case));
        assert!(problems.is_empty(), "{problems:#?}");
    }
}

#[test]
fn each_part_of_the_security_case_is_a_module_the_top_one_cites() {
    let core = opened(&committed());
    let modules: Vec<_> = core
        .packages()
        .into_iter()
        .filter(|package| package.opens)
        .collect();
    assert_eq!(modules.len(), 1 + security_case::modules().len());
    assert_eq!(security_case::modules().len(), 8);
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
    // As it is now: evidence renamed or taken away is found by the change
    // that does it, whatever commit the case cites.
    let wrong: Vec<String> = security_case::locations()
        .into_iter()
        .filter_map(|location| {
            let read = |path: &str| {
                std::fs::read_to_string(root().join(path))
                    .map_err(|error| format!("{path}: {error}"))
            };
            part(location, read)
                .err()
                .map(|why| format!("{location}: {why}"))
        })
        .collect();
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn each_solution_gives_the_address_of_its_evidence_at_a_commit() {
    let baseline = security_case::baseline().unwrap_or_else(|error| panic!("{error}"));
    let links = links().unwrap_or_else(|error| panic!("{error}"));
    let core = opened(&committed());
    let rows = core.evidence().expect("open").rows;
    assert_eq!(rows.len(), security_case::counts().solutions);
    let mut given: Vec<String> = Vec::new();
    for row in &rows {
        let [location] = row.locations.as_slice() else {
            panic!("{:?}: {} locations", row.identifier, row.locations.len());
        };
        given.push(location.text.clone());
        // By its result, where that is on a page of results.
        let results = format!(
            "https://github.com/lasrod/assurance-forge/blob/{}/docs/assurance/results/",
            links.results.commit
        );
        if location.text.starts_with(&results) {
            continue;
        }
        // Cited at the release its artifact says, when it says one.
        let commit = row
            .artifacts
            .first()
            .and_then(|artifact| artifact.version.as_ref())
            .unwrap_or(&links.commit);
        assert!(
            location.text.starts_with(&format!(
                "https://github.com/lasrod/assurance-forge/blob/{commit}/"
            )),
            "{:?}: {}",
            row.identifier,
            location.text
        );
    }
    // Every address looked up is one the case gives, and no other.
    let mut looked_up: Vec<String> = links
        .commits
        .iter()
        .flat_map(|(commit, parts)| parts.keys().map(move |location| (commit, location)))
        .chain(links.results.at.keys().map(|it| (&links.commit, it)))
        .map(|(commit, location)| links.address(commit, location).expect("looked up"))
        .collect();
    given.sort();
    given.dedup();
    looked_up.sort();
    assert_eq!(given, looked_up);
    // What the baseline names is of its release: the release's page of
    // results, or a file as the release has it.
    let page = format!("docs/assurance/results/{}.md#", baseline.release);
    for evidence in &baseline.evidence {
        let location = &evidence.location;
        let of_release = match links.results.at.get(location) {
            Some(at) => at.starts_with(&page),
            None => links
                .commits
                .get(&baseline.commit)
                .is_some_and(|parts| parts.contains_key(location)),
        };
        assert!(
            of_release,
            "{location} is not cited at {}",
            baseline.release
        );
    }
}

/// Where the commits cited are in the clone, as CI fetches them (it sets
/// `AF_CITED_COMMITS`), each address is what the commit holds. A shallow
/// clone without them says nothing here.
#[test]
fn each_address_is_where_its_commit_has_it() {
    let links = links().unwrap_or_else(|error| panic!("{error}"));
    let mut wrong = Vec::new();
    // A result is cited as its page and the heading there.
    let results = links
        .results
        .at
        .values()
        .map(|at| {
            let (_, heading) = at.split_once('#').expect("a heading");
            (at.clone(), heading.to_owned())
        })
        .collect();
    let of_results = (&links.results.commit, &results);
    for (commit, parts) in links.commits.iter().chain([of_results]) {
        if let Err(error) = file_at(&root(), commit, "Cargo.toml") {
            assert!(
                std::env::var_os("AF_CITED_COMMITS").is_none(),
                "{commit}: {error}"
            );
            eprintln!("{commit} is not in this clone: its addresses are not checked");
            continue;
        }
        for (location, given) in parts {
            let found = part(location, |path| file_at(&root(), commit, path));
            if found.as_ref() != Ok(given) {
                wrong.push(format!("{location} at {commit}: {given}, found {found:?}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// The pages of results the case opens, at the commit it names, are the ones
/// here, whose signatures CI verifies: else a reader is shown a page nobody
/// verified, or not the correction made since.
#[test]
fn the_pages_the_case_opens_are_those_whose_signatures_are_verified() {
    let links = links().unwrap_or_else(|error| panic!("{error}"));
    let commit = &links.results.commit;
    if let Err(error) = file_at(&root(), commit, "Cargo.toml") {
        assert!(
            std::env::var_os("AF_CITED_COMMITS").is_none(),
            "{commit}: {error}"
        );
        eprintln!("{commit} is not in this clone: its pages are not compared");
        return;
    }
    let pages: std::collections::BTreeSet<&str> = links
        .results
        .at
        .values()
        .filter_map(|at| at.split_once(".md#").map(|(page, _)| page))
        .collect();
    assert!(!pages.is_empty(), "the case opens no page of results");
    let mut wrong = Vec::new();
    for page in pages {
        for kind in ["md", "json", "sigstore.json"] {
            let path = format!("{page}.{kind}");
            let here = std::fs::read_to_string(root().join(&path))
                .map(|text| text.replace("\r\n", "\n"))
                .map_err(|error| error.to_string());
            if here.is_err() || here.ok() != file_at(&root(), commit, &path).ok() {
                wrong.push(path);
            }
        }
    }
    assert!(
        wrong.is_empty(),
        "not as the case opens them at {commit}: {wrong:?}. Commit and push them, then \
         `cargo run -p af-api --example security_case -- --link <that commit> --results <that commit>`, and again without either"
    );
}

/// A Solution says the result it opens in the result's own words. A CI job
/// checks more than one thing: a Solution citing it for another of them would
/// otherwise be given this result.
#[test]
fn a_solution_says_the_result_it_opens() {
    let links = links().unwrap_or_else(|error| panic!("{error}"));
    let core = opened(&committed());
    let mut wrong = Vec::new();
    for row in core.evidence().expect("open").rows {
        let address = &row.locations[0].text;
        let heading = links.results.at.values().find_map(|at| {
            let (_, heading) = at.split_once('#')?;
            address.ends_with(at.as_str()).then_some(heading)
        });
        let statement = row.statement.unwrap_or_default();
        let said = statement.strip_prefix("Test result: ").map(anchor);
        if said.as_deref() != heading {
            wrong.push(format!("{:?}: {statement} opens {address}", row.identifier));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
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
    let links = links().unwrap_or_else(|error| panic!("{error}"));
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
        let named = baseline.evidence.iter().find(|evidence| {
            links.address(&baseline.commit, &evidence.location).as_ref()
                == Ok(&row.locations[0].text)
        });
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

#[test]
fn the_top_module_names_every_undeveloped_goal_as_open() {
    // Its context on what is not yet established left five out until
    // 29 December 2026 (#1870). The numbers are read from the generator, and
    // held to be the case's own: as many as it marks, in a text it holds.
    let path = root().join("crates/af-api/examples/common/security_case.rs");
    let source = std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("{}: {error}", path.display()));
    let quoted = |text: &str| {
        text.trim_start()
            .strip_prefix('"')?
            .split('"')
            .next()
            .map(str::to_owned)
    };
    let mut undeveloped: Vec<String> = source
        .split("Undeveloped(")
        .skip(1)
        .filter_map(quoted)
        .collect();
    let (_, after) = source
        .split_once("\"Not yet established:")
        .expect("the context");
    let context = after.split('"').next().unwrap_or_default();
    let mut named: Vec<String> = context
        .split('(')
        .skip(1)
        .filter_map(|part| part.split(')').next())
        .filter(|id| id.starts_with("G1."))
        .map(str::to_owned)
        .collect();
    undeveloped.sort();
    named.sort();
    let case = committed();
    assert_eq!(
        undeveloped.len(),
        case.matches("assertionDeclaration=\"needsSupport\"")
            .count(),
        "read from the generator, and marked in the case"
    );
    let held = format!("\"Not yet established:{context}\"");
    assert_eq!(case.matches(&held).count(), 1, "the context in the case");
    assert_eq!(named, undeveloped, "named as open, and undeveloped");
}
