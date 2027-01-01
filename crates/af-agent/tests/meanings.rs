//! What each code means to an agent (MF15; found trying af-mcp with Claude
//! Code): every code an agent can meet has a meaning, and the meaning
//! is added beside the code without touching anything else.

use std::collections::{BTreeMap, BTreeSet};

use af_agent::{Refusal, explain, explain_with, meaning, refusal_meaning};
use serde_json::{Value, json};

/// The families of codes an agent meets: af-mcp's own, the review's and its
/// report's, the problems, and the evidence commands' refusals, which
/// `propose` names. Other edits, glossary edits and recovery are the
/// interface's alone.
const FAMILIES: [&str; 8] = [
    "MCP", "REVIEW", "REPORT", "GSN", "REG", "GLOS", "VIEW", "EVID",
];

/// Every `AF-<family>-<number>` written in the crates' sources, with the
/// crates it is written in. The table of meanings itself is not read, so a
/// code is found only where it is sent.
fn codes_in_the_sources() -> BTreeMap<String, BTreeSet<String>> {
    let crates = std::path::PathBuf::from(format!("{}/..", env!("CARGO_MANIFEST_DIR")));
    let table = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/meanings.rs");
    let mut found: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut folders = vec![crates.clone()];
    while let Some(folder) = folders.pop() {
        let Ok(entries) = std::fs::read_dir(&folder) else {
            continue;
        };
        for entry in entries.filter_map(Result::ok) {
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().into_owned();
            if path.is_dir() {
                // xtask's capability ids (docs/capabilities.toml) share the
                // `AF-<family>-<number>` form but are never sent to anyone.
                if name != "target" && name != "tests" && name != "xtask" {
                    folders.push(path);
                }
            } else if name.ends_with(".rs") && path != table {
                let owner = path
                    .strip_prefix(&crates)
                    .ok()
                    .and_then(|inside| inside.components().next())
                    .map(|first| first.as_os_str().to_string_lossy().into_owned())
                    .unwrap_or_default();
                let text = std::fs::read_to_string(&path).unwrap_or_default();
                for (at, _) in text.match_indices("\"AF-") {
                    let code: String = text[at + 1..]
                        .chars()
                        .take_while(|c| c.is_ascii_alphanumeric() || *c == '-')
                        .collect();
                    let mut parts = code.split('-');
                    let (Some("AF"), Some(family), Some(number)) =
                        (parts.next(), parts.next(), parts.next())
                    else {
                        continue;
                    };
                    if FAMILIES.contains(&family)
                        && number.len() == 3
                        && number.chars().all(|c| c.is_ascii_digit())
                        && parts.next().is_none()
                    {
                        found.entry(code).or_default().insert(owner.clone());
                    }
                }
            }
        }
    }
    found
}

