//! Many nodes reviewed at a time (#1924, MF29): `review_packets` gives the
//! packets of several nodes with what they share said once, and
//! `record_reviews` takes their results. A packet put together again from
//! an answer is `review_packet`'s, whole; what a node's results are held to
//! is what `file_finding` and `assess` hold them to. Asked through
//! `af_api::agents`, the code both shells answer with.

use af_api::Core;
use af_api::agents::{AgentEvent, AgentSide, Call, Reply};
use af_api::contract::{OpenResult, ReviewAsk, ReviewResult, ReviewScope};
use af_layout::Style;
use serde_json::{Map, Value, json};
use std::collections::BTreeMap;

const AT: f64 = 1_764_000_000_000.0;
const PRECHECKS: &str = "testdata/sacm/prechecks.sacm.xmi";
const SECURITY: &str = "docs/assurance/security-1-0.sacm";

struct Side {
    core: Core,
    side: AgentSide,
}

impl Side {
    fn of(case: &str) -> Self {
        let path = format!("{}/../../{case}", env!("CARGO_MANIFEST_DIR"));
        let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"));
        let mut core = Core::without_fonts(Style::default(), "en");
        assert!(
            matches!(core.open(&bytes), OpenResult::Opened { .. }),
            "setup"
        );
        Self {
            core,
            side: AgentSide::default(),
        }
    }

    /// As [`Side::of`], with the client let read and file by the user.
    fn granted(case: &str) -> Self {
        let mut side = Self::of(case);
        for (tool, arguments) in [
            ("review", json!({})),
            ("record_reviews", json!({ "reviews": [{ "packet": "{}" }] })),
        ] {
            let (code, arguments) = side.refused("s1", tool, &arguments);
            assert!(
                ["AF-MCP-004", "AF-MCP-009"].contains(&code.as_str()),
                "{code}"
            );
            side.side
                .answer_ask(&arguments[0], af_agent::grants::Answer::Once, false)
                .unwrap_or_else(|refusal| panic!("{refusal:?}"));
        }
        side
    }

    fn call(&mut self, session: &str, tool: &str, arguments: &Value) -> Reply {
        self.side.reply(
            &mut self.core,
            Some("case.sacm"),
            "app-1",
            Call {
                tool: tool.to_owned(),
                arguments: Some(arguments.clone()),
                client: Some("Claude Code".to_owned()),
                title: None,
                session: Some(session.to_owned()),
                at: AT + 10.0,
            },
        )
    }

    fn answered(&mut self, session: &str, tool: &str, arguments: &Value) -> Value {
        match self.call(session, tool, arguments) {
            Reply::Answer { answer } => answer,
            refused => panic!("{tool}: {refused:?}"),
        }
    }

    fn refused(&mut self, session: &str, tool: &str, arguments: &Value) -> (String, Vec<String>) {
        match self.call(session, tool, arguments) {
            Reply::Refused { code, arguments } => (code, arguments),
            answered => panic!("{tool}: {answered:?}"),
        }
    }

    /// The user asks for a review of `nodes`: the request's id.
    fn ask(&mut self, nodes: &[String]) -> String {
        let asked = self
            .core
            .ask_review(ReviewScope::Element, nodes.to_vec(), None, AT);
        let ReviewResult::Done {
            finding: Some(id), ..
        } = asked
        else {
            panic!("{asked:?}")
        };
        self.side.tell(
            Some(&ReviewAsk {
                id: id.clone(),
                scope: ReviewScope::Element,
                nodes: nodes.to_vec(),
                at: AT,
            }),
            None,
        );
        id
    }

    fn cancel(&mut self, id: &str) {
        assert!(matches!(
            self.core.withdraw_review_request(id, AT + 5.0),
            ReviewResult::Done { .. }
        ));
    }

    fn nodes(&self) -> Vec<String> {
        let outline = self.core.outline().unwrap_or_else(|| panic!("open"));
        let mut nodes: Vec<String> = outline.rows.iter().map(|row| row.id.clone()).collect();
        nodes.sort();
        nodes.dedup();
        nodes
    }

