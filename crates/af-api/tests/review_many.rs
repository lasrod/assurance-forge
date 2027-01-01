//! Many nodes reviewed at a time (#1924, MF29): `review_packets` gives the
//! packets of several nodes with what they share said once, and
//! `record_reviews` takes their results. A packet put together again from
//! an answer is `review_packet`'s, whole; what a node's results are held to
//! is what `file_finding` and `assess` hold them to. Asked through
//! `af_api::agents`, the code both shells answer with.

use af_api::Core;
use af_api::agents::{AgentEvent, AgentSide, Call, Reply};
use af_api::contract::{
    EditResult, FindingStatus, OpenResult, ReviewActivity, ReviewAsk, ReviewOpened, ReviewResult,
    ReviewScope, ReviewWrite, TextField,
};
use af_layout::Style;
use serde_json::{Map, Value, json};
use std::collections::{BTreeMap, BTreeSet};

const AT: f64 = 1_764_000_000_000.0;
const PRECHECKS: &str = "testdata/sacm/prechecks.sacm.xmi";
const SECURITY: &str = "docs/assurance/security-1-0.sacm";

struct Side {
    core: Core,
    side: AgentSide,
    /// When the agent's calls are made.
    at: f64,
}

impl Side {
    fn of(case: &str) -> Self {
        let path = format!("{}/../../{case}", env!("CARGO_MANIFEST_DIR"));
        let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("setup: {path}: {error}"));
        Self::with(&bytes)
    }

    fn with(bytes: &[u8]) -> Self {
        let mut core = Core::without_fonts(Style::default(), "en");
        assert!(
            matches!(core.open(bytes), OpenResult::Opened { .. }),
            "setup"
        );
        Self {
            core,
            side: AgentSide::default(),
            at: AT + 10.0,
        }
    }

    /// As [`Side::of`], with the client let read and file by the user.
    fn granted(case: &str) -> Self {
        Self::of(case).let_in()
    }

    fn let_in(mut self) -> Self {
        self.let_session_in("s1");
        self
    }

    fn let_session_in(&mut self, session: &str) {
        let side = self;
        for (tool, arguments) in [
            ("review", json!({})),
            ("record_reviews", json!({ "reviews": [{ "packet": "{}" }] })),
        ] {
            let (code, arguments) = side.refused(session, tool, &arguments);
            assert!(
                ["AF-MCP-004", "AF-MCP-009"].contains(&code.as_str()),
                "{code}"
            );
            side.side
                .answer_ask(&arguments[0], af_agent::grants::Answer::Once, false)
                .unwrap_or_else(|refusal| panic!("{refusal:?}"));
        }
    }

    /// The user lets each question waiting be.
    fn allow(&mut self) {
        for ask in self.side.agents(true, true, None).asks {
            self.side
                .answer_ask(&ask.id, af_agent::grants::Answer::Once, false)
                .unwrap_or_else(|refusal| panic!("{refusal:?}"));
        }
    }

    fn state(&mut self, node: &str, statement: &str) {
        let done = self.core.set_text(node, TextField::Statement, statement);
        assert!(matches!(done, EditResult::Applied { .. }), "setup");
    }

    /// Records `review` alone: what is said of it.
    fn record(&mut self, session: &str, review: &Value) -> Value {
        let recorded = self.answered(session, "record_reviews", &json!({ "reviews": [review] }));
        recorded["reviews"][0].clone()
    }

    fn activity(&self) -> Option<ReviewActivity> {
        self.side.agents(true, true, None).activity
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
                at: self.at,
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
        self.ask_at(nodes, AT)
    }

    fn ask_at(&mut self, nodes: &[String], at: f64) -> String {
        let asked = self
            .core
            .ask_review(ReviewScope::Element, nodes.to_vec(), None, at);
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
                at,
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
            if let Some(id) = object.get("shared_element").and_then(Value::as_str)
                && let Some(element) = shared["elements"][id].as_object()
            {
                whole.remove("shared_element");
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
    packet["sccg_version"] = answer["sccg_version"].clone();
    for name in [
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

fn sccg_version() -> String {
    let catalogue = af_sccg::built_in().unwrap_or_else(|error| panic!("{error:?}"));
    catalogue.sccg_version.clone()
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
        let now = left.len().min(af_agent::MAX_PACKET_NODES);
        let mut asked = json!({ "nodes": left[..now] });
        if keeping && let Some(have) = texts["profiles"].as_object() {
            asked["have"] = json!({
                "sccg_version": sccg_version(),
                "profiles": have.keys().collect::<Vec<_>>()
            });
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
        assert!(next < now, "a call gives or skips a node");
        if next > 0 {
            assert_eq!(answer["next"], json!(left[now - next]));
        }
        left.drain(..now - next);
    }
    read
}

/// Every packet read from `case` in batches is `review_packet`'s, and the
/// nodes it refuses are skipped with its code: the bytes of the batches and
/// of the packets one by one.
fn the_same_packets(case: &str, keeping: bool) -> (usize, usize) {
    the_same_packets_of(&mut Side::granted(case), case, keeping)
}

fn the_same_packets_of(side: &mut Side, case: &str, keeping: bool) -> (usize, usize) {
    let nodes = side.nodes();
    let read = read_all(side, &nodes, keeping);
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
            Reply::Refused { code, arguments } if code == "AF-MCP-052" => {
                match read.packets.get(node) {
                    Some(batched) => the_same_passes(side, node, batched, &arguments[1..]),
                    None => assert_eq!(skipped.get(node), Some(&code), "{node}"),
                }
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

/// `batched`, too large for `review_packet` whole, is what it gives of each
/// pass put together: the passes in turn, and each guideline, package and
/// pre-check once, in the catalogue's order, with every other field alike.
fn the_same_passes(side: &mut Side, node: &str, batched: &Value, passes: &[String]) {
    assert!(passes.len() > 1, "{node}: {passes:?}");
    let catalogue = af_sccg::built_in().unwrap_or_else(|error| panic!("{error:?}"));
    let role = {
        let whole = json!({ "node": node, "passes_only": true });
        side.answered("s1", "review_packet", &whole)["packet"]["profile"]["id"].clone()
    };
    let profile = (catalogue.review_profiles.iter())
        .find(|each| each.id == text(&role))
        .unwrap_or_else(|| panic!("{role}"));
    let packages = || profile.required_data.iter().chain(&profile.optional_data);
    let mut expected = Value::Null;
    let mut held: BTreeMap<&str, Vec<Value>> = BTreeMap::new();
    for pass in passes {
        let asked = json!({ "node": node, "pass": pass });
        let mut alone = without_nulls(&side.answered("s1", "review_packet", &asked));
        // Its own pass and no other's, before they are put together.
        let own = (profile.review_passes.iter())
            .find(|each| each.id == *pass)
            .unwrap_or_else(|| panic!("{pass}"));
        let ids = |name: &str, id: &str| -> BTreeSet<String> {
            let given = list(&alone["packet"][name]);
            let ids: BTreeSet<_> = given
                .iter()
                .map(|each| text(&each[id]).to_owned())
                .collect();
            assert_eq!(ids.len(), given.len(), "{node}, {pass}: {name} twice");
            ids
        };
        assert_eq!(ids("passes", "id"), BTreeSet::from([pass.clone()]));
        let guidelines: BTreeSet<_> = own.guideline_ids.iter().cloned().collect();
        assert_eq!(ids("guidelines", "id"), guidelines, "{node}, {pass}");
        let data: BTreeSet<_> = packages().cloned().collect();
        assert_eq!(ids("data_packages", "id"), data, "{node}, {pass}");
        let related: BTreeSet<_> = list(&batched["packet"]["prechecks"])
            .iter()
            .filter(|each| {
                let related = list(&each["related_guideline_ids"]);
                related.iter().any(|id| guidelines.contains(text(id)))
            })
            .map(|each| text(&each["precheck_id"]).to_owned())
            .collect();
        assert_eq!(ids("prechecks", "precheck_id"), related, "{node}, {pass}");
        for name in ["passes", "guidelines", "data_packages", "prechecks"] {
            let values = list(&alone["packet"][name].take()).to_vec();
            let held = held.entry(name).or_default();
            for each in values {
                if !held.contains(&each) {
                    held.push(each);
                }
            }
        }
        if expected.is_null() {
            expected = alone;
        } else {
            assert_eq!(expected, alone, "{node}, {pass}");
        }
    }
    assert_eq!(passes.len(), profile.review_passes.len(), "{node}");
    for (name, mut values) in held {
        // Each once: the same of two passes, or one of them is not right.
        let place = |each: &Value| match name {
            "passes" => (profile.review_passes.iter()).position(|one| each["id"] == one.id),
            "guidelines" => (catalogue.guidelines.iter()).position(|one| each["id"] == one.id),
            "data_packages" => packages().position(|id| each["id"] == *id),
            _ => (catalogue.prechecks.iter()).position(|one| each["precheck_id"] == one.id),
        };
        values.sort_by_key(|each| place(each).unwrap_or_else(|| panic!("{node}: {each}")));
        for pair in values.windows(2) {
            assert_ne!(
                place(&pair[0]),
                place(&pair[1]),
                "{node}: {name} differs by pass"
            );
        }
        expected["packet"][name] = values.into();
    }
    assert_eq!(batched, &expected, "{node}");
}

#[test]
fn a_packet_too_large_alone_is_the_same_pass_by_pass() {
    let mut side = Side::granted(PRECHECKS);
    // Too large with its guidelines, and not once the agent has them.
    side.state("G3", &"Safe. ".repeat(3_000));
    let refused = side.refused("s1", "review_packet", &json!({ "node": "G3" }));
    assert_eq!(refused.0, "AF-MCP-052");
    let mut texts = json!({});
    let first = side.answered("s1", "review_packets", &json!({ "nodes": ["G1"] }));
    keep(&mut texts, &first);
    let have = json!({ "sccg_version": sccg_version(), "profiles": ["claim_review"] });
    let asked = json!({ "nodes": ["G3"], "have": have });
    let answer = side.answered("s1", "review_packets", &asked);
    let batched = whole(&answer, &answer["nodes"][0], &texts);
    the_same_passes(&mut side, "G3", &batched, &refused.1[1..]);
}

#[test]
fn each_packet_put_together_again_is_review_packets() {
    the_same_packets(PRECHECKS, false);
    the_same_packets("testdata/sacm/acps.sacm.xmi", false);
    the_same_packets("testdata/sacm/evidence.sacm.xmi", false);
    the_same_packets("testdata/sacm/languages.sacm.xmi", true);
    the_same_packets("testdata/sacm/assurance-forge-example.sacm.xmi", true);
    the_same_packets("testdata/sacm/contract-checks.sacm.xmi", true);
    the_same_packets("testdata/sacm/defeat.sacm.xmi", false);
}

#[test]
fn a_whole_case_is_read_in_about_a_tenth_of_the_bytes() {
    let (batches, alone) = the_same_packets(SECURITY, true);
    assert!(batches * 8 <= alone, "{batches} of {alone}");
}

#[test]
fn a_reviewed_case_with_an_intent_and_a_proposal_is_put_together_again() {
    let mut side = Side::granted(PRECHECKS);
    // An earlier review's findings, in the packets' history, of another
    // session; a word on one; and a proposal open.
    side.refused("s0", "review", &json!({}));
    side.allow();
    let answer = side.answered("s0", "review_packets", &json!({ "nodes": ["G1", "G3"] }));
    let reviews: Vec<Value> = list(&answer["nodes"])
        .iter()
        .map(|node| {
            let (pass, guideline, other) = first_pass(&answer, node);
            json!({
                "packet": node["packet_ref"],
                "findings": [{ "pass": pass, "guideline": guideline, "problem": "By whose measure?" }],
                "assessments": [{ "guidelines": [other], "code": "no_finding" }]
            })
        })
        .collect();
    let reviews = json!({ "reviews": reviews });
    side.refused("s0", "record_reviews", &reviews);
    side.allow();
    side.answered("s0", "record_reviews", &reviews);
    assert_eq!(side.findings(), 2);
    let state = side.answered("s1", "review", &json!({}))["of"]["state"].clone();
    let propose = json!({
        "state": state,
        "why": "To say by whose measure.",
        "commands": [{ "command": "setText", "element": "G3", "field": "Statement", "text": "The system is safe by the operator's measure.", "language": "en" }]
    });
    side.answered("s1", "propose", &propose);
    let intent = "The goals hold for one release.";
    let mut texts = json!({});
    let nodes = side.nodes();
    let answer = side.answered(
        "s1",
        "review_packets",
        &json!({ "nodes": nodes, "intent": intent }),
    );
    keep(&mut texts, &answer);
    assert!(answer.to_string().contains(intent));
    assert!(answer.to_string().contains("By whose measure?"));
    assert!(list(&answer["nodes"]).len() > 2);
    // The command names what it changes with a field of its own, `element`,
    // and that node is a shared element too.
    assert!(answer["shared"]["elements"]["G3"].is_object(), "{answer}");
    let mut commands = 0;
    for node in list(&answer["nodes"]) {
        let whole = whole(&answer, node, &texts);
        let command = find(&whole, &|each| each["command"] == "setText");
        if let Some(command) = command {
            assert_eq!(command, &propose["commands"][0]);
            commands += 1;
        }
    }
    assert!(commands > 0, "no packet has the proposal");
    for node in list(&answer["nodes"]) {
        let id = &node["element"]["element_id"];
        let alone = side.answered(
            "s1",
            "review_packet",
            &json!({ "node": id, "intent": intent }),
        );
        assert_eq!(whole(&answer, node, &texts), without_nulls(&alone), "{id}");
    }
    the_same_packets_of(&mut side, "reviewed", true);
}

/// The first object in `value` that `is` finds.
fn find<'v>(value: &'v Value, is: &dyn Fn(&Value) -> bool) -> Option<&'v Value> {
    match value {
        Value::Object(_) if is(value) => Some(value),
        Value::Object(object) => object.values().find_map(|each| find(each, is)),
        Value::Array(values) => values.iter().find_map(|each| find(each, is)),
        _ => None,
    }
}

/// The type of its node when prior finding `id` of `packet` was filed.
fn type_filed_on(packet: &Value, id: &str) -> String {
    let prior = find(packet, &|each| {
        each["finding_id"] == id && each.get("problem").is_some()
    });
    let prior = prior.unwrap_or_else(|| panic!("{id} is no prior finding: {packet}"));
    prior["element_type"]
        .as_str()
        .unwrap_or_default()
        .to_owned()
}

/// The nodes of the active request passed over, with their codes: asked for
/// page by page, as an agent does once `left` is 0.
fn skipped_all(side: &mut Side, session: &str) -> BTreeMap<String, String> {
    let mut all = BTreeMap::new();
    let mut asked = json!({});
    for turn in 0.. {
        assert!(turn < 20, "never done");
        let answer = side.answered(session, "review_packets", &asked);
        assert_eq!(answer["left"], 0);
        assert!(answer["next"].is_null(), "{answer}");
        assert!(answer.to_string().len() <= af_agent::PACKET_BYTES_MAX);
        for each in list(&answer["skipped"]) {
            for node in list(&each["nodes"]) {
                let code = text(&each["code"]).to_owned();
                let before = all.insert(text(&node["node"]).to_owned(), code);
                assert_eq!(before, None, "named twice");
            }
        }
        match answer.get("next_skipped") {
            Some(from) => asked = json!({ "skipped_from": from }),
            None => {
                let total = answer["skipped_total"].as_u64().unwrap_or_default();
                assert_eq!(all.len() as u64, total, "{answer}");
                return all;
            }
        }
    }
    unreachable!()
}

/// The results of every node of `answer`, with nothing found.
fn nothing_found(answer: &Value) -> Vec<Value> {
    list(&answer["nodes"])
        .iter()
        .map(|node| json!({ "packet": node["packet_ref"], "others_no_finding": true }))
        .collect()
}

/// Reviews the active request of `side` to its end, nothing found: the
/// nodes given, in order, and those passed over, with their codes.
fn review_whole(side: &mut Side) -> (Vec<String>, BTreeMap<String, String>) {
    let mut given = Vec::new();
    let mut texts = json!({});
    for turn in 0.. {
        assert!(turn < 60, "never done");
        let mut asked = json!({});
        if let Some(have) = texts["profiles"].as_object() {
            asked["have"] = json!({
                "sccg_version": sccg_version(),
                "profiles": have.keys().collect::<Vec<_>>()
            });
        }
        let answer = side.answered("s1", "review_packets", &asked);
        keep(&mut texts, &answer);
        let mut last = json!({ "left": answer["left"], "skipped_total": answer["skipped_total"] });
        for node in list(&answer["nodes"]) {
            given.push(text(&node["element"]["element_id"]).to_owned());
        }
        for reviews in nothing_found(&answer).chunks(af_agent::MAX_REVIEWS) {
            let recorded = side.answered("s1", "record_reviews", &json!({ "reviews": reviews }));
            for each in list(&recorded["reviews"]) {
                assert!(each.get("refused").is_none(), "{each}");
                assert!(each.get("unassessed").is_none(), "{each}");
            }
            last = recorded;
        }
        assert_eq!(last["left"], answer["left"], "the two agree");
        assert_eq!(last["skipped_total"], answer["skipped_total"], "and here");
        if answer["left"] == 0 {
            let skipped = skipped_all(side, "s1");
            return (given, skipped);
        }
    }
    unreachable!()
}

/// The guidelines of each node of `case` with a profile, by the catalogue
/// and the packet of the node alone.
fn guidelines_of(side: &mut Side, nodes: &[String]) -> BTreeMap<String, Vec<String>> {
    let catalogue = af_sccg::built_in().unwrap_or_else(|error| panic!("{error:?}"));
    let mut all = BTreeMap::new();
    for node in nodes {
        let asked = json!({ "node": node, "passes_only": true });
        let answer = match side.call("s1", "review_packet", &asked) {
            Reply::Answer { answer } => answer,
            // A line, or a node of no kind SCCG reviews.
            Reply::Refused { code, .. } if code == "AF-REVIEW-021" => continue,
            refused => panic!("{node}: {refused:?}"),
        };
        let profile = (catalogue.review_profiles.iter())
            .find(|profile| profile.id == text(&answer["packet"]["profile"]["id"]))
            .unwrap_or_else(|| panic!("{node}"));
        let mut ids = profile.guideline_ids.clone();
        ids.sort();
        all.insert(node.clone(), ids);
    }
    all
}

/// The guidelines assessed of each node, as the review stores them.
fn stored(side: &Side) -> BTreeMap<String, Vec<String>> {
    let review = side.core.review().unwrap_or_else(|| panic!("review"));
    let mut all: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for each in review.assessments.into_iter().flatten() {
        all.entry(each.node.id).or_default().push(each.guideline);
    }
    all.values_mut().for_each(|ids| ids.sort());
    all
}

#[test]
fn a_request_is_reviewed_whole_through_the_two_tools() {
    let mut side = Side::granted(PRECHECKS);
    let nodes = side.nodes();
    let expected = guidelines_of(&mut side, &nodes);
    side.ask(&nodes);
    let request = side.answered("s1", "review_request", &json!({}));
    assert_eq!(request["request"]["count"], nodes.len(), "{request}");
    let (given, skipped) = review_whole(&mut side);
    assert!(skipped.is_empty(), "{skipped:?}");
    let once: std::collections::BTreeSet<_> = given.iter().cloned().collect();
    assert_eq!(once.len(), given.len(), "each once");
    // Every guideline of every node with a profile, as stored, whatever the
    // tools counted.
    let outline = side.core.outline().unwrap_or_else(|| panic!("open"));
    let of_gsn: std::collections::BTreeSet<&String> = (outline.rows.iter())
        .filter(|row| {
            // The kinds SCCG has a review profile for, by the diagram.
            use af_api::contract::NodeKind;
            matches!(
                row.kind,
                NodeKind::Goal
                    | NodeKind::Strategy
                    | NodeKind::Solution
                    | NodeKind::Context
                    | NodeKind::Assumption
                    | NodeKind::Justification
            )
        })
        .map(|row| &row.id)
        .collect();
    assert!(of_gsn.len() > 1);
    assert_eq!(
        expected.keys().collect::<std::collections::BTreeSet<_>>(),
        of_gsn
    );
    assert_eq!(stored(&side), expected);
    assert_eq!(side.findings(), 0);
}

#[test]
fn a_node_passed_over_is_said_apart_and_left_ends() {
    let mut side = Side::granted(PRECHECKS);
    // Too large for one answer: read a pass at a time.
    side.state("G3", &"Safe. ".repeat(12_000));
    let nodes = strings(&["G3", "G1", "G4"]);
    let expected = guidelines_of(&mut side, &nodes);
    side.ask(&nodes);
    let (given, skipped) = review_whole(&mut side);
    assert_eq!(skipped.get("G3").map(String::as_str), Some("AF-MCP-052"));
    assert_eq!(given.len() + skipped.len(), 3, "{given:?} {skipped:?}");
    // Asked again, it is said again, and not given for ever.
    let again = side.answered("s1", "review_packets", &json!({}));
    assert_eq!(again["left"], 0);
    assert!(again["next"].is_null(), "{again}");
    assert_eq!(again["skipped"][0]["code"], "AF-MCP-052");
    assert!(again.to_string().len() <= af_agent::PACKET_BYTES_MAX);
    // Read a pass at a time and assessed whole, it is done.
    let asked = json!({ "node": "G3", "passes_only": true });
    let passes = side.answered("s1", "review_packet", &asked);
    let mut packet = Value::Null;
    for pass in list(&passes["packet"]["passes"]) {
        let asked = json!({ "node": "G3", "pass": pass["id"] });
        packet = side.answered("s1", "review_packet", &asked)["packet_ref"].clone();
        let mark = json!({ "packet": packet, "pass": pass["id"] });
        side.answered("s1", "mark_nothing_found", &mark);
    }
    assert!(packet.is_string());
    let last = side.answered("s1", "review_packets", &json!({}));
    let after: Vec<&str> = list(&last["skipped"])
        .iter()
        .flat_map(|each| list(&each["nodes"]))
        .map(|each| text(&each["node"]))
        .collect();
    assert!(!after.contains(&"G3"), "{last}");
    assert!(expected.contains_key("G3"));
}

#[test]
fn a_node_changed_since_it_was_judged_is_judged_again() {
    let mut side = Side::granted(PRECHECKS);
    side.ask(&strings(&["G1", "G3"]));
    let answer = side.answered("s1", "review_packets", &json!({}));
    let reviews = json!({ "reviews": nothing_found(&answer) });
    let recorded = side.answered("s1", "record_reviews", &reviews);
    assert_eq!(recorded["left"], 0);
    side.state("G3", "The vehicle stops in time.");
    let again = side.answered("s1", "review_packets", &json!({}));
    let given = list(&again["nodes"]);
    assert_eq!(given.len(), 1, "{again}");
    assert_eq!(given[0]["element"]["element_id"], "G3");
    let recorded = side.record("s1", &nothing_found(&again)[0]);
    assert!(recorded["assessed"].as_u64() > Some(1), "{recorded}");
    assert!(recorded.get("unassessed").is_none(), "{recorded}");
    // A mark is as an assessment: of the node as it was, it says nothing.
    for pass in list(&again["catalogue"]["profiles"][text(&given[0]["profile"])]["passes"]) {
        let mark = json!({ "packet": given[0]["packet_ref"], "pass": pass["id"] });
        side.answered("s1", "mark_nothing_found", &mark);
    }
    side.state("G3", "The vehicle stops in time, always.");
    let left = side.answered("s1", "review_packets", &json!({}));
    assert_eq!(list(&left["nodes"]).len(), 1, "{left}");
}

#[test]
fn an_earlier_reviews_finding_is_judged_and_not_taken_as_judged() {
    let mut side = Side::granted(PRECHECKS);
    let answer = side.answered("s1", "review_packets", &json!({ "nodes": ["G3"] }));
    let node = &answer["nodes"][0];
    let (pass, guideline, _) = first_pass(&answer, node);
    let filed = side.record(
        "s1",
        &json!({
            "packet": node["packet_ref"],
            "findings": [{ "pass": pass, "guideline": guideline, "problem": "By whose measure?" }],
            "others_no_finding": true
        }),
    );
    assert!(filed.get("unassessed").is_none(), "its own: {filed}");
    // Another session, with no request: the finding is an earlier review's.
    for (tool, asked) in [
        ("review", json!({})),
        ("record_reviews", json!({ "reviews": [{ "packet": "{}" }] })),
    ] {
        side.refused("s2", tool, &asked);
        side.allow();
    }
    let answer = side.answered("s2", "review_packets", &json!({ "nodes": ["G3"] }));
    let packet = answer["nodes"][0]["packet_ref"].clone();
    let others = json!({ "packet": packet, "others_no_finding": true });
    let recorded = side.record("s2", &others);
    assert_eq!(recorded["unassessed"], json!([guideline]), "{recorded}");
    let finding = &filed["findings"][0];
    let cited = json!({ "packet": packet, "finding": finding, "pass": pass });
    side.answered("s2", "cite_finding", &cited);
    let recorded = side.record("s2", &others_again(&packet, &answer));
    assert!(recorded.get("unassessed").is_none(), "{recorded}");
}

/// One guideline of the node assessed again, so that what is left is said.
fn others_again(packet: &Value, answer: &Value) -> Value {
    let (_, _, other) = first_pass(answer, &answer["nodes"][0]);
    json!({ "packet": packet, "assessments": [{ "guidelines": [other], "code": "no_finding" }] })
}

#[test]
fn a_mark_a_finding_takes_away_covers_nothing() {
    let mut side = Side::granted(PRECHECKS);
    side.ask(&strings(&["G3"]));
    let answer = side.answered("s1", "review_packets", &json!({}));
    let node = &answer["nodes"][0];
    let (pass, guideline, other) = first_pass(&answer, node);
    let mark = json!({ "packet": node["packet_ref"], "pass": pass });
    side.answered("s1", "mark_nothing_found", &mark);
    let recorded = side.record(
        "s1",
        &json!({
            "packet": node["packet_ref"],
            "findings": [{ "pass": pass, "guideline": guideline, "problem": "By whose measure?" }],
            "others_no_finding": true
        }),
    );
    assert_eq!(list(&recorded["unmarked"]).len(), 1, "{recorded}");
    assert!(recorded.get("unassessed").is_none(), "{recorded}");
    let assessed = stored(&side);
    assert!(assessed["G3"].contains(&text(&other).to_owned()));
}

#[test]
fn a_node_given_twice_and_one_not_read_are_refused_alone() {
    let mut side = Side::granted(PRECHECKS);
    side.ask(&strings(&["G1", "G3", "G4"]));
    let answer = side.answered("s1", "review_packets", &json!({}));
    let given = list(&answer["nodes"]);
    let (pass, guideline, _) = first_pass(&answer, &given[0]);
    let recorded = side.answered(
        "s1",
        "record_reviews",
        &json!({ "reviews": [
            {
                "packet": given[0]["packet_ref"],
                "findings": [{ "pass": pass, "guideline": guideline, "problem": "By whose measure?" }]
            },
            { "packet": given[0]["packet_ref"], "others_no_finding": true },
            { "packet": given[1]["packet_ref"], "others_no_findings": true },
            { "packet": given[1]["packet_ref"], "findings": [{ "problem": 3 }] },
            { "packet": given[2]["packet_ref"], "others_no_finding": "yes" },
            "nothing",
            { "others_no_finding": true }
        ]}),
    );
    let refused: Vec<(&Value, &Value)> = list(&recorded["reviews"])
        .iter()
        .map(|each| (&each["node"], &each["refused"]["arguments"]))
        .collect();
    let (twice, twice3) = (json!(["reviews", "G1"]), json!(["reviews", "G3"]));
    assert_eq!(
        refused,
        [
            (&json!("G1"), &twice),
            (&json!("G1"), &twice),
            (&json!("G3"), &twice3),
            (&json!("G3"), &twice3),
            (&json!("G4"), &json!(["others_no_finding"])),
            (&Value::Null, &json!(["reviews"])),
            (&Value::Null, &json!(["packet"])),
        ],
        "{recorded}"
    );
    assert_eq!(side.findings(), 0);
    assert!(stored(&side).is_empty());
    // One misspelt leaves the one beside it recorded.
    let recorded = side.answered(
        "s1",
        "record_reviews",
        &json!({ "reviews": [
            { "packet": given[1]["packet_ref"], "others_no_findings": true },
            { "packet": given[2]["packet_ref"], "others_no_finding": true }
        ]}),
    );
    let reviews = list(&recorded["reviews"]);
    assert_eq!(
        reviews[0]["refused"]["arguments"],
        json!(["others_no_findings"])
    );
    assert!(reviews[1].get("refused").is_none(), "{recorded}");
    assert_eq!(stored(&side).keys().collect::<Vec<_>>(), ["G4"]);
}

#[test]
fn an_answer_stays_within_its_size_whatever_is_asked() {
    let mut side = Side::granted(PRECHECKS);
    let many: Vec<String> = (0..201).map(|n| format!("no such node {n}")).collect();
    let too_many = ("AF-MCP-011".to_owned(), strings(&["nodes", "201"]));
    assert_eq!(
        side.refused("s1", "review_packets", &json!({ "nodes": many })),
        too_many
    );
    let long = ("AF-MCP-011".to_owned(), strings(&["nodes"]));
    assert_eq!(
        side.refused(
            "s1",
            "review_packets",
            &json!({ "nodes": ["n".repeat(2_000)] })
        ),
        long
    );
    // As many skipped as fit, then a small node: given, not blamed for the
    // size of what comes before it.
    let mut left: Vec<String> = (0..199)
        .map(|n| format!("{n}{}", "n".repeat(900)))
        .collect();
    left.push("G3".to_owned());
    let mut given = Vec::new();
    for turn in 0.. {
        assert!(turn < 20, "never done");
        let answer = side.answered("s1", "review_packets", &json!({ "nodes": left }));
        assert!(answer.to_string().len() <= af_agent::PACKET_BYTES_MAX);
        for each in list(&answer["skipped"]) {
            assert_eq!(each["code"], "AF-REVIEW-001", "{answer}");
        }
        given.extend(
            list(&answer["nodes"])
                .iter()
                .map(|node| node["element"]["element_id"].clone()),
        );
        let next = usize::try_from(answer["left"].as_u64().unwrap_or_default()).unwrap_or(0);
        if next == 0 {
            break;
        }
        assert!(next < left.len());
        left.drain(..left.len() - next);
    }
    assert_eq!(given, ["G3"]);
    // What is recorded, with a thousand things to warn of.
    let nodes = side.nodes();
    let answer = side.answered("s1", "review_packets", &json!({ "nodes": nodes }));
    let unknown: String = (100..900).map(|n| format!("G{n} ")).collect();
    let reviews: Vec<Value> = list(&answer["nodes"])
        .iter()
        .take(12)
        .map(|node| {
            let (pass, guideline, _) = first_pass(&answer, node);
            json!({ "packet": node["packet_ref"], "findings": [
                { "pass": pass, "guideline": guideline, "problem": unknown }
            ] })
        })
        .collect();
    let recorded = side.answered("s1", "record_reviews", &json!({ "reviews": reviews }));
    assert!(recorded.to_string().len() <= af_agent::PACKET_BYTES_MAX);
    assert_eq!(side.findings(), reviews.len(), "{}", recorded["reviews"][0]);
    assert!(recorded["warnings_left_out"].as_u64() > Some(0));
    for each in list(&recorded["reviews"]) {
        assert_eq!(list(&each["findings"]).len(), 1);
    }
}

#[test]
fn texts_of_another_version_are_given_again() {
    let mut side = Side::granted(PRECHECKS);
    let mut ask = |version: &str| {
        side.answered(
            "s1",
            "review_packets",
            &json!({ "nodes": ["G3"], "have": { "sccg_version": version, "profiles": ["claim_review"] } }),
        )
    };
    let same = ask(&sccg_version());
    assert_eq!(same["sccg_version"], json!(sccg_version()));
    assert!(same.get("catalogue").is_none());
    let other = ask("0.1.0");
    assert_eq!(other["sccg_version"], json!(sccg_version()));
    assert!(list(&other["catalogue"]["guidelines"]).len() > 1);
    assert!(other["catalogue"]["review_result"].is_object());
}

#[test]
fn activity_is_what_was_given_and_recorded() {
    let mut side = Side::granted(PRECHECKS);
    side.ask(&strings(&["G1", "G3", "G4"]));
    // Of the request, though its first node asked for is no node.
    let asked = json!({ "nodes": ["no such node", "G3"] });
    let answer = side.answered("s1", "review_packets", &asked);
    let node = |side: &Side| side.activity().and_then(|activity| activity.node);
    assert_eq!(node(&side).as_deref(), Some("G3"));
    // A session that did not take the request, with every node refused.
    let mut fresh = Side::granted(PRECHECKS);
    fresh.ask(&strings(&["G3"]));
    let given = fresh.answered("s1", "review_packets", &json!({ "nodes": ["G4"] }));
    assert_eq!(fresh.activity(), None, "not of the request");
    let bad = json!({ "packet": given["nodes"][0]["packet_ref"].as_str().map(|packet| packet.replace("G4", "G3")), "others_no_finding": true });
    let refused = fresh.record("s1", &bad);
    assert_eq!(refused["node"], "G3");
    assert!(refused["refused"]["code"].is_string());
    assert_eq!(fresh.activity(), None, "nothing was recorded");
    let clients = fresh.side.agents(true, true, None).clients;
    let request = clients
        .iter()
        .flat_map(|client| &client.requests)
        .find(|each| {
            each.tool == "record_reviews"
                && each.code.as_deref() == refused["refused"]["code"].as_str()
        });
    assert!(request.is_some(), "listed as refused: {clients:?}");
    // Some refused, the last of them: the agent is on the one recorded.
    let last = side.answered("s1", "review_packets", &json!({ "nodes": ["G4"] }));
    let recorded = [
        nothing_found(&answer)[0].clone(),
        json!({ "packet": last["nodes"][0]["packet_ref"], "others_no_finding": "yes" }),
    ];
    assert_eq!(node(&side).as_deref(), Some("G4"));
    side.answered("s1", "record_reviews", &json!({ "reviews": recorded }));
    assert_eq!(node(&side).as_deref(), Some("G3"));
    // Without nodes: the first given, and the request picked up.
    let mut next = Side::granted(PRECHECKS);
    next.ask(&strings(&["G4", "G3"]));
    next.answered("s1", "review_packets", &json!({}));
    assert_eq!(node(&next).as_deref(), Some("G4"));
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
                    "guidelines": [other],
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
            "assessments": [{ "guidelines": [guideline], "code": "no_finding" }]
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
        &json!({ "nodes": ["G1"], "have": { "sccg_version": sccg_version(), "profiles": ["no_such_review"] } }),
    );
    assert_eq!(code, "AF-MCP-011");
    assert_eq!(arguments, ["have", "no_such_review"]);
    let answer = side.answered(
        "s1",
        "review_packets",
        &json!({ "nodes": ["G1", "no such node"] }),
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
    let refused = &recorded["reviews"][0]["refused"];
    assert_eq!(refused["code"], "AF-MCP-054");
    assert_eq!(refused["arguments"], json!(["3", "2"]));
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

/// A case of `count` goals too large for one answer, each with an id of
/// over `long` bytes, beside a small one, `G0`.
fn of_long_goals(count: usize, long: usize) -> (Side, Vec<String>) {
    of_goals(count, long, &"Safe. ".repeat(10_000))
}

fn of_goals(count: usize, long: usize, text: &str) -> (Side, Vec<String>) {
    let ids: Vec<String> = (0..count)
        .map(|n| format!("E{n:04}{}", "x".repeat(long)))
        .collect();
    let goals: String = ids
        .iter()
        .map(|id| {
            format!(
                r#"<argumentElement xmi:type="sacm:Claim" xmi:id="{id}"><name content="{name}"/><description xmi:id="d{name}"><content><value lang="en" content="{text}"/></content></description></argumentElement>"#,
                name = &id[..5]
            )
        })
        .collect();
    let case = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="p"><name content="P"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="G0"><name content="G0"/>
      <description xmi:id="d"><content><value lang="en" content="The brake is safe."/></content></description>
    </argumentElement>{goals}
  </argumentPackage>
</sacm:AssuranceCasePackage>"#
    );
    (Side::with(case.as_bytes()).let_in(), ids)
}

#[test]
fn every_node_passed_over_can_be_had_and_is_counted() {
    // More of them than one answer names: 24 with ids of 3,000 bytes.
    let (mut side, large) = of_long_goals(24, 3_000);
    let nodes: Vec<String> = large.iter().cloned().chain(strings(&["G0"])).collect();
    side.ask(&nodes);
    let (given, skipped) = review_whole(&mut side);
    assert_eq!(given, ["G0"]);
    assert_eq!(
        skipped.keys().collect::<Vec<_>>(),
        large.iter().collect::<Vec<_>>()
    );
    assert!(skipped.values().all(|code| code == "AF-MCP-052"));
    // A session that starts now gets every one as well.
    for tool in ["review", "review_packets"] {
        let _ = side.call("s2", tool, &json!({}));
        side.allow();
    }
    assert_eq!(skipped_all(&mut side, "s2"), skipped);
    // From a node that is not the request's: nothing is guessed.
    let from = json!({ "skipped_from": "G9" });
    let wrong = ("AF-MCP-011".to_owned(), strings(&["skipped_from", "G9"]));
    assert_eq!(side.refused("s1", "review_packets", &from), wrong);
    let both = json!({ "nodes": ["G0"], "skipped_from": large[0] });
    let wrong = ("AF-MCP-011".to_owned(), strings(&["skipped_from"]));
    assert_eq!(side.refused("s1", "review_packets", &both), wrong);
}

/// #2005: both tools say how many of the request are passed over, also where
/// the nodes are named, and count no node that is not the request's.
#[test]
fn nodes_passed_over_are_counted_where_they_are_named() {
    let (mut side, large) = of_long_goals(3, 1);
    // The third is not asked for.
    let asked = [&large[0], &large[1], &"G0".to_owned()].map(String::clone);
    side.ask(&asked);
    let total = |answer: &Value| answer["skipped_total"].as_u64().unwrap_or_default();
    let named = |side: &mut Side, nodes: &[&str]| {
        let answer = side.answered("s1", "review_packets", &json!({ "nodes": nodes }));
        assert_eq!(answer["left"], 0, "{answer}");
        answer
    };
    let first = named(&mut side, &[&large[0], &large[2], "G0"]);
    assert_eq!(total(&first), 1, "{first}");
    let reviews = nothing_found(&first);
    let recorded = side.answered("s1", "record_reviews", &json!({ "reviews": reviews }));
    let done = &recorded["reviews"][0];
    assert!(done.get("refused").is_none() && done.get("unassessed").is_none());
    assert_eq!(total(&recorded), 1, "{recorded}");
    // With those of an earlier answer, each once.
    let second = named(&mut side, &[&large[0], &large[1]]);
    assert_eq!(total(&second), 2, "{second}");
    assert_eq!(total(&named(&mut side, &["G0"])), 2);
    let next = side.answered("s1", "review_packets", &json!({}));
    assert_eq!(total(&next), 2, "{next}");
    // One reviewed a pass at a time is done, and counted no more.
    for (node, left) in [(&large[0], 1), (&large[1], 0)] {
        let passes = json!({ "node": node, "passes_only": true });
        let passes = side.answered("s1", "review_packet", &passes);
        let pass = &passes["packet"]["passes"][0]["id"];
        let asked = json!({ "node": node, "pass": pass });
        let packet = side.answered("s1", "review_packet", &asked);
        let review = json!({ "packet": packet["packet_ref"], "others_no_finding": true });
        let recorded = side.answered("s1", "record_reviews", &json!({ "reviews": [review] }));
        assert!(
            recorded["reviews"][0].get("refused").is_none(),
            "{recorded}"
        );
        assert_eq!(total(&recorded), left, "{recorded}");
        assert_eq!(total(&named(&mut side, &["G0"])), left);
    }
}

/// #2005: given again from `next` on, it would give the node again.
#[test]
fn a_list_that_names_a_node_twice_is_refused() {
    let mut side = Side::granted(PRECHECKS);
    let twice = json!({ "nodes": ["G1", "G2", "G1"] });
    let wrong = ("AF-MCP-011".to_owned(), strings(&["nodes", "G1"]));
    assert_eq!(side.refused("s1", "review_packets", &twice), wrong);
}

#[test]
fn many_long_ids_refused_stay_within_an_answers_size() {
    // Fifty times one node, its id as long and as costly to write as can be.
    let (mut side, _) = of_long_goals(1, 1);
    let packet = side.answered("s1", "review_packets", &json!({ "nodes": ["G0"] }));
    let reference = text(&packet["nodes"][0]["packet_ref"]).to_owned();
    for id in [
        "n".repeat(1_000),
        "\\u0001".repeat(1_000),
        "\\\"".repeat(1_000),
    ] {
        let forged = reference.replace("\"G0\"", &format!("\"{id}\""));
        assert_ne!(forged, reference, "setup");
        let reviews = vec![json!({ "packet": forged, "others_no_finding": true }); 50];
        let recorded = side.answered("s1", "record_reviews", &json!({ "reviews": reviews }));
        let bytes = recorded.to_string().len();
        assert!(bytes <= af_agent::PACKET_BYTES_MAX, "{bytes}");
        let first = &recorded["reviews"][0];
        assert_eq!(first["refused"]["arguments"][0], "reviews");
        assert!(text(&first["node"]).ends_with("..."), "{first}");
    }
}

#[test]
fn a_reviewer_of_one_request_is_not_given_another() {
    let mut side = Side::granted(PRECHECKS);
    let first = side.ask(&strings(&["G1"]));
    let second = side.ask(&strings(&["G3"]));
    // A reviewer started for the first, that has not asked for anything yet.
    let not_active = ("AF-MCP-018".to_owned(), vec![first.clone(), second.clone()]);
    for asked in [
        json!({ "request": first }),
        json!({ "request": first, "nodes": ["G1"] }),
    ] {
        assert_eq!(side.refused("s1", "review_packets", &asked), not_active);
    }
    let asked = json!({ "request": second });
    let answer = side.answered("s1", "review_packets", &asked);
    assert_eq!(answer["nodes"][0]["element"]["element_id"], "G3");
    let reviews = nothing_found(&answer);
    let asked = json!({ "request": first, "reviews": reviews });
    assert_eq!(side.refused("s1", "record_reviews", &asked), not_active);
    assert!(stored(&side).is_empty(), "nothing of it is recorded");
    let asked = json!({ "request": second, "reviews": reviews });
    let recorded = side.answered("s1", "record_reviews", &asked);
    assert_eq!(recorded["left"], 0);
    // A challenge is no review, whatever its id.
    let asked = (side.core).ask_challenge(ReviewScope::Element, strings(&["G1"]), None, AT + 1.0);
    let ReviewResult::Done {
        finding: Some(challenge),
        ..
    } = asked
    else {
        panic!("{asked:?}")
    };
    let asked = json!({ "request": challenge, "nodes": ["G1"] });
    let no_review = ("AF-MCP-018".to_owned(), vec![challenge]);
    assert_eq!(side.refused("s1", "review_packets", &asked), no_review);
    // Stopped, it says so to a reviewer that comes to it later.
    let second = side.ask_at(&strings(&["G3"]), AT + 2.0);
    side.cancel(&second);
    let stopped = ("AF-MCP-024".to_owned(), vec![second.clone()]);
    let asked = json!({ "request": second });
    assert_eq!(side.refused("s1", "review_packets", &asked), stopped);
}

#[test]
fn each_open_prior_finding_is_to_be_judged_by_itself() {
    let mut side = Side::granted(PRECHECKS);
    let answer = side.answered("s1", "review_packets", &json!({ "nodes": ["G3"] }));
    let node = &answer["nodes"][0];
    let (pass, guideline, _) = first_pass(&answer, node);
    let found = |problem: &str| json!({ "pass": pass, "guideline": guideline, "problem": problem });
    let filed = side.record(
        "s1",
        &json!({
            "packet": node["packet_ref"],
            "findings": [found("By whose measure?"), found("Safe from what?")],
            "others_no_finding": true
        }),
    );
    assert!(filed.get("prior_findings").is_none(), "its own: {filed}");
    let (one, two) = (&filed["findings"][0], &filed["findings"][1]);
    // A later review, asked for after them.
    side.ask_at(&strings(&["G3"]), AT + 20.0);
    side.at = AT + 30.0;
    let answer = side.answered("s1", "review_packets", &json!({}));
    let packet = answer["nodes"][0]["packet_ref"].clone();
    let others = json!({ "packet": packet, "others_no_finding": true });
    let recorded = side.record("s1", &others);
    assert_eq!(recorded["prior_findings"], json!([one, two]), "{recorded}");
    let cited = json!({ "packet": packet, "finding": one, "pass": pass });
    side.answered("s1", "cite_finding", &cited);
    // Its guideline is looked at by the one cited; the other is still open.
    let again = others_again(&packet, &answer);
    let whole = side.answered("s1", "record_reviews", &json!({ "reviews": [again] }));
    let recorded = &whole["reviews"][0];
    assert!(recorded.get("unassessed").is_none(), "{recorded}");
    assert_eq!(recorded["prior_findings"], json!([two]), "{recorded}");
    assert_eq!(whole["left"], 1, "not done");
    let given = side.answered("s1", "review_packets", &json!({}));
    assert_eq!(list(&given["nodes"]).len(), 1, "given again");
    let gone =
        json!({ "packet": packet, "finding": two, "pass": pass, "reason": "It says from what." });
    side.answered("s1", "no_longer_applies", &gone);
    let whole = side.answered("s1", "record_reviews", &json!({ "reviews": [again] }));
    assert!(
        whole["reviews"][0].get("prior_findings").is_none(),
        "{whole}"
    );
    assert_eq!(whole["left"], 0);
}

/// A change to a report's finding.
type Change = fn(&mut Value);

/// The report of `side`'s review, altered by `change`, open on its case.
fn with_report(side: &mut Side, change: impl FnOnce(&mut Value)) {
    let ReviewWrite::Written { json, .. } = side.core.write_review("prechecks.sacm.xmi", 2.0)
    else {
        panic!("setup: not written");
    };
    let mut report: Value = serde_json::from_str(&json).unwrap_or_else(|error| panic!("{error}"));
    change(&mut report);
    let read = side.core.open_review(report.to_string().as_bytes(), 3.0);
    assert!(matches!(read, ReviewOpened::Opened { .. }), "{read:?}");
    side.let_session_in("s2");
}

/// A prior finding whose guideline moved to another pass, or whose node had
/// another role, its guideline in the profile now or not, is open all the same: it is to be
/// judged, by the pass its packet gives it, and can be.
#[test]
fn a_prior_finding_of_what_was_is_judged_and_the_node_is_done() {
    let cases: [(&str, Change); 3] = [
        ("moved", |finding| {
            finding["pass"] = "reasoning".into();
            finding["sccgVersion"] = "0.12.2".into();
        }),
        ("role", |finding| {
            finding["filedAgainst"]["role"] = "evidence".into();
            finding["pass"] = Value::Null;
        }),
        ("gone", |finding| {
            finding["filedAgainst"]["role"] = "evidence".into();
            finding["pass"] = Value::Null;
            finding["guidelines"] = json!(["EV.4"]);
        }),
    ];
    for (name, change) in cases {
        for gone in [false, true] {
            let mut side = Side::granted(PRECHECKS);
            let answer = side.answered("s1", "review_packets", &json!({ "nodes": ["G3"] }));
            let packet = answer["nodes"][0]["packet_ref"].clone();
            let filed = side.record(
                "s1",
                &json!({ "packet": packet, "findings": [{
                    "pass": "sufficiency", "guideline": "LF.5", "problem": "On dry roads alone."
                }] }),
            );
            assert_eq!(filed["findings"], json!(["F1"]), "{filed}");
            with_report(&mut side, |report| change(&mut report["findings"][0]));
            side.ask_at(&strings(&["G3"]), AT + 20.0);
            side.at = AT + 30.0;
            let answer = side.answered("s2", "review_packets", &json!({}));
            let node = &answer["nodes"][0];
            // Said where its guideline is still to assess, by both tools.
            let alone = side.answered("s2", "review_packet", &json!({ "node": "G3" }));
            for packet in [node, &alone["packet"]] {
                let was = ["GSN Solution", "GSN Goal"][usize::from(name == "moved")];
                assert_eq!(type_filed_on(packet, "F1"), was, "{name}");
                assert_eq!(packet["element"]["element_type"], "GSN Goal");
                // The earlier review's is in its history alone.
                let own = packet["element"].get("findings_of_another_role");
                assert!(own.is_none(), "{name}: {own:?}");
            }
            let packet = &node["packet_ref"];
            let others = json!({ "reviews": [{ "packet": packet, "others_no_finding": true }] });
            let whole = side.answered("s2", "record_reviews", &others);
            assert_eq!(
                whole["reviews"][0]["prior_findings"],
                json!(["F1"]),
                "{name}"
            );
            // Of another role, or of no guideline of the profile, it leaves
            // every guideline to be judged as any other.
            let left = whole["reviews"][0].get("unassessed").cloned();
            let own = (name == "moved").then(|| json!(["LF.5"]));
            assert_eq!(left, own, "{name}");
            assert_eq!(whole["left"], 1, "{name}");
            let prior = find(node, &|each| each["finding_id"] == "F1")
                .unwrap_or_else(|| panic!("{name}: {node}"));
            let mut said = json!({ "packet": packet, "finding": "F1", "pass": prior["pass"] });
            if gone {
                said["reason"] = "Wet roads are tested now.".into();
                side.answered("s2", "no_longer_applies", &said);
            } else {
                side.answered("s2", "cite_finding", &said);
            }
            let given = side.answered("s2", "record_reviews", &others);
            assert_eq!(given["left"], 0, "{name}, {gone}: {given}");
        }
    }
}

/// A problem that is still there, its finding filed when the node had
/// another role, is filed again under the present one, as the reviewers are
/// told: nothing refuses it, it stands for its guideline, and the earlier
/// finding stays open. Pass by pass as many nodes at a time. A later review
/// of the same case cites both, and files nothing.
#[test]
fn a_problem_of_another_role_is_filed_again_and_the_earlier_finding_stays_open() {
    const PROBLEM: &str = "On dry roads alone.";
    for many in [false, true] {
        let mut side = Side::granted(PRECHECKS);
        let answer = side.answered("s1", "review_packets", &json!({ "nodes": ["G3"] }));
        let packet = answer["nodes"][0]["packet_ref"].clone();
        let found = |problem: &str| json!({ "pass": "sufficiency", "guideline": "LF.5", "problem": problem });
        let filed = side.record(
            "s1",
            &json!({ "packet": packet, "findings": [found(PROBLEM)] }),
        );
        assert_eq!(filed["findings"], json!(["F1"]), "{filed}");
        with_report(&mut side, |report| {
            report["findings"][0]["filedAgainst"]["role"] = "evidence".into();
            report["findings"][0]["pass"] = Value::Null;
        });
        side.ask_at(&strings(&["G3"]), AT + 20.0);
        side.at = AT + 30.0;
        let answer = side.answered("s2", "review_packet", &json!({ "node": "G3" }));
        let packet = &answer["packet_ref"];
        let prior = find(&answer["packet"], &|each| {
            each["finding_id"] == "F1" && each.get("pass").is_some()
        });
        let pass = prior.map(|prior| prior["pass"].clone());
        let cite = json!({ "packet": packet, "finding": "F1", "pass": pass });
        side.answered("s2", "cite_finding", &cite);
        // Cited, it still stands for no guideline.
        let one = json!({ "packet": packet, "assessments": [
            { "guidelines": ["CL.1"], "code": "no_finding" }
        ] });
        let left = side.record("s2", &one);
        assert!(list(&left["unassessed"]).contains(&json!("LF.5")), "{left}");
        // The same words again, the earlier one named.
        let mut again = found(&format!("{PROBLEM} F1 said so when it was evidence."));
        let left = if many {
            let review = json!({ "packet": packet, "findings": [again] });
            let filed = side.record("s2", &review);
            assert_eq!(filed["findings"], json!(["F2"]), "{filed}");
            filed
        } else {
            again["packet"] = packet.clone();
            let filed = side.answered("s2", "file_finding", &again);
            assert_eq!(filed["finding"], "F2", "{filed}");
            side.record("s2", &one)
        };
        // It alone judges its guideline: the others are still to assess.
        let left = list(&left["unassessed"]);
        assert!(!left.is_empty(), "setup");
        assert!(!left.contains(&json!("LF.5")), "{left:?}");
        let others = json!({ "reviews": [{ "packet": packet, "others_no_finding": true }] });
        let done = side.answered("s2", "record_reviews", &others);
        assert_eq!(done["left"], 0, "{done}");
        assert!(done["reviews"][0].get("unassessed").is_none(), "{done}");
        let review = side.core.review().unwrap_or_else(|| panic!("open"));
        let open: Vec<&str> = (review.findings.iter())
            .filter(|each| each.status == FindingStatus::Open)
            .map(|each| each.id.as_str())
            .collect();
        assert_eq!(open, ["F1", "F2"]);
        // The packet after it says which of the two stands for nothing.
        let after = side.answered("s2", "review_packet", &json!({ "node": "G3" }));
        assert_eq!(type_filed_on(&after["packet"], "F1"), "GSN Solution");
        // A later review: F2 is a prior finding of the present role.
        side.let_session_in("s3");
        side.ask_at(&strings(&["G3"]), AT + 40.0);
        side.at = AT + 50.0;
        let answer = side.answered("s3", "review_packet", &json!({ "node": "G3" }));
        let packet = &answer["packet_ref"];
        assert_eq!(type_filed_on(&answer["packet"], "F1"), "GSN Solution");
        assert_eq!(type_filed_on(&answer["packet"], "F2"), "GSN Goal");
        for id in ["F1", "F2"] {
            let prior = find(&answer["packet"], &|each| {
                each["finding_id"] == id && each.get("pass").is_some()
            });
            let prior = prior.unwrap_or_else(|| panic!("{id} is a prior finding"));
            let cite = json!({ "packet": packet, "finding": id, "pass": prior["pass"] });
            side.answered("s3", "cite_finding", &cite);
        }
        let one = json!({ "packet": packet, "assessments": [
            { "guidelines": ["CL.1"], "code": "no_finding" }
        ] });
        let left = side.record("s3", &one);
        assert!(
            !list(&left["unassessed"]).contains(&json!("LF.5")),
            "{left}"
        );
        let others = json!({ "reviews": [{ "packet": packet, "others_no_finding": true }] });
        let done = side.answered("s3", "record_reviews", &others);
        assert_eq!(done["left"], 0, "{done}");
        assert_eq!(side.findings(), 2, "nothing filed again");
    }
}

/// With no request, an open challenge of an earlier session stands for its
/// guideline, as it does on a request: the node can be done.
#[test]
fn an_earlier_sessions_challenge_stands_for_its_guideline() {
    for (role, left) in [("claim", false), ("evidence", true)] {
        let mut side = Side::granted(PRECHECKS);
        let answer = side.answered("s1", "review_packets", &json!({ "nodes": ["G3"] }));
        let packet = &answer["nodes"][0]["packet_ref"];
        let doubt = json!({ "packet": packet, "findings": [{
        "pass": "sufficiency", "guideline": "SU.1", "problem": "Not on ice.", "doubt": "rebutting"
    }] });
        let filed = side.record("s1", &doubt);
        assert_eq!(filed["findings"], json!(["F1"]), "{filed}");
        with_report(&mut side, |report| {
            report["findings"][0]["filedAgainst"]["role"] = role.into();
            if role == "evidence" {
                report["findings"][0]["pass"] = Value::Null;
            }
        });
        let answer = side.answered("s2", "review_packets", &json!({ "nodes": ["G3"] }));
        let packet = &answer["nodes"][0]["packet_ref"];
        let given = json!({ "packet": packet, "assessments": [
            { "guidelines": ["LF.5"], "code": "no_finding" }
        ] });
        let recorded = side.record("s2", &given);
        assert!(recorded.get("prior_findings").is_none(), "{recorded}");
        let has = list(&recorded["unassessed"]).contains(&json!("SU.1"));
        assert_eq!(has, left, "{role}: {recorded}");
        let others = json!({ "packet": packet, "others_no_finding": true });
        let recorded = side.record("s2", &others);
        assert!(recorded.get("unassessed").is_none(), "{role}: {recorded}");
    }
}

/// The agent is told what it still has to do, within an answer's size.
#[test]
fn many_prior_findings_stay_within_an_answers_size() {
    let (mut side, nodes) = of_goals(50, 1, "Safe.");
    let answer = side.answered("s1", "review_packets", &json!({ "nodes": [nodes[0]] }));
    let (pass, guideline, other) = first_pass(&answer, &answer["nodes"][0]);
    side.record(
        "s1",
        &json!({ "packet": answer["nodes"][0]["packet_ref"], "findings": [
            { "pass": pass, "guideline": guideline, "problem": "By whose measure?" }
        ] }),
    );
    with_report(&mut side, |report| {
        let first = report["findings"][0].clone();
        let mut findings = Vec::new();
        for node in &nodes {
            for _ in 0..200 {
                let mut each = first.clone();
                each["id"] = format!("F{}", findings.len() + 1).into();
                each["node"] = node.clone().into();
                each["filedAgainst"]["identifier"] = node.clone().into();
                findings.push(each);
            }
        }
        report["next"]["finding"] = findings.len().into();
        report["findings"] = findings.into();
        report
            .as_object_mut()
            .map(|report| report.remove("snapshots"));
    });
    side.ask_at(&nodes, AT + 20.0);
    side.at = AT + 30.0;
    // Each too large to be read but a pass at a time.
    let reviews: Vec<Value> = nodes
        .iter()
        .map(|node| {
            let asked = json!({ "node": node, "pass": pass });
            let packet = side.answered("s2", "review_packet", &asked);
            json!({ "packet": packet["packet_ref"], "assessments": [
                { "guidelines": [other], "code": "no_finding" }
            ] })
        })
        .collect();
    let answer = side.answered("s2", "record_reviews", &json!({ "reviews": reviews }));
    let size = answer.to_string().len();
    assert!(size <= af_agent::PACKET_BYTES_MAX, "{size}");
    assert_eq!(answer["left"], 50, "none is done");
    let (mut named, mut cut) = (0, 0);
    for each in list(&answer["reviews"]) {
        assert_eq!(each["assessed"], 1, "{each}");
        let given = each.get("prior_findings").map_or(0, |all| list(all).len());
        let left_out = each["prior_findings_left_out"].as_u64().unwrap_or(0);
        assert_eq!(given as u64 + left_out, 200, "{each}");
        named += usize::from(given > 0);
        cut += usize::from(left_out > 0);
    }
    assert!(named > 0 && cut > 0, "{named}, {cut}");
}

/// A group's reason is not said again for guidelines the node does not have:
/// the group is refused by its guidelines, before what is said of them.
#[test]
fn a_group_of_guidelines_not_of_the_node_is_refused_before_it_is_read() {
    let mut side = Side::granted(PRECHECKS);
    let answer = side.answered("s1", "review_packets", &json!({ "nodes": ["G3"] }));
    let node = &answer["nodes"][0];
    let (_, one, _) = first_pass(&answer, node);
    let mut refused = |guidelines: Vec<Value>| {
        let said = side.record(
            "s1",
            &json!({ "packet": node["packet_ref"], "assessments": [{
                "guidelines": guidelines, "code": "no_code", "reason": "Why. ".repeat(100)
            }] }),
        );
        text(&said["refused"]["code"]).to_owned()
    };
    assert_eq!(refused(vec![one.clone(); 5_000]), "AF-REVIEW-073");
    let mut unknown = vec![json!("no_such"); 5_000];
    unknown.insert(0, one.clone());
    assert_eq!(refused(unknown), "AF-REVIEW-003");
    assert_eq!(refused(vec![one]), "AF-REVIEW-068", "the code itself");
}

#[test]
fn guidelines_that_share_a_reason_are_assessed_together() {
    let mut side = Side::granted(PRECHECKS);
    let answer = side.answered("s1", "review_packets", &json!({ "nodes": ["G3"] }));
    let node = &answer["nodes"][0];
    let (_, one, two) = first_pass(&answer, node);
    let because = |guidelines: Value| {
        json!({ "packet": node["packet_ref"], "assessments": [{
            "guidelines": guidelines,
            "code": "cannot_judge",
            "package": "EVIDENCE_BASIS",
            "reason": "The report could not be read."
        }] })
    };
    let none = side.record("s1", &because(json!([])));
    assert_eq!(none["refused"]["arguments"], json!(["guidelines"]));
    let twice = side.record("s1", &because(json!([one, one])));
    assert_eq!(twice["refused"]["code"], "AF-REVIEW-073", "{twice}");
    let recorded = side.record("s1", &because(json!([one, two])));
    assert_eq!(recorded["assessed"], 2, "{recorded}");
    let review = side.core.review().unwrap_or_else(|| panic!("review"));
    let held = review.assessments.unwrap_or_default();
    assert_eq!(held.len(), 2);
    for each in held {
        assert_eq!(each.package.as_deref(), Some("EVIDENCE_BASIS"));
        assert_eq!(
            each.reason.as_deref(),
            Some("The report could not be read.")
        );
    }
}

#[test]
fn the_package_named_for_a_file_not_read_is_one_a_judgment_may_name() {
    // What REVIEW_EVIDENCE tells a reviewer to name.
    let catalogue = af_sccg::built_in().unwrap_or_else(|error| panic!("{error:?}"));
    let supports = |profile: &str, package: &str| {
        (catalogue.review_profiles.iter())
            .find(|each| each.id == profile)
            .is_some_and(|each| each.supports(catalogue, package))
    };
    for profile in ["claim_review", "evidence_review", "justification_review"] {
        assert!(supports(profile, "EVIDENCE_BASIS"), "{profile}");
    }
    assert!(supports("context_review", "STANDARD_LINKS"));
    for (profile, package) in [
        ("strategy_review", "EVIDENCE_PATH"),
        ("strategy_review", "DIRECT_CONTEXT"),
        ("assumption_review", "INHERITED_CONTEXT"),
    ] {
        assert!(supports(profile, package), "{profile}");
        assert!(!supports(profile, "EVIDENCE_BASIS"), "{profile}: say it");
    }
    for package in ["EVIDENCE_BASIS", "STANDARD_LINKS"] {
        assert!(af_agent::REVIEW_EVIDENCE.contains(package));
    }
}