#[test]
fn every_code_an_agent_can_meet_has_a_meaning() {
    let codes = codes_in_the_sources();
    // The scan finds each family in the crate that sends it.
    for (known, sender) in [
        ("AF-MCP-016", "af-agent"),
        ("AF-REVIEW-025", "af-review"),
        ("AF-REPORT-002", "af-review"),
        ("AF-GSN-004", "af-gsn"),
        ("AF-REG-002", "af-registers"),
        ("AF-GLOS-001", "af-terms"),
        ("AF-EVID-007", "af-registers"),
        ("AF-EVID-009", "af-registers"),
    ] {
        assert!(
            codes
                .get(known)
                .is_some_and(|crates| crates.contains(sender)),
            "{known} not found in {sender}: {codes:?}"
        );
    }
    let without: Vec<&String> = codes
        .keys()
        .filter(|code| meaning(code).is_none())
        .collect();
    assert!(without.is_empty(), "no meaning: {without:?}");
    assert!(meaning("AF-SAVE-005").is_some(), "af-mcp's save");
    // The EDIT family is the interface's, but propose names the refusals
    // of the uninstantiated mark (W54) an agent's command can meet.
    // So do those of a ball and its label (W47, W54 to W56), and of a
    // module added, renamed or removed (W57 to W59), and of an away element
    // (W60 to W63), and of pattern notation added in a case (W65); and
    // those of an add, a move and a connection, which an away element is
    // refused by too (W61).
    for code in [
        "AF-EDIT-001",
        "AF-EDIT-002",
        "AF-EDIT-003",
        "AF-EDIT-004",
        "AF-EDIT-005",
        "AF-EDIT-006",
        "AF-EDIT-011",
        "AF-EDIT-015",
        "AF-EDIT-016",
        "AF-EDIT-017",
        "AF-EDIT-018",
        "AF-EDIT-019",
        "AF-EDIT-020",
        // A move or a connection into the confidence argument of a line
        // under the node (#954).
        "AF-EDIT-122",
        // An ACP added, linked or removed refused, as propose's addAcp,
        // linkAcp and removeAcp meet it (W33 to W36, #949).
        "AF-EDIT-027",
        "AF-EDIT-029",
        "AF-EDIT-030",
        "AF-EDIT-031",
        "AF-EDIT-033",
        "AF-EDIT-034",
        "AF-EDIT-035",
        // A removal refused for a challenged line it would change (#929).
        "AF-EDIT-120",
        // A line's declaration not cleared: it is cited (W89, #940).
        "AF-EDIT-121",
        "AF-EDIT-050",
        "AF-EDIT-051",
        "AF-EDIT-052",
        "AF-EDIT-053",
        "AF-EDIT-054",
        "AF-EDIT-055",
        "AF-EDIT-056",
        "AF-EDIT-057",
        "AF-EDIT-058",
        "AF-EDIT-059",
        "AF-EDIT-060",
        "AF-EDIT-061",
        "AF-EDIT-062",
        "AF-EDIT-063",
        "AF-EDIT-064",
        "AF-EDIT-065",
        "AF-EDIT-066",
        "AF-EDIT-067",
        "AF-EDIT-068",
        "AF-EDIT-069",
        "AF-EDIT-070",
        "AF-EDIT-071",
        "AF-EDIT-072",
        "AF-EDIT-073",
        "AF-EDIT-077",
        "AF-EDIT-078",
        // A removal refused for XMI metadata naming what it deletes (#799).
        "AF-EDIT-089",
        // A pattern's description set in a case (W77, W78).
        "AF-EDIT-090",
        // A parameter declared in a case, not a token, or taken (W79).
        "AF-EDIT-091",
        "AF-EDIT-092",
        "AF-EDIT-093",
        // A use of a pattern refused, and an edit inside the copy a use
        // made (W80, W81; pattern templates plan, T4).
        "AF-EDIT-094",
        "AF-EDIT-095",
        "AF-EDIT-096",
        "AF-EDIT-097",
        "AF-EDIT-098",
        "AF-EDIT-100",
        "AF-EDIT-101",
        "AF-EDIT-102",
        "AF-EDIT-103",
        "AF-EDIT-104",
        "AF-EDIT-105",
        // A pattern package removed while an instance names it, or what
        // is no pattern package (W82; T5).
        "AF-EDIT-106",
        "AF-EDIT-107",
        // One holding what is not read (W82).
        "AF-EDIT-108",
        // A choice added, labelled or removed (W83 to W85; G5).
        "AF-EDIT-110",
        "AF-EDIT-111",
        "AF-EDIT-112",
        "AF-EDIT-114",
        // A choice answered with a count its label does not allow (W81; T9).
        "AF-EDIT-115",
        // What would write a defeated element's declaration (DF8; the
        // challenges plan's G5).
        "AF-EDIT-116",
        // Mark Defeated and Clear Defeat refused (W87, W88; G6).
        "AF-EDIT-117",
        "AF-EDIT-118",
        "AF-EDIT-119",
        // A text written in a language that is neither of the case's two
        // (LG7, #837).
        "AF-EDIT-127",
        // Pattern notation drawn in a case instantiated (W90; T10).
        "AF-EDIT-123",
        "AF-EDIT-124",
        "AF-EDIT-125",
        // The case's texts with no language tagged with what is no
        // language tag (W92, #1195).
        "AF-EDIT-128",
        "AF-EDIT-129",
        // The case's own name refused (W93, #1235).
        "AF-EDIT-130",
        "AF-EDIT-131",
        // A glossary added or renamed (W110, W111, #1602).
        "AF-TERM-007",
        "AF-TERM-013",
        "AF-TERM-014",
        // A statement's text moved to another language, or removed (#1307).
        "AF-EDIT-134",
        "AF-EDIT-135",
        // A node's further descriptions (#1364).
        "AF-EDIT-136",
        "AF-EDIT-137",
        "AF-EDIT-138",
        // A package's description refused (W102, #1358).
        "AF-EDIT-139",
        // A node moved into another module refused (W105, #1359).
        "AF-EDIT-140",
        "AF-EDIT-141",
        "AF-EDIT-142",
        "AF-EDIT-143",
        // A node made public in a module not around it refused (W107, #1361).
        "AF-EDIT-144",
        // A line of a pattern a use cannot build (W81, #1770).
        "AF-EDIT-145",
        // A GSN Metamodel file refused for a line that cannot be turned
        // round, which open_case's AF-MCP-003 names (#1027).
        "AF-OPEN-006",
        // A file, and a use of a pattern, of too many lines refused (FL2).
        "AF-OPEN-008",
        "AF-OPEN-009",
        "AF-EDIT-146",
    ] {
        assert!(meaning(code).is_some(), "{code}");
    }
    // Each is said once, as a sentence.
    for (index, (code, said)) in af_agent::meanings::MEANINGS.iter().enumerate() {
        assert!(
            af_agent::meanings::MEANINGS[index + 1..]
                .iter()
                .all(|(other, _)| other != code),
            "{code} twice"
        );
        assert!(said.ends_with('.'), "{code}");
    }
}