    fn findings(&self) -> usize {
        self.core.review().map_or(0, |review| review.findings.len())
    }
}

fn strings(list: &[&str]) -> Vec<String> {
    list.iter().map(|each| (*each).to_owned()).collect()
}

fn list(value: &Value) -> &[Value] {
    value.as_array().map_or(&[], Vec::as_slice)
}

fn text(value: &Value) -> &str {
    value.as_str().unwrap_or_else(|| panic!("no text: {value}"))
}

fn by_id<'v>(values: &'v Value, name: &str, id: &str) -> &'v Value {
    list(values)
        .iter()
        .find(|each| each[name] == id)
        .unwrap_or_else(|| panic!("{id} not given"))
}

/// `value` with each element and term named in it put back.
fn put_back(value: &Value, shared: &Value) -> Value {
    match value {
        Value::Array(values) => values.iter().map(|each| put_back(each, shared)).collect(),
        Value::Object(object) => {
            let mut whole: Map<String, Value> = object
                .iter()
                .map(|(name, value)| (name.clone(), put_back(value, shared)))
                .collect();
            if let Some(id) = object.get("element").and_then(Value::as_str)
                && let Some(element) = shared["elements"][id].as_object()
            {
                whole.remove("element");
                whole.extend(element.clone());
            }
            if let Some(terms) = whole.get_mut("terms").and_then(Value::as_array_mut) {
                for term in terms {
                    if let Some(named) = term.as_str() {
                        *term = by_id(&shared["terms"], "term", named).clone();
                    }
                }
            }
            Value::Object(whole)
        }
        other => other.clone(),
    }
}

/// `value` without fields that are null: a field left out says the same.
fn without_nulls(value: &Value) -> Value {
    match value {
        Value::Array(values) => values.iter().map(without_nulls).collect(),
        Value::Object(object) => object
            .iter()
            .filter(|(_, value)| !value.is_null())
            .map(|(name, value)| (name.clone(), without_nulls(value)))
            .collect::<Map<_, _>>()
            .into(),
        other => other.clone(),
    }
}

/// The packet of `node` put together from `answer` and the catalogue's
/// texts, as the answer's schema says how: what an agent reads of it.
fn whole(answer: &Value, node: &Value, texts: &Value) -> Value {
    let profile = &texts["profiles"][text(&node["profile"])];
    let shared = &answer["shared"];
    let guidelines: Vec<Value> = list(&profile["guideline_ids"])
        .iter()
        .map(|id| by_id(&texts["guidelines"], "id", text(id)).clone())
        .collect();
    let packages: Vec<Value> = list(&node["data_packages"])
        .iter()
        .map(|given| {
            let given = match given {
                Value::String(id) => &shared["packages"][id],
                given => given,
            };
            let mut package = put_back(given, shared);
            let id = text(&given["id"]).to_owned();
            if let Some(known) = list(&profile["data_packages"])
                .iter()
                .find(|each| each["id"] == *id)
            {
                if package.get("required").is_none() {
                    package["required"] = known["required"].clone();
                }
                if ["empty", "not_implemented"].contains(&text(&package["state"]))
                    && package.get("when_absent").is_none()
                {
                    package["when_absent"] = known["when_absent"].clone();
                }
            }
            package
        })
        .collect();
    let prechecks: Vec<Value> = list(&node["prechecks"])
        .iter()
        .map(|given| {
            let mut check = by_id(
                &texts["prechecks"],
                "precheck_id",
                text(&given["precheck_id"]),
            )
            .clone();
            check["result"] = given["result"].clone();
            check["missing_fields"] = given.get("missing_fields").cloned().unwrap_or(json!([]));
            check
        })
        .collect();
    let mut packet = json!({
        "element": put_back(&node["element"], shared),
        "profile": profile["profile"],
        "passes": profile["passes"],
        "guidelines": guidelines,
        "data_packages": packages,
        "prechecks": prechecks,
    });
    for name in [
        "sccg_version",
        "schema_version",
        "when_unavailable",
        "when_partial",
        "availability_states",
        "review_pass_merge",
        "review_result",
    ] {
        packet[name] = texts[name].clone();
    }
    without_nulls(&json!({
        "of": answer["of"],
        "packet_ref": node["packet_ref"],
        "guideline_fields": texts["guideline_fields"],
        "packet": packet,
    }))
}

