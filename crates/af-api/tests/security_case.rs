//! The security assurance case (SR14, SD21 of `docs/roadmap/security-1-0.md`)
//! at `docs/assurance/security-1-0.sacm`, which is edited and reviewed in
//! Assurance Forge: it opens with no problem, SCCG's pre-checks among the
//! checks, and is written again unchanged; and every Solution's location is
//! the address of an artifact that is in the repository, at a fixed commit.

#[path = "../examples/common/cited.rs"]
mod cited;

use std::path::{Path, PathBuf};

use af_api::Core;
use af_api::contract::{OpenResult, ProblemSource, ReviewOpened, ReviewWrite, WriteResult};
use af_layout::Style;

use sha2::{Digest, Sha256};

use cited::{anchor, baseline, file_at, given, links, moved, part};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn committed() -> String {
    let path = root().join(cited::CASE);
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
fn the_security_case_is_written_again_as_it_is() {
    // Read strictly and written: what the application saves, and nothing a
    // hand or a script put in that it would write otherwise.
    let case = committed();
    match opened(&case).write() {
        WriteResult::Written { xmi, .. } => assert!(xmi == case, "written again, it changed"),
        WriteResult::Refused { code } => panic!("not written again: {code}"),
    }
}

/// Its review, whose agent's words no build before #1929 kept the element
/// of, opens as it is committed, and is written again with nothing of it
/// changed but what RR4 says.
#[test]
fn the_review_of_the_security_case_is_written_again_as_it_is() {
    let path = root().join(cited::CASE.replace(".sacm", ".review.json"));
    let report = std::fs::read(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
    let case = committed();
    let mut core = opened(&case);
    match core.open_review(&report, 1.0) {
        ReviewOpened::Opened { .. } => {}
        refused => panic!("the review is refused: {refused:?}"),
    }
    let ReviewWrite::Written { json, .. } = core.write_review("security-1-0.sacm", 1.0) else {
        panic!("not written again");
    };
    let written: serde_json::Value = serde_json::from_str(&json).expect("JSON");
    let mut expected: serde_json::Value = serde_json::from_slice(&report).expect("JSON");
    // The guidelines it is written with are those built in (RR4); each
    // finding, mark and assessment keeps the version it was made against.
    let built_in = af_sccg::built_in().expect("built in");
    expected["sccgVersion"] = built_in.sccg_version.clone().into();
    // When it was saved, not what.
    expected["savedAt"] = written["savedAt"].clone();
    // The case it was saved with: `evidence_links` moves the addresses of the
    // evidence after that, so the case committed is another file.
    // Its digest is of its bytes (RR4), worked out here and not taken from
    // what is tested.
    let digest: String = Sha256::digest(case.as_bytes())
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    expected["case"]["digest"] = format!("sha256:{digest}").into();
    // RR4: the case a proposal was made against is kept only while it is the
    // case open.
    let open = expected["case"]["digest"].clone();
    for proposal in expected["proposals"].as_array_mut().expect("proposals") {
        if proposal["against"] != open {
            proposal["against"] = serde_json::Value::Null;
        }
    }
    assert!(written == expected, "written again, it changed");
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
    let problems = listed(&mut opened(&committed()));
    assert!(problems.is_empty(), "{problems:#?}");
}

#[test]
fn each_part_of_the_security_case_is_a_module_the_top_one_cites() {
    let core = opened(&committed());
    let modules: Vec<_> = core
        .packages()
        .into_iter()
        .filter(|package| package.opens)
        .collect();
    assert_eq!(modules.len(), 1 + 8);

    // The first module cites the eight parts' goals, and each has its own.
    let case = committed();
    let nodes = nodes(&case);
    let part = |cited: &str| {
        let node = nodes.iter().find(|node| node.id == cited)?;
        Some((node.identifier, node.module))
    };
    let top = nodes[0].module;
    let cited: std::collections::BTreeMap<_, _> = (nodes.iter())
        .filter(|node| node.module == top)
        .filter_map(|node| part(node.cites?))
        .filter(|(identifier, _)| identifier.starts_with('G'))
        .collect();
    let parts: Vec<String> = (1..=8).map(|part| format!("G1.{part}")).collect();
    assert_eq!(cited.keys().copied().collect::<Vec<_>>(), parts);
    let own: std::collections::BTreeSet<_> = cited.values().collect();
    assert_eq!(own.len(), 8, "two parts in one module: {cited:?}");
}

/// A node of the case's file, as its tests read it: its SACM id, its GSN
/// identifier (empty where it has none), the package it is in, the element it
/// cites, and whether it is marked undeveloped.
struct Node<'a> {
    id: &'a str,
    identifier: &'a str,
    module: &'a str,
    cites: Option<&'a str>,
    undeveloped: bool,
}

/// Each goal of `case` with a challenge marked undeveloped, one nobody has
/// answered or accepted, and that challenge.
fn open_challenges(case: &str) -> Vec<(&str, &str)> {
    fn attribute<'a>(line: &'a str, name: &str) -> &'a str {
        (line.split_once(&format!(" {name}=\"")))
            .map_or("", |(_, rest)| rest.split('"').next().unwrap_or_default())
    }
    let nodes = nodes(case);
    let node = |id: &str| nodes.iter().find(|node| node.id == id);
    (case.lines())
        .filter(|line| line.contains("AssertedInference") && line.contains(" isCounter=\"true\""))
        .flat_map(|line| {
            attribute(line, "source")
                .split(' ')
                .map(move |by| (line, by))
        })
        .filter_map(|(line, by)| {
            // One that is not found, or stands for a node of another module,
            // would be a challenge this does not see.
            let whole = |id: &str| {
                let found = node(id).unwrap_or_else(|| panic!("{line}: no node {id}"));
                assert_eq!(found.cites, None, "{line}: {id} is an away element");
                found
            };
            let (challenge, goal) = (whole(by), attribute(line, "target"));
            if !challenge.undeveloped {
                return None;
            }
            // A challenge of a line has no goal of its own to name.
            if goal.starts_with("asserted_") {
                return None;
            }
            Some((whole(goal).identifier, challenge.identifier))
        })
        .collect()
}