#[test]
fn every_code_libsacm_reads_or_reports_has_a_meaning() {
    // libSACM publishes its codes and templates to be checked so
    // (LIB-DIAG-006). A code of a read's refusal or of a diagnostic reaches
    // an agent: in AF-MCP-003, or as a problem. The edit commands' codes
    // and the writer's do not: af-mcp edits and writes no case.
    let catalog: Value =
        serde_json::from_str(sacm::diagnostic::CATALOG_JSON).unwrap_or(Value::Null);
    let met: BTreeSet<&str> = catalog["templates"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|template| {
            template["carrier"]
                .as_str()
                .is_some_and(|carrier| carrier == "Diagnostic" || carrier.starts_with("ReadError"))
        })
        .filter_map(|template| template["code"].as_str())
        .collect();
    assert!(met.len() > 25, "{met:?}");
    let without: Vec<&&str> = met.iter().filter(|code| meaning(code).is_none()).collect();
    assert!(without.is_empty(), "no meaning: {without:?}");
}

#[test]
fn every_precheck_sccg_publishes_has_a_meaning() {
    let catalogue = af_sccg::built_in().unwrap_or_else(|error| panic!("{error:?}"));
    assert!(!catalogue.prechecks.is_empty());
    let without: Vec<&String> = catalogue
        .prechecks
        .iter()
        .map(|precheck| &precheck.id)
        .filter(|id| meaning(id).is_none())
        .collect();
    assert!(without.is_empty(), "no meaning: {without:?}");
}