/// Adds what `answer` gives of the catalogue to `texts`, as an agent that
/// names the profiles it has in `have` keeps them.
fn keep(texts: &mut Value, answer: &Value) {
    let Some(given) = answer.get("catalogue").and_then(Value::as_object) else {
        return;
    };
    for (name, value) in given {
        match (&mut texts[name], value) {
            (Value::Object(has), Value::Object(more)) => has.extend(more.clone()),
            (Value::Array(has), Value::Array(more)) if name == "guidelines" => {
                for each in more {
                    assert!(!has.contains(each), "a guideline given again: {each}");
                    has.push(each.clone());
                }
            }
            (Value::Array(has), Value::Array(more)) if name == "prechecks" => {
                has.extend(more.clone());
            }
            (has, value) => *has = value.clone(),
        }
    }
}

/// What reading `nodes` in batches gave.
struct Read {
    packets: BTreeMap<String, Value>,
    skipped: Vec<(String, String)>,
    bytes: usize,
    calls: usize,
}

/// Reads `nodes`, batch by batch, each packet put together again.
fn read_all(side: &mut Side, nodes: &[String], keeping: bool) -> Read {
    let mut read = Read {
        packets: BTreeMap::new(),
        skipped: Vec::new(),
        bytes: 0,
        calls: 0,
    };
    let mut texts = json!({});
    let mut left = nodes.to_vec();
    while !left.is_empty() {
        let mut asked = json!({ "nodes": left });
        if keeping {
            let have = texts["profiles"].as_object();
            asked["have"] = json!(have.map(|have| have.keys().collect::<Vec<_>>()));
        }
        let answer = side.answered("s1", "review_packets", &asked);
        let bytes = answer.to_string().len();
        read.bytes += bytes;
        read.calls += 1;
        assert!(
            bytes <= af_agent::PACKET_BYTES_MAX || list(&answer["nodes"]).len() == 1,
            "{bytes} bytes"
        );
        if !keeping {
            texts = json!({});
        }
        keep(&mut texts, &answer);
        for node in list(&answer["nodes"]) {
            let id = text(&node["element"]["element_id"]).to_owned();
            let packet = whole(&answer, node, &texts);
            assert!(read.packets.insert(id, packet).is_none(), "given twice");
        }
        for skipped in list(&answer["skipped"]) {
            for node in list(&skipped["nodes"]) {
                let code = text(&skipped["code"]).to_owned();
                read.skipped.push((text(&node["node"]).to_owned(), code));
            }
        }
        let next = usize::try_from(answer["left"].as_u64().unwrap_or_default()).unwrap_or(0);
        assert!(next < left.len(), "a call gives or skips a node");
        left.drain(..left.len() - next);
        assert_eq!(answer["next"].as_str(), left.first().map(String::as_str));
    }
    read
}