/// The nodes of `case`, in the file's order. The application writes one
/// element a line, which `the_security_case_is_written_again_as_it_is` holds.
fn nodes(case: &str) -> Vec<Node<'_>> {
    fn attribute<'a>(line: &'a str, name: &str) -> Option<&'a str> {
        line.split_once(&format!(" {name}=\""))?.1.split('"').next()
    }
    let mut nodes: Vec<Node> = Vec::new();
    let (mut module, mut content) = ("", "");
    for line in case.lines() {
        if let Some(id) = attribute(line, "xmi:id") {
            if id.starts_with("argument_package") {
                module = id;
            } else if line.contains("<argumentElement") {
                nodes.push(Node {
                    id,
                    identifier: "",
                    module,
                    cites: attribute(line, "citedElement"),
                    undeveloped: line.contains("assertionDeclaration=\"needsSupport\""),
                });
            }
        }
        match attribute(line, "content") {
            Some("assuranceForge.gsn.identifier") => {
                if let Some(node) = nodes.last_mut() {
                    node.identifier = content;
                }
            }
            Some(text) => content = text,
            None => {}
        }
    }
    nodes
}

#[test]
fn every_evidence_location_in_the_security_case_names_what_is_in_the_repository() {
    // As it is now: evidence renamed or taken away is found by the change
    // that does it, whatever commit the case cites.
    let wrong: Vec<String> = links()
        .unwrap_or_else(|error| panic!("{error}"))
        .addresses()
        .unwrap_or_else(|error| panic!("{error}"))
        .into_values()
        .filter_map(|location| {
            let read = |path: &str| {
                std::fs::read_to_string(root().join(path))
                    .map_err(|error| format!("{path}: {error}"))
            };
            part(&location, read)
                .err()
                .map(|why| format!("{location}: {why}"))
        })
        .collect();
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn each_solution_gives_the_address_of_its_evidence_at_a_commit() {
    let baseline = baseline().unwrap_or_else(|error| panic!("{error}"));
    let links = links().unwrap_or_else(|error| panic!("{error}"));
    let core = opened(&committed());
    let rows = core.evidence().expect("open").rows;
    assert!(!rows.is_empty(), "the case has no evidence");
    let mut cited: Vec<String> = Vec::new();
    for row in &rows {
        let [location] = row.locations.as_slice() else {
            panic!("{:?}: {} locations", row.identifier, row.locations.len());
        };
        cited.push(location.text.clone());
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
    cited.sort();
    cited.dedup();
    let looked_up: Vec<String> = links
        .addresses()
        .unwrap_or_else(|error| panic!("{error}"))
        .into_keys()
        .collect();
    assert_eq!(cited, looked_up);
    // What the baseline names is of its release: the release's page of
    // results, or a file as the release has it.
    let page = format!("docs/assurance/results/{}.md#", baseline.release);
    let record = format!("docs/assurance/results/{}.json", baseline.release);
    let record =
        std::fs::read(root().join(&record)).unwrap_or_else(|error| panic!("{record}: {error}"));
    let record: serde_json::Value = serde_json::from_slice(&record).expect("JSON");
    assert_eq!(
        record["commit"], *baseline.commit,
        "the results of {} are of another commit",
        baseline.release
    );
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
         `cargo run -p af-api --example evidence_links -- <that commit>`"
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

/// What keeps `rows`, as each Solution's artifact version and date and its
/// address, from being tied to `release`, whole: that of the evidence the
/// baseline follows always, and of the rest once any of it is tied (SR15). What is not a test
/// result is opened at the release's own commit; its page of results is made
/// after it.
fn not_tied(rows: &[Tied], baseline: &cited::Baseline) -> Vec<String> {
    let release = Some(baseline.commit.as_str());
    let all = rows
        .iter()
        .any(|row| (row.version.is_some() || row.date.is_some()) && !row.followed);
    let page = format!("docs/assurance/results/{}.md#", baseline.release);
    // The commit and the path an address opens, not text elsewhere in it.
    let right = |address: &str| {
        address
            .strip_prefix("https://github.com/lasrod/assurance-forge/blob/")
            .and_then(|rest| rest.split_once('/'))
            .is_some_and(|(commit, path)| {
                if path.starts_with("docs/assurance/results/") {
                    path.starts_with(&page)
                } else {
                    commit == baseline.commit
                }
            })
    };
    rows.iter()
        .filter(|row| all || row.followed)
        .filter(|row| {
            row.version.as_deref() != release
                || row.date.as_ref() != Some(&baseline.date)
                || !right(&row.address)
        })
        .map(|row| row.identifier.clone())
        .collect()
}

#[derive(Clone)]
struct Tied {
    identifier: String,
    version: Option<String>,
    date: Option<String>,
    address: String,
    /// It is evidence the baseline follows, tied to it before the rest is.
    followed: bool,
}

#[test]
fn a_case_tied_to_a_release_is_tied_to_it_whole() {
    let baseline = baseline().unwrap_or_else(|error| panic!("{error}"));
    let addresses = links()
        .and_then(|links| links.addresses())
        .unwrap_or_else(|error| panic!("{error}"));
    let rows: Vec<Tied> = (opened(&committed()).evidence().expect("open").rows.iter())
        .map(|row| {
            assert!(row.artifacts.len() < 2, "{}: two artifacts", row.identifier);
            let artifact = row.artifacts.first();
            Tied {
                identifier: row.identifier.clone(),
                version: artifact.and_then(|artifact| artifact.version.clone()),
                date: artifact.and_then(|artifact| artifact.date.clone()),
                followed: (addresses.get(&row.locations[0].text)).is_some_and(|location| {
                    (baseline.evidence.iter()).any(|evidence| evidence.location == *location)
                }),
                address: row.locations[0].text.clone(),
            }
        })
        .collect();
    assert_eq!(not_tied(&rows, &baseline), Vec::<String>::new());

    let followed = rows.iter().filter(|row| row.followed).count();
    assert_eq!(followed, baseline.evidence.len());

    // It sees one left out, one of another day, a result of main, and a page
    // of another commit.
    let page = format!(
        "https://github.com/lasrod/assurance-forge/blob/0000000/docs/assurance/results/{}.md#a",
        baseline.release
    );
    let whole: Vec<Tied> = (rows.iter())
        .map(|row| Tied {
            version: Some(baseline.commit.clone()),
            date: Some(baseline.date.clone()),
            address: page.clone(),
            ..row.clone()
        })
        .collect();
    assert_eq!(not_tied(&whole, &baseline), Vec::<String>::new());
    let changes: [fn(&mut Tied); 5] = [
        |row| row.version = None,
        |row| row.date = Some("2000-01-01".to_owned()),
        |row| {
            row.address = "https://github.com/lasrod/assurance-forge/blob/0000000/docs/assurance/results/main.md#a".to_owned()
        },
        |row| {
            row.address =
                "https://github.com/lasrod/assurance-forge/blob/0000000/SECURITY.md#a".to_owned()
        },
        // The right commit, but not where the address goes.
        |row| {
            let commit = row.version.clone().unwrap_or_default();
            row.address = format!(
                "https://github.com/lasrod/assurance-forge/blob/0000000/SECURITY.md#/blob/{commit}/"
            );
        },
    ];
    for change in changes {
        let mut rows = whole.clone();
        change(&mut rows[0]);
        let wrong = not_tied(&rows, &baseline);
        assert_eq!(wrong, [rows[0].identifier.clone()]);
    }
    // And in the case as it is, tied for what the baseline follows alone.
    let at = (rows.iter().position(|row| row.followed)).expect("one followed");
    for change in changes {
        let mut rows = rows.clone();
        change(&mut rows[at]);
        assert_eq!(not_tied(&rows, &baseline), [rows[at].identifier.clone()]);
    }
}

#[test]
fn moving_the_evidence_changes_its_addresses_alone() {
    let case = committed();
    let addresses = links()
        .unwrap_or_else(|error| panic!("{error}"))
        .addresses()
        .unwrap_or_else(|error| panic!("{error}"));
    let (first, _) = addresses.first_key_value().expect("an address");
    let elsewhere = "https://example.org/moved";
    let after = moved(&case, |address| (address == first).then_some(elsewhere));
    assert_eq!(given(&after).count() + 1, given(&case).count());
    assert_eq!(after.replace(elsewhere, first), case);
    assert_eq!(moved(&case, |_| None), case);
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

/// The cells of each row of `page`'s tables whose first is a code of `of`.
fn rows(page: &str, of: impl Fn(&str) -> bool) -> Vec<Vec<&str>> {
    page.lines()
        .filter_map(|line| line.trim_start().strip_prefix('|').map(str::trim_start))
        .map(|line| line.split('|').map(str::trim).collect::<Vec<_>>())
        .filter(|cells| of(cells[0]))
        .collect()
}

/// Every code of two letters and a number is a threat's, but a gap's (GP) and
/// a trust boundary's own (TM): a new boundary's threats are seen.
fn threat(code: &str) -> bool {
    let number = code.trim_start_matches(|c: char| c.is_ascii_uppercase());
    let boundary = &code[..code.len() - number.len()];
    boundary.len() == 2 && !["GP", "TM"].contains(&boundary) && number.parse::<u32>().is_ok()
}

/// Whether `note` names what a threat was accepted by: a day, a decision that
/// `decisions` records, or another threat of `traced` accepted by itself.
/// Whether it was is a person's to check.
fn names_acceptance(note: &str, traced: &[Vec<&str>], decisions: &str) -> bool {
    let words: Vec<&str> = note
        .split(|c: char| !c.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .collect();
    let day = words.windows(3).any(|of| {
        const MONTHS: [&str; 12] = [
            "January",
            "February",
            "March",
            "April",
            "May",
            "June",
            "July",
            "August",
            "September",
            "October",
            "November",
            "December",
        ];
        of[0]
            .parse::<u32>()
            .is_ok_and(|day| (1..=31).contains(&day))
            && MONTHS.contains(&of[1])
            && of[2].len() == 4
            && of[2].parse::<u32>().is_ok()
    });
    let decided = words.iter().any(|word| {
        word.starts_with("SD")
            && decisions.lines().any(|line| {
                let line = line.trim_start_matches(['#', '|', '-', '*', ' ']);
                line.strip_prefix(word)
                    .is_some_and(|rest| !rest.starts_with(|c: char| c.is_alphanumeric()))
            })
    });
    // One step only, so that two rows cannot vouch for each other.
    let other = note.strip_prefix("As ").is_some_and(|other| {
        traced.iter().any(|row| {
            row[0] == other
                && row.get(5) == Some(&"accepted")
                && row
                    .get(6)
                    .is_some_and(|note| names_acceptance(note, &[], decisions))
        })
    });
    day || decided || other
}

/// What is wrong with `trace`, `docs/security/threat-trace.md`, as rows: a
/// threat of `model` missing, twice or not there, and a goal, a challenge or
/// an objective that is not one, or argued by goals all undeveloped (#1915). Whether the goals are enough is a
/// person's to judge.
fn wrong_in_trace(trace: &str, model: &str, case: &str, decisions: &str) -> Vec<String> {
    let mut wrong = Vec::new();
    let known: Vec<&str> = rows(model, threat).iter().map(|row| row[0]).collect();
    let traced = rows(trace, threat);
    let objectives: Vec<&str> = rows(trace, |code| {
        code.starts_with("O.") || code.starts_with("OE.")
    })
    .iter()
    .map(|row| row[0])
    .collect();
    for id in &known {
        match traced.iter().filter(|row| row[0] == *id).count() {
            1 => {}
            count => wrong.push(format!("{id}: {count} rows")),
        }
    }
    let undeveloped: std::collections::BTreeMap<&str, bool> = (nodes(case).iter())
        .map(|node| (node.identifier, node.undeveloped))
        .collect();
    let open = open_challenges(case);
    let mut used = Vec::new();
    for row in &traced {
        let id = row[0];
        if !known.contains(&id) {
            wrong.push(format!("{id}: not in the threat model"));
        }
        let [_, _, _, of, by, state, note, ..] = row.as_slice() else {
            wrong.push(format!("{id}: too few cells"));
            continue;
        };
        for objective in of.split(", ") {
            used.push(objective);
            if !objectives.contains(&objective) {
                wrong.push(format!("{id}: no objective {objective}"));
            }
        }
        let by: Vec<&str> = by.split(", ").filter(|_| *by != "—").collect();
        for node in &by {
            // A goal's or a challenge's identifier, and no other text.
            let there = node.starts_with(['G', 'C'])
                && undeveloped.contains_key(node)
                && (node.starts_with("Ch") || !node.starts_with('C'));
            if !there {
                wrong.push(format!("{id}: no {node} in the case"));
            }
        }
        // Nor argued by one with a challenge nobody has answered.
        if *state == "argued" {
            for (goal, challenge) in &open {
                if by.contains(goal) {
                    wrong.push(format!(
                        "{id}: argued by {goal}, which {challenge} challenges"
                    ));
                }
            }
        }
        // Argued by goals that are all developed, and no challenge alone.
        let mut goals = by.iter().filter(|node| node.starts_with('G')).peekable();
        let developed =
            goals.peek().is_some() && goals.all(|goal| undeveloped.get(goal) == Some(&false));
        let holds = match *state {
            "argued" => developed,
            "accepted" => !by.is_empty() && names_acceptance(note, &traced, decisions),
            state => state == "gap",
        };
        if !holds {
            wrong.push(format!("{id}: the state {state}"));
        }
    }
    for objective in &objectives {
        // One about the user's own checking or account is used as any other.
        if !used.contains(objective) {
            wrong.push(format!("{objective}: no threat"));
        }
    }
    wrong
}

#[test]
fn each_threat_is_traced_once_to_what_is_in_the_case() {
    let page = |path: &str| {
        std::fs::read_to_string(root().join(path))
            .unwrap_or_else(|error| panic!("{path}: {error}"))
            .replace("\r\n", "\n")
    };
    let trace = page("docs/security/threat-trace.md");
    let model = page("docs/security/threat-model.md");
    let case = committed();
    let decisions = page("docs/roadmap/security-1-0.md");
    let wrong = |trace: &str| wrong_in_trace(trace, &model, &case, &decisions);
    assert_eq!(wrong(&trace), Vec::<String>::new());

    let traced = rows(&trace, threat);
    let threats = traced.len();
    let said = format!("each of the {threats} threats");
    assert!(case.contains(&said), "should say \"{said}\"");

    // The states the page and G1.9's context count are those of its rows.
    let count = |state: &str| traced.iter().filter(|row| row[5] == state).count();
    let (argued, accepted, gaps) = (count("argued"), count("accepted"), count("gap"));
    for (of, said) in [
        (
            trace.replace('\n', " "),
            format!(
                "Of the {threats} threats, {argued} are argued by the case, {accepted} are accepted in writing and {gaps} have a gap."
            ),
        ),
        (case.clone(), format!(" finds a gap for {gaps}.")),
    ] {
        assert!(of.contains(&said), "should say \"{said}\"");
    }

    // It sees what it is for: a row taken out, one there twice, and a goal,
    // a challenge and an objective that are not there.
    let row = trace
        .lines()
        .find(|line| line.starts_with("| MC1 |"))
        .expect("MC1's row");
    let line = format!("{row}\n");
    assert_eq!(wrong(&trace.replace(&line, "")), ["MC1: 0 rows"]);
    assert_eq!(
        wrong(&trace.replace(&line, &line.repeat(2))),
        ["MC1: 2 rows"]
    );
    for (is, not, says) in [
        ("G1.3.1 ", "G1.3.99 ", "MC1: no G1.3.99 in the case"),
        ("G1.3.1 ", "Ch99 ", "MC1: no Ch99 in the case"),
        ("O.FOLDER ", "O.NONE ", "MC1: no objective O.NONE"),
        ("| MC1 |", "| MC99 |", "MC1: 0 rows"),
        ("G1.3.1 ", "G1.2.27 ", "MC1: the state argued"),
        ("G1.3.1 ", "G1.3.1, G1.2.27 ", "MC1: the state argued"),
        ("G1.3.1 ", "—, — ", "MC1: no — in the case"),
        (
            "G1.3.1 ",
            "G1.2.3 ",
            "MC1: argued by G1.2.3, which Ch23 challenges",
        ),
    ] {
        let broken = trace.replace(row, &row.replace(is, not));
        assert!(wrong(&broken).contains(&says.to_owned()), "{says}");
    }
    // A second row written without spaces, set in or not, and a gap called accepted.
    let compact = row.replace("| ", "|").replace(" |", "|");
    for second in [compact.clone(), format!(" {compact}")] {
        assert_eq!(
            wrong(&trace.replace(&line, &format!("{line}{second}\n"))),
            ["MC1: 2 rows"]
        );
    }
    let gap = (trace.lines().find(|line| line.starts_with("| RL8 |"))).expect("RL8's row");
    let taken = trace.replace(gap, &gap.replace("| gap |", "| accepted |"));
    assert_eq!(wrong(&taken), ["RL8: the state accepted"]);
    // As a row that is a gap, and by what is no day or no decision.
    let gap = (trace.lines().find(|line| line.starts_with("| LK5 |"))).expect("LK5's row");
    for note in ["As MC4", "As MC999", "Not accepted in 2026", "(SD99999)"] {
        let taken = gap
            .replace("| gap |", "| accepted |")
            .replace("As MC4", note);
        assert_eq!(
            wrong(&trace.replace(gap, &taken)),
            ["LK5: the state accepted"],
            "{note}"
        );
    }
}