#[test]
fn a_meaning_is_added_beside_each_code_and_nothing_else_changes() {
    let mut answer = json!({
        "rows": [
            { "code": "AF-GSN-004", "elements": ["G1", "C1"] },
            { "code": "NOT-A-CODE-1", "elements": [] },
            { "code": "AF-GSN-010", "meaning": "kept" }
        ],
        "packet": { "data_packages": [ { "reason": { "code": "AF-REVIEW-020", "arguments": [] } } ] },
        "statement": "AF-GSN-004",
        "text": { "words": "code" }
    });
    explain(&mut answer);
    assert_eq!(
        answer["rows"][0]["meaning"],
        meaning("AF-GSN-004").unwrap_or_default()
    );
    assert!(answer["rows"][1].get("meaning").is_none());
    assert_eq!(answer["rows"][2]["meaning"], "kept");
    assert_eq!(
        answer["packet"]["data_packages"][0]["reason"]["meaning"],
        meaning("AF-REVIEW-020").unwrap_or_default()
    );
    // A case's text that reads like a code is left as it is.
    assert_eq!(answer["statement"], "AF-GSN-004");
    assert_eq!(answer["text"], json!({ "words": "code" }));
}

#[test]
fn a_libsacm_problem_says_its_templates_words_too() {
    let mut answer = json!({
        "rows": [
            { "code": "SACM-MULT-001", "template": "SACM-MULT-001/too-many" },
            { "code": "SACM-MULT-001", "template": "SACM-MULT-001/unknown" },
            { "code": "AF-GSN-004", "template": null }
        ]
    });
    let pattern = |id: &str| {
        (id == "SACM-MULT-001/too-many").then(|| "{class} {id:?} has {count}".to_owned())
    };
    explain_with(&mut answer, &pattern);
    let general = meaning("SACM-MULT-001").unwrap_or_default();
    assert_eq!(
        answer["rows"][0]["meaning"],
        format!("{general} In libSACM's words: {{class}} {{id:?}} has {{count}}")
    );
    assert_eq!(answer["rows"][1]["meaning"], general);
    assert_eq!(
        answer["rows"][2]["meaning"],
        meaning("AF-GSN-004").unwrap_or_default()
    );
}

#[test]
fn a_refusal_means_its_code_and_the_code_it_carries() {
    let opened = Refusal::new(
        "AF-MCP-003",
        vec![
            "brake.review.json".to_owned(),
            "AF-REPORT-002".to_owned(),
            "3".to_owned(),
        ],
    );
    let said = refusal_meaning(&opened).unwrap_or_default();
    assert!(
        said.starts_with(meaning("AF-MCP-003").unwrap_or_default()),
        "{said}"
    );
    assert!(said.contains("AF-REPORT-002: "), "{said}");
    assert!(refusal_meaning(&Refusal::new("NOT-A-CODE-1", Vec::new())).is_none());
}

/// #1849: a packet given as anything but text is told what it takes; another
/// argument is not told of the packet.
#[test]
fn issue_1849_a_packet_of_the_wrong_type_is_told_what_it_takes() {
    let given = serde_json::json!({
        "packet": { "digest": "d", "node": "G1" },
        "assessments": [],
    });
    let refused = af_agent::call("assess", Some(&given))
        .err()
        .unwrap_or_else(|| panic!("taken"));
    assert_eq!(refused.arguments, ["packet"]);
    let said = refusal_meaning(&refused).unwrap_or_default();
    assert!(said.contains("the text of packet_ref"), "{said}");
    assert!(said.contains("copied whole and unchanged"), "{said}");
    // One copied whole can be of before the review was opened again: the
    // way on is said whatever was given.
    assert!(said.contains("ask review_packet again"), "{said}");
    // Nor of a field that is none of the reference's, made up by the agent.
    for other in ["pass", "packet.foo"] {
        let other = Refusal::new("AF-MCP-011", vec![other.to_owned()]);
        let said = refusal_meaning(&other).unwrap_or_default();
        assert_eq!(Some(said.as_str()), meaning("AF-MCP-011"));
    }
}