/// Every packet read from `case` in batches is `review_packet`'s, and the
/// nodes it refuses are skipped with its code: the bytes of the batches and
/// of the packets one by one.
fn the_same_packets(case: &str, keeping: bool) -> (usize, usize) {
    let mut side = Side::granted(case);
    let nodes = side.nodes();
    let read = read_all(&mut side, &nodes, keeping);
    let skipped: BTreeMap<_, _> = read.skipped.iter().cloned().collect();
    assert_eq!(read.packets.len() + skipped.len(), nodes.len());
    let mut alone = 0;
    for node in &nodes {
        match side.call("s1", "review_packet", &json!({ "node": node })) {
            Reply::Answer { answer } => {
                alone += answer.to_string().len();
                if answer["packet"]["status"] == "not_performed" {
                    assert_eq!(skipped.get(node).map(String::as_str), Some("AF-MCP-053"));
                    continue;
                }
                let batched = (read.packets.get(node)).unwrap_or_else(|| panic!("{node} skipped"));
                assert_eq!(batched, &without_nulls(&answer), "{node}");
            }
            // Too large alone as well: a batch may still hold it, its texts
            // counted once, and holds it whole.
            Reply::Refused { code, .. } if code == "AF-MCP-052" => {
                let whole = read.packets.contains_key(node);
                assert!(whole || skipped.get(node) == Some(&code), "{node}");
            }
            Reply::Refused { code, .. } => assert_eq!(skipped.get(node), Some(&code), "{node}"),
        }
    }
    println!(
        "{case}: {} nodes in {} calls, {} bytes; one by one {alone} bytes; {skipped:?}",
        read.packets.len(),
        read.calls,
        read.bytes
    );
    (read.bytes, alone)
}

#[test]
fn each_packet_put_together_again_is_review_packets() {
    the_same_packets(PRECHECKS, false);
    the_same_packets("testdata/sacm/acps.sacm.xmi", false);
    the_same_packets("testdata/sacm/evidence.sacm.xmi", false);
    the_same_packets("testdata/sacm/languages.sacm.xmi", true);
    the_same_packets("testdata/sacm/assurance-forge-example.sacm.xmi", true);
    the_same_packets("testdata/sacm/contract-checks.sacm.xmi", true);
}

#[test]
fn a_whole_case_is_read_in_a_tenth_of_the_bytes() {
    let (batches, alone) = the_same_packets(SECURITY, true);
    assert!(batches * 10 <= alone, "{batches} of {alone}");
}

/// The results of every node of `answer`, with nothing found.
fn nothing_found(answer: &Value) -> Vec<Value> {
    list(&answer["nodes"])
        .iter()
        .map(|node| json!({ "packet": node["packet_ref"], "others_no_finding": true }))
        .collect()
}

#[test]
fn a_request_is_reviewed_whole_through_the_two_tools() {
    let mut side = Side::granted(PRECHECKS);
    let nodes = side.nodes();
    side.ask(&nodes);
    let request = side.answered("s1", "review_request", &json!({}));
    assert_eq!(request["request"]["count"], nodes.len(), "{request}");
    let mut done = 0;
    let mut have: Vec<Value> = Vec::new();
    for turn in 0.. {
        assert!(turn < 20, "never done");
        let answer = side.answered("s1", "review_packets", &json!({ "have": have }));
        if let Some(profiles) = answer["catalogue"]["profiles"].as_object() {
            have.extend(profiles.keys().map(|id| json!(id)));
        }
        let reviews = nothing_found(&answer);
        if reviews.is_empty() {
            assert_eq!(answer["left"], 0);
            break;
        }
        done += reviews.len();
        let recorded = side.answered("s1", "record_reviews", &json!({ "reviews": reviews }));
        for each in list(&recorded["reviews"]) {
            assert!(each.get("refused").is_none(), "{each}");
            assert!(each.get("unassessed").is_none(), "{each}");
        }
        assert_eq!(recorded["left"], answer["left"]);
    }
    assert!(done > 1);
    // The core's own count, which the application shows: every node with a
    // profile assessed in full.
    let coverage = side.answered("s1", "review_request", &json!({}));
    let unprofiled: u64 = nodes.len() as u64
        - coverage["request"]["profiles"]
            .as_object()
            .into_iter()
            .flatten()
            .filter_map(|(_, count)| count.as_u64())
            .sum::<u64>();
    assert_eq!(done as u64, nodes.len() as u64 - unprofiled);
    let review = side.answered("s1", "review", &json!({}));
    assert_eq!(list(&review["findings"]).len(), 0);
}

/// The guideline and the pass that first asks for it, of a node given.
fn first_pass(answer: &Value, node: &Value) -> (Value, Value, Value) {
    let profile = &answer["catalogue"]["profiles"][text(&node["profile"])];
    let pass = &profile["passes"][0];
    (
        pass["id"].clone(),
        pass["guideline_ids"][0].clone(),
        pass["guideline_ids"][1].clone(),
    )
}

#[test]
fn a_bad_node_leaves_the_others_recorded_and_is_said() {
    let mut side = Side::granted(PRECHECKS);
    let nodes = strings(&["G1", "G3", "G4"]);
    side.ask(&nodes);
    let answer = side.answered("s1", "review_packets", &json!({}));
    let given = list(&answer["nodes"]);
    assert_eq!(given.len(), 3, "{}", answer["skipped"]);
    let (pass, guideline, other) = first_pass(&answer, &given[1]);
    side.side.take_events();
    let found = |pass: &Value| json!({ "pass": pass, "guideline": guideline, "problem": "By whose measure?" });
    let recorded = side.answered(
        "s1",
        "record_reviews",
        &json!({ "reviews": [
            {
                "packet": given[0]["packet_ref"],
                "findings": [found(&pass)],
                "others_no_finding": true
            },
            // One finding right and one of no pass: neither is filed.
            {
                "packet": given[1]["packet_ref"],
                "findings": [found(&pass), found(&json!("no such pass"))],
                "others_no_finding": true
            },
            {
                "packet": given[2]["packet_ref"],
                "assessments": [{
                    "guideline": other,
                    "code": "no_finding"
                }]
            },
            { "packet": "not a reference", "others_no_finding": true }
        ]}),
    );
    let reviews = list(&recorded["reviews"]);
    assert_eq!(reviews.len(), 4);
    assert_eq!(list(&reviews[0]["findings"]).len(), 1, "{recorded}");
    assert!(reviews[0].get("unassessed").is_none(), "{recorded}");
    assert_eq!(reviews[1]["node"], "G3");
    assert!(reviews[1]["refused"]["code"].is_string(), "{recorded}");
    assert!(reviews[1].get("findings").is_none(), "{recorded}");
    // What was not said is left, never taken as nothing found.
    assert_eq!(reviews[2]["assessed"], 1);
    let left = list(&reviews[2]["unassessed"]);
    assert!(!left.is_empty() && !left.contains(&other), "{recorded}");
    assert!(reviews[3]["node"].is_null());
    assert_eq!(reviews[3]["refused"]["code"], "AF-MCP-011", "{recorded}");
    assert_eq!(recorded["left"], 2);
    assert_eq!(side.findings(), 1);
    // The page is told node by node, as of each filed alone.
    let told: Vec<(String, Option<String>)> = side
        .side
        .take_events()
        .into_iter()
        .filter_map(|event| match event {
            AgentEvent::Filed(filed) => Some((filed.kind, filed.node)),
            _ => None,
        })
        .collect();
    let of = |kind: &str, node: &str| (kind.to_owned(), Some(node.to_owned()));
    assert_eq!(
        told,
        [
            of("finding", "G1"),
            of("assessment", "G1"),
            of("assessment", "G4")
        ]
    );
    // The next batch is what is left.
    let next = side.answered("s1", "review_packets", &json!({}));
    let ids: Vec<&Value> = list(&next["nodes"])
        .iter()
        .map(|node| &node["element"]["element_id"])
        .collect();
    assert_eq!(ids, ["G3", "G4"]);
}

#[test]
fn a_node_with_nothing_said_and_a_guideline_said_twice_are_refused() {
    let mut side = Side::granted(PRECHECKS);
    side.ask(&strings(&["G1"]));
    let answer = side.answered("s1", "review_packets", &json!({}));
    let node = &answer["nodes"][0];
    let (pass, guideline, _) = first_pass(&answer, node);
    let mut code = |review: Value| {
        let recorded = side.answered("s1", "record_reviews", &json!({ "reviews": [review] }));
        assert_eq!(side.findings(), 0);
        recorded["reviews"][0]["refused"]["code"].clone()
    };
    assert_eq!(
        code(json!({ "packet": node["packet_ref"] })),
        "AF-REVIEW-074"
    );
    assert_eq!(
        code(json!({ "packet": node["packet_ref"], "others_no_finding": false })),
        "AF-REVIEW-074"
    );
    assert_eq!(
        code(json!({
            "packet": node["packet_ref"],
            "findings": [{ "pass": pass, "guideline": guideline, "problem": "By whose measure?" }],
            "assessments": [{ "guideline": guideline, "code": "no_finding" }]
        })),
        "AF-REVIEW-073"
    );
}

#[test]
fn a_review_stopped_gives_no_packets_and_takes_no_results() {
    let mut side = Side::granted(PRECHECKS);
    let id = side.ask(&strings(&["G1", "G3"]));
    let answer = side.answered("s1", "review_packets", &json!({}));
    let reviews = json!({ "reviews": nothing_found(&answer) });
    side.cancel(&id);
    let stopped = ("AF-MCP-024".to_owned(), vec![id.clone()]);
    assert_eq!(side.refused("s1", "review_packets", &json!({})), stopped);
    assert_eq!(
        side.refused("s1", "review_packets", &json!({ "nodes": ["G4", "G1"] })),
        stopped
    );
    assert_eq!(side.refused("s1", "record_reviews", &reviews), stopped);
    // Asked again, a session that took the first request is stopped until it
    // takes the new one (RP8), and one that asks for its nodes has.
    let mut side = Side::granted(PRECHECKS);
    let first = side.ask(&strings(&["G1", "G3"]));
    let answer = side.answered("s1", "review_packets", &json!({}));
    let reviews = json!({ "reviews": nothing_found(&answer) });
    let second = side.ask(&strings(&["G1"]));
    let (code, arguments) = side.refused("s1", "record_reviews", &reviews);
    assert_eq!(code, "AF-MCP-024");
    assert_eq!(arguments, [first, second]);
}

#[test]
fn with_no_request_the_nodes_are_named() {
    let mut side = Side::granted(PRECHECKS);
    let none = ("AF-MCP-011".to_owned(), strings(&["nodes"]));
    assert_eq!(side.refused("s1", "review_packets", &json!({})), none);
    assert_eq!(
        side.refused("s1", "review_packets", &json!({ "nodes": [] })),
        none
    );
    let (code, arguments) = side.refused(
        "s1",
        "review_packets",
        &json!({ "nodes": ["G1"], "have": ["no_such_review"] }),
    );
    assert_eq!(code, "AF-MCP-011");
    assert_eq!(arguments, ["have", "no_such_review"]);
    let answer = side.answered(
        "s1",
        "review_packets",
        &json!({ "nodes": ["G1", "no such node", "G1"] }),
    );
    assert_eq!(list(&answer["nodes"]).len(), 1);
    assert_eq!(answer["skipped"][0]["code"], "AF-REVIEW-001");
    assert_eq!(answer["skipped"][0]["nodes"][0]["node"], "no such node");
    // Recorded without a request: what this session filed counts.
    let reviews = nothing_found(&answer);
    let recorded = side.answered("s1", "record_reviews", &json!({ "reviews": reviews }));
    assert!(
        recorded["reviews"][0].get("unassessed").is_none(),
        "{recorded}"
    );
    assert!(recorded.get("left").is_none(), "{recorded}");
}

#[test]
fn what_a_session_filed_is_not_in_its_packets() {
    let mut side = Side::granted(PRECHECKS);
    let answer = side.answered("s1", "review_packets", &json!({ "nodes": ["G3"] }));
    let node = answer["nodes"][0].clone();
    let (pass, guideline, _) = first_pass(&answer, &node);
    let problem = "Acceptably safe by whose measure?";
    side.answered(
        "s1",
        "record_reviews",
        &json!({ "reviews": [{
            "packet": node["packet_ref"],
            "findings": [{ "pass": pass, "guideline": guideline, "problem": problem }]
        }]}),
    );
    assert_eq!(side.findings(), 1);
    let again = side.answered("s1", "review_packets", &json!({ "nodes": ["G3"] }));
    assert!(!again.to_string().contains(problem), "MF17");
    let (_, asked) = side.refused("s2", "review_packets", &json!({ "nodes": ["G3"] }));
    side.side
        .answer_ask(&asked[0], af_agent::grants::Answer::Once, false)
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    let other = side.answered("s2", "review_packets", &json!({ "nodes": ["G3"] }));
    assert!(other.to_string().contains(problem), "another session's is");
}

#[test]
fn the_cap_asks_before_the_node_that_passes_it() {
    let mut side = Side::granted(PRECHECKS);
    side.side.set_findings_cap(2);
    side.ask(&strings(&["G1", "G3", "G4"]));
    let answer = side.answered("s1", "review_packets", &json!({}));
    let given = list(&answer["nodes"]).to_vec();
    let review = |node: &Value, count: usize| {
        let (pass, guideline, _) = first_pass(&answer, node);
        let findings: Vec<Value> = (0..count)
            .map(|n| json!({ "pass": pass, "guideline": guideline, "problem": format!("Problem {n}.") }))
            .collect();
        json!({ "packet": node["packet_ref"], "findings": findings, "others_no_finding": true })
    };
    side.side.take_events();
    let recorded = side.answered(
        "s1",
        "record_reviews",
        &json!({ "reviews": [
            review(&given[0], 1),
            review(&given[1], 2),
            { "packet": given[2]["packet_ref"], "others_no_finding": true }
        ]}),
    );
    let reviews = list(&recorded["reviews"]);
    assert_eq!(list(&reviews[0]["findings"]).len(), 1);
    assert_eq!(reviews[1]["refused"]["code"], "AF-MCP-048", "{recorded}");
    assert_eq!(side.findings(), 1, "the user is asked before the third");
    assert!(
        reviews[2].get("refused").is_none(),
        "none found: not counted"
    );
    assert!(side.side.take_events().contains(&AgentEvent::Changed));
    let asks = side.side.agents(true, true, None).asks;
    assert_eq!(asks.len(), 1);
    side.side
        .answer_ask(&asks[0].id, af_agent::grants::Answer::Once, false)
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    let again = json!({ "reviews": [review(&given[1], 2)] });
    let recorded = side.answered("s1", "record_reviews", &again);
    assert_eq!(list(&recorded["reviews"][0]["findings"]).len(), 2);
    assert_eq!(side.findings(), 3);
    // More for one node than the user lets at a time are never let.
    let many = json!({ "reviews": [review(&given[1], 3)] });
    let recorded = side.answered("s1", "record_reviews", &many);
    assert_eq!(recorded["reviews"][0]["refused"]["code"], "AF-MCP-011");
}

#[test]
fn recording_needs_the_users_leave_to_file() {
    let mut side = Side::of(PRECHECKS);
    let (code, arguments) = side.refused("s1", "review_packets", &json!({ "nodes": ["G3"] }));
    assert_eq!(code, "AF-MCP-004");
    side.side
        .answer_ask(&arguments[0], af_agent::grants::Answer::Once, false)
        .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    let answer = side.answered("s1", "review_packets", &json!({ "nodes": ["G3"] }));
    let reviews = json!({ "reviews": nothing_found(&answer) });
    let (code, _) = side.refused("s1", "record_reviews", &reviews);
    assert_eq!(code, "AF-MCP-009");
}

#[test]
fn a_request_of_many_nodes_is_counted_and_listed_when_asked() {
    let mut side = Side::granted(SECURITY);
    let nodes = side.nodes();
    side.ask(&nodes);
    let request = side.answered("s1", "review_request", &json!({}));
    assert_eq!(request["request"]["count"], nodes.len());
    assert!(request["request"]["profiles"]["claim_review"].as_u64() > Some(1));
    assert!(request["request"].get("nodes").is_none());
    assert!(request.to_string().len() < 2_000, "{request}");
    let listed = side.answered("s1", "review_request", &json!({ "all_nodes": true }));
    assert_eq!(list(&listed["request"]["nodes"]).len(), nodes.len());
}
